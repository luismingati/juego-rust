use bevy::prelude::*;

use crate::board::demolition::{Demolish, Demolitions};
use crate::board::influence::{UpgradeBoost, UpgradeKind};
use crate::board::levels::{MoveConstruction, specialization_options};
use crate::board::multipliers::empty_lots;
use crate::board::plans::{PlanKind, plans_of};
use crate::board::squads::SquadMember;
use crate::board::{Board, BoardBuilding, Construction, ConstructionKind, Lot};
use crate::cards::CardId;
use crate::cards::decrees::{Decree, Decrees};
use crate::cards::faction::days::{end_battle, next_day};
use crate::cards::fusions::Fusion;
use crate::cards::hand::{Hand, PlayCard};
use crate::cards::seals::{Card, Seal};
use crate::core::balance::Balance;
use crate::core::sim::Sim;
use crate::economy::Treasury;
use crate::rounds::enemy_choice::FactionReward;
use crate::rounds::{RunPhase, StartBattle};
use crate::units::combat::{Health, LastAttacker};
use crate::units::turncoats::Turncoat;
use crate::units::{Team, Unit, UnitKind};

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

#[test]
fn building_on_an_empty_lot_weakens_the_wilds_tower_and_expanding_strengthens_it() {
    let mut sim = planning();
    let mut board = sim.world_mut().resource_mut::<Board>();
    board.place(TOWER, Construction::new(ConstructionKind::Tower));
    board.place(APART, Construction::new(ConstructionKind::Tower));
    board.transform(TOWER, Fusion::WildsTower);
    sim.step();
    let empty = |sim: &Sim| empty_lots(&sim.resource::<Board>());
    let before = empty(&sim);
    let grown = |empty: u32| 1.15f32.powi(empty as i32);
    assert!(close(tower_damage(&mut sim, TOWER), grown(before)));
    assert!(close(tower_damage(&mut sim, APART), 1.0));
    play(&mut sim, CardId::Market, RUIN);
    assert_eq!(empty(&sim), before - 1);
    assert!(close(tower_damage(&mut sim, TOWER), grown(before - 1)));
    send(&mut sim, Demolish { lot: RUIN });
    assert!(close(tower_damage(&mut sim, TOWER), grown(before)));
    assert!(sim.world_mut().resource_mut::<Board>().expand());
    sim.step();
    assert!(empty(&sim) > before);
    let expected = grown(empty(&sim));
    assert!((tower_damage(&mut sim, TOWER) - expected).abs() < 1e-3);
    assert!(close(tower_damage(&mut sim, APART), 1.0));
}

fn renegade_battle(decrees: &[Decree]) -> Sim {
    let mut sim = planning();
    sim.close_the_court();
    sim.world_mut().insert_resource(Decrees::with(decrees));
    let mut board = sim.world_mut().resource_mut::<Board>();
    board.place(HOME, Construction::new(ConstructionKind::Barracks));
    board.place(APART, Construction::new(ConstructionKind::Barracks));
    board.transform(HOME, Fusion::Renegades);
    fight(&mut sim);
    sim
}

fn member_of(sim: &mut Sim, lot: Lot) -> Entity {
    sim.world_mut()
        .query::<(Entity, &SquadMember)>()
        .iter(sim.world())
        .find(|(_, member)| member.lot == lot)
        .map(|(entity, _)| entity)
        .expect("uma tropa do Lote")
}

fn slay(sim: &mut Sim, attacker: Entity, foes: usize) {
    for _ in 0..foes {
        let foe = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(14, 8));
        sim.world_mut()
            .entity_mut(foe)
            .insert(LastAttacker(attacker));
        sim.edit::<Health>(foe, |health| health.current = 0.0);
        sim.step();
    }
}

fn turned(sim: &mut Sim) -> Vec<Entity> {
    sim.world_mut()
        .query_filtered::<Entity, With<Turncoat>>()
        .iter(sim.world())
        .collect()
}

#[test]
fn a_foe_slain_by_the_renegades_returns_as_an_ally_and_its_kills_do_not() {
    let mut sim = renegade_battle(&[]);
    let stranger = member_of(&mut sim, APART);
    slay(&mut sim, stranger, 2);
    assert!(turned(&mut sim).is_empty());
    let renegade = member_of(&mut sim, HOME);
    slay(&mut sim, renegade, 1);
    let allies = turned(&mut sim);
    assert_eq!(allies.len(), 1);
    assert_eq!(sim.get::<Team>(allies[0]), Team::Player);
    assert_eq!(sim.get::<Turncoat>(allies[0]).lot, HOME);
    slay(&mut sim, allies[0], 3);
    assert_eq!(turned(&mut sim).len(), 1);
}

