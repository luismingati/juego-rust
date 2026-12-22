use bevy::prelude::*;

use crate::board::{Board, Construction, ConstructionKind, Lot};
use crate::buildings::{Building, BuildingKind};
use crate::cards::CardId;
use crate::cards::decrees::{Decree, Decrees};
use crate::cards::hand::{Hand, PlayCard};
use crate::cards::run_rules::{CardTally, day_rules};
use crate::cards::seals::{Card, Landing, Seal};
use crate::core::balance::Balance;
use crate::core::sim::Sim;
use crate::economy::Treasury;
use crate::economy::bounty::RoundGold;
use crate::economy::pension::FallenTroops;
use crate::meta::house_rules::RuleVariant;
use crate::meta::lineage::Lineage;
use crate::meta::loadout::RunLoadout;
use crate::meta::trials::Trial;
use crate::rounds::{RunPhase, WaveEnemy};
use crate::units::UnitKind;
use crate::units::combat::{Health, LastAttacker};
use crate::units::kills::{KillClaim, KillCredit};
use crate::units::turncoats::Turncoat;

const FIRST: Lot = Lot::new(0, 0);
const SECOND: Lot = Lot::new(2, 0);
const FIELD: IVec2 = IVec2::new(14, 8);

fn planning(loadout: RunLoadout) -> Sim {
    let mut sim = Sim::new_run();
    sim.step();
    sim.world_mut().insert_resource(loadout);
    sim.world_mut().resource_mut::<Treasury>().gold = 1_000;
    sim
}

fn alternative(lineage: Lineage) -> RunLoadout {
    RunLoadout {
        lineage,
        variant: RuleVariant::Alternative,
        ..default()
    }
}

fn under(trial: Trial) -> RunLoadout {
    RunLoadout {
        trial: Some(trial),
        ..default()
    }
}

fn go_to(sim: &mut Sim, phase: RunPhase) {
    sim.world_mut()
        .resource_mut::<NextState<RunPhase>>()
        .set(phase);
    sim.step();
}

#[test]
fn the_price_follows_the_house_then_the_seal_then_the_allowance_then_the_inflation() {
    let balance = Balance::default();
    let iron = alternative(Lineage::Iron);
    let price = |card, seal, allowance: bool, inflation: bool| {
        let loadout = RunLoadout {
            trial: inflation.then_some(Trial::Inflation),
            ..iron.clone()
        };
        let decrees = Decrees::with(match allowance {
            true => &[Decree::Allowance],
            false => &[],
        });
        let tally = CardTally {
            in_run: 4,
            today: 0,
        };
        let card = Card { id: card, seal };
        day_rules(&loadout, tally, &decrees, &balance).price(card, Landing::Fresh, &balance.cards)
    };
    let table = [
        (CardId::Barracks, None, [15, 8, 19, 12]),
        (CardId::Barracks, Some(Seal::Twin), [23, 12, 27, 16]),
        (CardId::Barracks, Some(Seal::Leased), [5, 3, 9, 7]),
        (CardId::Archery, None, [70, 35, 74, 39]),
        (CardId::Archery, Some(Seal::Twin), [105, 53, 109, 57]),
        (CardId::Archery, Some(Seal::Leased), [24, 12, 28, 16]),
        (CardId::Archery, Some(Seal::Ephemeral), [35, 18, 39, 22]),
    ];
    for (card, seal, expected) in table {
        let paid = [(false, false), (true, false), (false, true), (true, true)]
            .map(|(allowance, inflation)| price(card, seal, allowance, inflation));
        assert_eq!(paid, expected, "{card:?} {seal:?}");
    }
}

#[test]
fn a_faction_card_fills_the_single_hand_like_any_other() {
    let mut sim = planning(under(Trial::SingleHand));
    let cards = [CardId::Militia, CardId::Clearing, CardId::GoldChest];
    sim.world_mut().insert_resource(Hand::dealt(cards.to_vec()));
    for slot_in_hand in 0..cards.len() {
        sim.world_mut().write_message(PlayCard {
            slot_in_hand,
            lot: None,
        });
        sim.step();
        sim.step();
    }
    let left: Vec<CardId> = sim.resource::<Hand>().cards().map(|card| card.id).collect();
    assert_eq!(left, [CardId::GoldChest]);
    assert_eq!(sim.resource::<CardTally>().today, 2);
}

fn scorched_board(kind: ConstructionKind, seal: Seal) -> Sim {
    let mut sim = planning(under(Trial::ScorchedEarth));
    let mut board = Board::new(UVec2::new(3, 3));
    board.place(FIRST, Construction::at_level(kind, 4));
    board.grant_seal(FIRST, Some(seal));
    board.pay(FIRST, 90);
    board.place(SECOND, Construction::at_level(ConstructionKind::Market, 3));
    sim.world_mut().insert_resource(board);
    sim
}

