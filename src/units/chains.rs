use std::collections::HashMap;

use bevy::prelude::*;

use crate::rounds::RunPhase;

pub struct ChainsPlugin;

impl Plugin for ChainsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<KillChains>()
            .add_systems(OnEnter(RunPhase::Battle), forget_chains);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ChainId(u32);

#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct KillChains {
    opened: u32,
    kills: HashMap<ChainId, u32>,
    longest: u32,
}

impl KillChains {
    pub fn open(&mut self) -> ChainId {
        self.opened = self.opened.wrapping_add(1);
        ChainId(self.opened)
    }

    pub fn lengthen(&mut self, chain: ChainId) {
        let kills = self.kills.entry(chain).or_default();
        *kills += 1;
        self.longest = self.longest.max(*kills);
    }

    pub fn follow(&mut self, inherited: Option<ChainId>) -> ChainId {
        match inherited {
            Some(chain) => {
                self.lengthen(chain);
                chain
            }
            None => self.open(),
        }
    }

    pub fn longest(&self) -> u32 {
        self.longest
    }
}

fn forget_chains(mut chains: ResMut<KillChains>) {
    *chains = KillChains::default();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kill_that_no_reaction_caused_opens_a_chain_without_counting() {
        let mut chains = KillChains::default();
        let first = chains.follow(None);
        let second = chains.follow(None);
        assert_ne!(first, second);
        assert_eq!(chains.longest(), 0);
    }

    #[test]
    fn the_kills_of_the_reactions_count_in_the_chain_they_descend_from() {
        let mut chains = KillChains::default();
        let long = chains.follow(None);
        let short = chains.follow(None);
        assert_eq!(chains.follow(Some(long)), long);
        assert_eq!(chains.follow(Some(short)), short);
        assert_eq!(chains.longest(), 1);
        chains.follow(Some(long));
        chains.follow(Some(long));
        assert_eq!(chains.longest(), 3);
        chains.follow(Some(short));
        assert_eq!(chains.longest(), 3);
    }
}
