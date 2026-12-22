use bevy::prelude::*;

use crate::board::Board;
use crate::board::plans::{PlanKind, formed_kinds};
use crate::cards::decrees::Decrees;
use crate::cards::gates::CardOrders;
use crate::cards::hand::{Hand, reroll_hand};
use crate::cards::reserve::{CardSource, Reserve};
use crate::cards::run_rules::{Checkout, RunRules};
use crate::cards::seals::{Card, Landing, effect_copies};
use crate::cards::{CardId, Refusal};
use crate::core::balance::{Balance, CardBalance};
use crate::game::GameSet;
use crate::rounds::RunPhase;

pub struct RoyalDesignPlugin;

impl Plugin for RoyalDesignPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<RaisePlan>().add_systems(
            FixedUpdate,
            raise_plans
                .after(reroll_hand)
                .in_set(GameSet::Orders)
                .run_if(in_state(RunPhase::Planning)),
        );
    }
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct RaisePlan {
    pub source: CardSource,
    pub plan: PlanKind,
}

pub fn validate_design(
    card: Card,
    plan: PlanKind,
    gold: u32,
    board: &Board,
    rules: RunRules,
    balance: &CardBalance,
) -> Result<(), Refusal> {
    if let Some(refusal) = rules.refusal() {
        Err(refusal)
    } else if gold < rules.price(card, Landing::Fresh, balance) {
        Err(Refusal::NotEnoughGold)
    } else if !formed_kinds(board).contains(&plan) {
        Err(Refusal::NoFormedPlan)
    } else {
        Ok(())
    }
}

