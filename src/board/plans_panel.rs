use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use crate::board::plan_outline::plan_color;
use crate::board::plans::{PlanBalance, PlanKind, plan_bonus_text};
use crate::board::{Board, MAX_SIZE, board_rect};
use crate::core::balance::Balance;
use crate::rounds::RunPhase;
use crate::ui::action_panel::{ActionPanelSet, OpenPanel, close_stale_panel, panel_position};
use crate::ui::hud::TOP_BAR_HEIGHT;
use crate::ui::kit::{
    INK, KitButton, MUTED_INK, Skin, Tone, bold_text, kit_button, set_button_enabled, set_display,
    skin_image_scaled, text,
};
use crate::ui::move_view::PlanningHands;
use crate::ui::pointer::BlocksWorldPointer;
use crate::ui::wave_preview::PREVIEW_SPAN;
use crate::world::camera::MainCamera;

pub struct PlansPanelPlugin;

impl Plugin for PlansPanelPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(press_plans_button)
            .add_systems(Startup, (spawn_plans_button, spawn_plans_panel))
            .add_systems(
                Update,
                (
                    place_plans_button,
                    (fill_plans_panel, rebuild_plans_panel).chain(),
                )
                    .after(close_stale_panel)
                    .before(ActionPanelSet),
            );
        if std::env::var("JUEGO_SCREENSHOT").is_ok()
            && std::env::var("JUEGO_DEMO").as_deref() == Ok("plans")
        {
            app.add_systems(Update, run_plans_demo);
        }
    }
}

