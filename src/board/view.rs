use bevy::prelude::*;
use bevy::sprite::{Anchor, Text2dShadow};

use crate::board::doctrines::{DOCTRINE_LEVEL, has_apex, offered_doctrines};
use crate::board::levels::{Specialization, specialization_options};
use crate::board::slots::{LotSlot, LotSlotsPlugin};
use crate::board::stance::Stance;
use crate::board::terrain::Terrain;
use crate::board::{
    BUILDING_BASE_DROP, Board, BoardBuilding, Construction, ConstructionKind, LOT_SIZE, Lot,
    MAX_CARD_LEVEL, MAX_SIZE, lot_center,
};
use crate::buildings::{BuildingKind, building_sprite};
use crate::cards::decrees::{Decree, Decrees};
use crate::cards::fusions::Fusion;
use crate::cards::seals::Seal;
use crate::world::sprites::YSort;

pub struct BoardSpritesPlugin;

impl Plugin for BoardSpritesPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(LotSlotsPlugin);
        app.init_resource::<LotHighlights>().add_systems(
            Update,
            (
                draw_lots.run_if(resource_changed::<Board>),
                paint_lot_highlights.in_set(PaintLotHighlights),
                attach_board_building_sprites,
                shade_by_stance,
            )
                .chain(),
        );
        if std::env::var("JUEGO_SCREENSHOT").is_ok()
            && std::env::var("JUEGO_DEMO").as_deref() == Ok("legendary-board")
        {
            app.add_systems(Update, run_legendary_board_demo);
        }
        if std::env::var("JUEGO_SCREENSHOT").is_ok()
            && std::env::var("JUEGO_DEMO").as_deref() == Ok("new-legendaries")
        {
            app.add_systems(Update, run_new_legendaries_demo);
        }
        if std::env::var("JUEGO_SCREENSHOT").is_ok()
            && std::env::var("JUEGO_DEMO").as_deref() == Ok("board-marks")
        {
            app.add_systems(Update, run_board_marks_demo);
        }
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
    pub level_up: Vec<Lot>,
    pub marked: Vec<Lot>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LotLook {
    Plain,
    Valid,
    Hovered,
    InArea,
    LevelUp,
    Marked,
}