fn raise_plans(
    balance: Res<Balance>,
    mut requests: CardOrders<RaisePlan>,
    mut hand: ResMut<Hand>,
    mut reserve: ResMut<Reserve>,
    mut board: ResMut<Board>,
    decrees: Res<Decrees>,
    mut checkout: Checkout,
) {
    for &RaisePlan { source, plan } in requests.read() {
        let held = source.card(&hand, &reserve);
        let Some(card) = held.filter(|card| card.id == CardId::RoyalDesign) else {
            continue;
        };
        let gold = checkout.treasury.gold;
        let rules = checkout.rules(&decrees);
        if validate_design(card, plan, gold, &board, rules, &balance.cards).is_err() {
            continue;
        }
        checkout.buy(card, Landing::Fresh, None, &decrees);
        for _ in 0..effect_copies(card.seal) {
            board.raise_plan(plan);
        }
        source.spend(&mut hand, &mut reserve);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::influence::UpgradeBoost;
    use crate::board::plans::tests::sketch;
    use crate::board::squads::SquadMember;
    use crate::board::{Lot, levels::MoveConstruction};
    use crate::cards::hand::{PlayCard, RerollHand};
    use crate::core::sim::Sim;
    use crate::economy::Treasury;
    use crate::rounds::StartBattle;
    use crate::rounds::embargo::Embargo;
    use crate::rounds::embargo_drill::impose;
    use crate::rounds::restart::RestartRun;

    const ROW: &[&str] = &["...", "...", "qqq"];

    fn planning(rows: &[&str], cards: &[CardId], gold: u32) -> Sim {
        let mut sim = Sim::new_run();
        sim.step();
        let world = sim.world_mut();
        world.insert_resource(sketch(rows));
        world.insert_resource(Hand::dealt(cards.to_vec()));
        world.resource_mut::<Treasury>().gold = gold;
        sim.step();
        sim
    }

    fn send<M: Message>(sim: &mut Sim, message: M) {
        sim.world_mut().write_message(message);
        sim.step();
        sim.step();
    }

    fn raise(sim: &mut Sim, slot: usize, plan: PlanKind) {
        let source = CardSource::Hand(slot);
        send(sim, RaisePlan { source, plan });
    }

    fn level(sim: &Sim, plan: PlanKind) -> u32 {
        sim.resource::<Board>().plan_level(plan)
    }

    fn gold(sim: &Sim) -> u32 {
        sim.resource::<Treasury>().gold
    }

    fn row_damage_in_battle(sim: &mut Sim) -> f32 {
        send(sim, StartBattle);
        sim.world_mut()
            .query::<(&SquadMember, &UpgradeBoost)>()
            .iter(sim.world())
            .map(|(_, boost)| boost.damage)
            .next()
            .expect("tropa")
    }

    #[test]
    fn the_card_raises_the_row_and_the_next_battle_hits_harder() {
        let mut sim = planning(ROW, &[CardId::RoyalDesign], 100);
        raise(&mut sim, 0, PlanKind::Row);
        assert_eq!(level(&sim, PlanKind::Row), 1);
        assert_eq!(gold(&sim), 65);
        assert_eq!(sim.resource::<Hand>().cards().count(), 0);
        assert!((row_damage_in_battle(&mut sim) - 0.6).abs() < 1e-5);
    }

    #[test]
    fn closed_gates_refuse_the_royal_design() {
        let mut sim = planning(ROW, &[CardId::RoyalDesign], 100);
        impose(&mut sim, Embargo::ClosedGates);
        raise(&mut sim, 0, PlanKind::Row);
        assert_eq!(level(&sim, PlanKind::Row), 0);
        assert_eq!(gold(&sim), 100);
        assert_eq!(sim.resource::<Hand>().cards().count(), 1);
    }

    #[test]
    fn two_cards_add_up_and_the_level_survives_a_broken_drawing() {
        let mut sim = planning(ROW, &[CardId::RoyalDesign; 2], 200);
        raise(&mut sim, 0, PlanKind::Row);
        raise(&mut sim, 1, PlanKind::Row);
        assert_eq!(level(&sim, PlanKind::Row), 2);
        let (home, away) = (Lot::new(1, 0), Lot::new(1, 2));
        let step = |from, to| MoveConstruction { from, to };
        send(&mut sim, step(home, away));
        assert!(formed_kinds(&sim.resource::<Board>()).is_empty());
        assert_eq!(level(&sim, PlanKind::Row), 2);
        send(&mut sim, step(away, home));
        assert!((row_damage_in_battle(&mut sim) - 0.8).abs() < 1e-5);
    }

    #[test]
    fn a_new_run_starts_every_plan_from_zero() {
        let mut sim = planning(ROW, &[CardId::RoyalDesign], 100);
        raise(&mut sim, 0, PlanKind::Row);
        sim.world_mut().write_message(RestartRun);
        for _ in 0..4 {
            sim.step();
        }
        assert_eq!(level(&sim, PlanKind::Row), 0);
    }

    #[test]
    fn nothing_is_spent_on_a_plan_that_is_not_formed() {
        let mut sim = planning(ROW, &[CardId::RoyalDesign, CardId::GoldChest], 100);
        let hand = sim.resource::<Hand>();
        raise(&mut sim, 0, PlanKind::Square);
        raise(&mut sim, 1, PlanKind::Row);
        raise(&mut sim, 9, PlanKind::Row);
        let play = PlayCard {
            slot_in_hand: 0,
            lot: None,
        };
        send(&mut sim, play);
        assert_eq!(gold(&sim), 100);
        assert_eq!(level(&sim, PlanKind::Row), 0);
        assert_eq!(sim.resource::<Hand>(), hand);
    }

    #[test]
    fn a_reserved_card_is_played_from_the_reserve() {
        let mut sim = planning(ROW, &[CardId::Tower], 100);
        sim.world_mut()
            .insert_resource(Reserve::holding(&[Some(CardId::RoyalDesign)]));
        let source = CardSource::Reserve(0);
        let plan = PlanKind::Row;
        send(&mut sim, RaisePlan { source, plan });
        assert_eq!(level(&sim, PlanKind::Row), 1);
        assert!(!sim.resource::<Reserve>().holds(CardId::RoyalDesign));
    }

    #[test]
    fn the_hand_only_brings_the_card_with_a_formed_plan() {
        const REROLLS: usize = 150;
        let brought = |rows: &[&str]| {
            let mut sim = planning(rows, &[], 0);
            (0..REROLLS).any(|_| {
                sim.world_mut().resource_mut::<Treasury>().gold = u32::MAX;
                sim.world_mut().resource_mut::<Hand>().rerolls = 0;
                send(&mut sim, RerollHand);
                let hand = sim.resource::<Hand>();
                hand.cards().any(|card| card.id == CardId::RoyalDesign)
            })
        };
        assert!(!brought(&["...", "...", "qq."]));
        assert!(brought(ROW));
    }
}
