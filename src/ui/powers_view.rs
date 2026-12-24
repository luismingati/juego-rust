use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::ecs::system::SystemParam;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button};
use bevy::window::PrimaryWindow;

use crate::board::reference_blow::ReferenceBlow;
use crate::cards::copies::copies_label;
use crate::cards::effects::PlayerCards;
use crate::cards::power_force::force_label;
use crate::cards::powers::arrow_rain::RainFell;
use crate::cards::powers::divine_heal::heals_at;
use crate::cards::powers::wildfire::Flames;
use crate::cards::powers::{
    PowerCharges, PowerUsed, UsePower, WarCryBuff, Wildfire, secs_to_next_use,
};
use crate::cards::{CardCollection, CardId, PowerSlot};
use crate::core::balance::{Balance, CardBalance};
use crate::meta::loadout::RunLoadout;
use crate::meta::omens::{Omen, OmenBalance};
use crate::rounds::RunPhase;
use crate::rounds::embargo::{Embargo, TodaysEmbargo};
use crate::ui::hand_view::{HAND_HEIGHT, card_art};
use crate::ui::kit::{
    CREAM, MUTED_CREAM, Skin, bold_text, centered_text, set_display, set_text, shadowed_text,
    skin_image_scaled, slot_image, text,
};
use crate::ui::pointer::{FallbackCursor, PauseInput, PointerOverUi, WorldInput, cursor_world};
use crate::ui::wave_preview::PREVIEW_SPAN;
use crate::units::combat::EffectLifetime;
use crate::units::exhaustion::Exhaustion;
use crate::units::{Faction, Team, Unit, UnitKind, spawn_unit};
use crate::world::camera::MainCamera;
use crate::world::map::{tile_to_world, walkable_rect};
use crate::world::sprites::{Sheet, y_sort_z};

pub struct PowersViewPlugin;

impl Plugin for PowersViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PowerAim>()
            .add_observer(press_power_button)
            .add_systems(Startup, spawn_power_panel.in_set(PanelBuilt))
            .add_systems(
                Update,
                (press_power_keys, aim_or_cancel, swallow_panel_clicks)
                    .chain()
                    .before(WorldInput)
                    .before(PauseInput),
            )
            .add_systems(
                Update,
                (
                    refresh_power_panel,
                    show_storm_clock,
                    cover_slots,
                    place_power_panel,
                    draw_aim,
                    draw_active_buffs,
                    spawn_power_effects,
                    light_wildfires,
                    drop_arrows,
                    drive_wind,
                    grant_debug_powers,
                ),
            );
        if std::env::var("JUEGO_SCREENSHOT").is_ok()
            && std::env::var("JUEGO_DEMO").as_deref() == Ok("powers")
        {
            app.init_resource::<PowersDemo>()
                .add_systems(Update, run_powers_demo);
        }
    }
}

const WIND_STREAKS: usize = 48;
const WIND_STRIDE: usize = 19;
const WIND_START_SHARE: f32 = 0.7;
const WIND_LENGTH: f32 = 220.0;
const WIND_THICKNESS: f32 = 5.0;
const WIND_SECS: f32 = 0.7;
const WIND_SPEED: f32 = 1400.0;
const WIND_COLOR: Color = Color::srgba(0.95, 0.98, 1.0, 0.75);

#[derive(Component)]
struct WindStreak;

#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PanelBuilt;

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PowerAim(pub Option<usize>);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotAction {
    Aim,
    Cast,
    Nothing,
}

pub fn slot_action(power: Option<(PowerSlot, u32)>) -> SlotAction {
    let Some((power, remaining)) = power else {
        return SlotAction::Nothing;
    };
    if remaining == 0 {
        return SlotAction::Nothing;
    }
    if power.needs_target() {
        SlotAction::Aim
    } else {
        SlotAction::Cast
    }
}

pub fn short_name(card: CardId) -> &'static str {
    match card {
        CardId::ArrowRain => "Flechas",
        CardId::WarCry => "Grito",
        CardId::DivineHeal => "Cura",
        CardId::Wildfire => "Incêndio",
        CardId::Explosion => "Explosão",
        _ => card.def().name,
    }
}

pub const RECHARGE_LABEL: &str = "recarrega próx. dia";
pub const SILENCE_LABEL: &str = "Silêncio: sem Poderes hoje";
pub const FASTING_LABEL: &str = "Jejum: Cura divina sem efeito hoje";
pub const PANEL_HINT: &str = "Teclas 1–4 · clique no mapa para o alvo";

pub fn cover_label(
    power: Option<(PowerSlot, u32)>,
    silenced: bool,
    storm: Option<u32>,
) -> Option<String> {
    match power? {
        _ if silenced => Some(SILENCE_LABEL.to_owned()),
        (_, 0) => Some(spent_label(storm)),
        _ => None,
    }
}

pub fn panel_hint(embargo: Option<Embargo>, collection: &CardCollection) -> &'static str {
    match embargo {
        Some(Embargo::Silence) => SILENCE_LABEL,
        Some(Embargo::Fasting) if collection.has_power(CardId::DivineHeal) => FASTING_LABEL,
        _ => PANEL_HINT,
    }
}

const PANEL_TITLE: &str = "PODERES";

