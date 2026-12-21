use bevy::prelude::*;
use bevy::sprite::Anchor;

use crate::buildings::{Building, BuildingKind};
use crate::core::grid::footprint_rect;
use crate::game::GameSet;
use crate::units::combat::{CombatStep, EffectLifetime, Health, HealthBarPlacement};
use crate::world::map::Footprint;
use crate::world::sprites::{Sheet, y_sort_z};

pub struct DestructionPlugin;

impl Plugin for DestructionPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<BuildingDestroyed>()
            .add_message::<CastleDestroyed>()
            .add_systems(
                FixedUpdate,
                announce_fallen_buildings
                    .in_set(GameSet::Combat)
                    .after(CombatStep::Apply),
            );
    }
}

pub struct DestructionViewPlugin;

impl Plugin for DestructionViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (place_building_health_bars, explode_buildings, burn_castle),
        );
    }
}

#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct BuildingDestroyed {
    pub entity: Entity,
    pub kind: BuildingKind,
    pub footprint: Footprint,
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct CastleDestroyed {
    pub castle: Entity,
}

#[derive(Component, Clone, Copy, Debug, Default)]
pub struct Fallen;

pub fn announce_fallen_buildings(
    mut commands: Commands,
    buildings: Query<(Entity, &Building, &Footprint, &Health), Without<Fallen>>,
    mut destroyed: MessageWriter<BuildingDestroyed>,
    mut castle_fallen: MessageWriter<CastleDestroyed>,
) {
    for (entity, building, footprint, health) in &buildings {
        if !health.is_dead() {
            continue;
        }
        commands.entity(entity).insert(Fallen);
        if building.kind == BuildingKind::Castle {
            castle_fallen.write(CastleDestroyed { castle: entity });
        } else {
            destroyed.write(BuildingDestroyed {
                entity,
                kind: building.kind,
                footprint: *footprint,
            });
        }
    }
}

const EXPLOSION_PATH: &str = "tiny_swords/Particle FX/Explosion_01.png";
const EXPLOSION_FRAME: u32 = 192;
const EXPLOSION_FRAMES: usize = 8;
const EXPLOSION_FPS: f32 = 12.0;
const EXPLOSION_SCALE_PER_TILE: f32 = 0.6;
const FIRE_PATH: &str = "tiny_swords/Particle FX/Fire_01.png";
const FIRE_FRAME: u32 = 64;
const FIRE_FRAMES: usize = 8;
const FIRE_FPS: f32 = 10.0;
const FIRE_SCALE: f32 = 1.5;
const CASTLE_FIRES: [Vec2; 4] = [
    Vec2::new(-90.0, 70.0),
    Vec2::new(-20.0, 140.0),
    Vec2::new(60.0, 95.0),
    Vec2::new(105.0, 40.0),
];
const BAR_GAP: f32 = 6.0;
const BAR_SCALE_PER_TILE: f32 = 0.7;

pub fn bar_height_above_anchor(sprite_height: f32, anchor_y: f32) -> f32 {
    (0.5 - anchor_y) * sprite_height + BAR_GAP
}

pub fn explosion_scale(footprint: &Footprint) -> f32 {
    footprint.size.max_element() as f32 * EXPLOSION_SCALE_PER_TILE
}

fn place_building_health_bars(
    mut commands: Commands,
    images: Res<Assets<Image>>,
    buildings: Query<
        (Entity, &Footprint, &Sprite, &Anchor),
        (With<Building>, Without<HealthBarPlacement>),
    >,
) {
    for (entity, footprint, sprite, anchor) in &buildings {
        let Some(image) = images.get(&sprite.image) else {
            continue;
        };
        commands.entity(entity).insert(HealthBarPlacement {
            height: bar_height_above_anchor(image.size_f32().y, anchor.0.y),
            scale: footprint.size.x as f32 * BAR_SCALE_PER_TILE,
        });
    }
}

