use bevy::prelude::*;

use crate::board::cathedral::CathedralBalance;
use crate::board::demolition::DemolitionBalance;
use crate::board::doctrines::{Doctrine, DoctrineBalance};
use crate::board::granary::stored_troops;
use crate::board::influence::{UpgradeBalance, UpgradeBoost, UpgradeKind};
use crate::board::levels::{Specialization, fighting_level};
use crate::board::plans::{PlanBalance, PlanKind, PlanLevels};
use crate::board::refinements::{
    RefinementBalance, RefinementSlot, construction_boost, housing_troops, refinement_troops,
};
use crate::board::stance::{Stance, take_stances};
use crate::board::terrain::{
    Terrain, TerrainBalance, Terrains, VeinDust, roll_terrains, terrain_troops, vein_income,
};
use crate::buildings::tower::{TowerGun, TwinShot};
use crate::cards::fusions::Fusion;
use crate::cards::seals::{Seal, effect_copies};
use crate::core::rng::GameRng;
use crate::game::GameSet;
use crate::meta::loadout::RunLoadout;
use crate::rounds::restart::RunSetup;
use crate::units::Team;
use crate::units::UnitKind;
use crate::units::combat::AttackCooldown;
use crate::world::map::{TILE, tile_to_world};

pub mod archery_doctrines;
pub mod barracks_doctrines;
pub mod cathedral;
pub mod construction_panel;
pub mod demolition;
#[cfg(test)]
pub mod doctrine_drill;
pub mod doctrine_view;
pub mod doctrines;
pub mod exposure;
pub mod firstborns;
pub mod framing;
pub mod granary;
pub mod influence;
pub mod lancery_doctrines;
pub mod legendaries;
pub mod levels;
pub mod lot_marks;
pub mod millstone;
pub mod monastery_doctrines;
pub mod multipliers;
pub mod muster;
pub mod path_tree;
pub mod plan_outline;
pub mod plans;
pub mod plans_panel;
pub mod raising;
pub mod reference_blow;
pub mod refinement_view;
pub mod refinements;
pub mod ruins;
pub mod scorched;
pub mod seal_marks;
pub mod seniority;
pub mod sheet;
pub mod sheet_view;
pub mod slots;
pub mod specialization_view;
pub mod specializations;
pub mod squads;
pub mod stance;
pub mod terrain;
pub mod tower_doctrines;
pub mod view;

pub struct BoardPlugin;

impl Plugin for BoardPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Board>()
            .init_resource::<VeinDust>()
            .add_systems(RunSetup, set_starting_board)
            .add_systems(
                FixedUpdate,
                (
                    sync_board_buildings.run_if(resource_changed::<Board>),
                    take_stances,
                )
                    .chain()
                    .before(GameSet::Ai),
            );
        app.add_plugins((
            squads::SquadsPlugin,
            influence::InfluencePlugin,
            levels::LevelsPlugin,
            raising::RaisingPlugin,
            refinements::RefinementsPlugin,
            specializations::SpecializationsPlugin,
            doctrines::DoctrinesPlugin,
            exposure::ExposurePlugin,
            archery_doctrines::ArcheryDoctrinesPlugin,
            tower_doctrines::TowerDoctrinesPlugin,
            monastery_doctrines::MonasteryDoctrinesPlugin,
            lancery_doctrines::LanceryDoctrinesPlugin,
            barracks_doctrines::BarracksDoctrinesPlugin,
            legendaries::LegendariesPlugin,
            (
                cathedral::CathedralPlugin,
                millstone::MillstonePlugin,
                granary::GranaryPlugin,
            ),
        ));
        app.add_plugins((
            demolition::DemolitionPlugin,
            scorched::ScorchedPlugin,
            reference_blow::ReferenceBlowPlugin,
        ));
    }
}

pub struct BoardViewPlugin;

impl Plugin for BoardViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            (
                view::BoardSpritesPlugin,
                seal_marks::SealMarksPlugin,
                ruins::RuinsPlugin,
                framing::FramingPlugin,
            ),
            influence::InfluenceViewPlugin,
            cathedral::CathedralViewPlugin,
            firstborns::FirstbornsViewPlugin,
            millstone::MillstoneViewPlugin,
            construction_panel::ConstructionPanelPlugin,
            sheet_view::SheetViewPlugin,
            plan_outline::PlanOutlinePlugin,
            lot_marks::LotMarksPlugin,
            plans_panel::PlansPanelPlugin,
            specialization_view::SpecializationViewPlugin,
            refinement_view::RefinementViewPlugin,
            doctrine_view::DoctrineViewPlugin,
            tower_doctrines::TowerDoctrinesViewPlugin,
            monastery_doctrines::MonasteryDoctrinesViewPlugin,
        ));
    }
}

