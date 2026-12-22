use bevy::prelude::*;
use bevy::sprite::Anchor;

use crate::core::balance::Balance;
use crate::core::grid::{Grid, footprint_rect, tile_center};
use crate::game::GameSet;
use crate::meta::loadout::RunLoadout;
use crate::meta::relics::loadout_effects;
use crate::rounds::restart::RunSetup;
use crate::units::Team;
use crate::units::combat::Health;
use crate::world::map::{CASTLE_TILE, Footprint, footprint_for};
use crate::world::sprites::YSort;

pub mod destruction;
pub mod seal_house;
pub mod tower;
pub mod works;
pub mod works_panel;

pub struct BuildingsPlugin;

impl Plugin for BuildingsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(RunSetup, spawn_starting_castle)
            .add_systems(FixedUpdate, destroy_buildings.in_set(GameSet::Cleanup));
        app.add_plugins((
            destruction::DestructionPlugin,
            tower::TowerPlugin,
            works::WorksPlugin,
        ));
    }
}

pub struct BuildingsViewPlugin;

impl Plugin for BuildingsViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, attach_building_sprites);
        app.add_plugins((
            destruction::DestructionViewPlugin,
            works_panel::WorksPanelPlugin,
        ));
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BuildingKind {
    Castle,
    House,
    Barracks,
    Tower,
    Archery,
    Monastery,
}

impl BuildingKind {
    pub fn name(self) -> &'static str {
        match self {
            BuildingKind::Castle => "Castelo",
            BuildingKind::House => "Alojamento",
            BuildingKind::Barracks => "Quartel",
            BuildingKind::Tower => "Torre",
            BuildingKind::Archery => "Arquearia",
            BuildingKind::Monastery => "Monastério",
        }
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Building {
    pub kind: BuildingKind,
}

pub fn castle_min_tile() -> IVec2 {
    footprint_for(CASTLE_TILE, Balance::default().castle.size).min
}

pub fn building_anchor(footprint: &Footprint) -> Vec2 {
    Vec2::new(
        footprint_rect(footprint).center().x,
        tile_center(footprint.min).y,
    )
}

pub fn spawn_building(
    commands: &mut Commands,
    grid: &mut Grid,
    balance: &Balance,
    kind: BuildingKind,
    min: IVec2,
) -> Entity {
    let stats = balance.building(kind);
    let footprint = Footprint {
        min,
        size: stats.size,
    };
    let entity = commands
        .spawn((
            Name::new(kind.name()),
            Building { kind },
            Team::Player,
            footprint,
            Health::full(stats.max_health),
            Transform::from_translation(building_anchor(&footprint).extend(0.0)),
        ))
        .id();
    grid.occupy(footprint.min, footprint.size, entity);
    entity
}

pub fn founding_castle_health(balance: &Balance, loadout: &RunLoadout) -> f32 {
    let relics = loadout_effects(loadout, balance).castle_health;
    (balance.castle.max_health + relics) * loadout.crest_rules(balance).castle_health
}

fn spawn_starting_castle(
    mut commands: Commands,
    mut grid: ResMut<Grid>,
    balance: Res<Balance>,
    loadout: Res<RunLoadout>,
) {
    let castle = spawn_building(
        &mut commands,
        &mut grid,
        &balance,
        BuildingKind::Castle,
        castle_min_tile(),
    );
    commands
        .entity(castle)
        .insert(Health::full(founding_castle_health(&balance, &loadout)));
}

fn destroy_buildings(
    mut commands: Commands,
    mut grid: ResMut<Grid>,
    buildings: Query<(Entity, &Building, &Health)>,
) {
    for (entity, building, health) in &buildings {
        if building.kind == BuildingKind::Castle || !health.is_dead() {
            continue;
        }
        grid.release(entity);
        commands.entity(entity).despawn();
    }
}

struct BuildingArt {
    path: &'static str,
    anchor_y: f32,
}

fn building_art(kind: BuildingKind) -> BuildingArt {
    match kind {
        BuildingKind::Castle => BuildingArt {
            path: "tiny_swords/Buildings/Blue Buildings/Castle.png",
            anchor_y: -0.42,
        },
        BuildingKind::House => BuildingArt {
            path: "tiny_swords/Buildings/Blue Buildings/House1.png",
            anchor_y: -0.28,
        },
        BuildingKind::Barracks => BuildingArt {
            path: "tiny_swords/Buildings/Blue Buildings/Barracks.png",
            anchor_y: -0.363,
        },
        BuildingKind::Tower => BuildingArt {
            path: "tiny_swords/Buildings/Blue Buildings/Tower.png",
            anchor_y: -0.305,
        },
        BuildingKind::Archery => BuildingArt {
            path: "tiny_swords/Buildings/Blue Buildings/Archery.png",
            anchor_y: -0.344,
        },
        BuildingKind::Monastery => BuildingArt {
            path: "tiny_swords/Buildings/Blue Buildings/Monastery.png",
            anchor_y: -0.394,
        },
    }
}

pub fn building_image_path(kind: BuildingKind) -> &'static str {
    building_art(kind).path
}

pub fn building_sprite(asset_server: &AssetServer, kind: BuildingKind) -> (Sprite, Anchor) {
    let art = building_art(kind);
    (
        Sprite::from_image(asset_server.load(art.path)),
        Anchor(Vec2::new(0.0, art.anchor_y)),
    )
}

fn attach_building_sprites(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    buildings: Query<(Entity, &Building), Added<Building>>,
) {
    for (entity, building) in &buildings {
        let (sprite, anchor) = building_sprite(&asset_server, building.kind);
        commands.entity(entity).insert((sprite, anchor, YSort));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::sim::Sim;

    #[test]
    fn castle_keeps_its_place_on_the_map() {
        assert_eq!(castle_min_tile(), IVec2::new(2, 9));
        let footprint = Footprint {
            min: castle_min_tile(),
            size: IVec2::new(5, 3),
        };
        assert_eq!(building_anchor(&footprint), tile_center(CASTLE_TILE));
    }

    #[test]
    fn new_run_places_the_castle_with_full_health() {
        let mut sim = Sim::new_run();
        sim.step();
        let castle = sim.grid().occupant(CASTLE_TILE).unwrap();
        assert_eq!(sim.get::<Building>(castle).kind, BuildingKind::Castle);
        let max = sim.resource::<Balance>().castle.max_health;
        assert_eq!(sim.get::<Health>(castle), Health::full(max));
    }

    #[test]
    fn destroyed_building_frees_its_tiles() {
        let mut sim = Sim::new();
        let spot = IVec2::new(12, 6);
        let tower = sim.spawn_building(BuildingKind::Tower, spot);
        assert!(!sim.grid().is_free(spot));
        sim.edit::<Health>(tower, |h| h.current = 0.0);
        sim.step();
        assert!(!sim.is_alive(tower));
        assert!(sim.grid().is_area_free(spot, IVec2::new(2, 2)));
    }
}
