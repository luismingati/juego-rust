use bevy::prelude::*;

use crate::cards::EffectValues;
use crate::cards::powers::marks::MarkTexts;
use crate::cards::powers::remaining_after;
use crate::cards::powers::{Cast, CastField};
use crate::game::GameSet;
use crate::units::Team;

pub const MARKS: Option<MarkTexts> = None;

pub struct WarCryPlugin;

impl Plugin for WarCryPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedUpdate, tick_war_cry.in_set(GameSet::Economy));
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct WarCryBuff {
    pub remaining: f32,
    pub damage_factor: f32,
    pub speed_factor: f32,
}

impl WarCryBuff {
    pub fn from_values(values: EffectValues) -> Self {
        Self {
            remaining: values.duration_secs,
            damage_factor: 1.0 + values.amount,
            speed_factor: 1.0 + values.secondary,
        }
    }

    pub fn lasting(values: EffectValues) -> Self {
        Self {
            remaining: f32::INFINITY,
            ..Self::from_values(values)
        }
    }

    pub fn wears_off(self) -> bool {
        self.remaining.is_finite()
    }
}

pub fn damage_factor(buff: Option<&WarCryBuff>) -> f32 {
    buff.map_or(1.0, |buff| buff.damage_factor)
}

pub fn speed_factor(buff: Option<&WarCryBuff>) -> f32 {
    buff.map_or(1.0, |buff| buff.speed_factor)
}

pub fn receives_war_cry(team: Team) -> bool {
    team == Team::Player
}

pub fn cast(cast: &Cast, field: &mut CastField) {
    for (entity, team, ..) in field.units.iter() {
        if receives_war_cry(*team) {
            field
                .commands
                .entity(entity)
                .insert(WarCryBuff::from_values(cast.values));
        }
    }
}

fn tick_war_cry(
    mut commands: Commands,
    time: Res<Time>,
    mut buffed: Query<(Entity, &mut WarCryBuff)>,
) {
    let dt = time.delta_secs();
    for (entity, mut buff) in &mut buffed {
        buff.remaining = remaining_after(buff.remaining, dt);
        if buff.remaining <= 0.0 {
            commands.entity(entity).remove::<WarCryBuff>();
        }
    }
}
