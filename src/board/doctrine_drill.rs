use bevy::prelude::*;

use crate::board::doctrines::{APEX_LEVEL, DOCTRINE_LEVEL, Doctrine, doctrine_options};
use crate::board::levels::{Specialization, specialization_options};
use crate::board::squads::SquadMember;
use crate::board::{Board, Construction, ConstructionKind, Lot, lot_center};
use crate::core::balance::Balance;
use crate::core::grid::world_to_tile;
use crate::core::sim::Sim;
use crate::rounds::traits::WaveTraits;
use crate::rounds::waves::EnemySpec;
use crate::rounds::{StartBattle, WaveEnemy, WaveSchedule};
use crate::units::UnitKind;
use crate::units::battle_cry::BattleStage;
use crate::units::combat::{DamageScale, Health};
use crate::units::exhaustion::Exhaustion;

pub const LOT: Lot = Lot::new(1, 1);
const PLENTY: f32 = 100_000.0;

pub fn still(balance: &mut Balance) {
    for kind in [
        UnitKind::Warrior,
        UnitKind::Lancer,
        UnitKind::Archer,
        UnitKind::Monk,
    ] {
        balance.unit_mut(kind).speed = 0.0;
    }
}

fn home_of(doctrine: Doctrine) -> (ConstructionKind, Specialization) {
    ConstructionKind::ALL
        .into_iter()
        .flat_map(|kind| {
            specialization_options(kind)
                .into_iter()
                .flatten()
                .map(move |specialization| (kind, specialization))
        })
        .find(|(_, specialization)| {
            doctrine_options(*specialization).is_some_and(|options| options.contains(&doctrine))
        })
        .expect("every doctrine belongs to a specialization")
}

pub fn following(doctrine: Doctrine, apex: bool) -> Construction {
    let (kind, specialization) = home_of(doctrine);
    Construction {
        level: if apex { APEX_LEVEL } else { DOCTRINE_LEVEL },
        doctrine: Some(doctrine),
        ..Construction::specialized(kind, specialization)
    }
}

pub fn undecided(construction: Construction) -> Construction {
    Construction {
        doctrine: None,
        ..construction
    }
}

pub fn drill(construction: Construction) -> Sim {
    drill_with(construction, |_| {})
}

pub fn drill_with(construction: Construction, edit: impl FnOnce(&mut Balance)) -> Sim {
    let mut sim = Sim::with_balance(|balance| {
        still(balance);
        edit(balance);
    });
    sim.world_mut()
        .resource_mut::<Board>()
        .place(LOT, construction);
    sim.step();
    sim
}

pub fn drill_battle(construction: Construction, wave: &[EnemySpec]) -> Sim {
    let mut sim = drill(construction);
    sim.spawn_castle();
    sim.start_rounds();
    let mut schedule = sim.world_mut().resource_mut::<WaveSchedule>();
    let plan = schedule.plan.as_mut().expect("the planned wave");
    plan.enemies = wave.to_vec();
    plan.traits = WaveTraits::NONE;
    sim.world_mut().write_message(StartBattle);
    let cried = sim.run_until(12.0, |sim| {
        sim.resource::<WaveSchedule>().released && !sim.resource::<BattleStage>().is_forming()
    });
    assert!(cried);
    sim
}

pub fn tire(sim: &mut Sim) {
    let start = sim.resource::<Balance>().exhaustion.start_secs;
    sim.world_mut().resource_mut::<Exhaustion>().fought_secs = start;
    sim.step();
}

pub fn foes(sim: &mut Sim) -> Vec<Entity> {
    sim.world_mut()
        .query_filtered::<Entity, With<WaveEnemy>>()
        .iter(sim.world())
        .collect()
}

pub fn recruit(sim: &mut Sim, kind: UnitKind, tile: IVec2) -> Entity {
    let troop = sim.spawn_player(kind, tile);
    sim.world_mut()
        .entity_mut(troop)
        .insert(SquadMember { lot: LOT });
    troop
}

pub fn idle_foe(sim: &mut Sim, kind: UnitKind, tile: IVec2) -> Entity {
    let foe = sim.spawn_enemy(kind, tile);
    sim.world_mut().entity_mut(foe).insert(DamageScale(0.0));
    foe
}

pub fn sturdy_foe(sim: &mut Sim, tile: IVec2) -> Entity {
    let foe = idle_foe(sim, UnitKind::Warrior, tile);
    sturdy(sim, foe);
    foe
}

pub fn sturdy(sim: &mut Sim, unit: Entity) {
    sim.edit::<Health>(unit, |health| *health = Health::full(PLENTY));
}

pub fn left_with(sim: &mut Sim, unit: Entity, current: f32) {
    sim.edit::<Health>(unit, |health| health.current = current);
}

pub fn wave_foe(sim: &mut Sim, spec: EnemySpec, tile: IVec2) -> Entity {
    let foe = idle_foe(sim, spec.kind, tile);
    sim.world_mut()
        .entity_mut(foe)
        .insert(WaveEnemy { spec, round: 1 });
    foe
}

pub fn lost(sim: &Sim, unit: Entity) -> f32 {
    let health = sim.get::<Health>(unit);
    health.max - health.current
}

pub fn first_loss(sim: &mut Sim, unit: Entity) -> f32 {
    assert!(sim.run_until(8.0, |sim| lost(sim, unit) > 0.0));
    lost(sim, unit)
}

pub fn near_the_tower(sim: &Sim) -> IVec2 {
    let size = sim.resource::<Board>().size();
    world_to_tile(lot_center(size, LOT)) + IVec2::new(4, 0)
}
