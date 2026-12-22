use bevy::prelude::*;

use crate::cards::decrees::{Decree, Decrees};
use crate::cards::gates::CardOrders;
use crate::cards::hand::{Hand, reroll_hand};
use crate::cards::reserve::{CardSource, Reserve};
use crate::cards::run_rules::{Checkout, RunRules};
use crate::cards::seals::{Card, Landing, effect_copies};
use crate::cards::{CardId, Refusal};
use crate::core::balance::{Balance, CardBalance};
use crate::game::GameSet;
use crate::rounds::RunPhase;

pub struct RoyalCopyPlugin;

impl Plugin for RoyalCopyPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<CopyDecree>().add_systems(
            FixedUpdate,
            copy_decrees
                .after(reroll_hand)
                .in_set(GameSet::Orders)
                .run_if(in_state(RunPhase::Planning)),
        );
    }
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct CopyDecree {
    pub source: CardSource,
    pub decree: Decree,
}

pub fn validate_copy(
    card: Card,
    decree: Decree,
    gold: u32,
    decrees: &Decrees,
    rules: RunRules,
    balance: &CardBalance,
) -> Result<(), Refusal> {
    if let Some(refusal) = rules.refusal() {
        Err(refusal)
    } else if gold < rules.price(card, Landing::Fresh, balance) {
        Err(Refusal::NotEnoughGold)
    } else if !decrees.has(decree) || !decree.stacks() {
        Err(Refusal::NoActiveDecree)
    } else {
        Ok(())
    }
}

fn copy_decrees(
    balance: Res<Balance>,
    mut requests: CardOrders<CopyDecree>,
    mut hand: ResMut<Hand>,
    mut reserve: ResMut<Reserve>,
    mut decrees: ResMut<Decrees>,
    mut checkout: Checkout,
) {
    for &CopyDecree { source, decree } in requests.read() {
        let held = source.card(&hand, &reserve);
        let Some(card) = held.filter(|card| card.id == CardId::RoyalCopy) else {
            continue;
        };
        let gold = checkout.treasury.gold;
        if validate_copy(
            card,
            decree,
            gold,
            &decrees,
            checkout.rules(&decrees),
            &balance.cards,
        )
        .is_err()
        {
            continue;
        }
        checkout.buy(card, Landing::Fresh, None, &decrees);
        for _ in 0..effect_copies(card.seal) {
            decrees.enact(decree);
        }
        source.spend(&mut hand, &mut reserve);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::card_price;
    use crate::cards::hand::{PlayCard, RerollHand};
    use crate::core::sim::Sim;
    use crate::economy::Treasury;

    fn planning(decrees: &[Decree], cards: &[CardId], gold: u32) -> Sim {
        let mut sim = Sim::new_run();
        sim.step();
        let world = sim.world_mut();
        world.insert_resource(Decrees::with(decrees));
        world.insert_resource(Hand::dealt(cards.to_vec()));
        world.resource_mut::<Treasury>().gold = gold;
        sim
    }

    fn send<M: Message>(sim: &mut Sim, message: M) {
        sim.world_mut().write_message(message);
        sim.step();
        sim.step();
    }

    fn copies(sim: &Sim, decree: Decree) -> u32 {
        sim.resource::<Decrees>().count(decree)
    }

    fn gold(sim: &Sim) -> u32 {
        sim.resource::<Treasury>().gold
    }

    fn copy(slot: usize, decree: Decree) -> CopyDecree {
        CopyDecree {
            source: CardSource::Hand(slot),
            decree,
        }
    }

    #[test]
    fn only_an_active_decree_that_the_gold_pays_can_be_copied() {
        let balance = Balance::default().cards;
        let decrees = Decrees::with(&[Decree::Fury]);
        let price = card_price(CardId::RoyalCopy, Landing::Fresh, &balance);
        let check = |decree, gold| {
            validate_copy(
                CardId::RoyalCopy.into(),
                decree,
                gold,
                &decrees,
                RunRules::STANDARD,
                &balance,
            )
        };
        assert_eq!(check(Decree::Fury, price), Ok(()));
        assert_eq!(check(Decree::Fury, price - 1), Err(Refusal::NotEnoughGold));
        assert_eq!(check(Decree::Usury, price), Err(Refusal::NoActiveDecree));
    }

    #[test]
    fn the_copy_adds_the_effect_of_the_chosen_decree_and_spends_the_card() {
        let mut sim = planning(
            &[Decree::Usury, Decree::Fury],
            &[CardId::RoyalCopy, CardId::Tower],
            100,
        );
        let cap = |sim: &Sim| {
            let decrees = sim.resource::<Decrees>();
            crate::cards::decrees::usury_interest_cap(&decrees, &sim.resource::<Balance>().decrees)
        };
        let before = cap(&sim);
        send(&mut sim, copy(0, Decree::Usury));
        assert_eq!(copies(&sim, Decree::Usury), 2);
        assert_eq!(copies(&sim, Decree::Fury), 1);
        assert_eq!(cap(&sim), 2 * before);
        assert_eq!(gold(&sim), 40);
        assert_eq!(
            sim.resource::<Hand>().slots,
            vec![None, Some(CardId::Tower.into())]
        );
    }

    #[test]
    fn a_reserved_copy_is_played_from_the_reserve() {
        let mut sim = planning(&[Decree::Fury], &[CardId::Tower], 100);
        sim.world_mut()
            .insert_resource(Reserve::holding(&[Some(CardId::RoyalCopy)]));
        let source = CardSource::Reserve(0);
        let decree = Decree::Fury;
        send(&mut sim, CopyDecree { source, decree });
        assert_eq!(copies(&sim, Decree::Fury), 2);
        assert!(!sim.resource::<Reserve>().holds(CardId::RoyalCopy));
    }

    #[test]
    fn nothing_is_spent_without_a_choice_that_fits() {
        let mut sim = planning(
            &[Decree::Fury],
            &[CardId::RoyalCopy, CardId::GoldChest],
            100,
        );
        let hand = sim.resource::<Hand>();
        send(&mut sim, copy(0, Decree::Usury));
        send(&mut sim, copy(1, Decree::Fury));
        send(&mut sim, copy(9, Decree::Fury));
        send(
            &mut sim,
            PlayCard {
                slot_in_hand: 0,
                lot: None,
            },
        );
        assert_eq!(gold(&sim), 100);
        assert_eq!(copies(&sim, Decree::Fury), 1);
        assert_eq!(sim.resource::<Hand>(), hand);
    }

    #[test]
    fn the_hand_only_brings_the_copy_with_an_active_decree() {
        const REROLLS: usize = 150;
        let brought = |decrees: &[Decree]| {
            let mut sim = planning(decrees, &[], 0);
            (0..REROLLS).any(|_| {
                sim.world_mut().resource_mut::<Treasury>().gold = u32::MAX;
                sim.world_mut().resource_mut::<Hand>().rerolls = 0;
                send(&mut sim, RerollHand);
                let hand = sim.resource::<Hand>();
                hand.cards().any(|card| card.id == CardId::RoyalCopy)
            })
        };
        assert!(!brought(&[]));
        assert!(brought(&[Decree::Fury]));
    }
}
