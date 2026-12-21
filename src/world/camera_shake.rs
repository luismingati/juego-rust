use bevy::prelude::*;

use crate::world::camera::MainCamera;

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct CameraShake {
    trauma: f32,
    applied: Vec2,
    clock: f32,
}

impl CameraShake {
    pub fn jolt(&mut self, amount: f32) {
        self.trauma = jolted_trauma(self.trauma, amount);
    }

    pub fn trauma(&self) -> f32 {
        self.trauma
    }
}

const MAX_OFFSET: f32 = 5.0;
const DECAY_PER_SEC: f32 = 1.6;
const SHAKE_FREQUENCIES: Vec2 = Vec2::new(37.0, 47.0);

pub fn jolted_trauma(trauma: f32, amount: f32) -> f32 {
    trauma.max(amount).min(1.0)
}

pub fn decayed_trauma(trauma: f32, dt: f32) -> f32 {
    (trauma - DECAY_PER_SEC * dt).max(0.0)
}

pub fn shake_offset(trauma: f32, clock: f32, zoom: f32) -> Vec2 {
    let wobble = Vec2::new(
        (clock * SHAKE_FREQUENCIES.x).sin(),
        (clock * SHAKE_FREQUENCIES.y + 1.3).sin(),
    );
    wobble * trauma * trauma * MAX_OFFSET * zoom
}

pub fn undo_shake(
    mut shake: ResMut<CameraShake>,
    mut camera: Single<&mut Transform, With<MainCamera>>,
) {
    if shake.applied == Vec2::ZERO {
        return;
    }
    camera.translation -= shake.applied.extend(0.0);
    shake.applied = Vec2::ZERO;
}

pub fn apply_shake(
    time: Res<Time<Real>>,
    mut shake: ResMut<CameraShake>,
    camera: Single<(&mut Transform, &Projection), With<MainCamera>>,
) {
    if shake.trauma <= 0.0 {
        return;
    }
    let (mut transform, projection) = camera.into_inner();
    let zoom = match projection {
        Projection::Orthographic(ortho) => ortho.scale,
        _ => 1.0,
    };
    let dt = time.delta_secs();
    shake.clock += dt;
    let offset = shake_offset(shake.trauma, shake.clock, zoom);
    transform.translation += offset.extend(0.0);
    shake.applied = offset;
    shake.trauma = decayed_trauma(shake.trauma, dt);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_jolts_never_stack_past_the_strongest_one() {
        let mut shake = CameraShake::default();
        for _ in 0..50 {
            shake.jolt(0.3);
        }
        assert_eq!(shake.trauma(), 0.3);
        shake.jolt(0.6);
        shake.jolt(0.3);
        assert_eq!(shake.trauma(), 0.6);
        assert_eq!(jolted_trauma(0.3, -1.0), 0.3);
        assert_eq!(jolted_trauma(0.3, 4.0), 1.0);
    }

    #[test]
    fn trauma_fades() {
        assert!(decayed_trauma(0.5, 0.1) < 0.5);
        assert_eq!(decayed_trauma(0.1, 1.0), 0.0);
    }

    #[test]
    fn shake_stays_small_and_vanishes_without_trauma() {
        assert_eq!(shake_offset(0.0, 1.7, 1.5), Vec2::ZERO);
        for step in 0..100 {
            let offset = shake_offset(1.0, step as f32 * 0.013, 1.0);
            assert!(offset.length() <= MAX_OFFSET * 1.5);
        }
    }
}
