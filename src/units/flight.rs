use bevy::prelude::*;

use crate::board::influence::UpgradeBoost;
use crate::units::combat::{Health, Target};
use crate::units::siege::{Breach, March};
use crate::units::troops::HealTarget;
use crate::units::{MoveTarget, Path};

#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Fleeing;

pub fn flee(unit: &mut EntityCommands, from: Vec2, field: Rect, speed_boost: f32) {
    unit.remove::<(Health, Target, HealTarget, Breach, March, Path)>()
        .insert((
            Fleeing,
            MoveTarget(Vec2::new(field.max.x, from.y)),
            UpgradeBoost {
                speed: speed_boost,
                ..default()
            },
        ));
}
