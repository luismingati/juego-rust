use bevy::picking::hover::Hovered;
use bevy::prelude::*;

use crate::board::seal_marks::seal_color;
use crate::cards::decrees::{Decree, Decrees};
use crate::cards::growth::{GrowthBalance, bank_income, chronicle_bonus, ruin_bonus};
use crate::cards::seals::SealBalance;
use crate::core::balance::Balance;
use crate::core::text::signed_percent;
use crate::rounds::RunPhase;
use crate::ui::hand_view::{CardArt, HandButtons};
use crate::ui::kit::{
    CREAM, INK, Skin, Tint, bold_text, hint_plate, set_display, set_text, skin_image, slot_image,
    text,
};

pub struct DecreesViewPlugin;

impl Plugin for DecreesViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ChipSize>()
            .add_systems(Startup, spawn_decree_panel)
            .add_systems(
                Update,
                (
                    fit_decree_chips.run_if(in_state(RunPhase::Planning)),
                    fill_decree_chips
                        .run_if(resource_changed::<Decrees>.or_else(resource_changed::<ChipSize>)),
                    show_decree_panel,
                    explain_hovered_decree,
                )
                    .chain(),
            );
    }
}

const PANEL_TOP: f32 = 58.0;
const PANEL_LEFT: f32 = 12.0;
const RIBBON_SIZE: Vec2 = Vec2::new(150.0, 40.0);
const CHIP_SIZES: [f32; 3] = [52.0, 38.0, 29.0];
const CHIP_ART_SHARE: f32 = 0.8;
const CHIP_FONT: f32 = 14.0;
const CHIP_FONT_SHARE: f32 = 0.38;
const CHIP_GAP: f32 = 4.0;
const CHIPS_WIDTH: f32 = 3.0 * CHIP_SIZES[0] + 2.0 * CHIP_GAP;
const COLUMN_GAP: f32 = 8.0;
const COLUMN_Z: i32 = -1;
const PANEL_GAP: f32 = 2.0;
const SEAL_DOT_SHARE: f32 = 0.29;
const NOTE_SIZE: f32 = 13.0;
const NOTE_MAX_WIDTH: f32 = 224.0;

const UNIT_CROP: [f32; 4] = [48.0, 40.0, 144.0, 152.0];

