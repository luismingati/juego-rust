use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::world::camera_shake::{CameraShake, apply_shake, undo_shake};
use crate::world::map::{map_half_size, tile_to_world};

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CameraShake>()
            .add_systems(Startup, spawn_camera)
            .configure_sets(Update, FrameCamera.after(undo_shake).before(pan_with_keys))
            .add_systems(
                Update,
                (undo_shake, pan_with_keys, pan_with_mouse, zoom, apply_shake).chain(),
            );
    }
}

#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FrameCamera;

#[derive(Component)]
pub struct MainCamera;

const PAN_SPEED: f32 = 700.0;
const MIN_ZOOM: f32 = 0.4;
const MAX_ZOOM: f32 = 2.0;
const ZOOM_STEP: f32 = 0.1;

const START_TILE: (f32, f32) = (18.0, 10.0);
const START_ZOOM: f32 = 1.5;

fn spawn_camera(mut commands: Commands) {
    let start = tile_to_world(START_TILE.0, START_TILE.1);
    commands.spawn((
        Name::new("Camera"),
        Camera2d,
        Msaa::Off,
        MainCamera,
        Projection::Orthographic(OrthographicProjection {
            scale: START_ZOOM,
            ..OrthographicProjection::default_2d()
        }),
        Transform::from_translation(start.extend(0.0)),
    ));
}

pub fn clamp_to_map(position: Vec2, half_map: Vec2) -> Vec2 {
    position.clamp(-half_map, half_map)
}

pub fn apply_zoom(scale: f32, scroll_lines: f32) -> f32 {
    (scale * (1.0 - scroll_lines * ZOOM_STEP)).clamp(MIN_ZOOM, MAX_ZOOM)
}

fn pan_direction(keys: &ButtonInput<KeyCode>) -> Vec2 {
    let mut dir = Vec2::ZERO;
    if keys.any_pressed([KeyCode::KeyW, KeyCode::ArrowUp]) {
        dir.y += 1.0;
    }
    if keys.any_pressed([KeyCode::KeyS, KeyCode::ArrowDown]) {
        dir.y -= 1.0;
    }
    if keys.any_pressed([KeyCode::KeyD, KeyCode::ArrowRight]) {
        dir.x += 1.0;
    }
    if keys.any_pressed([KeyCode::KeyA, KeyCode::ArrowLeft]) {
        dir.x -= 1.0;
    }
    dir.normalize_or_zero()
}

fn current_scale(projection: &Projection) -> f32 {
    match projection {
        Projection::Orthographic(ortho) => ortho.scale,
        _ => 1.0,
    }
}

fn pan_with_keys(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    camera: Single<(&mut Transform, &Projection), With<MainCamera>>,
) {
    let (mut transform, projection) = camera.into_inner();
    let dir = pan_direction(&keys);
    if dir == Vec2::ZERO {
        return;
    }
    let delta = dir * PAN_SPEED * current_scale(projection) * time.delta_secs();
    let next = clamp_to_map(transform.translation.truncate() + delta, map_half_size());
    transform.translation = next.extend(transform.translation.z);
}

fn pan_with_mouse(
    buttons: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    camera: Single<(&mut Transform, &Projection), With<MainCamera>>,
) {
    if !buttons.pressed(MouseButton::Middle) || motion.delta == Vec2::ZERO {
        return;
    }
    let (mut transform, projection) = camera.into_inner();
    let delta = Vec2::new(-motion.delta.x, motion.delta.y) * current_scale(projection);
    let next = clamp_to_map(transform.translation.truncate() + delta, map_half_size());
    transform.translation = next.extend(transform.translation.z);
}

fn zoom(
    scroll: Res<AccumulatedMouseScroll>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut projection: Single<&mut Projection, With<MainCamera>>,
) {
    if scroll.delta.y == 0.0 || window.cursor_position().is_none() {
        return;
    }
    let lines = match scroll.unit {
        MouseScrollUnit::Line => scroll.delta.y,
        MouseScrollUnit::Pixel => scroll.delta.y / 20.0,
    };
    if let Projection::Orthographic(ortho) = projection.as_mut() {
        ortho.scale = apply_zoom(ortho.scale, lines);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamp_keeps_inside_positions() {
        let half = Vec2::new(100.0, 50.0);
        assert_eq!(
            clamp_to_map(Vec2::new(10.0, -20.0), half),
            Vec2::new(10.0, -20.0)
        );
    }

    #[test]
    fn clamp_limits_outside_positions() {
        let half = Vec2::new(100.0, 50.0);
        assert_eq!(
            clamp_to_map(Vec2::new(500.0, -90.0), half),
            Vec2::new(100.0, -50.0)
        );
    }

    #[test]
    fn scrolling_up_zooms_in() {
        assert!(apply_zoom(1.0, 1.0) < 1.0);
        assert!(apply_zoom(1.0, -1.0) > 1.0);
    }

    #[test]
    fn zoom_is_clamped() {
        assert_eq!(apply_zoom(MIN_ZOOM, 5.0), MIN_ZOOM);
        assert_eq!(apply_zoom(MAX_ZOOM, -5.0), MAX_ZOOM);
    }
}
