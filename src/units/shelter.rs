use bevy::prelude::*;

use crate::buildings::repair::Repairing;
use crate::buildings::{Building, BuildingKind, Constructing};
use crate::core::balance::Balance;
use crate::core::grid::{Grid, tile_center};
use crate::core::orders::ActiveOrder;
use crate::economy::{
    Carrying, GatherPhase, Gathering, ResourceKind, distance_to_rect, footprint_rect,
    nearest_adjacent_free,
};
use crate::game::GameSet;
use crate::rounds::{RunPhase, WaveSchedule, world_running};
use crate::units::combat::Health;
use crate::units::enemy_ai::Fleeing;
use crate::units::selection::Selected;
use crate::units::{MoveTarget, NoCollision, Path, Team, Unit, UnitKind};
use crate::world::map::Footprint;

pub struct ShelterPlugin;

impl Plugin for ShelterPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            (
                hold_sheltered,
                leave_shelter,
                (spot_threats, run_to_shelter)
                    .chain()
                    .run_if(world_running)
                    .run_if(flight_allowed),
            )
                .chain()
                .after(GameSet::Orders)
                .before(GameSet::Economy),
        );
    }
}

pub struct ShelterViewPlugin;

impl Plugin for ShelterViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (hide_sheltered, show_released));
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ShelterTask {
    Idle,
    Gather {
        source: Entity,
        kind: ResourceKind,
        last_source_pos: Vec2,
    },
    Construct(Entity),
    Repair(Entity),
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct SeekingShelter {
    pub task: ShelterTask,
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Sheltered {
    pub task: ShelterTask,
    pub entry: Vec2,
}

pub fn flight_possible(phase: RunPhase) -> bool {
    matches!(phase, RunPhase::Sandbox | RunPhase::Siege)
}

pub fn may_leave_shelter(phase: RunPhase, enemies_alive: usize, pending_enemies: usize) -> bool {
    match phase {
        RunPhase::Sandbox => enemies_alive == 0,
        RunPhase::Siege => enemies_alive == 0 && pending_enemies == 0,
        RunPhase::Preparation | RunPhase::RoundEnd | RunPhase::Victory | RunPhase::Defeat => true,
    }
}

pub fn threatened(pos: Vec2, enemies: &[Vec2], radius: f32) -> bool {
    enemies
        .iter()
        .any(|enemy| enemy.distance_squared(pos) <= radius * radius)
}

pub fn remembered_task(
    gathering: Option<&Gathering>,
    constructing: Option<&Constructing>,
    repairing: Option<&Repairing>,
) -> ShelterTask {
    if let Some(gathering) = gathering {
        return ShelterTask::Gather {
            source: gathering.source,
            kind: gathering.kind,
            last_source_pos: gathering.last_source_pos,
        };
    }
    if let Some(job) = constructing {
        return ShelterTask::Construct(job.foundation);
    }
    match repairing {
        Some(job) => ShelterTask::Repair(job.building),
        None => ShelterTask::Idle,
    }
}

pub fn resumed_gathering(
    source: Entity,
    kind: ResourceKind,
    last_source_pos: Vec2,
    carrying: bool,
) -> Gathering {
    let phase = if carrying {
        GatherPhase::ToDropOff { attempts: 0 }
    } else {
        GatherPhase::ToSource { attempts: 0 }
    };
    Gathering {
        source,
        kind,
        phase,
        last_source_pos,
    }
}

fn flight_allowed(phase: Res<State<RunPhase>>) -> bool {
    flight_possible(*phase.get())
}

type EnemyQuery<'w, 's> = Query<
    'w,
    's,
    (&'static Team, &'static Transform, &'static Health),
    (With<Unit>, Without<Fleeing>, Without<Sheltered>),
>;

fn enemy_positions(enemies: &EnemyQuery) -> Vec<Vec2> {
    enemies
        .iter()
        .filter(|(team, _, health)| **team == Team::Enemy && !health.is_dead())
        .map(|(_, transform, _)| transform.translation.truncate())
        .collect()
}

fn castle_footprint(buildings: &Query<(&Building, &Footprint)>) -> Option<Footprint> {
    buildings
        .iter()
        .find(|(building, _)| building.kind == BuildingKind::Castle)
        .map(|(_, footprint)| *footprint)
}

fn castle_door(grid: &Grid, castle: &Footprint, from: Vec2) -> Vec2 {
    nearest_adjacent_free(grid, castle, from)
        .map(tile_center)
        .unwrap_or_else(|| footprint_rect(castle).center())
}

type Chores = (
    MoveTarget,
    Path,
    ActiveOrder,
    Gathering,
    Constructing,
    Repairing,
);

fn hold_sheltered(
    mut commands: Commands,
    busy: Query<
        Entity,
        (
            With<Sheltered>,
            Or<(
                With<MoveTarget>,
                With<Path>,
                With<ActiveOrder>,
                With<Gathering>,
                With<Constructing>,
                With<Repairing>,
            )>,
        ),
    >,
) {
    for entity in &busy {
        commands.entity(entity).remove::<Chores>();
    }
}

fn resume(commands: &mut Commands, entity: Entity, task: ShelterTask, carrying: bool) {
    let mut pawn = commands.entity(entity);
    match task {
        ShelterTask::Idle => {}
        ShelterTask::Gather {
            source,
            kind,
            last_source_pos,
        } => {
            pawn.insert(resumed_gathering(source, kind, last_source_pos, carrying));
        }
        ShelterTask::Construct(foundation) => {
            pawn.insert(Constructing::new(foundation));
        }
        ShelterTask::Repair(building) => {
            pawn.insert(Repairing::new(building));
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn leave_shelter(
    mut commands: Commands,
    phase: Res<State<RunPhase>>,
    schedule: Res<WaveSchedule>,
    grid: Res<Grid>,
    buildings: Query<(&Building, &Footprint)>,
    enemies: EnemyQuery,
    mut sheltered: Query<(Entity, &Sheltered, &mut Transform, Has<Carrying>)>,
    seeking: Query<(Entity, &SeekingShelter, Has<Carrying>)>,
) {
    if sheltered.is_empty() && seeking.is_empty() {
        return;
    }
    let alive = enemy_positions(&enemies).len();
    if !may_leave_shelter(*phase.get(), alive, schedule.pending_units()) {
        return;
    }
    let castle = castle_footprint(&buildings);
    for (entity, shelter, mut transform, carrying) in &mut sheltered {
        let exit = castle.map_or(shelter.entry, |castle| {
            castle_door(&grid, &castle, shelter.entry)
        });
        transform.translation.x = exit.x;
        transform.translation.y = exit.y;
        commands.entity(entity).remove::<(Sheltered, NoCollision)>();
        resume(&mut commands, entity, shelter.task, carrying);
    }
    for (entity, flight, carrying) in &seeking {
        commands
            .entity(entity)
            .remove::<(SeekingShelter, MoveTarget, Path)>();
        resume(&mut commands, entity, flight.task, carrying);
    }
}

type CalmPawnQuery<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static UnitKind,
        &'static Team,
        &'static Transform,
        &'static Health,
        Option<&'static Gathering>,
        Option<&'static Constructing>,
        Option<&'static Repairing>,
    ),
    (With<Unit>, Without<SeekingShelter>, Without<Sheltered>),
>;

fn spot_threats(
    mut commands: Commands,
    balance: Res<Balance>,
    buildings: Query<(&Building, &Footprint)>,
    enemies: EnemyQuery,
    pawns: CalmPawnQuery,
) {
    if castle_footprint(&buildings).is_none() {
        return;
    }
    let threats = enemy_positions(&enemies);
    if threats.is_empty() {
        return;
    }
    for (entity, kind, team, transform, health, gathering, constructing, repairing) in &pawns {
        let is_worker = *kind == UnitKind::Pawn && *team == Team::Player && !health.is_dead();
        let pos = transform.translation.truncate();
        if !is_worker || !threatened(pos, &threats, balance.pawn_flee_radius) {
            continue;
        }
        let task = remembered_task(gathering, constructing, repairing);
        commands
            .entity(entity)
            .remove::<Chores>()
            .insert(SeekingShelter { task });
    }
}

type FleeingPawnQuery<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static SeekingShelter,
        &'static Transform,
        Has<MoveTarget>,
        Has<Path>,
        Has<ActiveOrder>,
        Has<Gathering>,
        Has<Constructing>,
        Has<Repairing>,
    ),
>;

fn run_to_shelter(
    mut commands: Commands,
    balance: Res<Balance>,
    grid: Res<Grid>,
    buildings: Query<(&Building, &Footprint)>,
    pawns: FleeingPawnQuery,
) {
    let Some(castle) = castle_footprint(&buildings) else {
        return;
    };
    let walls = footprint_rect(&castle);
    for (
        entity,
        flight,
        transform,
        has_target,
        has_path,
        ordered,
        gathering,
        building,
        repairing,
    ) in &pawns
    {
        let distracted = ordered || gathering || building || repairing;
        let pos = transform.translation.truncate();
        if distance_to_rect(pos, walls) <= balance.interact_reach {
            commands
                .entity(entity)
                .remove::<(SeekingShelter, MoveTarget, Path)>()
                .insert((
                    Sheltered {
                        task: flight.task,
                        entry: pos,
                    },
                    NoCollision,
                ));
            continue;
        }
        if distracted {
            commands.entity(entity).remove::<Chores>();
        } else if has_target || has_path {
            continue;
        }
        commands
            .entity(entity)
            .insert(MoveTarget(castle_door(&grid, &castle, pos)));
    }
}

fn hide_sheltered(
    mut commands: Commands,
    mut pawns: Query<(Entity, &mut Visibility), Added<Sheltered>>,
) {
    for (entity, mut visibility) in &mut pawns {
        *visibility = Visibility::Hidden;
        commands.entity(entity).remove::<Selected>();
    }
}

fn show_released(mut released: RemovedComponents<Sheltered>, mut pawns: Query<&mut Visibility>) {
    for entity in released.read() {
        if let Ok(mut visibility) = pawns.get_mut(entity) {
            *visibility = Visibility::Inherited;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::buildings::{Foundation, Population};
    use crate::core::orders::OrderKind;
    use crate::core::sim::Sim;
    use crate::economy::Source;
    use crate::world::map::PropKind;

    fn entity(n: u32) -> Entity {
        Entity::from_raw_u32(n).unwrap()
    }

    fn calm_enemies(balance: &mut Balance) {
        balance.warrior.speed = 0.0;
        balance.warrior_combat.damage = 0.0;
    }

    fn sim_in(phase: RunPhase, edit: impl FnOnce(&mut Balance)) -> Sim {
        let mut sim = Sim::with_balance(|b| {
            calm_enemies(b);
            edit(b);
        });
        sim.spawn_castle();
        if phase != RunPhase::Sandbox {
            sim.start_rounds();
            *sim.world_mut().resource_mut::<WaveSchedule>() = WaveSchedule::default();
        }
        sim
    }

    fn begin_siege(sim: &mut Sim) {
        sim.world_mut()
            .resource_mut::<NextState<RunPhase>>()
            .set(RunPhase::Siege);
        sim.step();
        assert_eq!(phase(sim), RunPhase::Siege);
    }

    fn phase(sim: &Sim) -> RunPhase {
        *sim.world().resource::<State<RunPhase>>().get()
    }

    fn mined(sim: &Sim, gold: Entity) -> u32 {
        let source = sim.get::<Source>(gold);
        source.initial - source.amount
    }

    fn castle_walls(sim: &mut Sim) -> Rect {
        let footprint = sim
            .world_mut()
            .query::<(&Building, &Footprint)>()
            .iter(sim.world())
            .find(|(b, _)| b.kind == BuildingKind::Castle)
            .map(|(_, f)| *f)
            .unwrap();
        footprint_rect(&footprint)
    }

    #[test]
    fn flight_happens_only_in_siege_or_sandbox() {
        assert!(flight_possible(RunPhase::Siege));
        assert!(flight_possible(RunPhase::Sandbox));
        assert!(!flight_possible(RunPhase::Preparation));
        assert!(!flight_possible(RunPhase::RoundEnd));
    }

    #[test]
    fn shelter_opens_only_when_the_whole_wave_is_gone() {
        assert!(!may_leave_shelter(RunPhase::Siege, 1, 0));
        assert!(!may_leave_shelter(RunPhase::Siege, 0, 3));
        assert!(may_leave_shelter(RunPhase::Siege, 0, 0));
        assert!(!may_leave_shelter(RunPhase::Sandbox, 2, 0));
        assert!(may_leave_shelter(RunPhase::Sandbox, 0, 0));
        assert!(may_leave_shelter(RunPhase::RoundEnd, 4, 0));
        assert!(may_leave_shelter(RunPhase::Preparation, 0, 0));
    }

    #[test]
    fn threat_is_any_enemy_within_the_radius() {
        let enemies = [Vec2::new(300.0, 0.0), Vec2::new(0.0, 250.0)];
        assert!(threatened(Vec2::ZERO, &enemies, 256.0));
        assert!(!threatened(Vec2::ZERO, &enemies, 200.0));
        assert!(!threatened(Vec2::ZERO, &[], 1000.0));
    }

    #[test]
    fn remembered_task_prefers_what_the_pawn_was_doing() {
        let gathering = resumed_gathering(entity(1), ResourceKind::Wood, Vec2::ONE, false);
        assert_eq!(
            remembered_task(Some(&gathering), None, None),
            ShelterTask::Gather {
                source: entity(1),
                kind: ResourceKind::Wood,
                last_source_pos: Vec2::ONE,
            }
        );
        let building = Constructing::new(entity(2));
        assert_eq!(
            remembered_task(None, Some(&building), None),
            ShelterTask::Construct(entity(2))
        );
        let repair = Repairing::new(entity(3));
        assert_eq!(
            remembered_task(None, None, Some(&repair)),
            ShelterTask::Repair(entity(3))
        );
        assert_eq!(remembered_task(None, None, None), ShelterTask::Idle);
    }

    #[test]
    fn resumed_gathering_delivers_first_when_carrying() {
        let loaded = resumed_gathering(entity(1), ResourceKind::Gold, Vec2::ZERO, true);
        assert_eq!(loaded.phase, GatherPhase::ToDropOff { attempts: 0 });
        let empty = resumed_gathering(entity(1), ResourceKind::Gold, Vec2::ZERO, false);
        assert_eq!(empty.phase, GatherPhase::ToSource { attempts: 0 });
    }

    #[test]
    fn pawn_near_an_enemy_runs_to_the_castle_and_vanishes() {
        let mut sim = sim_in(RunPhase::Preparation, |_| {});
        let gold = sim.spawn_prop(PropKind::Gold, IVec2::new(14, 6));
        let pawn = sim.spawn_player(UnitKind::Pawn, IVec2::new(13, 7));
        sim.gather(&[pawn], gold);
        sim.run_secs(1.0);
        assert!(!sim.has::<SeekingShelter>(pawn));
        sim.spawn_enemy(UnitKind::Warrior, IVec2::new(16, 8));
        begin_siege(&mut sim);
        assert!(sim.has::<SeekingShelter>(pawn));
        assert!(!sim.has::<Gathering>(pawn));
        assert!(sim.run_until(10.0, |sim| sim.has::<Sheltered>(pawn)));
        let walls = castle_walls(&mut sim);
        assert!(distance_to_rect(sim.pos(pawn), walls) <= sim.resource::<Balance>().interact_reach);
        assert!(sim.has::<NoCollision>(pawn));
        assert_eq!(sim.resource::<Population>().used, 1);
    }

    #[test]
    fn sheltered_pawn_leaves_only_after_the_wave_dies_and_resumes_gathering() {
        let mut sim = sim_in(RunPhase::Preparation, |_| {});
        let gold = sim.spawn_prop(PropKind::Gold, IVec2::new(14, 6));
        let pawn = sim.spawn_player(UnitKind::Pawn, IVec2::new(13, 7));
        sim.gather(&[pawn], gold);
        sim.run_secs(1.0);
        let enemy = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(16, 8));
        begin_siege(&mut sim);
        assert!(sim.run_until(10.0, |sim| sim.has::<Sheltered>(pawn)));
        sim.order(&[pawn], OrderKind::Gather(gold));
        sim.run_secs(15.0);
        assert!(sim.has::<Sheltered>(pawn));
        assert_eq!(phase(&sim), RunPhase::Siege);
        let mined_before = mined(&sim, gold);
        sim.world_mut().despawn(enemy);
        assert!(sim.run_until(1.0, |sim| !sim.has::<Sheltered>(pawn)));
        assert!(sim.run_until(1.0, |sim| phase(sim) != RunPhase::Siege));
        assert!(!sim.has::<NoCollision>(pawn));
        assert_eq!(sim.get::<Gathering>(pawn).source, gold);
        assert!(sim.run_until(20.0, |sim| mined(sim, gold) > mined_before));
    }

    #[test]
    fn pawn_far_from_the_wave_keeps_gathering() {
        let mut sim = sim_in(RunPhase::Preparation, |_| {});
        let near_gold = sim.spawn_prop(PropKind::Gold, IVec2::new(14, 6));
        let far_gold = sim.spawn_prop(PropKind::Gold, IVec2::new(2, 16));
        let near = sim.spawn_player(UnitKind::Pawn, IVec2::new(13, 7));
        let far = sim.spawn_player(UnitKind::Pawn, IVec2::new(3, 15));
        sim.gather(&[near], near_gold);
        sim.gather(&[far], far_gold);
        sim.spawn_enemy(UnitKind::Warrior, IVec2::new(16, 8));
        begin_siege(&mut sim);
        sim.run_secs(20.0);
        assert!(sim.has::<Sheltered>(near));
        assert!(!sim.has::<Sheltered>(far) && !sim.has::<SeekingShelter>(far));
        assert!(sim.has::<Gathering>(far));
        assert!(mined(&sim, far_gold) >= 10);
        assert_eq!(phase(&sim), RunPhase::Siege);
    }

    #[test]
    fn pawns_do_not_flee_during_preparation() {
        let mut sim = sim_in(RunPhase::Preparation, |_| {});
        let gold = sim.spawn_prop(PropKind::Gold, IVec2::new(14, 6));
        let pawn = sim.spawn_player(UnitKind::Pawn, IVec2::new(13, 7));
        sim.gather(&[pawn], gold);
        sim.spawn_enemy(UnitKind::Warrior, IVec2::new(16, 8));
        sim.run_secs(5.0);
        assert!(!sim.has::<SeekingShelter>(pawn) && !sim.has::<Sheltered>(pawn));
        assert!(sim.has::<Gathering>(pawn));
    }

    #[test]
    fn sandbox_pawns_flee_and_return_once_no_enemy_is_alive() {
        let mut sim = sim_in(RunPhase::Sandbox, |_| {});
        let gold = sim.spawn_prop(PropKind::Gold, IVec2::new(14, 6));
        let pawn = sim.spawn_player(UnitKind::Pawn, IVec2::new(13, 7));
        sim.gather(&[pawn], gold);
        let enemy = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(16, 8));
        assert!(sim.run_until(10.0, |sim| sim.has::<Sheltered>(pawn)));
        sim.world_mut().despawn(enemy);
        sim.step();
        assert!(!sim.has::<Sheltered>(pawn));
        assert_eq!(sim.get::<Gathering>(pawn).source, gold);
    }

    #[test]
    fn builder_returns_to_the_unfinished_foundation() {
        let mut sim = sim_in(RunPhase::Sandbox, |_| {});
        let foundation = sim.spawn_building(BuildingKind::House, IVec2::new(14, 6));
        sim.world_mut()
            .entity_mut(foundation)
            .insert(Foundation::default());
        let pawn = sim.spawn_player(UnitKind::Pawn, IVec2::new(13, 7));
        sim.order(&[pawn], OrderKind::Construct(foundation));
        sim.step();
        let enemy = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(16, 8));
        assert!(sim.run_until(10.0, |sim| sim.has::<Sheltered>(pawn)));
        sim.world_mut().despawn(enemy);
        sim.step();
        assert_eq!(sim.get::<Constructing>(pawn).foundation, foundation);
    }

    #[test]
    fn sheltered_pawn_is_safe_from_the_wave() {
        let mut sim = sim_in(RunPhase::Preparation, |b| {
            b.warrior.speed = 150.0;
            b.warrior_combat.damage = 12.0;
            b.castle.max_health = 1_000_000.0;
        });
        let pawn = sim.spawn_player(UnitKind::Pawn, IVec2::new(9, 10));
        sim.spawn_enemy(UnitKind::Warrior, IVec2::new(12, 10));
        begin_siege(&mut sim);
        assert!(sim.run_until(5.0, |sim| sim.has::<Sheltered>(pawn)));
        sim.run_secs(20.0);
        assert!(sim.is_alive(pawn));
        assert!(!sim.get::<Health>(pawn).is_wounded());
    }
}
