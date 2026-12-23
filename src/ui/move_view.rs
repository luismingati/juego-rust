use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::board::levels::{MoveConstruction, validate_move};
use crate::board::view::{
    BOARD_SPRITE_SCALE, ChooseLotHighlights, LotHighlights, PaintLotHighlights, construction_sprite,
};
use crate::board::{Board, ConstructionKind, Lot, lot_at};
use crate::core::balance::Balance;
use crate::economy::Treasury;
use crate::rounds::RunPhase;
use crate::rounds::decisions::Decisions;
use crate::ui::action_panel::OpenPanel;
use crate::ui::hand_view::HandSelection;
use crate::ui::kit::{ALERT_INK, INK, hint_plate, set_display, set_text, text};
use crate::ui::pointer::{
    FallbackCursor, PauseInput, PointerOverUi, WorldInput, cursor_world, take_cancel,
};
use crate::world::camera::MainCamera;

pub struct MoveViewPlugin;

impl Plugin for MoveViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MoveGrab>()
            .add_systems(Startup, spawn_move_hint)
            .add_systems(
                Update,
                (drop_stale_grab, cancel_move, grab_and_drop)
                    .chain()
                    .before(WorldInput)
                    .before(PauseInput),
            )
            .add_systems(
                Update,
                (
                    highlight_move_targets
                        .after(ChooseLotHighlights)
                        .before(PaintLotHighlights),
                    show_move_hint,
                    follow_with_ghost,
                )
                    .after(WorldInput),
            );
        if std::env::var("JUEGO_SCREENSHOT").is_ok()
            && std::env::var("JUEGO_DEMO").as_deref() == Ok("move")
        {
            app.add_systems(Update, run_move_demo);
        }
    }
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MoveGrab {
    pub from: Option<Lot>,
    pub dragging: bool,
}

