use bevy::prelude::*;

use crate::board::Lot;
use crate::cards::CardId;
use crate::cards::effects::PlayerCards;
use crate::cards::gates::CardOrders;
use crate::cards::hand::{CardPlayed, Hand, Kingdoms, reroll_hand};
use crate::cards::powers::replace_power;
use crate::cards::seals::{Card, Seal};
use crate::core::balance::Balance;
use crate::economy::Treasury;
use crate::game::GameSet;
use crate::rounds::RunPhase;
use crate::rounds::decisions::PlanningOrders;

pub struct ReservePlugin;

impl Plugin for ReservePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Reserve>()
            .add_message::<StashCard>()
            .add_message::<PlayReserved>()
            .add_message::<ReplacePowerWithReserved>()
            .add_systems(
                FixedUpdate,
                (stash_cards, play_reserved, replace_power_with_reserved)
                    .chain()
                    .after(reroll_hand)
                    .in_set(GameSet::Orders)
                    .run_if(in_state(RunPhase::Planning)),
            );
    }
}

#[derive(Resource, Clone, Debug, PartialEq, Eq)]
pub struct Reserve {
    spaces: Vec<Option<Card>>,
}

impl Default for Reserve {
    fn default() -> Self {
        Self { spaces: vec![None] }
    }
}

impl Reserve {
    pub fn holding<C: Into<Card> + Copy>(spaces: &[Option<C>]) -> Self {
        Self {
            spaces: spaces.iter().map(|held| held.map(Into::into)).collect(),
        }
    }

    pub fn spaces(&self) -> &[Option<Card>] {
        &self.spaces
    }

    pub fn card(&self, space: usize) -> Option<Card> {
        self.spaces.get(space).copied().flatten()
    }

    pub fn holds(&self, card: CardId) -> bool {
        self.spaces.iter().flatten().any(|held| held.id == card)
    }

    pub fn open_space(&mut self) {
        self.spaces.push(None);
    }

    pub fn reseal(&mut self, space: usize, seal: Seal) {
        if let Some(Some(held)) = self.spaces.get_mut(space) {
            held.seal = Some(seal);
        }
    }

