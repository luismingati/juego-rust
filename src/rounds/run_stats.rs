use bevy::prelude::*;

use crate::cards::effects::CardPicked;
use crate::economy::bounty::KillGoldEarned;
use crate::game::GameSet;
use crate::rounds::{PauseState, run_active};
use crate::units::Team;
use crate::units::combat::UnitDied;

pub struct RunStatsPlugin;

impl Plugin for RunStatsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RunStats>()
            .add_systems(
                FixedUpdate,
                (count_deaths, count_kill_gold, count_cards).after(GameSet::Cleanup),
            )
            .add_systems(
                FixedUpdate,
                count_play_time
                    .run_if(run_active)
                    .run_if(in_state(PauseState::Running)),
            );
    }
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct RunStats {
    pub enemies_killed: u32,
    pub units_lost: u32,
    pub cards_chosen: u32,
    pub kill_gold: u32,
    pub play_secs: f32,
}

impl RunStats {
    pub fn record_death(&mut self, team: Team) {
        match team {
            Team::Enemy => self.enemies_killed += 1,
            Team::Player => self.units_lost += 1,
        }
    }
}

pub fn rounds_survived(round: u32, victory: bool) -> u32 {
    if victory {
        round
    } else {
        round.saturating_sub(1)
    }
}

pub fn format_play_time(secs: f32) -> String {
    let whole = secs.max(0.0).floor() as u32;
    let (hours, minutes, seconds) = (whole / 3600, whole / 60 % 60, whole % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

fn count_deaths(mut deaths: MessageReader<UnitDied>, mut stats: ResMut<RunStats>) {
    for death in deaths.read() {
        stats.record_death(death.team);
    }
}

fn count_kill_gold(mut earned: MessageReader<KillGoldEarned>, mut stats: ResMut<RunStats>) {
    stats.kill_gold += earned.read().map(|e| e.amount).sum::<u32>();
}

fn count_cards(mut picks: MessageReader<CardPicked>, mut stats: ResMut<RunStats>) {
    let count = picks.read().count();
    if count > 0 {
        stats.cards_chosen += count as u32;
    }
}

fn count_play_time(time: Res<Time>, mut stats: ResMut<RunStats>) {
    stats.play_secs += time.delta_secs();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::sim::Sim;
    use crate::rounds::RunPhase;
    use crate::units::UnitKind;
    use crate::units::combat::Health;

    #[test]
    fn deaths_split_between_kills_and_losses() {
        let mut stats = RunStats::default();
        stats.record_death(Team::Enemy);
        stats.record_death(Team::Enemy);
        stats.record_death(Team::Player);
        assert_eq!(stats.enemies_killed, 2);
        assert_eq!(stats.units_lost, 1);
    }

    #[test]
    fn rounds_survived_counts_the_final_round_only_on_victory() {
        assert_eq!(rounds_survived(15, true), 15);
        assert_eq!(rounds_survived(7, false), 6);
        assert_eq!(rounds_survived(1, false), 0);
    }

    #[test]
    fn play_time_shows_minutes_and_seconds() {
        assert_eq!(format_play_time(0.0), "0:00");
        assert_eq!(format_play_time(65.9), "1:05");
        assert_eq!(format_play_time(754.0), "12:34");
        assert_eq!(format_play_time(3725.0), "1:02:05");
    }

    fn stats(sim: &Sim) -> RunStats {
        sim.resource::<RunStats>()
    }

    #[test]
    fn deaths_are_counted_by_team() {
        let mut sim = Sim::new();
        let enemy = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(20, 10));
        let ally = sim.spawn_player(UnitKind::Warrior, IVec2::new(5, 10));
        sim.edit::<Health>(enemy, |h| h.current = 0.0);
        sim.edit::<Health>(ally, |h| h.current = 0.0);
        sim.run_secs(0.1);
        assert_eq!(stats(&sim).enemies_killed, 1);
        assert_eq!(stats(&sim).units_lost, 1);
    }

    #[test]
    fn play_time_runs_only_while_the_run_is_going() {
        let mut sim = Sim::new();
        sim.spawn_castle();
        sim.run_secs(1.0);
        assert_eq!(stats(&sim).play_secs, 0.0);
        sim.start_rounds();
        sim.run_secs(2.0);
        let played = stats(&sim).play_secs;
        assert!((played - 2.0).abs() < 0.1, "played {played}");
        sim.set_paused(true);
        let paused_at = stats(&sim).play_secs;
        sim.run_secs(1.0);
        assert_eq!(stats(&sim).play_secs, paused_at);
        assert_eq!(
            *sim.world().resource::<State<RunPhase>>().get(),
            RunPhase::Preparation
        );
    }
}
