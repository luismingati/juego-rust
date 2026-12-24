use bevy::prelude::*;

use crate::cards::effects::PlayerCards;
use crate::cards::powers::UsePower;
use crate::cards::seals::Card;
use crate::core::balance::Balance;
use crate::core::sim::Sim;
use crate::units::UnitKind;
use crate::units::combat::Health;

pub fn peaceful(balance: &mut Balance) {
    for kind in [
        UnitKind::Warrior,
        UnitKind::Lancer,
        UnitKind::Archer,
        UnitKind::Monk,
    ] {
        balance.combat_mut(kind).damage = 0.0;
    }
}

pub fn use_power(sim: &mut Sim, slot: usize, target: Option<Vec2>) {
    sim.world_mut().write_message(UsePower { slot, target });
    sim.step();
}

pub fn missing_health(sim: &Sim, unit: Entity) -> f32 {
    let health = sim.get::<Health>(unit);
    health.max - health.current
}

pub fn holding(power: impl Into<Card>, copies: u32) -> Sim {
    let mut sim = Sim::with_balance(peaceful);
    take_copies(&mut sim, power, copies);
    sim.step();
    sim
}

pub fn take_copies(sim: &mut Sim, power: impl Into<Card>, copies: u32) {
    let power = power.into();
    let mut cards = sim.world_mut().resource_mut::<PlayerCards>();
    for _ in 0..copies {
        cards.collection.take_power(power, 4);
    }
}

pub fn sturdy(sim: &mut Sim, unit: Entity) {
    sim.edit::<Health>(unit, |health| *health = Health::full(100_000.0));
}