pub fn storm_secs(
    phase: RunPhase,
    omen: Option<Omen>,
    fought_secs: f32,
    balance: &OmenBalance,
) -> Option<u32> {
    let recovers = phase == RunPhase::Battle && omen == Some(Omen::Storm);
    recovers.then(|| secs_to_next_use(fought_secs, balance.storm_recharge_secs).ceil() as u32)
}

pub fn panel_title(storm: Option<u32>) -> String {
    storm.map_or(PANEL_TITLE.to_owned(), |secs| {
        format!("{PANEL_TITLE} · +1 uso em {secs} s")
    })
}

pub fn spent_label(storm: Option<u32>) -> String {
    storm.map_or(RECHARGE_LABEL.to_owned(), |secs| {
        format!("volta em {secs} s")
    })
}

pub fn uses_label(remaining: u32, per_round: u32) -> String {
    if remaining == 0 {
        RECHARGE_LABEL.to_owned()
    } else {
        format!("{remaining}/{per_round}")
    }
}

pub fn spiral_offsets(count: usize, radius: f32) -> Vec<Vec2> {
    const GOLDEN_ANGLE: f32 = 2.399_963;
    (0..count)
        .map(|i| {
            let distance = radius * ((i as f32 + 0.5) / count as f32).sqrt();
            Vec2::from_angle(i as f32 * GOLDEN_ANGLE) * distance
        })
        .collect()
}

const SLOT_KEYS: [KeyCode; 4] = [
    KeyCode::Digit1,
    KeyCode::Digit2,
    KeyCode::Digit3,
    KeyCode::Digit4,
];
const DEBUG_POWERS_KEY: KeyCode = KeyCode::F6;
const DEBUG_POWERS: [CardId; 4] = [
    CardId::ArrowRain,
    CardId::WarCry,
    CardId::DivineHeal,
    CardId::Wildfire,
];
const DEBUG_EXTRA_POWERS: [CardId; 1] = [CardId::Explosion];

const SLOT_SIZE: f32 = 70.0;
const SLOT_HEIGHT: f32 = 104.0;
pub const PANEL_CORNER_SCALE: f32 = 0.22;
const SLOT_ART: f32 = 34.0;
const SLOT_EMPTY_ALPHA: f32 = 0.55;
const AIM_BORDER_COLOR: Color = Color::srgb(1.0, 0.85, 0.35);
const SPENT_COLOR: Color = Color::srgba(0.06, 0.04, 0.03, 0.85);
const KEY_TEXT_COLOR: Color = Color::srgb(1.0, 0.85, 0.4);
const PANEL_BOTTOM: f32 = 26.0;
const PANEL_RIGHT: f32 = 28.0;
const PANEL_SIDE_PADDING: f32 = 14.0;
const SLOT_GAP: f32 = 6.0;
const PLANNING_PANEL_BOTTOM: f32 = HAND_HEIGHT + 26.0;
const PLANNING_PANEL_RIGHT: f32 = PREVIEW_SPAN + 12.0;
const PLANNING_PANEL_WIDTH: f32 = 2.0 * (SLOT_SIZE + PANEL_SIDE_PADDING) + SLOT_GAP;
pub const PLANNING_PANEL_SPAN: f32 = PLANNING_PANEL_RIGHT + PLANNING_PANEL_WIDTH;
const NAME_SIZE: f32 = 11.0;
const COPIES_SIZE: f32 = 10.0;
const SMALL_SIZE: f32 = 12.0;

const DAMAGE_AIM_COLOR: Color = Color::srgba(1.0, 0.4, 0.25, 0.9);
const HEAL_AIM_COLOR: Color = Color::srgba(0.45, 1.0, 0.55, 0.9);
const WAR_CRY_COLOR: Color = Color::srgba(1.0, 0.55, 0.2, 0.8);

const PARTICLES: &str = "tiny_swords/Particle FX";
const FX_FPS: f32 = 14.0;
const FX_Z: f32 = 30.0;
const EXPLOSION_FRAME: u32 = 192;
const SMALL_FRAME: u32 = 64;
const FIRE_SHEETS: [(&str, usize); 3] =
    [("Fire_01.png", 8), ("Fire_02.png", 10), ("Fire_03.png", 12)];
const FIRE_FPS: f32 = 12.0;
const FIRE_SCALE: f32 = 1.3;
const FIRE_OFFSET: Vec2 = Vec2::new(0.0, 22.0);
const FIRE_COUNT: usize = 11;
const SPREAD_FIRE_COUNT: usize = 3;
const DUST_FILE: (&str, usize) = ("Dust_02.png", 10);
const ARROW_FILE: &str = "tiny_swords/Units/Blue Units/Archer/Arrow.png";
const ARROW_COUNT: usize = 16;
const ARROW_DROP_HEIGHT: f32 = 320.0;
const ARROW_FALL_SECS: f32 = 0.3;
const ARROW_STAGGER_SECS: f32 = 0.45;
const HEAL_EFFECT_FILE: &str = "tiny_swords/Units/Blue Units/Monk/Heal_Effect.png";
const HEAL_EFFECT_FRAMES: usize = 11;
const HEAL_EFFECT_OFFSET: Vec2 = Vec2::new(0.0, 36.0);
const UNIT_FX_OFFSET: Vec2 = Vec2::new(0.0, 20.0);

