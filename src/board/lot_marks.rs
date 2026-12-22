use bevy::prelude::*;

use crate::board::plan_outline::{dashes, outline_strokes, plan_color, stroke_box};
use crate::board::plans::{PlanKind, plans_at};
use crate::board::slots::LotSlot;
use crate::board::terrain::{Terrain, coming_terrains};
use crate::board::{Board, Lot, building_base, lot_center};
use crate::cards::CardId;
use crate::cards::hand::Hand;
use crate::cards::reserve::Reserve;
use crate::cards::seals::{Card, effect_copies};
use crate::rounds::RunPhase;
use crate::ui::hand_view::HandSelection;
use crate::world::sprites::y_sort_z;

pub struct LotMarksPlugin;

impl Plugin for LotMarksPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, draw_lot_marks);
        if std::env::var("JUEGO_SCREENSHOT").is_ok()
            && std::env::var("JUEGO_DEMO").as_deref() == Ok("terrains")
        {
            app.add_systems(Update, run_terrains_demo);
        }
    }
}

#[derive(Component)]
struct LotMark;

const MARK_LIFT: f32 = 0.02;
const PIP_SIZE: f32 = 15.0;
const PIP_EDGE: f32 = 2.5;
const PIP_EDGE_COLOR: Color = Color::srgb(0.1, 0.09, 0.14);
const PIPS_PER_ROW: usize = 2;
const ARRIVING_ALPHA: f32 = 0.45;
const ARRIVING_SIZE: f32 = 84.0;
const ARRIVING_EDGE: Color = Color::srgba(1.0, 1.0, 1.0, 0.6);
const ARRIVING_EDGE_WIDTH: f32 = 3.0;
const ARRIVING_INSET: f32 = 6.0;
const ARRIVING_Z: f32 = 3.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TerrainArt {
    pub path: &'static str,
    pub frame: Rect,
}

pub fn terrain_art(terrain: Terrain) -> TerrainArt {
    let (path, [x0, y0, x1, y1]) = match terrain {
        Terrain::Grove => (
            "tiny_swords/Terrain/Resources/Wood/Trees/Tree3.png",
            [51.0, 24.0, 141.0, 170.0],
        ),
        Terrain::GoldVein => (
            "tiny_swords/Terrain/Resources/Gold/Gold Stones/Gold Stone 6.png",
            [17.0, 17.0, 109.0, 98.0],
        ),
        Terrain::Pasture => (
            "tiny_swords/Terrain/Resources/Meat/Sheep/Sheep_Idle.png",
            [41.0, 40.0, 86.0, 84.0],
        ),
    };
    TerrainArt {
        path,
        frame: Rect::new(x0, y0, x1, y1),
    }
}

fn terrain_sprite(asset_server: &AssetServer, terrain: Terrain, size: f32) -> Sprite {
    let art = terrain_art(terrain);
    let extent = art.frame.size();
    Sprite {
        image: asset_server.load(art.path),
        rect: Some(art.frame),
        custom_size: Some(extent * size / extent.max_element()),
        ..default()
    }
}

pub fn plan_pips(count: usize) -> Vec<Vec2> {
    let slot = LotSlot::Plan.rect();
    let step = slot.width() - PIP_SIZE;
    (0..count)
        .map(|index| {
            let cell = Vec2::new((index % PIPS_PER_ROW) as f32, (index / PIPS_PER_ROW) as f32);
            slot.min + Vec2::splat(PIP_SIZE / 2.0) + cell * step
        })
        .collect()
}

pub fn plan_kinds_at(board: &Board, lot: Lot) -> Vec<PlanKind> {
    let mut kinds: Vec<PlanKind> = plans_at(board, lot).iter().map(|plan| plan.kind).collect();
    kinds.dedup();
    kinds
}

