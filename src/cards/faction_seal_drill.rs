use bevy::prelude::*;

use crate::board::demolition::Demolish;
use crate::board::granary::stored_troops;
use crate::board::influence::UpgradeKind;
use crate::board::millstone::sacrifices;
use crate::board::multipliers::fielded_boost;
use crate::board::{Board, Construction, ConstructionKind, Lot};
use crate::cards::CardId;
use crate::cards::decrees::{Decree, Decrees};
use crate::cards::effects::PlayerCards;
use crate::cards::faction::days::{day_after, end_battle, next_day, phase, planning_day};
use crate::cards::hand::{Hand, PlayCard};
use crate::cards::reserve::{Reserve, StashCard};
use crate::cards::seals::{Card, Seal};
use crate::core::balance::Balance;
use crate::core::sim::Sim;
use crate::economy::Treasury;
use crate::rounds::enemy_choice::FactionReward;
use crate::rounds::waves::WaveKind;
use crate::rounds::{RoundState, RunPhase, WaveSchedule};

const CENTER: Lot = Lot::new(1, 1);
const NORTH: Lot = Lot::new(1, 2);
const WEST: Lot = Lot::new(0, 1);
const CORNER: Lot = Lot::new(0, 0);

fn planning(board: Board) -> Sim {
    let mut sim = Sim::new_run();
    sim.step();
    sim.close_the_court();
    *sim.world_mut().resource_mut::<Board>() = board;
    sim.step();
    sim
}

fn send<M: Message>(sim: &mut Sim, message: M) {
    sim.world_mut().write_message(message);
    sim.step();
    sim.step();
}

fn hold(sim: &mut Sim, card: Card) {
    sim.world_mut().resource_mut::<Treasury>().gold = 10_000;
    *sim.world_mut().resource_mut::<Hand>() = Hand::dealt(vec![card]);
}

fn play(sim: &mut Sim, id: CardId, seal: Seal, lot: Option<Lot>) {
    hold(sim, Card::sealed(id, seal));
    send(
        sim,
        PlayCard {
            slot_in_hand: 0,
            lot,
        },
    );
    assert_eq!(sim.resource::<Hand>().cards().count(), 0, "{id:?} {seal:?}");
}

fn wait_battles(sim: &mut Sim, battles: u32) {
    for _ in 0..battles {
        for phase in [RunPhase::Battle, RunPhase::Spoils, RunPhase::Planning] {
            sim.world_mut()
                .resource_mut::<NextState<RunPhase>>()
                .set(phase);
            sim.step();
        }
    }
}

fn board_with(placed: &[(Lot, ConstructionKind)]) -> Board {
    let mut board = Board::new(UVec2::new(3, 3));
    for (lot, kind) in placed {
        board.place(*lot, Construction::new(*kind));
    }
    board
}

fn growth(sim: &Sim, lot: Lot) -> Option<u32> {
    sim.resource::<Board>()
        .placed_upgrade(lot)
        .map(|placed| placed.growth)
}

fn stored(sim: &Sim, lot: Lot) -> u32 {
    let balance = Balance::default().board;
    stored_troops(
        &sim.resource::<Board>(),
        lot,
        &balance.upgrades,
        &balance.plans,
    )
}

fn multiplied_damage(sim: &Sim, lot: Lot) -> f32 {
    let decrees = sim.resource::<Decrees>();
    fielded_boost(
        &sim.resource::<Board>(),
        lot,
        (&decrees).into(),
        &Balance::default(),
    )
    .multipliers
    .damage
}

fn tower_damage(board: &Board, lot: Lot) -> f32 {
    fielded_boost(
        board,
        lot,
        (&Decrees::default()).into(),
        &Balance::default(),
    )
    .tower_damage
}

#[test]
fn a_twin_faction_decree_counts_twice_and_the_ephemeral_one_leaves() {
    let mut sim = planning(board_with(&[(CENTER, ConstructionKind::Barracks)]));
    play(&mut sim, CardId::Militia, Seal::Twin, None);
    assert_eq!(multiplied_damage(&sim, CENTER), 3.0);
    play(&mut sim, CardId::Militia, Seal::Ephemeral, None);
    play(&mut sim, CardId::SameBlade, Seal::Ephemeral, None);
    assert_eq!(multiplied_damage(&sim, CENTER), 4.0);
    assert!(sim.resource::<Decrees>().has(Decree::SameBlade));
    wait_battles(&mut sim, 3);
    assert_eq!(multiplied_damage(&sim, CENTER), 3.0);
    assert!(!sim.resource::<Decrees>().has(Decree::SameBlade));
}

#[test]
fn a_twin_granary_gives_double_and_stores_the_same_even_mirrored() {
    let mut sim = planning(board_with(&[
        (NORTH, ConstructionKind::Barracks),
        (Lot::new(2, 2), ConstructionKind::Barracks),
    ]));
    play(&mut sim, CardId::Granary, Seal::Twin, Some(CENTER));
    sim.world_mut()
        .resource_mut::<Board>()
        .place_upgrade(Lot::new(2, 1), UpgradeKind::Mirror);
    for _ in 0..3 {
        end_battle(&mut sim);
        next_day(&mut sim, FactionReward::Gold(1));
    }
    assert_eq!(growth(&sim, CENTER), Some(3));
    assert_eq!(stored(&sim, NORTH), 2);
    assert_eq!(stored(&sim, Lot::new(2, 2)), 2);
}

