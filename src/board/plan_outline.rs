use bevy::prelude::*;

use crate::board::construction_panel::DemolishPrompt;
use crate::board::plans::{FormedPlan, PlanChanges, PlanKind, foresee, formed_plans, plan_changes};
use crate::board::sheet_view::{SheetHover, sheet_lot};
use crate::board::{Board, Construction, ConstructionKind, LOT_SIZE, Lot, lot_center};
use crate::cards::decrees::{Decree, Decrees};
use crate::cards::fusions::{Fusion, FusionHint, FusionSight, PlanHint};
use crate::cards::hand::Hand;
use crate::cards::reserve::{CardSource, Reserve};
use crate::cards::{CardId, lay_card, lot_refusal};
use crate::economy::Treasury;
use crate::meta::profile::Profile;
use crate::rounds::RunPhase;
use crate::ui::action_panel::OpenPanel;
use crate::ui::hand_view::{HandSelection, LEGENDARY_PURPLE, fusion_note};
use crate::ui::move_view::{Carried, Cursor, MoveGrab};
use crate::ui::pointer::{FallbackCursor, WorldInput};

pub struct PlanOutlinePlugin;

impl Plugin for PlanOutlinePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlanOutlines>()
            .init_resource::<FreshPlans>()
            .add_systems(
                Update,
                (
                    remember_fresh_plans,
                    choose_plan_outlines,
                    draw_plan_outlines,
                )
                    .chain()
                    .after(WorldInput),
            );
        if std::env::var("JUEGO_SCREENSHOT").is_ok() {
            match std::env::var("JUEGO_DEMO").as_deref() {
                Ok("plan-preview") => {
                    app.add_systems(Update, run_plan_preview_demo);
                }
                Ok("row-hint") => {
                    app.add_systems(Update, run_row_hint_demo);
                }
                _ => {}
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutlineStroke {
    Solid,
    Dashed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanOutline {
    pub kind: PlanKind,
    pub lots: Vec<Lot>,
    pub stroke: OutlineStroke,
    pub label: Option<String>,
    pub completes_fusion: bool,
}

impl PlanOutline {
    fn standing(plan: FormedPlan) -> Self {
        Self {
            kind: plan.kind,
            lots: plan.lots,
            stroke: OutlineStroke::Solid,
            label: None,
            completes_fusion: false,
        }
    }

    fn labelled(plan: FormedPlan, stroke: OutlineStroke, label: String) -> Self {
        Self {
            stroke,
            label: Some(label),
            ..Self::standing(plan)
        }
    }

    fn forming(plan: FormedPlan, hint: PlanHint) -> Self {
        let formed = format!("Forma {}", plan.kind.name());
        let label = match fusion_note(hint.known.map(FusionHint::CombinesWith)) {
            Some(note) => format!("{formed}\n{note}"),
            None => formed,
        };
        Self {
            completes_fusion: hint.completes,
            ..Self::labelled(plan, OutlineStroke::Solid, label)
        }
    }

    fn label_color(&self) -> Color {
        match self.completes_fusion {
            true => FUSION_LABEL,
            false => plan_color(self.kind),
        }
    }

    fn color(&self) -> Color {
        match self.completes_fusion {
            true => LEGENDARY_PURPLE,
            false => plan_color(self.kind),
        }
    }
}

pub fn foreseen_outlines(
    changes: PlanChanges,
    hint: impl Fn(PlanKind) -> PlanHint,
) -> Vec<PlanOutline> {
    let broken = changes.broken.into_iter().map(|plan| {
        let label = format!("Desfaz {}", plan.kind.name());
        PlanOutline::labelled(plan, OutlineStroke::Dashed, label)
    });
    let formed = changes.formed.into_iter().map(|plan| {
        let hint = hint(plan.kind);
        PlanOutline::forming(plan, hint)
    });
    let resized = changes.resized.into_iter().map(|change| {
        let label = format!(
            "{} de {} para {}",
            change.after.kind.name(),
            change.before.lots.len(),
            change.after.lots.len()
        );
        PlanOutline::labelled(change.after, OutlineStroke::Solid, label)
    });
    broken.chain(formed).chain(resized).collect()
}

pub fn standing_outlines(
    board: &Board,
    guide_open: bool,
    inspected: Option<Lot>,
    fresh: &[FormedPlan],
) -> Vec<PlanOutline> {
    formed_plans(board)
        .into_iter()
        .filter(|plan| {
            guide_open
                || inspected.is_some_and(|lot| plan.lots.contains(&lot))
                || fresh.contains(plan)
        })
        .map(PlanOutline::standing)
        .collect()
}

pub fn plan_color(kind: PlanKind) -> Color {
    match kind {
        PlanKind::Row => Color::srgb(1.0, 0.48, 0.18),
        PlanKind::Square => Color::srgb(0.21, 0.82, 0.91),
        PlanKind::Garrison => Color::srgb(1.0, 0.37, 0.66),
        PlanKind::Courtyard => Color::srgb(0.95, 0.89, 0.23),
    }
}

const STROKE_WIDTH: f32 = 6.0;
const HALO_WIDTH: f32 = 3.0;
const HALO_COLOR: Color = Color::srgba(0.05, 0.05, 0.1, 0.65);
const FIRST_INSET: f32 = 5.0;
const INSET_STEP: f32 = 9.0;
const DASH_LENGTH: f32 = 18.0;
const DASH_GAP: f32 = 12.0;
const OUTLINE_Z: f32 = 20.0;
const FRESH_SECS: f32 = 1.6;
const LABEL_SIZE: f32 = 22.0;
const LABEL_HEIGHT: f32 = 34.0;
const LABEL_CHAR_WIDTH: f32 = 12.5;
const LABEL_PADDING: f32 = 20.0;
const LABEL_BACK: Color = Color::srgba(0.07, 0.07, 0.1, 0.88);
const LABEL_Z: f32 = 21.0;
const FUSION_LABEL: Color = Color::srgb(0.86, 0.66, 1.0);

fn inset(kind: PlanKind) -> f32 {
    FIRST_INSET + INSET_STEP * kind as usize as f32
}

const SIDES: [(IVec2, IVec2); 4] = [
    (IVec2::new(0, 1), IVec2::new(1, 0)),
    (IVec2::new(1, 0), IVec2::new(0, -1)),
    (IVec2::new(0, -1), IVec2::new(-1, 0)),
    (IVec2::new(-1, 0), IVec2::new(0, 1)),
];

fn corner_reach(inside: bool, inset: f32) -> f32 {
    LOT_SIZE / 2.0 + if inside { inset } else { -inset }
}

pub fn outline_strokes(size: UVec2, lots: &[Lot], inset: f32) -> Vec<(Vec2, Vec2)> {
    let holds = |cell: IVec2| {
        lots.iter()
            .any(|lot| lot.x as i32 == cell.x && lot.y as i32 == cell.y)
    };
    let mut strokes = Vec::new();
    for lot in lots {
        let cell = IVec2::new(lot.x as i32, lot.y as i32);
        let center = lot_center(size, *lot);
        for (out, along) in SIDES {
            if holds(cell + out) {
                continue;
            }
            let middle = center + out.as_vec2() * (LOT_SIZE / 2.0 - inset);
            let end = |toward: IVec2| {
                let reach = match (holds(cell + toward), holds(cell + toward + out)) {
                    (true, false) => LOT_SIZE / 2.0,
                    (true, true) => corner_reach(true, inset),
                    (false, _) => corner_reach(false, inset),
                };
                middle + toward.as_vec2() * reach
            };
            strokes.push((end(-along), end(along)));
        }
    }
    strokes
}

pub fn dashes(from: Vec2, to: Vec2) -> Vec<(Vec2, Vec2)> {
    let span = to - from;
    let length = span.length();
    let along = span.normalize_or_zero();
    let mut start = 0.0;
    let mut pieces = Vec::new();
    while start < length {
        let end = (start + DASH_LENGTH).min(length);
        pieces.push((from + along * start, from + along * end));
        start = end + DASH_GAP;
    }
    pieces
}

pub fn stroke_box(from: Vec2, to: Vec2, width: f32) -> (Vec2, Vec2) {
    let span = (to - from).abs();
    ((from + to) / 2.0, span + Vec2::splat(width))
}

fn label_height(label: &str) -> f32 {
    LABEL_HEIGHT * label.lines().count().max(1) as f32
}

pub fn label_spots(size: UVec2, outlines: &[PlanOutline]) -> Vec<Vec2> {
    let mut taken: Vec<(Vec2, f32)> = Vec::new();
    let labelled = outlines
        .iter()
        .filter_map(|outline| Some((outline, label_height(outline.label.as_ref()?))));
    for (outline, height) in labelled {
        let centers = || outline.lots.iter().map(|lot| lot_center(size, *lot));
        let bottom = centers().map(|at| at.y).fold(f32::MAX, f32::min);
        let west = centers().map(|at| at.x).fold(f32::MAX, f32::min);
        let east = centers().map(|at| at.x).fold(f32::MIN, f32::max);
        let mut spot = Vec2::new((west + east) / 2.0, bottom - LOT_SIZE / 2.0 + height / 2.0);
        while taken
            .iter()
            .any(|(other, tall)| (other.y - spot.y).abs() < (tall + height) / 2.0)
        {
            spot.y += LABEL_HEIGHT;
        }
        taken.push((spot, height));
    }
    taken.into_iter().map(|(spot, _)| spot).collect()
}

#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct PlanOutlines(pub Vec<PlanOutline>);

#[derive(Resource, Clone, Debug, Default, PartialEq)]
struct FreshPlans {
    plans: Vec<FormedPlan>,
    until: f32,
}

impl FreshPlans {
    fn shown(&self, now: f32) -> &[FormedPlan] {
        match now < self.until {
            true => &self.plans,
            false => &[],
        }
    }
}

fn remember_fresh_plans(
    board: Res<Board>,
    time: Res<Time<Real>>,
    mut previous: Local<Option<Board>>,
    mut fresh: ResMut<FreshPlans>,
) {
    if !board.is_changed() {
        return;
    }
    if let Some(before) = previous.as_ref() {
        let formed = plan_changes(before, &board).formed;
        if !formed.is_empty() {
            *fresh = FreshPlans {
                plans: formed,
                until: time.elapsed_secs() + FRESH_SECS,
            };
        }
    }
    *previous = Some(board.clone());
}

fn played_changes(
    board: &Board,
    selection: &HandSelection,
    hand: &Hand,
    reserve: &Reserve,
    hovered: Option<Lot>,
) -> Option<PlanChanges> {
    let card = selection.0?.card(hand, reserve)?.id;
    let lot = hovered.filter(|lot| lot_refusal(card, Some(*lot), board).is_none())?;
    Some(foresee(board, |next| lay_card(next, card, lot)))
}

fn moved_changes(board: &Board, carried: &Carried, hovered: Option<Lot>) -> Option<PlanChanges> {
    let from = carried.from(hovered)?;
    let to = hovered.filter(|to| carried.accepts(board, from, *to))?;
    Some(foresee(board, |next| {
        next.swap(from, to);
    }))
}

fn demolition_changes(board: &Board, prompt: &DemolishPrompt) -> Option<PlanChanges> {
    let lot = prompt.0?;
    Some(foresee(board, |next| {
        next.clear(lot);
    }))
}

fn choose_plan_outlines(
    phase: Res<State<RunPhase>>,
    board: Res<Board>,
    time: Res<Time<Real>>,
    cards: (Res<HandSelection>, Res<Hand>, Res<Reserve>),
    carried: Carried,
    prompt: Res<DemolishPrompt>,
    cursor: Cursor,
    panel: Res<OpenPanel>,
    hover: Res<SheetHover>,
    fresh: Res<FreshPlans>,
    sight: FusionSight,
    mut outlines: ResMut<PlanOutlines>,
) {
    let now = time.elapsed_secs();
    let (selection, hand, reserve) = &cards;
    let hovered = cursor.lot(&board);
    let wanted = if *phase.get() != RunPhase::Planning {
        Vec::new()
    } else if let Some(changes) = played_changes(&board, selection, hand, reserve, hovered)
        .or_else(|| moved_changes(&board, &carried, hovered))
        .or_else(|| demolition_changes(&board, &prompt))
    {
        foreseen_outlines(changes, |plan| sight.plan_hint(plan, &board))
    } else {
        let inspected = panel.lot().or(sheet_lot(*hover, now));
        let guide_open = *panel == OpenPanel::Plans;
        standing_outlines(&board, guide_open, inspected, fresh.shown(now))
    };
    outlines.set_if_neq(PlanOutlines(wanted));
}

#[derive(Component)]
struct OutlinePiece;

fn draw_plan_outlines(
    mut commands: Commands,
    outlines: Res<PlanOutlines>,
    board: Res<Board>,
    pieces: Query<Entity, With<OutlinePiece>>,
) {
    if !outlines.is_changed() && !board.is_changed() {
        return;
    }
    for piece in &pieces {
        commands.entity(piece).despawn();
    }
    for outline in &outlines.0 {
        draw_outline(&mut commands, board.size(), outline);
    }
    let labels = outlines
        .0
        .iter()
        .filter_map(|outline| Some((outline.label.as_ref()?, outline.label_color())));
    for ((label, color), spot) in labels.zip(label_spots(board.size(), &outlines.0)) {
        draw_label(&mut commands, label, color, spot);
    }
}

fn draw_outline(commands: &mut Commands, size: UVec2, outline: &PlanOutline) {
    let strokes = outline_strokes(size, &outline.lots, inset(outline.kind));
    let strokes: Vec<(Vec2, Vec2)> = match outline.stroke {
        OutlineStroke::Solid => strokes,
        OutlineStroke::Dashed => strokes
            .into_iter()
            .flat_map(|(from, to)| dashes(from, to))
            .collect(),
    };
    let layers = [
        (HALO_COLOR, STROKE_WIDTH + 2.0 * HALO_WIDTH, OUTLINE_Z),
        (outline.color(), STROKE_WIDTH, OUTLINE_Z + 0.5),
    ];
    for (color, width, z) in layers {
        for (from, to) in &strokes {
            let (center, extent) = stroke_box(*from, *to, width);
            commands.spawn((
                Name::new("PlanOutline"),
                OutlinePiece,
                Sprite::from_color(color, extent),
                Transform::from_translation(center.extend(z)),
            ));
        }
    }
}

fn draw_label(commands: &mut Commands, label: &str, color: Color, spot: Vec2) {
    let longest = label.lines().map(|line| line.chars().count()).max();
    let width = longest.unwrap_or(0) as f32 * LABEL_CHAR_WIDTH + LABEL_PADDING;
    commands
        .spawn((
            Name::new("PlanLabel"),
            OutlinePiece,
            Sprite::from_color(LABEL_BACK, Vec2::new(width, label_height(label))),
            Transform::from_translation(spot.extend(LABEL_Z)),
        ))
        .with_child((
            Text2d::new(label),
            TextFont::from_font_size(LABEL_SIZE),
            TextColor(color),
            TextLayout::justify(Justify::Center),
            Transform::from_xyz(0.0, 0.0, 0.1),
        ));
}

const DEMO_FRAME: u32 = 30;
const DEMO_FROM: Lot = Lot::new(1, 0);
const DEMO_TO: Lot = Lot::new(2, 3);

fn demo_board() -> Board {
    use ConstructionKind::{Archery, Barracks, Lancery, Tower};
    let mut board = Board::new(UVec2::new(4, 4));
    let pieces = [
        (Lot::new(0, 0), Tower),
        (DEMO_FROM, Barracks),
        (Lot::new(0, 1), Archery),
        (Lot::new(1, 1), Lancery),
        (Lot::new(0, 3), Barracks),
        (Lot::new(1, 3), Barracks),
    ];
    for (lot, kind) in pieces {
        board.place(lot, Construction::new(kind));
    }
    board
}

fn run_plan_preview_demo(
    mut frame: Local<u32>,
    mut board: ResMut<Board>,
    mut treasury: ResMut<Treasury>,
    mut grab: ResMut<MoveGrab>,
    mut pointer: ResMut<FallbackCursor>,
) {
    *frame += 1;
    if *frame != DEMO_FRAME {
        return;
    }
    let terrains = board.terrains().collect();
    *board = demo_board();
    board.set_terrains(terrains);
    treasury.gold = treasury.gold.max(100);
    grab.from = Some(DEMO_FROM);
    pointer.0 = Some(lot_center(board.size(), DEMO_TO));
}

const ROW_DEMO_CARD_LOT: Lot = Lot::new(2, 1);

fn run_row_hint_demo(
    mut frame: Local<u32>,
    mut board: ResMut<Board>,
    mut decrees: ResMut<Decrees>,
    mut profile: ResMut<Profile>,
    mut hand: ResMut<Hand>,
    mut selection: ResMut<HandSelection>,
    mut pointer: ResMut<FallbackCursor>,
) {
    *frame += 1;
    if *frame != DEMO_FRAME {
        return;
    }
    for x in 0..ROW_DEMO_CARD_LOT.x {
        board.place(
            Lot::new(x, ROW_DEMO_CARD_LOT.y),
            Construction::new(ConstructionKind::Lancery),
        );
    }
    decrees.enact(Decree::Vanguard);
    profile.discover(Fusion::BrothersInArms);
    *hand = Hand::dealt(vec![CardId::Lancery, CardId::Forge, CardId::Market]);
    selection.0 = Some(CardSource::Hand(0));
    pointer.0 = Some(lot_center(board.size(), ROW_DEMO_CARD_LOT));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::plans::tests::sketch;

    fn shown(outlines: &[PlanOutline]) -> Vec<PlanKind> {
        outlines.iter().map(|outline| outline.kind).collect()
    }

    fn foreseen_plain(changes: PlanChanges) -> Vec<PlanOutline> {
        foreseen_outlines(changes, |_| PlanHint::default())
    }

    fn labels(outlines: &[PlanOutline]) -> Vec<&str> {
        outlines
            .iter()
            .filter_map(|outline| outline.label.as_deref())
            .collect()
    }

    #[test]
    fn the_open_guide_outlines_every_plan_and_the_closed_one_only_the_inspected() {
        let board = sketch(&["qqq", "la.", "tm."]);
        let row = PlanKind::Row;
        let square = PlanKind::Square;
        let closed = |lot| shown(&standing_outlines(&board, false, lot, &[]));
        assert_eq!(
            shown(&standing_outlines(&board, true, None, &[])),
            vec![row, square]
        );
        assert!(closed(None).is_empty());
        assert_eq!(closed(Some(Lot::new(2, 2))), vec![row]);
        assert_eq!(closed(Some(Lot::new(0, 0))), vec![square]);
        assert!(closed(Some(Lot::new(2, 0))).is_empty());
    }

    #[test]
    fn a_plan_that_just_formed_glows_until_its_time_ends_or_it_breaks() {
        let board = sketch(&["qqq", "la.", "tm."]);
        let fresh = FreshPlans {
            plans: formed_plans(&board)[..1].to_vec(),
            until: 2.0,
        };
        let glowing =
            |board: &Board, now| shown(&standing_outlines(board, false, None, fresh.shown(now)));
        assert_eq!(glowing(&board, 1.0), vec![PlanKind::Row]);
        assert!(glowing(&board, 2.0).is_empty());
        assert!(glowing(&sketch(&["qq.", "la.", "tm."]), 1.0).is_empty());
    }

    #[test]
    fn the_foresight_says_what_forms_breaks_and_changes_size() {
        let board = sketch(&["...", "tm.", "qq."]);
        let foreseen =
            |change: &dyn Fn(&mut Board)| foreseen_plain(foresee(&board, |next| change(next)));
        let playing = foreseen(&|next| lay_card(next, CardId::Barracks, Lot::new(2, 0)));
        assert_eq!(labels(&playing), vec!["Forma Fileira"]);
        assert_eq!(playing[0].stroke, OutlineStroke::Solid);

        let board = sketch(&["....", "tml.", "qaq."]);
        let trade = foreseen_plain(foresee(&board, |next| {
            next.swap(Lot::new(0, 0), Lot::new(3, 1));
        }));
        assert_eq!(labels(&trade), vec!["Desfaz Praça"]);
        assert_eq!(trade[0].stroke, OutlineStroke::Dashed);

        let board = sketch(&["qqqq"]);
        let shrink = foreseen_plain(foresee(&board, |next| {
            lay_card(next, CardId::Barracks, Lot::new(0, 0));
        }));
        assert!(shrink.is_empty(), "subir o nível não muda Planta");
        let board = sketch(&["qqq."]);
        let grow = foreseen_plain(foresee(&board, |next| {
            lay_card(next, CardId::Barracks, Lot::new(3, 0));
        }));
        assert_eq!(labels(&grow), vec!["Fileira de 3 para 4"]);
    }

    #[test]
    fn the_row_that_completes_a_fusion_turns_purple_and_names_it_only_when_known() {
        let board = sketch(&["...", "...", "qq."]);
        let forming = |hint: PlanHint| {
            let changes = foresee(&board, |next| {
                lay_card(next, CardId::Barracks, Lot::new(2, 0));
            });
            foreseen_outlines(changes, |_| hint).remove(0)
        };
        let glowing = forming(PlanHint {
            completes: true,
            known: None,
        });
        assert_eq!(glowing.color(), LEGENDARY_PURPLE);
        assert_eq!(glowing.label.as_deref(), Some("Forma Fileira"));
        let named = forming(PlanHint {
            completes: false,
            known: Some(Fusion::BrothersInArms),
        });
        assert_eq!(named.color(), plan_color(PlanKind::Row));
        assert_eq!(
            named.label.as_deref(),
            Some("Forma Fileira\nCombina com Irmandade de armas")
        );
        assert_eq!(
            forming(PlanHint::default()).color(),
            plan_color(PlanKind::Row)
        );
    }

    #[test]
    fn a_single_lot_has_four_strokes_that_stay_inside_it() {
        let size = UVec2::new(3, 3);
        let lot = Lot::new(1, 1);
        let strokes = outline_strokes(size, &[lot], 10.0);
        assert_eq!(strokes.len(), 4);
        let reach = LOT_SIZE / 2.0 - 10.0;
        for (from, to) in strokes {
            for point in [from, to] {
                let away = (point - lot_center(size, lot)).abs();
                assert!((away - Vec2::splat(reach)).length() < 1e-3);
            }
        }
    }

    #[test]
    fn the_strokes_of_any_drawing_close_a_loop() {
        let size = UVec2::new(3, 3);
        let drawings = [
            vec![Lot::new(0, 0), Lot::new(1, 0), Lot::new(2, 0)],
            vec![
                Lot::new(1, 1),
                Lot::new(0, 1),
                Lot::new(2, 1),
                Lot::new(1, 0),
                Lot::new(1, 2),
            ],
        ];
        for lots in drawings {
            let strokes = outline_strokes(size, &lots, 8.0);
            for (_, end) in &strokes {
                let next = strokes
                    .iter()
                    .filter(|(start, _)| start.distance(*end) < 1e-2)
                    .count();
                assert_eq!(next, 1, "{end:?} de {lots:?}");
            }
        }
    }

    #[test]
    fn dashes_cover_the_stroke_without_passing_its_end() {
        let pieces = dashes(Vec2::ZERO, Vec2::new(50.0, 0.0));
        assert_eq!(
            pieces,
            vec![
                (Vec2::ZERO, Vec2::new(18.0, 0.0)),
                (Vec2::new(30.0, 0.0), Vec2::new(48.0, 0.0)),
            ]
        );
    }

    #[test]
    fn two_labels_never_share_the_same_spot() {
        let label = |kind| PlanOutline {
            kind,
            lots: vec![Lot::new(0, 0), Lot::new(1, 0)],
            stroke: OutlineStroke::Solid,
            label: Some(String::new()),
            completes_fusion: false,
        };
        let spots = label_spots(
            UVec2::new(3, 3),
            &[label(PlanKind::Row), label(PlanKind::Square)],
        );
        assert!((spots[0].y - spots[1].y).abs() >= LABEL_HEIGHT);
    }

    #[test]
    fn each_plan_has_its_own_color() {
        for (index, kind) in PlanKind::ALL.into_iter().enumerate() {
            for other in &PlanKind::ALL[..index] {
                assert_ne!(plan_color(kind), plan_color(*other));
            }
        }
    }

    #[test]
    fn the_preview_demo_forms_one_plan_and_breaks_another() {
        let board = demo_board();
        let changes = foresee(&board, |next| {
            next.swap(DEMO_FROM, DEMO_TO);
        });
        assert_eq!(
            labels(&foreseen_plain(changes)),
            vec!["Desfaz Praça", "Forma Fileira"]
        );
    }

    #[test]
    fn expanding_and_legendaries_never_change_a_plan() {
        let board = sketch(&["...", "tm.", "qlq"]);
        for (card, lot) in [
            (CardId::Expand, Lot::new(0, 0)),
            (CardId::EternalRain, Lot::new(0, 0)),
        ] {
            assert!(foresee(&board, |next| lay_card(next, card, lot)).is_empty());
        }
    }

    #[test]
    fn confirming_a_demolition_shows_what_breaks_until_it_is_cancelled() {
        let foreseen = |board: &Board, lot| {
            demolition_changes(board, &DemolishPrompt(lot))
                .map(|changes| foreseen_outlines(changes, |_| PlanHint::default()))
                .unwrap_or_default()
        };
        let middle = Some(Lot::new(1, 1));
        let garrison = sketch(&[".q.", "qaq", ".q."]);
        assert_eq!(labels(&foreseen(&garrison, middle)), ["Desfaz Guarnição"]);
        let courtyard = sketch(&[".q.", "lFa", ".t."]);
        assert_eq!(labels(&foreseen(&courtyard, middle)), ["Desfaz Pátio"]);
        let row = sketch(&["....", "...F", "qqqq"]);
        assert_eq!(
            labels(&foreseen(&row, Some(Lot::new(3, 0)))),
            ["Fileira de 4 para 3"]
        );
        assert!(foreseen(&row, Some(Lot::new(3, 1))).is_empty());
        assert!(foreseen(&garrison, None).is_empty());
    }
}
