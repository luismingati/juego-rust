use bevy::prelude::*;
use bevy::sprite::Anchor;

use crate::game::Scenario;
use crate::grid::Grid;
use crate::sprites::{Sheet, YSort};

pub struct MapPlugin;

impl Plugin for MapPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Grid>().add_systems(
            Startup,
            spawn_props.run_if(resource_equals(Scenario::NewRun)),
        );
    }
}

pub struct MapViewPlugin;

impl Plugin for MapViewPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(WATER_COLOR))
            .add_systems(Startup, spawn_island)
            .add_systems(Update, attach_prop_sprites);
    }
}

pub const TILE: f32 = 64.0;
pub const MAP_WIDTH: u32 = 32;
pub const MAP_HEIGHT: u32 = 20;

const WATER_COLOR: Color = Color::srgb_u8(71, 171, 169);

const TILESET_PATH: &str = "tiny_swords/Terrain/Tileset/Tilemap_color1.png";
const TILESET_COLUMNS: u32 = 9;
const TILESET_ROWS: u32 = 6;
const FOAM_PATH: &str = "tiny_swords/Terrain/Tileset/Water Foam.png";
const FOAM_FRAMES: usize = 16;

const FOAM_Z: f32 = 1.0;
const GROUND_Z: f32 = 2.0;

pub fn map_half_size() -> Vec2 {
    Vec2::new(MAP_WIDTH as f32, MAP_HEIGHT as f32) * TILE / 2.0
}

pub fn tile_to_world(x: f32, y: f32) -> Vec2 {
    Vec2::new(
        (x - (MAP_WIDTH as f32 - 1.0) / 2.0) * TILE,
        (y - (MAP_HEIGHT as f32 - 1.0) / 2.0) * TILE,
    )
}

pub fn walkable_rect() -> Rect {
    let margin = TILE * 0.6;
    let half = map_half_size() - Vec2::splat(margin);
    Rect::from_center_half_size(Vec2::ZERO, half)
}

pub fn ground_tile_index(x: u32, y: u32, width: u32, height: u32) -> usize {
    let column = match x {
        0 => 0,
        x if x == width - 1 => 2,
        _ => 1,
    };
    let row = match y {
        y if y == height - 1 => 0,
        0 => 2,
        _ => 1,
    };
    (row * TILESET_COLUMNS + column) as usize
}

pub fn is_edge_tile(x: u32, y: u32, width: u32, height: u32) -> bool {
    x == 0 || y == 0 || x == width - 1 || y == height - 1
}