pub fn lot_look(highlights: &LotHighlights, lot: Lot) -> LotLook {
    let valid = highlights.valid.contains(&lot);
    if valid && highlights.hovered == Some(lot) {
        LotLook::Hovered
    } else if highlights.marked.contains(&lot) {
        LotLook::Marked
    } else if highlights.area.contains(&lot) {
        LotLook::InArea
    } else if highlights.level_up.contains(&lot) {
        LotLook::LevelUp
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
        LotLook::LevelUp => LEVEL_UP_FRAME_COLOR,
        LotLook::Marked => MARKED_FRAME_COLOR,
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
const MARKED_FRAME_COLOR: Color = Color::srgba(1.0, 0.85, 0.3, 0.95);
const LEVEL_UP_FRAME_COLOR: Color = Color::srgba(0.4, 0.8, 1.0, 0.8);
pub const BOARD_SPRITE_SCALE: f32 = 0.75;
const LANCERY_PATH: &str = "tiny_swords/Buildings/Blue Buildings/House3.png";
const MARKET_PATH: &str = "tiny_swords/Buildings/Yellow Buildings/House2.png";
const HOUSE_ANCHOR_Y: f32 = -0.28;
const BADGE_Z: f32 = 0.01;
const BADGE_FONT: f32 = 28.0;
const BADGE_HEIGHT: f32 = 50.0;
const BADGE_PADDING: f32 = 54.0;
const BADGE_CHAR_WIDTH: f32 = 14.5;
const BADGE_CORNER_SCALE: f32 = 0.5;
const BADGE_MAX_WIDTH: f32 = 1.25 * LOT_SIZE;
const BADGE_MIN_FONT: f32 = 14.0;
const LEGENDARY_TINT: Color = Color::srgb(0.86, 0.66, 1.0);
const RIBBON_CAPS: [f32; 4] = [98.0, 0.0, 97.0, 0.0];

const NUMERALS: [(u8, &str); 9] = [
    (100, "C"),
    (90, "XC"),
    (50, "L"),
    (40, "XL"),
    (10, "X"),
    (9, "IX"),
    (5, "V"),
    (4, "IV"),
    (1, "I"),
];

fn roman(number: u8) -> String {
    let mut left = number;
    let mut numeral = String::new();
    for (value, symbol) in NUMERALS {
        while left >= value {
            numeral.push_str(symbol);
            left -= value;
        }
    }
    numeral
}

pub fn level_label(level: u8) -> Option<String> {
    (level > 1).then(|| roman(level))
}

pub fn specialization_tag(specialization: Specialization) -> &'static str {
    match specialization {
        Specialization::FireArrows => "Fogo",
        Specialization::PiercingArrows => "Perfurante",
        Specialization::Shieldbearers => "Escudos",
        Specialization::Berserkers => "Fúria",
        Specialization::LongSpears => "Lanças",
        Specialization::Charge => "Investida",
        Specialization::AreaHeal => "Cura",
        Specialization::Blessing => "Bênção",
        Specialization::Incendiary => "Incêndio",
        Specialization::RapidFire => "Rápida",
        Specialization::RoyalGuard => "Guarda",
        Specialization::Hunters => "Caçadores",
        Specialization::HuntingArrows => "Caça",
        Specialization::Reliquary => "Relíquia",
        Specialization::Watchtower => "Vigia",
    }
}

pub fn board_badge(construction: Construction) -> Option<String> {
    let level = level_label(construction.level)?;
    if let Some(fusion) = construction.legendary {
        return Some(format!("{} {level}", fusion.name()));
    }
    Some(match construction.specialization {
        Some(specialization) => format!("{level} · {}", specialization_tag(specialization)),
        None => level,
    })
}

pub fn building_tint(construction: Construction) -> Color {
    match construction.legendary {
        Some(_) => LEGENDARY_TINT,
        None => Color::WHITE,
    }
}

fn badge_offset() -> Vec2 {
    (LotSlot::Level.center() + Vec2::Y * BUILDING_BASE_DROP) / BOARD_SPRITE_SCALE
}

fn badge_width(label: &str) -> f32 {
    BADGE_PADDING + label.chars().count() as f32 * BADGE_CHAR_WIDTH
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BadgeLayout {
    pub width: f32,
    pub font: f32,
}

pub fn badge_layout(label: &str) -> BadgeLayout {
    let natural = badge_width(label);
    if natural <= BADGE_MAX_WIDTH {
        return BadgeLayout {
            width: natural,
            font: BADGE_FONT,
        };
    }
    let shrink = (BADGE_MAX_WIDTH - BADGE_PADDING) / (natural - BADGE_PADDING);
    let font = (BADGE_FONT * shrink).max(BADGE_MIN_FONT);
    BadgeLayout {
        width: BADGE_PADDING + (natural - BADGE_PADDING) * font / BADGE_FONT,
        font,
    }
}

pub fn ribbon_tint(construction: Construction) -> &'static str {
    if has_apex(construction) {
        "red"
    } else if construction.specialization.is_some() || construction.legendary.is_some() {
        "purple"
    } else {
        "yellow"
    }
}

fn badge_ribbon(asset_server: &AssetServer, width: f32, tint: &str) -> Sprite {
    let [left, top, right, bottom] = RIBBON_CAPS;
    Sprite {
        image: asset_server.load(format!("ui/ribbon_{tint}.png")),
        custom_size: Some(Vec2::new(width, BADGE_HEIGHT)),
        image_mode: SpriteImageMode::Sliced(TextureSlicer {
            border: BorderRect {
                min_inset: Vec2::new(left, top),
                max_inset: Vec2::new(right, bottom),
            },
            center_scale_mode: SliceScaleMode::Stretch,
            sides_scale_mode: SliceScaleMode::Stretch,
            max_corner_scale: BADGE_CORNER_SCALE,
        }),
        ..default()
    }
}

pub fn ribbon_label<'a>(
    commands: &'a mut Commands,
    asset_server: &AssetServer,
    label: &str,
    tint: &str,
) -> EntityCommands<'a> {
    let layout = badge_layout(label);
    let mut ribbon = commands.spawn(badge_ribbon(asset_server, layout.width, tint));
    ribbon.with_child((
        Text2d::new(label),
        TextFont::from_font_size(layout.font),
        TextColor(Color::WHITE),
        Text2dShadow {
            offset: Vec2::new(1.5, -1.5),
            color: Color::BLACK.with_alpha(0.6),
        },
        Transform::from_xyz(0.0, 3.0, 0.01),
    ));
    ribbon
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

