use bevy::prelude::*;

use crate::core::balance::Balance;
use crate::meta::crests::{CrestRules, crest_rules};
use crate::meta::house_rules::{HouseRule, RuleVariant};
use crate::meta::lineage::Lineage;
use crate::meta::omens::Omen;
use crate::meta::relics::RelicId;
use crate::meta::trials::Trial;

pub struct LoadoutPlugin;

impl Plugin for LoadoutPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RunLoadout>();
    }
}

#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct RunLoadout {
    pub relics: Vec<RelicId>,
    pub crest: u32,
    pub lineage: Lineage,
    pub omen: Option<Omen>,
    pub variant: RuleVariant,
    pub trial: Option<Trial>,
    pub exclusive_card: bool,
}

impl RunLoadout {
    pub fn has_omen(&self, omen: Omen) -> bool {
        self.omen == Some(omen)
    }

    pub fn rule(&self) -> HouseRule {
        HouseRule {
            lineage: self.lineage,
            variant: self.variant,
        }
    }

    pub fn crest_rules(&self, balance: &Balance) -> CrestRules {
        crest_rules(self.crest, &balance.crests)
    }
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
        assert_eq!(
            sim.resource::<Board>().without_terrains(),
            Board::starting()
        );
        let balance = sim.resource::<Balance>();
        assert_eq!(sim.resource::<Treasury>().gold, balance.starting_gold);
    }
}
