use bevy::prelude::*;

use crate::cards::powers::aftermath::PowerAftermath;
use crate::cards::powers::casting::{PowerTargets, damage_enemies_in_area};
use crate::cards::powers::marks::MarkTexts;
use crate::cards::powers::remaining_after;
use crate::cards::powers::{Cast, CastField};
use crate::core::balance::Balance;
use crate::game::GameSet;
use crate::units::burning::kindle;
use crate::units::damage::HitLedger;

pub const MARKS: Option<MarkTexts> = None;

pub struct WildfirePlugin;

impl Plugin for WildfirePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedUpdate, burn_wildfires.in_set(GameSet::Combat));
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[require(PowerAftermath)]
pub struct Wildfire {
    pub radius: f32,
    pub damage_per_sec: f32,
    pub remaining: f32,
}

pub fn cast(cast: &Cast, field: &mut CastField) {
    field.commands.spawn((
        Name::new("Wildfire"),
        Wildfire {
            radius: cast.radius(),
            damage_per_sec: cast.values.amount,
            remaining: cast.values.duration_secs,
        },
        Transform::from_translation(cast.center().extend(0.0)),
    ));
}

pub fn burn_wildfires(
    mut commands: Commands,
    balance: Res<Balance>,
    time: Res<Time>,
    mut fires: Query<(Entity, &mut Wildfire, &Transform)>,
    mut units: PowerTargets,
    mut ledger: HitLedger,
) {
    let dt = time.delta_secs();
    for (entity, mut fire, transform) in &mut fires {
        let struck = damage_enemies_in_area(
            &mut commands,
            &mut units,
            &mut ledger,
            transform.translation.truncate(),
            fire.radius,
            fire.damage_per_sec * dt.min(fire.remaining),
        );
        for struck in struck {
            kindle(&mut commands.entity(struck.enemy), balance.burning.mark());
        }
        fire.remaining = remaining_after(fire.remaining, dt);
        if fire.remaining <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}