fn draw_lot_marks(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    board: Res<Board>,
    phase: Res<State<RunPhase>>,
    (selection, hand, reserve): (Res<HandSelection>, Res<Hand>, Res<Reserve>),
    marks: Query<Entity, With<LotMark>>,
) {
    if !board.is_changed() && !phase.is_changed() && !selection.is_changed() {
        return;
    }
    for mark in &marks {
        commands.entity(mark).despawn();
    }
    for lot in board.lots() {
        draw_terrain(&mut commands, &asset_server, &board, lot);
        draw_pips(&mut commands, &board, lot);
    }
    if *phase.get() == RunPhase::Planning {
        let chosen = selection.0.and_then(|source| source.card(&hand, &reserve));
        for (lot, terrain) in coming_terrains(&board, foreseen_expansions(chosen)) {
            draw_arriving(&mut commands, &asset_server, &board, lot, terrain);
        }
    }
}

fn foreseen_expansions(chosen: Option<Card>) -> u32 {
    chosen
        .filter(|card| card.id == CardId::Expand)
        .map_or(1, |card| effect_copies(card.seal))
}

fn over_the_building(board: &Board, lot: Lot) -> f32 {
    y_sort_z(building_base(board.size(), lot).y) + MARK_LIFT
}

fn draw_terrain(commands: &mut Commands, asset_server: &AssetServer, board: &Board, lot: Lot) {
    let Some(terrain) = board.terrain(lot) else {
        return;
    };
    let at = lot_center(board.size(), lot) + LotSlot::Terrain.center();
    let size = LotSlot::Terrain.rect().width();
    commands.spawn((
        Name::new("LotTerrain"),
        LotMark,
        LotSlot::Terrain,
        terrain_sprite(asset_server, terrain, size),
        Transform::from_translation(at.extend(over_the_building(board, lot))),
    ));
}

fn draw_pips(commands: &mut Commands, board: &Board, lot: Lot) {
    let kinds = plan_kinds_at(board, lot);
    let center = lot_center(board.size(), lot);
    let z = over_the_building(board, lot);
    for (kind, offset) in kinds.iter().zip(plan_pips(kinds.len())) {
        commands
            .spawn((
                Name::new("PlanPip"),
                LotMark,
                LotSlot::Plan,
                Sprite::from_color(PIP_EDGE_COLOR, Vec2::splat(PIP_SIZE)),
                Transform::from_translation((center + offset).extend(z)),
            ))
            .with_child((
                Sprite::from_color(plan_color(*kind), Vec2::splat(PIP_SIZE - 2.0 * PIP_EDGE)),
                Transform::from_xyz(0.0, 0.0, 0.001),
            ));
    }
}

fn draw_arriving(
    commands: &mut Commands,
    asset_server: &AssetServer,
    board: &Board,
    lot: Lot,
    terrain: Terrain,
) {
    let mut sprite = terrain_sprite(asset_server, terrain, ARRIVING_SIZE);
    sprite.color = Color::WHITE.with_alpha(ARRIVING_ALPHA);
    commands.spawn((
        Name::new("ArrivingTerrain"),
        LotMark,
        sprite,
        Transform::from_translation(lot_center(board.size(), lot).extend(ARRIVING_Z)),
    ));
    let edges = outline_strokes(board.size(), &[lot], ARRIVING_INSET);
    for (from, to) in edges.into_iter().flat_map(|(from, to)| dashes(from, to)) {
        let (center, extent) = stroke_box(from, to, ARRIVING_EDGE_WIDTH);
        commands.spawn((
            Name::new("ArrivingEdge"),
            LotMark,
            Sprite::from_color(ARRIVING_EDGE, extent),
            Transform::from_translation(center.extend(ARRIVING_Z)),
        ));
    }
}

const DEMO_FRAME: u32 = 30;

