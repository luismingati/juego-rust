use bevy::ecs::message::Messages;
use bevy::prelude::*;

use crate::buildings::destruction::CastleDestroyed;
use crate::buildings::{Building, BuildingKind};
use crate::cards::effects::PlayerCards;
use crate::cards::modifiers::income_multiplier;
use crate::core::balance::Balance;
use crate::core::grid::{Grid, tile_center};
use crate::core::orders::{Order, formation_offsets};
use crate::core::rng::GameRng;
use crate::economy::Stockpile;
use crate::game::GameSet;
use crate::rounds::restart::RunSetup;
use crate::rounds::waves::{
    EnemySpec, WaveGroup, WavePlan, admit_group, cap_reached, enemy_faction, enemy_modifiers,
    group_entry_delay, plan_wave,
};
use crate::units::combat::{DamageScale, Health, despawn_dead};
use crate::units::enemy_ai::{Fleeing, Wrecker, order_retreat};
use crate::units::{Faction, Team, Unit, spawn_unit};
use crate::world::map::{TILE, walkable_rect};

pub mod restart;
pub mod run_stats;
pub mod waves;

pub struct RoundsPlugin;

impl Plugin for RoundsPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<RunPhase>()
            .add_sub_state::<RoundEndStep>()
            .init_state::<PauseState>()
            .init_resource::<RoundState>()
            .init_resource::<WaveSchedule>()
            .init_resource::<ManualRoundEndSteps>()
            .add_message::<PreparationStarted>()
            .add_message::<SiegeStarted>()
            .add_message::<SiegeEnded>()
            .add_message::<StartSiegeNow>()
            .add_message::<CompleteRoundEndStep>()
            .add_message::<WaveGroupSpawned>()
            .add_systems(RunSetup, begin_run)
            .add_systems(OnEnter(RunPhase::Preparation), begin_preparation)
            .add_systems(OnEnter(RunPhase::Siege), begin_siege)
            .add_systems(
                FixedUpdate,
                (start_siege_now, count_down_preparation)
                    .chain()
                    .in_set(GameSet::Orders)
                    .run_if(in_state(RunPhase::Preparation)),
            )
            .add_systems(
                FixedUpdate,
                release_wave_groups
                    .in_set(GameSet::Economy)
                    .run_if(in_state(RunPhase::Siege)),
            )
            .add_systems(FixedUpdate, scale_wave_enemy_health.in_set(GameSet::Ai))
            .add_systems(
                FixedUpdate,
                (
                    track_castle_damage,
                    conclude_siege.run_if(in_state(RunPhase::Siege)),
                    detect_boss_defeat,
                    detect_defeat,
                )
                    .chain()
                    .in_set(GameSet::Cleanup)
                    .before(despawn_dead)
                    .run_if(run_active),
            )
            .add_systems(
                FixedUpdate,
                advance_round_end
                    .after(GameSet::Cleanup)
                    .run_if(in_state(RunPhase::RoundEnd))
                    .run_if(in_state(PauseState::Running)),
            )
            .add_systems(
                PostUpdate,
                (discard::<Order>, discard::<StartSiegeNow>).run_if(in_state(PauseState::Paused)),
            );
        app.add_plugins((run_stats::RunStatsPlugin, restart::RestartPlugin));
    }
}

#[derive(States, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RunPhase {
    #[default]
    Sandbox,
    Preparation,
    Siege,
    RoundEnd,
    Victory,
    Defeat,
}

#[derive(SubStates, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[source(RunPhase = RunPhase::RoundEnd)]
pub enum RoundEndStep {
    #[default]
    Upkeep,
    Summary,
    CardChoice,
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
    pub first_preparation_secs: f32,
    pub preparation_secs: f32,
    pub preparation_gold_income: u32,
    pub early_start_gold_per_sec: f32,
    pub flee_vanish_radius: f32,
}

impl Default for RoundBalance {
    fn default() -> Self {
        Self {
            final_round: 15,
            first_preparation_secs: 120.0,
            preparation_secs: 75.0,
            preparation_gold_income: 40,
            early_start_gold_per_sec: 0.5,
            flee_vanish_radius: TILE,
        }
    }
}

