use std::f32::consts::{FRAC_PI_2, TAU};

use bevy::ecs::system::SystemParam;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button};
use bevy::window::PrimaryWindow;

use crate::balance::Balance;
use crate::camera::MainCamera;
use crate::card_effects::{CardPicked, PlayerCards, PowerReplaced};
use crate::card_offer::CardOffer;
use crate::cards::CardId;
use crate::combat::EffectLifetime;
use crate::command_bar::{FallbackCursor, Placement, PointerOverUi};
use crate::map::tile_to_world;
use crate::orders::{Order, OrderKind};
use crate::powers::{
    DeclinePendingPower, HarvestBoost, PowerCharges, PowerUsed, WarCryBuff, Wildfire, area_radius,
    in_area, needs_target,
};
use crate::selection::{WorldInput, cursor_world};
use crate::sprites::{Sheet, y_sort_z};
use crate::units::{Faction, Team, Unit, UnitKind, spawn_unit};

pub struct PowersViewPlugin;

impl Plugin for PowersViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PowerAim>()
            .add_observer(press_power_button)
            .add_systems(Startup, spawn_power_panel)
            .add_systems(
                Update,
                (press_power_keys, aim_or_cancel, swallow_panel_clicks)
                    .chain()
                    .before(WorldInput),
            )
            .add_systems(
                Update,
                (
                    refresh_power_panel,
                    draw_aim,
                    draw_active_buffs,
                    spawn_power_effects,
                    light_wildfires,
                    drop_arrows,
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

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PowerAim(pub Option<usize>);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotAction {
    Replace,
    Aim,
    Cast,
    Nothing,
}

pub fn slot_action(pending: bool, power: Option<(CardId, u32)>) -> SlotAction {
    let Some((card, remaining)) = power else {
        return SlotAction::Nothing;
    };
    if pending {
        return SlotAction::Replace;
    }
    if remaining == 0 {
        return SlotAction::Nothing;
    }
    if needs_target(card) {
        SlotAction::Aim
    } else {
        SlotAction::Cast
    }
}

pub fn short_name(card: CardId) -> &'static str {
    match card {
        CardId::ArrowRain => "Flechas",
        CardId::WarCry => "Grito",
        CardId::Harvest => "Colheita",
        CardId::DivineHeal => "Cura",
        CardId::Wildfire => "Incêndio",
        CardId::Explosion => "Explosão",
        _ => card.def().name,
    }
}

pub const RECHARGE_LABEL: &str = "recarrega próx. rodada";

pub fn uses_label(remaining: u32, per_round: u32) -> String {
    if remaining == 0 {
        RECHARGE_LABEL.to_owned()
    } else {
        format!("{remaining}/{per_round}")
    }
}

pub fn discard_prompt(card: CardId) -> String {
    format!(
        "Espaços cheios: clique num Poder para trocar por {}",
        card.def().name
    )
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
    CardId::Harvest,
    CardId::DivineHeal,
];
const DEBUG_EXTRA_POWERS: [CardId; 2] = [CardId::Wildfire, CardId::Explosion];

const PANEL_COLOR: Color = Color::srgba(0.12, 0.09, 0.07, 0.9);
const SLOT_COLOR: Color = Color::srgb(0.32, 0.22, 0.14);
const SLOT_HOVER_COLOR: Color = Color::srgb(0.45, 0.32, 0.2);
const SLOT_AIMING_COLOR: Color = Color::srgb(0.55, 0.38, 0.18);
const SLOT_EMPTY_COLOR: Color = Color::srgba(0.2, 0.17, 0.15, 0.6);
const SLOT_SPENT_COLOR: Color = Color::srgb(0.2, 0.17, 0.15);
const SLOT_BORDER_COLOR: Color = Color::srgb(0.18, 0.13, 0.09);
const DISCARD_BORDER_COLOR: Color = Color::srgb(1.0, 0.45, 0.35);
const TEXT_COLOR: Color = Color::srgb(0.98, 0.94, 0.84);
const DIM_TEXT_COLOR: Color = Color::srgb(0.55, 0.5, 0.45);
const KEY_TEXT_COLOR: Color = Color::srgb(1.0, 0.85, 0.4);
const WARNING_COLOR: Color = Color::srgb(1.0, 0.55, 0.4);
const SLOT_WIDTH: f32 = 112.0;
const SLOT_HEIGHT: f32 = 62.0;
const NAME_SIZE: f32 = 16.0;
const SMALL_SIZE: f32 = 12.0;

const DAMAGE_AIM_COLOR: Color = Color::srgba(1.0, 0.4, 0.25, 0.9);
const HEAL_AIM_COLOR: Color = Color::srgba(0.45, 1.0, 0.55, 0.9);
const WAR_CRY_COLOR: Color = Color::srgba(1.0, 0.55, 0.2, 0.8);
const HARVEST_COLOR: Color = Color::srgba(1.0, 0.9, 0.3, 0.8);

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
struct PowerPanel;

#[derive(Component)]
struct DiscardNotice;

#[derive(Component)]
struct DiscardText;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
enum PowerButton {
    Slot(usize),
    Decline,
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
enum SlotText {
    Name(usize),
    Uses(usize),
}

#[derive(Component)]
struct FallingArrow {
    landing: Vec2,
    delay: f32,
    elapsed: f32,
}

type CameraQuery<'w, 's> =
    Single<'w, 's, (&'static Camera, &'static GlobalTransform), With<MainCamera>>;

fn text(content: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(content),
        TextFont::from_font_size(size),
        TextColor(color),
        TextLayout::justify(Justify::Center),
    )
}

fn spawn_power_panel(mut commands: Commands) {
    let root = commands
        .spawn((
            Name::new("PowerPanel"),
            PowerPanel,
            Hovered::default(),
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(10.0),
                right: Val::Px(10.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexEnd,
                row_gap: Val::Px(6.0),
                ..default()
            },
        ))
        .id();
    spawn_discard_notice(&mut commands, root);
    let grid = commands
        .spawn((
            Node {
                display: Display::Grid,
                grid_template_columns: RepeatedGridTrack::px(2, SLOT_WIDTH),
                row_gap: Val::Px(6.0),
                column_gap: Val::Px(6.0),
                padding: UiRect::all(Val::Px(8.0)),
                border_radius: BorderRadius::all(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(PANEL_COLOR),
            ChildOf(root),
        ))
        .id();
    for slot in 0..SLOT_KEYS.len() {
        spawn_slot(&mut commands, grid, slot);
    }
}

fn spawn_discard_notice(commands: &mut Commands, root: Entity) {
    commands
        .spawn((
            DiscardNotice,
            Node {
                display: Display::None,
                width: Val::Px(SLOT_WIDTH * 2.0 + 22.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(6.0),
                padding: UiRect::all(Val::Px(8.0)),
                border_radius: BorderRadius::all(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(PANEL_COLOR),
            ChildOf(root),
        ))
        .with_children(|notice| {
            notice.spawn((DiscardText, text("", SMALL_SIZE + 2.0, WARNING_COLOR)));
            notice
                .spawn((
                    Button,
                    Hovered::default(),
                    PowerButton::Decline,
                    Node {
                        padding: UiRect::axes(Val::Px(12.0), Val::Px(4.0)),
                        border_radius: BorderRadius::all(Val::Px(6.0)),
                        ..default()
                    },
                    BackgroundColor(SLOT_COLOR),
                ))
                .with_child(text("Desistir", NAME_SIZE, TEXT_COLOR));
        });
}

fn spawn_slot(commands: &mut Commands, parent: Entity, slot: usize) {
    commands
        .spawn((
            Button,
            Hovered::default(),
            PowerButton::Slot(slot),
            Node {
                width: Val::Px(SLOT_WIDTH),
                height: Val::Px(SLOT_HEIGHT),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(2.0)),
                border_radius: BorderRadius::all(Val::Px(6.0)),
                ..default()
            },
            BackgroundColor(SLOT_EMPTY_COLOR),
            BorderColor::all(SLOT_BORDER_COLOR),
            ChildOf(parent),
        ))
        .with_children(|button| {
            button.spawn((
                text(format!("{}", slot + 1), SMALL_SIZE, KEY_TEXT_COLOR),
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(2.0),
                    left: Val::Px(6.0),
                    ..default()
                },
            ));
            button.spawn((SlotText::Name(slot), text("", NAME_SIZE, TEXT_COLOR)));
            button.spawn((SlotText::Uses(slot), text("", SMALL_SIZE, TEXT_COLOR)));
        });
}

fn slot_state(cards: &PlayerCards, charges: &PowerCharges, slot: usize) -> Option<(CardId, u32)> {
    let power = cards.collection.powers().get(slot)?;
    Some((power.card, charges.remaining(&cards.collection, slot)))
}

#[derive(SystemParam)]
struct SlotControls<'w> {
    cards: Res<'w, PlayerCards>,
    charges: Res<'w, PowerCharges>,
    offer: Res<'w, CardOffer>,
    aim: ResMut<'w, PowerAim>,
    placement: ResMut<'w, Placement>,
    orders: MessageWriter<'w, Order>,
    replacements: MessageWriter<'w, PowerReplaced>,
}

impl SlotControls<'_> {
    fn activate(&mut self, slot: usize) {
        if self.offer.is_open() {
            return;
        }
        let state = slot_state(&self.cards, &self.charges, slot);
        match slot_action(self.cards.pending_power.is_some(), state) {
            SlotAction::Replace => {
                self.replacements.write(PowerReplaced { slot });
            }
            SlotAction::Aim => {
                self.aim.0 = Some(slot);
                self.placement.0 = None;
            }
            SlotAction::Cast => {
                self.aim.0 = None;
                self.orders.write(Order {
                    units: Vec::new(),
                    kind: OrderKind::UsePower { slot, target: None },
                });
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
    mut declines: MessageWriter<DeclinePendingPower>,
) {
    match buttons.get(activate.event().entity) {
        Ok(PowerButton::Slot(slot)) => controls.activate(*slot),
        Ok(PowerButton::Decline) => {
            declines.write(DeclinePendingPower);
        }
        Err(_) => {}
    }
}

#[allow(clippy::too_many_arguments)]
fn aim_or_cancel(
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut aim: ResMut<PowerAim>,
    placement: Res<Placement>,
    over_ui: Res<PointerOverUi>,
    panel: Single<&Hovered, With<PowerPanel>>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: CameraQuery,
    mut orders: MessageWriter<Order>,
) {
    let Some(slot) = aim.0 else {
        return;
    };
    if placement.0.is_some() {
        aim.0 = None;
        return;
    }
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
    orders.write(Order {
        units: Vec::new(),
        kind: OrderKind::UsePower {
            slot,
            target: Some(target),
        },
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

#[allow(clippy::type_complexity)]
fn refresh_power_panel(
    cards: Res<PlayerCards>,
    charges: Res<PowerCharges>,
    aim: Res<PowerAim>,
    mut slots: Query<(
        &PowerButton,
        &Hovered,
        &mut BackgroundColor,
        Option<&mut BorderColor>,
    )>,
    mut texts: Query<(&SlotText, &mut Text, &mut TextColor)>,
    mut notice: Single<&mut Node, With<DiscardNotice>>,
    mut prompt: Single<&mut Text, (With<DiscardText>, Without<SlotText>)>,
) {
    let pending = cards.pending_power;
    for (button, hovered, mut background, border) in &mut slots {
        let PowerButton::Slot(slot) = *button else {
            background.0 = if hovered.get() {
                SLOT_HOVER_COLOR
            } else {
                SLOT_COLOR
            };
            continue;
        };
        let state = slot_state(&cards, &charges, slot);
        background.0 = match state {
            None => SLOT_EMPTY_COLOR,
            Some(_) if aim.0 == Some(slot) => SLOT_AIMING_COLOR,
            Some(_) if hovered.get() => SLOT_HOVER_COLOR,
            Some((_, 0)) if pending.is_none() => SLOT_SPENT_COLOR,
            Some(_) => SLOT_COLOR,
        };
        if let Some(mut border) = border {
            let color = if pending.is_some() && state.is_some() {
                DISCARD_BORDER_COLOR
            } else {
                SLOT_BORDER_COLOR
            };
            *border = BorderColor::all(color);
        }
    }
    for (part, mut content, mut color) in &mut texts {
        let (slot, is_name) = match *part {
            SlotText::Name(slot) => (slot, true),
            SlotText::Uses(slot) => (slot, false),
        };
        let power = cards.collection.powers().get(slot);
        let remaining = charges.remaining(&cards.collection, slot);
        let (label, tint) = match (power, is_name) {
            (None, true) => ("vazio".to_owned(), DIM_TEXT_COLOR),
            (None, false) => (String::new(), DIM_TEXT_COLOR),
            (Some(power), true) => (short_name(power.card).to_owned(), TEXT_COLOR),
            (Some(power), false) if remaining == 0 => {
                (uses_label(0, power.uses_per_round), WARNING_COLOR)
            }
            (Some(power), false) => (uses_label(remaining, power.uses_per_round), TEXT_COLOR),
        };
        if content.0 != label {
            content.0 = label;
        }
        color.0 = tint;
    }
    let display = if pending.is_some() {
        Display::Flex
    } else {
        Display::None
    };
    if notice.display != display {
        notice.display = display;
    }
    if let Some(card) = pending {
        let label = discard_prompt(card);
        if prompt.0 != label {
            prompt.0 = label;
        }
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
    let Some(card) = aim
        .0
        .and_then(|slot| cards.collection.powers().get(slot))
        .map(|power| power.card)
    else {
        return;
    };
    let Some(radius) = area_radius(card) else {
        return;
    };
    let (camera, camera_transform) = *camera;
    let Some(cursor) = cursor_world(&window, camera, camera_transform).or(fallback.0) else {
        return;
    };
    let color = if card == CardId::DivineHeal {
        HEAL_AIM_COLOR
    } else {
        DAMAGE_AIM_COLOR
    };
    gizmos.circle_2d(cursor, radius, color);
    gizmos.circle_2d(cursor, radius - 3.0, color.with_alpha(0.4));
    gizmos.circle_2d(cursor, 4.0, color);
}

fn draw_active_buffs(
    mut gizmos: Gizmos,
    harvest: Res<HarvestBoost>,
    buffed: Query<&Transform, With<WarCryBuff>>,
    pawns: Query<(&Transform, &UnitKind, &Team), With<Unit>>,
) {
    for transform in &buffed {
        gizmos.ellipse_2d(
            transform.translation.truncate(),
            Vec2::new(30.0, 13.0),
            WAR_CRY_COLOR,
        );
    }
    if !harvest.is_active() {
        return;
    }
    for (transform, kind, team) in &pawns {
        if *kind == UnitKind::Pawn && *team == Team::Player {
            gizmos.ellipse_2d(
                transform.translation.truncate(),
                Vec2::new(24.0, 10.0),
                HARVEST_COLOR,
            );
        }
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
    units: Query<(&Transform, &UnitKind, &Team, Has<WarCryBuff>), With<Unit>>,
) {
    let mut fx = FxAssets {
        asset_server: &asset_server,
        layouts: &mut layouts,
        commands,
    };
    for PowerUsed { card, target } in used.read() {
        let values = card.def().values;
        let center = target.unwrap_or_default();
        match card {
            CardId::ArrowRain => rain_arrows(&mut fx, center, values.secondary),
            CardId::Explosion => {
                let path = format!("{PARTICLES}/Explosion_01.png");
                let scale = values.secondary * 2.4 / EXPLOSION_FRAME as f32;
                fx.burst(&path, EXPLOSION_FRAME, 8, center, scale);
                let path = format!("{PARTICLES}/Explosion_02.png");
                fx.burst(&path, EXPLOSION_FRAME, 10, center, scale * 0.8);
            }
            CardId::DivineHeal => {
                fx.burst(
                    HEAL_EFFECT_FILE,
                    EXPLOSION_FRAME,
                    HEAL_EFFECT_FRAMES,
                    center,
                    values.secondary * 2.0 / EXPLOSION_FRAME as f32,
                );
                for (transform, _, team, _) in &units {
                    let pos = transform.translation.truncate();
                    if *team == Team::Player && in_area(center, values.secondary, pos) {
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
            CardId::WarCry => {
                for (transform, kind, team, _) in &units {
                    if *team == Team::Player && *kind != UnitKind::Pawn {
                        fx.dust(transform.translation.truncate());
                    }
                }
            }
            CardId::Harvest => {
                for (transform, kind, team, _) in &units {
                    if *team == Team::Player && *kind == UnitKind::Pawn {
                        fx.dust(transform.translation.truncate());
                    }
                }
            }
            _ => {}
        }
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
        let offsets = spiral_offsets(FIRE_COUNT, fire.radius * 0.85);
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

fn grant_debug_powers(keys: Res<ButtonInput<KeyCode>>, mut picks: MessageWriter<CardPicked>) {
    if !keys.just_pressed(DEBUG_POWERS_KEY) {
        return;
    }
    let cards: &[CardId] = if keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]) {
        &DEBUG_EXTRA_POWERS
    } else {
        &DEBUG_POWERS
    };
    picks.write_batch(cards.iter().map(|card| CardPicked(*card)));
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
    mut picks: MessageWriter<CardPicked>,
    mut orders: MessageWriter<Order>,
    mut aim: ResMut<PowerAim>,
    mut fallback: ResMut<FallbackCursor>,
) {
    demo.frame += 1;
    let enemies = tile_to_world(DEMO_ENEMY_TILE.0, DEMO_ENEMY_TILE.1);
    let cast = |slot: usize, target: Option<Vec2>| Order {
        units: Vec::new(),
        kind: OrderKind::UsePower { slot, target },
    };
    match demo.frame {
        DEMO_GRANT_FRAME => {
            picks.write_batch(DEMO_POWERS.map(CardPicked));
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
            orders.write(cast(1, None));
            orders.write(cast(2, Some(enemies)));
            orders.write(cast(0, Some(enemies + Vec2::new(-200.0, 60.0))));
            fallback.0 = Some(enemies + Vec2::new(160.0, -120.0));
            aim.0 = Some(0);
        }
        DEMO_EXPLOSION_FRAME => {
            orders.write(cast(3, Some(enemies + Vec2::new(40.0, 0.0))));
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_slot_does_nothing() {
        assert_eq!(slot_action(false, None), SlotAction::Nothing);
        assert_eq!(slot_action(true, None), SlotAction::Nothing);
    }

    #[test]
    fn pending_power_turns_slots_into_discard_choices() {
        assert_eq!(
            slot_action(true, Some((CardId::WarCry, 0))),
            SlotAction::Replace
        );
    }

    #[test]
    fn spent_slot_does_nothing() {
        assert_eq!(
            slot_action(false, Some((CardId::Explosion, 0))),
            SlotAction::Nothing
        );
    }

    #[test]
    fn targeted_powers_aim_and_others_cast() {
        assert_eq!(
            slot_action(false, Some((CardId::Explosion, 1))),
            SlotAction::Aim
        );
        assert_eq!(
            slot_action(false, Some((CardId::Harvest, 1))),
            SlotAction::Cast
        );
    }

    #[test]
    fn uses_label_shows_recharge_when_spent() {
        assert_eq!(uses_label(2, 2), "2/2");
        assert_eq!(uses_label(1, 3), "1/3");
        assert_eq!(uses_label(0, 2), RECHARGE_LABEL);
    }

    #[test]
    fn every_power_has_a_short_name() {
        for card in [
            CardId::ArrowRain,
            CardId::WarCry,
            CardId::Harvest,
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
}
