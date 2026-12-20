use bevy::ecs::message::Messages;
use bevy::prelude::*;

use crate::board::refinements::pending_decision;
use crate::board::refinements::refined_interest_cap;
use crate::board::{Board, market_income};
use crate::buildings::destruction::CastleDestroyed;
use crate::buildings::{Building, BuildingKind};
use crate::cards::decrees::{Decrees, interest_cap};
use crate::cards::fusions::Fusion;
use crate::cards::powers::UsePower;
use crate::core::balance::Balance;
use crate::core::formation::formation_offsets;
use crate::core::grid::{Grid, tile_center};
use crate::core::rng::GameRng;
use crate::economy::Treasury;
use crate::economy::bounty::RoundGold;
use crate::game::GameSet;
use crate::meta::loadout::RunLoadout;
use crate::meta::relics::loadout_effects;
use crate::rounds::enemy_choice::EnemyChoice;
use crate::rounds::restart::RunSetup;
use crate::rounds::speed::FinalBlow;
use crate::rounds::waves::{
    Assault, EnemySpec, WaveBalance, WavePlan, admit_assault, assault_entry_delay, enemy_faction,
    enemy_modifiers, enemy_points, plan_wave,
};
use crate::units::combat::{DamageScale, Health, despawn_dead};
use crate::units::{Faction, Team, Unit, spawn_unit};
use crate::world::map::walkable_rect;

pub mod battle_report;
pub mod enemy_choice;
pub mod restart;
pub mod run_stats;
pub mod speed;
pub mod waves;

pub struct RoundsPlugin;

impl Plugin for RoundsPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<RunPhase>()
            .init_state::<PauseState>()
            .init_resource::<RoundState>()
            .init_resource::<WaveSchedule>()
            .add_message::<PlanningStarted>()
            .add_message::<BattleStarted>()
            .add_message::<BattleEnded>()
            .add_message::<StartBattle>()
            .add_message::<LeaveSpoils>()
            .add_message::<AssaultSpawned>()
            .add_systems(RunSetup, begin_run)
            .add_systems(OnEnter(RunPhase::Planning), begin_planning)
            .add_systems(OnEnter(RunPhase::Battle), begin_battle)
            .add_systems(OnEnter(RunPhase::Spoils), begin_spoils)
            .add_systems(
                FixedUpdate,
                start_battle
                    .in_set(GameSet::Orders)
                    .run_if(in_state(RunPhase::Planning)),
            )
            .add_systems(
                FixedUpdate,
                leave_spoils
                    .in_set(GameSet::Orders)
                    .run_if(in_state(RunPhase::Spoils)),
            )
            .add_systems(
                FixedUpdate,
                release_assaults
                    .in_set(GameSet::Economy)
                    .run_if(in_state(RunPhase::Battle)),
            )
            .add_systems(FixedUpdate, scale_wave_enemy_health.in_set(GameSet::Ai))
            .add_systems(
                FixedUpdate,
                (
                    conclude_battle.run_if(in_state(RunPhase::Battle)),
                    detect_boss_defeat,
                    detect_defeat,
                )
                    .chain()
                    .run_if(not(resource_exists::<FinalBlow>))
                    .in_set(GameSet::Cleanup)
                    .before(despawn_dead)
                    .run_if(run_active),
            )
            .add_systems(
                PostUpdate,
                (
                    discard::<UsePower>,
                    discard::<StartBattle>,
                    discard::<LeaveSpoils>,
                )
                    .run_if(in_state(PauseState::Paused)),
            );
        app.add_plugins((
            run_stats::RunStatsPlugin,
            restart::RestartPlugin,
            battle_report::BattleReportPlugin,
            enemy_choice::EnemyChoicePlugin,
            speed::SpeedPlugin,
        ));
    }
}

#[derive(States, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RunPhase {
    #[default]
    Sandbox,
    Council,
    Planning,
    Battle,
    Spoils,
    Victory,
    Defeat,
}

#[derive(States, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PauseState {
    #[default]
    Running,
    Paused,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RoundBalance {
    pub final_round: u32,
    pub round_income: u32,
    pub spoils_secs: f32,
    pub leak_per_point: f32,
    pub interest_step: u32,
    pub red_reward_gold: u32,
    pub yellow_reward_gold: u32,
    pub reward_gold_per_round: u32,
}

impl Default for RoundBalance {
    fn default() -> Self {
        Self {
            final_round: 15,
            round_income: 40,
            spoils_secs: 6.0,
            leak_per_point: 15.0,
            interest_step: 10,
            red_reward_gold: 10,
            yellow_reward_gold: 20,
            reward_gold_per_round: 2,
        }
    }
}

#[derive(Resource, Clone, Debug, PartialEq)]
pub struct RoundState {
    pub round: u32,
    pub spoils_left: f32,
    pub last_leak: f32,
}

impl Default for RoundState {
    fn default() -> Self {
        Self {
            round: 1,
            spoils_left: 0.0,
            last_leak: 0.0,
        }
    }
}

#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct WaveSchedule {
    pub plan: Option<WavePlan>,
    pub next_assault: usize,
    pub elapsed: f32,
    pub held: Vec<Assault>,
}

impl WaveSchedule {
    pub fn pending_assaults(&self) -> &[Assault] {
        self.plan
            .as_ref()
            .and_then(|plan| plan.assaults.get(self.next_assault..))
            .unwrap_or_default()
    }