#[derive(Resource, Clone, Debug, PartialEq)]
pub struct RoundState {
    pub round: u32,
    pub preparation_left: f32,
    pub castle_damage_this_round: f32,
    pub last_castle_health: Option<f32>,
}

impl Default for RoundState {
    fn default() -> Self {
        Self {
            round: 1,
            preparation_left: RoundBalance::default().first_preparation_secs,
            castle_damage_this_round: 0.0,
            last_castle_health: None,
        }
    }
}

#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct WaveSchedule {
    pub plan: Option<WavePlan>,
    pub next_group: usize,
    pub elapsed: f32,
    pub held: Vec<WaveGroup>,
}

impl WaveSchedule {
    pub fn pending_groups(&self) -> &[WaveGroup] {
        self.plan
            .as_ref()
            .and_then(|plan| plan.groups.get(self.next_group..))
            .unwrap_or_default()
    }

    pub fn pending_units(&self) -> usize {
        self.pending_groups()
            .iter()
            .chain(&self.held)
            .map(|g| g.units.len())
            .sum()
    }

    pub fn cancel_pending(&mut self) {
        if let Some(plan) = &self.plan {
            self.next_group = plan.groups.len();
        }
        self.held.clear();
    }
}

#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct ManualRoundEndSteps(pub Vec<RoundEndStep>);

impl ManualRoundEndSteps {
    pub fn claim(&mut self, step: RoundEndStep) {
        if !self.0.contains(&step) {
            self.0.push(step);
        }
    }

