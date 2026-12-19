use bevy::prelude::*;

use crate::cards::effects::PlayerCards;
use crate::cards::modifiers::{carry_bonus, faster_secs, gather_speed_multiplier};
use crate::cards::powers::HarvestBoost;
use crate::core::balance::Balance;
use crate::core::grid::{Grid, tile_center};
use crate::core::orders::{ActiveOrder, Order, OrderKind};
use crate::game::GameSet;
use crate::units::{Facing, MoveTarget, Path, Unit, UnitAnim, UnitKind};
use crate::world::map::{Footprint, PropKind, TILE};
use crate::world::sprites::Sheet;

pub mod bounty;
pub mod upkeep;

pub struct EconomyPlugin;

impl Plugin for EconomyPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Stockpile>()
            .add_message::<ResourceDelivered>()
            .add_systems(Startup, fill_starting_stock)
            .add_systems(FixedUpdate, tag_props.before(GameSet::Orders))
            .add_systems(FixedUpdate, apply_gather_orders.in_set(GameSet::Orders))
            .add_systems(FixedUpdate, run_gatherers.in_set(GameSet::Economy));
        app.add_plugins((upkeep::UpkeepPlugin, bounty::BountyPlugin));
    }
}

pub struct EconomyViewPlugin;

impl Plugin for EconomyViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (show_gold_stone_stage, show_stumps));
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ResourceKind {
    Wood,
    Gold,
    Meat,
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stockpile {
    pub wood: u32,
    pub gold: u32,
    pub meat: u32,
}

impl Stockpile {
    pub fn get(&self, kind: ResourceKind) -> u32 {
        match kind {
            ResourceKind::Wood => self.wood,
            ResourceKind::Gold => self.gold,
            ResourceKind::Meat => self.meat,
        }
    }

    pub fn add(&mut self, kind: ResourceKind, amount: u32) {
        let slot = match kind {
            ResourceKind::Wood => &mut self.wood,
            ResourceKind::Gold => &mut self.gold,
            ResourceKind::Meat => &mut self.meat,
        };
        *slot += amount;
    }
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResourceDelivered {
    pub kind: ResourceKind,
    pub amount: u32,
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Source {
    pub kind: ResourceKind,
    pub amount: u32,
    pub initial: u32,
}

impl Source {
    pub fn new(kind: ResourceKind, amount: u32) -> Self {
        Self {
            kind,
            amount,
            initial: amount,
        }
    }
}

#[derive(Component, Clone, Copy, Debug)]
pub struct Stump;

#[derive(Component, Clone, Copy, Debug)]
pub struct DropOff;

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Gathering {
    pub source: Entity,
    pub kind: ResourceKind,
    pub phase: GatherPhase,
    pub last_source_pos: Vec2,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GatherPhase {
    ToSource { attempts: u8 },
    Working { elapsed: f32 },
    ToDropOff { attempts: u8 },
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Carrying {
    pub kind: ResourceKind,
    pub amount: u32,
}

const MAX_MOVE_ATTEMPTS: u8 = 3;
const GOLD_STONE_STAGES: u32 = 6;

pub fn resource_of_prop(kind: PropKind) -> Option<ResourceKind> {
    match kind {
        PropKind::Tree | PropKind::TreeAlt => Some(ResourceKind::Wood),
        PropKind::Gold => Some(ResourceKind::Gold),
        PropKind::Sheep => Some(ResourceKind::Meat),
        PropKind::Bush | PropKind::Rock => None,
    }
}

pub fn source_for_prop(kind: PropKind, balance: &Balance) -> Option<Source> {
    resource_of_prop(kind).map(|r| Source::new(r, balance.gather(r).source_amount))
}

pub fn gold_stone_stage(remaining: u32, initial: u32) -> u32 {
    if initial == 0 || remaining == 0 {
        return 1;
    }
    let scaled = (remaining as u64 * GOLD_STONE_STAGES as u64).div_ceil(initial as u64);
    (scaled as u32).clamp(1, GOLD_STONE_STAGES)
}

pub fn take_load(available: u32, capacity: u32, carried: u32) -> u32 {
    available.min(capacity.saturating_sub(carried))
}

pub fn nearest_within<T: Copy>(
    point: Vec2,
    radius: f32,
    candidates: impl IntoIterator<Item = (T, Vec2)>,
) -> Option<T> {
    candidates
        .into_iter()
        .map(|(id, pos)| (id, pos.distance_squared(point)))
        .filter(|(_, d2)| *d2 <= radius * radius)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(id, _)| id)
}

pub fn footprint_rect(footprint: &Footprint) -> Rect {
    let half = Vec2::splat(TILE / 2.0);
    let max_tile = footprint.min + footprint.size - IVec2::ONE;
    Rect::from_corners(
        tile_center(footprint.min) - half,
        tile_center(max_tile) + half,
    )
}

pub fn distance_to_rect(point: Vec2, rect: Rect) -> f32 {
    point.distance(point.clamp(rect.min, rect.max))
}

pub fn ring_around(min: IVec2, size: IVec2) -> impl Iterator<Item = IVec2> {
    let lo = min - IVec2::ONE;
    let hi = min + size;
    (lo.y..=hi.y).flat_map(move |y| {
        (lo.x..=hi.x)
            .filter(move |x| *x == lo.x || *x == hi.x || y == lo.y || y == hi.y)
            .map(move |x| IVec2::new(x, y))
    })
}

pub fn nearest_adjacent_free(grid: &Grid, footprint: &Footprint, from: Vec2) -> Option<IVec2> {
    ring_around(footprint.min, footprint.size)
        .filter(|tile| grid.is_free(*tile))
        .min_by(|a, b| {
            let da = tile_center(*a).distance_squared(from);
            let db = tile_center(*b).distance_squared(from);
            da.total_cmp(&db)
        })
}

pub fn pawn_anim(
    moving: bool,
    gathering: Option<&Gathering>,
    carrying: Option<&Carrying>,
) -> UnitAnim {
    match (carrying, gathering) {
        (Some(load), _) if moving => UnitAnim::RunCarry(load.kind),
        (Some(load), _) => UnitAnim::IdleCarry(load.kind),
        (
            None,
            Some(Gathering {
                phase: GatherPhase::Working { .. },
                kind,
                ..
            }),
        ) => UnitAnim::Work(*kind),
        (None, Some(gathering)) if moving => UnitAnim::RunTool(gathering.kind),
        _ if moving => UnitAnim::Run,
        _ => UnitAnim::Idle,
    }
}

pub fn fill_starting_stock(mut stockpile: ResMut<Stockpile>, balance: Res<Balance>) {
    *stockpile = balance.starting_stock;
}

fn tag_props(
    mut commands: Commands,
    balance: Res<Balance>,
    props: Query<(Entity, &PropKind), (Added<PropKind>, Without<Source>)>,
) {
    for (entity, kind) in &props {
        if let Some(source) = source_for_prop(*kind, &balance) {
            commands.entity(entity).insert(source);
        }
    }
}

fn apply_gather_orders(
    mut commands: Commands,
    mut orders: MessageReader<Order>,
    units: Query<(&UnitKind, Option<&Carrying>), With<Unit>>,
    sources: Query<(&Transform, &Source)>,
) {
    for order in orders.read() {
        let OrderKind::Gather(source) = order.kind else {
            for unit in &order.units {
                if let Ok(mut entity) = commands.get_entity(*unit) {
                    entity.remove::<Gathering>();
                }
            }
            continue;
        };
        let Ok((source_transform, source_data)) = sources.get(source) else {
            continue;
        };
        let source_pos = source_transform.translation.truncate();
        for unit in &order.units {
            let Ok((kind, carrying)) = units.get(*unit) else {
                continue;
            };
            if *kind != UnitKind::Pawn {
                commands
                    .entity(*unit)
                    .insert((MoveTarget(source_pos), ActiveOrder::Move(source_pos)));
                continue;
            }
            let phase = match carrying {
                Some(_) => GatherPhase::ToDropOff { attempts: 0 },
                None => GatherPhase::ToSource { attempts: 0 },
            };
            commands
                .entity(*unit)
                .remove::<(MoveTarget, Path)>()
                .insert(Gathering {
                    source,
                    kind: source_data.kind,
                    phase,
                    last_source_pos: source_pos,
                });
        }
    }
}

#[derive(Clone, Copy)]
struct SourceSpot {
    entity: Entity,
    pos: Vec2,
    footprint: Option<Footprint>,
}

impl SourceSpot {
    fn area(&self) -> Rect {
        match &self.footprint {
            Some(footprint) => footprint_rect(footprint),
            None => Rect::from_center_size(self.pos, Vec2::ZERO),
        }
    }

    fn approach_point(&self, grid: &Grid, from: Vec2) -> Vec2 {
        match &self.footprint {
            Some(footprint) => nearest_adjacent_free(grid, footprint, from)
                .map(tile_center)
                .unwrap_or(self.pos),
            None => {
                let side = if from.x < self.pos.x { -1.0 } else { 1.0 };
                self.pos + Vec2::new(side * TILE * 0.6, 0.0)
            }
        }
    }
}

type SourceQuery<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Transform,
        &'static mut Source,
        Option<&'static Footprint>,
    ),
    Without<Unit>,
>;

fn live_source(sources: &SourceQuery, entity: Entity) -> Option<SourceSpot> {
    let (entity, transform, source, footprint) = sources.get(entity).ok()?;
    (source.amount > 0).then(|| SourceSpot {
        entity,
        pos: transform.translation.truncate(),
        footprint: footprint.copied(),
    })
}

fn replacement_source(
    sources: &SourceQuery,
    kind: ResourceKind,
    near: Vec2,
    radius: f32,
) -> Option<Entity> {
    let candidates = sources
        .iter()
        .filter(|(_, _, source, _)| source.kind == kind && source.amount > 0)
        .map(|(entity, transform, _, _)| (entity, transform.translation.truncate()));
    nearest_within(near, radius, candidates)
}

fn deplete_source(commands: &mut Commands, grid: &mut Grid, entity: Entity, kind: ResourceKind) {
    match kind {
        ResourceKind::Wood => {
            commands.entity(entity).remove::<Source>().insert(Stump);
        }
        ResourceKind::Gold | ResourceKind::Meat => {
            grid.release(entity);
            commands.entity(entity).despawn();
        }
    }
}

type GathererQuery<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Transform,
        &'static mut Gathering,
        Option<&'static Carrying>,
        &'static mut Facing,
        Has<MoveTarget>,
        Has<Path>,
    ),
    With<Unit>,
>;

struct GatherContext<'a> {
    reach: f32,
    search_radius: f32,
    grid: &'a Grid,
}

fn run_gatherers(
    mut commands: Commands,
    time: Res<Time>,
    balance: Res<Balance>,
    cards: Res<PlayerCards>,
    mut grid: ResMut<Grid>,
    mut stockpile: ResMut<Stockpile>,
    mut pawns: GathererQuery,
    mut sources: SourceQuery,
    drop_offs: Query<&Footprint, With<DropOff>>,
    harvest: Res<HarvestBoost>,
    mut delivered: MessageWriter<ResourceDelivered>,
) {
    let dt = time.delta_secs();
    for (entity, transform, mut gathering, carrying, mut facing, has_target, has_path) in &mut pawns
    {
        let pos = transform.translation.truncate();
        let moving = has_target || has_path;
        let ctx = GatherContext {
            reach: balance.interact_reach,
            search_radius: balance.source_search_radius_tiles * TILE,
            grid: &grid,
        };
        match gathering.phase {
            GatherPhase::ToSource { attempts } => {
                let Some(spot) = live_source(&sources, gathering.source) else {
                    retarget(
                        &mut commands,
                        entity,
                        &mut gathering,
                        carrying,
                        &sources,
                        &ctx,
                    );
                    continue;
                };
                if distance_to_rect(pos, spot.area()) <= ctx.reach {
                    commands.entity(entity).remove::<(MoveTarget, Path)>();
                    gathering.phase = GatherPhase::Working { elapsed: 0.0 };
                    continue;
                }
                let target = spot.approach_point(ctx.grid, pos);
                gathering.phase = GatherPhase::ToSource {
                    attempts: walk(&mut commands, entity, moving, attempts, target),
                };
            }
            GatherPhase::Working { elapsed } => {
                let Some(spot) = live_source(&sources, gathering.source) else {
                    gathering.phase = GatherPhase::ToSource { attempts: 0 };
                    continue;
                };
                facing.left = spot.pos.x < pos.x;
                let elapsed = elapsed + dt;
                let work_secs = faster_secs(
                    balance.gather(gathering.kind).work_secs,
                    gather_speed_multiplier(&cards.collection, gathering.kind),
                );
                if elapsed < work_secs {
                    gathering.phase = GatherPhase::Working { elapsed };
                    continue;
                }
                let carried = carrying.map_or(0, |c| c.amount);
                let Ok((_, _, mut source, _)) = sources.get_mut(spot.entity) else {
                    continue;
                };
                let taken = take_load(
                    source.amount,
                    balance.carry_capacity + carry_bonus(&cards.collection),
                    carried,
                );
                source.amount -= taken;
                if source.amount == 0 {
                    deplete_source(&mut commands, &mut grid, spot.entity, source.kind);
                }
                commands.entity(entity).insert(Carrying {
                    kind: gathering.kind,
                    amount: carried + taken,
                });
                gathering.last_source_pos = spot.pos;
                gathering.phase = GatherPhase::ToDropOff { attempts: 0 };
            }
            GatherPhase::ToDropOff { attempts } => {
                let Some(footprint) = nearest_drop_off(&drop_offs, pos) else {
                    commands.entity(entity).remove::<Gathering>();
                    continue;
                };
                if distance_to_rect(pos, footprint_rect(&footprint)) <= ctx.reach {
                    if let Some(load) = carrying {
                        let amount = harvest.scale(load.amount);
                        stockpile.add(load.kind, amount);
                        delivered.write(ResourceDelivered {
                            kind: load.kind,
                            amount,
                        });
                    }
                    commands
                        .entity(entity)
                        .remove::<(Carrying, MoveTarget, Path)>();
                    gathering.phase = GatherPhase::ToSource { attempts: 0 };
                    continue;
                }
                let target = nearest_adjacent_free(ctx.grid, &footprint, pos)
                    .map(tile_center)
                    .unwrap_or_else(|| footprint_rect(&footprint).center());
                gathering.phase = GatherPhase::ToDropOff {
                    attempts: walk(&mut commands, entity, moving, attempts, target),
                };
            }
        }
    }
}

fn retarget(
    commands: &mut Commands,
    entity: Entity,
    gathering: &mut Gathering,
    carrying: Option<&Carrying>,
    sources: &SourceQuery,
    ctx: &GatherContext,
) {
    let found = replacement_source(
        sources,
        gathering.kind,
        gathering.last_source_pos,
        ctx.search_radius,
    );
    match (found, carrying) {
        (Some(next), _) => {
            gathering.source = next;
            gathering.phase = GatherPhase::ToSource { attempts: 0 };
        }
        (None, Some(_)) => {
            gathering.phase = GatherPhase::ToDropOff { attempts: 0 };
        }
        (None, None) => {
            commands
                .entity(entity)
                .remove::<(Gathering, MoveTarget, Path)>();
        }
    }
}

fn walk(commands: &mut Commands, entity: Entity, moving: bool, attempts: u8, target: Vec2) -> u8 {
    if moving {
        return attempts;
    }
    if attempts >= MAX_MOVE_ATTEMPTS {
        commands.entity(entity).remove::<Gathering>();
        return attempts;
    }
    commands.entity(entity).insert(MoveTarget(target));
    attempts + 1
}

fn nearest_drop_off(drop_offs: &Query<&Footprint, With<DropOff>>, from: Vec2) -> Option<Footprint> {
    drop_offs
        .iter()
        .min_by(|a, b| {
            let da = distance_to_rect(from, footprint_rect(a));
            let db = distance_to_rect(from, footprint_rect(b));
            da.total_cmp(&db)
        })
        .copied()
}

const GOLD_STONE_FRAME: u32 = 128;
const STUMP_FRAME: UVec2 = UVec2::new(192, 256);

pub fn gold_stone_path(stage: u32) -> String {
    format!("tiny_swords/Terrain/Resources/Gold/Gold Stones/Gold Stone {stage}.png")
}

pub fn stump_path(kind: PropKind) -> &'static str {
    match kind {
        PropKind::TreeAlt => "tiny_swords/Terrain/Resources/Wood/Trees/Stump 2.png",
        _ => "tiny_swords/Terrain/Resources/Wood/Trees/Stump 1.png",
    }
}

