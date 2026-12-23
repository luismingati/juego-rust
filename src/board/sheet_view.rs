use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::board::multipliers::RunState;
use crate::board::sheet::{BattleTally, LotSheet, SheetLayer, battle_lot_sheet, fighting_figures};
use crate::board::stance::{stance, stance_note};
use crate::board::terrain::arriving_lot_at;
use crate::board::tower_doctrines::HeatedAim;
use crate::board::view::{ChooseLotHighlights, LotHighlights, PaintLotHighlights};
use crate::board::{Board, BoardBuilding, Lot, lot_at};
use crate::cards::decrees::Decrees;
use crate::core::balance::Balance;
use crate::economy::Treasury;
use crate::economy::hoard::{Hoard, hoard_in_effect};
use crate::meta::loadout::RunLoadout;
use crate::rounds::audience::marks::{promise_note, promises_at};
use crate::rounds::audience::seer::{SeerMarks, seer_day};
use crate::rounds::audience::visitors::PactBalance;
use crate::rounds::embargo::TodaysEmbargo;
use crate::rounds::{RoundState, RunPhase};
use crate::ui::action_panel::OpenPanel;
use crate::ui::hand_view::HandSelection;
use crate::ui::kit::{INK, MUTED_INK, hint_plate, set_display, set_text, text};
use crate::ui::move_view::MoveGrab;
use crate::ui::pointer::{FallbackCursor, PointerOverUi, WorldInput, cursor_world};
use crate::units::kills::Bloodthirst;
use crate::world::camera::MainCamera;

pub struct SheetViewPlugin;

impl Plugin for SheetViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SheetHover>()
            .add_systems(Startup, spawn_sheet_panel)
            .add_systems(
                Update,
                (
                    track_sheet_hover,
                    highlight_sheet_lots
                        .after(ChooseLotHighlights)
                        .before(PaintLotHighlights),
                    show_sheet_panel,
                )
                    .chain()
                    .after(WorldInput),
            );
        if std::env::var("JUEGO_SCREENSHOT").is_ok() {
            match std::env::var("JUEGO_DEMO").as_deref() {
                Ok("sheet") => {
                    app.add_systems(Update, run_sheet_demo);
                }
                Ok("sheet-building") => {
                    app.add_systems(Update, run_building_sheet_demo);
                }
                Ok("multipliers") => {
                    app.add_systems(Update, run_multipliers_demo);
                }
                Ok("troop-cap") => {
                    app.add_systems(Update, run_troop_cap_demo);
                }
                Ok("growth") => {
                    app.add_systems(Update, run_growth_demo);
                }
                _ => {}
            }
        }
    }
}

pub const SHEET_DELAY_SECS: f32 = 0.3;

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct SheetHover {
    pub lot: Option<Lot>,
    pub since: f32,
}

pub fn hover_step(previous: SheetHover, lot: Option<Lot>, now: f32) -> SheetHover {
    if previous.lot == lot {
        previous
    } else {
        SheetHover { lot, since: now }
    }
}

pub fn sheet_lot(hover: SheetHover, now: f32) -> Option<Lot> {
    hover.lot.filter(|_| now - hover.since >= SHEET_DELAY_SECS)
}

pub fn sheet_allowed(phase: RunPhase, selecting: bool, ordering: bool, over_ui: bool) -> bool {
    matches!(phase, RunPhase::Planning | RunPhase::Battle) && !selecting && !ordering && !over_ui
}

#[derive(SystemParam)]
struct Cursor<'w, 's> {
    window: Single<'w, 's, &'static Window, With<PrimaryWindow>>,
    camera: Single<'w, 's, (&'static Camera, &'static GlobalTransform), With<MainCamera>>,
    fallback: Res<'w, FallbackCursor>,
}

impl Cursor<'_, '_> {
    fn lot(&self, board: &Board, phase: RunPhase) -> Option<Lot> {
        let (camera, transform) = *self.camera;
        let at = cursor_world(&self.window, camera, transform).or(self.fallback.0)?;
        lot_at(board.size(), at).or_else(|| {
            let planning = phase == RunPhase::Planning;
            planning.then(|| arriving_lot_at(board, at)).flatten()
        })
    }
}