#[derive(Component)]
pub struct PowerPanel;

#[derive(Component)]
struct PanelTitle;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct PowerButton(pub usize);

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
enum SlotText {
    Name(usize),
    Uses(usize),
    Copies(usize),
    Force(usize),
}

impl SlotText {
    fn slot(self) -> usize {
        match self {
            Self::Name(slot) | Self::Uses(slot) | Self::Copies(slot) | Self::Force(slot) => slot,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct HeldPower {
    power: PowerSlot,
    remaining: u32,
    per_battle: u32,
}

fn held_power(
    collection: &CardCollection,
    charges: &PowerCharges,
    slot: usize,
) -> Option<HeldPower> {
    let (power, remaining) = slot_state(collection, charges, slot)?;
    Some(HeldPower {
        power,
        remaining,
        per_battle: collection.uses_per_battle(slot),
    })
}

fn slot_label(
    part: SlotText,
    held: Option<HeldPower>,
    hovered: bool,
    blow: f32,
    balance: &CardBalance,
) -> String {
    let Some(held) = held else {
        return match part {
            SlotText::Name(_) => "vazio".to_owned(),
            _ => String::new(),
        };
    };
    let power = held.power;
    let seal_note = power
        .seal
        .filter(|_| hovered)
        .map(|seal| seal.note(power.battles, &balance.seals));
    match part {
        SlotText::Name(_) => seal_note.unwrap_or_else(|| sealed_name(&power)),
        SlotText::Uses(_) => format!("{}/{}", held.remaining, held.per_battle),
        SlotText::Copies(_) | SlotText::Force(_) if seal_note.is_some() => String::new(),
        SlotText::Copies(_) => copies_label(power),
        SlotText::Force(_) => {
            force_label(power.card, blow, power.copies(), &balance.powers).unwrap_or_default()
        }
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
struct SlotArt(usize);

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
struct SpentCover(usize);

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
struct CoverText(usize);

#[derive(Component)]
struct PanelHint;

#[derive(Component)]
struct FallingArrow {
    landing: Vec2,
    delay: f32,
    elapsed: f32,
}

type CameraQuery<'w, 's> =
    Single<'w, 's, (&'static Camera, &'static GlobalTransform), With<MainCamera>>;

fn spawn_power_panel(mut commands: Commands, asset_server: Res<AssetServer>) {
    let root = commands
        .spawn((
            Name::new("PowerPanel"),
            PowerPanel,
            Hovered::default(),
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(PANEL_BOTTOM),
                right: Val::Px(PANEL_RIGHT),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexStart,
                row_gap: Val::Px(4.0),
                padding: UiRect::new(
                    Val::Px(PANEL_SIDE_PADDING),
                    Val::Px(PANEL_SIDE_PADDING),
                    Val::Px(8.0),
                    Val::Px(12.0),
                ),
                ..default()
            },
            skin_image_scaled(&asset_server, Skin::Wood, PANEL_CORNER_SCALE),
        ))
        .id();
    commands.spawn((
        PanelTitle,
        text(PANEL_TITLE, SMALL_SIZE, CREAM),
        ChildOf(root),
    ));
    let row = commands
        .spawn((
            Node {
                flex_wrap: FlexWrap::Wrap,
                column_gap: Val::Px(SLOT_GAP),
                row_gap: Val::Px(SLOT_GAP),
                ..default()
            },
            ChildOf(root),
        ))
        .id();
    for slot in 0..SLOT_KEYS.len() {
        spawn_slot(&mut commands, &asset_server, row, slot);
    }
    commands.spawn((
        PanelHint,
        text(PANEL_HINT, SMALL_SIZE, MUTED_CREAM),
        ChildOf(root),
    ));
}

fn spawn_slot(commands: &mut Commands, asset_server: &AssetServer, parent: Entity, slot: usize) {
    commands
        .spawn((
            Button,
            Hovered::default(),
            PowerButton(slot),
            Node {
                width: Val::Px(SLOT_SIZE),
                height: Val::Px(SLOT_HEIGHT),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(2.0)),
                border_radius: BorderRadius::all(Val::Px(8.0)),
                ..default()
            },
            slot_image(asset_server),
            BorderColor::all(Color::NONE),
            ChildOf(parent),
        ))
        .with_children(|button| {
            button.spawn((
                shadowed_text(format!("{}", slot + 1), SMALL_SIZE, KEY_TEXT_COLOR),
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(3.0),
                    left: Val::Px(6.0),
                    ..default()
                },
            ));
            button.spawn((
                SlotArt(slot),
                ImageNode::default(),
                Node {
                    height: Val::Px(SLOT_ART),
                    max_width: Val::Px(SLOT_ART * 1.4),
                    ..default()
                },
            ));
            button.spawn((SlotText::Name(slot), bold_text("", NAME_SIZE)));
            button.spawn((
                SlotText::Copies(slot),
                centered_text("", COPIES_SIZE, KEY_TEXT_COLOR),
            ));
            button.spawn((SlotText::Force(slot), centered_text("", COPIES_SIZE, CREAM)));
            button.spawn((
                SlotText::Uses(slot),
                bold_text("", SMALL_SIZE),
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(3.0),
                    right: Val::Px(6.0),
                    ..default()
                },
            ));
            button
                .spawn((
                    SpentCover(slot),
                    Node {
                        display: Display::None,
                        position_type: PositionType::Absolute,
                        left: Val::Px(4.0),
                        right: Val::Px(4.0),
                        top: Val::Px(18.0),
                        bottom: Val::Px(4.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border_radius: BorderRadius::all(Val::Px(6.0)),
                        ..default()
                    },
                    BackgroundColor(SPENT_COLOR),
                ))
                .with_child((CoverText(slot), bold_text(RECHARGE_LABEL, 10.0)));
        });
}

fn sealed_name(power: &PowerSlot) -> String {
    match power.seal {
        Some(seal) => format!("{}\n{}", short_name(power.card), seal.name()),
        None => short_name(power.card).to_owned(),
    }
}

fn slot_state(
    collection: &CardCollection,
    charges: &PowerCharges,
    slot: usize,
) -> Option<(PowerSlot, u32)> {
    let power = collection.powers().get(slot)?;
    Some((*power, charges.remaining(collection, slot)))
}

#[derive(SystemParam)]
struct SlotControls<'w> {
    cards: Res<'w, PlayerCards>,
    charges: Res<'w, PowerCharges>,
    embargo: TodaysEmbargo<'w>,
    aim: ResMut<'w, PowerAim>,
    casts: MessageWriter<'w, UsePower>,
}

impl SlotControls<'_> {
    fn activate(&mut self, slot: usize) {
        if self.embargo.is(Embargo::Silence) {
            return;
        }
        let state = slot_state(&self.cards.collection, &self.charges, slot);
        match slot_action(state) {
            SlotAction::Aim => {
                self.aim.0 = Some(slot);
            }
            SlotAction::Cast => {
                self.aim.0 = None;
                self.casts.write(UsePower { slot, target: None });
            }
            SlotAction::Nothing => {}
        }
    }
}