pub fn decree_art(decree: Decree) -> CardArt {
    match decree {
        Decree::BloodPact => {
            CardArt::image("tiny_swords/UI Elements/UI Elements/Icons/Icon_04.png")
        }
        Decree::ExplosiveDeath => CardArt::frame(
            "tiny_swords/Particle FX/Explosion_01.png",
            [436.0, 52.0, 524.0, 140.0],
        ),
        Decree::Recruitment => CardArt::frame(
            "tiny_swords/Units/Blue Units/Warrior/Warrior_Idle.png",
            UNIT_CROP,
        ),
        Decree::WarSpoils => {
            CardArt::image("tiny_swords/UI Elements/UI Elements/Icons/Icon_03.png")
        }
        Decree::Fury => CardArt::frame(
            "tiny_swords/Particle FX/Fire_02.png",
            [256.0, 0.0, 320.0, 64.0],
        ),
        Decree::Martyrs => CardArt::frame("tiny_swords/Units/Blue Units/Monk/Idle.png", UNIT_CROP),
        Decree::Vanguard => CardArt::frame(
            "tiny_swords/Units/Blue Units/Warrior/Warrior_Guard.png",
            UNIT_CROP,
        ),
        Decree::Usury => {
            CardArt::image("tiny_swords/Terrain/Resources/Gold/Gold Resource/Gold_Resource.png")
        }
        Decree::Aegis => CardArt::image("tiny_swords/UI Elements/UI Elements/Icons/Icon_06.png"),
        Decree::Retribution => CardArt::frame(
            "tiny_swords/Particle FX/Explosion_02.png",
            [436.0, 52.0, 524.0, 140.0],
        ),
        Decree::Bloodthirst => {
            CardArt::image("tiny_swords/UI Elements/UI Elements/Icons/Icon_05.png")
        }
        Decree::MercyBlow => CardArt::frame(
            "tiny_swords/Units/Blue Units/Warrior/Warrior_Attack1.png",
            UNIT_CROP,
        ),
        Decree::Mercenaries => {
            CardArt::image("tiny_swords/Terrain/Resources/Gold/Gold Stones/Gold Stone 3.png")
        }
        Decree::Pay => {
            CardArt::image("tiny_swords/Terrain/Resources/Gold/Gold Stones/Gold Stone 1.png")
        }
        Decree::GreatWork => {
            CardArt::image("tiny_swords/UI Elements/UI Elements/Icons/Icon_01.png")
        }
        Decree::WarChronicle => {
            CardArt::image("tiny_swords/UI Elements/UI Elements/Icons/Icon_12.png")
        }
        Decree::RoyalBank => CardArt::image("tiny_swords/Buildings/Yellow Buildings/Castle.png"),
        Decree::RuinSpoils => CardArt::image("tiny_swords/Buildings/Black Buildings/Tower.png"),
        Decree::Foundations => CardArt::image("tiny_swords/Terrain/Decorations/Rocks/Rock4.png"),
        Decree::Militia => CardArt::frame(
            "tiny_swords/Units/Red Units/Warrior/Warrior_Idle.png",
            UNIT_CROP,
        ),
        Decree::Turncoat => CardArt::frame(
            "tiny_swords/Units/Black Units/Warrior/Warrior_Run.png",
            UNIT_CROP,
        ),
        Decree::TenthBlow => CardArt::frame(
            "tiny_swords/Units/Red Units/Warrior/Warrior_Attack1.png",
            UNIT_CROP,
        ),
        Decree::SameBlade => {
            CardArt::image("tiny_swords/UI Elements/UI Elements/Icons/Icon_05.png")
        }
        Decree::Clearing => CardArt::frame(
            "tiny_swords/Terrain/Decorations/Bushes/Bushe1.png",
            [0.0, 0.0, 128.0, 128.0],
        ),
        Decree::Pension => {
            CardArt::image("tiny_swords/Terrain/Resources/Gold/Gold Stones/Gold Stone 5.png")
        }
        Decree::LivingWall => CardArt::image("tiny_swords/Buildings/Blue Buildings/Castle.png"),
        Decree::EagleEye => CardArt::frame(
            "tiny_swords/Units/Blue Units/Archer/Archer_Shoot.png",
            UNIT_CROP,
        ),
        Decree::Allowance => CardArt::frame(
            "tiny_swords/Units/Blue Units/Pawn/Pawn_Idle Gold.png",
            UNIT_CROP,
        ),
        Decree::Procession => {
            CardArt::frame("tiny_swords/Units/Blue Units/Monk/Heal.png", UNIT_CROP)
        }
    }
}

pub fn count_label(count: u32) -> String {
    format!("×{count}")
}

pub fn growth_label(decree: Decree, decrees: &Decrees, balance: &GrowthBalance) -> Option<String> {
    match decree {
        Decree::WarChronicle => Some(signed_percent(chronicle_bonus(decrees, balance))),
        Decree::RuinSpoils => Some(signed_percent(ruin_bonus(decrees, balance))),
        Decree::RoyalBank => Some(format!("+{}", bank_income(decrees, balance))),
        _ => None,
    }
}

pub fn panel_visible(phase: RunPhase, decrees: &Decrees) -> bool {
    matches!(phase, RunPhase::Planning | RunPhase::Battle) && !decrees.is_empty()
}

#[derive(Component)]
pub struct RunColumn;

#[derive(Component)]
struct DecreePanel;

#[derive(Component)]
struct DecreeChips;

#[derive(Component)]
struct DecreeChip(Decree);

#[derive(Component)]
struct DecreeNote;

pub fn decree_seals(decree: Decree, decrees: &Decrees, balance: &SealBalance) -> Option<String> {
    let notes: Vec<String> = decrees
        .sealed()
        .iter()
        .filter(|copy| copy.decree == decree)
        .map(|copy| {
            let note = copy.seal.note(copy.battles, balance);
            format!("{}: {note}", copy.seal.name())
        })
        .collect();
    (!notes.is_empty()).then(|| format!("{}\n{}", decree.name(), notes.join("\n")))
}

#[derive(Resource, Clone, Copy, Debug, PartialEq)]
struct ChipSize(f32);

impl Default for ChipSize {
    fn default() -> Self {
        Self(CHIP_SIZES[0])
    }
}

pub fn chips_height(decrees: usize, chip: f32) -> f32 {
    let columns = ((CHIPS_WIDTH + CHIP_GAP) / (chip + CHIP_GAP)) as usize;
    decrees.div_ceil(columns) as f32 * (chip + CHIP_GAP)
}

pub fn chips_room(buttons_top: f32, notes: f32) -> f32 {
    buttons_top - PANEL_TOP - RIBBON_SIZE.y - 2.0 * PANEL_GAP - 2.0 * COLUMN_GAP - notes
}