#[derive(SystemParam)]
struct SheetGate<'w> {
    phase: Res<'w, State<RunPhase>>,
    selection: Res<'w, HandSelection>,
    grab: Res<'w, MoveGrab>,
    panel: Res<'w, OpenPanel>,
    over_ui: Res<'w, PointerOverUi>,
}

impl SheetGate<'_> {
    fn open(&self) -> bool {
        sheet_allowed(
            *self.phase.get(),
            self.selection.0.is_some(),
            self.grab.from.is_some() || self.panel.is_open(),
            self.over_ui.0,
        )
    }
}

fn track_sheet_hover(
    time: Res<Time<Real>>,
    gate: SheetGate,
    board: Res<Board>,
    cursor: Cursor,
    mut hover: ResMut<SheetHover>,
) {
    let lot = cursor
        .lot(&board, *gate.phase.get())
        .filter(|_| gate.open());
    let wanted = hover_step(*hover, lot, time.elapsed_secs());
    if *hover != wanted {
        *hover = wanted;
    }
}

#[derive(SystemParam)]
struct SheetSource<'w, 's> {
    hover: Res<'w, SheetHover>,
    time: Res<'w, Time<Real>>,
    board: Res<'w, Board>,
    run: RunState<'w>,
    balance: Res<'w, Balance>,
    embargo: TodaysEmbargo<'w>,
    thirst: Res<'w, Bloodthirst>,
    loadout: Res<'w, RunLoadout>,
    treasury: Res<'w, Treasury>,
    hoard: Res<'w, Hoard>,
    phase: Res<'w, State<RunPhase>>,
    towers: Query<'w, 's, (&'static BoardBuilding, &'static HeatedAim)>,
}

impl SheetSource<'_, '_> {
    fn gold(&self) -> u32 {
        hoard_in_effect(*self.phase.get(), self.treasury.gold, self.hoard.gold)
    }

    fn heat(&self, lot: Lot) -> f32 {
        self.towers
            .iter()
            .find(|(building, _)| building.lot == lot)
            .map_or(0.0, |(_, aim)| aim.built_up())
    }

    fn note(&self) -> Option<String> {
        let (lot, embargo) = (self.hover.lot?, self.embargo.get());
        let note = stance_note(&self.board, lot, embargo)?;
        if stance(&self.board, lot, embargo).is_silent() {
            return Some(note);
        }
        let figures = fighting_figures(
            &self.board,
            self.run.sources(),
            lot,
            &self.balance,
            &self.loadout,
            self.gold(),
            embargo,
        )?;
        Some(format!("{note} ({})", figures.text()))
    }

    fn lot(&self) -> Option<Lot> {
        sheet_lot(*self.hover, self.time.elapsed_secs())
    }

    fn shown(&self) -> Option<LotSheet> {
        self.lot().and_then(|lot| {
            battle_lot_sheet(
                &self.board,
                self.run.sources(),
                lot,
                &self.balance,
                &self.loadout,
                self.gold(),
                BattleTally {
                    kills: self.thirst.kills(lot),
                    heat: self.heat(lot),
                },
            )
        })
    }
}

type SheetContent = (Vec<String>, Vec<SheetLayer>);

fn with_note(sheet: &LotSheet, note: Option<String>) -> SheetContent {
    let mut lines = sheet.lines();
    let mut layers = sheet.layers();
    if let Some(note) = note {
        lines.insert(1, note);
        layers.insert(1, SheetLayer::Multiplier);
    }
    (lines, layers)
}

pub fn with_promises(sheet: Option<SheetContent>, notes: Vec<String>) -> Option<SheetContent> {
    if notes.is_empty() {
        return sheet;
    }
    let (mut lines, mut layers) = sheet.unwrap_or_else(|| {
        (
            vec!["Marca da Vidente".to_string()],
            vec![SheetLayer::Title],
        )
    });
    layers.splice(1..1, vec![SheetLayer::Sum; notes.len()]);
    lines.splice(1..1, notes);
    Some((lines, layers))
}

#[derive(SystemParam)]
struct Prophecy<'w> {
    marks: Res<'w, SeerMarks>,
    round: Res<'w, RoundState>,
}