    pub fn is_manual(&self, step: RoundEndStep) -> bool {
        self.0.contains(&step)
    }
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct PreparationStarted {
    pub round: u32,
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct SiegeStarted {
    pub round: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SiegeOutcome {
    WaveDefeated,
    CastleCapReached,
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct SiegeEnded {
    pub round: u32,
    pub outcome: SiegeOutcome,
}

#[derive(Message, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StartSiegeNow;

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct CompleteRoundEndStep(pub RoundEndStep);

#[derive(Message, Clone, Debug, PartialEq)]
pub struct WaveGroupSpawned {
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

#[derive(Component, Clone, Copy, Debug, Default)]
pub struct Starving;

pub const SPAWN_TILES: [IVec2; 3] = [IVec2::new(30, 10), IVec2::new(30, 17), IVec2::new(30, 2)];

pub fn preparation_secs(round: u32, balance: &RoundBalance) -> f32 {
    if round <= 1 {
        balance.first_preparation_secs
    } else {
        balance.preparation_secs
    }
}

pub fn preparation_income(round: u32, balance: &RoundBalance) -> u32 {
    if round <= 1 {
        0
    } else {
        balance.preparation_gold_income
    }
}

pub fn taxed_income(base: u32, multiplier: f32) -> u32 {
    (base as f32 * multiplier).round() as u32
}

pub fn early_start_bonus(secs_left: f32, balance: &RoundBalance) -> u32 {
    (secs_left.max(0.0) * balance.early_start_gold_per_sec).round() as u32
}

pub fn castle_damage_taken(previous: f32, current: f32) -> f32 {
    (previous - current).max(0.0)
}

pub fn cap_applies(round: u32, balance: &RoundBalance) -> bool {
    round < balance.final_round
}

pub fn castle_floor_fraction(health: Health, damage_this_round: f32, cap: f32) -> f32 {
    if health.max <= 0.0 {
        return 0.0;
    }
    let room = (cap - damage_this_round).max(0.0);
    ((health.current - room) / health.max).clamp(0.0, 1.0)
}

pub fn siege_outcome(pending: usize, alive: usize, cap_hit: bool) -> Option<SiegeOutcome> {
    if pending == 0 && alive == 0 {
        Some(SiegeOutcome::WaveDefeated)
    } else if cap_hit {
        Some(SiegeOutcome::CastleCapReached)
    } else {
        None
    }
}

pub fn phase_after_siege(outcome: SiegeOutcome, round: u32, balance: &RoundBalance) -> RunPhase {
    match outcome {
        SiegeOutcome::WaveDefeated if round >= balance.final_round => RunPhase::Victory,
        _ => RunPhase::RoundEnd,
    }
}

pub fn next_round_end_step(step: RoundEndStep) -> Option<RoundEndStep> {
    match step {
        RoundEndStep::Upkeep => Some(RoundEndStep::Summary),
        RoundEndStep::Summary => Some(RoundEndStep::CardChoice),
        RoundEndStep::CardChoice => None,
    }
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
            RunPhase::Sandbox | RunPhase::Preparation | RunPhase::Siege
        )
    });
    phase_runs && accepting_orders(pause)
}

pub fn run_active(phase: Res<State<RunPhase>>) -> bool {
    matches!(
        phase.get(),
        RunPhase::Preparation | RunPhase::Siege | RunPhase::RoundEnd
    )
}

pub fn spawn_wave_group(
    commands: &mut Commands,
    grid: &Grid,
    balance: &Balance,
    faction: Faction,
    round: u32,
    group: &WaveGroup,
) -> WaveGroupSpawned {
    let center = spawn_point_position(grid, group.spawn_point);
    let bounds = walkable_rect();
    let offsets = formation_offsets(group.units.len(), balance.formation_spacing);
    let enemies = group
        .units
        .iter()
        .zip(offsets)
        .map(|(spec, offset)| {
            let pos = (center + offset).clamp(bounds.min, bounds.max);
            let modifiers = enemy_modifiers(*spec, round, &balance.waves);
            let faction = enemy_faction(*spec, faction);
            let enemy = spawn_unit(commands, spec.kind, Team::Enemy, faction, pos);
            if spec.boss {
                commands.entity(enemy).insert(Wrecker);
            }
            commands.entity(enemy).insert((
                WaveEnemy { spec: *spec, round },
                UnscaledHealth,
                DamageScale(modifiers.damage),
                Transform::from_translation(pos.extend(0.0))
                    .with_scale(Vec3::splat(modifiers.scale)),
            ));
            (enemy, pos)
        })
        .collect();
    WaveGroupSpawned {
        spawn_point: group.spawn_point,
        faction,
        enemies,
    }
}

fn begin_run(mut next: ResMut<NextState<RunPhase>>) {
    next.set(RunPhase::Preparation);
}

fn heal_player_units(units: &mut Query<(&Team, &mut Health), (With<Unit>, Without<Starving>)>) {
    for (team, mut health) in units.iter_mut() {
        if *team == Team::Player && health.is_wounded() && !health.is_dead() {
            health.current = health.max;
        }
    }
}

fn begin_preparation(
    balance: Res<Balance>,
    mut round: ResMut<RoundState>,
    mut schedule: ResMut<WaveSchedule>,
    mut rng: ResMut<GameRng>,
    mut stockpile: ResMut<Stockpile>,
    cards: Res<PlayerCards>,
    mut units: Query<(&Team, &mut Health), (With<Unit>, Without<Starving>)>,
    mut started: MessageWriter<PreparationStarted>,
) {
    let number = round.round;
    round.preparation_left = preparation_secs(number, &balance.rounds);
    round.castle_damage_this_round = 0.0;
    stockpile.gold += taxed_income(
        preparation_income(number, &balance.rounds),
        income_multiplier(&cards.collection),
    );
    heal_player_units(&mut units);
    *schedule = WaveSchedule {
        plan: Some(plan_wave(number, &balance.waves, &mut rng)),
        next_group: 0,
        elapsed: 0.0,
        held: Vec::new(),
    };
    started.write(PreparationStarted { round: number });
}

fn begin_siege(
    mut round: ResMut<RoundState>,
    mut schedule: ResMut<WaveSchedule>,
    mut started: MessageWriter<SiegeStarted>,
) {
    round.preparation_left = 0.0;
    schedule.next_group = 0;
    schedule.elapsed = 0.0;
    schedule.held.clear();
    started.write(SiegeStarted { round: round.round });
}

fn start_siege_now(
    balance: Res<Balance>,
    mut requests: MessageReader<StartSiegeNow>,
    mut round: ResMut<RoundState>,
    mut stockpile: ResMut<Stockpile>,
    mut next: ResMut<NextState<RunPhase>>,
) {
    if requests.read().count() == 0 || round.preparation_left <= 0.0 {
        return;
    }
    stockpile.gold += early_start_bonus(round.preparation_left, &balance.rounds);
    round.preparation_left = 0.0;
    next.set(RunPhase::Siege);
}

fn count_down_preparation(
    time: Res<Time>,
    mut round: ResMut<RoundState>,
    mut next: ResMut<NextState<RunPhase>>,
) {
    if round.preparation_left <= 0.0 {
        next.set(RunPhase::Siege);
        return;
    }
    round.preparation_left = (round.preparation_left - time.delta_secs()).max(0.0);
    if round.preparation_left <= 0.0 {
        next.set(RunPhase::Siege);
    }
}

fn release_wave_groups(
    mut commands: Commands,
    time: Res<Time>,
    balance: Res<Balance>,
    grid: Res<Grid>,
    round: Res<RoundState>,
    mut schedule: ResMut<WaveSchedule>,
    units: Query<(&Team, &Health), With<Unit>>,
    mut spawned: MessageWriter<WaveGroupSpawned>,
) {
    let Some(plan) = schedule.plan.clone() else {
        return;
    };
    let mut ready = std::mem::take(&mut schedule.held);
    while let Some(group) = plan.groups.get(schedule.next_group) {
        if group_entry_delay(schedule.next_group, &balance.waves) > schedule.elapsed {
            break;
        }
        ready.push(group.clone());
        schedule.next_group += 1;
    }
    let mut alive = units
        .iter()
        .filter(|(team, health)| **team == Team::Enemy && !health.is_dead())
        .count();
    for group in ready {
        let (entering, waiting) = admit_group(&group, alive, balance.waves.max_alive_enemies);
        if !entering.units.is_empty() {
            alive += entering.units.len();
            spawned.write(spawn_wave_group(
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
    mut enemies: Query<(Entity, &WaveEnemy, &mut Health), With<UnscaledHealth>>,
) {
    for (entity, enemy, mut health) in &mut enemies {
        let modifiers = enemy_modifiers(enemy.spec, enemy.round, &balance.waves);
        *health = Health::full(health.max * modifiers.health);
        commands.entity(entity).remove::<UnscaledHealth>();
    }
}

fn castle_health(buildings: &Query<(&Building, &Health)>) -> Option<Health> {
    buildings
        .iter()
        .find(|(building, _)| building.kind == BuildingKind::Castle)
        .map(|(_, health)| *health)
}

fn track_castle_damage(mut round: ResMut<RoundState>, buildings: Query<(&Building, &Health)>) {
    let Some(health) = castle_health(&buildings) else {
        return;
    };
    let damage = round
        .last_castle_health
        .map_or(0.0, |last| castle_damage_taken(last, health.current));
    if damage > 0.0 {
        round.castle_damage_this_round += damage;
    }
    if round.last_castle_health != Some(health.current) {
        round.last_castle_health = Some(health.current);
    }
}

fn conclude_siege(
    mut commands: Commands,
    balance: Res<Balance>,
    round: Res<RoundState>,
    mut schedule: ResMut<WaveSchedule>,
    buildings: Query<(&Building, &Health)>,
    enemies: Query<(Entity, &Team, &Health, &Transform), (With<Unit>, Without<Fleeing>)>,
    mut next: ResMut<NextState<RunPhase>>,
    mut ended: MessageWriter<SiegeEnded>,
) {
    let alive: Vec<(Entity, Vec2)> = enemies
        .iter()
        .filter(|(_, team, health, _)| **team == Team::Enemy && !health.is_dead())
        .map(|(entity, _, _, transform)| (entity, transform.translation.truncate()))
        .collect();
    let cap_hit = cap_applies(round.round, &balance.rounds)
        && castle_health(&buildings).is_some_and(|castle| {
            cap_reached(round.castle_damage_this_round, castle.max, &balance.waves)
        });
    let Some(outcome) = siege_outcome(schedule.pending_units(), alive.len(), cap_hit) else {
        return;
    };
    if outcome == SiegeOutcome::CastleCapReached {
        schedule.cancel_pending();
        for (enemy, pos) in alive {
            let exit = tile_center(SPAWN_TILES[nearest_spawn_point(pos)]);
            order_retreat(&mut commands, enemy, exit);
        }
    }
    ended.write(SiegeEnded {
        round: round.round,
        outcome,
    });
    next.set(phase_after_siege(outcome, round.round, &balance.rounds));
}

fn detect_boss_defeat(
    enemies: Query<(&WaveEnemy, &Health)>,
    mut next: ResMut<NextState<RunPhase>>,
) {
    let boss_fell = enemies
        .iter()
        .any(|(enemy, health)| enemy.spec.boss && health.is_dead());
    if boss_fell {
        next.set(RunPhase::Victory);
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

fn advance_round_end(
    step: Res<State<RoundEndStep>>,
    manual: Res<ManualRoundEndSteps>,
    mut completed: MessageReader<CompleteRoundEndStep>,
    mut round: ResMut<RoundState>,
    mut next_step: ResMut<NextState<RoundEndStep>>,
    mut next_phase: ResMut<NextState<RunPhase>>,
) {
    let current = *step.get();
    let done = completed.read().any(|c| c.0 == current);
    if manual.is_manual(current) && !done {
        return;
    }
    match next_round_end_step(current) {
        Some(following) => next_step.set(following),
        None => {
            round.round += 1;
            next_phase.set(RunPhase::Preparation);
        }
    }
}

fn discard<M: Message>(mut messages: ResMut<Messages<M>>) {
    messages.clear();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::orders::OrderKind;
    use crate::core::sim::Sim;
    use crate::units::UnitKind;

    fn rounds() -> RoundBalance {
        RoundBalance::default()
    }

    #[test]
    fn preparation_lasts_ninety_then_sixty_seconds() {
        assert_eq!(preparation_secs(1, &rounds()), 120.0);
        assert_eq!(preparation_secs(2, &rounds()), 75.0);
        assert_eq!(preparation_secs(14, &rounds()), 75.0);
    }

    #[test]
    fn income_starts_from_the_second_round() {
        assert_eq!(preparation_income(1, &rounds()), 0);
        assert_eq!(preparation_income(2, &rounds()), 40);
    }

    #[test]
    fn early_start_pays_per_second_left() {
        let b = rounds();
        assert_eq!(early_start_bonus(60.0, &b), 30);
        assert_eq!(early_start_bonus(59.99, &b), 30);
        assert_eq!(early_start_bonus(90.0, &b), 45);
        assert_eq!(early_start_bonus(0.0, &b), 0);
        assert_eq!(early_start_bonus(-3.0, &b), 0);
    }

    #[test]
    fn castle_damage_counts_only_losses() {
        assert_eq!(castle_damage_taken(100.0, 80.0), 20.0);
        assert_eq!(castle_damage_taken(80.0, 100.0), 0.0);
    }

    #[test]
    fn castle_floor_marks_how_far_it_may_still_fall() {
        let full = Health::full(1000.0);
        assert!((castle_floor_fraction(full, 0.0, 250.0) - 0.75).abs() < 1e-6);
        let hurt = Health {
            current: 900.0,
            max: 1000.0,
        };
        assert!((castle_floor_fraction(hurt, 100.0, 250.0) - 0.75).abs() < 1e-6);
        assert!((castle_floor_fraction(hurt, 400.0, 250.0) - 0.9).abs() < 1e-6);
        let low = Health {
            current: 100.0,
            max: 1000.0,
        };
        assert_eq!(castle_floor_fraction(low, 0.0, 250.0), 0.0);
    }

    #[test]
    fn cap_does_not_apply_to_the_final_round() {
        assert!(cap_applies(14, &rounds()));
        assert!(!cap_applies(15, &rounds()));
    }

    #[test]
    fn siege_ends_when_wave_is_gone_or_cap_is_hit() {
        assert_eq!(siege_outcome(3, 0, false), None);
        assert_eq!(siege_outcome(0, 2, false), None);
        assert_eq!(siege_outcome(0, 0, false), Some(SiegeOutcome::WaveDefeated));
        assert_eq!(siege_outcome(0, 0, true), Some(SiegeOutcome::WaveDefeated));
        assert_eq!(
            siege_outcome(4, 2, true),
            Some(SiegeOutcome::CastleCapReached)
        );
    }

    #[test]
    fn final_round_cleared_is_victory() {
        let b = rounds();
        assert_eq!(
            phase_after_siege(SiegeOutcome::WaveDefeated, 15, &b),
            RunPhase::Victory
        );
        assert_eq!(
            phase_after_siege(SiegeOutcome::WaveDefeated, 3, &b),
            RunPhase::RoundEnd
        );
        assert_eq!(
            phase_after_siege(SiegeOutcome::CastleCapReached, 3, &b),
            RunPhase::RoundEnd
        );
    }

    #[test]
    fn round_end_goes_upkeep_summary_card_choice() {
        assert_eq!(
            next_round_end_step(RoundEndStep::Upkeep),
            Some(RoundEndStep::Summary)
        );
        assert_eq!(
            next_round_end_step(RoundEndStep::Summary),
            Some(RoundEndStep::CardChoice)
        );
        assert_eq!(next_round_end_step(RoundEndStep::CardChoice), None);
    }

    #[test]
    fn spawn_points_are_on_the_east_far_from_the_castle() {
        let castle = tile_center(crate::world::map::CASTLE_TILE);
        for tile in SPAWN_TILES {
            assert!(tile_center(tile).distance(castle) > 20.0 * TILE);
        }
        assert_eq!(nearest_spawn_point(tile_center(IVec2::new(28, 18))), 1);
        assert_eq!(nearest_spawn_point(tile_center(IVec2::new(25, 1))), 2);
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
        sim.resource::<Stockpile>().gold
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

    fn secs_until(sim: &mut Sim, max: f32, wanted: RunPhase) -> f32 {
        let mut steps = 0;
        let reached = sim.run_until(max, |sim| {
            steps += 1;
            phase(sim) == wanted
        });
        assert!(reached, "never reached {wanted:?}");
        (steps - 1) as f32 / crate::core::sim::STEPS_PER_SEC
    }

    fn clear_round(sim: &mut Sim) {
        sim.run_until(60.0, |sim| !enemies(sim).is_empty());
        sim.run_until(60.0, |sim| {
            if sim.resource::<WaveSchedule>().pending_units() == 0 {
                kill_enemies(sim);
            }
            phase(sim) != RunPhase::Siege
        });
    }

    #[test]
    fn blank_sandbox_never_starts_rounds() {
        let mut sim = Sim::new();
        sim.run_secs(2.0);
        assert_eq!(phase(&sim), RunPhase::Sandbox);
    }

    #[test]
    fn new_run_starts_in_preparation_of_round_one() {
        let mut sim = Sim::new_run();
        sim.step();
        assert_eq!(phase(&sim), RunPhase::Preparation);
        assert_eq!(round(&sim).round, 1);
        assert!(sim.resource::<WaveSchedule>().plan.is_some());
    }

    #[test]
    fn siege_starts_when_the_clock_runs_out_after_120_then_75_seconds() {
        let mut sim = rounds_sim();
        assert_eq!(phase(&sim), RunPhase::Preparation);
        let first = secs_until(&mut sim, 130.0, RunPhase::Siege);
        assert!(
            (first - 120.0).abs() < 0.1,
            "first preparation took {first}"
        );
        clear_round(&mut sim);
        secs_until(&mut sim, 5.0, RunPhase::Preparation);
        assert_eq!(round(&sim).round, 2);
        let second = secs_until(&mut sim, 85.0, RunPhase::Siege);
        assert!(
            (second - 75.0).abs() < 0.1,
            "second preparation took {second}"
        );
    }

    #[test]
    fn start_now_begins_the_siege_and_pays_for_time_left() {
        let mut sim = rounds_sim();
        sim.run_secs(60.0);
        let left = round(&sim).preparation_left;
        let before = gold(&sim);
        sim.world_mut().write_message(StartSiegeNow);
        sim.step();
        sim.step();
        assert_eq!(phase(&sim), RunPhase::Siege);
        let expected = early_start_bonus(left, &sim.resource::<Balance>().rounds);
        assert_eq!(expected, 30);
        assert_eq!(gold(&sim), before + expected);
    }

    #[test]
    fn wave_enemies_come_ashore_at_the_spawn_points() {
        let mut sim = rounds_sim();
        sim.world_mut().write_message(StartSiegeNow);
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
    fn later_groups_enter_after_their_delay() {
        let mut sim = rounds_sim_with(|b| b.waves.units_per_group = 1);
        sim.world_mut().write_message(StartSiegeNow);
        sim.run_until(1.0, |sim| !enemies(sim).is_empty());
        assert_eq!(enemies(&mut sim).len(), 1);
        let interval = sim.resource::<Balance>().waves.group_interval_secs;
        sim.run_secs(interval + 0.1);
        assert_eq!(enemies(&mut sim).len(), 2);
    }

    #[test]
    fn elite_enemies_get_more_health() {
        let mut sim = rounds_sim();
        let mut commands = sim.world_mut().commands();
        let group = WaveGroup {
            spawn_point: 0,
            units: vec![EnemySpec::elite(UnitKind::Warrior)],
        };
        let balance = Balance::default();
        let spawned = spawn_wave_group(
            &mut commands,
            &Grid::default(),
            &balance,
            Faction::Black,
            1,
            &group,
        );
        sim.world_mut().flush();
        sim.step();
        let health = sim.get::<Health>(spawned.enemies[0].0);
        assert_eq!(health.max, balance.warrior_combat.max_health * 4.0);
        assert_eq!(health.current, health.max);
    }

    #[test]
    fn cleared_siege_leads_to_next_preparation_with_income_and_healing() {
        let mut sim = rounds_sim_with(|b| b.starting_stock.meat = 1);
        let warrior = sim.spawn_player(UnitKind::Warrior, IVec2::new(10, 4));
        let hungry = sim.spawn_player(UnitKind::Warrior, IVec2::new(10, 2));
        sim.world_mut().write_message(StartSiegeNow);
        sim.step();
        clear_round(&mut sim);
        sim.edit::<Health>(warrior, |h| h.current = 10.0);
        sim.edit::<Health>(hungry, |h| h.current = 10.0);
        let before = gold(&sim);
        secs_until(&mut sim, 5.0, RunPhase::Preparation);
        sim.step();
        assert_eq!(round(&sim).round, 2);
        assert_eq!(gold(&sim), before + 40);
        let healed = sim.get::<Health>(warrior);
        assert_eq!(healed.current, healed.max);
        assert_eq!(sim.get::<Health>(hungry).current, 10.0);
        assert!((round(&sim).preparation_left - 75.0).abs() < 0.1);
    }

    #[test]
    fn losing_a_quarter_of_the_castle_makes_enemies_flee_and_ends_the_siege() {
        let mut sim = rounds_sim();
        sim.world_mut().write_message(StartSiegeNow);
        sim.run_until(1.0, |sim| !enemies(sim).is_empty());
        let wave = enemies(&mut sim);
        let castle = castle(&mut sim);
        sim.edit::<Health>(castle, |h| h.current = h.max * 0.7);
        sim.step();
        assert!(wave.iter().all(|e| sim.has::<Fleeing>(*e)));
        sim.run_until(5.0, |sim| phase(sim) == RunPhase::Preparation);
        assert_eq!(round(&sim).round, 2);
        let gone = sim.run_until(20.0, |sim| wave.iter().all(|e| !sim.is_alive(*e)));
        assert!(gone);
        let health = sim.get::<Health>(castle);
        assert!((health.current - health.max * 0.7).abs() < 1.0);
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
        sim.world_mut().write_message(StartSiegeNow);
        sim.step();
        clear_round(&mut sim);
        sim.step();
        assert_eq!(phase(&sim), RunPhase::Victory);
    }

    #[test]
    fn manual_round_end_step_waits_for_completion() {
        let mut sim = rounds_sim();
        sim.world_mut()
            .resource_mut::<ManualRoundEndSteps>()
            .claim(RoundEndStep::Summary);
        sim.world_mut().write_message(StartSiegeNow);
        sim.step();
        clear_round(&mut sim);
        sim.run_secs(1.0);
        assert_eq!(phase(&sim), RunPhase::RoundEnd);
        assert_eq!(
            *sim.world().resource::<State<RoundEndStep>>().get(),
            RoundEndStep::Summary
        );
        sim.world_mut()
            .write_message(CompleteRoundEndStep(RoundEndStep::Summary));
        secs_until(&mut sim, 1.0, RunPhase::Preparation);
    }

    #[test]
    fn paused_game_ignores_orders_and_stops_the_clock() {
        let mut sim = rounds_sim();
        let warrior = sim.spawn_player(UnitKind::Warrior, IVec2::new(10, 4));
        let start = sim.pos(warrior);
        sim.set_paused(true);
        let left = round(&sim).preparation_left;
        sim.order(&[warrior], OrderKind::Move(start + Vec2::new(300.0, 0.0)));
        sim.world_mut().write_message(StartSiegeNow);
        sim.run_secs(2.0);
        assert_eq!(sim.pos(warrior), start);
        assert_eq!(round(&sim).preparation_left, left);
        sim.set_paused(false);
        sim.run_secs(2.0);
        assert_eq!(sim.pos(warrior), start);
        assert_eq!(phase(&sim), RunPhase::Preparation);
        assert!(round(&sim).preparation_left < left);
    }

    fn spawn_group(
        sim: &mut Sim,
        faction: Faction,
        round: u32,
        units: Vec<EnemySpec>,
    ) -> Vec<Entity> {
        let balance = sim.resource::<Balance>();
        let group = WaveGroup {
            spawn_point: 0,
            units,
        };
        let mut commands = sim.world_mut().commands();
        let spawned = spawn_wave_group(
            &mut commands,
            &Grid::default(),
            &balance,
            faction,
            round,
            &group,
        );
        sim.world_mut().flush();
        sim.step();
        spawned.enemies.into_iter().map(|(e, _)| e).collect()
    }

    #[test]
    fn wave_enters_in_spaced_groups_and_respects_the_alive_cap() {
        let mut sim = rounds_sim_with(|b| {
            b.waves.units_per_group = 2;
            b.waves.group_interval_secs = 2.0;
            b.waves.max_alive_enemies = 3;
        });
        sim.world_mut().resource_mut::<RoundState>().round = 4;
        sim.world_mut().write_message(StartSiegeNow);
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
        let spawned = spawn_group(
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
        let enemy = spawn_group(sim, Faction::Red, 1, vec![spec])[0];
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
            IVec2::new(16, 4),
        );
        let elite = first_hit(
            &mut sim,
            EnemySpec::elite(UnitKind::Warrior),
            IVec2::new(16, 14),
        );
        let base = sim.resource::<Balance>().warrior_combat.damage;
        assert!((regular - base).abs() < 1e-3, "regular hit {regular}");
        assert!((elite - base * 2.0).abs() < 1e-3, "elite hit {elite}");
    }

    fn boss_round_sim(edit: impl FnOnce(&mut Balance)) -> Sim {
        let mut sim = Sim::with_balance(|b| {
            b.waves.group_interval_secs = 0.1;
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
        sim.world_mut().write_message(StartSiegeNow);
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
        assert!(sim.has::<Wrecker>(boss));

        let balance = sim.resource::<Balance>().waves;
        let escort_points: f32 = wave
            .iter()
            .filter(|(_, enemy)| !enemy.spec.boss)
            .map(|(_, enemy)| crate::rounds::waves::enemy_points(enemy.spec, &balance))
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
    fn killing_the_boss_wins_at_once_without_upkeep_or_card() {
        let mut sim = boss_round_sim(|b| b.starting_stock.meat = 50);
        sim.spawn_player(UnitKind::Warrior, IVec2::new(2, 2));
        sim.spawn_player(UnitKind::Warrior, IVec2::new(2, 4));
        sim.world_mut().write_message(StartSiegeNow);
        let arrived = sim.run_until(5.0, |sim| the_boss(sim).is_some());
        assert!(arrived);
        sim.run_secs(0.5);
        let boss = the_boss(&mut sim).unwrap();
        let meat = sim.resource::<Stockpile>().meat;
        sim.edit::<Health>(boss, |h| h.current = 0.0);
        let mut phases = Vec::new();
        sim.run_until(1.0, |sim| {
            phases.push(phase(sim));
            phase(sim) == RunPhase::Victory
        });
        assert_eq!(phase(&sim), RunPhase::Victory);
        assert!(!phases.contains(&RunPhase::RoundEnd));
        assert!(!enemies(&mut sim).is_empty(), "escort still on the field");
        sim.run_secs(2.0);
        assert_eq!(phase(&sim), RunPhase::Victory);
        assert_eq!(sim.resource::<Stockpile>().meat, meat);
        assert!(
            sim.resource::<crate::cards::offer::CardOffer>()
                .cards
                .is_empty()
        );
    }
}
