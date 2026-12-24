use bevy::prelude::*;

use crate::rounds::RunPhase;

pub struct AftermathPlugin;

impl Plugin for AftermathPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnExit(RunPhase::Battle), clear_aftermaths);
    }
}

#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PowerAftermath;

fn clear_aftermaths(mut commands: Commands, pending: Query<Entity, With<PowerAftermath>>) {
    for entity in &pending {
        commands.entity(entity).despawn();
    }
}