impl Prophecy<'_> {
    fn notes(&self, lot: Lot, pacts: &PactBalance) -> Vec<String> {
        let day = seer_day(pacts.seer_position, &self.round);
        promises_at(&self.marks, lot)
            .into_iter()
            .map(|promise| promise_note(promise, day, self.round.round, pacts))
            .collect()
    }
}

fn highlight_sheet_lots(source: SheetSource, mut highlights: ResMut<LotHighlights>) {
    let Some(sheet) = source.shown() else {
        return;
    };
    let wanted = LotHighlights {
        area: sheet.area().to_vec(),
        marked: sheet.marked().to_vec(),
        ..default()
    };
    if *highlights != wanted {
        *highlights = wanted;
    }
}

#[derive(Component)]
struct SheetPanel;

#[derive(Component)]
struct SheetPlate;

#[derive(Component)]
struct SheetLine(usize);

const PANEL_TOP: f32 = 140.0;
const PANEL_Z: i32 = 1;
const TITLE_SIZE: f32 = 20.0;
const DETAIL_SIZE: f32 = 16.0;

pub fn missing_lines(spawned: usize, needed: usize) -> std::ops::Range<usize> {
    spawned..needed.max(spawned)
}

const MULTIPLIER_INK: Color = Color::srgb(0.16, 0.3, 0.55);

pub fn layer_ink(layer: SheetLayer) -> Color {
    match layer {
        SheetLayer::Title => INK,
        SheetLayer::Sum => MUTED_INK,
        SheetLayer::Multiplier => MULTIPLIER_INK,
    }
}

fn line_size(index: usize) -> f32 {
    match index {
        0 => TITLE_SIZE,
        _ => DETAIL_SIZE,
    }
}

fn sheet_line(index: usize) -> impl Bundle {
    (
        SheetLine(index),
        text("", line_size(index), MUTED_INK),
        Pickable::IGNORE,
    )
}

fn spawn_sheet_panel(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands
        .spawn((
            Name::new("SheetPanel"),
            SheetPanel,
            Node {
                display: Display::None,
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                top: Val::Px(PANEL_TOP),
                justify_content: JustifyContent::Center,
                ..default()
            },
            GlobalZIndex(PANEL_Z),
            Pickable::IGNORE,
        ))
        .with_children(|panel| {
            panel
                .spawn((hint_plate(&asset_server), SheetPlate, Pickable::IGNORE))
                .insert(Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(2.0),
                    padding: UiRect::new(Val::Px(16.0), Val::Px(16.0), Val::Px(7.0), Val::Px(9.0)),
                    ..default()
                });
        });
}

fn show_sheet_panel(
    mut commands: Commands,
    source: SheetSource,
    prophecy: Prophecy,
    plates: Query<Entity, With<SheetPlate>>,
    mut panels: Query<&mut Node, With<SheetPanel>>,
    mut lines: Query<(&SheetLine, &mut Text, &mut TextColor, &mut Node), Without<SheetPanel>>,
) {
    let content = source.lot().and_then(|lot| {
        let sheet = source.shown().map(|sheet| with_note(&sheet, source.note()));
        with_promises(sheet, prophecy.notes(lot, &source.balance.pacts))
    });
    for mut panel in &mut panels {
        set_display(&mut panel, content.is_some());
    }
    let Some((content, layers)) = content else {
        return;
    };
    for plate in &plates {
        for index in missing_lines(lines.iter().count(), content.len()) {
            commands.spawn((sheet_line(index), ChildOf(plate)));
        }
    }
    for (line, mut text, mut color, mut node) in &mut lines {
        let wanted = content.get(line.0);
        set_display(&mut node, wanted.is_some());
        set_text(&mut text, wanted.cloned().unwrap_or_default());
        let ink = layer_ink(layers.get(line.0).copied().unwrap_or(SheetLayer::Sum));
        if color.0 != ink {
            color.0 = ink;
        }
    }
}

const DEMO_FRAME: u32 = 30;
const DEMO_UPGRADE: Lot = Lot::new(1, 0);