fn show_gold_stone_stage(
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    mut stones: Query<(&Source, &PropKind, &mut Sprite), Or<(Changed<Source>, Added<Sprite>)>>,
) {
    for (source, kind, mut sprite) in &mut stones {
        if *kind != PropKind::Gold {
            continue;
        }
        let stage = gold_stone_stage(source.amount, source.initial);
        let sheet = Sheet::load(
            &asset_server,
            &mut layouts,
            &gold_stone_path(stage),
            UVec2::splat(GOLD_STONE_FRAME),
            1,
        );
        *sprite = sheet.sprite(0);
    }
}

fn show_stumps(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    mut stumps: Query<(Entity, &PropKind, &mut Sprite), Added<Stump>>,
) {
    for (entity, kind, mut sprite) in &mut stumps {
        let sheet = Sheet::load(
            &asset_server,
            &mut layouts,
            stump_path(*kind),
            STUMP_FRAME,
            1,
        );
        *sprite = sheet.sprite(0);
        commands
            .entity(entity)
            .remove::<crate::world::sprites::FrameAnimation>();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::grid::world_to_tile;
    use crate::core::sim::Sim;

    fn fast_pawns(balance: &mut Balance) {
        balance.pawn.speed = 4000.0;
        balance.starting_stock = Stockpile::default();
        balance.carry_capacity = 5;
        for kind in [ResourceKind::Wood, ResourceKind::Gold, ResourceKind::Meat] {
            balance.gather_mut(kind).work_secs = 2.0;
        }
    }

    fn sim_with_castle(edit: impl FnOnce(&mut Balance)) -> Sim {
        let mut sim = Sim::with_balance(edit);
        sim.spawn_castle();
        sim
    }

    #[test]
    fn gold_stone_stage_shrinks_with_remaining_amount() {
        assert_eq!(gold_stone_stage(240, 240), 6);
        assert_eq!(gold_stone_stage(201, 240), 6);
        assert_eq!(gold_stone_stage(200, 240), 5);
        assert_eq!(gold_stone_stage(120, 240), 3);
        assert_eq!(gold_stone_stage(1, 240), 1);
        assert_eq!(gold_stone_stage(0, 240), 1);
        assert_eq!(gold_stone_stage(3, 3), 6);
    }

    #[test]
    fn gold_stone_stage_never_grows_as_amount_drops() {
        let mut previous = gold_stone_stage(100, 100);
        for remaining in (0..100).rev() {
            let stage = gold_stone_stage(remaining, 100);
            assert!(stage <= previous);
            previous = stage;
        }
    }

    #[test]
    fn load_is_limited_by_capacity_and_availability() {
        assert_eq!(take_load(100, 5, 0), 5);
        assert_eq!(take_load(3, 5, 0), 3);
        assert_eq!(take_load(100, 5, 4), 1);
        assert_eq!(take_load(100, 5, 7), 0);
    }

    #[test]
    fn ring_surrounds_footprint() {
        let ring: Vec<IVec2> = ring_around(IVec2::new(2, 2), IVec2::ONE).collect();
        assert_eq!(ring.len(), 8);
        assert!(!ring.contains(&IVec2::new(2, 2)));
        assert_eq!(
            ring_around(IVec2::ZERO, IVec2::new(5, 3)).count(),
            7 * 5 - 15
        );
    }

    #[test]
    fn idle_pawn_does_not_gather() {
        let mut sim = sim_with_castle(fast_pawns);
        sim.spawn_prop(PropKind::Gold, IVec2::new(7, 6));
        sim.spawn_player(UnitKind::Pawn, IVec2::new(6, 7));
        sim.run_secs(20.0);
        assert_eq!(sim.resource::<Stockpile>(), Stockpile::default());
    }

    #[test]
    fn pawn_gathering_gold_delivers_expected_amount() {
        let mut sim = sim_with_castle(fast_pawns);
        let gold = sim.spawn_prop(PropKind::Gold, IVec2::new(7, 6));
        let pawn = sim.spawn_player(UnitKind::Pawn, IVec2::new(6, 7));
        sim.gather(&[pawn], gold);
        sim.run_secs(21.0);
        let stock = sim.resource::<Stockpile>();
        assert_eq!(stock.gold, 10 * 5);
        assert_eq!(stock.wood + stock.meat, 0);
    }

    #[test]
    fn gold_stone_loses_what_was_gathered() {
        let mut sim = sim_with_castle(fast_pawns);
        let gold = sim.spawn_prop(PropKind::Gold, IVec2::new(7, 6));
        let initial = sim.get::<Source>(gold).amount;
        let pawn = sim.spawn_player(UnitKind::Pawn, IVec2::new(6, 7));
        sim.gather(&[pawn], gold);
        sim.run_secs(15.0);
        let delivered = sim.resource::<Stockpile>().gold;
        let carried = sim
            .world()
            .get::<Carrying>(pawn)
            .map_or(0, |load| load.amount);
        assert!(delivered > 0);
        assert_eq!(
            sim.get::<Source>(gold).amount,
            initial - delivered - carried
        );
    }

    #[test]
    fn pawn_gathering_with_default_speed_walks_back_and_forth() {
        let mut sim = sim_with_castle(|b| b.starting_stock = Stockpile::default());
        let gold = sim.spawn_prop(PropKind::Gold, IVec2::new(13, 4));
        let pawn = sim.spawn_player(UnitKind::Pawn, IVec2::new(10, 5));
        sim.gather(&[pawn], gold);
        let capacity = sim.resource::<Balance>().carry_capacity;
        assert!(sim.run_until(60.0, |s| s.resource::<Stockpile>().gold >= capacity * 3));
    }

    #[test]
    fn pawns_deliver_wood_and_meat_to_the_right_stock() {
        let mut sim = sim_with_castle(fast_pawns);
        let tree = sim.spawn_prop(PropKind::Tree, IVec2::new(2, 7));
        let sheep = sim.spawn_prop(PropKind::Sheep, IVec2::new(10, 7));
        let lumberjack = sim.spawn_player(UnitKind::Pawn, IVec2::new(3, 7));
        let butcher = sim.spawn_player(UnitKind::Pawn, IVec2::new(9, 7));
        sim.gather(&[lumberjack], tree);
        sim.gather(&[butcher], sheep);
        sim.run_secs(5.0);
        let stock = sim.resource::<Stockpile>();
        assert_eq!(stock.wood, 10);
        assert_eq!(stock.meat, 10);
        assert_eq!(stock.gold, 0);
    }

    #[test]
    fn depleted_sources_disappear_or_become_stumps() {
        let mut sim = sim_with_castle(|b| {
            fast_pawns(b);
            b.wood.source_amount = 5;
            b.gold.source_amount = 5;
            b.meat.source_amount = 5;
        });
        let tree = sim.spawn_prop(PropKind::Tree, IVec2::new(2, 7));
        let gold = sim.spawn_prop(PropKind::Gold, IVec2::new(7, 6));
        let sheep = sim.spawn_prop(PropKind::Sheep, IVec2::new(10, 7));
        let pawns = [
            sim.spawn_player(UnitKind::Pawn, IVec2::new(3, 7)),
            sim.spawn_player(UnitKind::Pawn, IVec2::new(6, 7)),
            sim.spawn_player(UnitKind::Pawn, IVec2::new(9, 7)),
        ];
        sim.gather(&[pawns[0]], tree);
        sim.gather(&[pawns[1]], gold);
        sim.gather(&[pawns[2]], sheep);
        sim.run_secs(5.0);
        assert!(sim.has::<Stump>(tree) && !sim.has::<Source>(tree));
        assert!(!sim.grid().is_free(IVec2::new(2, 7)));
        assert!(!sim.is_alive(gold));
        assert!(sim.grid().is_free(IVec2::new(7, 6)));
        assert!(!sim.is_alive(sheep));
        assert_eq!(
            sim.resource::<Stockpile>(),
            Stockpile {
                wood: 5,
                gold: 5,
                meat: 5
            }
        );
    }

    #[test]
    fn pawn_moves_on_to_nearest_source_of_same_kind() {
        let mut sim = sim_with_castle(|b| {
            fast_pawns(b);
            b.gold.source_amount = 10;
        });
        let first = sim.spawn_prop(PropKind::Gold, IVec2::new(7, 6));
        let near = sim.spawn_prop(PropKind::Gold, IVec2::new(9, 5));
        let far = sim.spawn_prop(PropKind::Gold, IVec2::new(14, 5));
        sim.spawn_prop(PropKind::Tree, IVec2::new(8, 6));
        let pawn = sim.spawn_player(UnitKind::Pawn, IVec2::new(6, 7));
        sim.gather(&[pawn], first);
        sim.run_secs(7.0);
        assert!(!sim.is_alive(first));
        assert_eq!(sim.get::<Source>(far).amount, 10);
        assert!(sim.get::<Source>(near).amount < 10);
        assert_eq!(sim.resource::<Stockpile>().wood, 0);
    }

    #[test]
    fn pawn_stops_when_no_source_of_same_kind_is_near() {
        let mut sim = sim_with_castle(|b| {
            fast_pawns(b);
            b.gold.source_amount = 5;
            b.source_search_radius_tiles = 4.0;
        });
        let gold = sim.spawn_prop(PropKind::Gold, IVec2::new(7, 6));
        let far = sim.spawn_prop(PropKind::Gold, IVec2::new(20, 5));
        sim.spawn_prop(PropKind::Tree, IVec2::new(8, 6));
        let pawn = sim.spawn_player(UnitKind::Pawn, IVec2::new(6, 7));
        sim.gather(&[pawn], gold);
        sim.run_secs(8.0);
        assert!(!sim.is_alive(gold));
        assert!(!sim.has::<Gathering>(pawn));
        assert!(!sim.has::<Carrying>(pawn));
        assert_eq!(sim.get::<Source>(far).amount, 5);
        assert_eq!(sim.resource::<Stockpile>().gold, 5);
        let parked = sim.pos(pawn);
        sim.run_secs(3.0);
        assert!(sim.pos(pawn).distance(parked) < 1.0);
    }

    #[test]
    fn move_order_interrupts_gathering() {
        let mut sim = sim_with_castle(fast_pawns);
        let gold = sim.spawn_prop(PropKind::Gold, IVec2::new(7, 6));
        let pawn = sim.spawn_player(UnitKind::Pawn, IVec2::new(6, 7));
        sim.gather(&[pawn], gold);
        sim.run_secs(1.0);
        sim.move_units(&[pawn], tile_center(IVec2::new(15, 4)));
        sim.run_secs(10.0);
        assert!(!sim.has::<Gathering>(pawn));
        assert_eq!(sim.resource::<Stockpile>().gold, 0);
    }

    #[test]
    fn troops_ignore_gather_orders() {
        let mut sim = sim_with_castle(fast_pawns);
        let gold = sim.spawn_prop(PropKind::Gold, IVec2::new(12, 6));
        let warrior = sim.spawn_player(UnitKind::Warrior, IVec2::new(6, 7));
        sim.gather(&[warrior], gold);
        sim.run_secs(10.0);
        assert!(!sim.has::<Gathering>(warrior));
        assert_eq!(
            sim.get::<Source>(gold).amount,
            sim.get::<Source>(gold).initial
        );
        assert!(world_to_tile(sim.pos(warrior)).distance_squared(IVec2::new(12, 6)) <= 2);
    }

    #[test]
    fn new_run_starts_with_castle_three_pawns_two_warriors_and_starting_stock() {
        let mut sim = Sim::new_run();
        sim.step();
        let balance = sim.resource::<Balance>();
        assert_eq!(sim.resource::<Stockpile>(), balance.starting_stock);
        let kinds: Vec<UnitKind> = sim
            .world_mut()
            .query::<&UnitKind>()
            .iter(sim.app.world())
            .copied()
            .collect();
        assert_eq!(kinds.iter().filter(|k| **k == UnitKind::Pawn).count(), 3);
        assert_eq!(kinds.iter().filter(|k| **k == UnitKind::Warrior).count(), 2);
        assert_eq!(sim.count::<DropOff>(), 1);
        assert!(sim.count::<Source>() > 0);
    }
}
