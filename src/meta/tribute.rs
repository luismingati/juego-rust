use bevy::ecs::message::Messages;
use bevy::prelude::*;

use crate::core::rng::GameRng;
use crate::meta::profile::Profile;
use crate::meta::relics::RelicId;
use crate::rounds::run_stats::rounds_survived;
use crate::rounds::{RoundState, RunPhase};

pub const TRIBUTE_SIZE: usize = 3;

pub struct TributePlugin;

impl Plugin for TributePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Tribute>()
            .add_message::<ChooseRelic>()
            .add_systems(OnEnter(RunPhase::Victory), offer_tribute_for_victory)
            .add_systems(OnEnter(RunPhase::Defeat), offer_tribute_for_defeat)
            .add_systems(OnEnter(RunPhase::Council), dismiss_tribute)
            .add_systems(PreUpdate, choose_relic.run_if(on_message::<ChooseRelic>));
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RunPerformance {
    pub rounds_won: u32,
    pub victory: bool,
    pub crest: u32,
}

#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct Tribute {
    pub offer: Vec<RelicId>,
    pub chosen: Option<RelicId>,
}

impl Tribute {
    pub fn pending(&self) -> bool {
        !self.offer.is_empty() && self.chosen.is_none()
    }
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChooseRelic(pub RelicId);

pub fn tribute_offer(
    _performance: &RunPerformance,
    owned: &[RelicId],
    rng: &mut GameRng,
) -> Vec<RelicId> {
    let mut pool: Vec<RelicId> = RelicId::ALL
        .into_iter()
        .filter(|relic| !owned.contains(relic))
        .collect();
    let mut offer = Vec::new();
    while offer.len() < TRIBUTE_SIZE && !pool.is_empty() {
        offer.push(pool.swap_remove(rng.below(pool.len())));
    }
    offer
}

pub fn run_performance(round: u32, victory: bool) -> RunPerformance {
    RunPerformance {
        rounds_won: rounds_survived(round, victory),
        victory,
        crest: 0,
    }
}

fn offer_tribute(world: &mut World, victory: bool) {
    let performance = run_performance(world.resource::<RoundState>().round, victory);
    let owned = world.resource::<Profile>().relics.clone();
    let offer = tribute_offer(&performance, &owned, &mut world.resource_mut::<GameRng>());
    world.insert_resource(Tribute {
        offer,
        chosen: None,
    });
}

fn offer_tribute_for_victory(world: &mut World) {
    offer_tribute(world, true);
}

fn offer_tribute_for_defeat(world: &mut World) {
    offer_tribute(world, false);
}

fn dismiss_tribute(mut tribute: ResMut<Tribute>) {
    if *tribute != Tribute::default() {
        *tribute = Tribute::default();
    }
}

fn choose_relic(world: &mut World) {
    let choices: Vec<ChooseRelic> = world
        .resource_mut::<Messages<ChooseRelic>>()
        .drain()
        .collect();
    for ChooseRelic(relic) in choices {
        let tribute = world.resource::<Tribute>();
        if !tribute.pending() || !tribute.offer.contains(&relic) {
            continue;
        }
        world.resource_mut::<Tribute>().chosen = Some(relic);
        world.resource_mut::<Profile>().gain_relic(relic);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::buildings::{Building, BuildingKind};
    use crate::core::sim::Sim;
    use crate::units::combat::Health;

    fn offer_with(owned: &[RelicId], seed: u64) -> Vec<RelicId> {
        let mut rng = GameRng::seeded(seed);
        tribute_offer(&RunPerformance::default(), owned, &mut rng)
    }

    #[test]
    fn offer_has_three_distinct_relics_never_owned() {
        let owned = [RelicId::Mill];
        for seed in 0..50 {
            let offer = offer_with(&owned, seed);
            assert_eq!(offer.len(), TRIBUTE_SIZE);
            assert!(!offer.contains(&RelicId::Mill));
            for relic in &offer {
                assert_eq!(offer.iter().filter(|r| *r == relic).count(), 1);
            }
        }
    }

    #[test]
    fn every_unowned_relic_can_be_offered() {
        let seen: Vec<RelicId> = (0..50).flat_map(|seed| offer_with(&[], seed)).collect();
        assert!(RelicId::ALL.iter().all(|relic| seen.contains(relic)));
    }

    #[test]
    fn offer_shrinks_when_few_relics_are_left_and_is_empty_when_all_are_owned() {
        let owned = &RelicId::ALL[..RelicId::ALL.len() - 2];
        let mut offer = offer_with(owned, 7);
        offer.sort_by_key(|relic| relic.key());
        let mut left = RelicId::ALL[RelicId::ALL.len() - 2..].to_vec();
        left.sort_by_key(|relic| relic.key());
        assert_eq!(offer, left);
        assert!(offer_with(&RelicId::ALL, 7).is_empty());
    }

    #[test]
    fn performance_counts_the_rounds_won_and_the_victory() {
        assert_eq!(
            run_performance(6, false),
            RunPerformance {
                rounds_won: 5,
                victory: false,
                crest: 0,
            }
        );
        assert!(run_performance(15, true).victory);
    }

    fn lose_the_run(sim: &mut Sim) {
        let castle = sim
            .world_mut()
            .query::<(Entity, &Building)>()
            .iter(sim.world())
            .find(|(_, building)| building.kind == BuildingKind::Castle)
            .map(|(entity, _)| entity)
            .unwrap();
        sim.edit::<Health>(castle, |health| health.current = 0.0);
        sim.run_secs(0.1);
    }

    #[test]
    fn defeat_offers_a_tribute_and_the_choice_enters_the_profile() {
        let mut sim = Sim::new_run();
        sim.step();
        lose_the_run(&mut sim);
        let tribute = sim.resource::<Tribute>();
        assert!(tribute.pending());
        assert_eq!(tribute.offer.len(), TRIBUTE_SIZE);
        let picked = tribute.offer[1];
        let other = tribute.offer[0];
        sim.world_mut().write_message(ChooseRelic(picked));
        sim.step();
        sim.world_mut().write_message(ChooseRelic(other));
        sim.step();
        assert_eq!(sim.resource::<Profile>().relics, vec![picked]);
        let tribute = sim.resource::<Tribute>();
        assert_eq!(tribute.chosen, Some(picked));
        assert!(!tribute.pending());
    }

    #[test]
    fn victory_offers_a_tribute_too() {
        let mut sim = Sim::new_run();
        sim.step();
        sim.world_mut()
            .resource_mut::<NextState<RunPhase>>()
            .set(RunPhase::Victory);
        sim.step();
        assert!(sim.resource::<Tribute>().pending());
    }

    #[test]
    fn relics_outside_the_offer_cannot_be_taken() {
        let mut sim = Sim::new_run();
        sim.step();
        lose_the_run(&mut sim);
        let outside = RelicId::ALL
            .into_iter()
            .find(|relic| !sim.resource::<Tribute>().offer.contains(relic))
            .unwrap();
        sim.world_mut().write_message(ChooseRelic(outside));
        sim.step();
        assert!(sim.resource::<Profile>().relics.is_empty());
        assert!(sim.resource::<Tribute>().pending());
    }

    #[test]
    fn tribute_is_skipped_when_every_relic_is_owned() {
        let mut sim = Sim::new_run();
        sim.world_mut().resource_mut::<Profile>().relics = RelicId::ALL.to_vec();
        sim.step();
        lose_the_run(&mut sim);
        let tribute = sim.resource::<Tribute>();
        assert!(tribute.offer.is_empty());
        assert!(!tribute.pending());
    }

    #[test]
    fn returning_to_the_council_clears_the_tribute() {
        let mut sim = Sim::new_run();
        sim.step();
        lose_the_run(&mut sim);
        sim.world_mut()
            .write_message(crate::rounds::restart::RestartRun);
        sim.step();
        sim.step();
        assert_eq!(sim.resource::<Tribute>(), Tribute::default());
    }
}
