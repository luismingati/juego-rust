use bevy::ecs::message::Messages;
use bevy::prelude::*;

use crate::core::balance::Balance;
use crate::core::rng::GameRng;
use crate::meta::loadout::RunLoadout;
use crate::meta::profile::Profile;
use crate::meta::relics::{RelicId, RelicRarity};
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

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TributeOdds {
    pub common: f32,
    pub rare: f32,
    pub legendary: f32,
    pub rare_per_round: f32,
    pub legendary_per_round: f32,
    pub rare_on_victory: f32,
    pub legendary_on_victory: f32,
    pub rare_per_crest: f32,
    pub legendary_per_crest: f32,
}

impl Default for TributeOdds {
    fn default() -> Self {
        Self {
            common: 100.0,
            rare: 6.0,
            legendary: 1.0,
            rare_per_round: 3.0,
            legendary_per_round: 0.6,
            rare_on_victory: 25.0,
            legendary_on_victory: 12.0,
            rare_per_crest: 8.0,
            legendary_per_crest: 5.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RelicRarityWeights {
    pub common: f32,
    pub rare: f32,
    pub legendary: f32,
}

impl RelicRarityWeights {
    pub fn of(&self, rarity: RelicRarity) -> f32 {
        match rarity {
            RelicRarity::Common => self.common,
            RelicRarity::Rare => self.rare,
            RelicRarity::Legendary => self.legendary,
        }
    }

    pub fn share(&self, rarity: RelicRarity) -> f32 {
        self.of(rarity) / (self.common + self.rare + self.legendary)
    }
}

pub fn rarity_weights(performance: &RunPerformance, odds: &TributeOdds) -> RelicRarityWeights {
    let rounds = performance.rounds_won as f32;
    let victory = f32::from(u8::from(performance.victory));
    let crest = performance.crest as f32;
    RelicRarityWeights {
        common: odds.common,
        rare: odds.rare
            + rounds * odds.rare_per_round
            + victory * odds.rare_on_victory
            + crest * odds.rare_per_crest,
        legendary: odds.legendary
            + rounds * odds.legendary_per_round
            + victory * odds.legendary_on_victory
            + crest * odds.legendary_per_crest,
    }
}

const RARITIES: [RelicRarity; 3] = [
    RelicRarity::Common,
    RelicRarity::Rare,
    RelicRarity::Legendary,
];

pub fn tribute_offer(
    performance: &RunPerformance,
    owned: &[RelicId],
    odds: &TributeOdds,
    rng: &mut GameRng,
) -> Vec<RelicId> {
    let weights = rarity_weights(performance, odds);
    let mut pool: Vec<RelicId> = RelicId::ALL
        .into_iter()
        .filter(|relic| !owned.contains(relic))
        .collect();
    let mut offer = Vec::new();
    while offer.len() < TRIBUTE_SIZE && !pool.is_empty() {
        let available: Vec<f32> = RARITIES
            .iter()
            .map(
                |rarity| match pool.iter().any(|relic| relic.rarity() == *rarity) {
                    true => weights.of(*rarity),
                    false => 0.0,
                },
            )
            .collect();
        let rarity = rng
            .weighted_index(&available)
            .map_or_else(|| pool[0].rarity(), |index| RARITIES[index]);
        let candidates: Vec<usize> = (0..pool.len())
            .filter(|index| pool[*index].rarity() == rarity)
            .collect();
        let picked = candidates[rng.below(candidates.len())];
        offer.push(pool.swap_remove(picked));
    }
    offer
}

pub fn run_performance(round: u32, victory: bool, crest: u32) -> RunPerformance {
    RunPerformance {
        rounds_won: rounds_survived(round, victory),
        victory,
        crest,
    }
}

fn offer_tribute(world: &mut World, victory: bool) {
    let performance = run_performance(
        world.resource::<RoundState>().round,
        victory,
        world.resource::<RunLoadout>().crest,
    );
    let owned = world.resource::<Profile>().relics.clone();
    let odds = world.resource::<Balance>().relics.tribute;
    let offer = tribute_offer(
        &performance,
        &owned,
        &odds,
        &mut world.resource_mut::<GameRng>(),
    );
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

    const CHAMPION: RunPerformance = RunPerformance {
        rounds_won: 15,
        victory: true,
        crest: 5,
    };

    fn offer_with(owned: &[RelicId], seed: u64) -> Vec<RelicId> {
        let mut rng = GameRng::seeded(seed);
        tribute_offer(&CHAMPION, owned, &TributeOdds::default(), &mut rng)
    }

    fn offered_share(performance: RunPerformance, rarity: RelicRarity) -> f32 {
        let odds = TributeOdds::default();
        let mut rng = GameRng::seeded(9);
        let offers: Vec<RelicId> = (0..400)
            .flat_map(|_| tribute_offer(&performance, &[], &odds, &mut rng))
            .collect();
        let matching = offers.iter().filter(|r| r.rarity() == rarity).count();
        matching as f32 / offers.len() as f32
    }

    #[test]
    fn a_short_run_gives_almost_only_commons() {
        let short = run_performance(2, false, 0);
        let weights = rarity_weights(&short, &TributeOdds::default());
        assert!(weights.share(RelicRarity::Common) > 0.85);
        assert!(weights.share(RelicRarity::Legendary) < 0.03);
        assert!(offered_share(short, RelicRarity::Common) > 0.8);
    }

    #[test]
    fn victory_and_crest_raise_rares_and_legendaries() {
        let odds = TributeOdds::default();
        let lost = rarity_weights(&run_performance(14, false, 0), &odds);
        let won = rarity_weights(&run_performance(15, true, 0), &odds);
        let crested = rarity_weights(
            &RunPerformance {
                crest: 3,
                ..run_performance(15, true, 0)
            },
            &odds,
        );
        for rarity in [RelicRarity::Rare, RelicRarity::Legendary] {
            assert!(won.share(rarity) > lost.share(rarity));
            assert!(crested.share(rarity) > won.share(rarity));
        }
        assert!(won.share(RelicRarity::Common) < 0.6);
        let short = run_performance(2, false, 0);
        assert!(
            offered_share(CHAMPION, RelicRarity::Legendary)
                > offered_share(short, RelicRarity::Legendary) * 4.0
        );
    }

    #[test]
    fn more_rounds_won_mean_better_odds() {
        let odds = TributeOdds::default();
        let early = rarity_weights(&run_performance(3, false, 0), &odds);
        let late = rarity_weights(&run_performance(12, false, 0), &odds);
        assert!(late.share(RelicRarity::Rare) > early.share(RelicRarity::Rare));
        assert!(late.share(RelicRarity::Common) < early.share(RelicRarity::Common));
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
            run_performance(6, false, 0),
            RunPerformance {
                rounds_won: 5,
                victory: false,
                crest: 0,
            }
        );
        assert!(run_performance(15, true, 0).victory);
        assert_eq!(run_performance(15, true, 4).crest, 4);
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