fn terrains_board() -> Board {
    use crate::board::{Construction, ConstructionKind};
    use ConstructionKind::{Archery, Barracks, Market};
    let mut board = Board::new(UVec2::new(4, 4));
    let grounds = [
        ((0, 3), Terrain::Grove),
        ((1, 3), Terrain::GoldVein),
        ((2, 3), Terrain::Pasture),
        ((3, 0), Terrain::Grove),
        ((3, 1), Terrain::GoldVein),
        ((3, 2), Terrain::Pasture),
        ((4, 1), Terrain::GoldVein),
        ((4, 3), Terrain::Pasture),
    ];
    let grounds = grounds.map(|((x, y), terrain)| (Lot::new(x, y), terrain));
    board.set_terrains(grounds.into_iter().collect());
    for ((x, y), kind) in [((3, 0), Archery), ((3, 1), Market), ((3, 2), Barracks)] {
        board.place(Lot::new(x, y), Construction::at_level(kind, 2));
    }
    board
}

fn run_terrains_demo(mut frame: Local<u32>, mut board: ResMut<Board>) {
    *frame += 1;
    if *frame == DEMO_FRAME {
        *board = terrains_board();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::plans::tests::sketch;
    use crate::board::terrain::next_terrains;
    use crate::cards::seals::Seal;

    #[test]
    fn the_pips_of_every_plan_fit_in_their_slot_without_touching() {
        let slot = LotSlot::Plan.rect();
        let pips: Vec<Rect> = plan_pips(PlanKind::COUNT)
            .into_iter()
            .map(|at| Rect::from_center_size(at, Vec2::splat(PIP_SIZE)))
            .collect();
        for (index, pip) in pips.iter().enumerate() {
            assert_eq!(slot.union(*pip), slot);
            for other in &pips[..index] {
                assert!(pip.intersect(*other).is_empty());
            }
        }
    }

    #[test]
    fn a_lot_shows_each_kind_of_plan_once() {
        let board = sketch(&["am.", "qlt", "ta."]);
        assert_eq!(
            plan_kinds_at(&board, Lot::new(1, 1)),
            vec![PlanKind::Square]
        );
        let board = sketch(&["la.", "qqq", "..."]);
        assert_eq!(plan_kinds_at(&board, Lot::new(0, 1)), vec![PlanKind::Row]);
        let board = sketch(&["lat", "mqq", "..."]);
        assert!(plan_kinds_at(&board, Lot::new(2, 1)).is_empty());
        assert!(plan_kinds_at(&board, Lot::new(0, 0)).is_empty());
    }

    #[test]
    fn only_the_chosen_twin_expansion_shows_the_terrains_of_two() {
        let twin = Card::sealed(CardId::Expand, Seal::Twin);
        assert_eq!(foreseen_expansions(None), 1);
        assert_eq!(foreseen_expansions(Some(CardId::Expand.into())), 1);
        assert_eq!(
            foreseen_expansions(Some(Card::sealed(CardId::GoldChest, Seal::Twin))),
            1
        );
        assert_eq!(foreseen_expansions(Some(twin)), 2);
        let known = [
            ((3, 0), Terrain::Grove),
            ((3, 2), Terrain::Pasture),
            ((0, 3), Terrain::GoldVein),
            ((3, 3), Terrain::Grove),
        ]
        .map(|((x, y), terrain)| (Lot::new(x, y), terrain));
        let mut board = Board::new(UVec2::splat(3));
        board.set_terrains(known.into_iter().collect());
        assert_eq!(coming_terrains(&board, 1), known[..2]);
        assert_eq!(coming_terrains(&board, 2), known);
    }

    #[test]
    fn every_terrain_has_art() {
        for terrain in Terrain::ALL {
            let path = std::path::Path::new("assets").join(terrain_art(terrain).path);
            assert!(path.exists(), "{path:?}");
        }
    }

    #[test]
    fn the_demo_shows_the_terrains_taken_free_and_arriving() {
        let board = terrains_board();
        for terrain in Terrain::ALL {
            let shown = |taken: bool| {
                board
                    .terrains()
                    .any(|(lot, other)| other == terrain && board.content(lot).is_some() == taken)
            };
            assert!(shown(true) && shown(false), "{terrain:?}");
        }
        assert_eq!(next_terrains(&board).len(), 2);
    }
}
