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
    use crate::board::influence::UpgradeKind;
    use crate::board::{Board, Lot};
    use crate::buildings::{Building, BuildingKind};
    use crate::cards::decree_choice::ChooseDecree;
    use crate::cards::decrees::{Decree, Decrees};
    use crate::core::sim::Sim;
    use crate::economy::bounty::RoundGold;
    use crate::meta::lineage::Lineage;
    use crate::meta::profile::Profile;
    use crate::meta::tribute::{ChooseRelic, Tribute};
    use crate::rounds::enemy_choice::{ChooseFaction, EnemyChoice};
    use crate::rounds::restart::RestartRun;
    use crate::rounds::trait_choice::ChooseTrait;
    use crate::rounds::waves::{WaveKind, WavePlan};
    use crate::rounds::{LeaveSpoils, RoundState, StartBattle, WaveEnemy, WaveSchedule};
    use crate::units::Faction;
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
            .find(|(_, enemy)| enemy.spec.is_boss())
            .expect("Onda sem Chefe");
        sim.edit::<Health>(boss, |health| health.current = 0.0);
        sim.step();
    }

    #[test]
    fn the_wave_of_the_first_boss_counts_even_if_the_player_lingers_at_the_victory() {
        let mut sim = planning_at(15);
        let lot = Lot::new(0, 0);
        let mut board = Board::starting();
        board.place_upgrade(lot, UpgradeKind::Granary);
        sim.world_mut().insert_resource(board);
        sim.world_mut()
            .insert_resource(Decrees::with(&[Decree::WarChronicle]));
        kill_the_boss(&mut sim);
        assert!(sim.run_until(10.0, |sim| phase(sim) == RunPhase::Victory));
        sim.run_secs(3.0);
        send(&mut sim, KeepReigning);
        assert_eq!(phase(&sim), RunPhase::Spoils);
        let stored = sim
            .resource::<Board>()
            .placed_upgrade(lot)
            .map(|placed| placed.growth);
        assert_eq!(stored, Some(1));
        assert_eq!(sim.resource::<Decrees>().growth(Decree::WarChronicle), 1);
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
        assert!(profile.unlocked_lineages.contains(&Lineage::Coin));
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
        assert_eq!(profile.house_wins.of(Lineage::Iron), 1);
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

    fn facing_the_boss_at(round: u32) -> Sim {
        let mut sim = planning_at(round);
        let castle = castle(&mut sim);
        sim.edit::<Health>(castle, |health| *health = Health::full(1e6));
        *sim.world_mut().resource_mut::<Board>() = Board::new(UVec2::splat(3));
        sim
    }

    fn boss(sim: &mut Sim) -> Option<Entity> {
        enemies(sim)
            .into_iter()
            .find(|(_, enemy)| enemy.spec.is_boss())
            .map(|(entity, _)| entity)
    }

    fn lose_the_troops_to_a_boss_left_with(sim: &mut Sim, health: f32) {
        let troop = sim.hold_the_line();
        send(sim, StartBattle);
        assert!(sim.run_until(5.0, |sim| boss(sim).is_some()));
        sim.step();
        let boss = boss(sim).unwrap();
        sim.edit::<Health>(boss, |left| left.current = health);
        sim.edit::<Health>(troop, |left| left.current = 0.0);
        assert!(sim.run_until(1.0, |sim| phase(sim) == RunPhase::Spoils));
    }

    fn leave_the_spoils(sim: &mut Sim) {
        assert!(
            sim.resource::<EnemyChoice>().options.is_empty(),
            "a revanche não tem escolha"
        );
        sim.world_mut().write_message(LeaveSpoils);
        assert!(sim.run_until(1.0, |sim| phase(sim) == RunPhase::Planning));
    }

    fn planned(sim: &Sim) -> WavePlan {
        sim.resource::<WaveSchedule>().plan.unwrap()
    }

    #[test]
    fn a_wounded_boss_returns_with_the_health_it_had_left() {
        let mut sim = facing_the_boss_at(15);
        lose_the_troops_to_a_boss_left_with(&mut sim, 321.5);
        let first = sim.resource::<BossHistory>().survivor.unwrap();
        assert_eq!(first.current, 321.5);
        assert!(first.max > 1000.0);

        leave_the_spoils(&mut sim);
        let plan = planned(&sim);
        assert_eq!(plan.calendar.round, 16);
        assert_eq!(plan.calendar.kind, WaveKind::Rematch);
        assert_eq!(plan.faction, Faction::Black);
        assert!(plan.unit_count() > 1);

        sim.hold_the_line();
        send(&mut sim, StartBattle);
        assert!(sim.run_until(5.0, |sim| boss(sim).is_some()));
        sim.step();
        let boss = boss(&mut sim).unwrap();
        assert_eq!(sim.get::<Health>(boss), first);
    }

    #[test]
    fn the_wounds_add_up_over_the_rematches() {
        let mut sim = facing_the_boss_at(15);
        for (round, left) in [(15, 900.0), (16, 500.0), (17, 80.0)] {
            assert_eq!(sim.resource::<RoundState>().round, round);
            lose_the_troops_to_a_boss_left_with(&mut sim, left);
            assert_eq!(
                sim.resource::<BossHistory>().survivor.unwrap().current,
                left
            );
            leave_the_spoils(&mut sim);
        }
    }

    #[test]
    fn beating_the_escort_does_not_win_while_the_boss_stands() {
        let mut sim = facing_the_boss_at(15);
        lose_the_troops_to_a_boss_left_with(&mut sim, 400.0);
        leave_the_spoils(&mut sim);
        sim.hold_the_line();
        send(&mut sim, StartBattle);
        assert!(sim.run_until(5.0, |sim| boss(sim).is_some()));
        for (enemy, wave) in enemies(&mut sim) {
            if !wave.spec.is_boss() {
                sim.edit::<Health>(enemy, |health| health.current = 0.0);
            }
        }
        sim.run_secs(1.0);
        assert_eq!(enemies(&mut sim).len(), 1);
        assert_eq!(phase(&sim), RunPhase::Battle);
        assert_eq!(sim.resource::<Profile>().victories, 0);
    }

    #[test]
    fn a_boss_alive_on_round_twenty_has_no_company_and_the_next_waits_its_turn() {
        let mut sim = facing_the_boss_at(19);
        sim.world_mut().resource_mut::<BossHistory>().survivor = Some(Health {
            current: 400.0,
            max: 5000.0,
        });
        plan_round(&mut sim, 19);
        lose_the_troops_to_a_boss_left_with(&mut sim, 300.0);
        leave_the_spoils(&mut sim);
        let plan = planned(&sim);
        assert_eq!(plan.calendar.round, 20);
        assert_eq!(plan.units().filter(|spec| spec.is_boss()).count(), 1);

        sim.hold_the_line();
        kill_the_boss(&mut sim);
        assert!(sim.run_until(3.0, |sim| phase(sim) == RunPhase::Victory));
        assert_eq!(sim.resource::<Profile>().victories, 1);
        assert_eq!(sim.resource::<BossHistory>().survivor, None);
        send(&mut sim, KeepReigning);
        let options = sim.resource::<EnemyChoice>().options;
        assert_eq!(options.len(), 3);
        for option in options {
            assert_eq!(option.calendar.kind, WaveKind::Breather);
            assert_eq!(option.calendar.boss_due, 25);
        }
    }

    #[test]
    fn a_boss_that_survives_the_troops_returns_and_the_victory_waits_for_its_fall() {
        let mut sim = facing_the_boss_at(15);
        send(&mut sim, StartBattle);
        assert!(sim.run_until(5.0, |sim| phase(sim) == RunPhase::Spoils));
        assert!(sim.resource::<BossHistory>().survivor.is_some());
        sim.world_mut().write_message(LeaveSpoils);
        assert!(sim.run_until(1.0, |sim| phase(sim) == RunPhase::Planning));
        assert_eq!(sim.resource::<Profile>().victories, 0);
        sim.hold_the_line();
        kill_the_boss(&mut sim);
        assert!(sim.run_until(3.0, |sim| phase(sim) == RunPhase::Victory));
        assert_eq!(sim.resource::<RoundState>().round, 16);
        assert_eq!(sim.resource::<Profile>().victories, 1);
    }
}
