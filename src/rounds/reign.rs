use bevy::ecs::message::Messages;
use bevy::prelude::*;

use crate::rounds::calendar::BossHistory;
use crate::rounds::speed::FinalBlow;
use crate::rounds::{PauseState, RunPhase};

pub struct ReignPlugin;

impl Plugin for ReignPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<VictoryWon>()
            .add_message::<KeepReigning>()
            .add_message::<EndReign>()
            .add_systems(
                PreUpdate,
                (
                    keep_reigning.run_if(on_message::<KeepReigning>),
                    end_reign.run_if(on_message::<EndReign>),
                )
                    .chain(),
            );
    }
}

#[derive(Message, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VictoryWon;

#[derive(Message, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeepReigning;

#[derive(Message, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EndReign;

pub fn can_end_reign(phase: RunPhase, bosses: &BossHistory) -> bool {
    let run_goes_on = matches!(
        phase,
        RunPhase::Planning | RunPhase::Battle | RunPhase::Spoils | RunPhase::Victory
    );
    run_goes_on && bosses.won()
}

fn keep_reigning(
    phase: Res<State<RunPhase>>,
    mut requests: ResMut<Messages<KeepReigning>>,
    mut next: ResMut<NextState<RunPhase>>,
) {
    requests.clear();
    if *phase.get() == RunPhase::Victory {
        next.set(RunPhase::Spoils);
    }
}