#[test]
fn the_tenth_kill_by_an_ally_turns_by_the_decree_and_no_foe_returns_twice() {
    let mut sim = renegade_battle(&[Decree::Turncoat]);
    let renegade = member_of(&mut sim, HOME);
    slay(&mut sim, renegade, 1);
    let ally = turned(&mut sim)[0];
    slay(&mut sim, ally, 8);
    assert_eq!(turned(&mut sim).len(), 1);
    slay(&mut sim, ally, 1);
    assert_eq!(turned(&mut sim).len(), 2);
    slay(&mut sim, renegade, 10);
    assert_eq!(turned(&mut sim).len(), 12);
}

#[test]
fn a_full_house_of_allies_loses_the_conversion_of_the_renegades() {
    let mut sim = renegade_battle(&[]);
    sim.world_mut().resource_mut::<Balance>().turncoats.slots = 3;
    let renegade = member_of(&mut sim, HOME);
    slay(&mut sim, renegade, 5);
    assert_eq!(turned(&mut sim).len(), 3);
}

#[test]
fn the_battle_ends_when_only_the_turned_allies_are_left() {
    let mut sim = renegade_battle(&[]);
    let renegade = member_of(&mut sim, HOME);
    slay(&mut sim, renegade, 1);
    let ally = turned(&mut sim)[0];
    let fighting = |sim: &Sim| *sim.world().resource::<State<RunPhase>>().get() == RunPhase::Battle;
    let ended = sim.run_until(120.0, |sim| {
        let others: Vec<Entity> = sim
            .world_mut()
            .query_filtered::<Entity, With<Unit>>()
            .iter(sim.world())
            .filter(|unit| *unit != ally)
            .collect();
        for unit in others {
            sim.edit::<Health>(unit, |health| health.current = 0.0);
        }
        !fighting(sim)
    });
    assert!(ended);
}

const GROUND: u32 = 10;

fn mill_yard(fused: bool) -> Sim {
    let mut sim = planning();
    sim.close_the_court();
    let mut board = sim.world_mut().resource_mut::<Board>();
    board.place(HOME, Construction::new(ConstructionKind::Barracks));
    board.place(TOWER, Construction::new(ConstructionKind::Tower));
    board.place(APART, Construction::new(ConstructionKind::Archery));
    board.place_upgrade(FORGE, UpgradeKind::Millstone);
    board.feed_upgrade(FORGE, GROUND);
    if fused {
        board.transform(FORGE, Fusion::BoneEngine);
    }
    sim
}

fn summed_damage(sim: &mut Sim, lot: Lot) -> f32 {
    sim.world_mut()
        .query::<(&SquadMember, &UpgradeBoost)>()
        .iter(sim.world())
        .find(|(member, _)| member.lot == lot)
        .map_or(0.0, |(_, boost)| boost.damage)
}

#[test]
fn what_the_millstone_ground_strengthens_the_troops_only_after_the_fusion() {
    let mut plain = mill_yard(false);
    fight(&mut plain);
    assert_eq!(summed_damage(&mut plain, HOME), 0.0);
    let mut sim = mill_yard(true);
    fight(&mut sim);
    assert!(close(summed_damage(&mut sim, HOME), 0.2));
    assert_eq!(summed_damage(&mut sim, APART), 0.0);
}

#[test]
fn the_sacrifice_of_the_cry_strengthens_the_troops_in_the_same_battle() {
    let mut sim = mill_yard(true);
    fight(&mut sim);
    let ground = |sim: &Sim| {
        sim.resource::<Board>()
            .placed_upgrade(FORGE)
            .expect("o Engenho")
            .growth
    };
    assert!(sim.run_until(20.0, |sim| ground(sim) > GROUND));
    sim.step();
    let expected = ground(&sim) as f32 * 0.02;
    assert!(close(summed_damage(&mut sim, HOME), expected));
}

#[test]
fn the_bone_engine_takes_its_ground_along_when_it_moves() {
    let mut sim = mill_yard(true);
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
    fight(&mut sim);
    assert!(close(summed_damage(&mut sim, APART), 0.2));
}

const ENGINE: Lot = Lot::new(0, 1);
const WILDS: Lot = Lot::new(0, 2);
const HEARTH: Lot = Lot::new(1, 1);
const RENEGADES: Lot = Lot::new(0, 0);
const BROTHERS: Lot = Lot::new(1, 0);