pub const LOT_SIZE: f32 = 2.5 * TILE;
pub const MAX_CARD_LEVEL: u8 = 3;
pub const STARTING_SIZE: UVec2 = UVec2::new(3, 3);
pub const MAX_SIZE: UVec2 = UVec2::new(5, 5);
const BOARD_WEST_TILE: f32 = 7.5;
const BOARD_CENTER_ROW: f32 = 10.0;
const SQUAD_GAP: f32 = TILE;
const BUILDING_BASE_DROP: f32 = 0.3 * LOT_SIZE;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Lot {
    pub x: u32,
    pub y: u32,
}

impl Lot {
    pub const fn new(x: u32, y: u32) -> Self {
        Self { x, y }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ConstructionKind {
    Barracks,
    Lancery,
    Archery,
    Monastery,
    Tower,
    Market,
    House,
}

impl ConstructionKind {
    pub const ALL: [ConstructionKind; 7] = [
        ConstructionKind::Barracks,
        ConstructionKind::Lancery,
        ConstructionKind::Archery,
        ConstructionKind::Monastery,
        ConstructionKind::Tower,
        ConstructionKind::Market,
        ConstructionKind::House,
    ];

    pub fn name(self) -> &'static str {
        match self {
            ConstructionKind::Barracks => "Quartel",
            ConstructionKind::Lancery => "Lançaria",
            ConstructionKind::Archery => "Arquearia",
            ConstructionKind::Monastery => "Monastério",
            ConstructionKind::Tower => "Torre",
            ConstructionKind::Market => "Mercado",
            ConstructionKind::House => "Alojamento",
        }
    }

    pub fn troop(self) -> Option<UnitKind> {
        match self {
            ConstructionKind::Barracks => Some(UnitKind::Warrior),
            ConstructionKind::Lancery => Some(UnitKind::Lancer),
            ConstructionKind::Archery => Some(UnitKind::Archer),
            ConstructionKind::Monastery => Some(UnitKind::Monk),
            ConstructionKind::Tower | ConstructionKind::Market | ConstructionKind::House => None,
        }
    }

    pub fn fights(self) -> bool {
        self == Self::Tower || self.troop().is_some()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Construction {
    pub kind: ConstructionKind,
    pub level: u8,
    pub specialization: Option<Specialization>,
    pub doctrine: Option<Doctrine>,
    pub legendary: Option<Fusion>,
    pub refinement: RefinementSlot,
    pub sworn_troops: u32,
    pub doubled: bool,
}

impl Construction {
    pub const fn new(kind: ConstructionKind) -> Self {
        Self::at_level(kind, 1)
    }

    pub const fn at_level(kind: ConstructionKind, level: u8) -> Self {
        Self {
            kind,
            level,
            specialization: None,
            doctrine: None,
            legendary: None,
            refinement: RefinementSlot::Unoffered,
            sworn_troops: 0,
            doubled: false,
        }
    }

    pub const fn specialized(kind: ConstructionKind, specialization: Specialization) -> Self {
        Self {
            specialization: Some(specialization),
            ..Self::at_level(kind, MAX_CARD_LEVEL)
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PlacedUpgrade {
    pub kind: UpgradeKind,
    pub legendary: Option<Fusion>,
    pub growth: u32,
}

impl PlacedUpgrade {
    pub const fn new(kind: UpgradeKind) -> Self {
        Self {
            kind,
            legendary: None,
            growth: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LotContent {
    Construction(Construction),
    Upgrade(PlacedUpgrade),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct LotRecord {
    pub paid: u32,
    pub battles: u32,
    pub seal: Option<Seal>,
}

impl LotRecord {
    pub fn fought(&self) -> bool {
        self.battles > 0
    }
}

#[derive(Resource, Clone, Debug)]
pub struct Board {
    size: UVec2,
    lots: Vec<Option<LotContent>>,
    records: Vec<LotRecord>,
    ruins: Vec<bool>,
    plan_levels: PlanLevels,
    terrains: Terrains,
    build_order: Vec<u32>,
    next_in_order: u32,
    closed_borders: bool,
}

impl PartialEq for Board {
    fn eq(&self, other: &Self) -> bool {
        self.size == other.size
            && self.lots == other.lots
            && self.plan_levels == other.plan_levels
            && self.terrains == other.terrains
    }
}

impl Eq for Board {}

impl Default for Board {
    fn default() -> Self {
        Self::new(STARTING_SIZE)
    }
}

impl Board {
    pub fn new(size: UVec2) -> Self {
        Self {
            size,
            lots: vec![None; (size.x * size.y) as usize],
            records: vec![LotRecord::default(); (size.x * size.y) as usize],
            ruins: vec![false; (size.x * size.y) as usize],
            plan_levels: PlanLevels::default(),
            terrains: Terrains::new(),
            build_order: vec![0; (size.x * size.y) as usize],
            next_in_order: 0,
            closed_borders: false,
        }
    }

    pub fn starting() -> Self {
        Self::starting_with(ConstructionKind::Barracks)
    }

    pub fn starting_with(kind: ConstructionKind) -> Self {
        let mut board = Self::new(STARTING_SIZE);
        board.place(board.center(), Construction::new(kind));
        board
    }

    pub fn size(&self) -> UVec2 {
        self.size
    }

    pub fn center(&self) -> Lot {
        Lot::new(self.size.x / 2, self.size.y / 2)
    }

    pub fn contains(&self, lot: Lot) -> bool {
        lot.x < self.size.x && lot.y < self.size.y
    }

    fn index(&self, lot: Lot) -> Option<usize> {
        self.contains(lot)
            .then(|| (lot.y * self.size.x + lot.x) as usize)
    }

    pub fn plan_level(&self, kind: PlanKind) -> u32 {
        self.plan_levels.of(kind)
    }

    pub fn raise_plan(&mut self, kind: PlanKind) {
        self.plan_levels.raise(kind);
    }

    pub fn set_terrains(&mut self, terrains: Terrains) {
        self.terrains = terrains;
    }

    #[cfg(test)]
    pub fn without_terrains(mut self) -> Self {
        self.terrains.clear();
        self
    }

    pub fn known_terrain(&self, lot: Lot) -> Option<Terrain> {
        self.terrains.get(&lot).copied()
    }

    pub fn terrain(&self, lot: Lot) -> Option<Terrain> {
        self.known_terrain(lot).filter(|_| self.contains(lot))
    }

    pub fn terrains(&self) -> impl Iterator<Item = (Lot, Terrain)> + '_ {
        self.lots()
            .filter_map(|lot| self.terrain(lot).map(|terrain| (lot, terrain)))
    }

    pub fn content(&self, lot: Lot) -> Option<LotContent> {
        self.index(lot).and_then(|i| self.lots[i])
    }

    pub fn record(&self, lot: Lot) -> LotRecord {
        self.index(lot).map_or_else(default, |i| self.records[i])
    }

    pub fn pay(&mut self, lot: Lot, gold: u32) {
        if let Some(i) = self.index(lot) {
            let paid = &mut self.records[i].paid;
            *paid = paid.saturating_add(gold);
        }
    }

    pub fn ruin(&mut self, lot: Lot) {
        if let Some(i) = self.index(lot) {
            self.ruins[i] = true;
        }
    }

    pub fn is_ruined(&self, lot: Lot) -> bool {
        self.index(lot).is_some_and(|i| self.ruins[i])
    }

    pub fn count_battle(&mut self) {
        for (record, content) in self.records.iter_mut().zip(&self.lots) {
            record.battles += u32::from(content.is_some());
        }
    }

    pub fn seal(&self, lot: Lot) -> Option<Seal> {
        self.record(lot).seal
    }

    pub fn grant_seal(&mut self, lot: Lot, seal: Option<Seal>) {
        if let (Some(i), Some(seal)) = (self.index(lot), seal) {
            self.records[i].seal = Some(seal);
        }
    }

    pub fn is_rooted(&self, lot: Lot) -> bool {
        self.seal(lot) == Some(Seal::Rooted)
    }

    pub fn copies(&self, lot: Lot) -> u32 {
        effect_copies(self.seal(lot))
    }

    pub fn sealed_lots(&self, seal: Seal) -> impl Iterator<Item = Lot> + '_ {
        self.lots().filter(move |lot| self.seal(*lot) == Some(seal))
    }

    pub fn expired_lots(&self, term: u32) -> Vec<Lot> {
        self.sealed_lots(Seal::Ephemeral)
            .filter(|lot| self.record(*lot).battles >= term)
            .collect()
    }

    pub fn clear(&mut self, lot: Lot) -> LotRecord {
        let Some(i) = self.index(lot) else {
            return default();
        };
        self.lots[i] = None;
        std::mem::take(&mut self.records[i])
    }

    pub fn construction(&self, lot: Lot) -> Option<Construction> {
        match self.content(lot)? {
            LotContent::Construction(construction) => Some(construction),
            LotContent::Upgrade(_) => None,
        }
    }

    pub fn upgrade(&self, lot: Lot) -> Option<UpgradeKind> {
        match self.content(lot)? {
            LotContent::Upgrade(placed) => Some(placed.kind),
            LotContent::Construction(_) => None,
        }
    }

    pub fn placed_upgrade(&self, lot: Lot) -> Option<PlacedUpgrade> {
        match self.content(lot)? {
            LotContent::Upgrade(placed) => Some(placed),
            LotContent::Construction(_) => None,
        }
    }

    pub fn place_upgrade(&mut self, lot: Lot, kind: UpgradeKind) -> bool {
        let Some(i) = self.index(lot) else {
            return false;
        };
        self.lots[i] = Some(LotContent::Upgrade(PlacedUpgrade::new(kind)));
        true
    }

    pub fn feed_upgrade(&mut self, lot: Lot, growth: u32) {
        let content = self.index(lot).and_then(|i| self.lots[i].as_mut());
        if let Some(LotContent::Upgrade(placed)) = content {
            placed.growth = placed.growth.saturating_add(growth);
        }
    }

    pub fn upgrades(&self) -> impl Iterator<Item = (Lot, UpgradeKind)> + '_ {
        self.lots()
            .filter_map(|lot| self.upgrade(lot).map(|kind| (lot, kind)))
    }

    pub fn placed_upgrades(&self) -> impl Iterator<Item = (Lot, PlacedUpgrade)> + '_ {
        self.lots()
            .filter_map(|lot| self.placed_upgrade(lot).map(|placed| (lot, placed)))
    }

    pub fn legendary(&self, lot: Lot) -> Option<Fusion> {
        match self.content(lot)? {
            LotContent::Upgrade(placed) => placed.legendary,
            LotContent::Construction(construction) => construction.legendary,
        }
    }

    pub fn has_legendary(&self, fusion: Fusion) -> bool {
        self.lots().any(|lot| self.legendary(lot) == Some(fusion))
    }

    pub fn transform(&mut self, lot: Lot, fusion: Fusion) -> bool {
        let Some(i) = self.index(lot) else {
            return false;
        };
        if self.legendary(lot).is_some() {
            return false;
        }
        match &mut self.lots[i] {
            Some(LotContent::Upgrade(placed)) => placed.legendary = Some(fusion),
            Some(LotContent::Construction(construction)) => construction.legendary = Some(fusion),
            None => return false,
        }
        let seal = &mut self.records[i].seal;
        *seal = seal.filter(|seal| *seal != Seal::Ephemeral);
        true
    }

    pub fn has_troop_construction(&self) -> bool {
        self.constructions()
            .any(|(_, construction)| construction.kind.troop().is_some())
    }

    pub fn place(&mut self, lot: Lot, construction: Construction) -> bool {
        let Some(i) = self.index(lot) else {
            return false;
        };
        let already_built = self
            .construction(lot)
            .is_some_and(|standing| standing.kind == construction.kind);
        if !already_built {
            self.build_order[i] = self.next_in_order;
            self.next_in_order += 1;
        }
        self.lots[i] = Some(LotContent::Construction(construction));
        true
    }

    fn edit_construction(&mut self, lot: Lot, edit: impl FnOnce(&mut Construction)) {
        let content = self.index(lot).and_then(|i| self.lots[i].as_mut());
        if let Some(LotContent::Construction(construction)) = content {
            edit(construction);
        }
    }

    pub fn swear_troops(&mut self, lot: Lot, troops: u32) {
        self.edit_construction(lot, |construction| construction.sworn_troops += troops);
    }

    pub fn double_squad(&mut self, lot: Lot) {
        self.edit_construction(lot, |construction| construction.doubled = true);
    }

    pub fn build_order(&self, lot: Lot) -> Option<u32> {
        self.construction(lot)?;
        self.index(lot).map(|i| self.build_order[i])
    }

    pub fn swap(&mut self, from: Lot, to: Lot) -> bool {
        let (Some(a), Some(b)) = (self.index(from), self.index(to)) else {
            return false;
        };
        self.lots.swap(a, b);
        self.records.swap(a, b);
        self.build_order.swap(a, b);
        true
    }

    pub fn is_free(&self, lot: Lot) -> bool {
        self.contains(lot) && self.content(lot).is_none()
    }

    pub fn free_lots(&self) -> impl Iterator<Item = Lot> + '_ {
        self.lots().filter(|lot| self.is_free(*lot))
    }

    pub fn count(&self, kind: ConstructionKind) -> usize {
        self.constructions()
            .filter(|(_, construction)| construction.kind == kind)
            .count()
    }

    pub fn close_borders(&mut self) {
        self.closed_borders = true;
    }

    pub fn next_size(&self) -> Option<UVec2> {
        expanded_size(self.size).filter(|_| !self.closed_borders)
    }

    pub fn can_expand(&self) -> bool {
        self.next_size().is_some()
    }

    pub fn expansions_left(&self) -> usize {
        std::iter::successors(self.next_size(), |size| expanded_size(*size)).count()
    }

    pub fn expand(&mut self) -> bool {
        let Some(size) = self.next_size() else {
            return false;
        };
        let mut grown = Self {
            plan_levels: self.plan_levels,
            terrains: self.terrains.clone(),
            next_in_order: self.next_in_order,
            ..Self::new(size)
        };
        for lot in self.lots() {
            if let (Some(old), Some(new)) = (self.index(lot), grown.index(lot)) {
                grown.lots[new] = self.lots[old];
                grown.records[new] = self.records[old];
                grown.ruins[new] = self.ruins[old];
                grown.build_order[new] = self.build_order[old];
            }
        }
        *self = grown;
        true
    }

    pub fn lots(&self) -> impl Iterator<Item = Lot> + '_ {
        (0..self.size.y).flat_map(move |y| (0..self.size.x).map(move |x| Lot::new(x, y)))
    }

    pub fn constructions(&self) -> impl Iterator<Item = (Lot, Construction)> + '_ {
        self.lots()
            .filter_map(|lot| self.construction(lot).map(|c| (lot, c)))
    }
}

pub fn expanded_size(size: UVec2) -> Option<UVec2> {
    let wider = size.x < MAX_SIZE.x && (size.x <= size.y || size.y >= MAX_SIZE.y);
    let taller = size.y < MAX_SIZE.y;
    if wider {
        Some(size + UVec2::X)
    } else if taller {
        Some(size + UVec2::Y)
    } else {
        None
    }
}

pub fn expansions(size: UVec2) -> u32 {
    (size - STARTING_SIZE).element_sum()
}

pub fn cross(board: &Board, lot: Lot) -> impl Iterator<Item = Lot> + '_ {
    let offsets = [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y];
    let origin = IVec2::new(lot.x as i32, lot.y as i32);
    offsets.into_iter().filter_map(move |offset| {
        let cell = origin + offset;
        let lot = Lot::new(u32::try_from(cell.x).ok()?, u32::try_from(cell.y).ok()?);
        board.contains(lot).then_some(lot)
    })
}

pub fn market_lot_income(board: &Board, lot: Lot, balance: &BoardBalance) -> Option<u32> {
    let market = board
        .construction(lot)
        .filter(|construction| construction.kind == ConstructionKind::Market)?;
    let level = fighting_level(board, lot, &balance.plans)?;
    let income = u32::from(level) * balance.market_income
        + refinements::refinement_income(market, &balance.refinements);
    Some(vein_income(board, lot, income, &balance.terrains) * board.copies(lot))
}

pub fn market_income(board: &Board, balance: &BoardBalance) -> u32 {
    board
        .lots()
        .filter_map(|lot| market_lot_income(board, lot, balance))
        .sum()
}

pub fn board_rect(size: UVec2) -> Rect {
    let anchor = tile_to_world(BOARD_WEST_TILE, BOARD_CENTER_ROW);
    let extent = size.as_vec2() * LOT_SIZE;
    Rect::new(
        anchor.x,
        anchor.y - extent.y / 2.0,
        anchor.x + extent.x,
        anchor.y + extent.y / 2.0,
    )
}

pub fn lot_center(size: UVec2, lot: Lot) -> Vec2 {
    let corner = board_rect(size).min;
    corner + (Vec2::new(lot.x as f32, lot.y as f32) + Vec2::splat(0.5)) * LOT_SIZE
}

pub fn lot_at(size: UVec2, world: Vec2) -> Option<Lot> {
    let rect = board_rect(size);
    let cell = ((world - rect.min) / LOT_SIZE).floor();
    if cell.x < 0.0 || cell.y < 0.0 {
        return None;
    }
    let lot = Lot::new(cell.x as u32, cell.y as u32);
    (lot.x < size.x && lot.y < size.y).then_some(lot)
}

pub fn building_base(size: UVec2, lot: Lot) -> Vec2 {
    lot_center(size, lot) - Vec2::Y * BUILDING_BASE_DROP
}

pub fn squad_origin(size: UVec2, lot: Lot) -> Vec2 {
    Vec2::new(board_rect(size).max.x + SQUAD_GAP, lot_center(size, lot).y)
}

#[derive(Clone, Debug, PartialEq)]
pub struct BoardBalance {
    pub squad_sizes: [u32; MAX_CARD_LEVEL as usize],
    pub healer_squad_sizes: [u32; MAX_CARD_LEVEL as usize],
    pub house_bonus: u32,
    pub market_income: u32,
    pub upgrades: UpgradeBalance,
    pub refinements: RefinementBalance,
    pub doctrines: DoctrineBalance,
    pub cathedral: CathedralBalance,
    pub demolition: DemolitionBalance,
    pub plans: PlanBalance,
    pub terrains: TerrainBalance,
}

impl Default for BoardBalance {
    fn default() -> Self {
        Self {
            squad_sizes: [3, 5, 7],
            healer_squad_sizes: [1, 2, 3],
            house_bonus: 1,
            market_income: 15,
            upgrades: UpgradeBalance::default(),
            refinements: RefinementBalance::default(),
            doctrines: DoctrineBalance::default(),
            cathedral: CathedralBalance::default(),
            demolition: DemolitionBalance::default(),
            plans: PlanBalance::default(),
            terrains: TerrainBalance::default(),
        }
    }
}

impl BoardBalance {
    pub fn squad_size(&self, kind: UnitKind, level: u8) -> u32 {
        let sizes = match kind {
            UnitKind::Monk => &self.healer_squad_sizes,
            _ => &self.squad_sizes,
        };
        let index = (level.clamp(1, MAX_CARD_LEVEL) - 1) as usize;
        sizes[index]
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Squad {
    pub kind: UnitKind,
    pub size: u32,
    pub boost: UpgradeBoost,
}

pub fn squad_for(board: &Board, lot: Lot, balance: &BoardBalance) -> Option<Squad> {
    let construction = board.construction(lot)?;
    let kind = construction.kind.troop()?;
    let housing = housing_troops(board, lot, balance);
    let refined = refinement_troops(construction, &balance.refinements);
    let stored = stored_troops(board, lot, &balance.upgrades, &balance.plans);
    let pasture = terrain_troops(board, lot, &balance.terrains);
    let level = fighting_level(board, lot, &balance.plans)?;
    Some(Squad {
        kind,
        size: balance.squad_size(kind, level)
            + housing
            + refined
            + stored
            + pasture
            + construction.sworn_troops,
        boost: construction_boost(board, lot, balance),
    })
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct BoardBuilding {
    pub lot: Lot,
    pub construction: Construction,
}

pub fn set_starting_board(mut board: ResMut<Board>, loadout: Res<RunLoadout>, rng: Res<GameRng>) {
    *board = Board::starting_with(loadout.rule().starting_construction());
    board.set_terrains(roll_terrains(&mut rng.forked()));
}

pub fn sync_board_buildings(
    mut commands: Commands,
    board: Res<Board>,
    existing: Query<Entity, With<BoardBuilding>>,
) {
    for entity in &existing {
        commands.entity(entity).despawn();
    }
    for (lot, construction) in board.constructions() {
        let center = lot_center(board.size(), lot);
        let mut building = commands.spawn((
            Name::new(construction.kind.name()),
            BoardBuilding { lot, construction },
            Stance::default(),
            Team::Player,
            Transform::from_translation(building_base(board.size(), lot).extend(0.0)),
        ));
        if construction.kind == ConstructionKind::Tower {
            building.insert((TowerGun { center }, AttackCooldown::default()));
            if board.seal(lot) == Some(Seal::Twin) {
                building.insert(TwinShot);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::sim::Sim;

    fn size() -> UVec2 {
        STARTING_SIZE
    }

    #[test]
    fn starting_board_is_three_by_three_with_a_barracks_in_the_middle() {
        let board = Board::starting();
        assert_eq!(board.size(), UVec2::new(3, 3));
        assert_eq!(board.lots().count(), 9);
        assert_eq!(
            board.construction(Lot::new(1, 1)),
            Some(Construction::new(ConstructionKind::Barracks))
        );
        assert_eq!(board.constructions().count(), 1);
    }

    #[test]
    fn lots_outside_the_board_hold_nothing() {
        let mut board = Board::new(size());
        let outside = Lot::new(3, 0);
        assert!(!board.contains(outside));
        assert!(!board.place(outside, Construction::new(ConstructionKind::Tower)));
        assert_eq!(board.content(outside), None);
    }

    #[test]
    fn every_lot_center_maps_back_to_its_lot() {
        let board = Board::new(UVec2::new(5, 4));
        for lot in board.lots() {
            assert_eq!(
                lot_at(board.size(), lot_center(board.size(), lot)),
                Some(lot)
            );
        }
    }

    #[test]
    fn lot_corners_belong_to_the_lot_and_outside_is_none() {
        let rect = board_rect(size());
        let inside = rect.min + Vec2::splat(1.0);
        assert_eq!(lot_at(size(), inside), Some(Lot::new(0, 0)));
        let near_top_right = rect.max - Vec2::splat(1.0);
        assert_eq!(lot_at(size(), near_top_right), Some(Lot::new(2, 2)));
        assert_eq!(lot_at(size(), rect.min - Vec2::splat(1.0)), None);
        assert_eq!(lot_at(size(), rect.max + Vec2::new(1.0, -1.0)), None);
    }

    #[test]
    fn lots_grow_east_and_north_by_lot_size() {
        let origin = lot_center(size(), Lot::new(0, 0));
        assert_eq!(
            lot_center(size(), Lot::new(1, 0)) - origin,
            Vec2::X * LOT_SIZE
        );
        assert_eq!(
            lot_center(size(), Lot::new(0, 2)) - origin,
            Vec2::Y * 2.0 * LOT_SIZE
        );
    }

    #[test]
    fn board_sits_east_of_the_castle_with_a_wide_field_beyond() {
        use crate::buildings::castle_min_tile;
        use crate::core::grid::tile_center;
        use crate::world::map::{MAP_WIDTH, walkable_rect};
        let castle_east = tile_center(castle_min_tile() + IVec2::new(4, 0)).x + TILE / 2.0;
        let largest = board_rect(UVec2::new(5, 5));
        assert!(largest.min.x >= castle_east);
        let field = walkable_rect().max.x - largest.max.x;
        assert!(field >= 12.0 * TILE, "field of {} tiles", field / TILE);
        assert!(largest.max.x < (MAP_WIDTH as f32) * TILE);
        assert!(largest.min.y > walkable_rect().min.y);
        assert!(largest.max.y < walkable_rect().max.y);
    }

    #[test]
    fn squad_waits_east_of_the_board_on_the_lot_row() {
        let origin = squad_origin(size(), Lot::new(0, 2));
        assert!(origin.x > board_rect(size()).max.x);
        assert_eq!(origin.y, lot_center(size(), Lot::new(2, 2)).y);
    }

    #[test]
    fn squad_size_grows_with_level() {
        let balance = BoardBalance::default();
        let mut board = Board::new(size());
        let lot = Lot::new(0, 0);
        let mut sizes = Vec::new();
        for level in 1..=MAX_CARD_LEVEL {
            board.place(
                lot,
                Construction::at_level(ConstructionKind::Barracks, level),
            );
            let squad = squad_for(&board, lot, &balance).unwrap();
            assert_eq!(squad.kind, UnitKind::Warrior);
            sizes.push(squad.size);
        }
        assert_eq!(sizes, balance.squad_sizes.to_vec());
        assert!(sizes.windows(2).all(|w| w[0] < w[1]));
    }

    #[test]
    fn each_troop_building_fields_its_own_troop() {
        let balance = BoardBalance::default();
        let mut board = Board::new(size());
        let cases = [
            (ConstructionKind::Barracks, UnitKind::Warrior),
            (ConstructionKind::Lancery, UnitKind::Lancer),
            (ConstructionKind::Archery, UnitKind::Archer),
            (ConstructionKind::Monastery, UnitKind::Monk),
        ];
        for (i, (kind, troop)) in cases.into_iter().enumerate() {
            let lot = Lot::new(i as u32 % 3, i as u32 / 3);
            board.place(lot, Construction::new(kind));
            assert_eq!(squad_for(&board, lot, &balance).unwrap().kind, troop);
        }
        assert_eq!(
            squad_for(&board, Lot::new(0, 1), &balance).unwrap().size,
            balance.healer_squad_sizes[0]
        );
    }

    #[test]
    fn towers_and_empty_lots_field_no_squad() {
        let balance = BoardBalance::default();
        let mut board = Board::new(size());
        board.place(Lot::new(0, 0), Construction::new(ConstructionKind::Tower));
        assert_eq!(squad_for(&board, Lot::new(0, 0), &balance), None);
        assert_eq!(squad_for(&board, Lot::new(1, 0), &balance), None);
        assert_eq!(squad_for(&board, Lot::new(9, 9), &balance), None);
    }

    #[test]
    fn board_expands_column_then_row_until_five_by_five() {
        let mut size = STARTING_SIZE;
        let mut steps = Vec::new();
        while let Some(next) = expanded_size(size) {
            steps.push(next);
            size = next;
        }
        assert_eq!(
            steps.iter().copied().map(expansions).collect::<Vec<_>>(),
            vec![1, 2, 3, 4]
        );
        assert_eq!(
            steps,
            vec![
                UVec2::new(4, 3),
                UVec2::new(4, 4),
                UVec2::new(5, 4),
                MAX_SIZE
            ]
        );
    }

    #[test]
    fn expanding_keeps_every_construction_on_its_lot() {
        let mut board = Board::starting();
        board.place(Lot::new(2, 2), Construction::new(ConstructionKind::Tower));
        assert!(board.expand());
        assert_eq!(board.size(), UVec2::new(4, 3));
        assert_eq!(
            board.construction(Lot::new(2, 2)),
            Some(Construction::new(ConstructionKind::Tower))
        );
        assert_eq!(board.constructions().count(), 2);
        assert!(board.is_free(Lot::new(3, 2)));
        while board.expand() {}
        assert_eq!(board.size(), MAX_SIZE);
        assert!(!board.can_expand());
        assert_eq!(board.constructions().count(), 2);
    }

    #[test]
    fn cross_holds_the_four_neighbours_inside_the_board() {
        let board = Board::new(size());
        let mut middle: Vec<Lot> = cross(&board, Lot::new(1, 1)).collect();
        middle.sort();
        assert_eq!(
            middle,
            vec![
                Lot::new(0, 1),
                Lot::new(1, 0),
                Lot::new(1, 2),
                Lot::new(2, 1)
            ]
        );
        assert_eq!(cross(&board, Lot::new(0, 0)).count(), 2);
    }

    #[test]
    fn houses_in_cross_add_troops_and_diagonal_ones_do_not() {
        let balance = BoardBalance::default();
        let mut board = Board::starting();
        let center = board.center();
        let base = squad_for(&board, center, &balance).unwrap().size;
        board.place(Lot::new(0, 0), Construction::new(ConstructionKind::House));
        assert_eq!(squad_for(&board, center, &balance).unwrap().size, base);
        board.place(Lot::new(1, 0), Construction::new(ConstructionKind::House));
        board.place(Lot::new(1, 2), Construction::new(ConstructionKind::House));
        assert_eq!(
            squad_for(&board, center, &balance).unwrap().size,
            base + 2 * balance.house_bonus
        );
        assert_eq!(squad_for(&board, Lot::new(1, 0), &balance), None);
    }

    #[test]
    fn each_market_adds_its_income() {
        let balance = BoardBalance::default();
        let mut board = Board::starting();
        assert_eq!(market_income(&board, &balance), 0);
        board.place(Lot::new(0, 0), Construction::new(ConstructionKind::Market));
        board.place(Lot::new(2, 2), Construction::new(ConstructionKind::Market));
        assert_eq!(market_income(&board, &balance), 2 * balance.market_income);
    }

    #[test]
    fn board_buildings_follow_the_board_and_do_not_block_the_grid() {
        let mut sim = Sim::new();
        sim.step();
        assert_eq!(sim.count::<BoardBuilding>(), 0);
        sim.world_mut()
            .resource_mut::<Board>()
            .place(Lot::new(2, 0), Construction::new(ConstructionKind::Tower));
        sim.step();
        assert_eq!(sim.count::<BoardBuilding>(), 1);
        assert_eq!(sim.count::<TowerGun>(), 1);
        let tile = crate::core::grid::world_to_tile(lot_center(size(), Lot::new(2, 0)));
        assert!(sim.grid().is_free(tile));
    }

    #[test]
    fn tower_on_a_lot_shoots_enemies_in_range() {
        let mut sim = Sim::with_balance(|b| b.detection_radius = 0.0);
        let lot = Lot::new(2, 1);
        sim.world_mut()
            .resource_mut::<Board>()
            .place(lot, Construction::new(ConstructionKind::Tower));
        sim.step();
        let near = crate::core::grid::world_to_tile(lot_center(size(), lot)) + IVec2::new(4, 0);
        let enemy = sim.spawn_enemy(UnitKind::Warrior, near);
        let max = sim.get::<crate::units::combat::Health>(enemy).max;
        let hit = sim.run_until(3.0, |sim| {
            sim.get::<crate::units::combat::Health>(enemy).current < max
        });
        assert!(hit);
    }

    #[test]
    fn new_run_starts_with_the_barracks_on_the_board() {
        let mut sim = Sim::new_run();
        sim.step();
        let board = sim.resource::<Board>();
        assert_eq!(board.without_terrains(), Board::starting());
        let buildings: Vec<BoardBuilding> = sim
            .world_mut()
            .query::<&BoardBuilding>()
            .iter(sim.world())
            .copied()
            .collect();
        assert_eq!(
            buildings,
            vec![BoardBuilding {
                lot: Lot::new(1, 1),
                construction: Construction::new(ConstructionKind::Barracks),
            }]
        );
    }
}