fn explode_buildings(
    mut commands: Commands,
    mut destroyed: MessageReader<BuildingDestroyed>,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    for fallen in destroyed.read() {
        let sheet = Sheet::load(
            &asset_server,
            &mut layouts,
            EXPLOSION_PATH,
            UVec2::splat(EXPLOSION_FRAME),
            EXPLOSION_FRAMES,
        );
        let rect = footprint_rect(&fallen.footprint);
        let center = rect.center();
        commands.spawn((
            Name::new("Explosion"),
            sheet.sprite(0),
            sheet.animation(EXPLOSION_FPS),
            Transform::from_translation(center.extend(y_sort_z(rect.min.y)))
                .with_scale(Vec3::splat(explosion_scale(&fallen.footprint))),
            EffectLifetime(Timer::from_seconds(
                EXPLOSION_FRAMES as f32 / EXPLOSION_FPS,
                TimerMode::Once,
            )),
        ));
    }
}

fn burn_castle(
    mut commands: Commands,
    mut fallen: MessageReader<CastleDestroyed>,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    for event in fallen.read() {
        let sheet = Sheet::load(
            &asset_server,
            &mut layouts,
            FIRE_PATH,
            UVec2::splat(FIRE_FRAME),
            FIRE_FRAMES,
        );
        for (i, offset) in CASTLE_FIRES.iter().enumerate() {
            commands.spawn((
                Name::new("CastleFire"),
                sheet.sprite(i * 3),
                sheet.animation(FIRE_FPS),
                Transform::from_translation(offset.extend(0.02))
                    .with_scale(Vec3::splat(FIRE_SCALE)),
                ChildOf(event.castle),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::grid::footprint_tiles;
    use crate::core::sim::Sim;
    use crate::units::UnitKind;
    use bevy::ecs::message::Messages;

    fn destroyed(sim: &Sim) -> Vec<BuildingDestroyed> {
        let messages = sim.world().resource::<Messages<BuildingDestroyed>>();
        messages.iter_current_update_messages().copied().collect()
    }

    fn castle_messages(sim: &Sim) -> usize {
        let messages = sim.world().resource::<Messages<CastleDestroyed>>();
        messages.iter_current_update_messages().count()
    }

    #[test]
    fn bar_sits_just_above_the_sprite() {
        assert_eq!(bar_height_above_anchor(200.0, -0.5), 200.0 + BAR_GAP);
        assert_eq!(bar_height_above_anchor(200.0, 0.0), 100.0 + BAR_GAP);
    }

    #[test]
    fn bigger_buildings_explode_bigger() {
        let house = Footprint {
            min: IVec2::ZERO,
            size: IVec2::new(2, 2),
        };
        let castle = Footprint {
            min: IVec2::ZERO,
            size: IVec2::new(5, 3),
        };
        assert!(explosion_scale(&castle) > explosion_scale(&house));
    }

    #[test]
    fn destroyed_house_frees_the_grid_and_is_announced() {
        let mut sim = Sim::new();
        let min = IVec2::new(10, 10);
        let house = sim.spawn_building(BuildingKind::House, min);
        sim.edit::<Health>(house, |h| h.current = 0.0);
        sim.step();
        assert!(!sim.is_alive(house));
        let footprint = Footprint {
            min,
            size: IVec2::new(2, 2),
        };
        assert!(footprint_tiles(min, footprint.size).all(|t| sim.grid().is_free(t)));
        let announced = destroyed(&sim);
        assert_eq!(announced.len(), 1);
        assert_eq!(announced[0].entity, house);
        assert_eq!(announced[0].footprint, footprint);
    }

    #[test]
    fn castle_at_zero_health_stays_and_is_announced_once() {
        let mut sim = Sim::new();
        let castle = sim.spawn_castle();
        sim.edit::<Health>(castle, |h| h.current = 0.0);
        sim.step();
        assert!(sim.is_alive(castle));
        assert_eq!(castle_messages(&sim), 1);
        sim.step();
        assert_eq!(castle_messages(&sim), 0);
        assert!(sim.has::<Fallen>(castle));
        assert!(destroyed(&sim).is_empty());
    }

    #[test]
    fn enemies_bring_a_castle_down() {
        let mut sim = Sim::with_balance(|b| b.castle.max_health = 30.0);
        let castle = sim.spawn_castle();
        sim.spawn_enemy(UnitKind::Warrior, IVec2::new(12, 10));
        let fell = sim.run_until(20.0, |sim| sim.has::<Fallen>(castle));
        assert!(fell);
        assert!(sim.is_alive(castle));
    }
}
