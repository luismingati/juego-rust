use bevy::ecs::system::SystemParam;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button};
use bevy::window::PrimaryWindow;

use crate::board::influence::{AreaShape, UpgradeKind, area_lots};
use crate::board::levels::can_level_up;
use crate::board::refinements::{PendingDecision, house_shape, pending_decision};
use crate::board::view::{ChooseLotHighlights, LotHighlights, construction_image_path};
use crate::board::{Board, ConstructionKind, Lot, lot_at};
use crate::buildings::Building;
use crate::cards::decree_choice::DecreeChoice;
use crate::cards::decrees::{Decree, Decrees};
use crate::cards::effects::PlayerCards;
use crate::cards::fusions::{
    Fusion, FusionHint, FusionRecord, Ingredient, fusion_hint, fusion_progress,
};
use crate::cards::hand::{Hand, PlayCard, RerollHand, castle_wounded};
use crate::cards::{
    CardId, CardType, Kingdom, Rarity, Refusal, card_def, card_price, lot_refusal, needs_discard,
    validate_play,
};
use crate::core::balance::Balance;
use crate::economy::Treasury;
use crate::meta::loadout::RunLoadout;
use crate::meta::profile::Profile;
use crate::rounds::{PauseState, RunPhase, StartBattle};
use crate::ui::decrees_view::decree_art;
use crate::ui::hand_reveal::{
    CardPose, HandReveal, back_display, burst_at, hand_flourishes, pose_transform,
};
use crate::ui::kit::{
    CREAM, INK, Icon, KitButton, MUTED_CREAM, Skin, Tint, Tone, WARNING_CREAM, bold_text,
    centered_text, hint_plate, icon, kit_button, set_button_enabled, set_display, set_text,
    skin_image, text,
};
use crate::ui::pointer::{
    BlocksWorldPointer, FallbackCursor, PauseInput, PointerOverUi, WorldInput, cursor_world,
};
use crate::ui::power_discard_view::DiscardChoice;
use crate::units::combat::Health;
use crate::world::camera::MainCamera;
use crate::world::camera_shake::CameraShake;

pub struct HandViewPlugin;

impl Plugin for HandViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<HandSelection>()
            .init_resource::<HandReveal>()
            .add_observer(press_hand_button)
            .add_systems(Startup, spawn_hand_bar)
            .add_systems(
                Update,
                (cancel_selection, play_on_clicked_lot)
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
                    lift_cards,
                    highlight_lots.in_set(ChooseLotHighlights),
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
    }
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HandSelection(pub Option<usize>);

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
const GOLD: CardArt =
    CardArt::image("tiny_swords/Terrain/Resources/Gold/Gold Resource/Gold_Resource.png");
const CASTLE: CardArt = CardArt::image("tiny_swords/Buildings/Blue Buildings/Castle.png");
const LAND: CardArt = CardArt::frame(
    "tiny_swords/Terrain/Tileset/Tilemap_color1.png",
    [0.0, 0.0, 192.0, 192.0],
);