fn press_power_keys(keys: Res<ButtonInput<KeyCode>>, mut controls: SlotControls) {
    if let Some(slot) = SLOT_KEYS.iter().position(|key| keys.just_pressed(*key)) {
        controls.activate(slot);
    }
}

fn press_power_button(
    activate: On<Activate>,
    buttons: Query<&PowerButton>,
    mut controls: SlotControls,
) {
    if let Ok(PowerButton(slot)) = buttons.get(activate.event().entity) {
        controls.activate(*slot);
    }
}

fn aim_or_cancel(
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut aim: ResMut<PowerAim>,
    over_ui: Res<PointerOverUi>,
    panel: Single<&Hovered, With<PowerPanel>>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: CameraQuery,
    mut casts: MessageWriter<UsePower>,
) {
    let Some(slot) = aim.0 else {
        return;
    };
    if keys.clear_just_pressed(KeyCode::Escape) | mouse.clear_just_pressed(MouseButton::Right) {
        aim.0 = None;
        return;
    }
    if over_ui.0 || panel.get() || !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    mouse.clear_just_pressed(MouseButton::Left);
    let (camera, camera_transform) = *camera;
    let Some(target) = cursor_world(&window, camera, camera_transform) else {
        return;
    };
    aim.0 = None;
    casts.write(UsePower {
        slot,
        target: Some(target),
    });
}

fn swallow_panel_clicks(
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    panel: Single<&Hovered, With<PowerPanel>>,
) {
    if panel.get() {
        mouse.clear_just_pressed(MouseButton::Left);
        mouse.clear_just_pressed(MouseButton::Right);
    }
}

type SlotParts<'w, 's> = Query<
    'w,
    's,
    (
        &'static PowerButton,
        &'static Hovered,
        &'static mut ImageNode,
        &'static mut BorderColor,
    ),
    Without<SlotArt>,
>;

fn refresh_power_panel(
    asset_server: Res<AssetServer>,
    cards: Res<PlayerCards>,
    charges: Res<PowerCharges>,
    aim: Res<PowerAim>,
    balance: Res<Balance>,
    blow: ReferenceBlow,
    mut slots: SlotParts,
    mut arts: Query<(&SlotArt, &mut ImageNode, &mut Node), Without<PowerButton>>,
    mut texts: Query<(&SlotText, &mut Text)>,
) {
    for (button, hovered, mut image, mut border) in &mut slots {
        let PowerButton(slot) = *button;
        let state = slot_state(&cards.collection, &charges, slot);
        let alpha = match state {
            None => SLOT_EMPTY_ALPHA,
            Some(_) if hovered.get() => 0.85,
            Some(_) => 1.0,
        };
        if image.color.alpha() != alpha {
            image.color = Color::WHITE.with_alpha(alpha);
        }
        let color = match state {
            Some(_) if aim.0 == Some(slot) => AIM_BORDER_COLOR,
            _ => Color::NONE,
        };
        let wanted = BorderColor::all(color);
        if *border != wanted {
            *border = wanted;
        }
    }
    for (art, mut image, mut node) in &mut arts {
        let power = cards.collection.powers().get(art.0).map(|power| power.card);
        set_display(&mut node, power.is_some());
        let Some(card) = power else {
            continue;
        };
        let wanted = card_art(card);
        let rect = wanted
            .frame
            .map(|[x0, y0, x1, y1]| Rect::new(x0, y0, x1, y1));
        let handle = asset_server.load(wanted.path);
        if image.image != handle || image.rect != rect {
            image.image = handle;
            image.rect = rect;
        }
    }
    let blow = match cards.collection.powers().is_empty() {
        true => 0.0,
        false => blow.damage(),
    };
    for (part, mut content) in &mut texts {
        let slot = part.slot();
        let hovered = slots
            .iter()
            .any(|(button, hovered, ..)| button.0 == slot && hovered.get());
        let held = held_power(&cards.collection, &charges, slot);
        let label = slot_label(*part, held, hovered, blow, &balance.cards);
        set_text(&mut content, label);
    }
}

