use std::collections::BTreeMap;

use bevy::prelude::*;

use crate::board::{Board, Construction, Lot};
use crate::economy::bounty::{KillGoldEarned, RoundGold};
use crate::game::GameSet;
use crate::rounds::battle_report::{BattleReport, report_lines};
use crate::rounds::{PauseState, RunPhase, begin_spoils, run_active};
use crate::units::Team;
use crate::units::combat::UnitDied;

pub struct RunStatsPlugin;

impl Plugin for RunStatsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RunStats>()
            .init_resource::<RunDamage>()
            .add_systems(
                FixedUpdate,
                (count_kills, count_kill_gold, track_highest_level).after(GameSet::Cleanup),
            )
            .add_systems(
                OnEnter(RunPhase::Spoils),
                (count_spoils_gold.after(begin_spoils), tally_battle_damage),
            )
            .add_systems(OnEnter(RunPhase::Victory), tally_battle_damage)
            .add_systems(OnEnter(RunPhase::Defeat), tally_battle_damage)
            .add_systems(
                FixedUpdate,
                count_play_time
                    .run_if(run_active)
                    .run_if(in_state(PauseState::Running)),
            );
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TopDamage {
    pub construction: Construction,
    pub damage: f32,
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct RunStats {
    pub enemies_killed: u32,
    pub gold_earned: u32,
    pub highest_level: u8,
    pub top_damage: Option<TopDamage>,
    pub play_secs: f32,
}

#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct RunDamage {
    by_lot: BTreeMap<Lot, TopDamage>,
}

impl RunDamage {
    pub fn add(&mut self, lot: Lot, construction: Construction, damage: f32) {
        let entry = self.by_lot.entry(lot).or_insert(TopDamage {
            construction,
            damage: 0.0,
        });
        entry.construction = construction;
        entry.damage += damage;
    }

    pub fn top(&self) -> Option<TopDamage> {
        self.by_lot
            .values()
            .filter(|tally| tally.damage > 0.0)
            .copied()
            .max_by(|a, b| a.damage.total_cmp(&b.damage))
    }
}

pub fn highest_level(board: &Board) -> u8 {
    board
        .constructions()
        .map(|(_, construction)| construction.level)
        .max()
        .unwrap_or(0)
}

pub fn spoils_gold(gold: &RoundGold) -> u32 {
    gold.total() - gold.from_kills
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

fn count_kills(mut deaths: MessageReader<UnitDied>, mut stats: ResMut<RunStats>) {
    let kills = deaths.read().filter(|d| d.team == Team::Enemy).count() as u32;
    if kills > 0 {
        stats.enemies_killed += kills;
    }
}

fn count_kill_gold(mut earned: MessageReader<KillGoldEarned>, mut stats: ResMut<RunStats>) {
    let gold = earned.read().map(|e| e.amount).sum::<u32>();
    if gold > 0 {
        stats.gold_earned += gold;
    }
}

fn count_spoils_gold(gold: Res<RoundGold>, mut stats: ResMut<RunStats>) {
    stats.gold_earned += spoils_gold(&gold);
}

fn track_highest_level(board: Res<Board>, mut stats: ResMut<RunStats>) {
    if !board.is_changed() {
        return;
    }
    let level = highest_level(&board);
    if level > stats.highest_level {
        stats.highest_level = level;
    }
}

fn tally_battle_damage(
    board: Res<Board>,
    report: Res<BattleReport>,
    mut damage: ResMut<RunDamage>,
    mut stats: ResMut<RunStats>,
) {
    for line in report_lines(&board, &report) {
        damage.add(line.lot, line.construction, line.tally.damage);
    }
    stats.top_damage = damage.top();
}

fn count_play_time(time: Res<Time>, mut stats: ResMut<RunStats>) {
    stats.play_secs += time.delta_secs();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::ConstructionKind;
    use crate::core::sim::Sim;
    use crate::units::UnitKind;
    use crate::units::combat::Health;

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

    #[test]
    fn run_damage_adds_up_across_battles_and_names_the_best_building() {
        let mut damage = RunDamage::default();
        let barracks = Construction::new(ConstructionKind::Barracks);
        let tower = Construction::new(ConstructionKind::Tower);
        damage.add(Lot::new(0, 0), barracks, 120.0);
        damage.add(Lot::new(1, 0), tower, 200.0);
        damage.add(
            Lot::new(0, 0),
            Construction::at_level(ConstructionKind::Barracks, 2),
            150.0,
        );
        let top = damage.top().unwrap();
        assert_eq!(top.construction.level, 2);
        assert_eq!(top.damage, 270.0);
        assert_eq!(RunDamage::default().top(), None);
    }

    #[test]
    fn highest_level_reads_the_board() {
        let mut board = Board::starting();
        assert_eq!(highest_level(&board), 1);
        board.place(
            Lot::new(0, 0),
            Construction::at_level(ConstructionKind::Tower, 3),
        );
        assert_eq!(highest_level(&board), 3);
    }

    #[test]
    fn spoils_gold_leaves_out_kill_gold_already_counted() {
        let gold = RoundGold {
            income: 40,
            market: 5,
            from_kills: 14,
            interest: 3,
            reward: 10,
        };
        assert_eq!(spoils_gold(&gold), 58);
    }

    fn stats(sim: &Sim) -> RunStats {
        sim.resource::<RunStats>()
    }

    #[test]
    fn only_enemy_deaths_count_as_kills() {
        let mut sim = Sim::new();
        let enemy = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(20, 10));
        let ally = sim.spawn_player(UnitKind::Warrior, IVec2::new(5, 10));
        sim.edit::<Health>(enemy, |h| h.current = 0.0);
        sim.edit::<Health>(ally, |h| h.current = 0.0);
        sim.run_secs(0.1);
        assert_eq!(stats(&sim).enemies_killed, 1);
    }

    #[test]
    fn a_full_round_counts_gold_and_damage() {
        let mut sim = Sim::new_run();
        sim.step();
        sim.world_mut().write_message(crate::rounds::StartBattle);
        let reached_spoils = sim.run_until(240.0, |sim| {
            *sim.world().resource::<State<RunPhase>>().get() == RunPhase::Spoils
        });
        assert!(reached_spoils);
        let stats = stats(&sim);
        assert_eq!(stats.gold_earned, sim.resource::<RoundGold>().total());
        assert!(stats.top_damage.is_some_and(|top| top.damage > 0.0));
        assert_eq!(stats.highest_level, 1);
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
            RunPhase::Planning
        );
    }
}