fn run_sheet_demo(
    mut frame: Local<u32>,
    mut board: ResMut<Board>,
    mut fallback: ResMut<FallbackCursor>,
) {
    use crate::board::influence::UpgradeKind;
    use crate::board::{Construction, ConstructionKind, lot_center};
    *frame += 1;
    if *frame != DEMO_FRAME {
        return;
    }
    board.place_upgrade(DEMO_UPGRADE, UpgradeKind::Forge);
    board.place(Lot::new(0, 0), Construction::new(ConstructionKind::Archery));
    board.place(Lot::new(2, 0), Construction::new(ConstructionKind::Market));
    board.place(Lot::new(0, 1), Construction::new(ConstructionKind::Lancery));
    fallback.0 = Some(lot_center(board.size(), DEMO_UPGRADE));
}

const DEMO_BUILDING: Lot = Lot::new(1, 1);

fn run_building_sheet_demo(
    mut frame: Local<u32>,
    mut board: ResMut<Board>,
    mut decrees: ResMut<Decrees>,
    mut fallback: ResMut<FallbackCursor>,
) {
    use crate::board::influence::UpgradeKind;
    use crate::board::{Construction, ConstructionKind, lot_center};
    use crate::cards::decrees::Decree;
    *frame += 1;
    if *frame != DEMO_FRAME {
        return;
    }
    board.place(
        DEMO_BUILDING,
        Construction::at_level(ConstructionKind::Barracks, 2),
    );
    board.place_upgrade(Lot::new(0, 1), UpgradeKind::Forge);
    board.place_upgrade(Lot::new(2, 1), UpgradeKind::Forge);
    board.place_upgrade(Lot::new(0, 0), UpgradeKind::Altar);
    board.place(Lot::new(1, 0), Construction::new(ConstructionKind::House));
    decrees.enact(Decree::Recruitment);
    decrees.enact(Decree::Fury);
    fallback.0 = Some(lot_center(board.size(), DEMO_BUILDING));
}

fn run_multipliers_demo(
    mut frame: Local<u32>,
    mut board: ResMut<Board>,
    mut decrees: ResMut<Decrees>,
    mut fallback: ResMut<FallbackCursor>,
) {
    use crate::board::influence::UpgradeKind;
    use crate::board::{Construction, ConstructionKind, lot_center};
    use crate::cards::decrees::Decree;
    *frame += 1;
    if *frame != DEMO_FRAME {
        return;
    }
    board.place(
        DEMO_BUILDING,
        Construction::at_level(ConstructionKind::Barracks, 2),
    );
    board.place_upgrade(Lot::new(0, 1), UpgradeKind::Arsenal);
    board.place_upgrade(Lot::new(2, 1), UpgradeKind::Arsenal);
    board.place_upgrade(Lot::new(1, 0), UpgradeKind::Forge);
    board.place_upgrade(Lot::new(1, 2), UpgradeKind::Wall);
    board.place(Lot::new(0, 0), Construction::new(ConstructionKind::Tower));
    decrees.enact(Decree::GreatWork);
    decrees.enact(Decree::Fury);
    fallback.0 = Some(lot_center(board.size(), DEMO_BUILDING));
}

const DEMO_SQUAD: u32 = 130;

fn run_troop_cap_demo(
    mut frame: Local<u32>,
    mut balance: ResMut<Balance>,
    mut board: ResMut<Board>,
    mut fallback: ResMut<FallbackCursor>,
) {
    use crate::board::influence::UpgradeKind;
    use crate::board::{Construction, ConstructionKind, lot_center};
    *frame += 1;
    if *frame != DEMO_FRAME {
        return;
    }
    balance.board.squad_sizes = [DEMO_SQUAD; 3];
    board.place(Lot::new(0, 0), Construction::new(ConstructionKind::Archery));
    board.place(Lot::new(2, 0), Construction::new(ConstructionKind::Lancery));
    board.place(
        Lot::new(2, 2),
        Construction::new(ConstructionKind::Barracks),
    );
    board.place_upgrade(Lot::new(1, 0), UpgradeKind::Forge);
    fallback.0 = Some(lot_center(board.size(), DEMO_BUILDING));
}

const DEMO_ARENA_KILLS: u32 = 237;
const DEMO_HELD_WAVES: u32 = 14;
const DEMO_CAPPED_SPOILS: u32 = 9;

