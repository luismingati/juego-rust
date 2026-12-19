use bevy::prelude::*;
use bevy::sprite::Anchor;

use crate::board::{Board, BoardBuilding, ConstructionKind, LOT_SIZE, lot_center};
use crate::buildings::{BuildingKind, building_sprite};
use crate::world::sprites::YSort;

pub struct BoardSpritesPlugin;

impl Plugin for BoardSpritesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                draw_lots.run_if(resource_changed::<Board>),
                attach_board_building_sprites,
            ),
        );
    }
}

#[derive(Component)]
struct LotFrame;

const LOT_Z: f32 = 3.0;
const FRAME_INSET: f32 = 6.0;
const FILL_INSET: f32 = 12.0;
const FRAME_COLOR: Color = Color::srgba(0.12, 0.28, 0.1, 0.32);
const FILL_COLOR: Color = Color::srgba(1.0, 1.0, 0.85, 0.1);
pub const BOARD_SPRITE_SCALE: f32 = 0.75;
const LANCERY_PATH: &str = "tiny_swords/Buildings/Blue Buildings/House3.png";
const LANCERY_ANCHOR_Y: f32 = -0.28;
const LEVEL_LABEL_OFFSET: Vec3 = Vec3::new(0.0, -34.0, 0.01);
const LEVEL_LABEL_SIZE: f32 = 22.0;
const LEVEL_LABEL_COLOR: Color = Color::srgb(1.0, 0.92, 0.55);

pub fn level_label(level: u8) -> Option<&'static str> {
    match level {
        2 => Some("II"),
        3 => Some("III"),
        _ => None,
    }
}

fn art_kind(kind: ConstructionKind) -> Option<BuildingKind> {
    match kind {
        ConstructionKind::Barracks => Some(BuildingKind::Barracks),
        ConstructionKind::Archery => Some(BuildingKind::Archery),
        ConstructionKind::Monastery => Some(BuildingKind::Monastery),
        ConstructionKind::Tower => Some(BuildingKind::Tower),
        ConstructionKind::Lancery => None,
    }
}

fn construction_sprite(asset_server: &AssetServer, kind: ConstructionKind) -> (Sprite, Anchor) {
    match art_kind(kind) {
        Some(building) => building_sprite(asset_server, building),
        None => (
            Sprite::from_image(asset_server.load(LANCERY_PATH)),
            Anchor(Vec2::new(0.0, LANCERY_ANCHOR_Y)),
        ),
    }
}

fn draw_lots(mut commands: Commands, board: Res<Board>, frames: Query<Entity, With<LotFrame>>) {
    for frame in &frames {
        commands.entity(frame).despawn();
    }
    for lot in board.lots() {
        let center = lot_center(board.size(), lot);
        commands
            .spawn((
                Name::new("LotFrame"),
                LotFrame,
                Sprite::from_color(FRAME_COLOR, Vec2::splat(LOT_SIZE - FRAME_INSET)),
                Transform::from_translation(center.extend(LOT_Z)),
            ))
            .with_child((
                Sprite::from_color(FILL_COLOR, Vec2::splat(LOT_SIZE - FILL_INSET)),
                Transform::from_xyz(0.0, 0.0, 0.01),
            ));
    }
}

fn attach_board_building_sprites(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut buildings: Query<(Entity, &BoardBuilding, &mut Transform), Added<BoardBuilding>>,
) {
    for (entity, building, mut transform) in &mut buildings {
        let (sprite, anchor) = construction_sprite(&asset_server, building.construction.kind);
        transform.scale = Vec3::splat(BOARD_SPRITE_SCALE);
        let mut entity = commands.entity(entity);
        entity.insert((sprite, anchor, YSort));
        if let Some(label) = level_label(building.construction.level) {
            entity.with_child((
                Text2d::new(label),
                TextFont::from_font_size(LEVEL_LABEL_SIZE),
                TextColor(LEVEL_LABEL_COLOR),
                Transform::from_translation(LEVEL_LABEL_OFFSET),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_upgraded_buildings_show_their_level() {
        assert_eq!(level_label(1), None);
        assert_eq!(level_label(2), Some("II"));
        assert_eq!(level_label(3), Some("III"));
    }

    #[test]
    fn every_construction_has_art() {
        for kind in [
            ConstructionKind::Barracks,
            ConstructionKind::Lancery,
            ConstructionKind::Archery,
            ConstructionKind::Monastery,
            ConstructionKind::Tower,
        ] {
            let path = art_kind(kind)
                .map(crate::buildings::building_image_path)
                .unwrap_or(LANCERY_PATH);
            assert!(std::path::Path::new("assets").join(path).exists(), "{path}");
        }
    }
}
