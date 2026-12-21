use bevy::prelude::*;

use crate::rounds::waves::{WaveBalance, WaveKind};
use crate::units::combat::Health;

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct BossHistory {
    pub survivor: Option<Health>,
    pub first_fall: Option<u32>,
    pub last_fall: Option<u32>,
}

impl BossHistory {
    pub fn won(&self) -> bool {
        self.first_fall.is_some()
    }

    pub fn just_won(&self, round: u32) -> bool {
        self.first_fall == Some(round)
    }

    pub fn just_fell(&self, round: u32) -> bool {
        self.last_fall == Some(round)
    }

    pub fn record_fall(&mut self, round: u32) {
        self.survivor = None;
        self.first_fall.get_or_insert(round);
        self.last_fall = Some(round);
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CalendarRound {
    pub round: u32,
    pub kind: WaveKind,
    pub boss_due: u32,
    pub survivor: Option<Health>,
}

pub fn calendar(round: u32, bosses: &BossHistory, balance: &WaveBalance) -> CalendarRound {
    let round = round.max(1);
    let boss_due = boss_due(round, bosses, balance);
    let kind = if bosses.survivor.is_some() {
        WaveKind::Rematch
    } else if round == boss_due {
        WaveKind::Boss
    } else if is_breather(round, bosses, balance) {
        WaveKind::Breather
    } else if round < balance.boss_round && balance.elite_rounds.contains(&round) {
        WaveKind::Elite
    } else {
        WaveKind::Normal
    };
    CalendarRound {
        round,
        kind,
        boss_due,
        survivor: bosses.survivor,
    }
}

fn boss_due(round: u32, bosses: &BossHistory, balance: &WaveBalance) -> u32 {
    if bosses.survivor.is_some() {
        return round;
    }
    match bosses.last_fall {
        Some(fall) => (fall / balance.boss_interval + 1) * balance.boss_interval,
        None => balance.boss_round,
    }
}

fn is_breather(round: u32, bosses: &BossHistory, balance: &WaveBalance) -> bool {
    let after_the_fall = bosses.last_fall.is_some_and(|fall| round == fall + 1);
    let before_the_first_boss = round + 1 == balance.boss_round;
    let scheduled = round < balance.boss_round && balance.breather_rounds.contains(&round);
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
    fn a_late_fall_waits_for_the_next_multiple_of_five() {
        use WaveKind::{Boss, Breather, Normal};
        assert_eq!(
            kinds(18..=20, fell_at(17)),
            [Breather, Normal, Boss],
            "queda na 17"
        );
        assert_eq!(kinds(20..=20, fell_at(19)), [Boss]);
        assert_eq!(
            kinds(21..=25, fell_at(20)),
            [Breather, Normal, Normal, Normal, Boss]
        );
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