pub fn construction_sprite(asset_server: &AssetServer, kind: ConstructionKind) -> (Sprite, Anchor) {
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
        let (mut sprite, anchor) = construction_sprite(&asset_server, building.construction.kind);
        sprite.color = building_tint(building.construction);
        transform.scale = Vec3::splat(BOARD_SPRITE_SCALE);
        let mut entity = commands.entity(entity);
        entity.insert((sprite, anchor, YSort));
        if let Some(label) = board_badge(building.construction) {
            let tint = ribbon_tint(building.construction);
            let building = entity.id();
            ribbon_label(&mut commands, &asset_server, &label, tint).insert((
                LotSlot::Level,
                Transform::from_translation(badge_offset().extend(BADGE_Z)),
                ChildOf(building),
            ));
        }
    }
}

const HALVED_SHADE: Srgba = Srgba::new(0.72, 0.72, 0.78, 0.8);
const SILENT_SHADE: Srgba = Srgba::new(0.36, 0.38, 0.46, 0.55);

pub fn shaded(tint: Color, stance: Stance) -> Color {
    let shade = match stance {
        Stance::Full => return tint,
        Stance::Halved => HALVED_SHADE,
        Stance::Silent => SILENT_SHADE,
    };
    let tint = tint.to_srgba();
    Color::srgba(
        tint.red * shade.red,
        tint.green * shade.green,
        tint.blue * shade.blue,
        tint.alpha * shade.alpha,
    )
}

type Restyled = Or<(Changed<Stance>, Added<Sprite>)>;

fn shade_by_stance(mut buildings: Query<(&BoardBuilding, &Stance, &mut Sprite), Restyled>) {
    for (building, stance, mut sprite) in &mut buildings {
        sprite.color = shaded(building_tint(building.construction), *stance);
    }
}

const DEMO_FRAME: u32 = 30;

fn run_new_legendaries_demo(mut frame: Local<u32>, mut board: ResMut<Board>) {
    use crate::board::influence::UpgradeKind;
    *frame += 1;
    if *frame != DEMO_FRAME {
        return;
    }
    let barracks =
        Construction::specialized(ConstructionKind::Barracks, Specialization::Berserkers);
    for column in 0..3 {
        board.place(Lot::new(column, 0), barracks);
    }
    let tower = Construction::specialized(ConstructionKind::Tower, Specialization::RapidFire);
    board.place(Lot::new(1, 2), tower);
    board.place_upgrade(Lot::new(0, 1), UpgradeKind::Millstone);
    board.place_upgrade(Lot::new(1, 1), UpgradeKind::Forge);
    let legendaries = [
        (0, 0, Fusion::Renegades),
        (2, 0, Fusion::BrothersInArms),
        (1, 2, Fusion::WildsTower),
        (0, 1, Fusion::BoneEngine),
        (1, 1, Fusion::RuinForge),
    ];
    for (column, row, fusion) in legendaries {
        board.transform(Lot::new(column, row), fusion);
    }
}

