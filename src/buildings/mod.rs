use std::collections::{HashMap, VecDeque};

use bevy::prelude::*;
use bevy::sprite::Anchor;

use crate::cards::CardCollection;
use crate::cards::effects::PlayerCards;
use crate::cards::effects::Unlocks;
use crate::cards::modifiers::{
    construction_speed_multiplier, faster_secs, house_population_bonus, training_speed_multiplier,
};
use crate::core::balance::Balance;
use crate::core::grid::{Grid, footprint_tiles, tile_center, world_to_tile};
use crate::core::orders::{ActiveOrder, Order, OrderKind};
use crate::core::rng::GameRng;
use crate::economy::{
    DropOff, Gathering, Source, Stockpile, distance_to_rect, footprint_rect, nearest_adjacent_free,
};
use crate::game::GameSet;
use crate::rounds::restart::RunSetup;
use crate::units::combat::Health;
use crate::units::shelter::{SeekingShelter, Sheltered};
use crate::units::{Facing, MoveTarget, Path, Team, Unit, UnitKind, spawn_player_unit};
use crate::world::map::{
    CASTLE_TILE, Footprint, MAP_HEIGHT, MAP_WIDTH, TILE, footprint_for, is_edge_tile,
};
use crate::world::sprites::YSort;

pub mod destruction;
pub mod repair;
pub mod tower;

pub struct BuildingsPlugin;

impl Plugin for BuildingsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Population>()
            .add_systems(RunSetup, spawn_starting_castle)
            .add_systems(
                FixedUpdate,
                (apply_building_orders, apply_training_orders)
                    .chain()
                    .in_set(GameSet::Orders),
            )
            .add_systems(
                FixedUpdate,
                (run_builders, advance_foundations, advance_training)
                    .chain()
                    .in_set(GameSet::Economy),
            )
            .add_systems(
                FixedUpdate,
                (destroy_buildings, update_population)
                    .chain()
                    .in_set(GameSet::Cleanup),
            );
        app.add_plugins((
            destruction::DestructionPlugin,
            tower::TowerPlugin,
            repair::RepairPlugin,
        ));
    }
}

pub struct BuildingsViewPlugin;

impl Plugin for BuildingsViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (attach_building_sprites, show_foundation_progress));
        app.add_plugins(destruction::DestructionViewPlugin);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BuildingKind {
    Castle,
    House,
    Barracks,
    Tower,
    Archery,
    Monastery,
}

impl BuildingKind {
    pub const BUILDABLE: [BuildingKind; 5] = [
        BuildingKind::House,
        BuildingKind::Barracks,
        BuildingKind::Tower,
        BuildingKind::Archery,
        BuildingKind::Monastery,
    ];

    pub fn trains(self) -> &'static [UnitKind] {
        match self {
            BuildingKind::Castle => &[UnitKind::Pawn],
            BuildingKind::Barracks => &[UnitKind::Warrior, UnitKind::Lancer],
            BuildingKind::Archery => &[UnitKind::Archer],
            BuildingKind::Monastery => &[UnitKind::Monk],
            BuildingKind::House | BuildingKind::Tower => &[],
        }
    }

    pub fn can_train(self, unit: UnitKind) -> bool {
        self.trains().contains(&unit)
    }

    pub fn is_buildable(self) -> bool {
        Self::BUILDABLE.contains(&self)
    }

    pub fn name(self) -> &'static str {
        match self {
            BuildingKind::Castle => "Castelo",
            BuildingKind::House => "Casa",
            BuildingKind::Barracks => "Quartel",
            BuildingKind::Tower => "Torre",
            BuildingKind::Archery => "Arquearia",
            BuildingKind::Monastery => "Monastério",
        }
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Building {
    pub kind: BuildingKind,
}

#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct Foundation {
    pub progress: f32,
}

#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HouseStyle(pub usize);

#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Trained;

pub const HOUSE_STYLES: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Training {
    pub unit: UnitKind,
    pub elapsed: f32,
}

#[derive(Component, Clone, Debug, Default, PartialEq)]
pub struct TrainingQueue {
    pub items: VecDeque<Training>,
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct RallyPoint(pub Vec2);

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Constructing {
    pub foundation: Entity,
    pub working: bool,
    attempts: u8,
    closest: f32,
}

impl Constructing {
    pub fn new(foundation: Entity) -> Self {
        Self {
            foundation,
            working: false,
            attempts: 0,
            closest: f32::INFINITY,
        }
    }