fn end_reign(
    mut commands: Commands,
    phase: Res<State<RunPhase>>,
    bosses: Res<BossHistory>,
    mut requests: ResMut<Messages<EndReign>>,
    mut pause: ResMut<NextState<PauseState>>,
    mut next: ResMut<NextState<RunPhase>>,
) {
    requests.clear();
    if can_end_reign(*phase.get(), &bosses) {
        commands.remove_resource::<FinalBlow>();
        pause.set(PauseState::Running);
        next.set(RunPhase::Retired);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::buildings::{Building, BuildingKind};
    use crate::cards::decree_choice::ChooseDecree;
    use crate::core::sim::Sim;
    use crate::economy::bounty::RoundGold;
    use crate::meta::profile::Profile;
    use crate::meta::tribute::{ChooseRelic, Tribute};
    use crate::rounds::enemy_choice::{ChooseFaction, EnemyChoice};
    use crate::rounds::restart::RestartRun;
    use crate::rounds::trait_choice::ChooseTrait;
    use crate::rounds::waves::WaveKind;
    use crate::rounds::{RoundState, StartBattle, WaveEnemy, WaveSchedule};
    use crate::units::combat::Health;

    fn phase(sim: &Sim) -> RunPhase {
        *sim.world().resource::<State<RunPhase>>().get()
    }

    fn send<M: Message>(sim: &mut Sim, message: M) {
        sim.world_mut().write_message(message);
        sim.step();
        sim.step();
    }

    fn enemies(sim: &mut Sim) -> Vec<(Entity, WaveEnemy)> {
        sim.world_mut()
            .query::<(Entity, &WaveEnemy)>()
            .iter(sim.world())
            .map(|(entity, enemy)| (entity, *enemy))
            .collect()
    }

    fn kill_the_boss(sim: &mut Sim) {
        send(sim, StartBattle);
        assert_eq!(phase(sim), RunPhase::Battle);
        assert!(sim.run_until(5.0, |sim| !enemies(sim).is_empty()));
        let (boss, _) = enemies(sim)
            .into_iter()
            .find(|(_, enemy)| enemy.spec.boss)
            .expect("Onda sem Chefe");
        sim.edit::<Health>(boss, |health| health.current = 0.0);
        sim.step();
    }

    fn planning_at(round: u32) -> Sim {
        let mut sim = Sim::new_run();
        sim.step();
        plan_round(&mut sim, round);
        sim
    }

    fn plan_round(sim: &mut Sim, round: u32) {
        sim.world_mut().resource_mut::<RoundState>().round = round;
        sim.start_rounds();
        sim.step();
    }

    fn at_the_victory_screen() -> Sim {
        let mut sim = planning_at(15);
        kill_the_boss(&mut sim);
        assert!(sim.run_until(3.0, |sim| phase(sim) == RunPhase::Victory));
        sim.step();
        sim
    }

    fn reigning() -> Sim {
        let mut sim = at_the_victory_screen();
        send(&mut sim, KeepReigning);
        send(&mut sim, ChooseFaction { option: 0 });
        assert!(sim.run_until(1.0, |sim| phase(sim) == RunPhase::Planning));
        send(&mut sim, ChooseTrait { option: 0 });
        send(&mut sim, ChooseDecree { option: 0 });
        sim
    }

    fn castle(sim: &mut Sim) -> Entity {
        sim.world_mut()
            .query::<(Entity, &Building)>()
            .iter(sim.world())
            .find(|(_, building)| building.kind == BuildingKind::Castle)
            .map(|(entity, _)| entity)
            .unwrap()
    }

    fn drop_the_castle(sim: &mut Sim) {
        let castle = castle(sim);
        sim.edit::<Health>(castle, |health| health.current = 0.0);
        sim.run_secs(0.1);
    }

    #[test]
    fn the_blow_on_the_boss_records_the_victory_before_the_player_chooses() {
        let mut sim = planning_at(15);
        kill_the_boss(&mut sim);
        assert_eq!(phase(&sim), RunPhase::Battle);
        let profile = sim.resource::<Profile>();
        assert_eq!((profile.victories, profile.runs_played), (1, 0));
        assert_eq!(profile.best_crest_won, Some(0));
        assert!(
            profile
                .unlocked_lineages
                .contains(&crate::meta::lineage::Lineage::Coin)
        );
        sim.run_until(3.0, |sim| phase(sim) == RunPhase::Victory);
        sim.run_secs(1.0);
        assert_eq!(phase(&sim), RunPhase::Victory);
        assert_eq!(sim.resource::<Profile>().victories, 1);
        assert_eq!(sim.resource::<Tribute>(), Tribute::default());
    }

    #[test]
    fn ending_at_the_victory_screen_pays_the_tribute_and_returns_to_the_council() {
        let mut sim = at_the_victory_screen();
        send(&mut sim, EndReign);
        assert_eq!(phase(&sim), RunPhase::Retired);
        let profile = sim.resource::<Profile>();
        assert_eq!((profile.victories, profile.runs_played), (1, 1));
        assert_eq!(profile.best_round, 15);
        assert_eq!(sim.resource::<RoundState>().survived, 15);
        let relic = sim.resource::<Tribute>().offer[0];
        send(&mut sim, ChooseRelic(relic));
        assert!(sim.resource::<Profile>().owns(relic));
        send(&mut sim, RestartRun);
        assert_eq!(phase(&sim), RunPhase::Council);
    }

    #[test]
    fn keeping_the_reign_pays_the_boss_day_and_offers_the_factions_of_round_sixteen() {
        let mut sim = at_the_victory_screen();
        send(&mut sim, KeepReigning);
        assert_eq!(phase(&sim), RunPhase::Spoils);
        assert!(sim.resource::<RoundGold>().income > 0);
        let options = sim.resource::<EnemyChoice>().options;
        assert_eq!(options.len(), 3);
        for option in &options {
            assert_eq!(option.calendar.round, 16);
            assert_eq!(option.calendar.kind, WaveKind::Breather);
        }
        send(&mut sim, ChooseFaction { option: 1 });
        assert!(sim.run_until(1.0, |sim| phase(sim) == RunPhase::Planning));
        assert_eq!(sim.resource::<RoundState>().round, 16);
        assert!(enemies(&mut sim).is_empty());
        let plan = sim.resource::<WaveSchedule>().plan.unwrap();
        assert_eq!(plan.faction, options[1].faction);
    }

    #[test]
    fn falling_in_the_reign_keeps_the_victory_and_counts_a_single_run() {
        let mut sim = reigning();
        plan_round(&mut sim, 18);
        drop_the_castle(&mut sim);
        assert_eq!(phase(&sim), RunPhase::Defeat);
        let profile = sim.resource::<Profile>();
        assert_eq!((profile.victories, profile.runs_played), (1, 1));
        assert_eq!(profile.best_round, 18);
        assert!(sim.resource::<BossHistory>().won());
        assert!(sim.resource::<Tribute>().pending());
    }

    #[test]
    fn the_pause_ends_the_reign_with_the_tribute() {
        let mut sim = reigning();
        sim.set_paused(true);
        send(&mut sim, EndReign);
        assert_eq!(phase(&sim), RunPhase::Retired);
        assert_eq!(
            *sim.world().resource::<State<PauseState>>().get(),
            PauseState::Running
        );
        assert!(sim.resource::<Tribute>().pending());
        let profile = sim.resource::<Profile>();
        assert_eq!((profile.victories, profile.runs_played), (1, 1));
        assert_eq!(profile.best_round, 16);
        assert_eq!(sim.resource::<RoundState>().survived, 15);
    }

    #[test]
    fn before_the_victory_the_reign_cannot_be_ended_or_continued() {
        let mut sim = planning_at(7);
        sim.set_paused(true);
        send(&mut sim, EndReign);
        send(&mut sim, KeepReigning);
        assert_eq!(phase(&sim), RunPhase::Planning);
        assert_eq!(sim.resource::<Profile>().runs_played, 0);
    }

    #[test]
    fn the_second_boss_falls_in_slow_motion_and_goes_straight_to_the_spoils() {
        let mut sim = reigning();
        plan_round(&mut sim, 20);
        kill_the_boss(&mut sim);
        sim.step();
        assert!(sim.world().resource::<Time<Virtual>>().relative_speed() < 1.0);
        let mut seen = Vec::new();
        sim.run_until(3.0, |sim| {
            seen.push(phase(sim));
            phase(sim) == RunPhase::Spoils
        });
        assert_eq!(phase(&sim), RunPhase::Spoils);
        assert!(!seen.contains(&RunPhase::Victory));
        assert_eq!(sim.resource::<Profile>().victories, 1);
        assert_eq!(sim.resource::<BossHistory>().last_fall, Some(20));
    }

    #[test]
    fn the_castle_does_not_fall_during_the_final_blow() {
        let mut sim = planning_at(15);
        kill_the_boss(&mut sim);
        let castle = castle(&mut sim);
        sim.edit::<Health>(castle, |health| health.current = -5.0);
        sim.run_until(3.0, |sim| phase(sim) != RunPhase::Battle);
        assert_eq!(phase(&sim), RunPhase::Victory);
        assert!(!sim.get::<Health>(castle).is_dead());
    }

    #[test]
    fn a_boss_that_survives_the_troops_returns_and_the_victory_waits_for_its_fall() {
        let mut sim = planning_at(15);
        let castle = castle(&mut sim);
        sim.edit::<Health>(castle, |health| *health = Health::full(1e6));
        *sim.world_mut().resource_mut::<crate::board::Board>() =
            crate::board::Board::new(UVec2::splat(3));
        send(&mut sim, StartBattle);
        assert!(sim.run_until(5.0, |sim| phase(sim) == RunPhase::Spoils));
        assert!(sim.resource::<BossHistory>().alive);
        sim.world_mut().write_message(crate::rounds::LeaveSpoils);
        assert!(sim.run_until(1.0, |sim| phase(sim) == RunPhase::Planning));
        assert_eq!(sim.resource::<Profile>().victories, 0);
        sim.hold_the_line();
        kill_the_boss(&mut sim);
        assert!(sim.run_until(3.0, |sim| phase(sim) == RunPhase::Victory));
        assert_eq!(sim.resource::<RoundState>().round, 16);
        assert_eq!(sim.resource::<Profile>().victories, 1);
    }
}
