use bevy::prelude::*;

use crate::units::combat::EffectLifetime;
use crate::world::sprites::{Sheet, y_sort_z};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Burst {
    pub name: &'static str,
    pub path: &'static str,
    pub frame: u32,
    pub frames: usize,
    pub fps: f32,
    pub scale: f32,
    pub tint: Color,
    pub lift: f32,
}

const BURST_Z: f32 = 0.1;

pub fn spawn_burst(
    commands: &mut Commands,
    asset_server: &AssetServer,
    layouts: &mut Assets<TextureAtlasLayout>,
    burst: Burst,
    position: Vec2,
) {
    let sheet = Sheet::load(
        asset_server,
        layouts,
        burst.path,
        UVec2::splat(burst.frame),
        burst.frames,
    );
    let mut sprite = sheet.sprite(0);
    sprite.color = burst.tint;
    let lifted = position + Vec2::Y * burst.lift;
    commands.spawn((
        Name::new(burst.name),
        sprite,
        sheet.animation(burst.fps),
        Transform::from_translation(lifted.extend(y_sort_z(position.y) + BURST_Z))
            .with_scale(Vec3::splat(burst.scale)),
        EffectLifetime(Timer::from_seconds(
            burst.frames as f32 / burst.fps,
            TimerMode::Once,
        )),
    ));
}
