use bevy::prelude::*;

use crate::core::balance::Balance;
use crate::rounds::{RoundState, RunPhase, begin_planning};

pub struct RunEffectsPlugin;

impl Plugin for RunEffectsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RunEffects>().add_systems(
            OnEnter(RunPhase::Planning),
            expire_effects.before(begin_planning),
        );
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunEffect {
    DearReroll,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Term {
    Forever,
    Through(u32),
    NextUse,
}

impl Term {
    pub fn days(days: u32, from_round: u32) -> Self {
        Self::Through(from_round + days.saturating_sub(1))
    }

    pub fn days_left(self, round: u32) -> Option<u32> {
        match self {
            Self::Through(last) => Some((last + 1).saturating_sub(round)),
            Self::Forever | Self::NextUse => None,
        }
    }

    pub fn is_over(self, round: u32) -> bool {
        self.days_left(round) == Some(0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActiveEffect {
    pub effect: RunEffect,
    pub term: Term,
}

#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct RunEffects {
    active: Vec<ActiveEffect>,
}

impl RunEffects {
    pub fn grant(&mut self, effect: RunEffect, term: Term) {
        self.active.push(ActiveEffect { effect, term });
    }

    pub fn active(&self) -> &[ActiveEffect] {
        &self.active
    }

    pub fn count(&self, effect: RunEffect) -> u32 {
        self.active
            .iter()
            .filter(|active| active.effect == effect)
            .count() as u32
    }

    pub fn use_up(&mut self, effect: RunEffect) {
        self.active
            .retain(|active| active.effect != effect || active.term != Term::NextUse);
    }

    pub fn expire(&mut self, round: u32) {
        self.active.retain(|active| !active.term.is_over(round));
    }

    pub fn reroll_price_factor(&self, balance: &Balance) -> u32 {
        balance
            .effects
            .reroll_price
            .saturating_pow(self.count(RunEffect::DearReroll))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct RunEffectBalance {
    pub reroll_price: u32,
}

impl Default for RunEffectBalance {
    fn default() -> Self {
        Self { reroll_price: 2 }
    }
}

fn expire_effects(round: Res<RoundState>, mut effects: ResMut<RunEffects>) {
    effects.expire(round.round);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::hand::{Hand, RerollHand};
    use crate::core::sim::Sim;
    use crate::economy::Treasury;
    use crate::meta::loadout::RunLoadout;
    use crate::meta::relics::RelicId;
    use crate::rounds::restart::RestartRun;

    const EFFECT: RunEffect = RunEffect::DearReroll;

    fn with(effects: &[(RunEffect, Term)]) -> RunEffects {
        let mut registry = RunEffects::default();
        for (effect, term) in effects {
            registry.grant(*effect, *term);
        }
        registry
    }

    #[test]
    fn three_rounds_from_the_third_day_end_on_the_fifth() {
        let term = Term::days(3, 3);
        let left: Vec<Option<u32>> = (3..=7).map(|round| term.days_left(round)).collect();
        assert_eq!(left, [Some(3), Some(2), Some(1), Some(0), Some(0)]);
        let mut effects = with(&[(EFFECT, term)]);
        for round in 3..=5 {
            effects.expire(round);
            assert_eq!(effects.count(EFFECT), 1, "dia {round}");
        }
        effects.expire(6);
        assert!(effects.active().is_empty());
    }

    #[test]
    fn a_permanent_effect_has_no_deadline_and_a_single_use_ends_when_used() {
        let mut effects = with(&[(EFFECT, Term::Forever), (EFFECT, Term::NextUse)]);
        effects.expire(1_000);
        assert_eq!(effects.count(EFFECT), 2);
        assert_eq!(Term::Forever.days_left(9), None);
        effects.use_up(EFFECT);
        assert_eq!(
            effects.active(),
            [ActiveEffect {
                effect: EFFECT,
                term: Term::Forever
            }]
        );
    }

    #[test]
    fn equal_effects_add_up() {
        let balance = Balance::default();
        let factor = |copies: usize| {
            with(&vec![(EFFECT, Term::Forever); copies]).reroll_price_factor(&balance)
        };
        assert_eq!([factor(0), factor(1), factor(2)], [1, 2, 4]);
    }

    fn planning(sim: &mut Sim, round: u32) {
        sim.world_mut().resource_mut::<RoundState>().round = round;
        sim.start_rounds();
        sim.step();
    }

    fn reroll_cost(sim: &mut Sim) -> u32 {
        sim.world_mut().resource_mut::<Treasury>().gold = 1_000;
        sim.world_mut().write_message(RerollHand);
        sim.step();
        sim.step();
        1_000 - sim.resource::<Treasury>().gold
    }

    fn grant(sim: &mut Sim, term: Term) {
        sim.world_mut()
            .resource_mut::<RunEffects>()
            .grant(EFFECT, term);
    }

    #[test]
    fn the_reroll_costs_twice_for_three_rounds_and_then_the_usual_price() {
        let mut sim = Sim::new_run();
        planning(&mut sim, 3);
        let base = sim.resource::<Balance>().cards.reroll_base_price;
        grant(&mut sim, Term::days(3, 3));
        let mut costs = vec![reroll_cost(&mut sim)];
        for round in 4..=6 {
            planning(&mut sim, round);
            costs.push(reroll_cost(&mut sim));
        }
        assert_eq!(costs, [2 * base, 2 * base, 2 * base, base]);
    }

    #[test]
    fn the_scout_map_stays_free_and_the_crest_multiplies() {
        let mut sim = Sim::new_run();
        sim.step();
        grant(&mut sim, Term::Forever);
        let (balance, effects) = (sim.resource::<Balance>(), sim.resource::<RunEffects>());
        let base = balance.cards.reroll_base_price;
        let price = |free_rerolls, loadout: &RunLoadout| {
            let hand = Hand {
                free_rerolls,
                ..Hand::default()
            };
            hand.reroll_price(&balance, loadout, &effects)
        };
        let scout = RunLoadout {
            relics: vec![RelicId::ScoutMap],
            ..default()
        };
        let crest = RunLoadout {
            crest: 5,
            ..default()
        };
        assert_eq!(price(1, &scout), Some(0));
        assert_eq!(price(0, &crest), Some(4 * base));
    }

    #[test]
    fn leaving_the_run_clears_the_registry() {
        let mut sim = Sim::new_run();
        sim.step();
        grant(&mut sim, Term::Forever);
        sim.world_mut().write_message(RestartRun);
        sim.step();
        sim.step();
        assert_eq!(sim.resource::<RunEffects>(), RunEffects::default());
    }
}
