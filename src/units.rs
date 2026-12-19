use bevy::prelude::*;
use bevy::sprite::Anchor;

use crate::map::tile_to_world;
use crate::sprites::{FrameAnimation, Sheet, YSort};

pub struct UnitsPlugin;

impl Plugin for UnitsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreStartup, load_unit_sprites)
            .add_systems(Startup, spawn_starting_units)
            .add_systems(Update, (move_units, sync_unit_animation).chain());
    }
}

const UNIT_FRAME: u32 = 192;
const UNIT_ANCHOR: Anchor = Anchor(Vec2::new(0.0, -0.167));
const ANIMATION_FPS: f32 = 10.0;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnitKind {
    Pawn,
    Warrior,
}

impl UnitKind {
    fn speed(self) -> f32 {
        match self {
            UnitKind::Pawn => 170.0,
            UnitKind::Warrior => 150.0,
        }
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnitAnim {
    Idle,
    Run,
}

#[derive(Component)]
pub struct Unit {
    pub speed: f32,
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct MoveTarget(pub Vec2);

#[derive(Resource)]
pub struct UnitSprites {
    pawn_idle: Sheet,
    pawn_run: Sheet,
    warrior_idle: Sheet,
    warrior_run: Sheet,
}

impl UnitSprites {
    fn get(&self, kind: UnitKind, anim: UnitAnim) -> &Sheet {
        match (kind, anim) {
            (UnitKind::Pawn, UnitAnim::Idle) => &self.pawn_idle,
            (UnitKind::Pawn, UnitAnim::Run) => &self.pawn_run,
            (UnitKind::Warrior, UnitAnim::Idle) => &self.warrior_idle,
            (UnitKind::Warrior, UnitAnim::Run) => &self.warrior_run,
        }
    }
}

fn load_unit_sprites(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    let mut load = |path: &str, frames: usize| {
        Sheet::load(
            &asset_server,
            &mut layouts,
            &format!("tiny_swords/Units/Blue Units/{path}"),
            UVec2::splat(UNIT_FRAME),
            frames,
        )
    };
    commands.insert_resource(UnitSprites {
        pawn_idle: load("Pawn/Pawn_Idle.png", 8),
        pawn_run: load("Pawn/Pawn_Run.png", 6),
        warrior_idle: load("Warrior/Warrior_Idle.png", 8),
        warrior_run: load("Warrior/Warrior_Run.png", 6),
    });
}

fn spawn_unit(
    commands: &mut Commands,
    sprites: &UnitSprites,
    kind: UnitKind,
    pos: Vec2,
    seed: usize,
) {
    let sheet = sprites.get(kind, UnitAnim::Idle);
    commands.spawn((
        Name::new(format!("{kind:?}")),
        Unit {
            speed: kind.speed(),
        },
        kind,
        UnitAnim::Idle,
        sheet.sprite(seed),
        sheet.animation(ANIMATION_FPS),
        UNIT_ANCHOR,
        Transform::from_translation(pos.extend(0.0)),
        YSort,
    ));
}

fn spawn_starting_units(mut commands: Commands, sprites: Res<UnitSprites>) {
    let warriors = [(9.0, 10.5), (10.0, 10.0), (9.0, 8.5), (10.0, 8.0)];
    let pawns = [(7.0, 6.5), (8.5, 6.0), (5.5, 6.0)];

    for (i, (x, y)) in warriors.into_iter().enumerate() {
        spawn_unit(
            &mut commands,
            &sprites,
            UnitKind::Warrior,
            tile_to_world(x, y),
            i * 3,
        );
    }
    for (i, (x, y)) in pawns.into_iter().enumerate() {
        spawn_unit(
            &mut commands,
            &sprites,
            UnitKind::Pawn,
            tile_to_world(x, y),
            i * 5,
        );
    }
}

pub fn step_towards(from: Vec2, to: Vec2, max_distance: f32) -> (Vec2, bool) {
    let offset = to - from;
    let distance = offset.length();
    if distance <= max_distance {
        (to, true)
    } else {
        (from + offset / distance * max_distance, false)
    }
}

fn move_units(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &Unit, &MoveTarget, &mut Transform, &mut Sprite)>,
) {
    for (entity, unit, target, mut transform, mut sprite) in &mut query {
        let from = transform.translation.truncate();
        let (next, arrived) = step_towards(from, target.0, unit.speed * time.delta_secs());

        let dx = next.x - from.x;
        if dx.abs() > f32::EPSILON {
            sprite.flip_x = dx < 0.0;
        }
        transform.translation.x = next.x;
        transform.translation.y = next.y;

        if arrived {
            commands.entity(entity).remove::<MoveTarget>();
        }
    }
}

fn sync_unit_animation(
    sprites: Res<UnitSprites>,
    mut query: Query<
        (
            &UnitKind,
            &mut UnitAnim,
            &mut Sprite,
            &mut FrameAnimation,
            Has<MoveTarget>,
        ),
        With<Unit>,
    >,
) {
    for (kind, mut current, mut sprite, mut animation, moving) in &mut query {
        let wanted = if moving {
            UnitAnim::Run
        } else {
            UnitAnim::Idle
        };
        if *current == wanted {
            continue;
        }
        *current = wanted;

        let sheet = sprites.get(*kind, wanted);
        let flip_x = sprite.flip_x;
        *sprite = sheet.sprite(0);
        sprite.flip_x = flip_x;
        *animation = sheet.animation(ANIMATION_FPS);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn step_moves_by_max_distance() {
        let (pos, arrived) = step_towards(Vec2::ZERO, Vec2::new(10.0, 0.0), 3.0);
        assert_eq!(pos, Vec2::new(3.0, 0.0));
        assert!(!arrived);
    }

    #[test]
    fn step_snaps_to_target_when_close() {
        let target = Vec2::new(1.0, 1.0);
        let (pos, arrived) = step_towards(Vec2::ZERO, target, 5.0);
        assert_eq!(pos, target);
        assert!(arrived);
    }

    #[test]
    fn step_at_target_is_arrived() {
        let (pos, arrived) = step_towards(Vec2::ONE, Vec2::ONE, 0.0);
        assert_eq!(pos, Vec2::ONE);
        assert!(arrived);
    }
}