fn run_legendary_board_demo(mut frame: Local<u32>, mut board: ResMut<Board>) {
    use crate::board::influence::UpgradeKind;
    *frame += 1;
    if *frame != DEMO_FRAME {
        return;
    }
    let archery = Construction::specialized(ConstructionKind::Archery, Specialization::FireArrows);
    board.place(
        Lot::new(0, 0),
        Construction {
            legendary: Some(Fusion::EternalRain),
            ..archery
        },
    );
    board.place(Lot::new(1, 0), archery);
    let barracks =
        Construction::specialized(ConstructionKind::Barracks, Specialization::Berserkers);
    board.place(
        Lot::new(2, 0),
        Construction {
            legendary: Some(Fusion::IronFortress),
            ..barracks
        },
    );
    board.place_upgrade(Lot::new(2, 1), UpgradeKind::Wall);
    board.place_upgrade(Lot::new(0, 1), UpgradeKind::Sanctuary);
    board.transform(Lot::new(0, 1), Fusion::HolyBulwark);
    let lancery = Construction::specialized(ConstructionKind::Lancery, Specialization::LongSpears);
    let tower = Construction::specialized(ConstructionKind::Tower, Specialization::RapidFire);
    let house = Construction::at_level(ConstructionKind::House, 3);
    let new_legendaries = [
        (lancery, Fusion::HorizonSpears),
        (tower, Fusion::Bastille),
        (house, Fusion::Citadel),
    ];
    for (column, (construction, fusion)) in (0..).zip(new_legendaries) {
        board.place(
            Lot::new(column, 2),
            Construction {
                legendary: Some(fusion),
                ..construction
            },
        );
    }
}

fn settled(kind: ConstructionKind, level: u8) -> Construction {
    let base = Construction {
        level,
        ..Construction::new(kind)
    };
    let specialization = specialization_options(kind).map(|options| options[0]);
    let specialized = Construction {
        specialization: specialization.filter(|_| level >= MAX_CARD_LEVEL),
        ..base
    };
    let doctrine = offered_doctrines(specialized).map(|options| options[0]);
    Construction {
        doctrine: doctrine.filter(|_| level >= DOCTRINE_LEVEL),
        ..specialized
    }
}

pub fn crowded_board() -> Board {
    use crate::board::influence::UpgradeKind;
    let mut board = Board::new(MAX_SIZE);
    let lots: Vec<Lot> = board.lots().collect();
    let constructions = [
        ConstructionKind::Barracks,
        ConstructionKind::Archery,
        ConstructionKind::Tower,
        ConstructionKind::Lancery,
        ConstructionKind::Monastery,
        ConstructionKind::House,
        ConstructionKind::Market,
    ];
    let upgrades = [
        UpgradeKind::Forge,
        UpgradeKind::Mirror,
        UpgradeKind::Graveyard,
        UpgradeKind::Altar,
    ];
    for (index, lot) in lots.into_iter().enumerate() {
        match index % 5 {
            1 | 2 => board.place_upgrade(lot, upgrades[(index / 5 * 2 + index % 5 - 1) % 4]),
            _ => board.place(
                lot,
                settled(constructions[index % 7], 1 + (index % 9) as u8),
            ),
        };
    }
    let planned = [
        ((0, 2), ConstructionKind::Barracks),
        ((1, 2), ConstructionKind::Barracks),
        ((2, 2), ConstructionKind::Barracks),
        ((3, 2), ConstructionKind::Lancery),
        ((2, 3), ConstructionKind::Archery),
        ((3, 3), ConstructionKind::Tower),
        ((1, 1), ConstructionKind::Archery),
        ((3, 1), ConstructionKind::Tower),
        ((2, 0), ConstructionKind::Market),
    ];
    for ((x, y), kind) in planned {
        board.place(Lot::new(x, y), settled(kind, 8));
    }
    board.place_upgrade(Lot::new(2, 1), UpgradeKind::Forge);
    let grounds = [
        ((3, 1), Terrain::Grove),
        ((3, 2), Terrain::Pasture),
        ((2, 3), Terrain::Grove),
        ((0, 3), Terrain::GoldVein),
        ((4, 0), Terrain::Pasture),
        ((4, 2), Terrain::GoldVein),
        ((0, 4), Terrain::Grove),
        ((3, 4), Terrain::Pasture),
    ];
    board.set_terrains(
        grounds
            .into_iter()
            .map(|((x, y), terrain)| (Lot::new(x, y), terrain))
            .collect(),
    );
    let legendaries = [
        (
            Lot::new(0, 4),
            Construction::specialized(ConstructionKind::Archery, Specialization::FireArrows),
            Fusion::EternalRain,
        ),
        (
            Lot::new(4, 0),
            Construction::specialized(ConstructionKind::Barracks, Specialization::Berserkers),
            Fusion::IronFortress,
        ),
    ];
    for (lot, construction, fusion) in legendaries {
        board.place(
            lot,
            Construction {
                legendary: Some(fusion),
                ..construction
            },
        );
    }
    let sealed: Vec<Lot> = board.lots().step_by(2).collect();
    for (lot, seal) in sealed.into_iter().zip(Seal::ALL.into_iter().cycle()) {
        board.grant_seal(lot, Some(seal));
        board.ruin(lot);
    }
    board
}

