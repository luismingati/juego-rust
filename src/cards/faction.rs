use bevy::prelude::*;

use crate::board::Board;
use crate::cards::archetypes::archetype_weight;
use crate::cards::decrees::Decrees;
use crate::cards::effects::PlayerCards;
use crate::cards::fusions::Fusion;
use crate::cards::hand::{Hand, castle_wounded};
use crate::cards::seals::Card;
use crate::cards::{CardId, Kingdom, Rarity, catalog, playable_somewhere};
use crate::core::balance::Balance;
use crate::core::rng::GameRng;
use crate::meta::loadout::RunLoadout;
use crate::rounds::enemy_choice::{
    EnemyChoice, FactionReward, deliver_reward, offer_factions, reward_times,
};
use crate::rounds::restart::RunSetup;
use crate::rounds::{BattleEnded, BattleOutcome, RoundState, RunPhase};
use crate::units::Faction;
use crate::units::combat::Health;

pub struct FactionCardsPlugin;

impl Plugin for FactionCardsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FactionCards>()
            .add_systems(RunSetup, forget_faction_cards)
            .add_systems(
                OnEnter(RunPhase::Spoils),
                earn_faction_card.before(offer_factions),
            )
            .add_systems(
                OnEnter(RunPhase::Planning),
                deliver_faction_card.after(deliver_reward),
            );
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FactionCardBalance {
    pub chance_by_traits: [f32; 3],
}

impl Default for FactionCardBalance {
    fn default() -> Self {
        Self {
            chance_by_traits: [0.25, 0.5, 1.0],
        }
    }
}

#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct FactionCards {
    offered: Vec<CardId>,
    pub earned: Option<Faction>,
}

impl FactionCards {
    pub fn already_offered(&self, card: CardId) -> bool {
        self.offered.contains(&card)
    }

    pub fn left_in_cycle(&self, useful: &[CardId]) -> Vec<CardId> {
        let left: Vec<CardId> = useful
            .iter()
            .copied()
            .filter(|card| !self.already_offered(*card))
            .collect();
        if left.is_empty() {
            useful.to_vec()
        } else {
            left
        }
    }

    pub fn mark_offered(&mut self, card: CardId, set: &[CardId], useful: &[CardId]) {
        if self.already_offered(card) {
            self.restart_cycle(set);
        }
        self.offered.push(card);
        if useful.iter().all(|card| self.already_offered(*card)) {
            self.restart_cycle(set);
        }
    }

    fn restart_cycle(&mut self, set: &[CardId]) {
        self.offered.retain(|card| !set.contains(card));
    }
}

pub fn faction_set(faction: Faction) -> Vec<CardId> {
    catalog()
        .iter()
        .filter(|def| def.faction == Some(faction))
        .map(|def| def.id)
        .collect()
}

pub fn faction_card_chance(traits: usize, balance: &FactionCardBalance) -> f32 {
    let last = balance.chance_by_traits.len() - 1;
    balance.chance_by_traits[traits.min(last)]
}

pub fn with_faction_card(hand: &[Card], card: Card, rares_due: usize) -> Option<Vec<Card>> {
    let is_rare = |held: &Card| held.id.def().rarity == Rarity::Rare;
    let rares_are_due = hand.iter().filter(|held| is_rare(held)).count() <= rares_due;
    let slot = hand.iter().rposition(|held| {
        Fusion::of_card(held.id).is_none() && !(rares_are_due && is_rare(held))
    })?;
    let mut dealt = hand.to_vec();
    dealt[slot] = card;
    Some(dealt)
}

fn forget_faction_cards(mut faction_cards: ResMut<FactionCards>) {
    *faction_cards = FactionCards::default();
}