pub fn plan_rule(kind: PlanKind) -> &'static str {
    match kind {
        PlanKind::Row => "3 iguais ou mais, em linha",
        PlanKind::Square => "4 diferentes em quadrado",
        PlanKind::Garrison => "4 iguais em volta de outra",
        PlanKind::Courtyard => "4 diferentes em volta de uma Melhoria",
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlanCell {
    Blank,
    Member,
    Middle,
}

pub fn plan_drawing(kind: PlanKind) -> [PlanCell; 9] {
    let pattern = match kind {
        PlanKind::Row => "...ooo...",
        PlanKind::Square => "oo.oo....",
        PlanKind::Garrison | PlanKind::Courtyard => ".o.oxo.o.",
    };
    let mut cells = [PlanCell::Blank; 9];
    for (cell, mark) in cells.iter_mut().zip(pattern.chars()) {
        *cell = match mark {
            'o' => PlanCell::Member,
            'x' => PlanCell::Middle,
            _ => PlanCell::Blank,
        };
    }
    cells
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanEntry {
    pub kind: PlanKind,
    pub title: String,
    pub bonus: String,
}

pub fn plan_entries(board: &Board, balance: &PlanBalance) -> Vec<PlanEntry> {
    PlanKind::ALL
        .into_iter()
        .map(|kind| {
            let title = match board.plan_level(kind) {
                0 => kind.name().to_string(),
                level => format!("{} +{level}", kind.name()),
            };
            PlanEntry {
                kind,
                title,
                bonus: plan_bonus_text(kind, board, balance),
            }
        })
        .collect()
}

#[derive(Component)]
struct PlansButton;

#[derive(Component, Clone, Debug, Default, PartialEq, Eq)]
struct PlansPanel(Vec<PlanEntry>);

const BUTTON_TEXT: &str = "Plantas do reino";
const BUTTON_SIZE: Vec2 = Vec2::new(172.0, 36.0);
const BUTTON_LIFT: f32 = 2.0;
const BUTTON_CORNER_SCALE: f32 = 0.35;
const BUTTON_TEXT_SIZE: f32 = 15.0;
const PANEL_WIDTH: f32 = 236.0;
const PANEL_TOP: f32 = TOP_BAR_HEIGHT + 4.0;
const PANEL_RIGHT: f32 = PREVIEW_SPAN + 6.0;
const PANEL_Z: i32 = 4;
const PANEL_CORNER_SCALE: f32 = 0.3;
const TITLE_SIZE: f32 = 18.0;
const NAME_SIZE: f32 = 15.0;
const DETAIL_SIZE: f32 = 12.5;
const CELL_SIZE: f32 = 13.0;
const CELL_GAP: f32 = 2.0;
const DRAWING_SIZE: f32 = 3.0 * CELL_SIZE + 2.0 * CELL_GAP;
const BLANK_CELL: Color = Color::srgba(0.35, 0.28, 0.2, 0.16);
const CELL_EDGE: Color = Color::srgba(0.23, 0.16, 0.1, 0.7);

fn spawn_plans_button(mut commands: Commands, asset_server: Res<AssetServer>) {
    let skin = Skin::Button(Tone::Blue, crate::ui::kit::ButtonLook::Regular);
    commands
        .spawn((
            Name::new("PlansButton"),
            PlansButton,
            kit_button(&asset_server, Tone::Blue),
            BlocksWorldPointer,
            Node {
                display: Display::None,
                position_type: PositionType::Absolute,
                width: Val::Px(BUTTON_SIZE.x),
                height: Val::Px(BUTTON_SIZE.y),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                padding: UiRect::bottom(Val::Px(4.0)),
                ..default()
            },
        ))
        .insert(skin_image_scaled(&asset_server, skin, BUTTON_CORNER_SCALE))
        .with_child((bold_text(BUTTON_TEXT, BUTTON_TEXT_SIZE), Pickable::IGNORE));
}

fn spawn_plans_panel(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn((
        Name::new("PlansPanel"),
        PlansPanel::default(),
        Node {
            display: Display::None,
            position_type: PositionType::Absolute,
            top: Val::Px(PANEL_TOP),
            right: Val::Px(PANEL_RIGHT),
            width: Val::Px(PANEL_WIDTH),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(7.0),
            padding: UiRect::new(Val::Px(14.0), Val::Px(12.0), Val::Px(10.0), Val::Px(14.0)),
            ..default()
        },
        skin_image_scaled(&asset_server, Skin::Paper, PANEL_CORNER_SCALE),
        Hovered::default(),
        BlocksWorldPointer,
        GlobalZIndex(PANEL_Z),
    ));
}

fn place_plans_button(
    phase: Res<State<RunPhase>>,
    hands: PlanningHands,
    camera: Single<(&Camera, &GlobalTransform), With<MainCamera>>,
    button: Single<(&mut Node, &mut KitButton), With<PlansButton>>,
) {
    let (mut node, mut button) = button.into_inner();
    set_display(&mut node, *phase.get() == RunPhase::Planning);
    set_button_enabled(&mut button, hands.free());
    let (camera, transform) = *camera;
    let rect = board_rect(MAX_SIZE);
    let corner = Vec2::new(rect.min.x, rect.max.y).extend(0.0);
    let Some((viewport, at)) = camera
        .logical_viewport_size()
        .zip(camera.world_to_viewport(transform, corner).ok())
    else {
        return;
    };
    let wanted = at - Vec2::Y * (BUTTON_SIZE.y + BUTTON_LIFT);
    let at = panel_position(wanted, BUTTON_SIZE, viewport).max(Vec2::Y * TOP_BAR_HEIGHT);
    let (left, top) = (Val::Px(at.x), Val::Px(at.y));
    if node.left != left || node.top != top {
        node.left = left;
        node.top = top;
    }
}

fn press_plans_button(
    activate: On<Activate>,
    buttons: Query<&KitButton, With<PlansButton>>,
    mut open: ResMut<OpenPanel>,
) {
    let Ok(button) = buttons.get(activate.event().entity) else {
        return;
    };
    *open = match *open {
        OpenPanel::Plans => OpenPanel::Closed,
        _ if button.enabled => OpenPanel::Plans,
        other => other,
    };
}

fn fill_plans_panel(
    open: Res<OpenPanel>,
    board: Res<Board>,
    balance: Res<Balance>,
    mut panel: Single<&mut PlansPanel>,
) {
    let entries = match *open {
        OpenPanel::Plans => plan_entries(&board, &balance.board.plans),
        _ => Vec::new(),
    };
    panel.set_if_neq(PlansPanel(entries));
}

fn rebuild_plans_panel(
    mut commands: Commands,
    panel: Single<(Entity, &PlansPanel, &mut Node), Changed<PlansPanel>>,
) {
    let (entity, panel, mut node) = panel.into_inner();
    set_display(&mut node, !panel.0.is_empty());
    let mut root = commands.entity(entity);
    root.despawn_children();
    if panel.0.is_empty() {
        return;
    }
    root.with_children(|root| {
        root.spawn(text(BUTTON_TEXT, TITLE_SIZE, INK));
        for entry in &panel.0 {
            spawn_plan_entry(root, entry);
        }
    });
}

fn spawn_plan_entry(root: &mut ChildSpawnerCommands, entry: &PlanEntry) {
    root.spawn(Node {
        column_gap: Val::Px(9.0),
        align_items: AlignItems::Center,
        ..default()
    })
    .with_children(|row| {
        spawn_drawing(row, entry.kind);
        row.spawn(Node {
            flex_direction: FlexDirection::Column,
            flex_shrink: 1.0,
            ..default()
        })
        .with_children(|column| {
            column.spawn(text(entry.title.clone(), NAME_SIZE, INK));
            column.spawn(text(plan_rule(entry.kind), DETAIL_SIZE, MUTED_INK));
            column.spawn(text(entry.bonus.clone(), DETAIL_SIZE, INK));
        });
    });
}

fn spawn_drawing(row: &mut ChildSpawnerCommands, kind: PlanKind) {
    row.spawn(Node {
        width: Val::Px(DRAWING_SIZE),
        height: Val::Px(DRAWING_SIZE),
        flex_shrink: 0.0,
        flex_wrap: FlexWrap::Wrap,
        column_gap: Val::Px(CELL_GAP),
        row_gap: Val::Px(CELL_GAP),
        ..default()
    })
    .with_children(|drawing| {
        for cell in plan_drawing(kind) {
            let (color, edge) = match cell {
                PlanCell::Blank => (BLANK_CELL, 0.0),
                PlanCell::Member => (plan_color(kind), 1.0),
                PlanCell::Middle => (Color::WHITE, 1.0),
            };
            drawing.spawn((
                Node {
                    width: Val::Px(CELL_SIZE),
                    height: Val::Px(CELL_SIZE),
                    border: UiRect::all(Val::Px(edge)),
                    border_radius: BorderRadius::all(Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(color),
                BorderColor::all(CELL_EDGE),
            ));
        }
    });
}

const DEMO_FRAME: u32 = 30;

pub fn demo_board() -> Board {
    use crate::board::influence::UpgradeKind;
    use crate::board::{Construction, ConstructionKind, Lot};
    use ConstructionKind::{Archery, Barracks, Lancery, Market, Monastery, Tower};
    let mut board = Board::new(MAX_SIZE);
    let columns = [
        [Tower, Lancery, Archery, Monastery, Market],
        [Barracks, Barracks, Barracks, Tower, Archery],
    ];
    for (y, row) in (0..).zip(columns) {
        for (x, kind) in (0..).zip(row) {
            board.place(Lot::new(x, y), Construction::at_level(kind, 2));
        }
    }
    let upper = [
        ((0, 2), Barracks),
        ((2, 2), Tower),
        ((1, 3), Archery),
        ((3, 3), Lancery),
        ((4, 2), Lancery),
        ((3, 1), Lancery),
        ((2, 4), Market),
        ((2, 3), Lancery),
        ((3, 2), Archery),
    ];
    for ((x, y), kind) in upper {
        board.place(Lot::new(x, y), Construction::at_level(kind, 2));
    }
    board.place_upgrade(Lot::new(1, 2), UpgradeKind::Forge);
    board
}

fn run_plans_demo(mut frame: Local<u32>, mut board: ResMut<Board>, mut open: ResMut<OpenPanel>) {
    *frame += 1;
    if *frame != DEMO_FRAME {
        return;
    }
    let terrains = board.terrains().collect();
    *board = demo_board();
    board.set_terrains(terrains);
    *open = OpenPanel::Plans;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::plans::formed_kinds;
    use crate::ui::action_panel::OpenPanel;

    #[test]
    fn the_guide_writes_the_bonus_of_each_plan_with_its_level() {
        let balance = PlanBalance::default();
        let mut board = Board::starting();
        let bonuses = |board: &Board| -> Vec<String> {
            plan_entries(board, &balance)
                .into_iter()
                .map(|entry| entry.bonus)
                .collect()
        };
        assert_eq!(
            bonuses(&board),
            vec![
                "+40% de dano (Monastério: +40% de cura)",
                "+40% de vida (Torre: +40% de dano)",
                "A do meio luta 2 níveis acima",
                "A Melhoria do meio conta 2 vezes",
            ]
        );
        for kind in PlanKind::ALL {
            board.raise_plan(kind);
        }
        assert_eq!(
            bonuses(&board),
            vec![
                "+60% de dano (Monastério: +60% de cura)",
                "+60% de vida (Torre: +60% de dano)",
                "A do meio luta 3 níveis acima",
                "A Melhoria do meio conta 3 vezes",
            ]
        );
        assert_eq!(plan_entries(&board, &balance)[0].title, "Fileira +1");
    }

    #[test]
    fn the_demo_board_forms_the_four_plans() {
        assert_eq!(formed_kinds(&demo_board()).len(), PlanKind::COUNT);
    }

    #[test]
    fn the_guide_is_a_panel_like_the_others() {
        assert!(OpenPanel::Plans.is_open());
        assert_eq!(OpenPanel::Plans.construction(), None);
    }
}