#[derive(SystemParam)]
struct StormWatch<'w> {
    phase: Res<'w, State<RunPhase>>,
    loadout: Res<'w, RunLoadout>,
    exhaustion: Res<'w, Exhaustion>,
    balance: Res<'w, Balance>,
}

impl StormWatch<'_> {
    fn secs(&self) -> Option<u32> {
        storm_secs(
            *self.phase.get(),
            self.loadout.omen,
            self.exhaustion.fought_secs,
            &self.balance.omens,
        )
    }
}

fn show_storm_clock(clock: StormWatch, mut title: Single<&mut Text, With<PanelTitle>>) {
    set_text(&mut title, panel_title(clock.secs()));
}

fn cover_slots(
    cards: Res<PlayerCards>,
    charges: Res<PowerCharges>,
    embargo: TodaysEmbargo,
    clock: StormWatch,
    mut covers: Query<(&SpentCover, &mut Node)>,
    mut labels: Query<(&CoverText, &mut Text), Without<PanelHint>>,
    mut hint: Single<&mut Text, With<PanelHint>>,
) {
    let silenced = embargo.is(Embargo::Silence);
    let storm = clock.secs();
    let label = |slot| {
        cover_label(
            slot_state(&cards.collection, &charges, slot),
            silenced,
            storm,
        )
    };
    for (cover, mut node) in &mut covers {
        set_display(&mut node, label(cover.0).is_some());
    }
    for (cover, mut content) in &mut labels {
        set_text(&mut content, label(cover.0).unwrap_or_default());
    }
    set_text(&mut hint, panel_hint(embargo.get(), &cards.collection));
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct PanelPlace {
    bottom: Val,
    right: Val,
    width: Val,
}

fn panel_place(phase: RunPhase) -> PanelPlace {
    if phase == RunPhase::Planning {
        PanelPlace {
            bottom: Val::Px(PLANNING_PANEL_BOTTOM),
            right: Val::Px(PLANNING_PANEL_RIGHT),
            width: Val::Px(PLANNING_PANEL_WIDTH),
        }
    } else {
        PanelPlace {
            bottom: Val::Px(PANEL_BOTTOM),
            right: Val::Px(PANEL_RIGHT),
            width: Val::Auto,
        }
    }
}

fn place_power_panel(phase: Res<State<RunPhase>>, mut panel: Single<&mut Node, With<PowerPanel>>) {
    let wanted = panel_place(*phase.get());
    let current = PanelPlace {
        bottom: panel.bottom,
        right: panel.right,
        width: panel.width,
    };
    if current != wanted {
        panel.bottom = wanted.bottom;
        panel.right = wanted.right;
        panel.width = wanted.width;
    }
}

fn draw_aim(
    mut gizmos: Gizmos,
    aim: Res<PowerAim>,
    cards: Res<PlayerCards>,
    fallback: Res<FallbackCursor>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: CameraQuery,
) {
    let Some(power) = aim.0.and_then(|slot| cards.collection.powers().get(slot)) else {
        return;
    };
    let Some(radius) = power.area_radius() else {
        return;
    };
    let (camera, camera_transform) = *camera;
    let Some(cursor) = cursor_world(&window, camera, camera_transform).or(fallback.0) else {
        return;
    };
    let color = if power.card == CardId::DivineHeal {
        HEAL_AIM_COLOR
    } else {
        DAMAGE_AIM_COLOR
    };
    gizmos.circle_2d(cursor, radius, color);
    gizmos.circle_2d(cursor, radius - 3.0, color.with_alpha(0.4));
    gizmos.circle_2d(cursor, 4.0, color);
}

fn draw_active_buffs(mut gizmos: Gizmos, buffed: Query<&Transform, With<WarCryBuff>>) {
    for transform in &buffed {
        gizmos.ellipse_2d(
            transform.translation.truncate(),
            Vec2::new(30.0, 13.0),
            WAR_CRY_COLOR,
        );
    }
}

struct FxAssets<'a, 'w, 's> {
    asset_server: &'a AssetServer,
    layouts: &'a mut Assets<TextureAtlasLayout>,
    commands: Commands<'w, 's>,
}

impl FxAssets<'_, '_, '_> {
    fn burst(&mut self, path: &str, frame: u32, frames: usize, position: Vec2, scale: f32) {
        let sheet = Sheet::load(
            self.asset_server,
            self.layouts,
            path,
            UVec2::splat(frame),
            frames,
        );
        self.commands.spawn((
            Name::new("PowerFx"),
            sheet.sprite(0),
            sheet.animation(FX_FPS),
            Transform::from_translation(position.extend(FX_Z)).with_scale(Vec3::splat(scale)),
            EffectLifetime(Timer::from_seconds(frames as f32 / FX_FPS, TimerMode::Once)),
        ));
    }

    fn dust(&mut self, position: Vec2) {
        let (file, frames) = DUST_FILE;
        let path = format!("{PARTICLES}/{file}");
        self.burst(&path, SMALL_FRAME, frames, position + UNIT_FX_OFFSET, 1.4);
    }
}