const NEWCOMERS: [(Fusion, Lot); 5] = [
    (Fusion::Renegades, RENEGADES),
    (Fusion::WildsTower, WILDS),
    (Fusion::BoneEngine, ENGINE),
    (Fusion::RuinForge, HEARTH),
    (Fusion::BrothersInArms, BROTHERS),
];

fn ripe(kind: ConstructionKind) -> Construction {
    let options = specialization_options(kind).expect("especializações");
    Construction::specialized(kind, options[0])
}

fn ingredients_of_the_five() -> Sim {
    let mut sim = planning();
    let mut board = sim.world_mut().resource_mut::<Board>();
    for lot in [RENEGADES, BROTHERS, APART] {
        board.place(lot, ripe(ConstructionKind::Barracks));
    }
    board.place(WILDS, ripe(ConstructionKind::Tower));
    board.place_upgrade(ENGINE, UpgradeKind::Millstone);
    board.place_upgrade(HEARTH, UpgradeKind::Forge);
    sim.world_mut().insert_resource(Decrees::with(&[
        Decree::Turncoat,
        Decree::Clearing,
        Decree::BloodPact,
        Decree::RuinSpoils,
        Decree::Vanguard,
    ]));
    sim.step();
    sim
}

fn five_together() -> Sim {
    let mut sim = ingredients_of_the_five();
    for (fusion, lot) in NEWCOMERS {
        play(&mut sim, fusion.card(), lot);
        assert_eq!(sim.resource::<Board>().legendary(lot), Some(fusion));
    }
    sim
}

#[test]
fn the_five_newcomers_share_a_board_through_a_whole_battle() {
    let mut sim = five_together();
    let board = sim.resource::<Board>();
    assert!(plans_of(&board, PlanKind::Row).any(|row| row.lots.contains(&RENEGADES)));
    let legendaries = board
        .lots()
        .filter(|lot| board.legendary(*lot).is_some())
        .count();
    assert_eq!(legendaries, NEWCOMERS.len());
    end_battle(&mut sim);
    let after = sim.resource::<Board>();
    for (fusion, lot) in NEWCOMERS {
        assert_eq!(after.legendary(lot), Some(fusion));
    }
    next_day(&mut sim, FactionReward::Gold(1));
    assert_eq!(sim.resource::<Hand>().legendary(), None);
}

#[test]
fn a_razed_newcomer_never_returns_to_the_hand() {
    for (fusion, lot) in NEWCOMERS {
        let mut sim = ingredients_of_the_five();
        play(&mut sim, fusion.card(), lot);
        let before = sim.resource::<Board>();
        send(&mut sim, Demolish { lot });
        assert!(sim.resource::<Board>().content(lot).is_none());
        let mut board = sim.world_mut().resource_mut::<Board>();
        match before.upgrade(lot) {
            Some(kind) => {
                board.place_upgrade(lot, kind);
            }
            None => {
                let kind = before.construction(lot).expect("construção").kind;
                board.place(lot, ripe(kind));
            }
        }
        for (_, other) in NEWCOMERS.iter().filter(|(other, _)| *other != fusion) {
            sim.world_mut().resource_mut::<Board>().clear(*other);
        }
        end_battle(&mut sim);
        next_day(&mut sim, FactionReward::Gold(1));
        assert_ne!(
            sim.resource::<Hand>().legendary().map(|card| card.id),
            Some(fusion.card())
        );
    }
}

#[test]
fn a_newcomer_keeps_the_seal_of_the_lot_unless_it_is_ephemeral() {
    for (fusion, lot) in NEWCOMERS {
        for (seal, kept) in [(Seal::Golden, Some(Seal::Golden)), (Seal::Ephemeral, None)] {
            let mut sim = ingredients_of_the_five();
            sim.world_mut()
                .resource_mut::<Board>()
                .grant_seal(lot, Some(seal));
            play(&mut sim, fusion.card(), lot);
            let board = sim.resource::<Board>();
            assert_eq!(board.legendary(lot), Some(fusion));
            assert_eq!(board.seal(lot), kept, "{fusion:?} {seal:?}");
        }
    }
}

#[test]
fn the_catalog_has_the_seventeen_fusions_in_the_order_of_the_table() {
    let last: Vec<Fusion> = NEWCOMERS.iter().map(|(fusion, _)| *fusion).collect();
    assert_eq!(Fusion::COUNT, 17);
    assert_eq!(Fusion::ALL[12..], last);
}