    fn clear(&mut self, space: usize) {
        if let Some(held) = self.spaces.get_mut(space) {
            *held = None;
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardSource {
    Hand(usize),
    Reserve(usize),
}

impl CardSource {
    pub fn card(self, hand: &Hand, reserve: &Reserve) -> Option<Card> {
        match self {
            CardSource::Hand(slot) => hand.card(slot),
            CardSource::Reserve(space) => reserve.card(space),
        }
    }

    pub fn spend(self, hand: &mut Hand, reserve: &mut Reserve) {
        match self {
            CardSource::Hand(slot) => hand.slots[slot] = None,
            CardSource::Reserve(space) => reserve.clear(space),
        }
    }
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct StashCard {
    pub slot_in_hand: usize,
    pub space: usize,
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlayReserved {
    pub space: usize,
    pub lot: Option<Lot>,
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReplacePowerWithReserved {
    pub space: usize,
    pub discard: usize,
}

pub fn stash(hand: &mut Hand, reserve: &mut Reserve, slot_in_hand: usize, space: usize) -> bool {
    let (Some(card), Some(held)) = (hand.card(slot_in_hand), reserve.spaces.get_mut(space)) else {
        return false;
    };
    hand.slots[slot_in_hand] = held.replace(card);
    true
}

fn stash_cards(
    mut requests: PlanningOrders<StashCard>,
    mut hand: ResMut<Hand>,
    mut reserve: ResMut<Reserve>,
) {
    for &StashCard {
        slot_in_hand,
        space,
    } in requests.read()
    {
        stash(&mut hand, &mut reserve, slot_in_hand, space);
    }
}

fn play_reserved(
    balance: Res<Balance>,
    mut requests: CardOrders<PlayReserved>,
    mut reserve: ResMut<Reserve>,
    mut kingdoms: Kingdoms,
    mut played: MessageWriter<CardPlayed>,
) {
    for &PlayReserved { space, lot } in requests.read() {
        let Some(card) = reserve.card(space) else {
            continue;
        };
        if !kingdoms.play(card, lot, &balance) {
            continue;
        }
        reserve.clear(space);
        played.write(CardPlayed { card, lot });
    }
}

fn replace_power_with_reserved(
    balance: Res<Balance>,
    mut requests: CardOrders<ReplacePowerWithReserved>,
    mut reserve: ResMut<Reserve>,
    mut cards: ResMut<PlayerCards>,
    mut treasury: ResMut<Treasury>,
    mut played: MessageWriter<CardPlayed>,
) {
    for &ReplacePowerWithReserved { space, discard } in requests.read() {
        let Some(card) = reserve.card(space) else {
            continue;
        };
        if !replace_power(card, discard, &mut cards, &mut treasury, &balance.cards) {
            continue;
        }
        reserve.clear(space);
        played.write(CardPlayed { card, lot: None });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hand(cards: &[CardId]) -> Hand {
        Hand::dealt(cards.to_vec())
    }

    #[test]
    fn stashing_moves_the_card_out_of_the_hand_into_the_empty_reserve() {
        let mut hand = hand(&[CardId::Tower, CardId::Forge]);
        let mut reserve = Reserve::default();
        assert!(stash(&mut hand, &mut reserve, 1, 0));
        assert_eq!(reserve.card(0), Some(CardId::Forge.into()));
        assert_eq!(hand.slots, vec![Some(CardId::Tower.into()), None]);
    }

    #[test]
    fn stashing_into_a_full_reserve_swaps_the_two_cards() {
        let mut hand = hand(&[CardId::Tower, CardId::Forge]);
        let mut reserve = Reserve::holding(&[Some(CardId::Market)]);
        assert!(stash(&mut hand, &mut reserve, 0, 0));
        assert_eq!(reserve.card(0), Some(CardId::Tower.into()));
        assert_eq!(
            hand.slots,
            vec![Some(CardId::Market.into()), Some(CardId::Forge.into())]
        );
    }

    #[test]
    fn each_space_keeps_its_own_card_and_a_missing_space_keeps_none() {
        let mut hand = hand(&[CardId::Tower, CardId::Forge]);
        let mut reserve = Reserve::holding(&[Some(CardId::Market), None]);
        assert!(stash(&mut hand, &mut reserve, 0, 1));
        assert!(!stash(&mut hand, &mut reserve, 1, 2));
        assert_eq!(
            reserve.spaces(),
            [Some(CardId::Market.into()), Some(CardId::Tower.into())]
        );
        assert_eq!(hand.slots, vec![None, Some(CardId::Forge.into())]);
    }

    #[test]
    fn an_empty_or_missing_slot_stashes_nothing() {
        let mut hand = Hand {
            slots: vec![None, Some(CardId::Forge.into())],
            ..default()
        };
        let before = hand.clone();
        let mut reserve = Reserve::holding(&[Some(CardId::Market)]);
        assert!(!stash(&mut hand, &mut reserve, 0, 0));
        assert!(!stash(&mut hand, &mut reserve, 7, 0));
        assert_eq!(reserve.card(0), Some(CardId::Market.into()));
        assert_eq!(hand, before);
    }

    mod run {
        use super::*;
        use bevy::ecs::message::Messages;

        use crate::board::{Board, Construction, ConstructionKind, Lot};
        use crate::buildings::works::{BuyWork, Work};
        use crate::cards::decrees::{Decree, Decrees};
        use crate::cards::effects::PlayerCards;
        use crate::cards::fusions::{Fusion, FusionRecord};
        use crate::cards::hand::{PlayCard, RerollHand};
        use crate::cards::seals::{Landing, Seal};
        use crate::cards::{HAND_SIZE, card_price};
        use crate::core::balance::Balance;
        use crate::core::sim::Sim;
        use crate::economy::Treasury;
        use crate::game::Scenario;
        use crate::rounds::enemy_choice::ChooseFaction;
        use crate::rounds::restart::RestartRun;
        use crate::rounds::{RunPhase, StartBattle, WaveEnemy};
        use crate::units::combat::Health;

        pub fn planning() -> Sim {
            let mut sim = Sim::new_run();
            sim.step();
            sim.close_the_court();
            set_gold(&mut sim, 10_000);
            sim
        }

        pub fn set_gold(sim: &mut Sim, gold: u32) {
            sim.world_mut().resource_mut::<Treasury>().gold = gold;
        }

        pub fn gold(sim: &Sim) -> u32 {
            sim.resource::<Treasury>().gold
        }

        fn phase(sim: &Sim) -> RunPhase {
            *sim.world().resource::<State<RunPhase>>().get()
        }

        pub fn send<M: Message>(sim: &mut Sim, message: M) {
            sim.world_mut().write_message(message);
            sim.step();
            sim.step();
        }

        pub fn give_hand(sim: &mut Sim, cards: &[CardId]) {
            *sim.world_mut().resource_mut::<Hand>() = Hand::dealt(cards.to_vec());
        }

        pub fn stash_slot(sim: &mut Sim, slot_in_hand: usize) {
            stash_in(sim, slot_in_hand, 0);
        }

        fn stash_in(sim: &mut Sim, slot_in_hand: usize, space: usize) {
            send(
                sim,
                StashCard {
                    slot_in_hand,
                    space,
                },
            );
        }

        pub fn reserved(sim: &Sim) -> Option<Card> {
            sim.resource::<Reserve>().card(0)
        }

        pub fn next_planning(sim: &mut Sim) {
            send(sim, StartBattle);
            assert_eq!(phase(sim), RunPhase::Battle);
            let cleared = sim.run_until(120.0, |sim| {
                let enemies: Vec<Entity> = sim
                    .world_mut()
                    .query_filtered::<Entity, With<WaveEnemy>>()
                    .iter(sim.world())
                    .collect();
                for enemy in enemies {
                    sim.edit::<Health>(enemy, |health| health.current = 0.0);
                }
                phase(sim) == RunPhase::Spoils
            });
            assert!(cleared);
            sim.world_mut().write_message(ChooseFaction { option: 0 });
            assert!(sim.run_until(2.0, |sim| phase(sim) == RunPhase::Planning));
            set_gold(sim, 10_000);
        }

        #[test]
        fn the_reserve_starts_empty() {
            assert_eq!(reserved(&planning()), None);
        }

        #[test]
        fn a_stashed_card_is_still_in_the_reserve_in_the_next_planning() {
            let mut sim = planning();
            give_hand(&mut sim, &[CardId::Tower, CardId::Forge, CardId::Market]);
            let before = gold(&sim);
            stash_slot(&mut sim, 1);
            assert_eq!(reserved(&sim), Some(CardId::Forge.into()));
            assert_eq!(gold(&sim), before);
            assert_eq!(
                sim.resource::<Hand>().slots,
                vec![
                    Some(CardId::Tower.into()),
                    None,
                    Some(CardId::Market.into())
                ]
            );
            next_planning(&mut sim);
            assert_eq!(reserved(&sim), Some(CardId::Forge.into()));
            assert_eq!(sim.resource::<Hand>().cards().count(), HAND_SIZE);
        }

        #[test]
        fn a_sealed_card_crosses_the_battle_and_comes_back_with_its_seal() {
            let mut sim = planning();
            let leased = Card::sealed(CardId::Tower, Seal::Leased);
            *sim.world_mut().resource_mut::<Hand>() = Hand::dealt(vec![leased]);
            stash_slot(&mut sim, 0);
            next_planning(&mut sim);
            assert_eq!(reserved(&sim), Some(leased));
            give_hand(&mut sim, &[CardId::Forge]);
            stash_slot(&mut sim, 0);
            assert_eq!(sim.resource::<Hand>().card(0), Some(leased));
            assert_eq!(reserved(&sim), Some(CardId::Forge.into()));
        }

        #[test]
        fn a_sealed_card_is_played_from_the_reserve_with_its_price_and_announced_with_its_seal() {
            let mut sim = planning();
            let leased = Card::sealed(CardId::Tower, Seal::Leased);
            sim.world_mut()
                .insert_resource(Reserve::holding(&[Some(leased)]));
            let before = gold(&sim);
            let mut cursor = sim
                .world()
                .resource::<Messages<CardPlayed>>()
                .get_cursor_current();
            send(
                &mut sim,
                PlayReserved {
                    space: 0,
                    lot: Some(Lot::new(0, 0)),
                },
            );
            let price = price(&sim, CardId::Tower).div_ceil(3);
            assert_eq!(gold(&sim), before - price);
            let played: Vec<Card> = cursor
                .read(sim.world().resource::<Messages<CardPlayed>>())
                .map(|played| played.card)
                .collect();
            assert_eq!(played, [leased]);
        }

        #[test]
        fn rerolling_the_hand_leaves_the_reserve_alone() {
            let mut sim = planning();
            give_hand(&mut sim, &[CardId::Tower, CardId::Forge, CardId::Market]);
            stash_slot(&mut sim, 0);
            send(&mut sim, RerollHand);
            assert_eq!(sim.resource::<Hand>().rerolls, 1);
            assert_eq!(reserved(&sim), Some(CardId::Tower.into()));
        }

        #[test]
        fn stashing_with_a_full_reserve_swaps_the_two_cards() {
            let mut sim = planning();
            give_hand(&mut sim, &[CardId::Tower, CardId::Forge, CardId::Market]);
            stash_slot(&mut sim, 0);
            stash_slot(&mut sim, 2);
            assert_eq!(reserved(&sim), Some(CardId::Market.into()));
            assert_eq!(
                sim.resource::<Hand>().slots,
                vec![None, Some(CardId::Forge.into()), Some(CardId::Tower.into())]
            );
        }

        #[test]
        fn stashing_is_refused_outside_the_planning() {
            let mut sim = planning();
            give_hand(&mut sim, &[CardId::Tower]);
            send(&mut sim, StartBattle);
            give_hand(&mut sim, &[CardId::Forge]);
            stash_slot(&mut sim, 0);
            assert_eq!(reserved(&sim), None);
        }

        #[test]
        fn a_new_run_starts_with_the_reserve_empty() {
            let mut sim = planning();
            give_hand(&mut sim, &[CardId::Tower]);
            stash_slot(&mut sim, 0);
            send(&mut sim, RestartRun);
            sim.begin_run();
            assert_eq!(reserved(&sim), None);
        }

        fn spaces(sim: &Sim) -> Vec<Option<CardId>> {
            let reserve = sim.resource::<Reserve>();
            let ids = reserve.spaces().iter().map(|held| held.map(|card| card.id));
            ids.collect()
        }

        #[test]
        fn the_second_reserve_opens_another_space_and_the_player_picks_where_to_stash() {
            let mut sim = planning();
            give_hand(&mut sim, &[CardId::Tower, CardId::Forge, CardId::Market]);
            stash_in(&mut sim, 0, 1);
            assert_eq!(spaces(&sim), [None]);
            send(&mut sim, BuyWork(Work::SecondReserve));
            assert_eq!(spaces(&sim), [None, None]);
            stash_in(&mut sim, 0, 1);
            stash_in(&mut sim, 1, 0);
            assert_eq!(spaces(&sim), [Some(CardId::Forge), Some(CardId::Tower)]);
            next_planning(&mut sim);
            assert_eq!(spaces(&sim), [Some(CardId::Forge), Some(CardId::Tower)]);
            give_hand(&mut sim, &[CardId::Market]);
            stash_in(&mut sim, 0, 1);
            assert_eq!(spaces(&sim), [Some(CardId::Forge), Some(CardId::Market)]);
            assert_eq!(sim.resource::<Hand>().slots, [Some(CardId::Tower.into())]);
        }

        #[test]
        fn the_second_reserve_keeps_what_was_already_stashed_and_closes_on_a_new_run() {
            let mut sim = planning();
            give_hand(&mut sim, &[CardId::Tower]);
            stash_slot(&mut sim, 0);
            send(&mut sim, BuyWork(Work::SecondReserve));
            assert_eq!(spaces(&sim), [Some(CardId::Tower), None]);
            send(&mut sim, RestartRun);
            sim.begin_run();
            assert_eq!(spaces(&sim), [None]);
        }

        #[test]
        fn playing_from_the_second_space_leaves_the_first_alone() {
            let mut sim = planning();
            send(&mut sim, BuyWork(Work::SecondReserve));
            give_hand(&mut sim, &[CardId::BloodPact, CardId::Tower]);
            stash_in(&mut sim, 0, 0);
            stash_in(&mut sim, 1, 1);
            let lot = Lot::new(0, 0);
            send(
                &mut sim,
                PlayReserved {
                    space: 1,
                    lot: Some(lot),
                },
            );
            assert_eq!(spaces(&sim), [Some(CardId::BloodPact), None]);
            assert_eq!(
                sim.resource::<Board>().construction(lot),
                Some(Construction::new(ConstructionKind::Tower))
            );
        }

        fn reserve(sim: &mut Sim, card: CardId) {
            give_hand(sim, &[card]);
            stash_slot(sim, 0);
            assert_eq!(reserved(sim), Some(card.into()));
        }

        fn price(sim: &Sim, card: CardId) -> u32 {
            card_price(card, Landing::Fresh, &sim.resource::<Balance>().cards)
        }

        #[test]
        fn playing_from_the_reserve_charges_the_price_and_empties_it() {
            let mut sim = planning();
            reserve(&mut sim, CardId::Tower);
            next_planning(&mut sim);
            let lot = Lot::new(0, 0);
            let before = gold(&sim);
            let hand = sim.resource::<Hand>();
            send(
                &mut sim,
                PlayReserved {
                    space: 0,
                    lot: Some(lot),
                },
            );
            assert_eq!(gold(&sim), before - price(&sim, CardId::Tower));
            assert_eq!(reserved(&sim), None);
            assert_eq!(
                sim.resource::<Board>().construction(lot),
                Some(Construction::new(ConstructionKind::Tower))
            );
            assert_eq!(sim.resource::<Hand>(), hand);
        }

        #[test]
        fn a_decree_played_from_the_reserve_is_enacted() {
            let mut sim = planning();
            reserve(&mut sim, CardId::BloodPact);
            send(
                &mut sim,
                PlayReserved {
                    space: 0,
                    lot: None,
                },
            );
            assert_eq!(reserved(&sim), None);
            assert!(sim.resource::<Decrees>().has(Decree::BloodPact));
        }

        #[test]
        fn without_gold_the_play_is_refused_and_the_card_stays_in_the_reserve() {
            let mut sim = planning();
            reserve(&mut sim, CardId::Tower);
            let board = sim.resource::<Board>();
            let before = price(&sim, CardId::Tower) - 1;
            set_gold(&mut sim, before);
            send(
                &mut sim,
                PlayReserved {
                    space: 0,
                    lot: Some(Lot::new(0, 0)),
                },
            );
            assert_eq!(gold(&sim), before);
            assert_eq!(reserved(&sim), Some(CardId::Tower.into()));
            assert_eq!(sim.resource::<Board>(), board);
        }

        #[test]
        fn the_reserve_follows_the_same_lot_rules_as_the_hand() {
            let mut sim = planning();
            reserve(&mut sim, CardId::Tower);
            let center = sim.resource::<Board>().center();
            send(
                &mut sim,
                PlayReserved {
                    space: 0,
                    lot: Some(center),
                },
            );
            send(
                &mut sim,
                PlayReserved {
                    space: 0,
                    lot: None,
                },
            );
            assert_eq!(reserved(&sim), Some(CardId::Tower.into()));
        }

        #[test]
        fn a_reserved_fifth_power_replaces_a_discarded_one() {
            let mut sim = planning();
            give_hand(
                &mut sim,
                &[
                    CardId::ArrowRain,
                    CardId::WarCry,
                    CardId::Wildfire,
                    CardId::DivineHeal,
                ],
            );
            for slot_in_hand in 0..4 {
                send(
                    &mut sim,
                    PlayCard {
                        slot_in_hand,
                        lot: None,
                    },
                );
            }
            reserve(&mut sim, CardId::Explosion);
            send(
                &mut sim,
                PlayReserved {
                    space: 0,
                    lot: None,
                },
            );
            assert_eq!(reserved(&sim), Some(CardId::Explosion.into()));
            let before = gold(&sim);
            send(
                &mut sim,
                ReplacePowerWithReserved {
                    space: 0,
                    discard: 1,
                },
            );
            assert_eq!(reserved(&sim), None);
            assert_eq!(gold(&sim), before - price(&sim, CardId::Explosion));
            let collection = sim.resource::<PlayerCards>().collection;
            assert_eq!(collection.powers()[1].card, CardId::Explosion);
            assert_eq!(collection.power_slot_of(CardId::WarCry), None);
        }

        const GRAVEYARD_LOT: Lot = Lot::new(0, 0);

        fn planning_with_the_legion_reserved() -> Sim {
            let mut sim = Sim::build(Scenario::NewRun, |balance| {
                balance.cards.legendary_return_chance = 1.0;
            });
            sim.step();
            sim.close_the_court();
            set_gold(&mut sim, 10_000);
            give_hand(&mut sim, &[CardId::Graveyard, CardId::ExplosiveDeath]);
            send(
                &mut sim,
                PlayCard {
                    slot_in_hand: 0,
                    lot: Some(GRAVEYARD_LOT),
                },
            );
            send(
                &mut sim,
                PlayCard {
                    slot_in_hand: 1,
                    lot: None,
                },
            );
            next_planning(&mut sim);
            assert_eq!(
                sim.resource::<Hand>().card(HAND_SIZE),
                Some(CardId::MartyrLegion.into())
            );
            stash_slot(&mut sim, HAND_SIZE);
            sim
        }

        #[test]
        fn a_reserved_legendary_is_not_offered_again_and_plays_rounds_later() {
            let mut sim = planning_with_the_legion_reserved();
            for _ in 0..2 {
                send(&mut sim, RerollHand);
                assert_eq!(sim.resource::<Hand>().legendary(), None);
                next_planning(&mut sim);
                assert_eq!(sim.resource::<Hand>().legendary(), None);
                assert_eq!(reserved(&sim), Some(CardId::MartyrLegion.into()));
            }
            send(
                &mut sim,
                PlayReserved {
                    space: 0,
                    lot: Some(GRAVEYARD_LOT),
                },
            );
            assert_eq!(reserved(&sim), None);
            assert_eq!(
                sim.resource::<Board>().legendary(GRAVEYARD_LOT),
                Some(Fusion::MartyrLegion)
            );
            assert!(
                sim.resource::<FusionRecord>()
                    .status(Fusion::MartyrLegion)
                    .played
            );
        }

        #[test]
        fn a_legendary_in_the_second_space_is_not_offered_again() {
            let mut sim = planning_with_the_legion_reserved();
            send(&mut sim, BuyWork(Work::SecondReserve));
            stash_slot(&mut sim, 0);
            stash_in(&mut sim, 0, 1);
            assert_eq!(spaces(&sim)[1], Some(CardId::MartyrLegion));
            send(&mut sim, RerollHand);
            assert_eq!(sim.resource::<Hand>().legendary(), None);
            next_planning(&mut sim);
            assert_eq!(sim.resource::<Hand>().legendary(), None);
        }

        #[test]
        fn a_legendary_swapped_back_into_the_hand_survives_the_reroll() {
            let mut sim = planning_with_the_legion_reserved();
            stash_slot(&mut sim, 0);
            assert_eq!(
                sim.resource::<Hand>().card(0),
                Some(CardId::MartyrLegion.into())
            );
            send(&mut sim, RerollHand);
            let hand = sim.resource::<Hand>();
            let legendaries = hand
                .cards()
                .filter(|card| card.id == CardId::MartyrLegion)
                .count();
            assert_eq!(legendaries, 1);
        }
    }
}