fn spawn_island(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    let tileset_layout = layouts.add(TextureAtlasLayout::from_grid(
        UVec2::splat(TILE as u32),
        TILESET_COLUMNS,
        TILESET_ROWS,
        None,
        None,
    ));
    let tileset: Handle<Image> = asset_server.load(TILESET_PATH);
    let foam = Sheet::load(
        &asset_server,
        &mut layouts,
        FOAM_PATH,
        UVec2::splat(192),
        FOAM_FRAMES,
    );

    for y in 0..MAP_HEIGHT {
        for x in 0..MAP_WIDTH {
            let pos = tile_to_world(x as f32, y as f32);
            let index = ground_tile_index(x, y, MAP_WIDTH, MAP_HEIGHT);

            commands.spawn((
                Name::new("Ground"),
                Sprite::from_atlas_image(
                    tileset.clone(),
                    TextureAtlas {
                        layout: tileset_layout.clone(),
                        index,
                    },
                ),
                Transform::from_translation(pos.extend(GROUND_Z)),
            ));

            if is_edge_tile(x, y, MAP_WIDTH, MAP_HEIGHT) {
                let start = ((x * 7 + y * 13) as usize) % FOAM_FRAMES;
                commands.spawn((
                    Name::new("Foam"),
                    foam.sprite(start),
                    foam.animation(10.0),
                    Transform::from_translation(pos.extend(FOAM_Z)),
                ));
            }
        }
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropKind {
    Castle,
    Tree,
    TreeAlt,
    Gold,
    Sheep,
    Bush,
    Rock,
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Footprint {
    pub min: IVec2,
    pub size: IVec2,
}

impl PropKind {
    pub fn footprint_size(self) -> Option<IVec2> {
        match self {
            PropKind::Castle => Some(IVec2::new(5, 3)),
            PropKind::Tree | PropKind::TreeAlt | PropKind::Gold | PropKind::Rock => {
                Some(IVec2::ONE)
            }
            PropKind::Sheep | PropKind::Bush => None,
        }
    }
}

pub fn footprint_for(anchor_tile: IVec2, size: IVec2) -> Footprint {
    Footprint {
        min: IVec2::new(anchor_tile.x - (size.x - 1) / 2, anchor_tile.y),
        size,
    }
}

pub const CASTLE_TILE: IVec2 = IVec2::new(6, 9);

pub const PROP_PLACEMENTS: &[(PropKind, f32, f32)] = &[
    (PropKind::Castle, 6.0, 9.0),
    (PropKind::Tree, 24.0, 16.5),
    (PropKind::TreeAlt, 26.0, 17.0),
    (PropKind::Tree, 28.0, 16.0),
    (PropKind::TreeAlt, 25.0, 14.5),
    (PropKind::Tree, 27.5, 13.5),
    (PropKind::TreeAlt, 29.0, 15.0),
    (PropKind::Tree, 22.0, 15.0),
    (PropKind::Tree, 2.0, 16.5),
    (PropKind::TreeAlt, 14.0, 2.0),
    (PropKind::Gold, 26.0, 3.0),
    (PropKind::Gold, 27.5, 4.0),
    (PropKind::Gold, 28.5, 2.5),
    (PropKind::Sheep, 15.0, 15.0),
    (PropKind::Sheep, 16.5, 16.0),
    (PropKind::Sheep, 17.0, 14.5),
    (PropKind::Bush, 11.0, 13.0),
    (PropKind::Bush, 20.0, 6.0),
    (PropKind::Bush, 4.0, 3.0),
    (PropKind::Rock, 9.0, 4.0),
    (PropKind::Rock, 19.0, 17.0),
    (PropKind::Rock, 22.0, 9.0),
];

pub fn spawn_prop(
    commands: &mut Commands,
    grid: &mut Grid,
    kind: PropKind,
    x: f32,
    y: f32,
) -> Entity {
    let pos = tile_to_world(x, y);
    let mut entity = commands.spawn((
        Name::new(format!("{kind:?}")),
        kind,
        Transform::from_translation(pos.extend(0.0)),
    ));
    if let Some(size) = kind.footprint_size() {
        let anchor = crate::grid::world_to_tile(pos);
        let footprint = footprint_for(anchor, size);
        grid.occupy(footprint.min, footprint.size, entity.id());
        entity.insert(footprint);
    }
    entity.id()
}

fn spawn_props(mut commands: Commands, mut grid: ResMut<Grid>) {
    for (kind, x, y) in PROP_PLACEMENTS {
        spawn_prop(&mut commands, &mut grid, *kind, *x, *y);
    }
}

struct PropArt {
    path: &'static str,
    frame_size: UVec2,
    frames: usize,
    anchor_y: f32,
    fps: f32,
}

const TREE: PropArt = PropArt {
    path: "tiny_swords/Terrain/Resources/Wood/Trees/Tree1.png",
    frame_size: UVec2::new(192, 256),
    frames: 8,
    anchor_y: -0.40,
    fps: 8.0,
};
const TREE_ALT: PropArt = PropArt {
    path: "tiny_swords/Terrain/Resources/Wood/Trees/Tree2.png",
    ..TREE
};
const BUSH: PropArt = PropArt {
    path: "tiny_swords/Terrain/Decorations/Bushes/Bushe1.png",
    frame_size: UVec2::splat(128),
    frames: 8,
    anchor_y: -0.09,
    fps: 8.0,
};
const SHEEP: PropArt = PropArt {
    path: "tiny_swords/Terrain/Resources/Meat/Sheep/Sheep_Idle.png",
    frame_size: UVec2::splat(128),
    frames: 6,
    anchor_y: -0.11,
    fps: 8.0,
};
const GOLD: PropArt = PropArt {
    path: "tiny_swords/Terrain/Resources/Gold/Gold Stones/Gold Stone 1.png",
    frame_size: UVec2::splat(128),
    frames: 1,
    anchor_y: -0.09,
    fps: 1.0,
};
const ROCK: PropArt = PropArt {
    path: "tiny_swords/Terrain/Decorations/Rocks/Rock1.png",
    frame_size: UVec2::splat(64),
    frames: 1,
    anchor_y: -0.25,
    fps: 1.0,
};
const CASTLE: PropArt = PropArt {
    path: "tiny_swords/Buildings/Blue Buildings/Castle.png",
    frame_size: UVec2::new(320, 256),
    frames: 1,
    anchor_y: -0.42,
    fps: 1.0,
};

fn prop_art(kind: PropKind) -> &'static PropArt {
    match kind {
        PropKind::Castle => &CASTLE,
        PropKind::Tree => &TREE,
        PropKind::TreeAlt => &TREE_ALT,
        PropKind::Gold => &GOLD,
        PropKind::Sheep => &SHEEP,
        PropKind::Bush => &BUSH,
        PropKind::Rock => &ROCK,
    }
}

fn attach_prop_sprites(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    query: Query<(Entity, &PropKind), Added<PropKind>>,
) {
    for (entity, kind) in &query {
        let art = prop_art(*kind);
        let sheet = Sheet::load(
            &asset_server,
            &mut layouts,
            art.path,
            art.frame_size,
            art.frames,
        );
        let mut entity_commands = commands.entity(entity);
        entity_commands.insert((
            sheet.sprite(entity.index_u32() as usize),
            Anchor(Vec2::new(0.0, art.anchor_y)),
            YSort,
        ));
        if art.frames > 1 {
            entity_commands.insert(sheet.animation(art.fps));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: u32 = 5;
    const H: u32 = 4;

    #[test]
    fn corners_use_nine_slice_corners() {
        assert_eq!(ground_tile_index(0, H - 1, W, H), 0);
        assert_eq!(ground_tile_index(W - 1, H - 1, W, H), 2);
        assert_eq!(ground_tile_index(0, 0, W, H), 18);
        assert_eq!(ground_tile_index(W - 1, 0, W, H), 20);
    }

    #[test]
    fn edges_and_center() {
        assert_eq!(ground_tile_index(2, H - 1, W, H), 1);
        assert_eq!(ground_tile_index(2, 0, W, H), 19);
        assert_eq!(ground_tile_index(0, 1, W, H), 9);
        assert_eq!(ground_tile_index(W - 1, 1, W, H), 11);
        assert_eq!(ground_tile_index(2, 1, W, H), 10);
    }

    #[test]
    fn edge_detection() {
        assert!(is_edge_tile(0, 2, W, H));
        assert!(is_edge_tile(3, H - 1, W, H));
        assert!(!is_edge_tile(2, 2, W, H));
    }

    #[test]
    fn map_is_centered_on_origin() {
        let bottom_left = tile_to_world(0.0, 0.0);
        let top_right = tile_to_world(MAP_WIDTH as f32 - 1.0, MAP_HEIGHT as f32 - 1.0);
        assert_eq!(bottom_left, -top_right);
        assert_eq!(top_right + Vec2::splat(TILE / 2.0), map_half_size());
    }

    #[test]
    fn castle_footprint_is_centered_on_anchor() {
        let footprint = footprint_for(CASTLE_TILE, IVec2::new(5, 3));
        assert_eq!(footprint.min, IVec2::new(4, 9));
    }

    #[test]
    fn walkable_rect_is_inside_the_island() {
        let rect = walkable_rect();
        let half = map_half_size();
        assert!(rect.max.x < half.x && rect.max.y < half.y);
        assert!(rect.min.x > -half.x && rect.min.y > -half.y);
    }
}