fn spawn_power_effects(
    commands: Commands,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    mut used: MessageReader<PowerUsed>,
    mut rains: MessageReader<RainFell>,
    units: Query<(&Transform, &Team), With<Unit>>,
) {
    let mut fx = FxAssets {
        asset_server: &asset_server,
        layouts: &mut layouts,
        commands,
    };
    for rain in rains.read() {
        rain_arrows(&mut fx, rain.center, rain.radius);
    }
    for PowerUsed(cast) in used.read() {
        let center = cast.center();
        match (cast.card, cast.radius()) {
            (CardId::Explosion, Some(radius)) => {
                let path = format!("{PARTICLES}/Explosion_01.png");
                let scale = radius * 2.4 / EXPLOSION_FRAME as f32;
                fx.burst(&path, EXPLOSION_FRAME, 8, center, scale);
                let path = format!("{PARTICLES}/Explosion_02.png");
                fx.burst(&path, EXPLOSION_FRAME, 10, center, scale * 0.8);
            }
            (CardId::DivineHeal, area) => {
                if let Some(radius) = area {
                    fx.burst(
                        HEAL_EFFECT_FILE,
                        EXPLOSION_FRAME,
                        HEAL_EFFECT_FRAMES,
                        center,
                        radius * 2.0 / EXPLOSION_FRAME as f32,
                    );
                }
                for (transform, team) in &units {
                    let pos = transform.translation.truncate();
                    if *team == Team::Player && heals_at(cast, pos) {
                        fx.burst(
                            HEAL_EFFECT_FILE,
                            EXPLOSION_FRAME,
                            HEAL_EFFECT_FRAMES,
                            pos + HEAL_EFFECT_OFFSET,
                            1.0,
                        );
                    }
                }
            }
            (CardId::WarCry, _) => {
                for (transform, team) in &units {
                    if *team == Team::Player {
                        fx.dust(transform.translation.truncate());
                    }
                }
            }
            (CardId::Gale, _) => blow_wind(&mut fx),
            _ => {}
        }
    }
}

fn blow_wind(fx: &mut FxAssets<'_, '_, '_>) {
    let field = walkable_rect();
    for index in 0..WIND_STREAKS {
        let along = (index * WIND_STRIDE % WIND_STREAKS) as f32 / WIND_STREAKS as f32;
        let across = (index as f32 + 0.5) / WIND_STREAKS as f32;
        let start = field.min + field.size() * Vec2::new(along * WIND_START_SHARE, across);
        let length = WIND_LENGTH * (0.6 + 0.8 * along);
        fx.commands.spawn((
            Name::new("WindStreak"),
            WindStreak,
            Sprite::from_color(WIND_COLOR, Vec2::new(length, WIND_THICKNESS)),
            Transform::from_translation(start.extend(FX_Z)),
            EffectLifetime(Timer::from_seconds(WIND_SECS, TimerMode::Once)),
        ));
    }
}

fn drive_wind(
    time: Res<Time>,
    mut streaks: Query<(&EffectLifetime, &mut Transform, &mut Sprite), With<WindStreak>>,
) {
    for (life, mut transform, mut sprite) in &mut streaks {
        transform.translation.x += WIND_SPEED * time.delta_secs();
        sprite.color = WIND_COLOR.with_alpha(WIND_COLOR.alpha() * life.0.fraction_remaining());
    }
}

fn rain_arrows(fx: &mut FxAssets<'_, '_, '_>, center: Vec2, radius: f32) {
    let image = fx.asset_server.load(ARROW_FILE);
    for (i, offset) in spiral_offsets(ARROW_COUNT, radius).into_iter().enumerate() {
        let landing = center + offset;
        let delay = ARROW_STAGGER_SECS * (i as f32 / ARROW_COUNT as f32);
        fx.commands.spawn((
            Name::new("FallingArrow"),
            Sprite::from_image(image.clone()),
            Transform::from_translation(landing.extend(FX_Z))
                .with_rotation(Quat::from_rotation_z(-FRAC_PI_2)),
            Visibility::Hidden,
            FallingArrow {
                landing,
                delay,
                elapsed: 0.0,
            },
        ));
    }
}

fn drop_arrows(
    mut commands: Commands,
    time: Res<Time>,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    mut arrows: Query<(Entity, &mut FallingArrow, &mut Transform, &mut Visibility)>,
) {
    let mut landed = Vec::new();
    for (entity, mut arrow, mut transform, mut visibility) in &mut arrows {
        arrow.elapsed += time.delta_secs();
        let progress = (arrow.elapsed - arrow.delay) / ARROW_FALL_SECS;
        if progress < 0.0 {
            continue;
        }
        if progress >= 1.0 {
            commands.entity(entity).despawn();
            landed.push(arrow.landing);
            continue;
        }
        *visibility = Visibility::Inherited;
        let height = ARROW_DROP_HEIGHT * (1.0 - progress);
        transform.translation.x = arrow.landing.x;
        transform.translation.y = arrow.landing.y + height;
    }
    let mut fx = FxAssets {
        asset_server: &asset_server,
        layouts: &mut layouts,
        commands,
    };
    for landing in landed {
        let path = format!("{PARTICLES}/Dust_01.png");
        fx.burst(&path, SMALL_FRAME, 8, landing + Vec2::Y * 8.0, 0.8);
    }
}

