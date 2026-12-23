use bevy::prelude::*;

use crate::core::rng::GameRng;
use crate::rounds::bosses::{Boss, draw_boss};
use crate::rounds::waves::{WaveBalance, WaveKind};
use crate::units::combat::Health;

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct BossHistory {
    pub current: Option<Boss>,
    pub previous: Option<Boss>,
    pub survivor: Option<Health>,
    pub first_fall: Option<u32>,
    pub last_fall: Option<u32>,
    pub last_fall_position: Option<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CalendarDay {
    pub round: u32,
    pub position: u32,
    pub postponed: u32,
}

impl From<u32> for CalendarDay {
    fn from(round: u32) -> Self {
        let round = round.max(1);
        Self {
            round,
            position: round,
            postponed: 0,
        }
    }
}

impl CalendarDay {
    pub fn round_of(&self, position: u32) -> u32 {
        if position > self.position {
            self.round + self.postponed + position - self.position
        } else {
            self.round.saturating_sub(self.position - position)
        }
    }
}

impl BossHistory {
    pub fn won(&self) -> bool {
        self.first_fall.is_some()
    }

    pub fn just_won(&self, round: u32) -> bool {
        self.first_fall == Some(round)
    }

    pub fn announce(
        &mut self,
        day: impl Into<CalendarDay>,
        balance: &WaveBalance,
        rng: &mut GameRng,
    ) {
        let position = day.into().position;
        let due = boss_position(position, self, balance);
        let notice = position..=position + balance.boss_notice_rounds;
        if self.current.is_none() && notice.contains(&due) {
            self.current = Some(draw_boss(self.previous, rng));
        }
    }

    pub fn just_fell(&self, round: u32) -> bool {
        self.last_fall == Some(round)
    }

    pub fn record_fall(&mut self, day: impl Into<CalendarDay>) {
        let CalendarDay {
            round, position, ..
        } = day.into();
        self.previous = self.current.take().or(self.previous);
        self.survivor = None;
        self.first_fall.get_or_insert(round);
        self.last_fall = Some(round);
        self.last_fall_position = Some(position);
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CalendarRound {
    pub round: u32,
    pub position: u32,
    pub kind: WaveKind,
    pub boss_due: u32,
    pub boss: Option<Boss>,
    pub survivor: Option<Health>,
}

pub fn calendar(
    day: impl Into<CalendarDay>,
    bosses: &BossHistory,
    balance: &WaveBalance,
) -> CalendarRound {
    let day = day.into();
    let position = day.position;
    let boss_position = boss_position(position, bosses, balance);
    let kind = if bosses.survivor.is_some() {
        WaveKind::Rematch
    } else if position == boss_position {
        WaveKind::Boss
    } else if is_breather(position, bosses, balance) {
        WaveKind::Breather
    } else if position < balance.boss_round && balance.elite_rounds.contains(&position) {
        WaveKind::Elite
    } else {
        WaveKind::Normal
    };
    CalendarRound {
        round: day.round,
        position,
        kind,
        boss_due: day.round_of(boss_position),
        boss: bosses.current,
        survivor: bosses.survivor,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PushedDay {
    pub kind: WaveKind,
    pub from: u32,
    pub to: u32,
}

pub fn pushed_days(
    day: impl Into<CalendarDay>,
    days: u32,
    bosses: &BossHistory,
    balance: &WaveBalance,
) -> Vec<PushedDay> {
    let day = day.into();
    let later = CalendarDay {
        postponed: day.postponed + days,
        ..day
    };
    let due = boss_position(day.position, bosses, balance);
    (day.position + 1..=due)
        .map(|position| PushedDay {
            kind: calendar(position, bosses, balance).kind,
            from: day.round_of(position),
            to: later.round_of(position),
        })
        .filter(|pushed| pushed.kind != WaveKind::Normal)
        .collect()
}

fn boss_position(position: u32, bosses: &BossHistory, balance: &WaveBalance) -> u32 {
    if bosses.survivor.is_some() {
        return position;
    }
    match bosses.last_fall_position {
        Some(fall) => (fall + balance.boss_rest_rounds).next_multiple_of(balance.boss_interval),
        None => balance.boss_round,
    }
}

fn is_breather(position: u32, bosses: &BossHistory, balance: &WaveBalance) -> bool {
    let after_the_fall = bosses
        .last_fall_position
        .is_some_and(|fall| position == fall + 1);
    let before_the_first_boss = position + 1 == balance.boss_round;
    let scheduled = position < balance.boss_round && balance.breather_rounds.contains(&position);
    after_the_fall || before_the_first_boss || scheduled
}

#[cfg(test)]
mod tests {
    use super::*;

    fn balance() -> WaveBalance {
        WaveBalance::default()
    }

    fn kinds(rounds: std::ops::RangeInclusive<u32>, bosses: BossHistory) -> Vec<WaveKind> {
        rounds
            .map(|round| calendar(round, &bosses, &balance()).kind)
            .collect()
    }

    fn fell_at(round: u32) -> BossHistory {
        let mut bosses = BossHistory::default();
        bosses.record_fall(round);
        bosses
    }

    #[test]
    fn the_calendar_until_the_first_boss_is_fixed() {
        use WaveKind::{Boss, Breather, Elite, Normal};
        assert_eq!(
            kinds(1..=15, BossHistory::default()),
            [
                Normal, Normal, Normal, Normal, Elite, Breather, Normal, Normal, Normal, Elite,
                Breather, Normal, Normal, Breather, Boss
            ]
        );
    }

    #[test]
    fn the_reign_has_a_breather_after_the_boss_and_a_boss_every_five_rounds() {
        use WaveKind::{Boss, Breather, Normal};
        let reign = [Breather, Normal, Normal, Normal, Boss];
        for fall in [15, 20, 25, 100] {
            assert_eq!(kinds(fall + 1..=fall + 5, fell_at(fall)), reign, "{fall}");
        }
    }

    #[test]
    fn the_next_boss_waits_for_a_multiple_of_five_at_least_three_rounds_away() {
        use WaveKind::{Boss, Breather, Normal};
        assert_eq!(
            kinds(18..=20, fell_at(17)),
            [Breather, Normal, Boss],
            "queda na 17"
        );
        for fall in [18, 19] {
            assert_eq!(kinds(fall + 1..=fall + 1, fell_at(fall)), [Breather]);
            assert!(!kinds(fall + 2..=24, fell_at(fall)).contains(&Boss));
            assert_eq!(kinds(25..=25, fell_at(fall)), [Boss], "queda na {fall}");
        }
        assert_eq!(
            kinds(21..=25, fell_at(20)),
            [Breather, Normal, Normal, Normal, Boss]
        );
    }

    fn delayed(round: u32, delay: u32) -> CalendarDay {
        CalendarDay {
            round,
            position: round - delay,
            postponed: 0,
        }
    }

    fn rounds_of(kind: WaveKind, delay: u32, last: u32) -> Vec<u32> {
        let mut bosses = BossHistory::default();
        let mut found = Vec::new();
        for round in delay + 1..=last {
            let day = delayed(round, delay);
            let entry = calendar(day, &bosses, &balance());
            if entry.kind == kind {
                found.push(round);
            }
            if entry.kind == WaveKind::Boss {
                assert_eq!(entry.boss_due, round);
                bosses.record_fall(day);
            }
        }
        found
    }

    #[test]
    fn a_late_calendar_pushes_every_special_day() {
        for delay in 0..=2 {
            let pushed = |rounds: &[u32]| rounds.iter().map(|r| r + delay).collect::<Vec<_>>();
            assert_eq!(rounds_of(WaveKind::Elite, delay, 32), pushed(&[5, 10]));
            assert_eq!(
                rounds_of(WaveKind::Boss, delay, 30 + delay),
                pushed(&[15, 20, 25, 30])
            );
            assert_eq!(
                rounds_of(WaveKind::Breather, delay, 30 + delay),
                pushed(&[6, 11, 14, 16, 21, 26])
            );
        }
    }

    #[test]
    fn the_notice_of_a_late_calendar_names_the_real_day() {
        let day = delayed(13, 1);
        let mut bosses = BossHistory::default();
        bosses.announce(delayed(12, 1), &balance(), &mut GameRng::seeded(1));
        assert_eq!(bosses.current, None);
        bosses.announce(day, &balance(), &mut GameRng::seeded(1));
        assert!(bosses.current.is_some());
        let entry = calendar(day, &bosses, &balance());
        assert_eq!((entry.round, entry.position, entry.boss_due), (13, 12, 16));
        let postponed = CalendarDay {
            postponed: 1,
            ..CalendarDay::from(13)
        };
        assert_eq!(calendar(postponed, &bosses, &balance()).boss_due, 16);
        assert_eq!(postponed.round_of(13), 13);
        assert_eq!(postponed.round_of(10), 10);
    }

    #[test]
    fn a_push_lists_only_the_special_days_still_ahead() {
        use WaveKind::{Boss, Breather, Elite};
        let pushed = |day: CalendarDay, days, bosses| -> Vec<(WaveKind, u32, u32)> {
            pushed_days(day, days, &bosses, &balance())
                .into_iter()
                .map(|pushed| (pushed.kind, pushed.from, pushed.to))
                .collect()
        };
        assert_eq!(
            pushed(9.into(), 1, BossHistory::default()),
            [
                (Elite, 10, 11),
                (Breather, 11, 12),
                (Breather, 14, 15),
                (Boss, 15, 16)
            ]
        );
        assert_eq!(pushed(17.into(), 2, fell_at(15)), [(Boss, 20, 22)]);
        assert_eq!(
            pushed(delayed(13, 1), 1, BossHistory::default()),
            [(Breather, 15, 16), (Boss, 16, 17)]
        );
    }

    #[test]
    fn a_fall_keeps_the_real_round_and_the_position() {
        let mut bosses = BossHistory::default();
        bosses.record_fall(delayed(16, 1));
        assert!(bosses.just_won(16) && bosses.just_fell(16));
        assert_eq!(bosses.last_fall_position, Some(15));
    }

    #[test]
    fn a_living_boss_returns_every_round_and_no_other_is_due() {
        let alive = BossHistory {
            survivor: Some(Health::full(500.0)),
            ..BossHistory::default()
        };
        for round in 16..=22 {
            let entry = calendar(round, &alive, &balance());
            assert_eq!(entry.kind, WaveKind::Rematch);
            assert_eq!(entry.boss_due, round);
            assert_eq!(entry.survivor, alive.survivor);
        }
    }

    fn announced_at(round: u32, mut bosses: BossHistory, seed: u64) -> BossHistory {
        bosses.announce(round, &balance(), &mut GameRng::seeded(seed));
        bosses
    }

    #[test]
    fn the_boss_is_announced_three_rounds_before_and_does_not_change() {
        let quiet = announced_at(11, BossHistory::default(), 1);
        assert_eq!(quiet.current, None);
        let announced = announced_at(12, quiet, 1);
        assert!(announced.current.is_some());
        for seed in 0..10 {
            assert_eq!(announced_at(13, announced, seed), announced);
        }
        assert_eq!(calendar(12, &announced, &balance()).boss, announced.current);
        for (fall, first_notice) in [(15, 17), (17, 18), (18, 22), (19, 22)] {
            let before = announced_at(first_notice - 1, fell_at(fall), 1);
            assert!(first_notice - 1 == fall || before.current.is_none());
            let notice = announced_at(first_notice, fell_at(fall), 1);
            assert!(notice.current.is_some(), "queda na {fall}");
        }
    }

    #[test]
    fn the_next_boss_is_never_the_one_that_just_fell() {
        for seed in 0..20 {
            let first = announced_at(15, BossHistory::default(), seed);
            let mut fallen = first;
            fallen.record_fall(15);
            let second = announced_at(20, fallen, seed + 100);
            assert_ne!(second.current, first.current);
            assert!(second.current.is_some());
        }
    }

    #[test]
    fn only_the_first_fall_is_the_victory() {
        let mut bosses = BossHistory::default();
        assert!(!bosses.won());
        bosses.survivor = Some(Health::full(500.0));
        bosses.record_fall(16);
        assert!(bosses.won() && bosses.just_won(16) && bosses.survivor.is_none());
        bosses.record_fall(20);
        assert!(bosses.won() && !bosses.just_won(20));
        assert_eq!(bosses.last_fall, Some(20));
    }
}