pub fn card_art(card: CardId) -> CardArt {
    if let Some(fusion) = Fusion::of_card(card) {
        return card_art(fusion.recipe().transformed.card());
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
    Refuse,
}

pub fn card_click(needs_lot: bool, already_selected: bool, playable: bool) -> CardClick {
    match (playable, needs_lot, already_selected) {
        (false, _, _) => CardClick::Refuse,
        (true, true, true) => CardClick::Deselect,
        (true, true, false) => CardClick::Select,
        (true, false, _) => CardClick::Play,
    }
}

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

pub fn level_up_note(card: CardId, board: &Board) -> Option<String> {
    let kind = card.building()?;
    board
        .constructions()
        .filter(|(_, construction)| can_level_up(Some(*construction), kind))
        .map(|(_, construction)| construction.level + 1)
        .max()
        .map(|level| format!("Sobe para nível {level}"))
}

pub const CANCEL_HINT: &str = "Clique direito ou Esc cancela";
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
        _ => shaped.map(UpgradeKind::shape),
    };
    match hovered.and_then(|lot| Some((lot, shape(lot)?))) {
        Some((lot, shape)) if valid.contains(&lot) => area_lots(shape, lot, board.size()),
        _ => Vec::new(),
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
enum HandButton {
    Card(usize),
    Reroll,
    Battle,
}

#[derive(Component)]
struct HandBar;

#[derive(Component)]
struct CardRow;

#[derive(Component)]
struct RerollLabel;

#[derive(Component)]
struct HandHint;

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
const HOVER_LIFT: f32 = 10.0;
const SELECTED_LIFT: f32 = 26.0;
const BAR_BOTTOM: f32 = 12.0;
const BUTTONS_LEFT: f32 = 12.0;
const BUTTONS_BOTTOM: f32 = 24.0;
const BUTTON_SIZE: Vec2 = Vec2::new(176.0, 50.0);
const SELECTED_BORDER: Color = Color::srgb(1.0, 0.86, 0.35);
const DISABLED_TINT: Color = Color::srgba(0.55, 0.55, 0.55, 1.0);
const EMPTY_SLOT_COLOR: Color = Color::srgba(0.98, 0.93, 0.82, 0.12);
const HINT_SIZE: f32 = 13.0;
const LEVEL_UP_COLOR: Color = Color::srgb(0.55, 0.88, 1.0);
const FUSION_NOTE_COLOR: Color = Color::srgb(0.84, 0.66, 1.0);
pub const LEGENDARY_PURPLE: Color = Color::srgb(0.68, 0.36, 0.9);
const HINT_ALPHA: f32 = 0.8;
const HINT_BLUR: f32 = 20.0;
const BEAM_ALPHA: f32 = 0.6;
const BEAM_BLUR: f32 = 40.0;
const BEAM_INSET: f32 = 34.0;
const BEAM_RISE: f32 = 520.0;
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
                .spawn(hint_plate(&asset_server))
                .with_child((HandHint, text(CANCEL_HINT, HINT_SIZE, INK)));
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
            height: Val::Px(ART_HEIGHT),
            max_width: Val::Px(CARD_SIZE.x - 40.0),
            ..default()
        },
    )
}

struct CardFace {
    card: CardId,
    level_up: Option<String>,
    price: u32,
    refusal: Option<Refusal>,
    selected: bool,
    pose: CardPose,
    hint: Option<FusionHint>,
}

fn glows_shadow(glows: Vec<(Color, f32)>) -> BoxShadow {
    BoxShadow(
        glows
            .into_iter()
            .flat_map(|glow| glow_shadow(Some(glow)).0)
            .collect(),
    )
}