fn light_wildfires(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    fires: Query<(Entity, &Wildfire, &Transform), Added<Wildfire>>,
) {
    for (entity, fire, transform) in &fires {
        let center = transform.translation.truncate();
        commands.entity(entity).insert(Visibility::default());
        let count = match fire.flames {
            Flames::Spread(_) => SPREAD_FIRE_COUNT,
            Flames::Contained | Flames::Spreading => FIRE_COUNT,
        };
        let offsets = spiral_offsets(count, fire.radius * 0.85);
        for (i, offset) in offsets.into_iter().enumerate() {
            let (file, frames) = FIRE_SHEETS[i % FIRE_SHEETS.len()];
            let sheet = Sheet::load(
                &asset_server,
                &mut layouts,
                &format!("{PARTICLES}/{file}"),
                UVec2::splat(SMALL_FRAME),
                frames,
            );
            let world = center + offset;
            let local = (offset + FIRE_OFFSET).extend(y_sort_z(world.y));
            commands.spawn((
                sheet.sprite(i),
                sheet.animation(FIRE_FPS),
                Transform::from_translation(local).with_scale(Vec3::splat(FIRE_SCALE)),
                ChildOf(entity),
            ));
        }
    }
}

fn grant_powers(cards: &mut PlayerCards, balance: &Balance, powers: &[CardId]) {
    for card in powers {
        cards
            .collection
            .take_power(*card, balance.cards.max_power_slots);
    }
}

fn grant_debug_powers(
    keys: Res<ButtonInput<KeyCode>>,
    balance: Res<Balance>,
    mut player: ResMut<PlayerCards>,
) {
    if !keys.just_pressed(DEBUG_POWERS_KEY) {
        return;
    }
    let cards: &[CardId] = if keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]) {
        &DEBUG_EXTRA_POWERS
    } else {
        &DEBUG_POWERS
    };
    grant_powers(&mut player, &balance, cards);
}

#[derive(Resource, Default)]
struct PowersDemo {
    frame: u32,
}

const DEMO_ENEMY_TILE: (f32, f32) = (14.0, 9.0);
const DEMO_GRANT_FRAME: u32 = 20;
const DEMO_SPAWN_FRAME: u32 = 30;
const DEMO_CAST_FRAME: u32 = 190;
const DEMO_EXPLOSION_FRAME: u32 = 225;
const DEMO_POWERS: [CardId; 4] = [
    CardId::ArrowRain,
    CardId::WarCry,
    CardId::Wildfire,
    CardId::Explosion,
];