    pub fn note_distance(&mut self, distance: f32) {
        if distance < self.closest - PROGRESS_STEP {
            self.closest = distance;
            self.attempts = 0;
        }
    }
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Population {
    pub used: u32,
    pub limit: u32,
}

impl Population {
    pub fn has_room(&self) -> bool {
        self.used < self.limit
    }
}

const MAX_MOVE_ATTEMPTS: u8 = 3;
const PROGRESS_STEP: f32 = TILE / 2.0;

pub fn population_limit(base: u32, bonus_per_house: u32, houses: u32) -> u32 {
    base + bonus_per_house * houses
}

pub fn build_rate(builders: u32, build_secs: f32) -> f32 {
    if build_secs <= 0.0 {
        return f32::INFINITY;
    }
    builders as f32 / build_secs
}

pub fn footprint_min_under(cursor: Vec2, size: IVec2) -> IVec2 {
    world_to_tile(cursor - (size - IVec2::ONE).as_vec2() * TILE / 2.0)
}

pub fn castle_min_tile() -> IVec2 {
    footprint_for(CASTLE_TILE, Balance::default().castle.size).min
}

pub fn building_anchor(footprint: &Footprint) -> Vec2 {
    Vec2::new(
        footprint_rect(footprint).center().x,
        tile_center(footprint.min).y,
    )
}

pub fn is_buildable_tile(grid: &Grid, tile: IVec2) -> bool {
    grid.is_free(tile) && !is_edge_tile(tile.x as u32, tile.y as u32, MAP_WIDTH, MAP_HEIGHT)
}

pub fn placement_valid(
    grid: &Grid,
    min: IVec2,
    size: IVec2,
    blockers: impl IntoIterator<Item = Vec2>,
    blocker_radius: f32,
) -> bool {
    if !footprint_tiles(min, size).all(|tile| is_buildable_tile(grid, tile)) {
        return false;
    }
    let area = footprint_rect(&Footprint { min, size });
    blockers
        .into_iter()
        .all(|pos| distance_to_rect(pos, area) >= blocker_radius)
}

pub fn spawn_tile(grid: &Grid, footprint: &Footprint, rally: Option<Vec2>) -> Option<IVec2> {
    let toward = rally.unwrap_or_else(|| building_anchor(footprint) - Vec2::Y * TILE);
    nearest_adjacent_free(grid, footprint, toward)
        .or_else(|| grid.nearest_free(footprint.min - IVec2::Y))
}

fn spawn_structure(
    commands: &mut Commands,
    grid: &mut Grid,
    kind: BuildingKind,
    footprint: Footprint,
    health: f32,
) -> Entity {
    let pos = building_anchor(&footprint);
    let entity = commands
        .spawn((
            Name::new(kind.name()),
            Building { kind },
            Team::Player,
            footprint,
            Health {
                current: health,
                max: health,
            },
            Transform::from_translation(pos.extend(0.0)),
        ))
        .id();
    grid.occupy(footprint.min, footprint.size, entity);
    if !kind.trains().is_empty() {
        commands.entity(entity).insert(TrainingQueue::default());
    }
    if kind == BuildingKind::Castle {
        commands.entity(entity).insert(DropOff);
    }
    entity
}

pub fn spawn_building(
    commands: &mut Commands,
    grid: &mut Grid,
    balance: &Balance,
    kind: BuildingKind,
    min: IVec2,
    style: usize,
) -> Entity {
    let stats = balance.building(kind);
    let footprint = Footprint {
        min,
        size: stats.size,
    };
    let entity = spawn_structure(commands, grid, kind, footprint, stats.max_health);
    commands.entity(entity).insert(HouseStyle(style));
    entity
}

pub fn spawn_foundation(
    commands: &mut Commands,
    grid: &mut Grid,
    balance: &Balance,
    kind: BuildingKind,
    min: IVec2,
    style: usize,
) -> Entity {
    let footprint = Footprint {
        min,
        size: balance.building(kind).size,
    };
    let entity = spawn_structure(commands, grid, kind, footprint, balance.foundation_health);
    commands
        .entity(entity)
        .insert((Foundation::default(), HouseStyle(style)));
    entity
}

fn spawn_starting_castle(mut commands: Commands, mut grid: ResMut<Grid>, balance: Res<Balance>) {
    spawn_building(
        &mut commands,
        &mut grid,
        &balance,
        BuildingKind::Castle,
        castle_min_tile(),
        0,
    );
}

type IdlePawnQuery<'w, 's> = Query<
    'w,
    's,
    (Entity, &'static Transform, &'static UnitKind, &'static Team),
    (
        With<Unit>,
        Without<Gathering>,
        Without<Constructing>,
        Without<MoveTarget>,
        Without<Path>,
        Without<ActiveOrder>,
        Without<Sheltered>,
        Without<SeekingShelter>,
    ),
>;

fn nearest_idle_pawn(idle: &IdlePawnQuery, near: Vec2) -> Option<Entity> {
    idle.iter()
        .filter(|(_, _, kind, team)| **kind == UnitKind::Pawn && **team == Team::Player)
        .min_by(|a, b| {
            let da = a.1.translation.truncate().distance_squared(near);
            let db = b.1.translation.truncate().distance_squared(near);
            da.total_cmp(&db)
        })
        .map(|(entity, ..)| entity)
}

fn assign_builders(commands: &mut Commands, pawns: &[Entity], foundation: Entity) {
    for pawn in pawns {
        commands
            .entity(*pawn)
            .remove::<(MoveTarget, Path, ActiveOrder, Gathering)>()
            .insert(Constructing::new(foundation));
    }
}

fn apply_building_orders(
    mut commands: Commands,
    mut orders: MessageReader<Order>,
    balance: Res<Balance>,
    unlocks: Res<Unlocks>,
    mut grid: ResMut<Grid>,
    mut stockpile: ResMut<Stockpile>,
    mut rng: ResMut<GameRng>,
    units: Query<(&Transform, &UnitKind, &Team), With<Unit>>,
    idle: IdlePawnQuery,
    loose_sources: Query<&Transform, (With<Source>, Without<Footprint>)>,
    foundations: Query<&Building, With<Foundation>>,
) {
    for order in orders.read() {
        let pawns: Vec<Entity> = order
            .units
            .iter()
            .copied()
            .filter(|e| {
                units
                    .get(*e)
                    .is_ok_and(|(_, kind, team)| *kind == UnitKind::Pawn && *team == Team::Player)
            })
            .collect();
        match order.kind {
            OrderKind::Build { kind, tile } => {
                if !kind.is_buildable() || !unlocks.allows_building(kind) {
                    continue;
                }
                let stats = balance.building(kind);
                if stockpile.wood < stats.wood_cost {
                    continue;
                }
                let blockers = units
                    .iter()
                    .map(|(t, ..)| t.translation.truncate())
                    .chain(loose_sources.iter().map(|t| t.translation.truncate()));
                if !placement_valid(&grid, tile, stats.size, blockers, balance.unit_radius) {
                    continue;
                }
                stockpile.wood -= stats.wood_cost;
                let style = match kind {
                    BuildingKind::House => rng.below(HOUSE_STYLES),
                    _ => 0,
                };
                let foundation =
                    spawn_foundation(&mut commands, &mut grid, &balance, kind, tile, style);
                let builders = if pawns.is_empty() {
                    let center = footprint_rect(&Footprint {
                        min: tile,
                        size: stats.size,
                    })
                    .center();
                    nearest_idle_pawn(&idle, center).into_iter().collect()
                } else {
                    pawns
                };
                assign_builders(&mut commands, &builders, foundation);
            }
            OrderKind::Construct(target) => {
                if foundations.contains(target) {
                    assign_builders(&mut commands, &pawns, target);
                }
            }
            OrderKind::CancelFoundation(target) => {
                let Ok(building) = foundations.get(target) else {
                    continue;
                };
                stockpile.wood += balance.building(building.kind).wood_cost;
                grid.release(target);
                commands.entity(target).despawn();
            }
            _ => {
                for unit in &order.units {
                    if let Ok(mut entity) = commands.get_entity(*unit) {
                        entity.remove::<Constructing>();
                    }
                }
            }
        }
    }
}

pub fn tally_population(
    balance: &Balance,
    upgrades: &CardCollection,
    alive: u32,
    structures: impl IntoIterator<Item = (BuildingKind, u32)>,
) -> Population {
    let mut queued = 0;
    let mut houses = 0;
    for (kind, in_queue) in structures {
        queued += in_queue;
        if kind == BuildingKind::House {
            houses += 1;
        }
    }
    Population {
        used: alive + queued,
        limit: population_limit(
            balance.base_population,
            house_population_bonus(upgrades, balance.house_population_bonus),
            houses,
        ),
    }
}

fn alive_player_units(units: &Query<&Team, With<Unit>>) -> u32 {
    units.iter().filter(|team| **team == Team::Player).count() as u32
}

type CompletedQuery<'w, 's, Q> = Query<'w, 's, (&'static Building, Q), Without<Foundation>>;

fn queue_len(queue: Option<&TrainingQueue>) -> u32 {
    queue.map_or(0, |q| q.items.len() as u32)
}

fn apply_training_orders(
    mut commands: Commands,
    mut orders: MessageReader<Order>,
    balance: Res<Balance>,
    cards: Res<PlayerCards>,
    unlocks: Res<Unlocks>,
    mut stockpile: ResMut<Stockpile>,
    units: Query<&Team, With<Unit>>,
    mut structures: CompletedQuery<Option<&mut TrainingQueue>>,
) {
    let mut population: Option<Population> = None;
    for order in orders.read() {
        match order.kind {
            OrderKind::Train { building, unit } => {
                let room = population.get_or_insert_with(|| {
                    tally_population(
                        &balance,
                        &cards.collection,
                        alive_player_units(&units),
                        structures.iter().map(|(b, q)| (b.kind, queue_len(q))),
                    )
                });
                let Ok((info, Some(mut queue))) = structures.get_mut(building) else {
                    continue;
                };
                let cost = balance.training(unit).gold_cost;
                let accepted = info.kind.can_train(unit)
                    && unlocks.allows_unit(unit)
                    && stockpile.gold >= cost
                    && queue.items.len() < balance.training_queue_limit
                    && room.has_room();
                if !accepted {
                    continue;
                }
                stockpile.gold -= cost;
                room.used += 1;
                queue.items.push_back(Training { unit, elapsed: 0.0 });
            }
            OrderKind::CancelTraining { building, index } => {
                let Ok((_, Some(mut queue))) = structures.get_mut(building) else {
                    continue;
                };
                if let Some(item) = queue.items.remove(index) {
                    stockpile.gold += balance.training(item.unit).gold_cost;
                    if let Some(room) = population.as_mut() {
                        room.used = room.used.saturating_sub(1);
                    }
                }
            }
            OrderKind::SetRallyPoint { building, point }
                if structures.get(building).is_ok_and(|(_, q)| q.is_some()) =>
            {
                commands.entity(building).insert(RallyPoint(point));
            }
            _ => {}
        }
    }
}

type BuilderQuery<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Transform,
        &'static mut Constructing,
        &'static mut Facing,
        Has<MoveTarget>,
        Has<Path>,
    ),
    With<Unit>,
>;

fn run_builders(
    mut commands: Commands,
    balance: Res<Balance>,
    grid: Res<Grid>,
    mut builders: BuilderQuery,
    foundations: Query<&Footprint, With<Foundation>>,
) {
    for (entity, transform, mut job, mut facing, has_target, has_path) in &mut builders {
        let Ok(footprint) = foundations.get(job.foundation) else {
            commands
                .entity(entity)
                .remove::<(Constructing, MoveTarget, Path)>();
            continue;
        };
        let pos = transform.translation.truncate();
        let area = footprint_rect(footprint);
        let distance = distance_to_rect(pos, area);
        if distance <= balance.interact_reach {
            if has_target || has_path {
                commands.entity(entity).remove::<(MoveTarget, Path)>();
            }
            job.working = true;
            facing.left = area.center().x < pos.x;
            continue;
        }
        job.working = false;
        if has_target || has_path {
            continue;
        }
        job.note_distance(distance);
        if job.attempts >= MAX_MOVE_ATTEMPTS {
            commands.entity(entity).remove::<Constructing>();
            continue;
        }
        let target = nearest_adjacent_free(&grid, footprint, pos)
            .map(tile_center)
            .unwrap_or(area.center());
        commands.entity(entity).insert(MoveTarget(target));
        job.attempts += 1;
    }
}

fn advance_foundations(
    mut commands: Commands,
    time: Res<Time>,
    balance: Res<Balance>,
    cards: Res<PlayerCards>,
    builders: Query<&Constructing>,
    mut foundations: Query<(Entity, &Building, &mut Foundation, &mut Health)>,
) {
    let mut working: HashMap<Entity, u32> = HashMap::new();
    for job in builders.iter().filter(|job| job.working) {
        *working.entry(job.foundation).or_default() += 1;
    }
    let dt = time.delta_secs();
    for (entity, building, mut foundation, mut health) in &mut foundations {
        let count = working.get(&entity).copied().unwrap_or(0);
        if count == 0 {
            continue;
        }
        let stats = balance.building(building.kind);
        let build_secs = faster_secs(
            stats.build_secs,
            construction_speed_multiplier(&cards.collection),
        );
        foundation.progress += dt * build_rate(count, build_secs);
        if foundation.progress >= 1.0 {
            *health = Health::full(stats.max_health);
            commands.entity(entity).remove::<Foundation>();
        }
    }
}

fn advance_training(
    mut commands: Commands,
    time: Res<Time>,
    balance: Res<Balance>,
    cards: Res<PlayerCards>,
    grid: Res<Grid>,
    units: Query<&Team, With<Unit>>,
    houses: Query<&Building, Without<Foundation>>,
    mut trainers: Query<(&Footprint, &mut TrainingQueue, Option<&RallyPoint>), Without<Foundation>>,
) {
    let mut alive = alive_player_units(&units);
    let house_count = houses
        .iter()
        .filter(|b| b.kind == BuildingKind::House)
        .count() as u32;
    let limit = population_limit(
        balance.base_population,
        house_population_bonus(&cards.collection, balance.house_population_bonus),
        house_count,
    );
    let dt = time.delta_secs();
    for (footprint, mut queue, rally) in &mut trainers {
        let Some(front) = queue.items.front_mut() else {
            continue;
        };
        let train_secs = faster_secs(
            balance.training(front.unit).train_secs,
            training_speed_multiplier(&cards.collection),
        );
        front.elapsed = (front.elapsed + dt).min(train_secs);
        if front.elapsed < train_secs || alive >= limit {
            continue;
        }
        let Some(tile) = spawn_tile(&grid, footprint, rally.map(|r| r.0)) else {
            continue;
        };
        let Some(done) = queue.items.pop_front() else {
            continue;
        };
        let unit = spawn_player_unit(&mut commands, done.unit, tile_center(tile));
        commands.entity(unit).insert(Trained);
        if let Some(rally) = rally {
            commands
                .entity(unit)
                .insert((MoveTarget(rally.0), ActiveOrder::Move(rally.0)));
        }
        alive += 1;
    }
}

fn destroy_buildings(
    mut commands: Commands,
    mut grid: ResMut<Grid>,
    buildings: Query<(Entity, &Building, &Health)>,
) {
    for (entity, building, health) in &buildings {
        if building.kind == BuildingKind::Castle || !health.is_dead() {
            continue;
        }
        grid.release(entity);
        commands.entity(entity).despawn();
    }
}

fn update_population(
    balance: Res<Balance>,
    cards: Res<PlayerCards>,
    mut population: ResMut<Population>,
    units: Query<&Team, With<Unit>>,
    structures: CompletedQuery<Option<&TrainingQueue>>,
) {
    let current = tally_population(
        &balance,
        &cards.collection,
        alive_player_units(&units),
        structures.iter().map(|(b, q)| (b.kind, queue_len(q))),
    );
    if *population != current {
        *population = current;
    }
}

struct BuildingArt {
    path: &'static str,
    anchor_y: f32,
}

const HOUSE_PATHS: [&str; HOUSE_STYLES] = [
    "tiny_swords/Buildings/Blue Buildings/House1.png",
    "tiny_swords/Buildings/Blue Buildings/House2.png",
    "tiny_swords/Buildings/Blue Buildings/House3.png",
];

fn building_art(kind: BuildingKind, style: usize) -> BuildingArt {
    match kind {
        BuildingKind::Castle => BuildingArt {
            path: "tiny_swords/Buildings/Blue Buildings/Castle.png",
            anchor_y: -0.42,
        },
        BuildingKind::House => BuildingArt {
            path: HOUSE_PATHS[style % HOUSE_STYLES],
            anchor_y: -0.28,
        },
        BuildingKind::Barracks => BuildingArt {
            path: "tiny_swords/Buildings/Blue Buildings/Barracks.png",
            anchor_y: -0.363,
        },
        BuildingKind::Tower => BuildingArt {
            path: "tiny_swords/Buildings/Blue Buildings/Tower.png",
            anchor_y: -0.305,
        },
        BuildingKind::Archery => BuildingArt {
            path: "tiny_swords/Buildings/Blue Buildings/Archery.png",
            anchor_y: -0.344,
        },
        BuildingKind::Monastery => BuildingArt {
            path: "tiny_swords/Buildings/Blue Buildings/Monastery.png",
            anchor_y: -0.394,
        },
    }
}

pub fn building_image_path(kind: BuildingKind) -> &'static str {
    building_art(kind, 0).path
}

pub fn building_sprite(
    asset_server: &AssetServer,
    kind: BuildingKind,
    style: usize,
) -> (Sprite, Anchor) {
    let art = building_art(kind, style);
    (
        Sprite::from_image(asset_server.load(art.path)),
        Anchor(Vec2::new(0.0, art.anchor_y)),
    )
}

pub fn foundation_tint(progress: f32) -> Color {
    let p = progress.clamp(0.0, 1.0);
    let shade = 0.5 + 0.35 * p;
    Color::srgba(shade, shade, shade, 0.5 + 0.35 * p)
}

fn attach_building_sprites(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    buildings: Query<(Entity, &Building, Option<&HouseStyle>), Added<Building>>,
) {
    for (entity, building, style) in &buildings {
        let style = style.map_or(0, |s| s.0);
        let (sprite, anchor) = building_sprite(&asset_server, building.kind, style);
        commands.entity(entity).insert((sprite, anchor, YSort));
    }
}

fn show_foundation_progress(
    mut foundations: Query<(&Foundation, &mut Sprite)>,
    mut finished: RemovedComponents<Foundation>,
    mut sprites: Query<&mut Sprite, Without<Foundation>>,
) {
    for (foundation, mut sprite) in &mut foundations {
        sprite.color = foundation_tint(foundation.progress);
    }
    for entity in finished.read() {
        if let Ok(mut sprite) = sprites.get_mut(entity) {
            sprite.color = Color::WHITE;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::effects::Unlock;
    use crate::core::sim::Sim;
    use crate::economy::ResourceKind;
    use crate::game::Scenario;
    use crate::world::map::PropKind;

    const SPOT: IVec2 = IVec2::new(12, 6);

    fn plain(balance: &mut Balance) {
        balance.starting_stock = Stockpile {
            wood: 200,
            gold: 200,
            meat: 0,
        };
    }

    fn build(sim: &mut Sim, units: &[Entity], kind: BuildingKind, tile: IVec2) -> Option<Entity> {
        sim.order(units, OrderKind::Build { kind, tile });
        sim.step();
        sim.grid()
            .occupant(tile)
            .filter(|e| sim.world().get::<Foundation>(*e).is_some())
    }

    fn wood(sim: &Sim) -> u32 {
        sim.resource::<Stockpile>().wood
    }

    fn gold(sim: &Sim) -> u32 {
        sim.resource::<Stockpile>().gold
    }

    #[test]
    fn population_limit_adds_house_bonus() {
        assert_eq!(population_limit(10, 5, 0), 10);
        assert_eq!(population_limit(10, 5, 3), 25);
    }

    #[test]
    fn population_room_requires_used_below_limit() {
        assert!(Population { used: 9, limit: 10 }.has_room());
        assert!(
            !Population {
                used: 10,
                limit: 10
            }
            .has_room()
        );
        assert!(
            !Population {
                used: 12,
                limit: 10
            }
            .has_room()
        );
    }

    #[test]
    fn builder_retries_while_it_keeps_getting_closer() {
        let mut job = Constructing::new(Entity::PLACEHOLDER);
        job.note_distance(500.0);
        job.attempts = MAX_MOVE_ATTEMPTS;
        job.note_distance(480.0);
        assert_eq!(job.attempts, MAX_MOVE_ATTEMPTS);
        job.note_distance(300.0);
        assert_eq!(job.attempts, 0);
    }

    #[test]
    fn more_builders_build_faster() {
        assert!(build_rate(2, 10.0) > build_rate(1, 10.0));
        assert_eq!(build_rate(0, 10.0), 0.0);
    }

    #[test]
    fn footprint_is_centered_under_cursor() {
        let cursor = tile_center(IVec2::new(5, 5));
        assert_eq!(
            footprint_min_under(cursor, IVec2::new(3, 3)),
            IVec2::new(4, 4)
        );
        assert_eq!(
            footprint_min_under(cursor, IVec2::new(5, 3)),
            IVec2::new(3, 4)
        );
        let between = cursor + Vec2::splat(TILE / 2.0 - 1.0);
        assert_eq!(
            footprint_min_under(between, IVec2::new(2, 2)),
            IVec2::new(5, 5)
        );
        let below_left = cursor - Vec2::splat(TILE / 2.0 - 1.0);
        assert_eq!(
            footprint_min_under(below_left, IVec2::new(2, 2)),
            IVec2::new(4, 4)
        );
    }

    #[test]
    fn castle_keeps_its_place_on_the_map() {
        assert_eq!(castle_min_tile(), IVec2::new(4, 9));
        let footprint = Footprint {
            min: castle_min_tile(),
            size: IVec2::new(5, 3),
        };
        assert_eq!(building_anchor(&footprint), tile_center(CASTLE_TILE));
    }

    #[test]
    fn placement_on_free_grass_is_valid() {
        let grid = Grid::default();
        assert!(placement_valid(&grid, SPOT, IVec2::new(2, 2), [], 18.0));
    }

    #[test]
    fn placement_over_building_or_source_is_invalid() {
        let mut grid = Grid::default();
        grid.occupy(SPOT + IVec2::new(1, 1), IVec2::ONE, Entity::PLACEHOLDER);
        assert!(!placement_valid(&grid, SPOT, IVec2::new(2, 2), [], 18.0));
        assert!(placement_valid(
            &grid,
            SPOT + IVec2::new(2, 0),
            IVec2::new(2, 2),
            [],
            18.0
        ));
    }

    #[test]
    fn placement_over_unit_is_invalid() {
        let grid = Grid::default();
        let inside = tile_center(SPOT);
        let beside = tile_center(SPOT + IVec2::new(-1, 0)) + Vec2::new(-20.0, 0.0);
        let touching = tile_center(SPOT) + Vec2::new(-TILE / 2.0 - 5.0, 0.0);
        assert!(!placement_valid(
            &grid,
            SPOT,
            IVec2::new(2, 2),
            [inside],
            18.0
        ));
        assert!(!placement_valid(
            &grid,
            SPOT,
            IVec2::new(2, 2),
            [touching],
            18.0
        ));
        assert!(placement_valid(
            &grid,
            SPOT,
            IVec2::new(2, 2),
            [beside],
            18.0
        ));
    }

    #[test]
    fn placement_on_water_or_shore_is_invalid() {
        let grid = Grid::default();
        let size = IVec2::new(2, 2);
        assert!(!placement_valid(&grid, IVec2::new(-1, 5), size, [], 18.0));
        assert!(!placement_valid(&grid, IVec2::new(30, 5), size, [], 18.0));
        assert!(!placement_valid(&grid, IVec2::new(31, 5), size, [], 18.0));
        assert!(!placement_valid(&grid, IVec2::new(5, 0), size, [], 18.0));
        assert!(placement_valid(&grid, IVec2::new(29, 17), size, [], 18.0));
    }

    #[test]
    fn spawn_tile_prefers_side_facing_rally_point() {
        let grid = Grid::default();
        let footprint = Footprint {
            min: SPOT,
            size: IVec2::new(3, 2),
        };
        let toward_right = spawn_tile(&grid, &footprint, Some(tile_center(IVec2::new(25, 7))));
        assert_eq!(toward_right.map(|t| t.x), Some(SPOT.x + 3));
        let default = spawn_tile(&grid, &footprint, None).unwrap();
        assert_eq!(default.y, SPOT.y - 1);
    }

    #[test]
    fn new_run_castle_is_a_building_and_drop_off() {
        let mut sim = Sim::new_run();
        sim.step();
        let castle = sim.grid().occupant(CASTLE_TILE).unwrap();
        assert_eq!(sim.get::<Building>(castle).kind, BuildingKind::Castle);
        assert!(sim.has::<DropOff>(castle));
        assert!(sim.has::<TrainingQueue>(castle));
    }

    #[test]
    fn placing_pays_wood_and_cancelling_refunds_it() {
        let mut sim = Sim::with_balance(plain);
        let pawn = sim.spawn_player(UnitKind::Pawn, IVec2::new(9, 6));
        let cost = sim.resource::<Balance>().house.wood_cost;
        let foundation = build(&mut sim, &[pawn], BuildingKind::House, SPOT).unwrap();
        assert_eq!(wood(&sim), 200 - cost);
        assert!(!sim.grid().is_free(SPOT + IVec2::ONE));
        sim.order(&[], OrderKind::CancelFoundation(foundation));
        sim.step();
        assert_eq!(wood(&sim), 200);
        assert!(!sim.is_alive(foundation));
        assert!(sim.grid().is_area_free(SPOT, IVec2::new(2, 2)));
    }

    #[test]
    fn placing_without_enough_wood_is_refused() {
        let mut sim = Sim::with_balance(|b| {
            plain(b);
            b.starting_stock.wood = 10;
        });
        let pawn = sim.spawn_player(UnitKind::Pawn, IVec2::new(9, 6));
        assert!(build(&mut sim, &[pawn], BuildingKind::House, SPOT).is_none());
        assert_eq!(wood(&sim), 10);
        assert_eq!(sim.count::<Building>(), 0);
    }

    #[test]
    fn invalid_placement_is_refused_and_keeps_wood() {
        let mut sim = Sim::with_balance(plain);
        sim.spawn_prop(PropKind::Gold, SPOT);
        let pawn = sim.spawn_player(UnitKind::Pawn, SPOT + IVec2::new(4, 0));
        assert!(build(&mut sim, &[pawn], BuildingKind::House, SPOT).is_none());
        assert!(
            build(
                &mut sim,
                &[pawn],
                BuildingKind::House,
                SPOT + IVec2::new(3, 0)
            )
            .is_none()
        );
        assert!(build(&mut sim, &[pawn], BuildingKind::Castle, IVec2::new(3, 12)).is_none());
        assert_eq!(wood(&sim), 200);
        assert_eq!(sim.count::<Building>(), 0);
    }

    #[test]
    fn foundation_without_pawns_waits() {
        let mut sim = Sim::with_balance(plain);
        let foundation = build(&mut sim, &[], BuildingKind::House, SPOT).unwrap();
        sim.run_secs(30.0);
        assert_eq!(sim.get::<Foundation>(foundation).progress, 0.0);
    }

    #[test]
    fn foundation_without_selection_takes_nearest_idle_pawn() {
        let mut sim = Sim::with_balance(plain);
        let near = sim.spawn_player(UnitKind::Pawn, SPOT + IVec2::new(-2, 0));
        let far = sim.spawn_player(UnitKind::Pawn, SPOT + IVec2::new(-10, 0));
        let busy = sim.spawn_player(UnitKind::Pawn, SPOT + IVec2::new(3, 0));
        let tree = sim.spawn_prop(PropKind::Tree, SPOT + IVec2::new(6, 0));
        sim.gather(&[busy], tree);
        sim.step();
        let foundation = build(&mut sim, &[], BuildingKind::House, SPOT).unwrap();
        assert_eq!(sim.get::<Constructing>(near).foundation, foundation);
        assert!(!sim.has::<Constructing>(far));
        assert!(!sim.has::<Constructing>(busy));
    }

    fn secs_to_finish(builders: i32) -> f32 {
        let mut sim = Sim::with_balance(plain);
        let pawns: Vec<Entity> = (0..builders)
            .map(|i| sim.spawn_player(UnitKind::Pawn, SPOT + IVec2::new(-1, i)))
            .collect();
        let foundation = build(&mut sim, &pawns, BuildingKind::House, SPOT).unwrap();
        let mut steps = 0;
        while sim.has::<Foundation>(foundation) {
            sim.step();
            steps += 1;
            assert!(steps < 64 * 60, "obra não terminou");
        }
        steps as f32 / crate::core::sim::STEPS_PER_SEC
    }

    #[test]
    fn two_pawns_build_faster_than_one() {
        let one = secs_to_finish(1);
        let two = secs_to_finish(2);
        assert!(two < one * 0.7, "um: {one}, dois: {two}");
    }

    #[test]
    fn finished_building_gets_full_health_and_builder_goes_idle() {
        let mut sim = Sim::with_balance(|b| {
            plain(b);
            b.house.build_secs = 2.0;
        });
        let pawn = sim.spawn_player(UnitKind::Pawn, SPOT + IVec2::new(-1, 0));
        let house = build(&mut sim, &[pawn], BuildingKind::House, SPOT).unwrap();
        let foundation_health = sim.get::<Health>(house).max;
        assert!(foundation_health < sim.resource::<Balance>().house.max_health);
        sim.run_secs(4.0);
        assert!(!sim.has::<Foundation>(house));
        assert_eq!(
            sim.get::<Health>(house),
            Health::full(sim.resource::<Balance>().house.max_health)
        );
        assert!(!sim.has::<Constructing>(pawn));
        let parked = sim.pos(pawn);
        sim.run_secs(2.0);
        assert!(sim.pos(pawn).distance(parked) < 1.0);
    }

    #[test]
    fn finished_house_raises_population_limit() {
        let mut sim = Sim::with_balance(|b| {
            plain(b);
            b.house.build_secs = 2.0;
        });
        let pawn = sim.spawn_player(UnitKind::Pawn, SPOT + IVec2::new(-1, 0));
        sim.step();
        let balance = sim.resource::<Balance>();
        assert_eq!(sim.resource::<Population>().limit, balance.base_population);
        let house = build(&mut sim, &[pawn], BuildingKind::House, SPOT).unwrap();
        sim.step();
        assert_eq!(sim.resource::<Population>().limit, balance.base_population);
        sim.run_until(5.0, |s| !s.has::<Foundation>(house));
        sim.step();
        assert_eq!(
            sim.resource::<Population>().limit,
            balance.base_population + balance.house_population_bonus
        );
    }

    #[test]
    fn units_walk_around_a_foundation() {
        let mut sim = Sim::with_balance(plain);
        let foundation = build(&mut sim, &[], BuildingKind::Barracks, SPOT).unwrap();
        let footprint = sim.get::<Footprint>(foundation);
        let warrior = sim.spawn_player(UnitKind::Warrior, SPOT + IVec2::new(-3, 1));
        let target = tile_center(SPOT + IVec2::new(6, 1));
        sim.move_units(&[warrior], target);
        for _ in 0..(10 * 64) {
            sim.step();
            let tile = world_to_tile(sim.pos(warrior));
            assert!(
                !footprint_tiles(footprint.min, footprint.size).any(|t| t == tile),
                "entrou na fundação em {tile}"
            );
        }
        assert!(sim.pos(warrior).distance(target) < 1.0);
    }

    #[test]
    fn destroyed_foundation_loses_the_wood() {
        let mut sim = Sim::with_balance(plain);
        let foundation = build(&mut sim, &[], BuildingKind::House, SPOT).unwrap();
        let paid = wood(&sim);
        sim.edit::<Health>(foundation, |h| h.current = 0.0);
        sim.step();
        assert!(!sim.is_alive(foundation));
        assert!(sim.grid().is_area_free(SPOT, IVec2::new(2, 2)));
        assert_eq!(wood(&sim), paid);
    }

    #[test]
    fn move_order_pulls_pawn_off_the_foundation() {
        let mut sim = Sim::with_balance(plain);
        let pawn = sim.spawn_player(UnitKind::Pawn, SPOT + IVec2::new(-1, 0));
        let foundation = build(&mut sim, &[pawn], BuildingKind::House, SPOT).unwrap();
        sim.run_secs(1.0);
        sim.move_units(&[pawn], tile_center(IVec2::new(3, 3)));
        sim.step();
        assert!(!sim.has::<Constructing>(pawn));
        let progress = sim.get::<Foundation>(foundation).progress;
        sim.run_secs(2.0);
        assert_eq!(sim.get::<Foundation>(foundation).progress, progress);
        sim.order(&[pawn], OrderKind::Construct(foundation));
        sim.run_secs(4.0);
        assert!(sim.get::<Foundation>(foundation).progress > progress);
    }

    fn train(sim: &mut Sim, building: Entity, unit: UnitKind) {
        sim.order(&[], OrderKind::Train { building, unit });
        sim.step();
    }

    fn queue_len(sim: &Sim, building: Entity) -> usize {
        sim.get::<TrainingQueue>(building).items.len()
    }

    fn player_units(sim: &mut Sim, kind: UnitKind) -> Vec<Entity> {
        sim.world_mut()
            .query::<(Entity, &UnitKind)>()
            .iter(sim.app.world())
            .filter(|(_, k)| **k == kind)
            .map(|(e, _)| e)
            .collect()
    }

    #[test]
    fn queueing_pays_gold_cancelling_refunds_and_unit_appears_after_training_time() {
        let mut sim = Sim::with_balance(plain);
        let barracks = sim.spawn_building(BuildingKind::Barracks, SPOT);
        let stats = *sim.resource::<Balance>().training(UnitKind::Warrior);
        train(&mut sim, barracks, UnitKind::Warrior);
        train(&mut sim, barracks, UnitKind::Warrior);
        assert_eq!(gold(&sim), 200 - 2 * stats.gold_cost);
        assert_eq!(queue_len(&sim, barracks), 2);
        sim.order(
            &[],
            OrderKind::CancelTraining {
                building: barracks,
                index: 1,
            },
        );
        sim.step();
        assert_eq!(gold(&sim), 200 - stats.gold_cost);
        assert_eq!(queue_len(&sim, barracks), 1);
        sim.run_secs(stats.train_secs - 1.0);
        assert!(player_units(&mut sim, UnitKind::Warrior).is_empty());
        sim.run_secs(1.5);
        let warriors = player_units(&mut sim, UnitKind::Warrior);
        assert_eq!(warriors.len(), 1);
        assert_eq!(queue_len(&sim, barracks), 0);
        let tile = world_to_tile(sim.pos(warriors[0]));
        let footprint = sim.get::<Footprint>(barracks);
        assert!(crate::economy::ring_around(footprint.min, footprint.size).any(|t| t == tile));
    }

    #[test]
    fn castle_trains_pawns_and_barracks_does_not() {
        let mut sim = Sim::with_balance(plain);
        let castle = sim.spawn_castle();
        let barracks = sim.spawn_building(BuildingKind::Barracks, SPOT);
        train(&mut sim, castle, UnitKind::Pawn);
        train(&mut sim, barracks, UnitKind::Pawn);
        train(&mut sim, castle, UnitKind::Warrior);
        assert_eq!(queue_len(&sim, castle), 1);
        assert_eq!(queue_len(&sim, barracks), 0);
        let pawn_cost = sim.resource::<Balance>().pawn_training.gold_cost;
        assert_eq!(gold(&sim), 200 - pawn_cost);
    }

    #[test]
    fn foundation_cannot_train() {
        let mut sim = Sim::with_balance(plain);
        let foundation = build(&mut sim, &[], BuildingKind::Barracks, SPOT).unwrap();
        train(&mut sim, foundation, UnitKind::Warrior);
        assert_eq!(queue_len(&sim, foundation), 0);
        assert_eq!(gold(&sim), 200);
    }

    #[test]
    fn training_without_gold_is_refused() {
        let mut sim = Sim::with_balance(|b| {
            plain(b);
            b.starting_stock.gold = 10;
        });
        let barracks = sim.spawn_building(BuildingKind::Barracks, SPOT);
        train(&mut sim, barracks, UnitKind::Warrior);
        assert_eq!(queue_len(&sim, barracks), 0);
        assert_eq!(gold(&sim), 10);
    }

    #[test]
    fn training_without_population_room_is_refused() {
        let mut sim = Sim::with_balance(|b| {
            plain(b);
            b.base_population = 3;
        });
        let barracks = sim.spawn_building(BuildingKind::Barracks, SPOT);
        sim.spawn_player(UnitKind::Pawn, IVec2::new(3, 3));
        sim.spawn_player(UnitKind::Pawn, IVec2::new(4, 3));
        train(&mut sim, barracks, UnitKind::Warrior);
        train(&mut sim, barracks, UnitKind::Warrior);
        assert_eq!(queue_len(&sim, barracks), 1);
        let cost = sim.resource::<Balance>().warrior_training.gold_cost;
        assert_eq!(gold(&sim), 200 - cost);
    }

    #[test]
    fn new_unit_walks_to_rally_point() {
        let mut sim = Sim::with_balance(|b| {
            plain(b);
            b.warrior_training.train_secs = 1.0;
        });
        let barracks = sim.spawn_building(BuildingKind::Barracks, SPOT);
        let point = tile_center(IVec2::new(20, 12));
        sim.order(
            &[],
            OrderKind::SetRallyPoint {
                building: barracks,
                point,
            },
        );
        train(&mut sim, barracks, UnitKind::Warrior);
        sim.run_secs(8.0);
        let warriors = player_units(&mut sim, UnitKind::Warrior);
        assert_eq!(warriors.len(), 1);
        assert!(sim.pos(warriors[0]).distance(point) < 1.0);
        assert!(!sim.has::<ActiveOrder>(warriors[0]));
    }

    #[test]
    fn over_population_kills_nobody_and_blocks_training() {
        let mut sim = Sim::with_balance(|b| {
            plain(b);
            b.base_population = 2;
            b.house_population_bonus = 2;
        });
        let castle = sim.spawn_castle();
        let house = sim.spawn_building(BuildingKind::House, SPOT);
        let units: Vec<Entity> = (0..4)
            .map(|i| sim.spawn_player(UnitKind::Pawn, IVec2::new(12 + i, 3)))
            .collect();
        sim.step();
        assert_eq!(
            sim.resource::<Population>(),
            Population { used: 4, limit: 4 }
        );
        sim.edit::<Health>(house, |h| h.current = 0.0);
        sim.step();
        assert!(!sim.is_alive(house));
        sim.run_secs(1.0);
        assert!(units.iter().all(|u| sim.is_alive(*u)));
        assert_eq!(
            sim.resource::<Population>(),
            Population { used: 4, limit: 2 }
        );
        train(&mut sim, castle, UnitKind::Pawn);
        assert_eq!(queue_len(&sim, castle), 0);
        assert_eq!(gold(&sim), 200);
    }

    #[test]
    fn finished_unit_waits_while_population_is_over_the_limit() {
        let mut sim = Sim::with_balance(|b| {
            plain(b);
            b.base_population = 1;
            b.house_population_bonus = 1;
            b.pawn_training.train_secs = 1.0;
        });
        let castle = sim.spawn_castle();
        let house = sim.spawn_building(BuildingKind::House, SPOT);
        sim.spawn_player(UnitKind::Pawn, IVec2::new(14, 3));
        train(&mut sim, castle, UnitKind::Pawn);
        assert_eq!(queue_len(&sim, castle), 1);
        sim.edit::<Health>(house, |h| h.current = 0.0);
        sim.run_secs(3.0);
        assert_eq!(player_units(&mut sim, UnitKind::Pawn).len(), 1);
        assert_eq!(queue_len(&sim, castle), 1);
        sim.spawn_building(BuildingKind::House, SPOT + IVec2::new(0, 4));
        sim.run_secs(0.5);
        assert_eq!(player_units(&mut sim, UnitKind::Pawn).len(), 2);
    }

    #[test]
    fn pawns_reach_foundations_past_the_starting_troops() {
        let mut sim = Sim::build(Scenario::NewRun, |b| b.starting_stock.wood = 200);
        sim.step();
        let pawns = player_units(&mut sim, UnitKind::Pawn);
        let house_tile = IVec2::new(14, 11);
        let barracks_tile = IVec2::new(12, 8);
        sim.order(
            &pawns[..2],
            OrderKind::Build {
                kind: BuildingKind::House,
                tile: house_tile,
            },
        );
        sim.order(
            &pawns[2..],
            OrderKind::Build {
                kind: BuildingKind::Barracks,
                tile: barracks_tile,
            },
        );
        sim.step();
        let house = sim.grid().occupant(house_tile).unwrap();
        let barracks = sim.grid().occupant(barracks_tile).unwrap();
        let done = sim.run_until(40.0, |s| {
            !s.has::<Foundation>(house) && !s.has::<Foundation>(barracks)
        });
        assert!(done);
    }

    fn unlock(sim: &mut Sim, unlock: Unlock) {
        sim.world_mut().resource_mut::<Unlocks>().unlock(unlock);
    }

    #[test]
    fn locked_buildings_and_lancers_are_refused() {
        let mut sim = Sim::with_balance(plain);
        let pawn = sim.spawn_player(UnitKind::Pawn, SPOT + IVec2::new(-1, 0));
        assert!(build(&mut sim, &[pawn], BuildingKind::Archery, SPOT).is_none());
        assert!(build(&mut sim, &[pawn], BuildingKind::Monastery, SPOT).is_none());
        assert_eq!(wood(&sim), 200);
        let barracks = sim.spawn_building(BuildingKind::Barracks, SPOT + IVec2::new(0, 5));
        train(&mut sim, barracks, UnitKind::Lancer);
        assert_eq!(queue_len(&sim, barracks), 0);
        assert_eq!(gold(&sim), 200);
    }

    #[test]
    fn unlocked_buildings_get_built() {
        let mut sim = Sim::with_balance(|b| {
            plain(b);
            b.archery.build_secs = 2.0;
            b.monastery.build_secs = 2.0;
        });
        unlock(&mut sim, Unlock::Archery);
        unlock(&mut sim, Unlock::Monastery);
        let pawn = sim.spawn_player(UnitKind::Pawn, SPOT + IVec2::new(-1, 0));
        let other = sim.spawn_player(UnitKind::Pawn, SPOT + IVec2::new(-1, 5));
        let archery = build(&mut sim, &[pawn], BuildingKind::Archery, SPOT).unwrap();
        let monastery = build(
            &mut sim,
            &[other],
            BuildingKind::Monastery,
            SPOT + IVec2::new(0, 5),
        )
        .unwrap();
        let balance = sim.resource::<Balance>();
        assert_eq!(
            wood(&sim),
            200 - balance.archery.wood_cost - balance.monastery.wood_cost
        );
        let done = sim.run_until(10.0, |s| {
            !s.has::<Foundation>(archery) && !s.has::<Foundation>(monastery)
        });
        assert!(done);
        assert!(sim.has::<TrainingQueue>(archery));
        assert!(sim.has::<TrainingQueue>(monastery));
    }

    fn trains_after_unlock(trainer: BuildingKind, unit: UnitKind, needs: Unlock) {
        let mut sim = Sim::with_balance(|b| {
            plain(b);
            b.training_mut(unit).train_secs = 1.0;
        });
        let building = sim.spawn_building(trainer, SPOT);
        unlock(&mut sim, needs);
        train(&mut sim, building, unit);
        assert_eq!(queue_len(&sim, building), 1);
        let cost = sim.resource::<Balance>().training(unit).gold_cost;
        assert_eq!(gold(&sim), 200 - cost);
        sim.run_secs(2.0);
        assert_eq!(player_units(&mut sim, unit).len(), 1);
    }

    #[test]
    fn barracks_trains_lancers_after_unlock() {
        trains_after_unlock(BuildingKind::Barracks, UnitKind::Lancer, Unlock::Lancers);
    }

    #[test]
    fn archery_trains_archers() {
        trains_after_unlock(BuildingKind::Archery, UnitKind::Archer, Unlock::Archery);
    }

    #[test]
    fn monastery_trains_monks() {
        trains_after_unlock(BuildingKind::Monastery, UnitKind::Monk, Unlock::Monastery);
    }

    #[test]
    fn each_building_trains_only_its_own_units() {
        assert!(BuildingKind::Barracks.can_train(UnitKind::Warrior));
        assert!(BuildingKind::Barracks.can_train(UnitKind::Lancer));
        assert!(!BuildingKind::Barracks.can_train(UnitKind::Archer));
        assert!(BuildingKind::Archery.can_train(UnitKind::Archer));
        assert!(!BuildingKind::Archery.can_train(UnitKind::Monk));
        assert!(BuildingKind::Monastery.can_train(UnitKind::Monk));
        assert!(!BuildingKind::Monastery.can_train(UnitKind::Lancer));
    }

    #[test]
    fn starting_stock_affords_first_house_or_first_troop() {
        let balance = Balance::default();
        let stock = balance.starting_stock;
        assert!(stock.get(ResourceKind::Wood) >= balance.house.wood_cost);
        assert!(stock.get(ResourceKind::Wood) >= balance.barracks.wood_cost);
        assert!(stock.get(ResourceKind::Gold) >= balance.warrior_training.gold_cost);
    }
}