fn earn_faction_card(
    balance: Res<Balance>,
    round: Res<RoundState>,
    choice: Res<EnemyChoice>,
    mut ended: MessageReader<BattleEnded>,
    mut rng: ResMut<GameRng>,
    mut faction_cards: ResMut<FactionCards>,
) {
    let cleared = ended
        .read()
        .any(|ended| ended.outcome == BattleOutcome::WaveDefeated && ended.round == round.round);
    let Some(option) = choice.chosen_for(round.round).filter(|_| cleared) else {
        return;
    };
    if faction_set(option.faction).is_empty() {
        return;
    }
    let chance = faction_card_chance(option.traits.len(), &balance.cards.faction);
    if rng.next_f32() < chance {
        faction_cards.earned = Some(option.faction);
    }
}

#[allow(clippy::too_many_arguments)]
fn deliver_faction_card(
    balance: Res<Balance>,
    loadout: Res<RunLoadout>,
    round: Res<RoundState>,
    choice: Res<EnemyChoice>,
    board: Res<Board>,
    decrees: Res<Decrees>,
    cards: Res<PlayerCards>,
    buildings: Query<(&crate::buildings::Building, &Health)>,
    mut rng: ResMut<GameRng>,
    mut hand: ResMut<Hand>,
    mut faction_cards: ResMut<FactionCards>,
) {
    let Some(faction) = faction_cards.earned.take() else {
        return;
    };
    let kingdom = Kingdom {
        board: &board,
        collection: &cards.collection,
        decrees: &decrees,
        castle_wounded: castle_wounded(buildings.iter()),
    };
    let set = faction_set(faction);
    let useful: Vec<CardId> = set
        .iter()
        .copied()
        .filter(|card| playable_somewhere(*card, &kingdom).is_ok())
        .collect();
    let pool = faction_cards.left_in_cycle(&useful);
    let owned = kingdom.archetypes();
    let weights: Vec<f32> = pool
        .iter()
        .map(|card| archetype_weight(*card, owned, &balance.cards))
        .collect();
    let Some(card) = rng.weighted_index(&weights).map(|picked| pool[picked]) else {
        return;
    };
    let rares_due = match choice.chosen_for(round.round).map(|option| option.reward) {
        Some(FactionReward::RareCard) => reward_times(&loadout, &balance.omens) as usize,
        _ => 0,
    };
    let held: Vec<Card> = hand.cards().collect();
    if let Some(dealt) = with_faction_card(&held, card.into(), rares_due) {
        hand.slots = dealt.into_iter().map(Some).collect();
        faction_cards.mark_offered(card, &set, &useful);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::hand::RerollHand;
    use crate::cards::reserve::{Reserve, StashCard};
    use crate::core::sim::Sim;
    use crate::economy::Treasury;
    use crate::meta::omens::Omen;
    use crate::rounds::enemy_choice::ChooseFaction;
    use crate::rounds::traits::{WaveTrait, WaveTraits};
    use crate::rounds::{StartBattle, WaveEnemy};

    const A: CardId = CardId::Forge;
    const B: CardId = CardId::Wall;
    const C: CardId = CardId::Altar;

    fn offered(cards: &[CardId]) -> FactionCards {
        FactionCards {
            offered: cards.to_vec(),
            earned: None,
        }
    }

    #[test]
    fn more_traits_make_the_faction_card_likelier() {
        let balance = FactionCardBalance::default();
        let chances: Vec<f32> = (0..5)
            .map(|traits| faction_card_chance(traits, &balance))
            .collect();
        assert_eq!(chances, [0.25, 0.5, 1.0, 1.0, 1.0]);
    }

    #[test]
    fn a_card_returns_only_after_every_useful_one_was_offered() {
        for set in [vec![A], vec![A, B], vec![A, B, C]] {
            let mut cards = FactionCards::default();
            for _ in 0..3 {
                let mut seen = Vec::new();
                for _ in 0..set.len() {
                    let next = cards.left_in_cycle(&set)[0];
                    assert!(!seen.contains(&next));
                    cards.mark_offered(next, &set, &set);
                    seen.push(next);
                }
                assert!(set.iter().all(|card| !cards.already_offered(*card)));
            }
        }
    }

    #[test]
    fn a_useless_card_neither_comes_nor_holds_the_cycle() {
        let set = [A, B, C];
        let mut cards = offered(&[A]);
        assert_eq!(cards.left_in_cycle(&[A, B]), [B]);
        cards.mark_offered(B, &set, &[A, B]);
        assert_eq!(cards.left_in_cycle(&set), set);
        let stuck = offered(&[A]);
        assert_eq!(stuck.left_in_cycle(&[A]), [A]);
        assert!(stuck.left_in_cycle(&[]).is_empty());
    }

    #[test]
    fn restarting_a_cycle_forgets_only_that_faction() {
        let mut cards = offered(&[C]);
        cards.mark_offered(A, &[A], &[A]);
        assert!(cards.already_offered(C) && !cards.already_offered(A));
    }

    #[test]
    fn faction_cards_are_only_dealt_by_their_faction() {
        for def in catalog() {
            let expected = def
                .faction
                .is_some_and(|faction| faction_set(faction).contains(&def.id));
            assert_eq!(expected, def.faction.is_some());
        }
        assert!(faction_set(Faction::Black).is_empty());
        assert_eq!(CardId::Pension.def().faction, Some(Faction::Yellow));
    }

    fn hand(cards: &[CardId]) -> Vec<Card> {
        cards.iter().copied().map(Card::from).collect()
    }

    #[test]
    fn the_faction_card_takes_an_ordinary_slot() {
        let pension = Card::from(CardId::Pension);
        let swap = |cards: &[CardId], rares| with_faction_card(&hand(cards), pension, rares);
        let legendary = [CardId::Tower, CardId::Forge, CardId::Inferno];
        assert_eq!(
            swap(&legendary, 0).unwrap(),
            hand(&[CardId::Tower, CardId::Pension, CardId::Inferno])
        );
        let rare = [CardId::Tower, CardId::Forge, CardId::Market];
        assert_eq!(
            swap(&rare, 1).unwrap(),
            hand(&[CardId::Tower, CardId::Pension, CardId::Market])
        );
        assert_eq!(
            swap(&rare, 0).unwrap(),
            hand(&[CardId::Tower, CardId::Forge, CardId::Pension])
        );
        let two_rares = [CardId::Market, CardId::Tower, CardId::Arena];
        assert_eq!(
            swap(&two_rares, 1).unwrap(),
            hand(&[CardId::Market, CardId::Tower, CardId::Pension])
        );
        assert_eq!(
            swap(&two_rares, 2).unwrap(),
            hand(&[CardId::Market, CardId::Pension, CardId::Arena])
        );
        assert_eq!(swap(&[CardId::Inferno], 0), None);
    }

    fn phase(sim: &Sim) -> RunPhase {
        *sim.world().resource::<State<RunPhase>>().get()
    }

    fn send<M: Message>(sim: &mut Sim, message: M) {
        sim.world_mut().write_message(message);
        sim.step();
        sim.step();
    }

    fn yellow_day(traits: &[WaveTrait], reward: FactionReward) -> Sim {
        let mut sim = Sim::build(crate::game::Scenario::NewRun, |b| b.castle.max_health = 1e6);
        sim.step();
        sim.close_the_court();
        sim.world_mut().resource_mut::<RoundState>().round = 6;
        end_battle(&mut sim, 0);
        let mut choice = sim.world_mut().resource_mut::<EnemyChoice>();
        for option in &mut choice.options {
            option.faction = Faction::Yellow;
            option.reward = FactionReward::Gold(1);
            option.traits = traits
                .iter()
                .fold(WaveTraits::NONE, |all, wave_trait| all.with(*wave_trait));
        }
        next_day(&mut sim, reward);
        sim
    }

    fn next_day(sim: &mut Sim, reward: FactionReward) {
        let mut choice = sim.world_mut().resource_mut::<EnemyChoice>();
        choice.options[0].reward = reward;
        sim.world_mut().write_message(ChooseFaction { option: 0 });
        assert!(sim.run_until(1.0, |sim| phase(sim) == RunPhase::Planning));
        sim.step();
    }

    fn end_battle(sim: &mut Sim, won: bool) {
        if won {
            sim.hold_the_line();
        }
        sim.world_mut().write_message(StartBattle);
        assert!(sim.run_until(20.0, |sim| {
            let wave: Vec<Entity> = sim
                .world_mut()
                .query_filtered::<Entity, With<WaveEnemy>>()
                .iter(sim.world())
                .collect();
            for enemy in wave {
                sim.edit::<Health>(enemy, |h| h.current = 0.0);
            }
            phase(sim) == RunPhase::Spoils
        }));
        sim.step();
    }

    const TWO_TRAITS: [WaveTrait; 2] = [WaveTrait::Swift, WaveTrait::Profane];

    fn dealt(sim: &Sim) -> Vec<CardId> {
        sim.resource::<Hand>().cards().map(|card| card.id).collect()
    }

    #[test]
    fn beating_two_traits_always_brings_a_card_of_that_faction() {
        let mut sim = yellow_day(&TWO_TRAITS, FactionReward::Gold(1));
        let before = dealt(&sim).len();
        assert!(!dealt(&sim).contains(&CardId::Pension));
        end_battle(&mut sim, true);
        next_day(&mut sim, FactionReward::RareCard);
        let hand = dealt(&sim);
        assert!(hand.contains(&CardId::Pension), "{hand:?}");
        assert_eq!(hand.len(), before);
        assert!(hand.iter().any(|card| card.def().rarity == Rarity::Rare));
    }

    #[test]
    fn blindfolded_the_rares_come_twice_and_the_faction_card_once() {
        let mut sim = yellow_day(&TWO_TRAITS, FactionReward::Gold(1));
        sim.world_mut().resource_mut::<RunLoadout>().omen = Some(Omen::Blindfold);
        end_battle(&mut sim, true);
        next_day(&mut sim, FactionReward::RareCard);
        let hand = dealt(&sim);
        let count =
            |wanted: &dyn Fn(CardId) -> bool| hand.iter().filter(|card| wanted(**card)).count();
        assert_eq!(count(&|card| card.def().faction.is_some()), 1, "{hand:?}");
        assert_eq!(
            count(&|card| card.def().rarity == Rarity::Rare),
            2,
            "{hand:?}"
        );
    }

    #[test]
    fn a_leak_brings_no_faction_card() {
        let mut sim = yellow_day(&TWO_TRAITS, FactionReward::Gold(1));
        sim.world_mut().write_message(StartBattle);
        assert!(sim.run_until(20.0, |sim| phase(sim) == RunPhase::Spoils));
        assert!(sim.resource::<RoundState>().last_leak > 0.0);
        next_day(&mut sim, FactionReward::Gold(1));
        assert!(!dealt(&sim).contains(&CardId::Pension));
    }

    fn with_a_pension() -> Sim {
        let mut sim = yellow_day(&TWO_TRAITS, FactionReward::Gold(1));
        end_battle(&mut sim, true);
        next_day(&mut sim, FactionReward::Gold(1));
        assert!(dealt(&sim).contains(&CardId::Pension));
        sim
    }

    #[test]
    fn changing_the_hand_loses_the_faction_card() {
        let mut sim = with_a_pension();
        sim.world_mut().resource_mut::<Treasury>().gold = 1000;
        for _ in 0..20 {
            send(&mut sim, RerollHand);
            assert!(!dealt(&sim).contains(&CardId::Pension));
        }
    }

    #[test]
    fn the_reserve_keeps_the_faction_card() {
        let mut sim = with_a_pension();
        let slot_in_hand = dealt(&sim)
            .iter()
            .position(|card| *card == CardId::Pension)
            .unwrap();
        send(
            &mut sim,
            StashCard {
                slot_in_hand,
                space: 0,
            },
        );
        end_battle(&mut sim, true);
        next_day(&mut sim, FactionReward::Gold(1));
        assert!(sim.resource::<Reserve>().holds(CardId::Pension));
    }
}