fn glow_shadow(glow: Option<(Color, f32)>) -> BoxShadow {
    match glow {
        Some((color, blur)) => {
            BoxShadow::new(color, Val::ZERO, Val::ZERO, Val::Px(2.0), Val::Px(blur))
        }
        None => BoxShadow::default(),
    }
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

pub fn beam_color(beam: f32) -> Color {
    LEGENDARY_PURPLE.with_alpha(BEAM_ALPHA * beam.clamp(0.0, 1.0))
}

fn beam_display(pose: CardPose) -> Display {
    if pose.beam > 0.0 {
        Display::Flex
    } else {
        Display::None
    }
}

fn beam_shadow(beam: f32) -> BoxShadow {
    glow_shadow(Some((beam_color(beam), BEAM_BLUR)))
}

fn spawn_card_beam(parent: &mut ChildSpawnerCommands, index: usize, pose: CardPose) {
    parent.spawn((
        CardBeam(index),
        Node {
            display: beam_display(pose),
            position_type: PositionType::Absolute,
            left: Val::Px(BEAM_INSET),
            right: Val::Px(BEAM_INSET),
            top: Val::Px(-BEAM_RISE),
            bottom: Val::Px(0.0),
            border_radius: BorderRadius::all(Val::Px(BEAM_INSET)),
            ..default()
        },
        BackgroundColor(beam_color(pose.beam)),
        beam_shadow(pose.beam),
        Pickable::IGNORE,
    ));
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

fn spawn_card(
    parent: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    index: usize,
    face: CardFace,
    now: f32,
) {
    let def = card_def(face.card);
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
    parent
        .spawn((
            Button,
            Hovered::default(),
            HandButton::Card(index),
            Node {
                width: Val::Px(CARD_SIZE.x),
                height: Val::Px(CARD_SIZE.y),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(4.0),
                padding: UiRect::new(Val::Px(16.0), Val::Px(16.0), Val::Px(0.0), Val::Px(16.0)),
                ..default()
            },
            paper,
            shadow,
            RevealedCard {
                index,
                rarity: glowing,
                hinted,
            },
            pose_transform(face.pose, now),
        ))
        .with_children(|body| {
            spawn_card_beam(body, index, face.pose);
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
                flex_shrink: 0.0,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            })
            .with_child(art_node(asset_server, card_art(face.card), tint));
            body.spawn(centered_text(def.name, 17.0, text_color));
            body.spawn(centered_text(def.text, 12.0, text_color));
            if let Some(note) = face.level_up {
                body.spawn(centered_text(note, 13.0, LEVEL_UP_COLOR));
            }
            if let Some(note) = fusion_note(face.hint) {
                body.spawn(centered_text(note, 13.0, FUSION_NOTE_COLOR));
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
            spawn_card_back(body, asset_server, index, face.pose);
        });
}

#[derive(SystemParam)]
struct HandState<'w, 's> {
    balance: Res<'w, Balance>,
    hand: Res<'w, Hand>,
    board: Res<'w, Board>,
    cards: Res<'w, PlayerCards>,
    treasury: Res<'w, Treasury>,
    decrees: Res<'w, Decrees>,
    fusions: Res<'w, FusionRecord>,
    profile: Res<'w, Profile>,
    reveal: Res<'w, HandReveal>,
    time: Res<'w, Time<Real>>,
    buildings: Query<'w, 's, (&'static Building, &'static Health)>,
}

impl HandState<'_, '_> {
    fn changed(&self) -> bool {
        self.hand.is_changed()
            || self.board.is_changed()
            || self.treasury.is_changed()
            || self.cards.is_changed()
            || self.decrees.is_changed()
            || self.fusions.is_changed()
            || self.profile.is_changed()
    }

    fn now(&self) -> f32 {
        self.time.elapsed_secs()
    }

    fn face_up(&self, index: usize) -> bool {
        self.reveal.pose(index, self.now()).face_up()
    }

    fn refusal(&self, card: CardId) -> Option<Refusal> {
        let kingdom = Kingdom {
            board: &self.board,
            collection: &self.cards.collection,
            castle_wounded: castle_wounded(self.buildings.iter()),
        };
        let lot = card_def(card)
            .needs_lot()
            .then(|| valid_lots(card, &self.board).first().copied())
            .flatten();
        validate_play(card, lot, self.treasury.gold, &kingdom, &self.balance.cards)
            .err()
            .filter(|refusal| *refusal != Refusal::PowerSlotsFull)
    }

    fn faces(&self, selection: HandSelection) -> Vec<Option<CardFace>> {
        let progress = fusion_progress(&self.board, &self.decrees);
        let discovered = &self.profile.discovered_fusions;
        self.hand
            .slots
            .iter()
            .enumerate()
            .map(|(index, slot)| {
                slot.map(|card| CardFace {
                    card,
                    level_up: level_up_note(card, &self.board),
                    price: card_price(card, &self.balance.cards),
                    refusal: self.refusal(card),
                    selected: selection.0 == Some(index),
                    pose: self.reveal.pose(index, self.now()),
                    hint: fusion_hint(card, &progress, discovered, &self.fusions),
                })
            })
            .collect()
    }
}

fn rebuild_hand(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    state: HandState,
    selection: Res<HandSelection>,
    row: Single<Entity, With<CardRow>>,
) {
    if !state.changed() && !selection.is_changed() {
        return;
    }
    let row = *row;
    commands.entity(row).despawn_children();
    let faces = state.faces(*selection);
    let now = state.now();
    let server = asset_server.clone();
    commands.entity(row).with_children(|parent| {
        for (index, face) in faces.into_iter().enumerate() {
            match face {
                Some(face) => spawn_card(parent, &server, index, face, now),
                None => spawn_empty_slot(parent),
            }
        }
    });
}

fn track_reveal(hand: Res<Hand>, time: Res<Time<Real>>, mut reveal: ResMut<HandReveal>) {
    if hand.is_changed() {
        reveal.observe(&hand, time.elapsed_secs());
    }
}

fn animate_reveal(
    reveal: Res<HandReveal>,
    time: Res<Time<Real>>,
    mut settling: Local<bool>,
    mut cards: Query<(&RevealedCard, &mut UiTransform, &mut BoxShadow)>,
    mut backs: Query<(&CardBack, &mut Node), Without<CardBeam>>,
    mut beams: Query<
        (&CardBeam, &mut Node, &mut BackgroundColor, &mut BoxShadow),
        Without<RevealedCard>,
    >,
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
    for (beam, mut node, mut color, mut shadow) in &mut beams {
        let pose = reveal.pose(beam.0, now);
        let display = beam_display(pose);
        if node.display != display {
            node.display = display;
        }
        color.set_if_neq(BackgroundColor(beam_color(pose.beam)));
        shadow.set_if_neq(beam_shadow(pose.beam));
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
        shake.add(LEGENDARY_SHAKE);
    }
    *last = now;
}

#[allow(clippy::too_many_arguments)]
fn refresh_hand_bar(
    phase: Res<State<RunPhase>>,
    balance: Res<Balance>,
    loadout: Res<RunLoadout>,
    hand: Res<Hand>,
    board: Res<Board>,
    decree_choice: Res<DecreeChoice>,
    treasury: Res<Treasury>,
    mut bar: Single<&mut Node, With<HandBar>>,
    mut label: Single<&mut Text, (With<RerollLabel>, Without<HandHint>)>,
    mut hint: Single<&mut Text, With<HandHint>>,
    mut buttons: Query<(&HandButton, &mut KitButton)>,
) {
    set_display(&mut bar, *phase.get() == RunPhase::Planning);
    let price = hand.reroll_price(&balance, &loadout);
    set_text(&mut label, reroll_label(price));
    let pending = pending_decision(&board, &decree_choice);
    let blocked = pending.is_some();
    set_text(&mut hint, hand_hint(pending));
    for (action, mut kit) in &mut buttons {
        match action {
            HandButton::Reroll => set_button_enabled(&mut kit, treasury.gold >= price),
            HandButton::Battle => set_button_enabled(&mut kit, !blocked),
            HandButton::Card(_) => {}
        }
    }
}

fn lift_cards(selection: Res<HandSelection>, mut cards: Query<(&HandButton, &Hovered, &mut Node)>) {
    for (action, hovered, mut node) in &mut cards {
        let HandButton::Card(index) = *action else {
            continue;
        };
        let lift = if selection.0 == Some(index) {
            SELECTED_LIFT
        } else if hovered.get() {
            HOVER_LIFT
        } else {
            0.0
        };
        let wanted = Val::Px(-lift);
        if node.top != wanted {
            node.top = wanted;
        }
    }
}

fn selected_card(selection: &HandSelection, hand: &Hand) -> Option<CardId> {
    selection.0.and_then(|slot| hand.card(slot))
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
}

fn hovered_slot(cards: &Query<(&HandButton, &Hovered)>) -> Option<usize> {
    cards.iter().find_map(|(button, hovered)| match button {
        HandButton::Card(index) if hovered.get() => Some(*index),
        _ => None,
    })
}

fn highlight_lots(
    selection: Res<HandSelection>,
    hand: Res<Hand>,
    board: Res<Board>,
    cursor: Cursor,
    cards: Query<(&HandButton, &Hovered)>,
    reveal: Res<HandReveal>,
    time: Res<Time<Real>>,
    mut highlights: ResMut<LotHighlights>,
) {
    let peeked = peeked_card(&hand, hovered_slot(&cards), &reveal, time.elapsed_secs());
    let wanted = match (selected_card(&selection, &hand), peeked) {
        (Some(card), _) => {
            let valid = valid_lots(card, &board);
            let hovered = cursor.world().and_then(|pos| lot_at(board.size(), pos));
            LotHighlights {
                area: hovered_area(card, hovered, &valid, &board),
                level_up: level_up_lots(card, &board),
                valid,
                hovered,
                ..default()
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
    let stale = *phase.get() != RunPhase::Planning || selected_card(&selection, &hand).is_none();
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

fn play_on_clicked_lot(
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    over_ui: Res<PointerOverUi>,
    hand: Res<Hand>,
    board: Res<Board>,
    cursor: Cursor,
    mut selection: ResMut<HandSelection>,
    mut plays: MessageWriter<PlayCard>,
) {
    let (Some(slot), Some(card)) = (selection.0, selected_card(&selection, &hand)) else {
        return;
    };
    if over_ui.0 || !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    mouse.clear_just_pressed(MouseButton::Left);
    let lot = cursor.world().and_then(|pos| lot_at(board.size(), pos));
    if lot.is_some_and(|lot| lot_refusal(card, Some(lot), &board).is_none()) {
        plays.write(PlayCard {
            slot_in_hand: slot,
            lot,
        });
    }
    selection.0 = None;
}

fn press_hand_button(
    activate: On<Activate>,
    buttons: Query<&HandButton>,
    pause: Res<State<PauseState>>,
    state: HandState,
    mut selection: ResMut<HandSelection>,
    mut discard: ResMut<DiscardChoice>,
    mut plays: MessageWriter<PlayCard>,
    mut rerolls: MessageWriter<RerollHand>,
    mut battles: MessageWriter<StartBattle>,
) {
    let Ok(button) = buttons.get(activate.event().entity) else {
        return;
    };
    if *pause.get() == PauseState::Paused {
        return;
    }
    match *button {
        HandButton::Card(index) => {
            let Some(card) = state.hand.card(index) else {
                return;
            };
            if !state.face_up(index) {
                return;
            }
            let click = card_click(
                card_def(card).needs_lot(),
                selection.0 == Some(index),
                state.refusal(card).is_none(),
            );
            match click {
                CardClick::Select => selection.0 = Some(index),
                CardClick::Deselect | CardClick::Refuse => selection.0 = None,
                CardClick::Play
                    if needs_discard(card, &state.cards.collection, &state.balance.cards) =>
                {
                    selection.0 = None;
                    discard.0 = Some(index);
                }
                CardClick::Play => {
                    selection.0 = None;
                    plays.write(PlayCard {
                        slot_in_hand: index,
                        lot: None,
                    });
                }
            }
        }
        HandButton::Reroll => {
            selection.0 = None;
            rerolls.write(RerollHand);
        }
        HandButton::Battle => {
            selection.0 = None;
            battles.write(StartBattle);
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
    selection.0 = Some(0);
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
    [CardId::ExplosiveDeath, CardId::Lighthouse, CardId::Barracks];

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
    profile.discover(Fusion::EternalRain);
    *hand = Hand::dealt(FUSION_HINT_DEMO_HAND.to_vec());
    *reveal = HandReveal::settled(&hand);
    treasury.gold = DEMO_GOLD;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::catalog;
    use std::path::Path;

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
    fn hint_asks_for_the_pending_choice_when_battle_is_blocked() {
        assert_eq!(hand_hint(None), CANCEL_HINT);
        assert_eq!(
            hand_hint(Some(PendingDecision::Decree)),
            "Escolha o Decreto antes de batalhar"
        );
        assert_eq!(
            hand_hint(Some(PendingDecision::Refinement)),
            "Escolha o Aprimoramento antes de batalhar"
        );
        assert_eq!(
            hand_hint(Some(PendingDecision::Specialization)),
            "Escolha a Especialização antes de batalhar"
        );
    }

    #[test]
    fn reroll_label_shows_the_price() {
        assert_eq!(reroll_label(20), "Trocar Mão (20)");
    }

    #[test]
    fn clicking_a_card_selects_buildings_and_plays_the_rest() {
        assert_eq!(card_click(true, false, true), CardClick::Select);
        assert_eq!(card_click(true, true, true), CardClick::Deselect);
        assert_eq!(card_click(false, false, true), CardClick::Play);
        assert_eq!(card_click(true, false, false), CardClick::Refuse);
        assert_eq!(card_click(false, false, false), CardClick::Refuse);
    }

    #[test]
    fn only_free_lots_are_valid_for_a_building() {
        let board = Board::starting();
        let lots = valid_lots(CardId::Tower, &board);
        assert_eq!(lots.len(), 8);
        assert!(!lots.contains(&board.center()));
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
