use std::collections::HashMap;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::sprite::Anchor;

use crate::board::levels::Specialization;
use crate::board::specializations::Pierced;
use crate::board::squads::SquadMember;
use crate::board::{Board, BoardBuilding, Construction, MAX_CARD_LEVEL};
use crate::units::Faction;
use crate::units::troops::{Nocked, Projectile, faction_file};
use crate::world::sprites::YSort;

pub struct ArrowViewPlugin;

impl Plugin for ArrowViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load_arrow_images).add_systems(
            Update,
            (
                attach_arrow_sprites,
                orient_arrows,
                launch_piercing_arrows,
                fly_piercing_arrows,
            )
                .chain(),
        );
    }
}

const ARROW_FILE: &str = "Archer/Arrow.png";
const ARROW_HEIGHT: f32 = 44.0;
const TRAIL_START: f32 = -8.0;
const TRAIL_NEAR: (f32, f32) = (5.0, 0.6);
const TRAIL_FAR: (f32, f32) = (3.0, 0.3);
const TRAIL_Z: f32 = -0.0001;
const PLAIN_TRAIL: Color = Color::srgb(1.0, 0.97, 0.88);
const FIRE_TRAIL: Color = Color::srgb(1.0, 0.52, 0.16);
const PIERCING_TRAIL: Color = Color::srgb(0.62, 0.92, 1.0);
const GOLD_TRAIL: Color = Color::srgb(1.0, 0.84, 0.3);
const PIERCING_SPEED: f32 = 900.0;
const PIERCING_FADE_FROM: f32 = 0.6;

#[derive(Component)]
struct ArrowSprite(Entity);

#[derive(Component, Clone, Copy, Debug, PartialEq)]
struct BaseAlpha(f32);

#[derive(Resource)]
struct ArrowImages(HashMap<Faction, Handle<Image>>);

