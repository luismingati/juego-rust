use bevy::prelude::*;

use crate::core::balance::Balance;
use crate::meta::loadout::RunLoadout;
use crate::meta::relics::loadout_effects;
use crate::rounds::restart::RunSetup;

pub mod bounty;
pub mod hoard;
pub mod interest;

pub struct EconomyPlugin;

impl Plugin for EconomyPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Treasury>()
            .add_systems(Startup, fill_starting_gold)
            .add_systems(RunSetup, fill_starting_gold);
        app.add_plugins((bounty::BountyPlugin, hoard::HoardPlugin));
    }
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Treasury {
    pub gold: u32,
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
    use crate::core::sim::Sim;

    #[test]
    fn new_run_starts_with_the_starting_gold() {
        let mut sim = Sim::new_run();
        sim.step();
        let balance = sim.resource::<Balance>();
        assert_eq!(sim.resource::<Treasury>().gold, balance.starting_gold);
    }
}
