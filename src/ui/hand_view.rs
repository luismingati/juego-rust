use bevy::ecs::system::SystemParam;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::sprite::Text2dShadow;
use bevy::ui_widgets::{Activate, Button};
use bevy::window::PrimaryWindow;

use crate::board::doctrines::doctrine_home;
use crate::board::influence::{AreaShape, UpgradeKind, area_lots, played_upgrade};
use crate::board::levels::can_level_up;
use crate::board::multipliers::RunState;
use crate::board::refinements::{entry_level, house_shape};
use crate::board::ruins::lot_entry_extra;
use crate::board::seal_marks::seal_color;
use crate::board::slots::{LotSlot, slot_position};
use crate::board::squads::{Crowd, fielded_squads};
use crate::board::view::{ChooseLotHighlights, LotHighlights, construction_image_path};
use crate::board::{Board, Construction, ConstructionKind, Lot, lot_at, lot_center};
use crate::buildings::Building;
use crate::cards::card_text::power_text;
use crate::cards::copies::{PurchaseNote, copies_after, purchase_note};
use crate::cards::decrees::{Decree, Decrees};
use crate::cards::effects::PlayerCards;
use crate::cards::fusions::{
    Fusion, FusionHint, FusionRecord, Ingredient, fusion_hint, fusion_progress, possible_fusions,
};
use crate::cards::gates::{day_refusal, gates_refusal};
use crate::cards::hand::{Hand, PlayCard, RerollHand, castle_wounded, omen_cards};
use crate::cards::pyre::{BurnPair, burns, pyre_refund};
use crate::cards::reserve::{CardSource, PlayReserved, Reserve, StashCard};
use crate::cards::run_rules::{CardTally, RunRules, day_rules};
use crate::cards::seals::{Card, Landing, Seal, SealBalance, extra_levels, passed_seal};
use crate::cards::{
    CardCollection, CardId, CardType, Kingdom, Rarity, Refusal, card_def, landing, lot_refusal,
    needs_discard, validate_play,
};
use crate::core::balance::Balance;
use crate::economy::Treasury;
use crate::meta::loadout::RunLoadout;
use crate::meta::profile::Profile;
use crate::rounds::decisions::{Decisions, PendingDecision};
use crate::rounds::embargo::TodaysEmbargo;
use crate::rounds::run_effects::RunEffects;
use crate::rounds::second_dawn::SecondDawn;
use crate::rounds::{PauseState, RunPhase, StartBattle};
use crate::ui::action_panel::OpenPanel;
use crate::ui::beam::Beam;
use crate::ui::decrees_view::decree_art;
use crate::ui::hand_reveal::{
    CardPose, HandReveal, back_display, burst_at, hand_flourishes, pose_transform,
};
use crate::ui::kit::{
    CREAM, INK, Icon, KitButton, MUTED_CREAM, Skin, Tint, Tone, WARNING_CREAM, bold_text,
    centered_text, hint_plate, icon, kit_button, set_button_enabled, set_display, set_text,
    skin_image, text,
};
use crate::ui::move_view::MoveGrab;
use crate::ui::play_choice_view::{ChoiceMatter, PlayChoice};
use crate::ui::pointer::{
    BlocksWorldPointer, FallbackCursor, PauseInput, PointerOverUi, WorldInput, cursor_world,
};
use crate::units::combat::Health;
use crate::world::camera::MainCamera;
use crate::world::camera_shake::CameraShake;

pub struct HandViewPlugin;

impl Plugin for HandViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<HandSelection>()
            .init_resource::<HandReveal>()
            .init_resource::<PyrePick>()
            .add_observer(press_hand_button)
            .add_systems(Startup, spawn_hand_bar)
            .add_systems(
                Update,
                (
                    cancel_selection,
                    press_reroll_key.run_if(in_state(RunPhase::Planning)),
                    play_on_clicked_lot,
                )
                    .chain()
                    .before(WorldInput)
                    .before(PauseInput),
            )
            .add_systems(
                Update,
                (
                    forget_stale_selection,
                    track_reveal,
                    rebuild_hand,
                    animate_reveal,
                    shake_on_legendary,
                    refresh_hand_bar,
                    show_hand_hint,
                    show_crowd.run_if(in_state(RunPhase::Planning)),
                    fit_row,
                    lift_cards,
                    enlarge_hovered_reserve,
                    highlight_lots.in_set(ChooseLotHighlights),
                    show_pyre_refund,
                )
                    .chain()
                    .after(WorldInput),
            );
        if std::env::var("JUEGO_SCREENSHOT").is_ok()
            && std::env::var("JUEGO_DEMO").as_deref() == Ok("hand")
        {
            app.add_systems(Update, run_hand_demo);
        }
        if std::env::var("JUEGO_SCREENSHOT").is_ok()
            && std::env::var("JUEGO_DEMO").as_deref() == Ok("reveal")
        {
            app.add_systems(Update, run_reveal_demo.before(track_reveal));
        }
        if std::env::var("JUEGO_SCREENSHOT").is_ok()
            && std::env::var("JUEGO_DEMO").as_deref() == Ok("legendary")
        {
            app.add_systems(Update, run_legendary_demo.before(track_reveal));
        }
        if std::env::var("JUEGO_SCREENSHOT").is_ok()
            && std::env::var("JUEGO_DEMO").as_deref() == Ok("fusion-hint")
        {
            app.add_systems(Update, run_fusion_hint_demo.before(track_reveal));
        }
        if std::env::var("JUEGO_SCREENSHOT").is_ok()
            && std::env::var("JUEGO_DEMO").as_deref() == Ok("reserve")
        {
            app.add_systems(Update, run_reserve_demo.before(track_reveal));
        }
        if std::env::var("JUEGO_SCREENSHOT").is_ok()
            && matches!(
                std::env::var("JUEGO_DEMO").as_deref(),
                Ok("full-hand" | "seven-cards")
            )
        {
            app.add_systems(Update, run_full_hand_demo.before(track_reveal));
        }
        if std::env::var("JUEGO_SCREENSHOT").is_ok()
            && std::env::var("JUEGO_DEMO").as_deref() == Ok("seals")
        {
            app.add_systems(Update, run_seals_demo.before(track_reveal));
        }
    }
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HandSelection(pub Option<CardSource>);

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
struct PyrePick(Option<Lot>);

#[derive(Component)]
struct PyreLabel;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CardArt {
    pub path: &'static str,
    pub frame: Option<[f32; 4]>,
}

impl CardArt {
    pub const fn image(path: &'static str) -> Self {
        Self { path, frame: None }
    }

    pub const fn frame(path: &'static str, frame: [f32; 4]) -> Self {
        Self {
            path,
            frame: Some(frame),
        }
    }
}

const ARROW: CardArt = CardArt::image("tiny_swords/Units/Blue Units/Archer/Arrow.png");
const HEAL: CardArt = CardArt::frame(
    "tiny_swords/Units/Blue Units/Monk/Heal_Effect.png",
    [960.0, 0.0, 1152.0, 192.0],
);
const FIRE: CardArt = CardArt::frame(
    "tiny_swords/Particle FX/Fire_01.png",
    [192.0, 0.0, 256.0, 64.0],
);
const EXPLOSION: CardArt = CardArt::frame(
    "tiny_swords/Particle FX/Explosion_01.png",
    [576.0, 0.0, 768.0, 192.0],
);
const SWORD_ICON: CardArt = CardArt::image("tiny_swords/UI Elements/UI Elements/Icons/Icon_05.png");
const SCROLL: CardArt = CardArt::frame(
    "tiny_swords/UI Elements/UI Elements/Banners/Banner.png",
    [24.0, 318.0, 130.0, 428.0],
);
const GOLD: CardArt =
    CardArt::image("tiny_swords/Terrain/Resources/Gold/Gold Resource/Gold_Resource.png");
const CASTLE: CardArt = CardArt::image("tiny_swords/Buildings/Blue Buildings/Castle.png");
const WIND: CardArt = CardArt::frame(
    "tiny_swords/Particle FX/Dust_02.png",
    [192.0, 0.0, 256.0, 64.0],
);
const DAWN: CardArt = CardArt::image("tiny_swords/UI Elements/UI Elements/Icons/Icon_10.png");
const LAND: CardArt = CardArt::frame(
    "tiny_swords/Terrain/Tileset/Tilemap_color1.png",
    [0.0, 0.0, 192.0, 192.0],
);

fn ingredient_art(ingredient: Ingredient) -> CardArt {
    let home = match ingredient {
        Ingredient::Doctrine(doctrine) => doctrine_home(doctrine),
        _ => None,
    };
    match (home, ingredient.card()) {
        (Some((kind, _)), _) => CardArt::image(construction_image_path(kind)),
        (None, Some(card)) => card_art(card),
        (None, None) => SWORD_ICON,
    }
}

pub fn card_art(card: CardId) -> CardArt {
    if let Some(fusion) = Fusion::of_card(card) {
        return ingredient_art(fusion.recipe().transformed);
    }
    if let Some(kind) = card.building() {
        return CardArt::image(construction_image_path(kind));
    }
    if let Some(kind) = card.upgrade() {
        return CardArt::image(kind.icon_path());
    }
    if let Some(decree) = Decree::of_card(card) {
        return decree_art(decree);
    }
    match card {
        CardId::Expand => LAND,
        CardId::ArrowRain => ARROW,
        CardId::DivineHeal => HEAL,
        CardId::Wildfire => FIRE,
        CardId::WarCry => SWORD_ICON,
        CardId::Explosion => EXPLOSION,
        CardId::CastleRepair => CASTLE,
        CardId::SecondDawn => DAWN,
        CardId::Gale => WIND,
        CardId::RoyalCopy | CardId::RoyalDesign => SCROLL,
        CardId::Pyre => FIRE,
        _ => GOLD,
    }
}

pub fn type_tint(card_type: CardType) -> Tint {
    match card_type {
        CardType::Construction => Tint::Blue,
        CardType::Upgrade => Tint::Yellow,
        CardType::Decree => Tint::Black,
        CardType::Power => Tint::Red,
        CardType::Boon => Tint::Purple,
    }
}

pub fn rarity_glow(rarity: Rarity) -> Option<(Color, f32)> {
    match rarity {
        Rarity::Common => None,
        Rarity::Uncommon => Some((Color::srgba(0.62, 0.78, 0.91, 0.75), 16.0)),
        Rarity::Rare => Some((Color::srgba(0.96, 0.77, 0.26, 0.85), 24.0)),
        Rarity::Legendary => Some((LEGENDARY_PURPLE.with_alpha(0.95), 32.0)),
    }
}

pub fn lit_glow(rarity: Rarity, glow: f32) -> Option<(Color, f32)> {
    if glow <= 0.0 {
        return None;
    }
    rarity_glow(rarity).map(|(color, blur)| {
        let alpha = (color.alpha() * glow.min(1.0) + (glow - 1.0).max(0.0) * 0.15).min(1.0);
        (color.with_alpha(alpha), blur * glow)
    })
}

pub fn hint_glow(glow: f32) -> Option<(Color, f32)> {
    (glow > 0.0).then(|| {
        let strength = glow.min(1.0);
        (
            LEGENDARY_PURPLE.with_alpha(HINT_ALPHA * strength),
            HINT_BLUR * strength,
        )
    })
}