pub fn chip_size(decrees: usize, room: f32) -> f32 {
    let [.., smallest] = CHIP_SIZES;
    CHIP_SIZES
        .into_iter()
        .find(|chip| chips_height(decrees, *chip) <= room)
        .unwrap_or(smallest)
}

pub fn chip_font(chip: f32) -> f32 {
    (chip * CHIP_FONT_SHARE).min(CHIP_FONT)
}

fn logical_height(node: &ComputedNode) -> f32 {
    node.size().y * node.inverse_scale_factor()
}

fn fit_decree_chips(
    decrees: Res<Decrees>,
    bar: Single<(&ComputedNode, &UiGlobalTransform), With<HandButtons>>,
    column: Single<&Children, With<RunColumn>>,
    notes: Query<&ComputedNode, Without<DecreePanel>>,
    mut chip: ResMut<ChipSize>,
) {
    let (buttons, at) = *bar;
    if buttons.size().y == 0.0 {
        return;
    }
    let top = at.translation.y * buttons.inverse_scale_factor() - logical_height(buttons) / 2.0;
    let notes = notes.iter_many(*column).flatten().map(logical_height).sum();
    let wanted = chip_size(decrees.active().count(), chips_room(top, notes));
    chip.set_if_neq(ChipSize(wanted));
}

fn spawn_decree_panel(mut commands: Commands, asset_server: Res<AssetServer>) {
    let column = commands
        .spawn((
            Name::new("RunColumn"),
            RunColumn,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(PANEL_TOP),
                left: Val::Px(PANEL_LEFT),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexStart,
                row_gap: Val::Px(COLUMN_GAP),
                ..default()
            },
            GlobalZIndex(COLUMN_Z),
            Pickable::IGNORE,
        ))
        .id();
    commands
        .spawn((
            Name::new("DecreePanel"),
            DecreePanel,
            ChildOf(column),
            Node {
                display: Display::None,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexStart,
                row_gap: Val::Px(PANEL_GAP),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|panel| {
            panel
                .spawn((
                    Node {
                        width: Val::Px(RIBBON_SIZE.x),
                        height: Val::Px(RIBBON_SIZE.y),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        padding: UiRect::bottom(Val::Px(6.0)),
                        ..default()
                    },
                    skin_image(&asset_server, Skin::Ribbon(Tint::Black)),
                ))
                .with_child(bold_text("Decretos", 16.0));
            panel.spawn((
                DecreeChips,
                Node {
                    flex_direction: FlexDirection::Row,
                    flex_wrap: FlexWrap::Wrap,
                    width: Val::Px(CHIPS_WIDTH),
                    column_gap: Val::Px(CHIP_GAP),
                    row_gap: Val::Px(CHIP_GAP),
                    margin: UiRect::horizontal(Val::Px(6.0)),
                    ..default()
                },
            ));
            panel
                .spawn(Node {
                    max_width: Val::Px(NOTE_MAX_WIDTH),
                    ..default()
                })
                .with_children(|limit| {
                    limit
                        .spawn(hint_plate(&asset_server))
                        .with_child((DecreeNote, text("", NOTE_SIZE, INK)));
                });
        });
}

fn explain_hovered_decree(
    balance: Res<Balance>,
    decrees: Res<Decrees>,
    chips: Query<(&DecreeChip, &Hovered)>,
    note: Single<(&mut Text, &ChildOf), With<DecreeNote>>,
    mut plates: Query<&mut Node>,
) {
    let hovered = chips.iter().find(|(_, hovered)| hovered.get());
    let content =
        hovered.and_then(|(chip, _)| decree_seals(chip.0, &decrees, &balance.cards.seals));
    let (mut text, plate) = note.into_inner();
    if let Ok(mut node) = plates.get_mut(plate.parent()) {
        set_display(&mut node, content.is_some());
    }
    set_text(&mut text, content.unwrap_or_default());
}

fn fill_decree_chips(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    balance: Res<Balance>,
    decrees: Res<Decrees>,
    chip: Res<ChipSize>,
    chips: Single<Entity, With<DecreeChips>>,
) {
    commands.entity(*chips).despawn_children();
    let size = chip.0;
    let font = chip_font(size);
    for (decree, count) in decrees.active() {
        commands
            .spawn((
                Name::new(decree.name()),
                DecreeChip(decree),
                Hovered::default(),
                Node {
                    width: Val::Px(size),
                    height: Val::Px(size),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                slot_image(&asset_server),
                ChildOf(*chips),
            ))
            .with_children(|chip| {
                chip.spawn(art_image(
                    &asset_server,
                    decree_art(decree),
                    size * CHIP_ART_SHARE,
                ));
                chip.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        right: Val::Px(3.0),
                        bottom: Val::Px(0.0),
                        ..default()
                    },
                    bold_text(count_label(count), font),
                ));
                if let Some(copy) = decrees.sealed().iter().find(|copy| copy.decree == decree) {
                    chip.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(4.0),
                            bottom: Val::Px(3.0),
                            width: Val::Px(size * SEAL_DOT_SHARE),
                            height: Val::Px(size * SEAL_DOT_SHARE),
                            border: UiRect::all(Val::Px(2.0)),
                            border_radius: BorderRadius::MAX,
                            ..default()
                        },
                        BackgroundColor(seal_color(copy.seal)),
                        BorderColor::all(CREAM),
                    ));
                }
                if let Some(growth) = growth_label(decree, &decrees, &balance.growth) {
                    chip.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(3.0),
                            top: Val::Px(0.0),
                            ..default()
                        },
                        bold_text(growth, font),
                    ));
                }
            });
    }
}