#[test]
fn a_twin_millstone_gives_double_and_takes_the_same_troops() {
    let mut board = board_with(&[
        (NORTH, ConstructionKind::Tower),
        (WEST, ConstructionKind::Barracks),
    ]);
    board.place_upgrade(CENTER, UpgradeKind::Millstone);
    board.feed_upgrade(CENTER, 5);
    assert!((tower_damage(&board, NORTH) - 0.1).abs() < 1e-6);
    board.grant_seal(CENTER, Some(Seal::Twin));
    assert!((tower_damage(&board, NORTH) - 0.2).abs() < 1e-6);
    assert_eq!(sacrifices(&board).len(), 1);
    board.place(Lot::new(2, 1), Construction::new(ConstructionKind::Lancery));
    board.place(Lot::new(1, 0), Construction::new(ConstructionKind::Archery));
    assert!((tower_damage(&board, NORTH) - 0.4).abs() < 1e-6);
    assert_eq!(sacrifices(&board).len(), 3);
}

fn kind_of_day(sim: &mut Sim, round: u32) -> WaveKind {
    while sim.resource::<RoundState>().round < round {
        day_after(sim);
    }
    sim.resource::<WaveSchedule>().plan.unwrap().calendar.kind
}

#[test]
fn a_twin_dawn_on_the_ninth_day_pushes_everything_two_days() {
    let mut sim = planning_day(9);
    play(&mut sim, CardId::SecondDawn, Seal::Twin, None);
    let position = |sim: &Sim| sim.resource::<WaveSchedule>().plan.unwrap().calendar;
    assert_eq!(position(&sim).boss_due, 17);
    for round in [10, 11] {
        assert_eq!(kind_of_day(&mut sim, round), WaveKind::Normal);
        assert_eq!(position(&sim).position, 9);
    }
    assert_eq!(kind_of_day(&mut sim, 12), WaveKind::Elite);
    assert_eq!(kind_of_day(&mut sim, 17), WaveKind::Boss);
    end_battle(&mut sim);
    assert_eq!(phase(&sim), RunPhase::Victory);
}

#[test]
fn a_twin_gale_blows_twice_a_battle() {
    let mut sim = planning(Board::starting());
    play(&mut sim, CardId::Gale, Seal::Twin, None);
    let uses = sim.resource::<PlayerCards>().collection.powers()[0].uses_per_round;
    assert_eq!(uses, 2);
}

#[test]
fn a_new_card_on_a_demolished_or_expired_lot_starts_from_zero() {
    for card in [CardId::Granary, CardId::Millstone] {
        let mut sim = planning(board_with(&[
            (NORTH, ConstructionKind::Tower),
            (WEST, ConstructionKind::Barracks),
        ]));
        let feed = |sim: &mut Sim| {
            sim.world_mut()
                .resource_mut::<Board>()
                .feed_upgrade(CENTER, 9);
        };
        play(&mut sim, card, Seal::Ephemeral, Some(CENTER));
        feed(&mut sim);
        wait_battles(&mut sim, 3);
        assert_eq!(growth(&sim, CENTER), None, "{card:?}");
        play(&mut sim, card, Seal::Golden, Some(CENTER));
        assert_eq!(growth(&sim, CENTER), Some(0), "{card:?}");
        feed(&mut sim);
        send(&mut sim, Demolish { lot: CENTER });
        assert_eq!(growth(&sim, CENTER), None, "{card:?}");
        play(&mut sim, card, Seal::Golden, Some(CENTER));
        assert_eq!(growth(&sim, CENTER), Some(0), "{card:?}");
    }
}

#[test]
fn demolishing_a_neighbor_raises_the_clearing_at_once() {
    let mut sim = planning(board_with(&[
        (CENTER, ConstructionKind::Barracks),
        (WEST, ConstructionKind::Archery),
    ]));
    play(&mut sim, CardId::Clearing, Seal::Golden, None);
    let bonus = |sim: &Sim| {
        let decrees = sim.resource::<Decrees>();
        fielded_boost(
            &sim.resource::<Board>(),
            CENTER,
            (&decrees).into(),
            &Balance::default(),
        )
        .damage
    };
    assert!((bonus(&sim) - 0.24).abs() < 1e-6);
    send(&mut sim, Demolish { lot: WEST });
    assert!((bonus(&sim) - 0.32).abs() < 1e-6);
}

#[test]
fn the_militia_reads_the_level_a_rooted_building_entered_with() {
    let mut sim = planning(board_with(&[(CENTER, ConstructionKind::Archery)]));
    play(&mut sim, CardId::Militia, Seal::Golden, None);
    play(&mut sim, CardId::Barracks, Seal::Rooted, Some(CORNER));
    assert_eq!(multiplied_damage(&sim, CENTER), 2.0);
    assert_eq!(multiplied_damage(&sim, CORNER), 1.0);
}

#[test]
fn a_sealed_faction_card_keeps_its_seal_in_the_reserve() {
    let mut sim = planning(Board::starting());
    let card = Card::sealed(CardId::Pension, Seal::Golden);
    hold(&mut sim, card);
    send(
        &mut sim,
        StashCard {
            slot_in_hand: 0,
            space: 0,
        },
    );
    day_after(&mut sim);
    assert!(sim.resource::<Reserve>().cards().any(|kept| kept == card));
}
