use bevy::prelude::*;

use crate::meta::relics::RelicId;

pub struct LoadoutPlugin;

impl Plugin for LoadoutPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RunLoadout>();
    }
}

#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct RunLoadout {
    pub relics: Vec<RelicId>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::Board;
    use crate::core::balance::Balance;
    use crate::core::sim::Sim;
    use crate::economy::Treasury;

    #[test]
    fn default_loadout_starts_the_same_run_as_before_the_council() {
        let mut sim = Sim::at_council();
        sim.step();
        assert_eq!(sim.resource::<RunLoadout>(), RunLoadout::default());
        sim.begin_run();
        assert_eq!(sim.resource::<Board>(), Board::starting());
        let balance = sim.resource::<Balance>();
        assert_eq!(sim.resource::<Treasury>().gold, balance.starting_gold);
    }
}
