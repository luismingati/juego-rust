use bevy::prelude::*;
use bevy::state::state::StateTransition;

use crate::buildings::destruction::announce_fallen_buildings;
use crate::buildings::{Building, BuildingKind};
use crate::core::balance::Balance;
use crate::game::GameSet;
use crate::rounds::calendar::BossHistory;
use crate::rounds::restart::RunSetup;
use crate::rounds::{BattleEnded, BattleOutcome, RoundState, RunPhase, WaveEnemy, detect_defeat};
use crate::units::combat::{CombatStep, Health};

pub struct SpeedPlugin;

impl Plugin for SpeedPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<BattleSpeed>()
            .add_message::<CycleBattleSpeed>()
            .add_systems(FixedFirst, apply_state_transitions)
            .add_systems(RunSetup, reset_time_scale)
            .add_systems(
                FixedUpdate,
                tick_final_blow
                    .in_set(GameSet::Cleanup)
                    .after(detect_defeat)
                    .run_if(resource_exists::<FinalBlow>),
            )
            .add_systems(
                FixedUpdate,
                shelter_castle
                    .in_set(GameSet::Combat)
                    .after(CombatStep::Apply)
                    .before(announce_fallen_buildings)
                    .run_if(resource_exists::<FinalBlow>),
            )
            .add_systems(PostUpdate, (cycle_battle_speed, apply_time_scale).chain());
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpeedBalance {
    pub final_blow_real_secs: f32,
    pub final_blow_time_scale: f32,
}

impl Default for SpeedBalance {
    fn default() -> Self {
        Self {
            final_blow_real_secs: 1.0,
            final_blow_time_scale: 0.25,
        }
    }
}

impl SpeedBalance {
    pub fn final_blow_game_secs(&self) -> f32 {
        self.final_blow_real_secs * self.final_blow_time_scale
    }
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BattleSpeed {
    #[default]
    Normal,
    Double,
    Quadruple,
}

impl BattleSpeed {
    pub fn next(self) -> Self {
        match self {
            Self::Normal => Self::Double,
            Self::Double => Self::Quadruple,
            Self::Quadruple => Self::Normal,
        }
    }

    pub fn factor(self) -> f32 {
        match self {
            Self::Normal => 1.0,
            Self::Double => 2.0,
            Self::Quadruple => 4.0,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Normal => "1×",
            Self::Double => "2×",
            Self::Quadruple => "4×",
        }
    }
}

#[derive(Message, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CycleBattleSpeed;

#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct FinalBlow {
    pub remaining: f32,
}

pub fn time_scale(
    phase: RunPhase,
    speed: BattleSpeed,
    final_blow: bool,
    balance: &SpeedBalance,
) -> f32 {
    if final_blow {
        balance.final_blow_time_scale
    } else if phase == RunPhase::Battle {
        speed.factor()
    } else {
        1.0
    }
}

fn apply_state_transitions(world: &mut World) {
    world.run_schedule(StateTransition);
}

fn reset_time_scale(mut commands: Commands, mut speed: ResMut<BattleSpeed>) {
    *speed = BattleSpeed::Normal;
    commands.remove_resource::<FinalBlow>();
}

fn cycle_battle_speed(
    mut requests: MessageReader<CycleBattleSpeed>,
    phase: Res<State<RunPhase>>,
    mut speed: ResMut<BattleSpeed>,
) {
    for CycleBattleSpeed in requests.read() {
        if *phase.get() == RunPhase::Battle {
            *speed = speed.next();
        }
    }
}

fn apply_time_scale(
    phase: Res<State<RunPhase>>,
    speed: Res<BattleSpeed>,
    final_blow: Option<Res<FinalBlow>>,
    balance: Res<Balance>,
    mut time: ResMut<Time<Virtual>>,
) {
    let wanted = time_scale(*phase.get(), *speed, final_blow.is_some(), &balance.speed);
    if time.relative_speed() != wanted {
        time.set_relative_speed(wanted);
    }
}