fn run_powers_demo(
    mut commands: Commands,
    mut demo: ResMut<PowersDemo>,
    mut balance: ResMut<Balance>,
    mut player: ResMut<PlayerCards>,
    mut casts: MessageWriter<UsePower>,
    mut aim: ResMut<PowerAim>,
    mut fallback: ResMut<FallbackCursor>,
) {
    demo.frame += 1;
    let enemies = tile_to_world(DEMO_ENEMY_TILE.0, DEMO_ENEMY_TILE.1);
    let cast = |slot: usize, target: Option<Vec2>| UsePower { slot, target };
    match demo.frame {
        DEMO_GRANT_FRAME => {
            grant_powers(&mut player, &balance, &DEMO_POWERS);
            balance.warrior_combat.damage = 0.0;
        }
        DEMO_SPAWN_FRAME => {
            for i in 0..6 {
                let offset = Vec2::from_angle(i as f32 * TAU / 6.0) * 60.0;
                spawn_unit(
                    &mut commands,
                    UnitKind::Warrior,
                    Team::Enemy,
                    Faction::Red,
                    enemies + offset,
                );
            }
        }
        DEMO_CAST_FRAME => {
            casts.write(cast(1, None));
            casts.write(cast(2, Some(enemies)));
            casts.write(cast(0, Some(enemies + Vec2::new(-200.0, 60.0))));
            fallback.0 = Some(enemies + Vec2::new(160.0, -120.0));
            aim.0 = Some(0);
        }
        DEMO_EXPLOSION_FRAME => {
            casts.write(cast(3, Some(enemies + Vec2::new(40.0, 0.0))));
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::seals::{Card, Seal};

    #[test]
    fn in_a_storm_battle_the_panel_counts_down_to_the_next_use() {
        let balance = OmenBalance::default();
        let secs = |phase, omen| storm_secs(phase, omen, 18.5, &balance);
        let storm = secs(RunPhase::Battle, Some(Omen::Storm));
        assert_eq!(storm, Some(12));
        assert_eq!(secs(RunPhase::Planning, Some(Omen::Storm)), None);
        assert_eq!(secs(RunPhase::Battle, None), None);
        assert_eq!(panel_title(storm), "PODERES · +1 uso em 12 s");
        assert_eq!(spent_label(storm), "volta em 12 s");
        assert_eq!(panel_title(None), "PODERES");
        assert_eq!(spent_label(None), RECHARGE_LABEL);
    }

    #[test]
    fn while_planning_the_power_panel_clears_the_hand_the_preview_and_the_largest_board() {
        const SCREEN_WIDTH: f32 = 1280.0;
        const LARGEST_BOARD_EAST: f32 = 730.0;
        let place = panel_place(RunPhase::Planning);
        let (Val::Px(bottom), Val::Px(right), Val::Px(width)) =
            (place.bottom, place.right, place.width)
        else {
            panic!("o painel tem lugar fixo no Planejamento");
        };
        assert!(bottom > HAND_HEIGHT);
        assert!(right > PREVIEW_SPAN);
        assert!(SCREEN_WIDTH - right - width > LARGEST_BOARD_EAST);
        assert_eq!(panel_place(RunPhase::Battle).bottom, Val::Px(PANEL_BOTTOM));
    }

    #[test]
    fn the_panel_labels_a_power_and_gives_way_to_the_rule_of_its_seal_under_the_mouse() {
        let balance = CardBalance::default();
        let parts = [
            SlotText::Name(0),
            SlotText::Uses(0),
            SlotText::Copies(0),
            SlotText::Force(0),
        ];
        let labels =
            |held, hovered| parts.map(|part| slot_label(part, held, hovered, 100.0, &balance));
        let held = |card: Card| {
            let mut collection = CardCollection::default();
            collection.take_copies(card, 3, 4);
            held_power(&collection, &PowerCharges::default(), 0)
        };
        assert_eq!(labels(None, true), ["vazio", "", "", ""]);
        let plain = held(CardId::ArrowRain.into());
        for hovered in [false, true] {
            assert_eq!(
                labels(plain, hovered),
                ["Flechas", "3/3", "3 cópias", "Dano 330"]
            );
        }
        let twin = held(Card::sealed(CardId::ArrowRain, Seal::Twin));
        let [_, uses, copies, force] = labels(twin, false);
        assert_eq!(
            [uses, copies, force],
            ["5/5", "6 cópias\nForça ×1,2", "Dano 396"]
        );
        let rule = Seal::Twin.note(0, &balance.seals);
        assert_eq!(labels(twin, true), [rule.as_str(), "5/5", "", ""]);
    }

    #[test]
    fn empty_slot_does_nothing() {
        assert_eq!(slot_action(None), SlotAction::Nothing);
    }

    #[test]
    fn spent_slot_does_nothing() {
        assert_eq!(
            slot_action(Some((PowerSlot::new(CardId::Explosion, None), 0))),
            SlotAction::Nothing
        );
    }

    #[test]
    fn targeted_powers_aim_and_others_cast() {
        assert_eq!(
            slot_action(Some((PowerSlot::new(CardId::Explosion, None), 1))),
            SlotAction::Aim
        );
        assert_eq!(
            slot_action(Some((PowerSlot::new(CardId::WarCry, None), 1))),
            SlotAction::Cast
        );
    }

    #[test]
    fn uses_label_shows_recharge_when_spent() {
        assert_eq!(uses_label(2, 2), "2/2");
        assert_eq!(uses_label(1, 3), "1/3");
        assert_eq!(uses_label(0, 2), "recarrega próx. dia");
    }

    #[test]
    fn every_power_has_a_short_name() {
        for card in [
            CardId::ArrowRain,
            CardId::WarCry,
            CardId::DivineHeal,
            CardId::Wildfire,
            CardId::Explosion,
        ] {
            assert!(short_name(card).chars().count() <= 9);
        }
    }

    #[test]
    fn spiral_stays_inside_radius() {
        let offsets = spiral_offsets(12, 50.0);
        assert_eq!(offsets.len(), 12);
        assert!(offsets.iter().all(|offset| offset.length() <= 50.0 + 1e-3));
        assert!(offsets.iter().any(|offset| offset.length() > 30.0));
    }

    #[test]
    fn silence_covers_every_power_and_leaves_the_empty_spaces_alone() {
        let ready = Some((PowerSlot::new(CardId::WarCry, None), 1));
        assert_eq!(
            cover_label(ready, true, None).as_deref(),
            Some(SILENCE_LABEL)
        );
        assert_eq!(cover_label(ready, false, None).as_deref(), None);
        assert_eq!(
            cover_label(Some((PowerSlot::new(CardId::WarCry, None), 0)), false, None).as_deref(),
            Some(RECHARGE_LABEL)
        );
        assert_eq!(cover_label(None, true, None).as_deref(), None);
    }

    #[test]
    fn the_panel_explains_the_embargo_that_touches_the_powers() {
        let with = |power| {
            let mut collection = CardCollection::default();
            collection.take_power(power, 4);
            collection
        };
        let healer = with(CardId::DivineHeal);
        assert_eq!(panel_hint(Some(Embargo::Silence), &healer), SILENCE_LABEL);
        assert_eq!(panel_hint(Some(Embargo::Fasting), &healer), FASTING_LABEL);
        let crier = with(CardId::WarCry);
        assert_eq!(panel_hint(Some(Embargo::Fasting), &crier), PANEL_HINT);
        assert_eq!(panel_hint(None, &healer), PANEL_HINT);
    }
}
