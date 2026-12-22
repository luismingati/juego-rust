use bevy::prelude::*;

use crate::board::demolition::{Demolish, Demolitions};
use crate::board::influence::{UpgradeBoost, UpgradeKind};
use crate::board::levels::MoveConstruction;
use crate::board::squads::SquadMember;
use crate::board::{Board, BoardBuilding, Construction, ConstructionKind, Lot};
use crate::cards::decrees::{Decree, Decrees};
use crate::cards::fusions::Fusion;
use crate::cards::hand::{Hand, PlayCard};
use crate::cards::seals::Card;
use crate::core::sim::Sim;
use crate::economy::Treasury;
use crate::rounds::{RunPhase, StartBattle};

const HOME: Lot = Lot::new(1, 1);
const FORGE: Lot = Lot::new(0, 1);
const TOWER: Lot = Lot::new(0, 0);
const APART: Lot = Lot::new(2, 0);
const RUIN: Lot = Lot::new(2, 2);

fn planning() -> Sim {
    let mut sim = Sim::new_run();
    sim.step();
    sim.world_mut().resource_mut::<Treasury>().gold = 10_000;
    sim
}

fn send(sim: &mut Sim, message: impl Message) {
    sim.world_mut().write_message(message);
    sim.step();
    sim.step();
}

fn play(sim: &mut Sim, card: impl Into<Card>, lot: Lot) {
    sim.world_mut()
        .insert_resource(Hand::dealt(vec![card.into()]));
    send(
        sim,
        PlayCard {
            slot_in_hand: 0,
            lot: Some(lot),
        },
    );
}

fn raze_veterans(sim: &mut Sim, count: u32) {
    for _ in 0..count {
        let mut board = sim.world_mut().resource_mut::<Board>();
        board.place(RUIN, Construction::new(ConstructionKind::Market));
        board.count_battle();
        send(sim, Demolish { lot: RUIN });
    }
}

fn forge_with_neighbours() -> Sim {
    let mut sim = planning();
    let mut board = sim.world_mut().resource_mut::<Board>();
    board.place(HOME, Construction::new(ConstructionKind::Barracks));
    board.place(TOWER, Construction::new(ConstructionKind::Tower));
    board.place(APART, Construction::new(ConstructionKind::Archery));
    board.place_upgrade(FORGE, UpgradeKind::Forge);
    sim
}

fn fight(sim: &mut Sim) {
    send(sim, StartBattle);
}

fn rest(sim: &mut Sim) {
    sim.world_mut()
        .resource_mut::<NextState<RunPhase>>()
        .set(RunPhase::Planning);
    sim.step();
    sim.step();
}

fn troop_damage(sim: &mut Sim, lot: Lot) -> f32 {
    sim.world_mut()
        .query::<(&SquadMember, &UpgradeBoost)>()
        .iter(sim.world())
        .find(|(member, _)| member.lot == lot)
        .map(|(_, boost)| boost.multipliers.damage)
        .expect("a tropa do Lote")
}

fn tower_damage(sim: &mut Sim, lot: Lot) -> f32 {
    sim.world_mut()
        .query::<(&BoardBuilding, Option<&UpgradeBoost>)>()
        .iter(sim.world())
        .find(|(building, _)| building.lot == lot)
        .map(|(_, boost)| boost.map_or(1.0, |boost| boost.multipliers.damage))
        .expect("a Torre do Lote")
}

fn close(found: f32, expected: f32) -> bool {
    (found - expected).abs() < 1e-4
}

#[test]
fn ten_demolitions_before_and_after_the_fusion_double_the_damage_on_the_cross() {
    let mut sim = forge_with_neighbours();
    raze_veterans(&mut sim, 4);
    sim.world_mut()
        .resource_mut::<Decrees>()
        .enact(Decree::RuinSpoils);
    raze_veterans(&mut sim, 2);
    play(&mut sim, Fusion::RuinForge.card(), FORGE);
    assert_eq!(
        sim.resource::<Board>().legendary(FORGE),
        Some(Fusion::RuinForge)
    );
    assert!(close(tower_damage(&mut sim, TOWER), 1.6));
    raze_veterans(&mut sim, 4);
    assert_eq!(sim.resource::<Demolitions>().counted, 10);
    assert!(close(tower_damage(&mut sim, TOWER), 2.0));
    fight(&mut sim);
    assert!(close(troop_damage(&mut sim, HOME), 2.0));
    assert!(close(troop_damage(&mut sim, APART), 1.0));
}

#[test]
fn razing_what_was_played_today_does_not_feed_the_ruin_forge() {
    let mut sim = forge_with_neighbours();
    let mut board = sim.world_mut().resource_mut::<Board>();
    board.transform(FORGE, Fusion::RuinForge);
    board.place(RUIN, Construction::new(ConstructionKind::Market));
    send(&mut sim, Demolish { lot: RUIN });
    assert!(close(tower_damage(&mut sim, TOWER), 1.0));
}

#[test]
fn the_ruin_forge_moves_with_its_effect_and_never_returns_once_razed() {
    let mut sim = forge_with_neighbours();
    sim.world_mut()
        .resource_mut::<Decrees>()
        .enact(Decree::RuinSpoils);
    raze_veterans(&mut sim, 10);
    play(&mut sim, Fusion::RuinForge.card(), FORGE);
    let beside_the_archery = Lot::new(2, 1);
    sim.world_mut().resource_mut::<Board>().place(
        beside_the_archery,
        Construction::new(ConstructionKind::Market),
    );
    send(
        &mut sim,
        MoveConstruction {
            from: beside_the_archery,
            to: FORGE,
        },
    );
    assert_eq!(
        sim.resource::<Board>().legendary(beside_the_archery),
        Some(Fusion::RuinForge)
    );
    assert!(close(tower_damage(&mut sim, TOWER), 1.0));
    fight(&mut sim);
    assert!(close(troop_damage(&mut sim, APART), 2.0));
    rest(&mut sim);
    send(
        &mut sim,
        Demolish {
            lot: beside_the_archery,
        },
    );
    sim.world_mut()
        .resource_mut::<Board>()
        .place_upgrade(FORGE, UpgradeKind::Forge);
    fight(&mut sim);
    assert!(close(troop_damage(&mut sim, HOME), 1.0));
    rest(&mut sim);
    assert_eq!(sim.resource::<Hand>().legendary(), None);
}