#[test]
fn an_ephemeral_that_vanishes_leaves_the_fire_to_the_next_one() {
    let mut sim = scorched_board(ConstructionKind::Barracks, Seal::Ephemeral);
    let term = sim.resource::<Balance>().cards.seals.ephemeral_battles;
    for _ in 1..term {
        sim.world_mut().resource_mut::<Board>().count_battle();
    }
    go_to(&mut sim, RunPhase::Battle);
    go_to(&mut sim, RunPhase::Spoils);
    let board = sim.resource::<Board>();
    assert_eq!(board.construction(FIRST), None);
    assert_eq!(board.construction(SECOND).unwrap().level, 2);
}

#[test]
fn a_rooted_construction_burns_and_keeps_its_seal_and_its_price() {
    let mut sim = scorched_board(ConstructionKind::Barracks, Seal::Rooted);
    go_to(&mut sim, RunPhase::Battle);
    go_to(&mut sim, RunPhase::Spoils);
    let board = sim.resource::<Board>();
    assert_eq!(board.construction(FIRST).unwrap().level, 3);
    assert_eq!(board.construction(SECOND).unwrap().level, 3);
    assert!(board.is_rooted(FIRST));
    assert_eq!(board.record(FIRST).paid, 90);
}

#[test]
fn a_house_without_interest_still_earns_from_the_golden_and_the_pension() {
    let mut sim = planning(alternative(Lineage::Coin));
    let mut board = Board::starting();
    board.place(FIRST, Construction::new(ConstructionKind::Market));
    board.grant_seal(FIRST, Some(Seal::Golden));
    sim.world_mut().insert_resource(board);
    sim.world_mut()
        .insert_resource(Decrees::with(&[Decree::Pension]));
    go_to(&mut sim, RunPhase::Battle);
    sim.world_mut().insert_resource(FallenTroops(10));
    go_to(&mut sim, RunPhase::Spoils);
    let gold = sim.resource::<RoundGold>();
    assert_eq!([gold.golden, gold.pension, gold.interest], [5, 2, 0]);
}

fn turn_one(sim: &mut Sim, kind: UnitKind) -> Entity {
    let enemy = sim.spawn_enemy(kind, FIELD);
    sim.world_mut()
        .entity_mut(enemy)
        .insert(KillClaim::new(KillCredit::Squad(FIRST)));
    sim.edit::<Health>(enemy, |health| health.current = 0.0);
    sim.step();
    sim.world_mut()
        .query_filtered::<Entity, With<Turncoat>>()
        .iter(sim.world())
        .next()
        .expect("convertido")
}

fn sure_turn() -> Vec<Decree> {
    vec![Decree::Turncoat; 10]
}

#[test]
fn the_kill_of_a_turncoat_pays_double_without_interest() {
    let paid = |loadout: RunLoadout| {
        let mut sim = planning(loadout);
        sim.world_mut().insert_resource(Decrees::with(&sure_turn()));
        go_to(&mut sim, RunPhase::Battle);
        let ally = turn_one(&mut sim, UnitKind::Warrior);
        let before = sim.resource::<RoundGold>().from_kills;
        let enemy = sim.spawn_enemy(UnitKind::Warrior, FIELD);
        sim.world_mut().entity_mut(enemy).insert((
            LastAttacker(ally),
            WaveEnemy {
                spec: crate::rounds::waves::EnemySpec::regular(UnitKind::Warrior),
                position: 1,
            },
        ));
        sim.edit::<Health>(enemy, |health| health.current = 0.0);
        sim.step();
        sim.resource::<RoundGold>().from_kills - before
    };
    let original = paid(RunLoadout {
        lineage: Lineage::Coin,
        ..default()
    });
    assert!(original > 0);
    assert_eq!(paid(alternative(Lineage::Coin)), original * 2);
}

fn wound_castle(sim: &mut Sim) {
    let world = sim.world_mut();
    for (building, mut health) in world.query::<(&Building, &mut Health)>().iter_mut(world) {
        if building.kind == BuildingKind::Castle {
            health.current = health.max / 2.0;
        }
    }
}

fn castle_health(sim: &mut Sim) -> f32 {
    let world = sim.world_mut();
    let mut buildings = world.query::<(&Building, &Health)>();
    let castle = buildings
        .iter(world)
        .find(|(building, _)| building.kind == BuildingKind::Castle);
    castle.expect("castelo").1.current
}

#[test]
fn a_turned_monk_walks_the_procession() {
    let healed = |kind| {
        let mut sim = planning(RunLoadout::default());
        let decrees = [sure_turn(), vec![Decree::Procession]].concat();
        sim.world_mut().insert_resource(Decrees::with(&decrees));
        go_to(&mut sim, RunPhase::Battle);
        turn_one(&mut sim, kind);
        wound_castle(&mut sim);
        let before = castle_health(&mut sim);
        go_to(&mut sim, RunPhase::Spoils);
        castle_health(&mut sim) - before
    };
    assert_eq!(healed(UnitKind::Warrior), 0.0);
    assert!(healed(UnitKind::Monk) > 0.0);
}
