use crate::board::Board;
use crate::board::refinements::refined_interest_cap;
use crate::cards::decrees::{Decrees, usury_interest_cap};
use crate::cards::fusions::Fusion;
use crate::core::balance::Balance;
use crate::meta::loadout::RunLoadout;
use crate::meta::relics::loadout_effects;
use crate::rounds::run_effects::{RunEffect, RunEffects};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InterestCap {
    Limit(u32),
    NoLimit,
    NoInterest,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InterestForecast {
    pub amount: u32,
    pub ceiling: InterestCap,
}

impl InterestForecast {
    pub fn reaches_cap(self) -> bool {
        match self.ceiling {
            InterestCap::Limit(limit) => limit > 0 && self.amount >= limit,
            InterestCap::NoLimit | InterestCap::NoInterest => false,
        }
    }
}

pub fn interest(gold: u32, step: u32, cap: InterestCap) -> u32 {
    let earned = gold.checked_div(step).unwrap_or(0);
    match cap {
        InterestCap::Limit(limit) => earned.min(limit),
        InterestCap::NoLimit => earned,
        InterestCap::NoInterest => 0,
    }
}

pub fn interest_limit(
    round: u32,
    decrees: &Decrees,
    board: &Board,
    loadout: &RunLoadout,
    effects: &RunEffects,
    balance: &Balance,
) -> u32 {
    if loadout.rule().without_interest() || effects.has(RunEffect::NoInterest) {
        return 0;
    }
    let rounds = &balance.rounds;
    rounds.interest_base_cap
        + round * rounds.interest_cap_per_round
        + usury_interest_cap(decrees, &balance.decrees)
        + refined_interest_cap(board, &balance.board.refinements)
        + loadout.rule().interest_cap_bonus(&balance.lineages)
        + loadout_effects(loadout, balance).interest_cap
        + effects.interest_cap(&balance.effects)
}

pub fn interest_cap(
    round: u32,
    decrees: &Decrees,
    board: &Board,
    loadout: &RunLoadout,
    effects: &RunEffects,
    balance: &Balance,
) -> InterestCap {
    if loadout.rule().without_interest() {
        return InterestCap::NoInterest;
    }
    let paid = !effects.has(RunEffect::NoInterest);
    if paid && board.has_legendary(Fusion::KingsTreasure) {
        InterestCap::NoLimit
    } else {
        InterestCap::Limit(interest_limit(
            round, decrees, board, loadout, effects, balance,
        ))
    }
}

pub fn round_interest(
    gold: u32,
    round: u32,
    decrees: &Decrees,
    board: &Board,
    loadout: &RunLoadout,
    effects: &RunEffects,
    balance: &Balance,
) -> InterestForecast {
    let cap = interest_cap(round, decrees, board, loadout, effects, balance);
    let multiplier = loadout_effects(loadout, balance).interest_multiplier;
    InterestForecast {
        amount: interest(gold, balance.rounds.interest_step, cap).saturating_mul(multiplier),
        ceiling: match cap {
            InterestCap::Limit(limit) => InterestCap::Limit(limit * multiplier),
            open => open,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::refinements::{Refinement, RefinementSlot};
    use crate::board::{Construction, ConstructionKind, Lot};
    use crate::cards::decrees::Decree;
    use crate::core::sim::Sim;
    use crate::economy::Treasury;
    use crate::economy::bounty::RoundGold;
    use crate::meta::lineage::Lineage;
    use crate::meta::relics::RelicId;
    use crate::rounds::run_effects::{RunEffect, Term};
    use crate::rounds::{RoundState, RunPhase};
    use bevy::prelude::*;

    fn limit_at(round: u32) -> u32 {
        interest_limit(
            round,
            &Decrees::default(),
            &Board::starting(),
            &RunLoadout::default(),
            &RunEffects::default(),
            &Balance::default(),
        )
    }

    #[test]
    fn the_interest_cap_is_five_plus_the_round_number() {
        assert_eq!(limit_at(1), 6);
        assert_eq!(limit_at(10), 15);
        assert_eq!(limit_at(15), 20);
    }

    #[test]
    fn usury_the_market_the_house_of_coin_and_the_purse_add_to_the_cap() {
        let balance = Balance::default();
        let mut board = Board::starting();
        board.place(
            Lot::new(2, 2),
            Construction {
                refinement: RefinementSlot::Chosen(Refinement::InterestCap),
                ..Construction::at_level(ConstructionKind::Market, 2)
            },
        );
        let limit = |decrees: &[Decree], board: &Board, loadout: &RunLoadout| {
            interest_limit(
                3,
                &Decrees::with(decrees),
                board,
                loadout,
                &RunEffects::default(),
                &balance,
            )
        };
        let plain = RunLoadout::default();
        let coin = RunLoadout {
            lineage: Lineage::Coin,
            ..default()
        };
        let purse = RunLoadout {
            relics: vec![RelicId::UsurerPurse],
            ..default()
        };
        assert_eq!(limit(&[], &Board::starting(), &plain), 8);
        assert_eq!(limit(&[Decree::Usury], &Board::starting(), &plain), 13);
        assert_eq!(
            limit(&[Decree::Usury, Decree::Usury], &Board::starting(), &plain),
            18
        );
        assert_eq!(limit(&[], &board, &plain), 10);
        assert_eq!(limit(&[], &Board::starting(), &coin), 13);
        assert_eq!(limit(&[], &Board::starting(), &purse), 13);
        assert_eq!(limit(&[Decree::Usury], &board, &purse), 20);
    }

    #[test]
    fn the_deed_adds_to_the_other_caps_and_the_loan_stops_the_interest() {
        let forecast = |effects: &[RunEffect]| {
            let mut registry = RunEffects::default();
            for effect in effects {
                registry.grant(*effect, Term::Forever);
            }
            round_interest(
                1_000,
                3,
                &Decrees::with(&[Decree::Usury]),
                &Board::starting(),
                &RunLoadout::default(),
                &registry,
                &Balance::default(),
            )
        };
        assert_eq!(forecast(&[]).ceiling, InterestCap::Limit(13));
        assert_eq!(
            forecast(&[RunEffect::InterestCap]).ceiling,
            InterestCap::Limit(23)
        );
        let stopped = forecast(&[RunEffect::InterestCap, RunEffect::NoInterest]);
        assert_eq!(stopped.amount, 0);
    }

    fn interest_paid_in(round: u32, gold: u32) -> u32 {
        let mut sim = Sim::new_run();
        sim.step();
        sim.world_mut().resource_mut::<RoundState>().round = round;
        sim.world_mut().resource_mut::<Treasury>().gold = gold;
        sim.world_mut()
            .resource_mut::<NextState<RunPhase>>()
            .set(RunPhase::Spoils);
        sim.step();
        sim.resource::<RoundGold>().interest
    }

    #[test]
    fn the_same_savings_earn_more_interest_in_round_ten_than_in_round_one() {
        let early = interest_paid_in(1, 300);
        let late = interest_paid_in(10, 300);
        assert_eq!(early, 6);
        assert_eq!(late, 15);
        assert!(late > early);
    }

    #[test]
    fn interest_pays_one_per_ten_saved_up_to_the_cap() {
        let cap = InterestCap::Limit(5);
        assert_eq!(interest(0, 10, cap), 0);
        assert_eq!(interest(9, 10, cap), 0);
        assert_eq!(interest(10, 10, cap), 1);
        assert_eq!(interest(47, 10, cap), 4);
        assert_eq!(interest(50, 10, cap), 5);
        assert_eq!(interest(500, 10, cap), 5);
        assert_eq!(interest(500, 10, InterestCap::Limit(8)), 8);
        assert_eq!(interest(500, 0, cap), 0);
    }

    #[test]
    fn the_kings_treasure_lifts_the_cap() {
        let balance = Balance::default();
        let mut board = Board::starting();
        let market = Lot::new(2, 2);
        board.place(market, Construction::at_level(ConstructionKind::Market, 3));
        let forecast = |board: &Board| {
            round_interest(
                500,
                1,
                &Decrees::default(),
                board,
                &RunLoadout::default(),
                &RunEffects::default(),
                &balance,
            )
        };
        assert_eq!(forecast(&board).amount, 6);
        assert_eq!(forecast(&board).ceiling, InterestCap::Limit(6));
        board.transform(market, Fusion::KingsTreasure);
        assert_eq!(forecast(&board).amount, 50);
        assert_eq!(forecast(&board).ceiling, InterestCap::NoLimit);
    }

    #[test]
    fn the_miser_pact_doubles_the_interest_and_its_ceiling() {
        let miser = RunLoadout {
            relics: vec![RelicId::MiserPact],
            ..default()
        };
        let forecast = |gold| {
            round_interest(
                gold,
                1,
                &Decrees::default(),
                &Board::starting(),
                &miser,
                &RunEffects::default(),
                &Balance::default(),
            )
        };
        assert_eq!(forecast(30).amount, 6);
        assert_eq!(forecast(500).amount, 12);
        assert_eq!(forecast(500).ceiling, InterestCap::Limit(12));
    }
}
