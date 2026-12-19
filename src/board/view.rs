use bevy::prelude::*;
use bevy::sprite::Anchor;

use crate::board::{Board, BoardBuilding, ConstructionKind, LOT_SIZE, Lot, lot_center};
use crate::buildings::{BuildingKind, building_sprite};
use crate::world::sprites::YSort;

pub struct BoardSpritesPlugin;

impl Plugin for BoardSpritesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LotHighlights>().add_systems(
            Update,
            (
                draw_lots.run_if(resource_changed::<Board>),
                paint_lot_highlights.in_set(PaintLotHighlights),
                attach_board_building_sprites,
            )
                .chain(),
        );
    }
}

#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ChooseLotHighlights;

#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PaintLotHighlights;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
struct LotFrame(Lot);

#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct LotHighlights {
    pub valid: Vec<Lot>,
    pub hovered: Option<Lot>,
    pub area: Vec<Lot>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LotLook {
    Plain,
    Valid,
    Hovered,
    InArea,
}

pub fn lot_look(highlights: &LotHighlights, lot: Lot) -> LotLook {
    let valid = highlights.valid.contains(&lot);
    if valid && highlights.hovered == Some(lot) {
        LotLook::Hovered
    } else if highlights.area.contains(&lot) {
        LotLook::InArea
    } else if valid {
        LotLook::Valid
    } else {
        LotLook::Plain
    }
}

fn frame_color(look: LotLook) -> Color {
    match look {
        LotLook::Plain => FRAME_COLOR,
        LotLook::Valid => VALID_FRAME_COLOR,
        LotLook::Hovered => HOVERED_FRAME_COLOR,
        LotLook::InArea => AREA_FRAME_COLOR,
    }
}

const LOT_Z: f32 = 3.0;
const FRAME_INSET: f32 = 6.0;
const FILL_INSET: f32 = 12.0;
const FRAME_COLOR: Color = Color::srgba(0.12, 0.28, 0.1, 0.32);
const FILL_COLOR: Color = Color::srgba(1.0, 1.0, 0.85, 0.1);
const VALID_FRAME_COLOR: Color = Color::srgba(1.0, 0.82, 0.25, 0.5);
const HOVERED_FRAME_COLOR: Color = Color::srgba(1.0, 1.0, 0.92, 0.85);
const AREA_FRAME_COLOR: Color = Color::srgba(0.45, 0.95, 0.4, 0.8);
pub const BOARD_SPRITE_SCALE: f32 = 0.75;
const LANCERY_PATH: &str = "tiny_swords/Buildings/Blue Buildings/House3.png";
const MARKET_PATH: &str = "tiny_swords/Buildings/Yellow Buildings/House2.png";
const HOUSE_ANCHOR_Y: f32 = -0.28;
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
        ConstructionKind::House => Some(BuildingKind::House),
        ConstructionKind::Lancery | ConstructionKind::Market => None,
    }
}

fn house_style_path(kind: ConstructionKind) -> &'static str {
    match kind {
        ConstructionKind::Market => MARKET_PATH,
        _ => LANCERY_PATH,
    }
}

pub fn construction_image_path(kind: ConstructionKind) -> &'static str {
    art_kind(kind).map_or_else(
        || house_style_path(kind),
        crate::buildings::building_image_path,
    )
}

fn construction_sprite(asset_server: &AssetServer, kind: ConstructionKind) -> (Sprite, Anchor) {
    match art_kind(kind) {
        Some(building) => building_sprite(asset_server, building),
        None => (
            Sprite::from_image(asset_server.load(house_style_path(kind))),
            Anchor(Vec2::new(0.0, HOUSE_ANCHOR_Y)),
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
                LotFrame(lot),
                Sprite::from_color(FRAME_COLOR, Vec2::splat(LOT_SIZE - FRAME_INSET)),
                Transform::from_translation(center.extend(LOT_Z)),
            ))
            .with_child((
                Sprite::from_color(FILL_COLOR, Vec2::splat(LOT_SIZE - FILL_INSET)),
                Transform::from_xyz(0.0, 0.0, 0.01),
            ));
    }
}

fn paint_lot_highlights(
    highlights: Res<LotHighlights>,
    fresh: Query<(), Added<LotFrame>>,
    mut frames: Query<(&LotFrame, &mut Sprite)>,
) {
    if !highlights.is_changed() && fresh.is_empty() {
        return;
    }
    for (frame, mut sprite) in &mut frames {
        let wanted = frame_color(lot_look(&highlights, frame.0));
        if sprite.color != wanted {
            sprite.color = wanted;
        }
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
    fn valid_lots_light_up_and_the_hovered_one_stands_out() {
        let highlights = LotHighlights {
            valid: vec![Lot::new(0, 0), Lot::new(1, 0)],
            hovered: Some(Lot::new(1, 0)),
            area: Vec::new(),
        };
        assert_eq!(lot_look(&highlights, Lot::new(0, 0)), LotLook::Valid);
        assert_eq!(lot_look(&highlights, Lot::new(1, 0)), LotLook::Hovered);
        assert_eq!(lot_look(&highlights, Lot::new(2, 0)), LotLook::Plain);
        let hovering_invalid = LotHighlights {
            hovered: Some(Lot::new(2, 2)),
            ..highlights
        };
        assert_eq!(lot_look(&hovering_invalid, Lot::new(2, 2)), LotLook::Plain);
    }

    #[test]
    fn lots_in_the_hovered_area_stand_out_even_when_occupied() {
        let highlights = LotHighlights {
            valid: vec![Lot::new(0, 0), Lot::new(1, 0)],
            hovered: Some(Lot::new(1, 0)),
            area: vec![Lot::new(0, 0), Lot::new(1, 1)],
        };
        assert_eq!(lot_look(&highlights, Lot::new(1, 0)), LotLook::Hovered);
        assert_eq!(lot_look(&highlights, Lot::new(0, 0)), LotLook::InArea);
        assert_eq!(lot_look(&highlights, Lot::new(1, 1)), LotLook::InArea);
        assert_eq!(lot_look(&highlights, Lot::new(2, 2)), LotLook::Plain);
    }

    #[test]
    fn only_upgraded_buildings_show_their_level() {
        assert_eq!(level_label(1), None);
        assert_eq!(level_label(2), Some("II"));
        assert_eq!(level_label(3), Some("III"));
    }

    #[test]
    fn every_construction_has_art() {
        for kind in ConstructionKind::ALL {
            let path = construction_image_path(kind);
            assert!(std::path::Path::new("assets").join(path).exists(), "{path}");
        }
    }
}