fn art_image(asset_server: &AssetServer, art: CardArt, size: f32) -> impl Bundle {
    let mut image = ImageNode::new(asset_server.load(art.path));
    image.rect = art.frame.map(|[x0, y0, x1, y1]| Rect::new(x0, y0, x1, y1));
    (
        image,
        Node {
            width: Val::Px(size),
            height: Val::Px(size),
            ..default()
        },
    )
}

fn show_decree_panel(
    phase: Res<State<RunPhase>>,
    decrees: Res<Decrees>,
    mut panel: Single<&mut Node, With<DecreePanel>>,
) {
    set_display(&mut panel, panel_visible(*phase.get(), &decrees));
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn every_decree_has_art_from_the_pack() {
        for decree in Decree::ALL {
            let art = decree_art(decree);
            let path = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("assets")
                .join(art.path);
            assert!(path.exists(), "{decree:?}: {}", art.path);
        }
    }

    #[test]
    fn decrees_and_pacts_shrink_to_stay_above_the_buttons() {
        let buttons_top = 500.0;
        let [large, medium, small] = CHIP_SIZES;
        let size = |decrees, notes| chip_size(decrees, chips_room(buttons_top, notes));
        assert_eq!(size(6, 0.0), large);
        assert_eq!(size(22, 55.0), medium);
        assert_eq!(size(Decree::COUNT, 0.0), medium);
        assert_eq!(size(Decree::COUNT, 150.0), small);
        for (decrees, notes) in [(22, 55.0), (Decree::COUNT, 0.0), (Decree::COUNT, 150.0)] {
            let room = chips_room(buttons_top, notes);
            assert!(chips_height(decrees, chip_size(decrees, room)) <= room);
        }
    }

    #[test]
    fn small_chips_use_a_smaller_font() {
        let [large, _, small] = CHIP_SIZES;
        assert_eq!(chip_font(large), CHIP_FONT);
        assert!(chip_font(small) < CHIP_FONT);
    }

    #[test]
    fn only_the_decrees_that_grow_show_what_they_have_gathered() {
        let balance = GrowthBalance::default();
        let mut decrees = Decrees::with(&[Decree::WarChronicle, Decree::RoyalBank, Decree::Fury]);
        let label = |decrees: &Decrees, decree| growth_label(decree, decrees, &balance);
        assert_eq!(label(&decrees, Decree::Fury), None);
        assert_eq!(label(&decrees, Decree::RoyalBank).as_deref(), Some("+0"));
        for _ in 0..3 {
            decrees.grow(Decree::WarChronicle);
            decrees.grow(Decree::RoyalBank);
        }
        assert_eq!(
            label(&decrees, Decree::WarChronicle).as_deref(),
            Some("+3%")
        );
        assert_eq!(label(&decrees, Decree::RoyalBank).as_deref(), Some("+3"));
    }

    #[test]
    fn panel_shows_only_with_decrees_in_planning_or_battle() {
        let fury = Decrees::with(&[Decree::Fury]);
        assert!(panel_visible(RunPhase::Planning, &fury));
        assert!(panel_visible(RunPhase::Battle, &fury));
        assert!(!panel_visible(RunPhase::Spoils, &fury));
        assert!(!panel_visible(RunPhase::Battle, &Decrees::default()));
        assert_eq!(count_label(2), "×2");
    }
}
