use bevy::prelude::*;

use crate::game::GameSet;
use crate::rounds::traits::{WaveTraits, resting_tint, tint_trait_bearers};
use crate::units::appearance::{Appearance, overlaid};
use crate::units::battle_fx::HitFlash;
use crate::world::sprites::{FrameAnimation, Sheet};

pub struct BurningPlugin;

impl Plugin for BurningPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedUpdate, cool_down.in_set(GameSet::Ai));
    }
}

pub struct BurningViewPlugin;

impl Plugin for BurningViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (tint_the_burning, restore_the_cooled)
                .chain()
                .after(tint_trait_bearers),
        );
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Burning {
    pub remaining: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BurningBalance {
    pub secs: f32,
}

impl Default for BurningBalance {
    fn default() -> Self {
        Self { secs: 4.0 }
    }
}

impl Burning {
    pub const ENDLESS: Self = Self {
        remaining: f32::INFINITY,
    };

    pub fn longest(self, other: Self) -> Self {
        Self {
            remaining: self.remaining.max(other.remaining),
        }
    }
}

pub fn kindle(unit: &mut EntityCommands, mark: Burning) {
    unit.entry::<Burning>()
        .and_modify(move |mut burning| *burning = burning.longest(mark))
        .or_insert(mark);
}

impl BurningBalance {
    pub fn mark(&self) -> Burning {
        Burning {
            remaining: self.secs,
        }
    }
}

pub fn cooled(burning: Burning, dt: f32) -> Option<Burning> {
    let remaining = burning.remaining - dt;
    (remaining > 0.0).then_some(Burning { remaining })
}

pub fn cool_down(
    mut commands: Commands,
    time: Res<Time>,
    mut enemies: Query<(Entity, &mut Burning)>,
) {
    for (entity, mut burning) in &mut enemies {
        match cooled(*burning, time.delta_secs()) {
            Some(left) => *burning = left,
            None => {
                commands.entity(entity).remove::<Burning>();
            }
        }
    }
}

const BURNING_TINT: Color = Color::srgb(1.35, 0.62, 0.3);
const FLAME_PATH: &str = "tiny_swords/Particle FX/Fire_01.png";
const FLAME_FRAME: u32 = 64;
const FLAME_FRAMES: usize = 8;
const FLAME_BRIGHT_FRAMES: usize = 4;
const FLAME_FPS: f32 = 10.0;
const FLAME_SCALE: f32 = 1.3;
const FLAME_OFFSET: Vec3 = Vec3::new(0.0, 34.0, 0.03);

#[derive(Component)]
struct Scorched {
    flame: Entity,
}

type Ablaze<'a> = (
    Entity,
    &'a Appearance,
    Option<&'a WaveTraits>,
    &'a mut Sprite,
    Has<Scorched>,
);

fn tint_the_burning(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    mut burning: Query<Ablaze, (With<Burning>, Without<HitFlash>)>,
) {
    for (entity, appearance, traits, mut sprite, scorched) in &mut burning {
        let tint = overlaid(resting_tint(appearance.look.tint, traits), BURNING_TINT);
        if sprite.color != tint {
            sprite.color = tint;
        }
        if scorched {
            continue;
        }
        let sheet = Sheet::load(
            &asset_server,
            &mut layouts,
            FLAME_PATH,
            UVec2::splat(FLAME_FRAME),
            FLAME_FRAMES,
        );
        let flame = commands
            .spawn((
                Name::new("Flame"),
                sheet.sprite(entity.index_u32() as usize % FLAME_BRIGHT_FRAMES),
                FrameAnimation::new(FLAME_BRIGHT_FRAMES, FLAME_FPS),
                Transform::from_translation(FLAME_OFFSET).with_scale(Vec3::splat(FLAME_SCALE)),
                ChildOf(entity),
            ))
            .id();
        commands.entity(entity).try_insert(Scorched { flame });
    }
}

type Cooled = (With<Scorched>, Without<Burning>, Without<HitFlash>);

fn restore_the_cooled(
    mut commands: Commands,
    mut cooled: Query<
        (
            Entity,
            &Scorched,
            &Appearance,
            Option<&WaveTraits>,
            &mut Sprite,
        ),
        Cooled,
    >,
) {
    for (entity, scorched, appearance, traits, mut sprite) in &mut cooled {
        sprite.color = resting_tint(appearance.look.tint, traits);
        commands.entity(scorched.flame).despawn();
        commands.entity(entity).remove::<Scorched>();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_mark_never_shortens_the_flames() {
        let mark = BurningBalance { secs: 4.0 }.mark();
        let fading = Burning { remaining: 1.0 };
        assert_eq!(fading.longest(mark), mark);
        assert_eq!(Burning::ENDLESS.longest(mark), Burning::ENDLESS);
        assert_eq!(cooled(Burning::ENDLESS, 1_000.0), Some(Burning::ENDLESS));
    }

    #[test]
    fn the_flames_die_out_after_a_few_seconds() {
        let mark = BurningBalance { secs: 1.0 }.mark();
        let left = cooled(mark, 0.75).unwrap();
        assert!((left.remaining - 0.25).abs() < 1e-6);
        assert_eq!(cooled(left, 0.25), None);
    }
}
