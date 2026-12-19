use bevy::prelude::*;
use bevy::sprite::Anchor;

use crate::sprites::{Sheet, YSort};

pub struct MapPlugin;

impl Plugin for MapPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(WATER_COLOR))
            .add_systems(Startup, (spawn_island, spawn_decorations));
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

struct Prop {
    path: &'static str,
    frame_size: UVec2,
    frames: usize,
    anchor_y: f32,
    fps: f32,
}

const TREE: Prop = Prop {
    path: "tiny_swords/Terrain/Resources/Wood/Trees/Tree1.png",
    frame_size: UVec2::new(192, 256),
    frames: 8,
    anchor_y: -0.40,
    fps: 8.0,
};
const TREE_ALT: Prop = Prop {
    path: "tiny_swords/Terrain/Resources/Wood/Trees/Tree2.png",
    ..TREE
};
const BUSH: Prop = Prop {
    path: "tiny_swords/Terrain/Decorations/Bushes/Bushe1.png",
    frame_size: UVec2::splat(128),
    frames: 8,
    anchor_y: -0.09,
    fps: 8.0,
};
const SHEEP: Prop = Prop {
    path: "tiny_swords/Terrain/Resources/Meat/Sheep/Sheep_Idle.png",
    frame_size: UVec2::splat(128),
    frames: 6,
    anchor_y: -0.11,
    fps: 8.0,
};
const GOLD: Prop = Prop {
    path: "tiny_swords/Terrain/Resources/Gold/Gold Stones/Gold Stone 1.png",
    frame_size: UVec2::splat(128),
    frames: 1,
    anchor_y: -0.09,
    fps: 1.0,
};
const ROCK: Prop = Prop {
    path: "tiny_swords/Terrain/Decorations/Rocks/Rock1.png",
    frame_size: UVec2::splat(64),
    frames: 1,
    anchor_y: -0.25,
    fps: 1.0,
};
const CASTLE: Prop = Prop {
    path: "tiny_swords/Buildings/Blue Buildings/Castle.png",
    frame_size: UVec2::new(320, 256),
    frames: 1,
    anchor_y: -0.42,
    fps: 1.0,
};

const PLACEMENTS: &[(&Prop, f32, f32)] = &[
    (&CASTLE, 6.0, 9.0),
    (&TREE, 24.0, 16.5),
    (&TREE_ALT, 26.0, 17.0),
    (&TREE, 28.0, 16.0),
    (&TREE_ALT, 25.0, 14.5),
    (&TREE, 27.5, 13.5),
    (&TREE_ALT, 29.0, 15.0),
    (&TREE, 22.0, 15.0),
    (&TREE, 2.0, 16.5),
    (&TREE_ALT, 14.0, 2.0),
    (&GOLD, 26.0, 3.0),
    (&GOLD, 27.5, 4.0),
    (&GOLD, 28.5, 2.5),
    (&SHEEP, 15.0, 15.0),
    (&SHEEP, 16.5, 16.0),
    (&SHEEP, 17.0, 14.5),
    (&BUSH, 11.0, 13.0),
    (&BUSH, 20.0, 6.0),
    (&BUSH, 4.0, 3.0),
    (&ROCK, 9.0, 4.0),
    (&ROCK, 19.0, 17.0),
    (&ROCK, 22.0, 9.0),
];

fn spawn_decorations(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    for (i, (prop, tx, ty)) in PLACEMENTS.iter().enumerate() {
        let sheet = Sheet::load(
            &asset_server,
            &mut layouts,
            prop.path,
            prop.frame_size,
            prop.frames,
        );
        let mut entity = commands.spawn((
            Name::new("Prop"),
            sheet.sprite(i),
            Anchor(Vec2::new(0.0, prop.anchor_y)),
            Transform::from_translation(tile_to_world(*tx, *ty).extend(0.0)),
            YSort,
        ));
        if prop.frames > 1 {
            entity.insert(sheet.animation(prop.fps));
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
    fn walkable_rect_is_inside_the_island() {
        let rect = walkable_rect();
        let half = map_half_size();
        assert!(rect.max.x < half.x && rect.max.y < half.y);
        assert!(rect.min.x > -half.x && rect.min.y > -half.y);
    }
}