impl MoveGrab {
    fn carried_from(self, cursor: Option<Lot>) -> Option<Lot> {
        self.from
            .filter(|from| !self.dragging || cursor != Some(*from))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveStep {
    Grab(Lot),
    Move { from: Lot, to: Lot },
    Release,
    Open(Lot),
    Keep,
}

pub fn press_step(grab: MoveGrab, pressed_on: Option<Lot>, board: &Board) -> MoveStep {
    match (grab.from, pressed_on) {
        (None, Some(lot)) if board.construction(lot).is_some() => MoveStep::Grab(lot),
        (None, Some(lot)) if board.upgrade(lot).is_some() || board.is_rooted(lot) => {
            MoveStep::Open(lot)
        }
        (None, _) => MoveStep::Keep,
        (Some(from), Some(to)) if to != from => MoveStep::Move { from, to },
        (Some(_), _) => MoveStep::Release,
    }
}

pub fn release_step(grab: MoveGrab, released_on: Option<Lot>) -> MoveStep {
    match (grab.from, released_on) {
        (Some(from), Some(to)) if grab.dragging && to != from => MoveStep::Move { from, to },
        (Some(from), Some(_)) if grab.dragging => MoveStep::Open(from),
        _ => MoveStep::Keep,
    }
}

pub fn move_hint(name: &str, price: u32, gold: u32) -> (String, bool) {
    if gold < price {
        return (format!("Ouro insuficiente para mover ({price})"), false);
    }
    (
        format!("Mover {name} custa {price} de ouro: solte ou clique em outro Lote"),
        true,
    )
}

pub fn move_targets(board: &Board, from: Lot, gold: u32, price: u32) -> Vec<Lot> {
    board
        .lots()
        .filter(|to| validate_move(board, from, *to, gold, price).is_ok())
        .collect()
}

#[derive(Component)]
struct MoveHint;

const HINT_TOP: f32 = 140.0;

#[derive(SystemParam)]
pub struct Cursor<'w, 's> {
    window: Single<'w, 's, &'static Window, With<PrimaryWindow>>,
    camera: Single<'w, 's, (&'static Camera, &'static GlobalTransform), With<MainCamera>>,
    fallback: Res<'w, FallbackCursor>,
}

impl Cursor<'_, '_> {
    pub fn world(&self) -> Option<Vec2> {
        let (camera, transform) = *self.camera;
        cursor_world(&self.window, camera, transform).or(self.fallback.0)
    }

    pub fn lot(&self, board: &Board) -> Option<Lot> {
        self.world().and_then(|pos| lot_at(board.size(), pos))
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
struct MoveGhost(ConstructionKind);

const GHOST_ALPHA: f32 = 0.55;
const GHOST_Z: f32 = 40.0;

fn follow_with_ghost(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    grab: Res<MoveGrab>,
    board: Res<Board>,
    cursor: Cursor,
    mut ghosts: Query<(Entity, &MoveGhost, &mut Transform)>,
) {
    let wanted = grab
        .carried_from(cursor.lot(&board))
        .and_then(|lot| board.construction(lot))
        .zip(cursor.world());
    let mut kept = false;
    for (entity, ghost, mut transform) in &mut ghosts {
        match wanted {
            Some((construction, at)) if ghost.0 == construction.kind && !kept => {
                transform.translation = at.extend(GHOST_Z);
                kept = true;
            }
            _ => commands.entity(entity).despawn(),
        }
    }
    let Some((construction, at)) = wanted.filter(|_| !kept) else {
        return;
    };
    let (mut sprite, anchor) = construction_sprite(&asset_server, construction.kind);
    sprite.color = Color::WHITE.with_alpha(GHOST_ALPHA);
    commands.spawn((
        Name::new("MoveGhost"),
        MoveGhost(construction.kind),
        sprite,
        anchor,
        Transform::from_translation(at.extend(GHOST_Z)).with_scale(Vec3::splat(BOARD_SPRITE_SCALE)),
    ));
}

#[derive(Component)]
struct MoveHintText;

fn spawn_move_hint(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands
        .spawn((
            Name::new("MoveHint"),
            MoveHint,
            Node {
                display: Display::None,
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                top: Val::Px(HINT_TOP),
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|hint| {
            hint.spawn((hint_plate(&asset_server), Pickable::IGNORE))
                .with_child((MoveHintText, text("", 18.0, INK)));
        });
}

#[derive(SystemParam)]
pub struct Carried<'w> {
    grab: Res<'w, MoveGrab>,
    balance: Res<'w, Balance>,
    treasury: Res<'w, Treasury>,
}

impl Carried<'_> {
    pub fn from(&self, hovered: Option<Lot>) -> Option<Lot> {
        self.grab.carried_from(hovered)
    }

    pub fn accepts(&self, board: &Board, from: Lot, to: Lot) -> bool {
        let price = self.balance.constructions.move_price;
        validate_move(board, from, to, self.treasury.gold, price).is_ok()
    }
}

fn drop_stale_grab(hands: PlanningHands, mut grab: ResMut<MoveGrab>) {
    let Some(from) = grab.from else {
        return;
    };
    if !hands.free() || hands.board.construction(from).is_none() {
        *grab = MoveGrab::default();
    }
}

fn cancel_move(
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut grab: ResMut<MoveGrab>,
) {
    if grab.from.is_none() {
        return;
    }
    if take_cancel(&mut mouse, &mut keys) {
        *grab = MoveGrab::default();
    }
}

#[derive(SystemParam)]
pub struct PlanningHands<'w> {
    phase: Res<'w, State<RunPhase>>,
    selection: Res<'w, HandSelection>,
    decisions: Decisions<'w>,
    pub board: Res<'w, Board>,
}

impl PlanningHands<'_> {
    pub fn free(&self) -> bool {
        *self.phase.get() == RunPhase::Planning
            && self.selection.0.is_none()
            && self.decisions.next(&self.board).is_none()
    }

    pub fn held(&self) -> bool {
        self.decisions.hold_planning()
    }
}

pub fn grab_and_drop(
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    over_ui: Res<PointerOverUi>,
    hands: PlanningHands,
    cursor: Cursor,
    mut grab: ResMut<MoveGrab>,
    mut open: ResMut<OpenPanel>,
    mut moves: MessageWriter<MoveConstruction>,
) {
    if !hands.free() {
        return;
    }
    let lot = cursor.lot(&hands.board);
    let step = if mouse.just_pressed(MouseButton::Left) && !over_ui.0 {
        *open = OpenPanel::Closed;
        let step = press_step(*grab, lot, &hands.board);
        if step != MoveStep::Keep {
            mouse.clear_just_pressed(MouseButton::Left);
        }
        step
    } else if mouse.just_released(MouseButton::Left) && grab.dragging {
        grab.dragging = false;
        release_step(
            MoveGrab {
                dragging: true,
                ..*grab
            },
            lot,
        )
    } else {
        MoveStep::Keep
    };
    match step {
        MoveStep::Grab(from) => {
            *grab = MoveGrab {
                from: Some(from),
                dragging: true,
            }
        }
        MoveStep::Move { from, to } => {
            moves.write(MoveConstruction { from, to });
            *grab = MoveGrab::default();
        }
        MoveStep::Release => *grab = MoveGrab::default(),
        MoveStep::Open(lot) => {
            *grab = MoveGrab::default();
            *open = OpenPanel::Lot(lot);
        }
        MoveStep::Keep => {}
    }
}

fn highlight_move_targets(
    grab: Res<MoveGrab>,
    board: Res<Board>,
    balance: Res<Balance>,
    treasury: Res<Treasury>,
    cursor: Cursor,
    mut highlights: ResMut<LotHighlights>,
) {
    let Some(from) = grab.carried_from(cursor.lot(&board)) else {
        return;
    };
    let price = balance.constructions.move_price;
    let mut valid = move_targets(&board, from, treasury.gold, price);
    valid.push(from);
    let hovered = cursor
        .lot(&board)
        .filter(|lot| valid.contains(lot))
        .or(Some(from));
    let wanted = LotHighlights {
        valid,
        hovered,
        ..default()
    };
    if *highlights != wanted {
        *highlights = wanted;
    }
}

fn show_move_hint(
    grab: Res<MoveGrab>,
    board: Res<Board>,
    balance: Res<Balance>,
    treasury: Res<Treasury>,
    cursor: Cursor,
    mut hint: Single<&mut Node, With<MoveHint>>,
    mut label: Single<(&mut Text, &mut TextColor), With<MoveHintText>>,
) {
    let grabbed = grab
        .carried_from(cursor.lot(&board))
        .and_then(|lot| board.construction(lot));
    set_display(&mut hint, grabbed.is_some());
    let Some(construction) = grabbed else {
        return;
    };
    let price = balance.constructions.move_price;
    let (line, affordable) = move_hint(construction.kind.name(), price, treasury.gold);
    let color = if affordable { INK } else { ALERT_INK };
    let (text, text_color) = &mut *label;
    set_text(text, line);
    if text_color.0 != color {
        text_color.0 = color;
    }
}

const DEMO_FRAME: u32 = 30;

fn run_move_demo(
    mut frame: Local<u32>,
    board: Res<Board>,
    mut grab: ResMut<MoveGrab>,
    mut fallback: ResMut<FallbackCursor>,
) {
    *frame += 1;
    if *frame != DEMO_FRAME {
        return;
    }
    grab.from = Some(board.center());
    fallback.0 = Some(crate::board::lot_center(board.size(), Lot::new(2, 0)));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::{Construction, ConstructionKind};

    fn held(from: Lot, dragging: bool) -> MoveGrab {
        MoveGrab {
            from: Some(from),
            dragging,
        }
    }

    #[test]
    fn pressing_a_building_grabs_it_and_empty_lots_do_nothing() {
        let board = Board::starting();
        let center = board.center();
        let none = MoveGrab::default();
        assert_eq!(
            press_step(none, Some(center), &board),
            MoveStep::Grab(center)
        );
        assert_eq!(
            press_step(none, Some(Lot::new(0, 0)), &board),
            MoveStep::Keep
        );
        assert_eq!(press_step(none, None, &board), MoveStep::Keep);
    }

    #[test]
    fn pressing_an_upgrade_opens_its_panel_at_once() {
        let mut board = Board::starting();
        let corner = Lot::new(0, 0);
        board.place_upgrade(corner, crate::board::influence::UpgradeKind::Forge);
        assert_eq!(
            press_step(MoveGrab::default(), Some(corner), &board),
            MoveStep::Open(corner)
        );
    }

    #[test]
    fn second_click_moves_or_lets_go() {
        let board = Board::starting();
        let center = board.center();
        let corner = Lot::new(0, 0);
        let grabbed = held(center, false);
        assert_eq!(
            press_step(grabbed, Some(corner), &board),
            MoveStep::Move {
                from: center,
                to: corner
            }
        );
        assert_eq!(press_step(grabbed, Some(center), &board), MoveStep::Release);
        assert_eq!(press_step(grabbed, None, &board), MoveStep::Release);
    }

    #[test]
    fn dropping_a_drag_on_another_lot_moves_and_on_itself_opens_the_panel() {
        let center = Lot::new(1, 1);
        let corner = Lot::new(0, 0);
        assert_eq!(
            release_step(held(center, true), Some(corner)),
            MoveStep::Move {
                from: center,
                to: corner
            }
        );
        assert_eq!(
            release_step(held(center, true), Some(center)),
            MoveStep::Open(center)
        );
        assert_eq!(release_step(held(center, true), None), MoveStep::Keep);
        assert_eq!(
            release_step(held(center, false), Some(corner)),
            MoveStep::Keep
        );
    }

    #[test]
    fn a_plain_click_carries_nothing_until_the_cursor_leaves_the_lot() {
        let center = Lot::new(1, 1);
        let pressed = held(center, true);
        assert_eq!(pressed.carried_from(Some(center)), None);
        assert_eq!(pressed.carried_from(Some(Lot::new(0, 0))), Some(center));
        assert_eq!(pressed.carried_from(None), Some(center));
        assert_eq!(held(center, false).carried_from(Some(center)), Some(center));
    }

    #[test]
    fn targets_are_every_other_lot_when_gold_is_enough() {
        let mut board = Board::starting();
        board.place(Lot::new(0, 0), Construction::new(ConstructionKind::Tower));
        let center = board.center();
        let targets = move_targets(&board, center, 15, 15);
        assert_eq!(targets.len(), 8);
        assert!(!targets.contains(&center));
        assert!(move_targets(&board, center, 14, 15).is_empty());
    }

    #[test]
    fn hint_shows_the_price_or_warns_about_gold() {
        assert_eq!(
            move_hint("Quartel", 15, 20),
            (
                "Mover Quartel custa 15 de ouro: solte ou clique em outro Lote".to_string(),
                true
            )
        );
        assert_eq!(
            move_hint("Quartel", 15, 3),
            ("Ouro insuficiente para mover (15)".to_string(), false)
        );
    }
}