fn run_growth_demo(
    mut frame: Local<u32>,
    mut board: ResMut<Board>,
    mut decrees: ResMut<Decrees>,
    mut fallback: ResMut<FallbackCursor>,
) {
    use crate::board::influence::UpgradeKind;
    use crate::board::{Construction, ConstructionKind, lot_center};
    use crate::cards::decrees::Decree;
    *frame += 1;
    if *frame != DEMO_FRAME {
        return;
    }
    let arena = Lot::new(0, 1);
    board.place(
        DEMO_BUILDING,
        Construction::at_level(ConstructionKind::Barracks, 2),
    );
    board.place_upgrade(arena, UpgradeKind::Arena);
    board.feed_upgrade(arena, DEMO_ARENA_KILLS);
    board.place(Lot::new(0, 0), Construction::new(ConstructionKind::Tower));
    for (decree, triggers) in [
        (Decree::WarChronicle, DEMO_HELD_WAVES),
        (Decree::RoyalBank, DEMO_CAPPED_SPOILS),
    ] {
        decrees.enact(decree);
        for _ in 0..triggers {
            decrees.grow(decree);
        }
    }
    fallback.0 = Some(lot_center(board.size(), DEMO_BUILDING));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_promises_follow_the_title_and_open_the_sheet_of_an_empty_lot() {
        let note = "Vidente".to_string();
        assert_eq!(with_promises(None, Vec::new()), None);
        assert_eq!(
            with_promises(None, vec![note.clone()]),
            Some((
                vec!["Marca da Vidente".to_string(), note.clone()],
                vec![SheetLayer::Title, SheetLayer::Sum]
            ))
        );
        let sheet = (
            vec!["Arquearia".to_string(), "dano".to_string()],
            vec![SheetLayer::Title, SheetLayer::Multiplier],
        );
        assert_eq!(
            with_promises(Some(sheet), vec![note.clone()]),
            Some((
                vec!["Arquearia".to_string(), note, "dano".to_string()],
                vec![SheetLayer::Title, SheetLayer::Sum, SheetLayer::Multiplier]
            ))
        );
    }

    #[test]
    fn the_multipliers_are_inked_apart_from_the_summed_bonuses() {
        assert_ne!(
            layer_ink(SheetLayer::Multiplier),
            layer_ink(SheetLayer::Sum)
        );
        assert_ne!(
            layer_ink(SheetLayer::Multiplier),
            layer_ink(SheetLayer::Title)
        );
    }

    #[test]
    fn the_sheet_waits_a_moment_on_the_same_lot() {
        let lot = Lot::new(1, 1);
        let hover = hover_step(SheetHover::default(), Some(lot), 1.0);
        assert_eq!(sheet_lot(hover, 1.1), None);
        let still = hover_step(hover, Some(lot), 1.2);
        assert_eq!(sheet_lot(still, 1.35), Some(lot));
    }

    #[test]
    fn moving_to_another_lot_restarts_the_wait() {
        let first = hover_step(SheetHover::default(), Some(Lot::new(0, 0)), 0.0);
        let second = hover_step(first, Some(Lot::new(1, 0)), 0.5);
        assert_eq!(sheet_lot(second, 0.6), None);
        assert_eq!(sheet_lot(second, 0.85), Some(Lot::new(1, 0)));
    }

    #[test]
    fn leaving_the_lot_closes_the_sheet() {
        let shown = hover_step(SheetHover::default(), Some(Lot::new(0, 0)), 0.0);
        assert_eq!(sheet_lot(shown, 1.0), Some(Lot::new(0, 0)));
        let gone = hover_step(shown, None, 1.0);
        assert_eq!(sheet_lot(gone, 2.0), None);
    }

    #[test]
    fn the_panel_grows_to_fit_every_line_of_the_sheet() {
        assert_eq!(missing_lines(0, 3), 0..3);
        assert_eq!(missing_lines(12, 15), 12..15);
        assert!(missing_lines(5, 3).is_empty());
    }

    #[test]
    fn the_sheet_only_opens_in_planning_or_battle_with_free_hands() {
        assert!(sheet_allowed(RunPhase::Planning, false, false, false));
        assert!(sheet_allowed(RunPhase::Battle, false, false, false));
        assert!(!sheet_allowed(RunPhase::Spoils, false, false, false));
        assert!(!sheet_allowed(RunPhase::Planning, true, false, false));
        assert!(!sheet_allowed(RunPhase::Planning, false, true, false));
        assert!(!sheet_allowed(RunPhase::Battle, false, false, true));
    }
}