pub fn card_glows(rarity: Option<Rarity>, hinted: bool, glow: f32) -> Vec<(Color, f32)> {
    let rarity_glow = rarity.and_then(|rarity| lit_glow(rarity, glow));
    let hint = hinted.then(|| hint_glow(glow)).flatten();
    rarity_glow.into_iter().chain(hint).collect()
}

pub fn fusion_note(hint: Option<FusionHint>) -> Option<String> {
    match hint? {
        FusionHint::CombinesWith(fusion) => Some(format!("Combina com {}", fusion.name())),
        FusionHint::Glow => None,
    }
}

pub fn reroll_label(price: u32) -> String {
    format!("Trocar Mão ({price})")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardClick {
    Select,
    Play,
    Deselect,
    Stash { slot_in_hand: usize, space: usize },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clicked {
    pub needs_lot: bool,
    pub playable: bool,
}

pub fn card_click(
    clicked: CardSource,
    card: Option<Clicked>,
    selection: Option<CardSource>,
) -> CardClick {
    let plays_at_once = card.is_some_and(|card| card.playable && !card.needs_lot);
    match (clicked, selection) {
        (CardSource::Reserve(space), Some(CardSource::Hand(slot_in_hand)))
        | (CardSource::Hand(slot_in_hand), Some(CardSource::Reserve(space))) => CardClick::Stash {
            slot_in_hand,
            space,
        },
        (CardSource::Reserve(space), Some(CardSource::Reserve(chosen)))
            if plays_at_once && space == chosen =>
        {
            CardClick::Play
        }
        (CardSource::Hand(_), _) if plays_at_once => CardClick::Play,
        _ if selection == Some(clicked) => CardClick::Deselect,
        _ => CardClick::Select,
    }
}

pub const RESERVE_LABEL: &str = "Reserva";
pub const RESERVE_HINT: &str = "Guarda 1 carta para depois";

pub fn valid_lots(card: CardId, board: &Board) -> Vec<Lot> {
    board
        .lots()
        .filter(|lot| lot_refusal(card, Some(*lot), board).is_none())
        .collect()
}

pub fn level_up_lots(card: CardId, board: &Board) -> Vec<Lot> {
    let Some(kind) = card.building() else {
        return Vec::new();
    };
    board
        .constructions()
        .filter(|(_, construction)| can_level_up(Some(*construction), kind))
        .map(|(lot, _)| lot)
        .collect()
}

pub fn entry_note(
    card: Card,
    aimed: Option<Lot>,
    board: &Board,
    decrees: &Decrees,
) -> Option<String> {
    card.id.building()?;
    let extra = match aimed {
        Some(lot) if board.content(lot).is_some() => return None,
        Some(lot) => lot_entry_extra(board, lot, card.seal, decrees),
        None => extra_levels(card.seal),
    };
    (extra > 0).then(|| format!("Entra no nível {}", entry_level(0, extra)))
}

pub fn level_up_note(card: CardId, board: &Board) -> Option<String> {
    let kind = card.building()?;
    board
        .constructions()
        .filter(|(_, construction)| can_level_up(Some(*construction), kind))
        .map(|(_, construction)| construction.level + 1)
        .max()
        .map(|level| format!("Sobe para nível {level}"))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Gain {
    Level(String),
    Copies(PurchaseNote),
}

pub fn power_note(card: Card, collection: &CardCollection) -> Option<PurchaseNote> {
    let slot = collection.power_slot_of(card.id)?;
    Some(purchase_note(collection.powers()[slot], card.seal))
}

pub fn face_text(card: Card, collection: &CardCollection, balance: &Balance) -> String {
    power_text(card.id, copies_after(card, collection), balance)
}

pub const CANCEL_HINT: &str = "Clique direito ou Esc cancela";
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SealNote {
    pub name: String,
    pub rule: String,
}

pub fn seal_note(card: Card, landing: Landing, balance: &SealBalance) -> Option<SealNote> {
    let seal = card.seal?;
    Some(SealNote {
        name: seal.name().to_string(),
        rule: match passed_seal(card.seal, landing) {
            Some(_) => seal.rule(balance),
            None => blocked_seal(landing).to_string(),
        },
    })
}

fn blocked_seal(landing: Landing) -> &'static str {
    match landing {
        Landing::Over(Some(_)) => "Já tem Selo: preço normal",
        _ => "Não passa: preço normal",
    }
}

pub fn hand_hint(pending: Option<PendingDecision>) -> &'static str {
    pending.map_or(CANCEL_HINT, PendingDecision::hint)
}

pub fn hovered_area(card: CardId, hovered: Option<Lot>, valid: &[Lot], board: &Board) -> Vec<Lot> {
    let shaped = card
        .upgrade()
        .or_else(|| match Fusion::of_card(card)?.recipe().transformed {
            Ingredient::Upgrade(kind) => Some(kind),
            _ => None,
        });
    let shape = |lot: Lot| match card.building() {
        Some(ConstructionKind::House) => Some(
            board
                .construction(lot)
                .filter(|current| current.kind == ConstructionKind::House)
                .map_or(AreaShape::Cross, house_shape),
        ),
        _ => shaped
            .and_then(|kind| played_upgrade(board, lot, kind))
            .and_then(UpgradeKind::shape),
    };
    match hovered.and_then(|lot| Some((lot, shape(lot)?))) {
        Some((lot, shape)) if valid.contains(&lot) => area_lots(shape, lot, board.size()),
        _ => Vec::new(),
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandButton {
    Card(usize),
    Reserve(usize),
    Reroll,
    Battle,
}

impl HandButton {
    fn source(self) -> Option<CardSource> {
        match self {
            HandButton::Card(slot) => Some(CardSource::Hand(slot)),
            HandButton::Reserve(space) => Some(CardSource::Reserve(space)),
            HandButton::Reroll | HandButton::Battle => None,
        }
    }
}

#[derive(Component)]
struct HandBar;

#[derive(Component)]
struct CardRow;

#[derive(Component)]
struct RerollLabel;

#[derive(Component)]
struct HandHint;

#[derive(Component)]
struct HintPlate;

#[derive(Component)]
pub struct HandButtons;

#[derive(Component)]
struct CrowdPlate;

#[derive(Component)]
struct CrowdLabel;

#[derive(Component, Clone, Copy, Debug)]
struct RevealedCard {
    index: usize,
    rarity: Option<Rarity>,
    hinted: bool,
}

#[derive(Component, Clone, Copy, Debug)]
struct CardBack(usize);

#[derive(Component, Clone, Copy, Debug)]
struct CardBeam(usize);

const CARD_SIZE: Vec2 = Vec2::new(160.0, 220.0);
pub const HAND_HEIGHT: f32 = CARD_SIZE.y + BAR_BOTTOM + SELECTED_LIFT;
const CARD_GAP: f32 = 14.0;
const CARDS_RIGHT: f32 = 20.0;
const ART_HEIGHT: f32 = 66.0;
const SEAL_NAME_SIZE: f32 = 12.0;
const WIDE_NOTE_SIZE: f32 = 11.0;
const WIDE_NOTE_WIDTH: f32 = 146.0;
const CROWDED_NAME_SIZE: f32 = 14.0;
const SEAL_RULE_SIZE: f32 = 10.5;
const HOVER_LIFT: f32 = 10.0;
const SELECTED_LIFT: f32 = 26.0;
const BAR_BOTTOM: f32 = 12.0;
const BUTTONS_LEFT: f32 = 12.0;
const BUTTONS_BOTTOM: f32 = 24.0;
const BUTTON_SIZE: Vec2 = Vec2::new(176.0, 50.0);
const REROLL_KEY: KeyCode = KeyCode::KeyR;
const REROLL_KEY_LABEL: &str = "R";
const KEY_LABEL_SIZE: f32 = 12.0;
const SELECTED_BORDER: Color = Color::srgb(1.0, 0.86, 0.35);
const DISABLED_TINT: Color = Color::srgba(0.55, 0.55, 0.55, 1.0);
const EMPTY_SLOT_COLOR: Color = Color::srgba(0.98, 0.93, 0.82, 0.12);
const RESERVE_FRAME_COLOR: Color = Color::srgba(0.07, 0.09, 0.12, 0.45);
const RESERVE_SLOT_COLOR: Color = Color::srgba(0.98, 0.93, 0.82, 0.45);
const RESERVE_PADDING: f32 = 8.0;
const RESERVE_GAP: f32 = 12.0;
const RESERVE_LABEL_SIZE: f32 = 15.0;
const RESERVE_LABEL_HEIGHT: f32 = 20.0;
const RESERVE_ROW_GAP: f32 = 12.0;
const RESERVE_SCALE: f32 = 0.6;
const RESERVE_HINT_SIZE: f32 = 12.0;
const RAISED_RESERVE_Z: i32 = 1;
const RESERVE_SLOT_SIZE: Vec2 = Vec2::new(CARD_SIZE.x * RESERVE_SCALE, CARD_SIZE.y * RESERVE_SCALE);
const HINT_MAX_WIDTH: f32 = 204.0;
const CARDS_LEFT: f32 = BUTTONS_LEFT + HINT_MAX_WIDTH + 6.0;
const HINT_SIZE: f32 = 13.0;
pub const MARK_COLOR: Color = Color::srgb(1.0, 0.86, 0.35);
const MARK_BAND_COLOR: Color = Color::srgba(0.06, 0.04, 0.03, 0.55);
const GAIN_COLOR: Color = Color::srgb(0.55, 0.88, 1.0);
pub const FUSION_NOTE_COLOR: Color = Color::srgb(0.84, 0.66, 1.0);
pub const LEGENDARY_PURPLE: Color = Color::srgb(0.68, 0.36, 0.9);
const HINT_ALPHA: f32 = 0.8;
const HINT_BLUR: f32 = 20.0;
const LEGENDARY_SHAKE: f32 = 0.55;
const BACK_CREST_SIZE: f32 = 56.0;
const RIBBON_RISE: f32 = 16.0;

fn spawn_hand_bar(mut commands: Commands, asset_server: Res<AssetServer>) {
    let bar = commands
        .spawn((
            Name::new("HandBar"),
            HandBar,
            Node {
                display: Display::None,
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                bottom: Val::Px(0.0),
                height: Val::Px(HAND_HEIGHT),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.spawn((
        Name::new("HandCards"),
        CardRow,
        BlocksWorldPointer,
        Hovered::default(),
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(CARDS_RIGHT),
            bottom: Val::Px(BAR_BOTTOM),
            column_gap: Val::Px(CARD_GAP),
            align_items: AlignItems::FlexEnd,
            ..default()
        },
        ChildOf(bar),
    ));
    commands
        .spawn((
            Name::new("HandButtons"),
            HandButtons,
            BlocksWorldPointer,
            Hovered::default(),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(BUTTONS_LEFT),
                bottom: Val::Px(BUTTONS_BOTTOM),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(10.0),
                ..default()
            },
            ChildOf(bar),
        ))
        .with_children(|column| {
            spawn_action_button(column, &asset_server, HandButton::Reroll, Tone::Blue);
            spawn_action_button(column, &asset_server, HandButton::Battle, Tone::Red);
            column
                .spawn((
                    HintPlate,
                    Visibility::Hidden,
                    Node {
                        max_width: Val::Px(HINT_MAX_WIDTH),
                        ..default()
                    },
                ))
                .with_children(|limit| {
                    limit
                        .spawn(hint_plate(&asset_server))
                        .with_child((HandHint, text(CANCEL_HINT, HINT_SIZE, INK)));
                });
            column
                .spawn((
                    CrowdPlate,
                    Node {
                        display: Display::None,
                        max_width: Val::Px(HINT_MAX_WIDTH),
                        ..default()
                    },
                ))
                .with_children(|limit| {
                    limit
                        .spawn(hint_plate(&asset_server))
                        .with_child((CrowdLabel, text("", HINT_SIZE, INK)));
                });
        });
}

fn spawn_action_button(
    parent: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    action: HandButton,
    tone: Tone,
) {
    let mut button = parent.spawn((
        action,
        kit_button(asset_server, tone),
        Node {
            width: Val::Px(BUTTON_SIZE.x),
            height: Val::Px(BUTTON_SIZE.y),
            column_gap: Val::Px(8.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            padding: UiRect::bottom(Val::Px(5.0)),
            ..default()
        },
    ));
    match action {
        HandButton::Battle => {
            button.with_children(|inside| {
                inside.spawn(icon(asset_server, Icon::Sword, 22.0));
                inside.spawn(bold_text("Batalhar", 18.0));
            });
        }
        _ => {
            button.with_children(|inside| {
                inside.spawn(icon(asset_server, Icon::Gold, 22.0));
                inside.spawn((RerollLabel, bold_text("", 16.0)));
                inside.spawn((
                    text(REROLL_KEY_LABEL, KEY_LABEL_SIZE, CREAM),
                    Node {
                        position_type: PositionType::Absolute,
                        top: Val::Px(3.0),
                        right: Val::Px(8.0),
                        ..default()
                    },
                ));
            });
        }
    }
}

fn art_node(asset_server: &AssetServer, art: CardArt, tint: Color) -> impl Bundle {
    let mut image = ImageNode::new(asset_server.load(art.path)).with_color(tint);
    image.rect = art.frame.map(|[x0, y0, x1, y1]| Rect::new(x0, y0, x1, y1));
    (
        image,
        Node {
            height: Val::Percent(100.0),
            max_height: Val::Px(ART_HEIGHT),
            max_width: Val::Px(CARD_SIZE.x - 40.0),
            ..default()
        },
    )
}

struct CardFace {
    card: Card,
    text: String,
    seal_note: Option<SealNote>,
    gain: Option<Gain>,
    price: u32,
    refusal: Option<Refusal>,
    selected: bool,
    pose: CardPose,
    hint: Option<FusionHint>,
}

pub fn glows_shadow(glows: Vec<(Color, f32)>) -> BoxShadow {
    let lit = |(color, blur): (Color, f32)| ShadowStyle {
        color,
        x_offset: Val::ZERO,
        y_offset: Val::ZERO,
        spread_radius: Val::Px(2.0),
        blur_radius: Val::Px(blur),
    };
    BoxShadow(glows.into_iter().map(lit).collect())
}

fn spawn_card_back(
    parent: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    index: usize,
    pose: CardPose,
) {
    parent
        .spawn((
            CardBack(index),
            Node {
                display: back_display(pose),
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                top: Val::Px(-RIBBON_RISE),
                bottom: Val::Px(0.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            skin_image(asset_server, Skin::Wood),
            Pickable::IGNORE,
        ))
        .with_child((
            icon(asset_server, Icon::Shield, BACK_CREST_SIZE),
            Pickable::IGNORE,
        ));
}

fn spawn_seal_note(parent: &mut ChildSpawnerCommands, seal: Seal, note: SealNote) {
    parent
        .spawn((
            Node {
                width: Val::Px(CARD_SIZE.x - 20.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                border_radius: BorderRadius::all(Val::Px(5.0)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(seal_color(seal)),
        ))
        .with_children(|plate| {
            plate.spawn(bold_text(note.name, SEAL_NAME_SIZE));
            plate.spawn(centered_text(note.rule, SEAL_RULE_SIZE, CREAM));
        });
}

fn spawn_empty_slot(parent: &mut ChildSpawnerCommands) {
    parent.spawn((
        Node {
            width: Val::Px(CARD_SIZE.x),
            height: Val::Px(CARD_SIZE.y),
            border: UiRect::all(Val::Px(2.0)),
            border_radius: BorderRadius::all(Val::Px(10.0)),
            ..default()
        },
        BorderColor::all(EMPTY_SLOT_COLOR),
        Pickable::IGNORE,
    ));
}

fn spawn_reserve(
    parent: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    faces: Vec<Option<CardFace>>,
    selected: Option<usize>,
    now: f32,
) {
    parent
        .spawn((
            Name::new("Reserve"),
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(RESERVE_ROW_GAP),
                padding: UiRect::all(Val::Px(RESERVE_PADDING)),
                margin: UiRect::new(
                    Val::ZERO,
                    Val::Px(RESERVE_GAP),
                    Val::ZERO,
                    Val::Px(-RESERVE_PADDING),
                ),
                border_radius: BorderRadius::all(Val::Px(14.0)),
                ..default()
            },
            BackgroundColor(RESERVE_FRAME_COLOR),
        ))
        .with_children(|frame| {
            frame.spawn((
                text(RESERVE_LABEL, RESERVE_LABEL_SIZE, CREAM),
                Node {
                    height: Val::Px(RESERVE_LABEL_HEIGHT),
                    ..default()
                },
                Pickable::IGNORE,
            ));
            frame
                .spawn(Node {
                    column_gap: Val::Px(CARD_GAP),
                    ..default()
                })
                .with_children(|spaces| {
                    for (space, face) in faces.into_iter().enumerate() {
                        let button = HandButton::Reserve(space);
                        match face {
                            Some(face) => {
                                spawn_reserved_card(spaces, asset_server, button, face, now)
                            }
                            None => spawn_empty_reserve(spaces, button, selected == Some(space)),
                        }
                    }
                });
        });
}

#[derive(Component)]
struct ReservedCard;

fn spawn_reserved_card(
    parent: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    button: HandButton,
    face: CardFace,
    now: f32,
) {
    parent
        .spawn((
            Node {
                width: Val::Px(RESERVE_SLOT_SIZE.x),
                height: Val::Px(RESERVE_SLOT_SIZE.y),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|slot| {
            slot.spawn((
                ReservedCard,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px((RESERVE_SLOT_SIZE.x - CARD_SIZE.x) / 2.0),
                    bottom: Val::Px(0.0),
                    ..default()
                },
                standing_on_its_base(RESERVE_SCALE),
                GlobalZIndex(0),
                Pickable::IGNORE,
            ))
            .with_children(|holder| spawn_card(holder, asset_server, button, face, now));
        });
}

fn standing_on_its_base(scale: f32) -> UiTransform {
    UiTransform {
        translation: Val2::percent(0.0, 50.0 * (1.0 - scale)),
        scale: Vec2::splat(scale),
        ..default()
    }
}

fn enlarge_hovered_reserve(
    mut holders: Query<(&Children, &mut UiTransform, &mut GlobalZIndex), With<ReservedCard>>,
    cards: Query<&Hovered>,
) {
    for (children, mut transform, mut z) in &mut holders {
        let hovered = cards.iter_many(children).flatten().any(Hovered::get);
        let (scale, layer) = match hovered {
            true => (1.0, RAISED_RESERVE_Z),
            false => (RESERVE_SCALE, 0),
        };
        transform.set_if_neq(standing_on_its_base(scale));
        z.set_if_neq(GlobalZIndex(layer));
    }
}

fn spawn_empty_reserve(parent: &mut ChildSpawnerCommands, button: HandButton, selected: bool) {
    let border = if selected {
        SELECTED_BORDER
    } else {
        RESERVE_SLOT_COLOR
    };
    parent
        .spawn((
            Button,
            Hovered::default(),
            button,
            Node {
                width: Val::Px(RESERVE_SLOT_SIZE.x),
                height: Val::Px(RESERVE_SLOT_SIZE.y),
                border: UiRect::all(Val::Px(2.0)),
                border_radius: BorderRadius::all(Val::Px(10.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                padding: UiRect::all(Val::Px(6.0)),
                ..default()
            },
            BorderColor::all(border),
        ))
        .with_children(|slot| {
            slot.spawn((
                centered_text(RESERVE_HINT, RESERVE_HINT_SIZE, MUTED_CREAM),
                Pickable::IGNORE,
            ));
            slot.spawn(hover_skirt());
        });
}

fn spawn_card(
    parent: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    button: HandButton,
    face: CardFace,
    now: f32,
) {
    let def = card_def(face.card.id);
    let crowded = face.crowded();
    let enabled = face.refusal.is_none();
    let tint = if enabled { Color::WHITE } else { DISABLED_TINT };
    let glowing = (enabled && !face.selected).then_some(def.rarity);
    let hinted = !face.selected && face.hint == Some(FusionHint::Glow);
    let shadow = if face.selected {
        BoxShadow::new(
            SELECTED_BORDER,
            Val::ZERO,
            Val::ZERO,
            Val::Px(4.0),
            Val::Px(14.0),
        )
    } else {
        glows_shadow(card_glows(glowing, hinted, face.pose.glow))
    };
    let text_color = if enabled { CREAM } else { MUTED_CREAM };
    let mut paper = skin_image(asset_server, Skin::SpecialPaper);
    paper.color = tint;
    let revealed = match button {
        HandButton::Card(index) => Some(index),
        _ => None,
    };
    let mut card = parent.spawn((
        Button,
        Hovered::default(),
        button,
        Node {
            width: Val::Px(CARD_SIZE.x),
            height: Val::Px(CARD_SIZE.y),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: Val::Px(if crowded { 2.0 } else { 4.0 }),
            padding: UiRect::new(Val::Px(16.0), Val::Px(16.0), Val::Px(0.0), Val::Px(16.0)),
            ..default()
        },
        paper,
        shadow,
        pose_transform(face.pose, now),
    ));
    if let Some(index) = revealed {
        card.insert(RevealedCard {
            index,
            rarity: glowing,
            hinted,
        });
    }
    card.with_children(|body| {
        if let Some(index) = revealed {
            body.spawn((CardBeam(index), Beam::of(face.pose, LEGENDARY_PURPLE)));
        }
        let mut ribbon = skin_image(asset_server, Skin::Ribbon(type_tint(def.card_type())));
        ribbon.color = tint;
        body.spawn((
            Node {
                width: Val::Px(CARD_SIZE.x - 6.0),
                height: Val::Px(40.0),
                margin: UiRect::top(Val::Px(-RIBBON_RISE)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                padding: UiRect::bottom(Val::Px(7.0)),
                flex_shrink: 0.0,
                ..default()
            },
            ribbon,
        ))
        .with_child(bold_text(def.card_type().label(), 14.0));
        body.spawn(Node {
            width: Val::Percent(100.0),
            height: Val::Px(ART_HEIGHT + 4.0),
            min_height: Val::Px(0.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        })
        .with_child(art_node(asset_server, card_art(face.card.id), tint));
        let mut name = body.spawn(centered_text(
            def.name,
            if crowded { CROWDED_NAME_SIZE } else { 17.0 },
            text_color,
        ));
        if crowded {
            name.insert(TextLayout::no_wrap());
        }
        body.spawn(centered_text(face.text, 12.0, text_color));
        if let (Some(note), Some(seal)) = (face.seal_note, face.card.seal) {
            spawn_seal_note(body, seal, note);
        }
        match face.gain {
            Some(Gain::Level(note)) => {
                body.spawn(centered_text(note, 13.0, GAIN_COLOR));
            }
            Some(Gain::Copies(note)) => spawn_purchase_note(body, note),
            None => {}
        }
        if let Some(note) = fusion_note(face.hint) {
            if crowded {
                body.spawn(wide_note(note, FUSION_NOTE_COLOR));
            } else {
                body.spawn(centered_text(note, 13.0, FUSION_NOTE_COLOR));
            }
        }
        body.spawn(Node {
            margin: UiRect::top(Val::Auto),
            column_gap: Val::Px(4.0),
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|footer| match face.refusal {
            Some(refusal) if refusal != Refusal::NotEnoughGold => {
                footer.spawn(centered_text(refusal.label(), 12.0, WARNING_CREAM));
            }
            _ => {
                footer.spawn(icon(asset_server, Icon::Gold, 22.0));
                let price_color = if enabled { CREAM } else { WARNING_CREAM };
                footer.spawn(centered_text(face.price.to_string(), 18.0, price_color));
            }
        });
        if let Some(index) = revealed {
            spawn_card_back(body, asset_server, index, face.pose);
        }
        body.spawn(hover_skirt());
    });
}

impl CardFace {
    fn crowded(&self) -> bool {
        let reaches_mark = matches!(&self.gain, Some(Gain::Copies(note)) if note.reaches_mark);
        let more = reaches_mark || fusion_note(self.hint).is_some();
        self.seal_note.is_some() && self.gain.is_some() && more
    }
}

fn spawn_purchase_note(body: &mut ChildSpawnerCommands, note: PurchaseNote) {
    if !note.reaches_mark {
        body.spawn(wide_note(
            format!("{}\n{}", note.held, note.gain),
            GAIN_COLOR,
        ));
        return;
    }
    body.spawn((
        Node {
            width: Val::Px(WIDE_NOTE_WIDTH),
            flex_direction: FlexDirection::Column,
            flex_shrink: 0.0,
            border_radius: BorderRadius::all(Val::Px(4.0)),
            ..default()
        },
        BackgroundColor(MARK_BAND_COLOR),
    ))
    .with_children(|band| {
        band.spawn(wide_note(note.held, GAIN_COLOR));
        band.spawn(wide_note(note.gain, MARK_COLOR));
    });
}

fn wide_note(note: String, color: Color) -> impl Bundle {
    (
        centered_text(note, WIDE_NOTE_SIZE, color),
        Node {
            width: Val::Px(WIDE_NOTE_WIDTH),
            flex_shrink: 0.0,
            ..default()
        },
    )
}

#[derive(SystemParam)]
struct HandState<'w, 's> {
    balance: Res<'w, Balance>,
    loadout: Res<'w, RunLoadout>,
    tally: Res<'w, CardTally>,
    hand: Res<'w, Hand>,
    reserve: Res<'w, Reserve>,
    board: Res<'w, Board>,
    cards: Res<'w, PlayerCards>,
    treasury: Res<'w, Treasury>,
    decrees: Res<'w, Decrees>,
    dawn: Res<'w, SecondDawn>,
    fusions: Res<'w, FusionRecord>,
    profile: Res<'w, Profile>,
    embargo: TodaysEmbargo<'w>,
    reveal: Res<'w, HandReveal>,
    time: Res<'w, Time<Real>>,
    buildings: Query<'w, 's, (&'static Building, &'static Health)>,
}

impl HandState<'_, '_> {
    fn changed(&self) -> bool {
        self.hand.is_changed()
            || self.reserve.is_changed()
            || self.board.is_changed()
            || self.treasury.is_changed()
            || self.loadout.is_changed()
            || self.tally.is_changed()
            || self.cards.is_changed()
            || self.decrees.is_changed()
            || self.fusions.is_changed()
            || self.profile.is_changed()
            || self.embargo.is_changed()
    }

    fn rules(&self) -> RunRules {
        day_rules(&self.loadout, *self.tally, &self.decrees, &self.balance)
    }

    fn now(&self) -> f32 {
        self.time.elapsed_secs()
    }

    fn face_up(&self, index: usize) -> bool {
        self.reveal.pose(index, self.now()).face_up()
    }

    fn refusal(&self, card: Card) -> Option<Refusal> {
        let kingdom = Kingdom {
            board: &self.board,
            collection: &self.cards.collection,
            decrees: &self.decrees,
            castle_wounded: castle_wounded(self.buildings.iter()),
            rules: self.rules(),
            dawn: *self.dawn,
        };
        if let Some(closed) = day_refusal(self.embargo.get(), &kingdom.rules) {
            return Some(closed);
        }
        let refused =
            |lot| validate_play(card, lot, self.treasury.gold, &kingdom, &self.balance.cards).err();
        let lots = valid_lots(card.id, &self.board);
        let refusal = if lots.iter().any(|lot| refused(Some(*lot)).is_none()) {
            None
        } else {
            refused(lots.first().copied())
        };
        refusal.filter(|refusal| !refusal.opens_choice())
    }

    fn card(&self, source: CardSource) -> Option<Card> {
        source.card(&self.hand, &self.reserve)
    }

    fn clicked(&self, source: CardSource) -> Option<Clicked> {
        self.card(source).map(|card| Clicked {
            needs_lot: card_def(card.id).needs_lot(),
            playable: self.refusal(card).is_none(),
        })
    }

    fn landing(&self, card: Card, aimed: Option<Lot>) -> Landing {
        landing(card.id, aimed, &self.board, &self.cards.collection)
    }

    fn face(&self, card: Card, aimed: Option<Lot>, selected: bool, pose: CardPose) -> CardFace {
        let aimed = aimed.filter(|_| selected);
        let landing = self.landing(card, aimed);
        let rules = self.rules();
        let progress =
            fusion_progress(&self.board, &self.decrees, &self.cards.collection).within(&rules);
        let discovered = possible_fusions(&self.profile.discovered_fusions, &rules);
        CardFace {
            card,
            text: face_text(card, &self.cards.collection, &self.balance),
            seal_note: seal_note(card, landing, &self.balance.cards.seals),
            gain: entry_note(card, aimed, &self.board, &self.decrees)
                .or_else(|| level_up_note(card.id, &self.board))
                .map(Gain::Level)
                .or_else(|| power_note(card, &self.cards.collection).map(Gain::Copies)),
            price: rules.price(card, landing, &self.balance.cards),
            refusal: self.refusal(card),
            selected,
            pose,
            hint: fusion_hint(card.id, &progress, &discovered, &self.fusions),
        }
    }

    fn faces(&self, selection: HandSelection, aimed: Option<Lot>) -> Vec<Option<CardFace>> {
        self.hand
            .slots
            .iter()
            .enumerate()
            .map(|(index, slot)| {
                let selected = selection.0 == Some(CardSource::Hand(index));
                slot.map(|card| {
                    self.face(card, aimed, selected, self.reveal.pose(index, self.now()))
                })
            })
            .collect()
    }

    fn reserve_faces(&self, selection: HandSelection, aimed: Option<Lot>) -> Vec<Option<CardFace>> {
        self.reserve
            .spaces()
            .iter()
            .enumerate()
            .map(|(space, held)| {
                let selected = selection.0 == Some(CardSource::Reserve(space));
                held.map(|card| self.face(card, aimed, selected, CardPose::SETTLED))
            })
            .collect()
    }
}

fn rebuild_hand(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    state: HandState,
    selection: Res<HandSelection>,
    highlights: Res<LotHighlights>,
    mut shown: Local<(Landing, Option<Lot>)>,
    row: Single<Entity, With<CardRow>>,
) {
    let aimed = highlights
        .hovered
        .filter(|lot| highlights.valid.contains(lot));
    let landing = selection
        .0
        .and_then(|source| state.card(source))
        .map_or(Landing::Fresh, |card| state.landing(card, aimed));
    if !state.changed() && !selection.is_changed() && *shown == (landing, aimed) {
        return;
    }
    *shown = (landing, aimed);
    let row = *row;
    commands.entity(row).despawn_children();
    let faces = state.faces(*selection, aimed);
    let reserve_faces = state.reserve_faces(*selection, aimed);
    let reserve_selected = match selection.0 {
        Some(CardSource::Reserve(space)) => Some(space),
        _ => None,
    };
    let now = state.now();
    let server = asset_server.clone();
    commands.entity(row).with_children(|parent| {
        spawn_reserve(parent, &server, reserve_faces, reserve_selected, now);
        for (index, face) in faces.into_iter().enumerate() {
            match face {
                Some(face) => spawn_card(parent, &server, HandButton::Card(index), face, now),
                None => spawn_empty_slot(parent),
            }
        }
    });
}

pub fn row_width(cards: usize, spaces: usize) -> f32 {
    reserve_width(spaces) + RESERVE_GAP + cards as f32 * (CARD_SIZE.x + CARD_GAP)
}

fn reserve_width(spaces: usize) -> f32 {
    spaces as f32 * (RESERVE_SLOT_SIZE.x + CARD_GAP) - CARD_GAP + 2.0 * RESERVE_PADDING
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RowCorners {
    pub reserve: Vec2,
    pub cards: Vec2,
}

pub fn row_corners(cards: usize, spaces: usize, screen: Vec2) -> RowCorners {
    let width = row_width(cards, spaces);
    let scale = row_scale(width, screen.x);
    let base = screen - Vec2::new(CARDS_RIGHT, BAR_BOTTOM);
    let reserve_height =
        RESERVE_SLOT_SIZE.y + RESERVE_ROW_GAP + RESERVE_LABEL_HEIGHT + RESERVE_PADDING;
    let hand = width - reserve_width(spaces) - RESERVE_GAP - CARD_GAP;
    RowCorners {
        reserve: base - Vec2::new(width, reserve_height) * scale,
        cards: base - Vec2::new(hand, CARD_SIZE.y + RIBBON_RISE) * scale,
    }
}

pub fn row_scale(row: f32, screen: f32) -> f32 {
    ((screen - CARDS_LEFT - CARDS_RIGHT) / row).clamp(0.1, 1.0)
}

fn shrunk_to_the_corner(scale: f32) -> UiTransform {
    let shift = 50.0 * (1.0 - scale);
    UiTransform {
        translation: Val2::percent(shift, shift),
        scale: Vec2::splat(scale),
        ..default()
    }
}

fn fit_row(
    hand: Res<Hand>,
    reserve: Res<Reserve>,
    camera: Single<&Camera, With<MainCamera>>,
    mut row: Single<&mut UiTransform, With<CardRow>>,
) {
    let Some(screen) = camera.logical_viewport_size() else {
        return;
    };
    let width = row_width(hand.slots.len(), reserve.spaces().len());
    row.set_if_neq(shrunk_to_the_corner(row_scale(width, screen.x)));
}

fn track_reveal(
    hand: Res<Hand>,
    reserve: Res<Reserve>,
    time: Res<Time<Real>>,
    mut reveal: ResMut<HandReveal>,
) {
    if !hand.is_changed() {
        return;
    }
    if reserve.is_changed() && !reserve.is_added() {
        reveal.follow(&hand);
    } else {
        reveal.observe(&hand, time.elapsed_secs());
    }
}

fn animate_reveal(
    reveal: Res<HandReveal>,
    time: Res<Time<Real>>,
    mut settling: Local<bool>,
    mut cards: Query<(&RevealedCard, &mut UiTransform, &mut BoxShadow)>,
    mut backs: Query<(&CardBack, &mut Node)>,
    mut beams: Query<(&CardBeam, &mut Beam)>,
) {
    let now = time.elapsed_secs();
    let animating = reveal.animating(now);
    if !animating && !*settling {
        return;
    }
    *settling = animating;
    for (card, mut transform, mut shadow) in &mut cards {
        let pose = reveal.pose(card.index, now);
        transform.set_if_neq(pose_transform(pose, now));
        if card.rarity.is_some() || card.hinted {
            shadow.set_if_neq(glows_shadow(card_glows(
                card.rarity,
                card.hinted,
                pose.glow,
            )));
        }
    }
    for (back, mut node) in &mut backs {
        let display = back_display(reveal.pose(back.0, now));
        if node.display != display {
            node.display = display;
        }
    }
    for (card, mut beam) in &mut beams {
        beam.set_if_neq(Beam::of(reveal.pose(card.0, now), LEGENDARY_PURPLE));
    }
}

fn shake_on_legendary(
    reveal: Res<HandReveal>,
    time: Res<Time<Real>>,
    mut last: Local<f32>,
    mut shake: ResMut<CameraShake>,
) {
    let now = time.elapsed_secs();
    if reveal.bursts_between(*last, now) {
        shake.jolt(LEGENDARY_SHAKE);
    }
    *last = now;
}

#[allow(clippy::too_many_arguments)]
fn show_crowd(
    board: Res<Board>,
    run: RunState,
    loadout: Res<RunLoadout>,
    treasury: Res<Treasury>,
    balance: Res<Balance>,
    embargo: TodaysEmbargo,
    mut plate: Single<&mut Node, With<CrowdPlate>>,
    mut label: Single<&mut Text, With<CrowdLabel>>,
) {
    let changed = board.is_changed()
        || run.changed()
        || loadout.is_changed()
        || treasury.is_changed()
        || embargo.is_changed()
        || balance.is_changed();
    if !changed {
        return;
    }
    let squads = fielded_squads(
        &board,
        run.sources(),
        &loadout,
        treasury.gold,
        &balance,
        embargo.get(),
    );
    let notice = Crowd::of(&squads).notice();
    set_display(&mut plate, notice.is_some());
    set_text(&mut label, notice.unwrap_or_default());
}

#[allow(clippy::too_many_arguments)]
fn refresh_hand_bar(
    phase: Res<State<RunPhase>>,
    balance: Res<Balance>,
    loadout: Res<RunLoadout>,
    effects: Res<RunEffects>,
    hand: Res<Hand>,
    board: Res<Board>,
    decisions: Decisions,
    treasury: Res<Treasury>,
    mut bar: Single<&mut Node, (With<HandBar>, Without<HandButton>)>,
    mut label: Single<&mut Text, With<RerollLabel>>,
    mut buttons: Query<(&HandButton, &mut KitButton, &mut Node)>,
) {
    set_display(&mut bar, *phase.get() == RunPhase::Planning);
    let price = hand.reroll_price(&balance, &loadout, &effects);
    if let Some(price) = price {
        set_text(&mut label, reroll_label(price));
    }
    let pending = decisions.next(&board);
    let blocked = pending.is_some();
    for (action, mut kit, mut node) in &mut buttons {
        match action {
            HandButton::Reroll => {
                set_display(&mut node, price.is_some());
                let affordable = price.is_some_and(|price| treasury.gold >= price);
                set_button_enabled(&mut kit, affordable && !decisions.hold_planning());
            }
            HandButton::Battle => set_button_enabled(&mut kit, !blocked),
            HandButton::Card(_) | HandButton::Reserve(_) => {}
        }
    }
}

fn show_hand_hint(
    board: Res<Board>,
    decisions: Decisions,
    selection: Res<HandSelection>,
    grab: Res<MoveGrab>,
    open: Res<OpenPanel>,
    mut hint: Single<&mut Text, With<HandHint>>,
    mut plate: Single<&mut Visibility, With<HintPlate>>,
) {
    let pending = decisions.next(&board);
    let cancellable = selection.0.is_some() || grab.from.is_some() || open.is_open();
    set_text(&mut hint, hand_hint(pending));
    plate.set_if_neq(match pending.is_some() || cancellable {
        true => Visibility::Inherited,
        false => Visibility::Hidden,
    });
}

#[derive(Component)]
struct HoverSkirt;

fn hover_skirt() -> impl Bundle {
    (
        HoverSkirt,
        Node {
            position_type: PositionType::Absolute,
            left: Val::ZERO,
            right: Val::ZERO,
            top: Val::Percent(100.0),
            height: Val::ZERO,
            ..default()
        },
    )
}

pub fn card_lift(selected: bool, hovered: bool) -> f32 {
    match (selected, hovered) {
        (true, _) => SELECTED_LIFT,
        (false, true) => HOVER_LIFT,
        (false, false) => 0.0,
    }
}

fn lift_cards(
    selection: Res<HandSelection>,
    mut cards: Query<(&HandButton, &Hovered, &Children, &mut Node), Without<HoverSkirt>>,
    mut skirts: Query<&mut Node, With<HoverSkirt>>,
) {
    for (action, hovered, children, mut node) in &mut cards {
        let Some(source) = action.source() else {
            continue;
        };
        let lift = card_lift(selection.0 == Some(source), hovered.get());
        let wanted = Val::Px(-lift);
        if node.top != wanted {
            node.top = wanted;
        }
        for child in children {
            if let Ok(mut skirt) = skirts.get_mut(*child)
                && skirt.height != Val::Px(lift)
            {
                skirt.height = Val::Px(lift);
            }
        }
    }
}

fn selected_card(selection: &HandSelection, hand: &Hand, reserve: &Reserve) -> Option<Card> {
    selection.0.and_then(|source| source.card(hand, reserve))
}

pub fn focused_card(
    selection: &HandSelection,
    buttons: &Query<(&HandButton, &Hovered)>,
    hand: &Hand,
    reserve: &Reserve,
) -> Option<Card> {
    let hovered = buttons
        .iter()
        .find(|(_, hovered)| hovered.get())
        .and_then(|(button, _)| button.source());
    hovered
        .and_then(|source| source.card(hand, reserve))
        .or_else(|| selected_card(selection, hand, reserve))
}

pub fn stale_selection(selection: Option<CardSource>, hand: &Hand) -> bool {
    matches!(selection, Some(CardSource::Hand(slot)) if hand.card(slot).is_none())
}

#[derive(SystemParam)]
struct Cursor<'w, 's> {
    window: Single<'w, 's, &'static Window, With<PrimaryWindow>>,
    camera: Single<'w, 's, (&'static Camera, &'static GlobalTransform), With<MainCamera>>,
    fallback: Res<'w, FallbackCursor>,
}

impl Cursor<'_, '_> {
    fn world(&self) -> Option<Vec2> {
        let (camera, transform) = *self.camera;
        cursor_world(&self.window, camera, transform).or(self.fallback.0)
    }
}

pub fn peeked_card(
    hand: &Hand,
    hovered: Option<usize>,
    reveal: &HandReveal,
    now: f32,
) -> Option<CardId> {
    hovered
        .filter(|index| reveal.pose(*index, now).face_up())
        .and_then(|index| hand.card(index))
        .map(|card| card.id)
}

fn hovered_slot(cards: &Query<(&HandButton, &Hovered)>) -> Option<usize> {
    cards.iter().find_map(|(button, hovered)| match button {
        HandButton::Card(index) if hovered.get() => Some(*index),
        _ => None,
    })
}

#[allow(clippy::too_many_arguments)]
fn highlight_lots(
    selection: Res<HandSelection>,
    pick: Res<PyrePick>,
    hand: Res<Hand>,
    reserve: Res<Reserve>,
    board: Res<Board>,
    cursor: Cursor,
    cards: Query<(&HandButton, &Hovered)>,
    reveal: Res<HandReveal>,
    time: Res<Time<Real>>,
    embargo: TodaysEmbargo,
    mut highlights: ResMut<LotHighlights>,
) {
    let gates_open = gates_refusal(embargo.get()).is_none();
    let selected = selected_card(&selection, &hand, &reserve).filter(|_| gates_open);
    let peeked = peeked_card(&hand, hovered_slot(&cards), &reveal, time.elapsed_secs())
        .filter(|_| gates_open);
    let wanted = match (selected, peeked) {
        (Some(Card { id: card, .. }), _) => {
            let mut valid = valid_lots(card, &board);
            valid.retain(|lot| Some(*lot) != pick.0);
            let hovered = cursor.world().and_then(|pos| lot_at(board.size(), pos));
            LotHighlights {
                area: hovered_area(card, hovered, &valid, &board),
                level_up: level_up_lots(card, &board),
                valid,
                hovered,
                marked: pick.0.into_iter().collect(),
            }
        }
        (None, Some(card)) => LotHighlights {
            level_up: level_up_lots(card, &board),
            ..default()
        },
        (None, None) => LotHighlights::default(),
    };
    if *highlights != wanted {
        *highlights = wanted;
    }
}

fn forget_stale_selection(
    phase: Res<State<RunPhase>>,
    hand: Res<Hand>,
    mut selection: ResMut<HandSelection>,
) {
    let stale = *phase.get() != RunPhase::Planning || stale_selection(selection.0, &hand);
    if stale && selection.0.is_some() {
        selection.0 = None;
    }
}

fn cancel_selection(
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut selection: ResMut<HandSelection>,
) {
    if selection.0.is_none() {
        return;
    }
    if keys.clear_just_pressed(KeyCode::Escape) | mouse.clear_just_pressed(MouseButton::Right) {
        selection.0 = None;
    }
}

#[derive(SystemParam)]
struct Orders<'w> {
    pairs: MessageWriter<'w, BurnPair>,
    plays: MessageWriter<'w, PlayCard>,
    reserved: MessageWriter<'w, PlayReserved>,
    stashes: MessageWriter<'w, StashCard>,
    rerolls: MessageWriter<'w, RerollHand>,
    battles: MessageWriter<'w, StartBattle>,
}

impl Orders<'_> {
    fn play(&mut self, source: CardSource, lot: Option<Lot>) {
        match source {
            CardSource::Hand(slot_in_hand) => {
                self.plays.write(PlayCard { slot_in_hand, lot });
            }
            CardSource::Reserve(space) => {
                self.reserved.write(PlayReserved { space, lot });
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PyreAim {
    Single,
    First(Lot),
    Again,
    Pair([Lot; 2]),
}

fn aim_pyre(card: Card, picked: Option<Lot>, lot: Option<Lot>, board: &Board) -> PyreAim {
    match (picked, lot) {
        (_, Some(_)) if burns(card, board) < 2 => PyreAim::Single,
        (None, Some(lot)) => PyreAim::First(lot),
        (Some(first), Some(lot)) if first != lot => PyreAim::Pair([first, lot]),
        _ => PyreAim::Again,
    }
}

const PYRE_FONT: f32 = 30.0;

#[allow(clippy::too_many_arguments)]
fn show_pyre_refund(
    mut commands: Commands,
    selection: Res<HandSelection>,
    hand: Res<Hand>,
    reserve: Res<Reserve>,
    board: Res<Board>,
    balance: Res<Balance>,
    highlights: Res<LotHighlights>,
    mut pick: ResMut<PyrePick>,
    labels: Query<Entity, With<PyreLabel>>,
    mut shown: Local<Vec<Lot>>,
) {
    let burning =
        selected_card(&selection, &hand, &reserve).is_some_and(|card| card.id == CardId::Pyre);
    if !burning && pick.0.is_some() {
        pick.0 = None;
    }
    let aimed = highlights
        .hovered
        .filter(|lot| burning && highlights.valid.contains(lot));
    let mut wanted: Vec<Lot> = pick.0.into_iter().chain(aimed).collect();
    wanted.dedup();
    if *shown == wanted {
        return;
    }
    for label in &labels {
        commands.entity(label).despawn();
    }
    for lot in &wanted {
        let refund = pyre_refund(&board, *lot, &balance.board.demolition);
        commands.spawn((
            Name::new("PyreRefund"),
            PyreLabel,
            Text2d::new(format!("+{refund} de ouro")),
            TextFont::from_font_size(PYRE_FONT),
            TextColor(CREAM),
            Text2dShadow {
                offset: Vec2::new(2.0, -2.0),
                color: Color::BLACK,
            },
            Transform::from_translation(
                slot_position(board.size(), *lot, LotSlot::Seal)
                    .with_x(lot_center(board.size(), *lot).x),
            ),
        ));
    }
    *shown = wanted;
}

#[allow(clippy::too_many_arguments)]
fn play_on_clicked_lot(
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    over_ui: Res<PointerOverUi>,
    hand: Res<Hand>,
    reserve: Res<Reserve>,
    board: Res<Board>,
    cursor: Cursor,
    mut selection: ResMut<HandSelection>,
    mut pick: ResMut<PyrePick>,
    mut orders: Orders,
) {
    let (Some(source), Some(card)) = (selection.0, selected_card(&selection, &hand, &reserve))
    else {
        return;
    };
    if over_ui.0 || !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    mouse.clear_just_pressed(MouseButton::Left);
    let lot = cursor.world().and_then(|pos| lot_at(board.size(), pos));
    if lot.is_some_and(|lot| lot_refusal(card.id, Some(lot), &board).is_none()) {
        match aim_pyre(card, pick.0, lot, &board) {
            PyreAim::First(first) => {
                pick.0 = Some(first);
                return;
            }
            PyreAim::Again => return,
            PyreAim::Pair(lots) => {
                orders.pairs.write(BurnPair { source, lots });
            }
            PyreAim::Single => orders.play(source, lot),
        }
    }
    selection.0 = None;
}

fn press_hand_button(
    activate: On<Activate>,
    buttons: Query<&HandButton>,
    pause: Res<State<PauseState>>,
    state: HandState,
    mut selection: ResMut<HandSelection>,
    mut play_choice: ResMut<PlayChoice>,
    mut orders: Orders,
) {
    let Ok(button) = buttons.get(activate.event().entity) else {
        return;
    };
    if *pause.get() == PauseState::Paused {
        return;
    }
    match *button {
        HandButton::Card(index) => {
            if state.hand.card(index).is_some() && state.face_up(index) {
                press_card(
                    CardSource::Hand(index),
                    &state,
                    &mut selection,
                    &mut play_choice,
                    &mut orders,
                );
            }
        }
        HandButton::Reserve(space) => {
            press_card(
                CardSource::Reserve(space),
                &state,
                &mut selection,
                &mut play_choice,
                &mut orders,
            );
        }
        HandButton::Reroll => {
            selection.0 = None;
            orders.rerolls.write(RerollHand);
        }
        HandButton::Battle => {
            selection.0 = None;
            orders.battles.write(StartBattle);
        }
    }
}

fn press_reroll_key(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    choice: Res<PlayChoice>,
    buttons: Query<(Entity, &HandButton, &KitButton, &Node)>,
) {
    if !keys.just_pressed(REROLL_KEY) || choice.0.is_some() {
        return;
    }
    let ready = buttons.iter().find(|(_, button, look, node)| {
        matches!(button, HandButton::Reroll) && look.enabled && node.display != Display::None
    });
    if let Some((entity, ..)) = ready {
        commands.trigger(Activate { entity });
    }
}

fn press_card(
    source: CardSource,
    state: &HandState,
    selection: &mut HandSelection,
    choice: &mut PlayChoice,
    orders: &mut Orders,
) {
    let click = card_click(source, state.clicked(source), selection.0);
    selection.0 = None;
    match click {
        CardClick::Select => selection.0 = Some(source),
        CardClick::Deselect => {}
        CardClick::Stash {
            slot_in_hand,
            space,
        } => {
            orders.stashes.write(StashCard {
                slot_in_hand,
                space,
            });
        }
        CardClick::Play => {
            let opens_choice = state.card(source).is_some_and(|card| {
                matches!(card.id, CardId::RoyalCopy | CardId::RoyalDesign)
                    || needs_discard(card.id, &state.cards.collection, &state.balance.cards)
            });
            if opens_choice {
                choice.0 = Some(ChoiceMatter::Play(source));
            } else {
                orders.play(source, None);
            }
        }
    }
}

const DEMO_FRAME: u32 = 30;
const DEMO_HAND: [CardId; 3] = [CardId::Archery, CardId::Barracks, CardId::WarCry];
const DEMO_GOLD: u32 = 120;
const DEMO_ARCHERY_LOT: Lot = Lot::new(2, 0);

fn run_hand_demo(
    mut frame: Local<u32>,
    mut board: ResMut<Board>,
    mut hand: ResMut<Hand>,
    mut treasury: ResMut<Treasury>,
    mut selection: ResMut<HandSelection>,
    mut fallback: ResMut<FallbackCursor>,
    mut reveal: ResMut<HandReveal>,
) {
    *frame += 1;
    if *frame != DEMO_FRAME {
        return;
    }
    board.place(
        DEMO_ARCHERY_LOT,
        crate::board::Construction::at_level(crate::board::ConstructionKind::Archery, 2),
    );
    *hand = Hand::dealt(DEMO_HAND.to_vec());
    *reveal = HandReveal::settled(&hand);
    treasury.gold = DEMO_GOLD;
    selection.0 = Some(CardSource::Hand(0));
    fallback.0 = Some(crate::board::lot_center(board.size(), Lot::new(0, 2)));
}

const REVEAL_DEMO_HAND: [CardId; 3] = [CardId::Barracks, CardId::Graveyard, CardId::Tower];
const REVEAL_DEMO_ELAPSED: f32 = 1.1;

fn run_reveal_demo(
    mut frame: Local<u32>,
    time: Res<Time<Real>>,
    mut hand: ResMut<Hand>,
    mut treasury: ResMut<Treasury>,
    mut reveal: ResMut<HandReveal>,
) {
    *frame += 1;
    if *frame < DEMO_FRAME {
        return;
    }
    if *frame == DEMO_FRAME {
        *hand = Hand::dealt(REVEAL_DEMO_HAND.to_vec());
        treasury.gold = DEMO_GOLD;
    }
    *reveal = HandReveal::opened(&hand, time.elapsed_secs() - REVEAL_DEMO_ELAPSED);
}

const LEGENDARY_DEMO_HAND: [CardId; 4] = [
    CardId::Barracks,
    CardId::Forge,
    CardId::Graveyard,
    CardId::MartyrLegion,
];
const LEGENDARY_DEMO_GOLD: u32 = 140;
const LEGENDARY_DEMO_AFTER_BURST: f32 = 0.3;

fn run_legendary_demo(
    mut frame: Local<u32>,
    time: Res<Time<Real>>,
    mut board: ResMut<Board>,
    mut decrees: ResMut<Decrees>,
    mut hand: ResMut<Hand>,
    mut treasury: ResMut<Treasury>,
    mut reveal: ResMut<HandReveal>,
) {
    *frame += 1;
    if *frame < DEMO_FRAME {
        return;
    }
    if *frame == DEMO_FRAME {
        board.place_upgrade(
            Lot::new(0, 0),
            crate::board::influence::UpgradeKind::Graveyard,
        );
        decrees.enact(Decree::ExplosiveDeath);
        *hand = Hand::dealt(LEGENDARY_DEMO_HAND.to_vec());
        treasury.gold = LEGENDARY_DEMO_GOLD;
    }
    let flourishes = hand_flourishes(&hand);
    let elapsed = burst_at(&flourishes, LEGENDARY_DEMO_HAND.len() - 1) + LEGENDARY_DEMO_AFTER_BURST;
    *reveal = HandReveal::opened(&hand, time.elapsed_secs() - elapsed);
}

const FUSION_HINT_DEMO_HAND: [CardId; 3] =
    [CardId::ExplosiveDeath, CardId::Lighthouse, CardId::WarCry];

fn run_fusion_hint_demo(
    mut frame: Local<u32>,
    mut board: ResMut<Board>,
    mut profile: ResMut<Profile>,
    mut hand: ResMut<Hand>,
    mut treasury: ResMut<Treasury>,
    mut reveal: ResMut<HandReveal>,
) {
    *frame += 1;
    if *frame != DEMO_FRAME {
        return;
    }
    board.place_upgrade(
        Lot::new(0, 0),
        crate::board::influence::UpgradeKind::Graveyard,
    );
    board.place_upgrade(Lot::new(2, 0), crate::board::influence::UpgradeKind::Banner);
    profile.discover(Fusion::EternalRain);
    *hand = Hand::dealt(FUSION_HINT_DEMO_HAND.to_vec());
    *reveal = HandReveal::settled(&hand);
    treasury.gold = DEMO_GOLD;
}

const RESERVE_DEMO_HAND: [CardId; 3] = [CardId::Archery, CardId::Tower, CardId::GoldChest];
const RESERVE_DEMO_CARD: CardId = CardId::Forge;

fn run_reserve_demo(
    mut frame: Local<u32>,
    mut hand: ResMut<Hand>,
    mut reserve: ResMut<Reserve>,
    mut treasury: ResMut<Treasury>,
    mut selection: ResMut<HandSelection>,
    mut reveal: ResMut<HandReveal>,
) {
    *frame += 1;
    if *frame != DEMO_FRAME {
        return;
    }
    *hand = Hand::dealt(RESERVE_DEMO_HAND.to_vec());
    *reveal = HandReveal::settled(&hand);
    *reserve = Reserve::holding(&[Some(RESERVE_DEMO_CARD)]);
    treasury.gold = DEMO_GOLD;
    selection.0 = Some(CardSource::Hand(1));
}

const FULL_HAND_DEMO: [CardId; 6] = [
    CardId::Archery,
    CardId::Tower,
    CardId::Monastery,
    CardId::WarCry,
    CardId::Banner,
    CardId::MartyrLegion,
];
const FULL_RESERVE_DEMO: [Option<CardId>; 2] = [Some(CardId::Forge), Some(CardId::Explosion)];

fn run_full_hand_demo(
    mut frame: Local<u32>,
    balance: Res<Balance>,
    loadout: Res<RunLoadout>,
    mut hand: ResMut<Hand>,
    mut reserve: ResMut<Reserve>,
    mut treasury: ResMut<Treasury>,
    mut reveal: ResMut<HandReveal>,
) {
    *frame += 1;
    if *frame != DEMO_FRAME {
        return;
    }
    let mut cards = vec![CardId::Forge; omen_cards(&loadout, &balance)];
    cards.extend(FULL_HAND_DEMO);
    *hand = Hand::dealt(cards);
    *reveal = HandReveal::settled(&hand);
    *reserve = Reserve::holding(&FULL_RESERVE_DEMO);
    treasury.gold = DEMO_GOLD;
}

const SEALS_HAND: [Card; 6] = [
    Card::sealed(CardId::Archery, Seal::Golden),
    Card::sealed(CardId::Tower, Seal::Twin),
    Card::sealed(CardId::Monastery, Seal::Rooted),
    Card::sealed(CardId::Banner, Seal::Leased),
    Card::sealed(CardId::ExplosiveDeath, Seal::Ephemeral),
    Card {
        id: CardId::MartyrLegion,
        seal: None,
    },
];
const SEALS_RESERVE: [Option<Card>; 2] = [
    Some(Card::sealed(CardId::Expand, Seal::Twin)),
    Some(Card::sealed(CardId::ArrowRain, Seal::Golden)),
];

fn run_seals_demo(
    mut frame: Local<u32>,
    mut hand: ResMut<Hand>,
    mut reserve: ResMut<Reserve>,
    mut treasury: ResMut<Treasury>,
    mut reveal: ResMut<HandReveal>,
    mut board: ResMut<Board>,
) {
    *frame += 1;
    if *frame != DEMO_FRAME {
        return;
    }
    let sealed = [
        (Lot::new(0, 0), ConstructionKind::Archery, Seal::Golden),
        (Lot::new(2, 0), ConstructionKind::Tower, Seal::Rooted),
    ];
    for (lot, kind, seal) in sealed {
        board.place(lot, Construction::new(kind));
        board.grant_seal(lot, Some(seal));
    }
    *hand = Hand::dealt(SEALS_HAND.to_vec());
    *reveal = HandReveal::settled(&hand);
    *reserve = Reserve::holding(&SEALS_RESERVE);
    treasury.gold = DEMO_GOLD;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_twin_pyre_asks_for_two_different_lots() {
        let twin = Card::sealed(CardId::Pyre, Seal::Twin);
        let [first, second] = [Lot::new(0, 0), Lot::new(1, 0)];
        let mut board = Board::default();
        board.place(first, Construction::new(ConstructionKind::Tower));
        assert_eq!(aim_pyre(twin, None, Some(first), &board), PyreAim::Single);
        board.place(second, Construction::new(ConstructionKind::Tower));
        let aim = |card, picked, lot| aim_pyre(card, picked, Some(lot), &board);
        assert_eq!(aim(twin, None, first), PyreAim::First(first));
        assert_eq!(aim(twin, Some(first), first), PyreAim::Again);
        assert_eq!(
            aim(twin, Some(first), second),
            PyreAim::Pair([first, second])
        );
        assert_eq!(aim(CardId::Pyre.into(), None, first), PyreAim::Single);
    }

    #[test]
    fn a_card_aimed_at_a_ruin_tells_its_entry_level() {
        let mut board = Board::default();
        let lot = Lot::new(0, 0);
        board.ruin(lot);
        let decrees = Decrees::with(&[Decree::Foundations]);
        let note = |card: Card, aimed| entry_note(card, aimed, &board, &decrees);
        let archery = Card::from(CardId::Archery);
        assert_eq!(
            note(archery, Some(lot)).as_deref(),
            Some("Entra no nível 2")
        );
        assert_eq!(note(archery, None), None);
        assert_eq!(note(CardId::Forge.into(), Some(lot)), None);
        let rooted = Card::sealed(CardId::Archery, Seal::Rooted);
        assert_eq!(note(rooted, None).as_deref(), Some("Entra no nível 2"));
        assert_eq!(note(rooted, Some(lot)).as_deref(), Some("Entra no nível 3"));
    }

    #[test]
    fn a_seal_that_does_not_pass_says_why_on_the_card() {
        let balance = SealBalance::default();
        let note = |landing| {
            seal_note(
                Card::sealed(CardId::Archery, Seal::Ephemeral),
                landing,
                &balance,
            )
            .map(|note| note.rule)
        };
        assert_eq!(
            note(Landing::Fresh).as_deref(),
            Some("Some após 3 Batalhas")
        );
        assert_eq!(
            note(Landing::Over(None)).as_deref(),
            Some("Não passa: preço normal")
        );
        assert_eq!(
            note(Landing::Over(Some(Seal::Golden))).as_deref(),
            Some("Já tem Selo: preço normal")
        );
        assert_eq!(
            seal_note(CardId::Archery.into(), Landing::Fresh, &balance),
            None
        );
    }
    use crate::cards::catalog;
    use std::path::Path;

    #[test]
    fn the_row_shrinks_only_when_it_would_cover_the_buttons() {
        assert_eq!(row_scale(row_width(3, 1), 1280.0), 1.0);
        assert_eq!(row_scale(row_width(3, 2), 1280.0), 1.0);
        let full = row_width(6, 2);
        let scale = row_scale(full, 1280.0);
        assert!(scale > 0.7 && scale < 1.0, "{scale}");
        assert!(CARDS_RIGHT + full * scale + BUTTONS_LEFT + BUTTON_SIZE.x < 1280.0);
        assert_eq!(row_scale(full, 1920.0), 1.0);
        let fullest = row_width(7, 2);
        let scale = row_scale(fullest, 1280.0);
        assert!(scale > 0.6 && scale < 1.0, "{scale}");
        assert!(CARDS_RIGHT + fullest * scale + BUTTONS_LEFT + BUTTON_SIZE.x < 1280.0);
    }

    #[test]
    fn the_corners_tell_where_the_reserve_and_the_hand_begin() {
        let screen = Vec2::new(1280.0, 720.0);
        let corners = row_corners(3, 1, screen);
        assert_eq!(corners.cards, Vec2::new(752.0, 472.0));
        assert!(corners.reserve.x > 600.0 && corners.reserve.x < corners.cards.x);
        assert!(corners.reserve.y > corners.cards.y);
        let fullest = row_corners(7, 2, screen);
        assert!(fullest.reserve.x >= CARDS_LEFT - 1.0);
        assert!(fullest.cards.y > corners.cards.y);
    }

    #[test]
    fn the_reroll_key_only_works_when_the_button_would() {
        #[derive(Resource, Default)]
        struct Pressed(u32);
        let rerolls = |enabled, display, choice| {
            let mut app = App::new();
            let mut keys = ButtonInput::<KeyCode>::default();
            keys.press(REROLL_KEY);
            app.insert_resource(keys)
                .insert_resource(PlayChoice(choice))
                .init_resource::<Pressed>()
                .add_observer(|_: On<Activate>, mut pressed: ResMut<Pressed>| pressed.0 += 1)
                .add_systems(Update, press_reroll_key);
            app.world_mut().spawn((
                HandButton::Reroll,
                KitButton {
                    tone: Tone::Blue,
                    enabled,
                },
                Node {
                    display,
                    ..default()
                },
            ));
            app.update();
            app.world().resource::<Pressed>().0
        };
        assert_eq!(rerolls(true, Display::Flex, None), 1);
        assert_eq!(rerolls(false, Display::Flex, None), 0);
        assert_eq!(rerolls(true, Display::None, None), 0);
        assert_eq!(rerolls(true, Display::Flex, Some(ChoiceMatter::Seal)), 0);
    }

    #[test]
    fn a_lifted_card_keeps_its_resting_footprint_under_the_pointer() {
        let mut app = App::new();
        app.init_resource::<HandSelection>()
            .add_systems(Update, lift_cards);
        let card = app
            .world_mut()
            .spawn((HandButton::Card(0), Hovered(true), Node::default()))
            .id();
        let skirt = app.world_mut().spawn((hover_skirt(), ChildOf(card))).id();
        let layout = |app: &App| {
            let node = |entity| app.world().get::<Node>(entity).unwrap();
            (node(card).top, node(skirt).height)
        };
        app.update();
        assert_eq!(layout(&app), (Val::Px(-HOVER_LIFT), Val::Px(HOVER_LIFT)));
        app.insert_resource(HandSelection(Some(CardSource::Hand(0))));
        app.update();
        assert_eq!(
            layout(&app),
            (Val::Px(-SELECTED_LIFT), Val::Px(SELECTED_LIFT))
        );
        app.insert_resource(HandSelection(None));
        app.world_mut().entity_mut(card).insert(Hovered(false));
        app.update();
        assert_eq!(layout(&app), (Val::Px(0.0), Val::Px(0.0)));
    }

    #[test]
    fn hovering_a_face_down_card_peeks_at_nothing() {
        let hand = Hand::dealt(vec![CardId::Tower, CardId::Barracks, CardId::Forge]);
        let reveal = HandReveal::opened(&hand, 10.0);
        let midway = 10.0 + crate::ui::hand_reveal::FIRST_FLIP_AT + 0.5;
        assert_eq!(
            peeked_card(&hand, Some(0), &reveal, midway),
            Some(CardId::Tower)
        );
        assert_eq!(peeked_card(&hand, Some(2), &reveal, midway), None);
        assert_eq!(peeked_card(&hand, None, &reveal, midway), None);
    }

    #[test]
    fn every_card_has_art_from_the_pack() {
        for def in catalog() {
            let art = card_art(def.id);
            let path = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("assets")
                .join(art.path);
            assert!(path.exists(), "{:?} art missing: {}", def.id, art.path);
            if let Some([x0, y0, x1, y1]) = art.frame {
                assert!(x1 > x0 && y1 > y0, "{:?} has an empty frame", def.id);
            }
        }
    }

    #[test]
    fn each_card_type_has_its_own_ribbon() {
        let tints: Vec<Tint> = CardType::ALL.iter().map(|t| type_tint(*t)).collect();
        for (i, a) in tints.iter().enumerate() {
            for b in &tints[i + 1..] {
                assert_ne!(a, b);
            }
        }
    }

    #[test]
    fn only_uncommon_and_rare_cards_glow() {
        assert!(rarity_glow(Rarity::Common).is_none());
        assert!(rarity_glow(Rarity::Uncommon).is_some());
        assert!(rarity_glow(Rarity::Rare).is_some());
        let (purple, _) = rarity_glow(Rarity::Legendary).unwrap();
        assert_eq!(purple.with_alpha(1.0), LEGENDARY_PURPLE);
    }

    #[test]
    fn the_fusion_glow_is_a_faint_purple_that_waits_for_the_card_to_turn() {
        assert_eq!(hint_glow(0.0), None);
        let (color, blur) = hint_glow(1.0).unwrap();
        assert_eq!(color.with_alpha(1.0), LEGENDARY_PURPLE);
        let (legendary, legendary_blur) = rarity_glow(Rarity::Legendary).unwrap();
        assert!(color.alpha() < legendary.alpha());
        assert!(blur < legendary_blur);
    }

    #[test]
    fn a_hinted_card_keeps_its_rarity_glow_and_adds_the_purple() {
        let rare = card_glows(Some(Rarity::Rare), true, 1.0);
        assert_eq!(rare.len(), 2);
        assert!(rare.contains(&rarity_glow(Rarity::Rare).unwrap()));
        assert_eq!(card_glows(None, true, 1.0), vec![hint_glow(1.0).unwrap()]);
        assert!(card_glows(Some(Rarity::Common), false, 1.0).is_empty());
        assert!(card_glows(Some(Rarity::Rare), true, 0.0).is_empty());
    }

    #[test]
    fn only_a_discovered_fusion_writes_its_legendary_on_the_card() {
        let legion = Some(FusionHint::CombinesWith(Fusion::MartyrLegion));
        assert_eq!(
            fusion_note(legion).as_deref(),
            Some("Combina com Legião dos Mártires")
        );
        assert_eq!(fusion_note(Some(FusionHint::Glow)), None);
        assert_eq!(fusion_note(None), None);
    }

    #[test]
    fn the_reveal_glow_hides_settles_and_swells_the_rarity_glow() {
        assert_eq!(lit_glow(Rarity::Rare, 0.0), None);
        assert_eq!(lit_glow(Rarity::Rare, 1.0), rarity_glow(Rarity::Rare));
        assert_eq!(lit_glow(Rarity::Common, 2.0), None);
        let (_, settled_blur) = rarity_glow(Rarity::Rare).unwrap();
        let (color, swollen_blur) = lit_glow(Rarity::Rare, 2.0).unwrap();
        assert_eq!(swollen_blur, settled_blur * 2.0);
        assert!(color.alpha() >= rarity_glow(Rarity::Rare).unwrap().0.alpha());
        assert!(color.alpha() <= 1.0);
    }

    #[test]
    fn building_cards_note_the_level_they_would_reach() {
        let mut board = Board::starting();
        assert_eq!(level_up_note(CardId::Tower, &board), None);
        assert!(level_up_lots(CardId::Tower, &board).is_empty());
        let tower = crate::board::Construction::at_level(crate::board::ConstructionKind::Tower, 2);
        board.place(Lot::new(0, 0), tower);
        assert_eq!(
            level_up_note(CardId::Tower, &board).as_deref(),
            Some("Sobe para nível 3")
        );
        assert_eq!(level_up_lots(CardId::Tower, &board), vec![Lot::new(0, 0)]);
        assert_eq!(level_up_note(CardId::ArrowRain, &board), None);
        let maxed = crate::board::Construction::at_level(crate::board::ConstructionKind::Tower, 3);
        board.place(Lot::new(0, 0), maxed);
        assert_eq!(level_up_note(CardId::Tower, &board), None);
    }

    #[test]
    fn the_card_of_the_gale_tells_the_truth_about_the_boss_after_the_purchase() {
        let balance = Balance::default();
        let gale = Card::from(CardId::Gale);
        let twin = Card::sealed(CardId::Gale, Seal::Twin);
        for (held, card, spares) in [
            (0, gale, true),
            (18, gale, true),
            (19, gale, false),
            (20, gale, false),
            (8, twin, true),
            (9, twin, false),
        ] {
            let mut collection = CardCollection::default();
            for _ in 0..held {
                collection.take_power(CardId::Gale, 4);
            }
            let text = face_text(card, &collection, &balance);
            assert_eq!(text.ends_with("menos o Chefe"), spares, "{held}: {text}");
        }
    }

    #[test]
    fn a_power_already_held_tells_its_copies_and_a_new_one_says_nothing() {
        let mut collection = CardCollection::default();
        for _ in 0..7 {
            collection.take_power(CardId::ArrowRain, 4);
        }
        let note = |card: CardId| power_note(card.into(), &collection);
        assert_eq!(note(CardId::ArrowRain).unwrap().gain, "+20% de força");
        assert_eq!(note(CardId::WarCry), None);
        assert_eq!(note(CardId::Tower), None);
    }

    #[test]
    fn hint_asks_for_the_pending_choice_when_battle_is_blocked() {
        assert_eq!(hand_hint(None), CANCEL_HINT);
        assert_eq!(
            hand_hint(Some(PendingDecision::Trait)),
            "Escolha o Traço: nada mais pode ser feito antes da resposta"
        );
        assert_eq!(
            hand_hint(Some(PendingDecision::Decree)),
            "Escolha o Decreto: nada mais pode ser feito antes da resposta"
        );
        assert_eq!(
            hand_hint(Some(PendingDecision::Refinement)),
            "Escolha o Aprimoramento: só o \"Batalhar\" espera a resposta"
        );
        assert_eq!(
            hand_hint(Some(PendingDecision::Specialization)),
            "Escolha a Especialização: só o \"Batalhar\" espera a resposta"
        );
        assert_eq!(
            hand_hint(Some(PendingDecision::Doctrine)),
            "Escolha a Doutrina: só o \"Batalhar\" espera a resposta"
        );
    }

    #[test]
    fn reroll_label_shows_the_price() {
        assert_eq!(reroll_label(20), "Trocar Mão (20)");
    }

    const TOWER: Option<Clicked> = Some(Clicked {
        needs_lot: true,
        playable: true,
    });
    const CHEST: Option<Clicked> = Some(Clicked {
        needs_lot: false,
        playable: true,
    });
    const UNPAID: Option<Clicked> = Some(Clicked {
        needs_lot: false,
        playable: false,
    });

    #[test]
    fn only_a_hand_slot_that_lost_its_card_makes_the_selection_stale() {
        let hand = Hand {
            slots: vec![Some(CardId::Tower.into()), None],
            ..default()
        };
        assert!(!stale_selection(Some(CardSource::Hand(0)), &hand));
        assert!(stale_selection(Some(CardSource::Hand(1)), &hand));
        assert!(stale_selection(Some(CardSource::Hand(4)), &hand));
        assert!(!stale_selection(Some(CardSource::Reserve(0)), &hand));
        assert!(!stale_selection(None, &hand));
    }

    #[test]
    fn clicking_a_hand_card_selects_buildings_and_plays_the_rest() {
        let slot = CardSource::Hand(1);
        assert_eq!(card_click(slot, TOWER, None), CardClick::Select);
        assert_eq!(card_click(slot, TOWER, Some(slot)), CardClick::Deselect);
        let other = Some(CardSource::Hand(0));
        assert_eq!(card_click(slot, TOWER, other), CardClick::Select);
        assert_eq!(card_click(slot, CHEST, None), CardClick::Play);
        assert_eq!(card_click(slot, CHEST, other), CardClick::Play);
    }

    #[test]
    fn a_card_that_cannot_be_played_is_still_selected_so_it_can_be_stashed() {
        let slot = CardSource::Hand(0);
        assert_eq!(card_click(slot, UNPAID, None), CardClick::Select);
        assert_eq!(card_click(slot, UNPAID, Some(slot)), CardClick::Deselect);
    }

    #[test]
    fn clicking_the_reserve_with_a_hand_card_selected_stashes_it() {
        let selected = Some(CardSource::Hand(2));
        for held in [None, TOWER, CHEST, UNPAID] {
            assert_eq!(
                card_click(CardSource::Reserve(1), held, selected),
                CardClick::Stash {
                    slot_in_hand: 2,
                    space: 1
                }
            );
        }
    }

    #[test]
    fn clicking_a_hand_card_with_the_reserve_selected_stashes_it() {
        let reserve = Some(CardSource::Reserve(1));
        for clicked in [TOWER, CHEST, UNPAID] {
            assert_eq!(
                card_click(CardSource::Hand(1), clicked, reserve),
                CardClick::Stash {
                    slot_in_hand: 1,
                    space: 1
                }
            );
        }
    }

    #[test]
    fn clicking_the_reserve_selects_it_and_a_second_click_plays_or_lets_go() {
        let reserve = CardSource::Reserve(0);
        for held in [None, TOWER, CHEST, UNPAID] {
            assert_eq!(card_click(reserve, held, None), CardClick::Select);
        }
        assert_eq!(card_click(reserve, CHEST, Some(reserve)), CardClick::Play);
        let other = Some(CardSource::Reserve(1));
        assert_eq!(card_click(reserve, CHEST, other), CardClick::Select);
        for held in [None, TOWER, UNPAID] {
            assert_eq!(
                card_click(reserve, held, Some(reserve)),
                CardClick::Deselect
            );
        }
    }

    #[test]
    fn only_free_lots_are_valid_for_a_building() {
        let board = Board::starting();
        let lots = valid_lots(CardId::Tower, &board);
        assert_eq!(lots.len(), 8);
        assert!(!lots.contains(&board.center()));
    }

    #[test]
    fn hovering_a_lot_with_the_mirror_shows_the_area_the_copy_would_take_there() {
        let mut board = Board::new(UVec2::new(5, 5));
        board.place_upgrade(Lot::new(0, 2), UpgradeKind::Wall);
        board.place_upgrade(Lot::new(1, 2), UpgradeKind::Mirror);
        let valid = valid_lots(CardId::Mirror, &board);
        let mut column = hovered_area(CardId::Mirror, Some(Lot::new(2, 2)), &valid, &board);
        column.sort();
        assert_eq!(
            column,
            vec![
                Lot::new(2, 0),
                Lot::new(2, 1),
                Lot::new(2, 3),
                Lot::new(2, 4)
            ]
        );
        assert!(hovered_area(CardId::Mirror, Some(Lot::new(4, 2)), &valid, &board).is_empty());
        assert!(hovered_area(CardId::Mirror, Some(Lot::new(0, 0)), &valid, &board).is_empty());
        assert!(hovered_area(CardId::Mirror, Some(Lot::new(1, 2)), &valid, &board).is_empty());
    }

    #[test]
    fn hovering_a_valid_lot_with_an_upgrade_shows_its_area() {
        let board = Board::starting();
        let valid = valid_lots(CardId::Forge, &board);
        assert_eq!(valid.len(), 8);
        let edge = Some(Lot::new(1, 0));
        let mut area = hovered_area(CardId::Forge, edge, &valid, &board);
        area.sort();
        assert_eq!(area, vec![Lot::new(0, 0), Lot::new(1, 1), Lot::new(2, 0)]);
        assert!(hovered_area(CardId::Forge, Some(board.center()), &valid, &board).is_empty());
        assert!(hovered_area(CardId::Tower, edge, &valid, &board).is_empty());
        assert!(hovered_area(CardId::Forge, None, &valid, &board).is_empty());
    }

    #[test]
    fn hovering_with_a_house_shows_its_cross_or_the_ring_it_already_has() {
        use crate::board::refinements::{Refinement, RefinementSlot};
        use crate::board::{Construction, ConstructionKind};
        let mut board = Board::starting();
        let corner = Lot::new(0, 0);
        board.place(
            corner,
            Construction {
                refinement: RefinementSlot::Chosen(Refinement::RingArea),
                ..Construction::at_level(ConstructionKind::House, 2)
            },
        );
        let valid = valid_lots(CardId::House, &board);
        let mut ring = hovered_area(CardId::House, Some(corner), &valid, &board);
        ring.sort();
        assert_eq!(ring, vec![Lot::new(0, 1), Lot::new(1, 0), Lot::new(1, 1)]);
        let mut cross = hovered_area(CardId::House, Some(Lot::new(2, 2)), &valid, &board);
        cross.sort();
        assert_eq!(cross, vec![Lot::new(1, 2), Lot::new(2, 1)]);
    }
}
