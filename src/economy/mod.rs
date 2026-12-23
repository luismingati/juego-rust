use bevy::prelude::*;

use crate::core::balance::Balance;
use crate::meta::loadout::RunLoadout;
use crate::meta::relics::loadout_effects;
use crate::rounds::restart::RunSetup;

pub mod bounty;
pub mod hoard;
pub mod interest;
pub mod pension;

pub struct EconomyPlugin;

impl Plugin for EconomyPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Treasury>()
            .add_systems(Startup, fill_starting_gold)
            .add_systems(RunSetup, fill_starting_gold);
        app.add_plugins((
            bounty::BountyPlugin,
            hoard::HoardPlugin,
            pension::PensionPlugin,
        ));
    }
}

const PRICE_STEP: u32 = 5;

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Treasury {
    pub gold: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CompoundPrice {
    pub base: u32,
    pub growth: f32,
}

impl CompoundPrice {
    pub const fn fixed(price: u32) -> Self {
        Self {
            base: price,
            growth: 1.0,
        }
    }

    pub fn after(self, bought: u32) -> u32 {
        let exact = f64::from(self.base) * f64::from(self.growth).powf(f64::from(bought));
        let step = f64::from(PRICE_STEP);
        ((exact / step).round() * step) as u32
    }
}

impl Treasury {
    pub fn pay_up_to(&mut self, due: u32) -> u32 {
        let paid = due.min(self.gold);
        self.gold -= paid;
        paid
    }

    pub fn earn(&mut self, amount: u32) {
        self.gold = self.gold.saturating_add(amount);
    }
}

pub fn fill_starting_gold(
    mut treasury: ResMut<Treasury>,
    balance: Res<Balance>,
    loadout: Res<RunLoadout>,
) {
    treasury.gold = balance.starting_gold + loadout_effects(&loadout, &balance).starting_gold;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::CardId;
    use crate::cards::hand::{Hand, PlayCard};
    use crate::core::sim::Sim;
    use crate::economy::bounty::{RoundGold, kill_payout};
    use crate::rounds::run_stats::{RunStats, spoils_gold};
    use crate::rounds::{RunPhase, StartBattle};

    fn phase(sim: &Sim) -> RunPhase {
        *sim.world().resource::<State<RunPhase>>().get()
    }

    #[test]
    fn new_run_starts_with_the_starting_gold() {
        let mut sim = Sim::new_run();
        sim.step();
        let balance = sim.resource::<Balance>();
        assert_eq!(sim.resource::<Treasury>().gold, balance.starting_gold);
    }

    #[test]
    fn a_chest_in_a_full_treasury_keeps_it_full() {
        let mut sim = Sim::new_run();
        sim.step();
        sim.world_mut().resource_mut::<Treasury>().gold = u32::MAX - 1;
        sim.world_mut().resource_mut::<Hand>().slots[0] = Some(CardId::GoldChest.into());
        sim.world_mut().write_message(PlayCard {
            slot_in_hand: 0,
            lot: None,
        });
        sim.step();
        assert_eq!(sim.resource::<Hand>().card(0), None);
        assert_eq!(sim.resource::<Treasury>().gold, u32::MAX);
    }

    #[test]
    fn a_whole_round_with_a_full_treasury_never_overflows() {
        let mut sim = Sim::new_run();
        sim.step();
        sim.world_mut().resource_mut::<Treasury>().gold = u32::MAX - 1;
        sim.world_mut().resource_mut::<RunStats>().gold_earned = u32::MAX - 1;
        sim.world_mut().write_message(StartBattle);
        assert!(sim.run_until(120.0, |sim| phase(sim) == RunPhase::Spoils));
        assert_eq!(sim.resource::<Treasury>().gold, u32::MAX);
        assert_eq!(sim.resource::<RunStats>().gold_earned, u32::MAX);
    }

    #[test]
    fn prices_compound_in_round_numbers_and_saturate() {
        let price = CompoundPrice {
            base: 100,
            growth: 1.5,
        };
        let prices = [0, 1, 2, 3, 6].map(|bought| price.after(bought));
        assert_eq!(prices, [100, 150, 225, 340, 1_140]);
        assert_eq!(CompoundPrice::fixed(150).after(9), 150);
        assert_eq!(price.after(252), u32::MAX);
    }

    #[test]
    fn huge_bounties_saturate() {
        assert_eq!(kill_payout(u32::MAX / 2, 3, None), u32::MAX);
        let gold = RoundGold {
            from_kills: u32::MAX,
            income: 40,
            ..default()
        };
        assert_eq!(gold.total(), u32::MAX);
        assert_eq!(spoils_gold(&gold), 40);
    }
}
