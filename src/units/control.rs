use bevy::prelude::*;

use crate::core::grid::{Grid, world_to_tile};
use crate::game::GameSet;
use crate::rounds::WaveEnemy;
use crate::units::{Team, follow_paths};
use crate::world::map::{TILE, walkable_rect};

pub struct ControlPlugin;

impl Plugin for ControlPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedUpdate, wear_off.in_set(GameSet::Ai))
            .add_systems(
                FixedUpdate,
                slide_the_pushed
                    .in_set(GameSet::Movement)
                    .after(follow_paths),
            );
    }
}

pub struct ControlViewPlugin;

impl Plugin for ControlViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (crown_the_stunned, spin_stars, clear_stars).chain());
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ControlBalance {
    pub push_speed: f32,
    pub push_rest_secs: f32,
}

impl Default for ControlBalance {
    fn default() -> Self {
        Self {
            push_speed: 8.0 * TILE,
            push_rest_secs: 1.0,
        }
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Stunned {
    pub remaining: f32,
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Pushed {
    pub distance: f32,
    pub rest: f32,
}

pub fn yields_to_control(team: Team, enemy: Option<&WaveEnemy>) -> bool {
    team == Team::Enemy && !enemy.is_some_and(|enemy| enemy.spec.is_boss())
}

pub fn renewed(current: Option<&Stunned>, secs: f32) -> Stunned {
    Stunned {
        remaining: current.map_or(secs, |stunned| stunned.remaining.max(secs)),
    }
}

pub fn pushed_step(pushed: Pushed, stride: f32) -> (Pushed, f32) {
    let step = pushed.distance.min(stride);
    let left = Pushed {
        distance: pushed.distance - step,
        ..pushed
    };
    (left, step)
}

fn wear_off(
    mut commands: Commands,
    time: Res<Time>,
    mut stunned: Query<(Entity, &mut Stunned)>,
    mut pushed: Query<(Entity, &mut Pushed)>,
) {
    let dt = time.delta_secs();
    for (entity, mut stun) in &mut stunned {
        stun.remaining -= dt;
        if stun.remaining <= 0.0 {
            commands.entity(entity).remove::<Stunned>();
        }
    }
    for (entity, mut push) in &mut pushed {
        push.rest -= dt;
        if push.rest <= 0.0 {
            commands.entity(entity).remove::<Pushed>();
        }
    }
}

fn slide_the_pushed(
    time: Res<Time>,
    balance: Res<crate::core::balance::Balance>,
    grid: Res<Grid>,
    mut pushed: Query<(&mut Pushed, &mut Transform)>,
) {
    let bounds = walkable_rect();
    let stride = balance.control.push_speed * time.delta_secs();
    for (mut push, mut transform) in &mut pushed {
        if push.distance <= 0.0 {
            continue;
        }
        let (left, step) = pushed_step(*push, stride);
        let from = transform.translation.truncate();
        let to = (from + Vec2::X * step).clamp(bounds.min, bounds.max);
        let tile = world_to_tile(to);
        if tile != world_to_tile(from) && !grid.is_free(tile) {
            push.distance = 0.0;
            continue;
        }
        *push = left;
        transform.translation.x = to.x;
    }
}

const STAR_COUNT: usize = 3;
const STAR_SIZE: f32 = 11.0;
const STAR_ORBIT: Vec2 = Vec2::new(24.0, 8.0);
const STAR_HEIGHT: f32 = 72.0;
const STAR_Z: f32 = 0.08;
const STAR_TURNS_PER_SEC: f32 = 0.9;
const STAR_COLOR: Color = Color::srgb(1.0, 0.92, 0.35);

#[derive(Component)]
struct StunCrown(Entity);

#[derive(Component)]
struct StunStar(usize);

fn star_offset(index: usize, secs: f32) -> Vec2 {
    let share = index as f32 / STAR_COUNT as f32;
    let angle = std::f32::consts::TAU * (share + secs * STAR_TURNS_PER_SEC);
    Vec2::new(angle.cos(), angle.sin()) * STAR_ORBIT
}

fn crown_the_stunned(
    mut commands: Commands,
    stunned: Query<Entity, (With<Stunned>, With<Sprite>, Without<StunCrown>)>,
) {
    for unit in &stunned {
        let crown = commands
            .spawn((
                Name::new("StunCrown"),
                Transform::from_xyz(0.0, STAR_HEIGHT, STAR_Z),
                Visibility::default(),
                ChildOf(unit),
            ))
            .with_children(|crown| {
                for index in 0..STAR_COUNT {
                    crown.spawn((
                        StunStar(index),
                        Sprite::from_color(STAR_COLOR, Vec2::splat(STAR_SIZE)),
                        Transform::from_translation(star_offset(index, 0.0).extend(0.0))
                            .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_4)),
                    ));
                }
            })
            .id();
        commands.entity(unit).try_insert(StunCrown(crown));
    }
}

fn spin_stars(time: Res<Time>, mut stars: Query<(&StunStar, &mut Transform)>) {
    for (star, mut transform) in &mut stars {
        let offset = star_offset(star.0, time.elapsed_secs());
        transform.translation.x = offset.x;
        transform.translation.y = offset.y;
    }
}

fn clear_stars(mut commands: Commands, recovered: Query<(Entity, &StunCrown), Without<Stunned>>) {
    for (unit, crown) in &recovered {
        commands.entity(crown.0).despawn();
        commands.entity(unit).remove::<StunCrown>();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_stun_renews_the_time_without_adding() {
        assert_eq!(renewed(None, 1.5), Stunned { remaining: 1.5 });
        let running = Stunned { remaining: 0.4 };
        assert_eq!(renewed(Some(&running), 1.5), Stunned { remaining: 1.5 });
        let longer = Stunned { remaining: 2.5 };
        assert_eq!(renewed(Some(&longer), 1.5), longer);
    }

    #[test]
    fn the_push_never_goes_past_its_distance() {
        let push = Pushed {
            distance: 10.0,
            rest: 1.0,
        };
        let (left, step) = pushed_step(push, 6.0);
        assert_eq!((left.distance, step), (4.0, 6.0));
        let (left, step) = pushed_step(left, 6.0);
        assert_eq!((left.distance, step), (0.0, 4.0));
    }
}
