use bevy::prelude::*;

use crate::board::Lot;
use crate::cards::CardId;
use crate::cards::decree_choice::PlanningOrders;
use crate::cards::effects::PlayerCards;
use crate::cards::hand::{CardPlayed, Hand, Kingdoms, reroll_hand};
use crate::cards::powers::replace_power;
use crate::core::balance::Balance;
use crate::economy::Treasury;
use crate::game::GameSet;
use crate::rounds::RunPhase;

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

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Reserve(pub Option<CardId>);

impl Reserve {
    pub fn card(&self) -> Option<CardId> {
        self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardSource {
    Hand(usize),
    Reserve,
}

impl CardSource {
    pub fn card(self, hand: &Hand, reserve: &Reserve) -> Option<CardId> {
        match self {
            CardSource::Hand(slot) => hand.card(slot),
            CardSource::Reserve => reserve.card(),
        }
    }
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct StashCard {
    pub slot_in_hand: usize,
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlayReserved {
    pub lot: Option<Lot>,
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReplacePowerWithReserved {
    pub discard: usize,
}

pub fn stash(hand: &mut Hand, reserve: &mut Reserve, slot_in_hand: usize) -> bool {
    let Some(card) = hand.card(slot_in_hand) else {
        return false;
    };
    hand.slots[slot_in_hand] = reserve.0.replace(card);
    true
}

fn stash_cards(
    mut requests: PlanningOrders<StashCard>,
    mut hand: ResMut<Hand>,
    mut reserve: ResMut<Reserve>,
) {
    for &StashCard { slot_in_hand } in requests.read() {
        stash(&mut hand, &mut reserve, slot_in_hand);
    }
}

fn play_reserved(
    balance: Res<Balance>,
    mut requests: PlanningOrders<PlayReserved>,
    mut reserve: ResMut<Reserve>,
    mut kingdoms: Kingdoms,
    mut played: MessageWriter<CardPlayed>,
) {
    for &PlayReserved { lot } in requests.read() {
        let Some(card) = reserve.card() else {
            continue;
        };
        if !kingdoms.play(card, lot, &balance) {
            continue;
        }
        reserve.0 = None;
        played.write(CardPlayed { card, lot });
    }
}

fn replace_power_with_reserved(
    balance: Res<Balance>,
    mut requests: PlanningOrders<ReplacePowerWithReserved>,
    mut reserve: ResMut<Reserve>,
    mut cards: ResMut<PlayerCards>,
    mut treasury: ResMut<Treasury>,
    mut played: MessageWriter<CardPlayed>,
) {
    for &ReplacePowerWithReserved { discard } in requests.read() {
        let Some(card) = reserve.card() else {
            continue;
        };
        if !replace_power(card, discard, &mut cards, &mut treasury, &balance.cards) {
            continue;
        }
        reserve.0 = None;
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
        assert!(stash(&mut hand, &mut reserve, 1));
        assert_eq!(reserve.card(), Some(CardId::Forge));
        assert_eq!(hand.slots, vec![Some(CardId::Tower), None]);
    }

    #[test]
    fn stashing_into_a_full_reserve_swaps_the_two_cards() {
        let mut hand = hand(&[CardId::Tower, CardId::Forge]);
        let mut reserve = Reserve(Some(CardId::Market));
        assert!(stash(&mut hand, &mut reserve, 0));
        assert_eq!(reserve.card(), Some(CardId::Tower));
        assert_eq!(hand.slots, vec![Some(CardId::Market), Some(CardId::Forge)]);
    }

    #[test]
    fn an_empty_or_missing_slot_stashes_nothing() {
        let mut hand = Hand {
            slots: vec![None, Some(CardId::Forge)],
            ..default()
        };
        let before = hand.clone();
        let mut reserve = Reserve(Some(CardId::Market));
        assert!(!stash(&mut hand, &mut reserve, 0));
        assert!(!stash(&mut hand, &mut reserve, 7));
        assert_eq!(reserve.card(), Some(CardId::Market));
        assert_eq!(hand, before);
    }

    mod run {
        use super::*;
        use crate::board::{Board, Construction, ConstructionKind, Lot};
        use crate::cards::decrees::{Decree, Decrees};
        use crate::cards::effects::PlayerCards;
        use crate::cards::fusions::{Fusion, FusionRecord};
        use crate::cards::hand::{PlayCard, RerollHand};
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
            send(sim, StashCard { slot_in_hand });
        }

        pub fn reserved(sim: &Sim) -> Option<CardId> {
            sim.resource::<Reserve>().card()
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
            assert_eq!(reserved(&sim), Some(CardId::Forge));
            assert_eq!(gold(&sim), before);
            assert_eq!(
                sim.resource::<Hand>().slots,
                vec![Some(CardId::Tower), None, Some(CardId::Market)]
            );
            next_planning(&mut sim);
            assert_eq!(reserved(&sim), Some(CardId::Forge));
            assert_eq!(sim.resource::<Hand>().cards().count(), HAND_SIZE);
        }

        #[test]
        fn rerolling_the_hand_leaves_the_reserve_alone() {
            let mut sim = planning();
            give_hand(&mut sim, &[CardId::Tower, CardId::Forge, CardId::Market]);
            stash_slot(&mut sim, 0);
            send(&mut sim, RerollHand);
            assert_eq!(sim.resource::<Hand>().rerolls, 1);
            assert_eq!(reserved(&sim), Some(CardId::Tower));
        }

        #[test]
        fn stashing_with_a_full_reserve_swaps_the_two_cards() {
            let mut sim = planning();
            give_hand(&mut sim, &[CardId::Tower, CardId::Forge, CardId::Market]);
            stash_slot(&mut sim, 0);
            stash_slot(&mut sim, 2);
            assert_eq!(reserved(&sim), Some(CardId::Market));
            assert_eq!(
                sim.resource::<Hand>().slots,
                vec![None, Some(CardId::Forge), Some(CardId::Tower)]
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

        fn reserve(sim: &mut Sim, card: CardId) {
            give_hand(sim, &[card]);
            stash_slot(sim, 0);
            assert_eq!(reserved(sim), Some(card));
        }

        fn price(sim: &Sim, card: CardId) -> u32 {
            card_price(card, &sim.resource::<Balance>().cards)
        }

        #[test]
        fn playing_from_the_reserve_charges_the_price_and_empties_it() {
            let mut sim = planning();
            reserve(&mut sim, CardId::Tower);
            next_planning(&mut sim);
            let lot = Lot::new(0, 0);
            let before = gold(&sim);
            let hand = sim.resource::<Hand>();
            send(&mut sim, PlayReserved { lot: Some(lot) });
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
            send(&mut sim, PlayReserved { lot: None });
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
                    lot: Some(Lot::new(0, 0)),
                },
            );
            assert_eq!(gold(&sim), before);
            assert_eq!(reserved(&sim), Some(CardId::Tower));
            assert_eq!(sim.resource::<Board>(), board);
        }

        #[test]
        fn the_reserve_follows_the_same_lot_rules_as_the_hand() {
            let mut sim = planning();
            reserve(&mut sim, CardId::Tower);
            let center = sim.resource::<Board>().center();
            send(&mut sim, PlayReserved { lot: Some(center) });
            send(&mut sim, PlayReserved { lot: None });
            assert_eq!(reserved(&sim), Some(CardId::Tower));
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
            send(&mut sim, PlayReserved { lot: None });
            assert_eq!(reserved(&sim), Some(CardId::Explosion));
            let before = gold(&sim);
            send(&mut sim, ReplacePowerWithReserved { discard: 1 });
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
                Some(CardId::MartyrLegion)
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
                assert_eq!(reserved(&sim), Some(CardId::MartyrLegion));
            }
            send(
                &mut sim,
                PlayReserved {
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
        fn a_legendary_swapped_back_into_the_hand_survives_the_reroll() {
            let mut sim = planning_with_the_legion_reserved();
            stash_slot(&mut sim, 0);
            assert_eq!(sim.resource::<Hand>().card(0), Some(CardId::MartyrLegion));
            send(&mut sim, RerollHand);
            let hand = sim.resource::<Hand>();
            let legendaries = hand
                .cards()
                .filter(|card| *card == CardId::MartyrLegion)
                .count();
            assert_eq!(legendaries, 1);
        }
    }
}