fn load_arrow_images(mut commands: Commands, asset_server: Res<AssetServer>) {
    let images = Faction::ALL
        .map(|faction| {
            let image = asset_server.load(faction_file(faction, ARROW_FILE));
            (faction, image)
        })
        .into();
    commands.insert_resource(ArrowImages(images));
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
struct PiercingArrow {
    heading: Vec2,
    reach: f32,
    travelled: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArrowLook {
    pub scale: f32,
    pub trail: f32,
    pub color: Color,
}

const PLAIN_ARROW: ArrowLook = ArrowLook {
    scale: 1.0,
    trail: 0.0,
    color: PLAIN_TRAIL,
};

pub fn arrow_look(level: u8, specialization: Option<Specialization>) -> ArrowLook {
    match level {
        0 | 1 => PLAIN_ARROW,
        level if level < MAX_CARD_LEVEL => ArrowLook {
            scale: 1.15,
            trail: 36.0,
            ..PLAIN_ARROW
        },
        _ => top_arrow_look(specialization),
    }
}

fn top_arrow_look(specialization: Option<Specialization>) -> ArrowLook {
    let (trail, color) = match specialization {
        Some(Specialization::FireArrows | Specialization::Incendiary) => (64.0, FIRE_TRAIL),
        Some(Specialization::PiercingArrows) => (96.0, PIERCING_TRAIL),
        Some(Specialization::HuntingArrows) => (64.0, GOLD_TRAIL),
        _ => (64.0, PLAIN_TRAIL),
    };
    ArrowLook {
        scale: 1.3,
        trail,
        color,
    }
}

pub fn piercing_alpha(progress: f32) -> f32 {
    ((1.0 - progress) / (1.0 - PIERCING_FADE_FROM)).clamp(0.0, 1.0)
}

#[derive(SystemParam)]
struct Shooters<'w, 's> {
    board: Res<'w, Board>,
    members: Query<'w, 's, &'static SquadMember>,
    buildings: Query<'w, 's, &'static BoardBuilding>,
    factions: Query<'w, 's, &'static Faction>,
}

impl Shooters<'_, '_> {
    fn construction(&self, shooter: Entity) -> Option<Construction> {
        match self.members.get(shooter) {
            Ok(member) => self.board.construction(member.lot),
            Err(_) => self
                .buildings
                .get(shooter)
                .ok()
                .map(|building| building.construction),
        }
    }

    fn look(&self, shooter: Entity) -> ArrowLook {
        self.construction(shooter)
            .map_or(PLAIN_ARROW, |construction| {
                arrow_look(construction.level, construction.specialization)
            })
    }

    fn faction(&self, shooter: Entity) -> Faction {
        self.factions.get(shooter).copied().unwrap_or(Faction::Blue)
    }
}

fn spawn_arrow_sprite(
    commands: &mut Commands,
    images: &ArrowImages,
    parent: Entity,
    faction: Faction,
    heading: Vec2,
    look: ArrowLook,
) -> Entity {
    let mut arrow = commands.spawn((
        Sprite::from_image(images.0[&faction].clone()),
        BaseAlpha(1.0),
        Transform::from_xyz(0.0, ARROW_HEIGHT, 0.0)
            .with_rotation(heading_rotation(heading))
            .with_scale(Vec3::splat(look.scale)),
        ChildOf(parent),
    ));
    if look.trail > 0.0 {
        let half = look.trail / 2.0;
        arrow.with_children(|arrow| {
            for (index, (width, alpha)) in [TRAIL_NEAR, TRAIL_FAR].into_iter().enumerate() {
                arrow.spawn((
                    Sprite::from_color(look.color.with_alpha(alpha), Vec2::new(half, width)),
                    BaseAlpha(alpha),
                    Anchor::CENTER_RIGHT,
                    Transform::from_xyz(TRAIL_START - half * index as f32, 0.0, TRAIL_Z),
                ));
            }
        });
    }
    arrow.id()
}

type Released = (With<Projectile>, Without<Nocked>, Without<ArrowSprite>);

fn attach_arrow_sprites(
    mut commands: Commands,
    images: Res<ArrowImages>,
    shooters: Shooters,
    arrows: Query<(Entity, &Projectile), Released>,
) {
    for (entity, projectile) in &arrows {
        let sprite = spawn_arrow_sprite(
            &mut commands,
            &images,
            entity,
            projectile.faction,
            projectile.heading,
            shooters.look(projectile.shooter),
        );
        commands
            .entity(entity)
            .insert((ArrowSprite(sprite), Visibility::default(), YSort));
    }
}

pub fn heading_rotation(heading: Vec2) -> Quat {
    Quat::from_rotation_z(heading.to_angle())
}

fn orient_arrows(
    arrows: Query<(&Projectile, &ArrowSprite), Changed<Projectile>>,
    mut sprites: Query<&mut Transform>,
) {
    for (projectile, sprite) in &arrows {
        if let Ok(mut transform) = sprites.get_mut(sprite.0) {
            transform.rotation = heading_rotation(projectile.heading);
        }
    }
}

fn launch_piercing_arrows(
    mut commands: Commands,
    images: Res<ArrowImages>,
    shooters: Shooters,
    mut pierced: MessageReader<Pierced>,
) {
    for hit in pierced.read() {
        let arrow = commands
            .spawn((
                Name::new("PiercingArrow"),
                PiercingArrow {
                    heading: hit.heading,
                    reach: hit.reach,
                    travelled: 0.0,
                },
                Transform::from_translation(hit.at.extend(0.0)),
                Visibility::default(),
                YSort,
            ))
            .id();
        spawn_arrow_sprite(
            &mut commands,
            &images,
            arrow,
            shooters.faction(hit.shooter),
            hit.heading,
            top_arrow_look(Some(Specialization::PiercingArrows)),
        );
    }
}

fn fly_piercing_arrows(
    mut commands: Commands,
    time: Res<Time>,
    mut arrows: Query<(Entity, &mut PiercingArrow, &mut Transform)>,
    children: Query<&Children>,
    mut sprites: Query<(&BaseAlpha, &mut Sprite)>,
) {
    let step = PIERCING_SPEED * time.delta_secs();
    for (entity, mut arrow, mut transform) in &mut arrows {
        arrow.travelled += step;
        if arrow.travelled >= arrow.reach {
            commands.entity(entity).despawn();
            continue;
        }
        transform.translation += (arrow.heading * step).extend(0.0);
        let alpha = piercing_alpha(arrow.travelled / arrow.reach);
        for part in children.iter_descendants(entity) {
            if let Ok((base, mut sprite)) = sprites.get_mut(part) {
                sprite.color.set_alpha(base.0 * alpha);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrows_grow_and_trail_further_with_each_level() {
        let looks = [1, 2, 3].map(|level| arrow_look(level, None));
        assert_eq!(looks[0], PLAIN_ARROW);
        assert!(looks.windows(2).all(|pair| pair[0].scale < pair[1].scale));
        assert!(looks.windows(2).all(|pair| pair[0].trail < pair[1].trail));
        assert_eq!(arrow_look(7, None), looks[2]);
    }

    #[test]
    fn piercing_arrows_leave_the_longest_trail() {
        let piercing = arrow_look(3, Some(Specialization::PiercingArrows));
        let fire = arrow_look(3, Some(Specialization::FireArrows));
        assert!(piercing.trail > fire.trail);
        assert_ne!(piercing.color, fire.color);
    }

    #[test]
    fn piercing_arrows_fade_only_near_the_end_of_their_reach() {
        assert_eq!(piercing_alpha(0.0), 1.0);
        assert_eq!(piercing_alpha(PIERCING_FADE_FROM), 1.0);
        assert!(piercing_alpha(0.8) < 1.0);
        assert_eq!(piercing_alpha(1.0), 0.0);
    }
}