fn run_board_marks_demo(
    mut frame: Local<u32>,
    mut board: ResMut<Board>,
    mut decrees: ResMut<Decrees>,
) {
    *frame += 1;
    if *frame == DEMO_FRAME {
        *board = crowded_board();
        decrees.enact(Decree::Foundations);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::doctrines::pending_doctrine;
    use crate::board::levels::pending_specialization;
    use crate::board::lot_marks::plan_kinds_at;
    use crate::board::plans::PlanKind;

    #[test]
    fn the_crowded_board_of_the_demo_has_every_lot_taken() {
        let board = crowded_board();
        assert_eq!(board.size(), MAX_SIZE);
        assert!(board.lots().all(|lot| board.content(lot).is_some()));
        let crowded = plan_kinds_at(&board, Lot::new(2, 2));
        assert_eq!(
            crowded,
            [PlanKind::Row, PlanKind::Square, PlanKind::Courtyard]
        );
        assert_eq!(pending_specialization(&board), None);
        assert_eq!(pending_doctrine(&board), None);
    }

    #[test]
    fn the_longest_ribbon_never_reaches_the_other_slots() {
        let layout = badge_layout("Fortaleza de ferro VIII");
        let ribbon = Rect::from_center_size(
            LotSlot::Level.center(),
            Vec2::new(layout.width, BADGE_HEIGHT) * BOARD_SPRITE_SCALE,
        );
        for slot in LotSlot::ALL {
            let covered = !slot.rect().intersect(ribbon).is_empty();
            assert_eq!(covered, slot == LotSlot::Level, "{slot:?}");
        }
    }
    use crate::board::doctrines::Doctrine;

    #[test]
    fn the_ribbon_changes_with_the_specialization_and_again_at_the_apex() {
        let common = Construction::at_level(ConstructionKind::Archery, 4);
        let specialized = Construction {
            specialization: Some(Specialization::FireArrows),
            doctrine: Some(Doctrine::Ember),
            level: 7,
            ..common
        };
        let apex = Construction {
            level: 8,
            ..specialized
        };
        assert_eq!(ribbon_tint(common), "yellow");
        assert_eq!(ribbon_tint(specialized), "purple");
        assert_eq!(ribbon_tint(apex), "red");
    }

    #[test]
    fn valid_lots_light_up_and_the_hovered_one_stands_out() {
        let highlights = LotHighlights {
            valid: vec![Lot::new(0, 0), Lot::new(1, 0)],
            hovered: Some(Lot::new(1, 0)),
            area: Vec::new(),
            level_up: Vec::new(),
            marked: Vec::new(),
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
            level_up: Vec::new(),
            marked: Vec::new(),
        };
        assert_eq!(lot_look(&highlights, Lot::new(1, 0)), LotLook::Hovered);
        assert_eq!(lot_look(&highlights, Lot::new(0, 0)), LotLook::InArea);
        assert_eq!(lot_look(&highlights, Lot::new(1, 1)), LotLook::InArea);
        assert_eq!(lot_look(&highlights, Lot::new(2, 2)), LotLook::Plain);
    }

    #[test]
    fn lots_that_would_level_up_have_their_own_look() {
        let highlights = LotHighlights {
            valid: vec![Lot::new(0, 0), Lot::new(1, 0)],
            hovered: Some(Lot::new(1, 0)),
            area: Vec::new(),
            level_up: vec![Lot::new(0, 0), Lot::new(1, 0)],
            marked: Vec::new(),
        };
        assert_eq!(lot_look(&highlights, Lot::new(0, 0)), LotLook::LevelUp);
        assert_eq!(lot_look(&highlights, Lot::new(1, 0)), LotLook::Hovered);
    }

    #[test]
    fn marked_lots_stand_out_inside_the_area() {
        let highlights = LotHighlights {
            area: vec![Lot::new(0, 1), Lot::new(1, 0)],
            marked: vec![Lot::new(0, 1)],
            ..default()
        };
        assert_eq!(lot_look(&highlights, Lot::new(0, 1)), LotLook::Marked);
        assert_eq!(lot_look(&highlights, Lot::new(1, 0)), LotLook::InArea);
        assert_eq!(lot_look(&highlights, Lot::new(2, 2)), LotLook::Plain);
    }

    #[test]
    fn only_upgraded_buildings_show_their_level() {
        assert_eq!(level_label(1), None);
        for (level, label) in [
            (2, "II"),
            (3, "III"),
            (4, "IV"),
            (9, "IX"),
            (14, "XIV"),
            (48, "XLVIII"),
        ] {
            assert_eq!(level_label(level).as_deref(), Some(label));
        }
    }

    #[test]
    fn badges_show_level_and_specialization() {
        assert_eq!(
            board_badge(Construction::new(ConstructionKind::Tower)),
            None
        );
        assert_eq!(
            board_badge(Construction::at_level(ConstructionKind::Tower, 2)).as_deref(),
            Some("II")
        );
        let fire = Construction::specialized(ConstructionKind::Archery, Specialization::FireArrows);
        assert_eq!(board_badge(fire).as_deref(), Some("III · Fogo"));
        assert!(badge_width("III · Fogo") > badge_width("II"));
    }

    #[test]
    fn a_badge_never_spills_onto_the_neighbouring_lots_badge() {
        let short = badge_layout("III · Fogo");
        assert_eq!(short.font, BADGE_FONT);
        assert!(short.width <= BADGE_MAX_WIDTH);
        let long = badge_layout("Fortaleza de ferro");
        assert_eq!(long.width, BADGE_MAX_WIDTH);
        assert!(long.font < BADGE_FONT);
        assert!(long.font >= BADGE_MIN_FONT);
    }

    #[test]
    fn a_transformed_building_shows_its_legendary_and_a_purple_tint() {
        let fire = Construction::specialized(ConstructionKind::Archery, Specialization::FireArrows);
        assert_eq!(building_tint(fire), Color::WHITE);
        let rain = Construction {
            legendary: Some(Fusion::EternalRain),
            ..fire
        };
        assert_eq!(board_badge(rain).as_deref(), Some("Chuva eterna III"));
        assert_ne!(building_tint(rain), Color::WHITE);
        let fortress = Construction {
            legendary: Some(Fusion::IronFortress),
            ..Construction::at_level(ConstructionKind::Barracks, 5)
        };
        assert_eq!(
            board_badge(fortress).as_deref(),
            Some("Fortaleza de ferro V")
        );
    }

    #[test]
    fn every_construction_has_art() {
        for kind in ConstructionKind::ALL {
            let path = construction_image_path(kind);
            assert!(std::path::Path::new("assets").join(path).exists(), "{path}");
        }
    }

    #[test]
    fn who_does_not_fight_is_darker_than_who_fights_with_half() {
        let alpha = |stance| shaded(Color::WHITE, stance).alpha();
        assert_eq!(shaded(LEGENDARY_TINT, Stance::Full), LEGENDARY_TINT);
        assert!(alpha(Stance::Full) > alpha(Stance::Halved));
        assert!(alpha(Stance::Halved) > alpha(Stance::Silent));
    }
}
