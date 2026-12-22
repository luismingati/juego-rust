use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::cards::decree_choice::DecreeOrigin;
use crate::core::balance::Balance;
use crate::rounds::calendar::{BossHistory, CalendarDay, calendar};
use crate::rounds::waves::{WaveBalance, WaveKind};
use crate::rounds::{BattleEnded, BattleOutcome, RoundState};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DayPrize {
    pub origin: DecreeOrigin,
    pub ark: bool,
}

pub fn day_prize(kind: WaveKind, reigning: bool) -> Option<DayPrize> {
    match kind {
        WaveKind::Elite => Some(DayPrize {
            origin: DecreeOrigin::Elite,
            ark: true,
        }),
        WaveKind::Boss | WaveKind::Rematch => Some(DayPrize {
            origin: DecreeOrigin::Boss,
            ark: reigning,
        }),
        WaveKind::Normal | WaveKind::Breather => None,
    }
}

pub fn elite_won(
    ended: BattleEnded,
    day: impl Into<CalendarDay>,
    bosses: &BossHistory,
    waves: &WaveBalance,
) -> bool {
    ended.outcome == BattleOutcome::WaveDefeated
        && calendar(day, bosses, waves).kind == WaveKind::Elite
}

#[derive(SystemParam)]
pub struct EarnedPrize<'w, 's> {
    ended: MessageReader<'w, 's, BattleEnded>,
    balance: Res<'w, Balance>,
    bosses: Res<'w, BossHistory>,
    round: Res<'w, RoundState>,
}

impl EarnedPrize<'_, '_> {
    pub fn take(&mut self) -> Option<DayPrize> {
        let (round, bosses) = (&self.round, &self.bosses);
        let elite_fell = self
            .ended
            .read()
            .any(|ended| elite_won(*ended, round.today(), bosses, &self.balance.waves));
        if bosses.just_fell(round.round) {
            day_prize(WaveKind::Boss, !bosses.just_won(round.round))
        } else if elite_fell {
            day_prize(WaveKind::Elite, bosses.won())
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elites_and_the_bosses_of_the_reign_give_the_ark_and_the_first_boss_only_the_decree() {
        let ark = |kind, reigning| day_prize(kind, reigning).map(|prize| prize.ark);
        assert_eq!(ark(WaveKind::Elite, false), Some(true));
        assert_eq!(ark(WaveKind::Boss, false), Some(false));
        assert_eq!(ark(WaveKind::Rematch, false), Some(false));
        assert_eq!(ark(WaveKind::Boss, true), Some(true));
        assert_eq!(ark(WaveKind::Rematch, true), Some(true));
        for reigning in [false, true] {
            assert_eq!(day_prize(WaveKind::Normal, reigning), None);
            assert_eq!(day_prize(WaveKind::Breather, reigning), None);
        }
    }

    #[test]
    fn only_a_defeated_elite_wave_earns_the_choice() {
        let waves = WaveBalance::default();
        let ended = |round, outcome| BattleEnded {
            round,
            outcome,
            leak: 0.0,
        };
        assert!(elite_won(
            ended(5, BattleOutcome::WaveDefeated),
            5,
            &BossHistory::default(),
            &waves
        ));
        assert!(elite_won(
            ended(10, BattleOutcome::WaveDefeated),
            10,
            &BossHistory::default(),
            &waves
        ));
        assert!(!elite_won(
            ended(5, BattleOutcome::TroopsDefeated),
            5,
            &BossHistory::default(),
            &waves
        ));
        assert!(!elite_won(
            ended(6, BattleOutcome::WaveDefeated),
            6,
            &BossHistory::default(),
            &waves
        ));
        assert!(!elite_won(
            ended(15, BattleOutcome::WaveDefeated),
            15,
            &BossHistory::default(),
            &waves
        ));
    }
}