fn tick_final_blow(
    mut commands: Commands,
    time: Res<Time>,
    round: Res<RoundState>,
    bosses: Res<BossHistory>,
    escort: Query<Entity, With<WaveEnemy>>,
    mut final_blow: ResMut<FinalBlow>,
    mut ended: MessageWriter<BattleEnded>,
    mut next: ResMut<NextState<RunPhase>>,
) {
    final_blow.remaining -= time.delta_secs();
    if final_blow.remaining > 0.0 {
        return;
    }
    commands.remove_resource::<FinalBlow>();
    for enemy in &escort {
        commands.entity(enemy).try_despawn();
    }
    ended.write(BattleEnded {
        round: round.round,
        outcome: BattleOutcome::WaveDefeated,
        leak: 0.0,
    });
    next.set(phase_after_boss(round.round, &bosses));
}

pub fn phase_after_boss(round: u32, bosses: &BossHistory) -> RunPhase {
    if bosses.just_won(round) {
        RunPhase::Victory
    } else {
        RunPhase::Spoils
    }
}

fn shelter_castle(mut buildings: Query<(&Building, &mut Health)>) {
    for (building, mut health) in &mut buildings {
        if building.kind == BuildingKind::Castle && health.is_dead() {
            health.current = 1.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::rng::GameRng;
    use crate::core::sim::Sim;
    use crate::economy::Treasury;
    use crate::rounds::StartBattle;
    use crate::rounds::run_stats::RunStats;
    use bevy::ecs::message::Messages;

    fn phase(sim: &Sim) -> RunPhase {
        *sim.world().resource::<State<RunPhase>>().get()
    }

    fn send<M: Message>(sim: &mut Sim, message: M) {
        sim.world_mut().write_message(message);
        sim.step();
    }

    #[derive(Debug, PartialEq)]
    struct Outcome {
        phase: RunPhase,
        castle: f32,
        gold: u32,
        leak: f32,
        rng: u64,
        kills: u32,
        earned: u32,
        battles_ended: usize,
    }

    fn outcome(sim: &mut Sim, battles_ended: usize) -> Outcome {
        let castle = sim
            .world_mut()
            .query::<(&Building, &Health)>()
            .iter(sim.world())
            .find(|(building, _)| building.kind == BuildingKind::Castle)
            .map(|(_, health)| health.current)
            .unwrap();
        let stats = sim.resource::<RunStats>();
        Outcome {
            phase: phase(sim),
            castle,
            gold: sim.resource::<Treasury>().gold,
            leak: sim.resource::<RoundState>().last_leak,
            rng: sim.world_mut().resource_mut::<GameRng>().next_u64(),
            kills: stats.enemies_killed,
            earned: stats.gold_earned,
            battles_ended,
        }
    }

    fn play_battle_at(speed_presses: usize, lead_in: usize) -> (usize, Outcome) {
        let mut sim = Sim::new_run();
        sim.step();
        send(&mut sim, StartBattle);
        sim.step();
        assert_eq!(phase(&sim), RunPhase::Battle);
        for _ in 0..lead_in {
            sim.step();
        }
        for _ in 0..speed_presses {
            send(&mut sim, CycleBattleSpeed);
        }
        let mut ended = sim.world().resource::<Messages<BattleEnded>>().get_cursor();
        let mut battles_ended = 0;
        let mut frames = 0;
        while phase(&sim) == RunPhase::Battle {
            sim.step();
            frames += 1;
            battles_ended += ended
                .read(sim.world().resource::<Messages<BattleEnded>>())
                .count();
            assert!(frames < 64 * 600, "battle never ended");
        }
        sim.step();
        battles_ended += ended
            .read(sim.world().resource::<Messages<BattleEnded>>())
            .count();
        (frames, outcome(&mut sim, battles_ended))
    }

    #[test]
    fn speed_cycles_one_two_four() {
        let mut speed = BattleSpeed::Normal;
        let mut seen = Vec::new();
        for _ in 0..4 {
            seen.push(speed.factor());
            speed = speed.next();
        }
        assert_eq!(seen, vec![1.0, 2.0, 4.0, 1.0]);
        assert_eq!(BattleSpeed::Quadruple.label(), "4×");
    }

    #[test]
    fn only_the_battle_runs_faster_and_the_final_blow_wins() {
        let b = SpeedBalance::default();
        let fast = BattleSpeed::Quadruple;
        assert_eq!(time_scale(RunPhase::Battle, fast, false, &b), 4.0);
        assert_eq!(time_scale(RunPhase::Planning, fast, false, &b), 1.0);
        assert_eq!(time_scale(RunPhase::Spoils, fast, false, &b), 1.0);
        assert_eq!(time_scale(RunPhase::Battle, fast, true, &b), 0.25);
        assert_eq!(b.final_blow_game_secs(), 0.25);
    }

    #[test]
    fn quadruple_speed_ends_the_battle_four_times_sooner_with_the_same_result() {
        let (normal_frames, normal) = play_battle_at(0, 0);
        assert_eq!(normal.battles_ended, 1);
        for lead_in in 0..4 {
            for presses in 1..=2 {
                assert_eq!(
                    play_battle_at(presses, lead_in).1,
                    normal,
                    "{presses} {lead_in}"
                );
            }
        }
        let (fast_frames, fast) = play_battle_at(2, 0);
        assert_eq!(fast, normal);
        let ratio = normal_frames as f32 / (fast_frames + 2) as f32;
        assert!(
            (ratio - 4.0).abs() < 0.1,
            "{normal_frames} frames at 1×, {fast_frames} at 4×"
        );
    }

    #[test]
    fn planning_ignores_speed_and_the_chosen_speed_carries_to_the_next_battle() {
        let mut sim = Sim::new_run();
        sim.step();
        send(&mut sim, CycleBattleSpeed);
        assert_eq!(sim.resource::<BattleSpeed>(), BattleSpeed::Normal);
        send(&mut sim, StartBattle);
        sim.step();
        send(&mut sim, CycleBattleSpeed);
        assert_eq!(sim.resource::<BattleSpeed>(), BattleSpeed::Double);
        assert_eq!(
            sim.world().resource::<Time<Virtual>>().relative_speed(),
            2.0
        );
        while phase(&sim) == RunPhase::Battle {
            sim.step();
        }
        sim.run_until(30.0, |sim| phase(sim) == RunPhase::Spoils);
        send(
            &mut sim,
            crate::rounds::enemy_choice::ChooseFaction { option: 0 },
        );
        sim.run_until(30.0, |sim| phase(sim) == RunPhase::Planning);
        assert_eq!(phase(&sim), RunPhase::Planning);
        sim.step();
        assert_eq!(sim.resource::<BattleSpeed>(), BattleSpeed::Double);
        assert_eq!(
            sim.world().resource::<Time<Virtual>>().relative_speed(),
            1.0
        );
        send(&mut sim, StartBattle);
        sim.step();
        assert_eq!(phase(&sim), RunPhase::Battle);
        assert_eq!(
            sim.world().resource::<Time<Virtual>>().relative_speed(),
            2.0
        );
    }

    #[test]
    fn a_new_run_starts_back_at_normal_speed() {
        let mut sim = Sim::new_run();
        sim.step();
        send(&mut sim, StartBattle);
        sim.step();
        send(&mut sim, CycleBattleSpeed);
        assert_eq!(sim.resource::<BattleSpeed>(), BattleSpeed::Double);
        sim.app.world_mut().run_schedule(RunSetup);
        assert_eq!(sim.resource::<BattleSpeed>(), BattleSpeed::Normal);
    }
}