    pub fn pending_specs(&self) -> impl Iterator<Item = EnemySpec> + '_ {
        self.pending_assaults()
            .iter()
            .chain(&self.held)
            .flat_map(|assault| assault.units.iter().copied())
    }

    pub fn pending_units(&self) -> usize {
        self.pending_specs().count()
    }

    pub fn cancel_pending(&mut self) {
        if let Some(plan) = &self.plan {
            self.next_assault = plan.assaults.len();
        }
        self.held.clear();
    }
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlanningStarted {
    pub round: u32,
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct BattleStarted {
    pub round: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BattleOutcome {
    WaveDefeated,
    TroopsDefeated,
}

#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct BattleEnded {
    pub round: u32,
    pub outcome: BattleOutcome,
    pub leak: f32,
}

#[derive(Message, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StartBattle;

#[derive(Message, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LeaveSpoils;

#[derive(Message, Clone, Debug, PartialEq)]
pub struct AssaultSpawned {
    pub spawn_point: usize,
    pub faction: Faction,
    pub enemies: Vec<(Entity, Vec2)>,
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct WaveEnemy {
    pub spec: EnemySpec,
    pub round: u32,
}

#[derive(Component, Clone, Copy, Debug, Default)]
pub struct UnscaledHealth;

pub const SPAWN_TILES: [IVec2; 3] = [IVec2::new(36, 10), IVec2::new(36, 16), IVec2::new(36, 4)];

pub fn interest(gold: u32, step: u32, cap: u32) -> u32 {
    gold.checked_div(step).unwrap_or(0).min(cap)
}

pub fn treasure_interest_cap(board: &Board, cap: u32) -> u32 {
    if board.has_legendary(Fusion::KingsTreasure) {
        u32::MAX
    } else {
        cap
    }
}

pub fn leak_damage(
    remaining: impl IntoIterator<Item = EnemySpec>,
    waves: &WaveBalance,
    per_point: f32,
) -> f32 {
    let points: f32 = remaining
        .into_iter()
        .map(|spec| enemy_points(spec, waves))
        .sum();
    points * per_point
}

pub fn battle_outcome(
    pending_enemies: usize,
    alive_enemies: usize,
    alive_troops: usize,
) -> Option<BattleOutcome> {
    if pending_enemies == 0 && alive_enemies == 0 {
        Some(BattleOutcome::WaveDefeated)
    } else if alive_troops == 0 {
        Some(BattleOutcome::TroopsDefeated)
    } else {
        None
    }
}

pub fn phase_after_battle(outcome: BattleOutcome, round: u32, balance: &RoundBalance) -> RunPhase {
    match outcome {
        BattleOutcome::WaveDefeated if round >= balance.final_round => RunPhase::Victory,
        _ => RunPhase::Spoils,
    }
}

pub fn spoils_finished(secs_left: f32, continue_requested: bool) -> bool {
    continue_requested || secs_left <= 0.0
}

pub fn nearest_spawn_point(pos: Vec2) -> usize {
    (0..SPAWN_TILES.len())
        .min_by(|a, b| {
            let da = tile_center(SPAWN_TILES[*a]).distance_squared(pos);
            let db = tile_center(SPAWN_TILES[*b]).distance_squared(pos);
            da.total_cmp(&db)
        })
        .unwrap_or(0)
}

pub fn spawn_point_position(grid: &Grid, index: usize) -> Vec2 {
    let tile = SPAWN_TILES[index % SPAWN_TILES.len()];
    tile_center(grid.nearest_free(tile).unwrap_or(tile))
}

pub fn accepting_orders(pause: Option<Res<State<PauseState>>>) -> bool {
    pause.is_none_or(|pause| *pause.get() == PauseState::Running)
}

pub fn world_running(
    phase: Option<Res<State<RunPhase>>>,
    pause: Option<Res<State<PauseState>>>,
) -> bool {
    let phase_runs = phase.is_none_or(|phase| {
        matches!(
            phase.get(),
            RunPhase::Sandbox | RunPhase::Planning | RunPhase::Battle
        )
    });
    phase_runs && accepting_orders(pause)
}

pub fn run_active(phase: Res<State<RunPhase>>) -> bool {
    matches!(
        phase.get(),
        RunPhase::Planning | RunPhase::Battle | RunPhase::Spoils
    )
}

pub fn spawn_assault(
    commands: &mut Commands,
    grid: &Grid,
    balance: &Balance,
    faction: Faction,
    round: u32,
    assault: &Assault,
) -> AssaultSpawned {
    let center = spawn_point_position(grid, assault.spawn_point);
    let bounds = walkable_rect();
    let offsets = formation_offsets(assault.units.len(), balance.formation_spacing);
    let enemies = assault
        .units
        .iter()
        .zip(offsets)
        .map(|(spec, offset)| {
            let pos = (center + offset).clamp(bounds.min, bounds.max);
            let modifiers = enemy_modifiers(*spec, round, &balance.waves);
            let faction = enemy_faction(*spec, faction);
            let enemy = spawn_unit(commands, spec.kind, Team::Enemy, faction, pos);
            commands.entity(enemy).insert((
                spec.role,
                WaveEnemy { spec: *spec, round },
                UnscaledHealth,
                DamageScale(modifiers.damage),
                Transform::from_translation(pos.extend(0.0))
                    .with_scale(Vec3::splat(modifiers.scale)),
            ));
            (enemy, pos)
        })
        .collect();
    AssaultSpawned {
        spawn_point: assault.spawn_point,
        faction,
        enemies,
    }
}

fn begin_run(mut next: ResMut<NextState<RunPhase>>) {
    next.set(RunPhase::Planning);
}

pub fn begin_planning(
    balance: Res<Balance>,
    loadout: Res<RunLoadout>,
    round: Res<RoundState>,
    choice: Res<EnemyChoice>,
    mut schedule: ResMut<WaveSchedule>,
    mut rng: ResMut<GameRng>,
    mut started: MessageWriter<PlanningStarted>,
) {
    let waves = loadout.crest_rules(&balance).waves(&balance.waves);
    let plan = match choice.chosen_for(round.round) {
        Some(option) => option.plan(&waves),
        None => plan_wave(round.round, &waves, &mut rng),
    };
    *schedule = WaveSchedule {
        plan: Some(plan),
        next_assault: 0,
        elapsed: 0.0,
        held: Vec::new(),
    };
    started.write(PlanningStarted { round: round.round });
}

fn begin_battle(
    mut round: ResMut<RoundState>,
    mut schedule: ResMut<WaveSchedule>,
    mut started: MessageWriter<BattleStarted>,
) {
    round.last_leak = 0.0;
    schedule.next_assault = 0;
    schedule.elapsed = 0.0;
    schedule.held.clear();
    started.write(BattleStarted { round: round.round });
}

pub fn begin_spoils(
    balance: Res<Balance>,
    board: Res<Board>,
    choice: Res<EnemyChoice>,
    decrees: Res<Decrees>,
    loadout: Res<RunLoadout>,
    mut round: ResMut<RoundState>,
    mut treasury: ResMut<Treasury>,
    mut round_gold: ResMut<RoundGold>,
) {
    let rounds = &balance.rounds;
    let effects = loadout_effects(&loadout, &balance);
    round_gold.interest = effects.interest(
        treasury.gold,
        rounds.interest_step,
        treasure_interest_cap(
            &board,
            interest_cap(&decrees, &balance.decrees)
                + loadout.lineage.interest_cap_bonus(&balance.lineages)
                + refined_interest_cap(&board, &balance.board.refinements),
        ),
    );
    round_gold.income = effects.fixed_income(rounds.round_income);
    round_gold.market = market_income(&board, &balance.board);
    round_gold.reward = choice.gold_reward_for(round.round);
    treasury.gold +=
        round_gold.income + round_gold.market + round_gold.interest + round_gold.reward;
    round.spoils_left = rounds.spoils_secs;
}

pub fn battle_blocked(board: &Board) -> bool {
    pending_decision(board).is_some()
}

fn start_battle(
    mut requests: MessageReader<StartBattle>,
    board: Res<Board>,
    mut next: ResMut<NextState<RunPhase>>,
) {
    if requests.read().count() > 0 && !battle_blocked(&board) {
        next.set(RunPhase::Battle);
    }
}

pub fn leave_spoils(
    time: Res<Time>,
    choice: Res<EnemyChoice>,
    mut requests: MessageReader<LeaveSpoils>,
    mut round: ResMut<RoundState>,
    mut next: ResMut<NextState<RunPhase>>,
) {
    let requested = requests.read().count() > 0;
    if choice.awaiting() {
        return;
    }
    round.spoils_left = (round.spoils_left - time.delta_secs()).max(0.0);
    if spoils_finished(round.spoils_left, requested) {
        round.round += 1;
        next.set(RunPhase::Planning);
    }
}

fn release_assaults(
    mut commands: Commands,
    time: Res<Time>,
    balance: Res<Balance>,
    grid: Res<Grid>,
    round: Res<RoundState>,
    mut schedule: ResMut<WaveSchedule>,
    units: Query<(&Team, &Health), With<Unit>>,
    mut spawned: MessageWriter<AssaultSpawned>,
) {
    let Some(plan) = schedule.plan.clone() else {
        return;
    };
    let mut ready = std::mem::take(&mut schedule.held);
    while let Some(assault) = plan.assaults.get(schedule.next_assault) {
        if assault_entry_delay(schedule.next_assault, &balance.waves) > schedule.elapsed {
            break;
        }
        ready.push(assault.clone());
        schedule.next_assault += 1;
    }
    let mut alive = units
        .iter()
        .filter(|(team, health)| **team == Team::Enemy && !health.is_dead())
        .count();
    for assault in ready {
        let (entering, waiting) = admit_assault(&assault, alive, balance.waves.max_alive_enemies);
        if !entering.units.is_empty() {
            alive += entering.units.len();
            spawned.write(spawn_assault(
                &mut commands,
                &grid,
                &balance,
                plan.faction,
                round.round,
                &entering,
            ));
        }
        if !waiting.units.is_empty() {
            schedule.held.push(waiting);
        }
    }
    schedule.elapsed += time.delta_secs();
}

fn scale_wave_enemy_health(
    mut commands: Commands,
    balance: Res<Balance>,
    loadout: Res<RunLoadout>,
    mut enemies: Query<(Entity, &WaveEnemy, &mut Health), With<UnscaledHealth>>,
) {
    let crest_health = loadout.crest_rules(&balance).enemy_health;
    for (entity, enemy, mut health) in &mut enemies {
        let modifiers = enemy_modifiers(enemy.spec, enemy.round, &balance.waves);
        *health = Health::full(health.max * modifiers.health * crest_health);
        commands.entity(entity).remove::<UnscaledHealth>();
    }
}

#[derive(bevy::ecs::system::SystemParam)]
struct Battlefield<'w, 's> {
    units: Query<
        'w,
        's,
        (
            Entity,
            &'static Team,
            &'static Health,
            Option<&'static WaveEnemy>,
        ),
        With<Unit>,
    >,
    buildings: Query<'w, 's, (&'static Building, &'static mut Health), Without<Unit>>,
}

impl Battlefield<'_, '_> {
    fn alive(&self, team: Team) -> impl Iterator<Item = (Entity, Option<&WaveEnemy>)> {
        self.units
            .iter()
            .filter(move |(_, other, health, _)| **other == team && !health.is_dead())
            .map(|(entity, _, _, enemy)| (entity, enemy))
    }

    fn hit_castle(&mut self, damage: f32) -> bool {
        let mut fallen = false;
        for (building, mut health) in &mut self.buildings {
            if building.kind == BuildingKind::Castle {
                health.current -= damage;
                fallen |= health.is_dead();
            }
        }
        fallen
    }
}

fn conclude_battle(
    mut commands: Commands,
    balance: Res<Balance>,
    mut round: ResMut<RoundState>,
    mut schedule: ResMut<WaveSchedule>,
    mut field: Battlefield,
    mut next: ResMut<NextState<RunPhase>>,
    mut ended: MessageWriter<BattleEnded>,
) {
    let enemies: Vec<(Entity, Option<EnemySpec>)> = field
        .alive(Team::Enemy)
        .map(|(entity, enemy)| (entity, enemy.map(|e| e.spec)))
        .collect();
    let troops = field.alive(Team::Player).count();
    let Some(outcome) = battle_outcome(schedule.pending_units(), enemies.len(), troops) else {
        return;
    };
    let mut leak = 0.0;
    let mut castle_fell = false;
    if outcome == BattleOutcome::TroopsDefeated {
        let remaining = enemies
            .iter()
            .filter_map(|(_, spec)| *spec)
            .chain(schedule.pending_specs());
        leak = leak_damage(remaining, &balance.waves, balance.rounds.leak_per_point);
        castle_fell = field.hit_castle(leak);
        schedule.cancel_pending();
        for (enemy, _) in enemies {
            commands.entity(enemy).despawn();
        }
    }
    round.last_leak = leak;
    ended.write(BattleEnded {
        round: round.round,
        outcome,
        leak,
    });
    next.set(if castle_fell {
        RunPhase::Defeat
    } else {
        phase_after_battle(outcome, round.round, &balance.rounds)
    });
}

fn detect_boss_defeat(
    mut commands: Commands,
    balance: Res<Balance>,
    enemies: Query<(&WaveEnemy, &Health)>,
) {
    let boss_fell = enemies
        .iter()
        .any(|(enemy, health)| enemy.spec.boss && health.is_dead());
    if boss_fell {
        commands.insert_resource(FinalBlow {
            remaining: balance.speed.final_blow_game_secs(),
        });
    }
}

fn detect_defeat(
    mut fallen: MessageReader<CastleDestroyed>,
    mut next: ResMut<NextState<RunPhase>>,
) {
    if fallen.read().count() > 0 {
        next.set(RunPhase::Defeat);
    }
}

fn discard<M: Message>(mut messages: ResMut<Messages<M>>) {
    messages.clear();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::{Construction, ConstructionKind, Lot};
    use crate::core::sim::Sim;
    use crate::rounds::enemy_choice::ChooseFaction;
    use crate::units::UnitKind;
    use crate::world::map::TILE;

    fn rounds() -> RoundBalance {
        RoundBalance::default()
    }

    #[test]
    fn leak_is_the_points_left_times_the_factor() {
        let waves = WaveBalance::default();
        let remaining = [
            EnemySpec::regular(UnitKind::Warrior),
            EnemySpec::regular(UnitKind::Lancer),
            EnemySpec::elite(UnitKind::Warrior),
        ];
        let points = waves.warrior.points
            + waves.lancer.points
            + waves.warrior.points * waves.elite_points_multiplier;
        let leak = leak_damage(remaining, &waves, 15.0);
        assert!((leak - points * 15.0).abs() < 1e-3);
        assert_eq!(leak_damage([], &waves, 15.0), 0.0);
    }

    #[test]
    fn battle_ends_when_one_side_is_gone() {
        assert_eq!(battle_outcome(3, 0, 4), None);
        assert_eq!(battle_outcome(0, 2, 4), None);
        assert_eq!(battle_outcome(0, 0, 4), Some(BattleOutcome::WaveDefeated));
        assert_eq!(battle_outcome(0, 0, 0), Some(BattleOutcome::WaveDefeated));
        assert_eq!(battle_outcome(0, 2, 0), Some(BattleOutcome::TroopsDefeated));
        assert_eq!(battle_outcome(5, 0, 0), Some(BattleOutcome::TroopsDefeated));
    }

    #[test]
    fn only_clearing_the_final_round_wins() {
        let b = rounds();
        assert_eq!(
            phase_after_battle(BattleOutcome::WaveDefeated, 15, &b),
            RunPhase::Victory
        );
        assert_eq!(
            phase_after_battle(BattleOutcome::WaveDefeated, 3, &b),
            RunPhase::Spoils
        );
        assert_eq!(
            phase_after_battle(BattleOutcome::TroopsDefeated, 15, &b),
            RunPhase::Spoils
        );
    }

    #[test]
    fn spoils_end_on_request_or_when_time_runs_out() {
        assert!(!spoils_finished(2.0, false));
        assert!(spoils_finished(2.0, true));
        assert!(spoils_finished(0.0, false));
    }

    #[test]
    fn interest_pays_one_per_ten_saved_up_to_the_cap() {
        assert_eq!(interest(0, 10, 5), 0);
        assert_eq!(interest(9, 10, 5), 0);
        assert_eq!(interest(10, 10, 5), 1);
        assert_eq!(interest(47, 10, 5), 4);
        assert_eq!(interest(50, 10, 5), 5);
        assert_eq!(interest(500, 10, 5), 5);
        assert_eq!(interest(500, 10, 8), 8);
        assert_eq!(interest(500, 0, 5), 0);
    }

    #[test]
    fn the_kings_treasure_lets_interest_pass_the_cap() {
        let mut board = Board::default();
        let market = Lot::new(0, 0);
        board.place(market, Construction::at_level(ConstructionKind::Market, 3));
        assert_eq!(interest(500, 10, treasure_interest_cap(&board, 5)), 5);
        board.transform(market, Fusion::KingsTreasure);
        assert_eq!(interest(500, 10, treasure_interest_cap(&board, 5)), 50);
    }

    #[test]
    fn spawn_points_are_on_the_east_far_from_the_castle() {
        let castle = tile_center(crate::world::map::CASTLE_TILE);
        for tile in SPAWN_TILES {
            assert!(tile_center(tile).distance(castle) > 25.0 * TILE);
        }
        assert_eq!(nearest_spawn_point(tile_center(IVec2::new(34, 18))), 1);
        assert_eq!(nearest_spawn_point(tile_center(IVec2::new(33, 1))), 2);
    }

    fn rounds_sim() -> Sim {
        rounds_sim_with(|_| {})
    }

    fn rounds_sim_with(edit: impl FnOnce(&mut Balance)) -> Sim {
        let mut sim = Sim::with_balance(edit);
        sim.spawn_castle();
        sim.start_rounds();
        sim
    }

    fn phase(sim: &Sim) -> RunPhase {
        *sim.world().resource::<State<RunPhase>>().get()
    }

    fn round(sim: &Sim) -> RoundState {
        sim.resource::<RoundState>()
    }

    fn gold(sim: &Sim) -> u32 {
        sim.resource::<Treasury>().gold
    }

    fn enemies(sim: &mut Sim) -> Vec<Entity> {
        sim.world_mut()
            .query_filtered::<(Entity, &Team), With<Unit>>()
            .iter(sim.world())
            .filter(|(_, team)| **team == Team::Enemy)
            .map(|(entity, _)| entity)
            .collect()
    }

    fn kill_enemies(sim: &mut Sim) {
        for enemy in enemies(sim) {
            sim.edit::<Health>(enemy, |h| h.current = 0.0);
        }
    }

    fn castle(sim: &mut Sim) -> Entity {
        sim.world_mut()
            .query::<(Entity, &Building)>()
            .iter(sim.world())
            .find(|(_, b)| b.kind == BuildingKind::Castle)
            .map(|(e, _)| e)
            .unwrap()
    }

    fn battle(sim: &mut Sim) {
        sim.world_mut().write_message(StartBattle);
        sim.step();
        sim.step();
        assert_eq!(phase(sim), RunPhase::Battle);
    }

    #[test]
    fn battle_waits_for_a_pending_specialization() {
        use crate::board::levels::{ChooseSpecialization, Specialization};
        use crate::board::{Construction, ConstructionKind, Lot};
        let mut sim = Sim::new_run();
        sim.step();
        let lot = Lot::new(0, 0);
        sim.world_mut()
            .resource_mut::<Board>()
            .place(lot, Construction::at_level(ConstructionKind::Archery, 3));
        sim.world_mut().write_message(StartBattle);
        sim.step();
        sim.step();
        assert_eq!(phase(&sim), RunPhase::Planning);
        sim.world_mut().write_message(ChooseSpecialization {
            lot,
            specialization: Specialization::FireArrows,
        });
        sim.step();
        battle(&mut sim);
    }

    fn clear_round(sim: &mut Sim) {
        sim.run_until(60.0, |sim| !enemies(sim).is_empty());
        sim.run_until(60.0, |sim| {
            if sim.resource::<WaveSchedule>().pending_units() == 0 {
                kill_enemies(sim);
            }
            phase(sim) != RunPhase::Battle
        });
    }

    #[test]
    fn blank_sandbox_never_starts_rounds() {
        let mut sim = Sim::new();
        sim.run_secs(2.0);
        assert_eq!(phase(&sim), RunPhase::Sandbox);
    }

    #[test]
    fn new_run_starts_in_planning_of_round_one() {
        let mut sim = Sim::new_run();
        sim.step();
        assert_eq!(phase(&sim), RunPhase::Planning);
        assert_eq!(round(&sim).round, 1);
        assert!(sim.resource::<WaveSchedule>().plan.is_some());
    }

    #[test]
    fn planning_has_no_clock_and_waits_for_the_battle_order() {
        let mut sim = rounds_sim();
        sim.run_secs(200.0);
        assert_eq!(phase(&sim), RunPhase::Planning);
        battle(&mut sim);
    }

    #[test]
    fn wave_enemies_come_ashore_at_the_spawn_points() {
        let mut sim = rounds_sim();
        sim.hold_the_line();
        battle(&mut sim);
        sim.run_until(1.0, |sim| !enemies(sim).is_empty());
        let wave = enemies(&mut sim);
        let planned = sim.resource::<WaveSchedule>().plan.unwrap().unit_count();
        assert_eq!(wave.len(), planned);
        for enemy in wave {
            assert!(sim.has::<WaveEnemy>(enemy));
            let pos = sim.pos(enemy);
            let spawn = tile_center(SPAWN_TILES[nearest_spawn_point(pos)]);
            assert!(pos.distance(spawn) < 3.0 * TILE);
        }
    }

    #[test]
    fn later_assaults_enter_after_their_delay() {
        let mut sim = rounds_sim_with(|b| b.waves.units_per_assault = 1);
        sim.hold_the_line();
        battle(&mut sim);
        sim.run_until(1.0, |sim| !enemies(sim).is_empty());
        assert_eq!(enemies(&mut sim).len(), 1);
        let interval = sim.resource::<Balance>().waves.assault_interval_secs;
        sim.run_secs(interval + 0.1);
        assert_eq!(enemies(&mut sim).len(), 2);
    }

    #[test]
    fn elite_enemies_get_more_health() {
        let mut sim = rounds_sim();
        let mut commands = sim.world_mut().commands();
        let assault = Assault {
            spawn_point: 0,
            units: vec![EnemySpec::elite(UnitKind::Warrior)],
        };
        let balance = Balance::default();
        let spawned = spawn_assault(
            &mut commands,
            &Grid::default(),
            &balance,
            Faction::Black,
            1,
            &assault,
        );
        sim.world_mut().flush();
        sim.step();
        let health = sim.get::<Health>(spawned.enemies[0].0);
        assert_eq!(health.max, balance.warrior_combat.max_health * 4.0);
        assert_eq!(health.current, health.max);
    }

    #[test]
    fn cleared_battle_pays_income_in_the_spoils_then_plans_the_next_round() {
        let mut sim = rounds_sim();
        sim.hold_the_line();
        battle(&mut sim);
        let before = gold(&sim);
        clear_round(&mut sim);
        sim.step();
        assert_eq!(phase(&sim), RunPhase::Spoils);
        let paid = sim.resource::<RoundGold>();
        assert_eq!(paid.income, 40);
        assert_eq!(paid.interest, interest(before + paid.from_kills, 10, 5));
        assert_eq!(gold(&sim), before + paid.total());
        sim.world_mut().write_message(ChooseFaction { option: 0 });
        sim.run_until(1.0, |sim| phase(sim) == RunPhase::Planning);
        assert_eq!(phase(&sim), RunPhase::Planning);
        assert_eq!(round(&sim).round, 2);
        assert_eq!(sim.resource::<WaveSchedule>().plan.unwrap().round, 2);
    }

    #[test]
    fn continue_leaves_the_spoils_at_once_when_the_next_enemy_is_fixed() {
        let mut sim = rounds_sim();
        sim.world_mut().resource_mut::<RoundState>().round = 4;
        sim.hold_the_line();
        battle(&mut sim);
        clear_round(&mut sim);
        sim.step();
        assert_eq!(phase(&sim), RunPhase::Spoils);
        sim.world_mut().write_message(LeaveSpoils);
        sim.step();
        sim.step();
        assert_eq!(phase(&sim), RunPhase::Planning);
        assert_eq!(round(&sim).round, 5);
    }

    #[test]
    fn wave_marches_from_the_shore_and_hits_the_castle() {
        let mut sim = rounds_sim();
        sim.hold_the_line();
        battle(&mut sim);
        let castle = castle(&mut sim);
        let hit = sim.run_until(60.0, |sim| sim.get::<Health>(castle).is_wounded());
        assert!(hit);
    }

    #[test]
    fn without_troops_the_wave_leaks_into_the_castle_and_the_round_ends() {
        let mut sim = rounds_sim();
        let castle = castle(&mut sim);
        let plan = sim.resource::<WaveSchedule>().plan.unwrap();
        let balance = sim.resource::<Balance>();
        let expected = leak_damage(
            plan.units().copied(),
            &balance.waves,
            balance.rounds.leak_per_point,
        );
        assert!(expected > 0.0);
        battle(&mut sim);
        sim.step();
        assert_eq!(phase(&sim), RunPhase::Spoils);
        assert!(enemies(&mut sim).is_empty());
        assert_eq!(sim.resource::<WaveSchedule>().pending_units(), 0);
        let health = sim.get::<Health>(castle);
        assert!((health.max - health.current - expected).abs() < 1e-3);
        assert!((round(&sim).last_leak - expected).abs() < 1e-3);
        sim.world_mut().write_message(ChooseFaction { option: 0 });
        sim.run_until(1.0, |sim| phase(sim) == RunPhase::Planning);
        assert_eq!(round(&sim).round, 2);
    }

    #[test]
    fn a_leak_that_empties_the_castle_is_defeat() {
        let mut sim = rounds_sim();
        let castle = castle(&mut sim);
        sim.edit::<Health>(castle, |h| h.current = 1.0);
        battle(&mut sim);
        sim.run_until(1.0, |sim| phase(sim) == RunPhase::Defeat);
        assert_eq!(phase(&sim), RunPhase::Defeat);
    }

    #[test]
    fn castle_at_zero_is_defeat() {
        let mut sim = rounds_sim();
        let castle = castle(&mut sim);
        sim.edit::<Health>(castle, |h| h.current = 0.0);
        sim.step();
        sim.step();
        assert_eq!(phase(&sim), RunPhase::Defeat);
    }

    #[test]
    fn clearing_the_final_round_is_victory() {
        let mut sim = rounds_sim_with(|b| b.rounds.final_round = 1);
        sim.hold_the_line();
        battle(&mut sim);
        clear_round(&mut sim);
        sim.step();
        assert_eq!(phase(&sim), RunPhase::Victory);
    }

    #[test]
    fn paused_game_ignores_the_battle_order() {
        let mut sim = rounds_sim();
        sim.set_paused(true);
        sim.world_mut().write_message(StartBattle);
        sim.run_secs(1.0);
        assert_eq!(phase(&sim), RunPhase::Planning);
        sim.set_paused(false);
        sim.run_secs(1.0);
        assert_eq!(phase(&sim), RunPhase::Planning);
    }

    fn spawn_assault_of(
        sim: &mut Sim,
        faction: Faction,
        round: u32,
        units: Vec<EnemySpec>,
    ) -> Vec<Entity> {
        let balance = sim.resource::<Balance>();
        let assault = Assault {
            spawn_point: 0,
            units,
        };
        let mut commands = sim.world_mut().commands();
        let spawned = spawn_assault(
            &mut commands,
            &Grid::default(),
            &balance,
            faction,
            round,
            &assault,
        );
        sim.world_mut().flush();
        sim.step();
        spawned.enemies.into_iter().map(|(e, _)| e).collect()
    }

    #[test]
    fn wave_enters_in_spaced_assaults_and_respects_the_alive_cap() {
        let mut sim = rounds_sim_with(|b| {
            b.waves.units_per_assault = 2;
            b.waves.assault_interval_secs = 2.0;
            b.waves.max_alive_enemies = 3;
        });
        sim.world_mut().resource_mut::<RoundState>().round = 4;
        sim.world_mut()
            .resource_mut::<NextState<RunPhase>>()
            .set(RunPhase::Planning);
        sim.step();
        sim.hold_the_line();
        battle(&mut sim);
        sim.run_until(1.0, |sim| !enemies(sim).is_empty());
        let planned = sim.resource::<WaveSchedule>().plan.unwrap().unit_count();
        assert!(planned > 4);
        assert_eq!(enemies(&mut sim).len(), 2);
        sim.run_secs(1.0);
        assert_eq!(enemies(&mut sim).len(), 2);
        sim.run_secs(1.5);
        assert_eq!(enemies(&mut sim).len(), 3);
        sim.run_secs(6.0);
        assert_eq!(enemies(&mut sim).len(), 3);
        assert_eq!(sim.resource::<WaveSchedule>().pending_units(), planned - 3);
        let mut entered = 3;
        while entered < planned {
            let victim = enemies(&mut sim)[0];
            sim.edit::<Health>(victim, |h| h.current = 0.0);
            sim.run_secs(0.1);
            assert!(enemies(&mut sim).len() <= 3);
            entered += 1;
            assert_eq!(
                sim.resource::<WaveSchedule>().pending_units(),
                planned - entered
            );
        }
        assert_eq!(enemies(&mut sim).len(), 3);
    }

    #[test]
    fn elites_and_boss_wear_black_and_boss_is_bigger() {
        let mut sim = rounds_sim();
        let spawned = spawn_assault_of(
            &mut sim,
            Faction::Red,
            15,
            vec![
                EnemySpec::regular(UnitKind::Warrior),
                EnemySpec::elite(UnitKind::Warrior),
                EnemySpec::boss(UnitKind::Lancer),
            ],
        );
        assert_eq!(sim.get::<Faction>(spawned[0]), Faction::Red);
        assert_eq!(sim.get::<Faction>(spawned[1]), Faction::Black);
        assert_eq!(sim.get::<Faction>(spawned[2]), Faction::Black);
        let boss = sim.get::<Transform>(spawned[2]).scale;
        assert!((boss.x - 1.6).abs() < 1e-6);
        assert_eq!(sim.get::<Transform>(spawned[0]).scale, Vec3::ONE);
        let balance = sim.resource::<Balance>();
        let growth = crate::rounds::waves::enemy_health_multiplier(15, &balance.waves);
        let boss_health = sim.get::<Health>(spawned[2]).max;
        let expected = balance.combat(UnitKind::Lancer).max_health * 25.0 * growth;
        assert!((boss_health - expected).abs() < 1e-2);
    }

    fn first_hit(sim: &mut Sim, spec: EnemySpec, tile: IVec2) -> f32 {
        let target = sim.spawn_player(UnitKind::Warrior, tile);
        let max = sim.get::<Health>(target).max;
        let enemy = spawn_assault_of(sim, Faction::Red, 1, vec![spec])[0];
        let near = tile_center(tile) + Vec2::new(TILE * 0.5, 0.0);
        sim.edit::<Transform>(enemy, |t| t.translation = near.extend(0.0));
        let hit = sim.run_until(5.0, |sim| sim.get::<Health>(target).current < max);
        assert!(hit);
        let damage = max - sim.get::<Health>(target).current;
        sim.world_mut().entity_mut(target).despawn();
        sim.world_mut().entity_mut(enemy).despawn();
        damage
    }

    #[test]
    fn elite_enemies_hit_harder() {
        let mut sim = rounds_sim_with(|b| b.waves.max_alive_enemies = 10);
        let regular = first_hit(
            &mut sim,
            EnemySpec::regular(UnitKind::Warrior),
            IVec2::new(26, 4),
        );
        let elite = first_hit(
            &mut sim,
            EnemySpec::elite(UnitKind::Warrior),
            IVec2::new(26, 14),
        );
        let base = sim.resource::<Balance>().warrior_combat.damage;
        assert!((regular - base).abs() < 1e-3, "regular hit {regular}");
        assert!((elite - base * 2.0).abs() < 1e-3, "elite hit {elite}");
    }

    fn boss_round_sim(edit: impl FnOnce(&mut Balance)) -> Sim {
        let mut sim = Sim::with_balance(|b| {
            b.waves.assault_interval_secs = 0.1;
            b.waves.max_alive_enemies = 500;
            edit(b);
        });
        sim.spawn_castle();
        sim.world_mut().resource_mut::<RoundState>().round = 15;
        sim.start_rounds();
        sim
    }

    fn wave_enemies(sim: &mut Sim) -> Vec<(Entity, WaveEnemy)> {
        sim.world_mut()
            .query::<(Entity, &WaveEnemy)>()
            .iter(sim.world())
            .map(|(entity, enemy)| (entity, *enemy))
            .collect()
    }

    fn the_boss(sim: &mut Sim) -> Option<Entity> {
        wave_enemies(sim)
            .into_iter()
            .find(|(_, enemy)| enemy.spec.boss)
            .map(|(entity, _)| entity)
    }

    #[test]
    fn final_wave_brings_the_boss_and_its_escort() {
        let mut sim = boss_round_sim(|_| {});
        let plan = sim.resource::<WaveSchedule>().plan.unwrap();
        sim.hold_the_line();
        battle(&mut sim);
        let all_in = sim.run_until(10.0, |sim| {
            sim.resource::<WaveSchedule>().pending_units() == 0 && !enemies(sim).is_empty()
        });
        assert!(all_in);
        let wave = wave_enemies(&mut sim);
        assert_eq!(wave.len(), plan.unit_count());
        let bosses: Vec<Entity> = wave
            .iter()
            .filter(|(_, enemy)| enemy.spec.boss)
            .map(|(entity, _)| *entity)
            .collect();
        assert_eq!(bosses.len(), 1);
        let boss = bosses[0];
        assert_eq!(sim.get::<UnitKind>(boss), UnitKind::Lancer);
        assert_eq!(sim.get::<Faction>(boss), Faction::Black);
        assert!((sim.get::<Transform>(boss).scale.x - 1.6).abs() < 1e-6);
        assert_eq!(
            sim.get::<crate::units::role::Role>(boss),
            crate::units::role::Role::Besieger
        );

        let balance = sim.resource::<Balance>().waves;
        let escort_points: f32 = wave
            .iter()
            .filter(|(_, enemy)| !enemy.spec.boss)
            .map(|(_, enemy)| enemy_points(enemy.spec, &balance))
            .sum();
        let escort_budget =
            crate::rounds::waves::round_budget(14, &balance) * balance.boss_escort_share;
        assert!(wave.len() > 10, "escort of {} units", wave.len() - 1);
        assert!(escort_points <= escort_budget + 1e-3);
        assert!(
            escort_points > escort_budget * 0.8,
            "escort worth {escort_points}"
        );
        assert!(
            wave.iter()
                .all(|(entity, _)| sim.get::<Faction>(*entity) == Faction::Black)
        );
    }

    #[test]
    fn killing_the_boss_wins_after_a_brief_slow_motion_without_spoils() {
        let mut sim = boss_round_sim(|_| {});
        sim.hold_the_line();
        battle(&mut sim);
        let arrived = sim.run_until(5.0, |sim| the_boss(sim).is_some());
        assert!(arrived);
        sim.run_secs(0.5);
        let boss = the_boss(&mut sim).unwrap();
        sim.edit::<Health>(boss, |h| h.current = 0.0);
        let mut phases = Vec::new();
        let mut slowed = 0;
        sim.run_until(2.0, |sim| {
            phases.push(phase(sim));
            if sim.world().resource::<Time<Virtual>>().relative_speed() < 1.0 {
                slowed += 1;
            }
            phase(sim) == RunPhase::Victory
        });
        assert_eq!(phase(&sim), RunPhase::Victory);
        assert!(!phases.contains(&RunPhase::Spoils));
        let real_secs = slowed as f32 / crate::core::sim::STEPS_PER_SEC;
        assert!(
            (real_secs - 1.0).abs() < 0.1,
            "slow motion for {real_secs} s"
        );
        assert!(!enemies(&mut sim).is_empty(), "escort still on the field");
        sim.run_secs(2.0);
        assert_eq!(phase(&sim), RunPhase::Victory);
    }
}
