use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button};

use crate::balance::Balance;
use crate::buildings::{Building, BuildingKind};
use crate::combat::{EffectLifetime, Health};
use crate::command_bar::{BlocksWorldPointer, Placement};
use crate::enemy_ai::Fleeing;
use crate::hud::TOP_BAR_HEIGHT;
use crate::round::{
    PauseState, RoundState, RunPhase, StartSiegeNow, WaveGroupSpawned, WaveSchedule,
    castle_floor_fraction, early_start_bonus,
};
use crate::selection::WorldInput;
use crate::sprites::{Sheet, y_sort_z};
use crate::ui_kit::{
    HEALTH_COLOR, Icon, KitButton, MUTED_INK, Skin, TRACK_COLOR, Tint, Tone, bar_fill_image,
    bold_text, centered_text, full_screen_shade, icon, kit_button, skin_image,
};
use crate::units::{Team, Unit};
use crate::waves::castle_damage_cap;

pub struct RoundViewPlugin;

impl Plugin for RoundViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(press_round_button)
            .add_systems(
                Startup,
                (spawn_round_hud, spawn_pause_overlay, spawn_overlays),
            )
            .add_systems(Update, toggle_pause.before(WorldInput))
            .add_systems(
                Update,
                (
                    refresh_round_hud,
                    refresh_castle_bar,
                    refresh_overlays,
                    paint_round_buttons,
                    splash_arrivals,
                ),
            );
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
enum RoundButton {
    StartNow,
    Resume,
    Quit,
}

#[derive(Component)]
struct PhaseShown(RunPhase);

#[derive(Component)]
struct RoundLabel;

#[derive(Component)]
struct StartNowLabel;

#[derive(Component)]
struct SiegeLabel;

#[derive(Component)]
struct CastleBar;

#[derive(Component)]
struct CastleFill;

#[derive(Component)]
struct CastleCapZone;

#[derive(Component)]
struct CastleTrack;

#[derive(Component)]
struct CastleLabel;

#[derive(Component)]
struct PauseOverlay;

#[derive(Component)]
struct EndOverlay;

#[derive(Component)]
struct EndPanel;

#[derive(Component)]
struct EndTitle;

#[derive(Component)]
struct EndDetail;

const BUTTON_COLOR: Color = Color::srgb(0.2, 0.42, 0.25);
const BUTTON_HOVER_COLOR: Color = Color::srgb(0.28, 0.55, 0.33);
const TEXT_COLOR: Color = Color::srgb(0.98, 0.94, 0.84);
const SHADE_COLOR: Color = Color::srgba(0.0, 0.0, 0.0, 0.55);
const PAUSE_SHADE: Color = Color::srgba(0.04, 0.05, 0.07, 0.55);
const PAUSE_PANEL_SIZE: Vec2 = Vec2::new(320.0, 300.0);
const VICTORY_COLOR: Color = Color::srgb(0.16, 0.32, 0.62);
const DEFEAT_COLOR: Color = Color::srgb(0.62, 0.14, 0.12);
const HUD_TOP: f32 = TOP_BAR_HEIGHT - 2.0;
const SIEGE_BAR_SIZE: Vec2 = Vec2::new(340.0, 64.0);
const PREPARATION_BAR_SIZE: Vec2 = Vec2::new(260.0, 46.0);
const SWORD_IMAGE_HEIGHT: f32 = 128.0;
const SWORD_HILT: f32 = 105.0;
const SWORD_TIP: f32 = 92.0;
const SWORD_CORNER_SCALE: f32 = 0.5;
const RIBBON_SIZE: Vec2 = Vec2::new(440.0, 52.0);
const CAP_ZONE_ALPHA: f32 = 0.85;
const SIEGE_HINT: &str = "Faixa vermelha: dano que o castelo ainda pode levar nesta rodada";
const SPLASH_PATH: &str = "tiny_swords/Particle FX/Water Splash.png";
const SPLASH_FRAME: u32 = 192;
const SPLASH_FRAMES: usize = 9;
const SPLASH_FPS: f32 = 14.0;
const SPLASH_Z_OFFSET: f32 = -0.01;

pub fn format_clock(secs: f32) -> String {
    let whole = secs.max(0.0).ceil() as u32;
    format!("{}:{:02}", whole / 60, whole % 60)
}

pub fn round_label(round: u32, final_round: u32) -> String {
    format!("Rodada {round}/{final_round}")
}

pub fn preparation_label(round: u32, final_round: u32, secs: f32) -> String {
    format!(
        "{} · Preparação · {}",
        round_label(round, final_round),
        format_clock(secs)
    )
}

pub fn castle_label(health: Health) -> String {
    format!(
        "{} / {}",
        health.current.max(0.0).ceil() as u32,
        health.max.round() as u32
    )
}

pub fn sword_insets(height: f32) -> (f32, f32) {
    let scale = (height / SWORD_IMAGE_HEIGHT).min(SWORD_CORNER_SCALE);
    (SWORD_HILT * scale, SWORD_TIP * scale)
}

pub fn start_now_label(bonus: u32) -> String {
    format!("Começar já · +{bonus} ouro")
}

pub fn siege_label(round: u32, enemies: usize) -> String {
    let noun = if enemies == 1 { "inimigo" } else { "inimigos" };
    format!("Rodada {round} · Cerco · {enemies} {noun}")
}

fn text(content: impl Into<String>, size: f32) -> impl Bundle {
    (
        Text::new(content),
        TextFont::from_font_size(size),
        TextColor(TEXT_COLOR),
    )
}

fn button_node() -> Node {
    Node {
        padding: UiRect::axes(Val::Px(16.0), Val::Px(6.0)),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        border_radius: BorderRadius::all(Val::Px(6.0)),
        ..default()
    }
}

fn spawn_round_hud(mut commands: Commands, asset_server: Res<AssetServer>) {
    let root = commands
        .spawn((
            Name::new("RoundHud"),
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(HUD_TOP),
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    spawn_round_ribbon(&mut commands, &asset_server, root, RunPhase::Preparation);
    spawn_round_ribbon(&mut commands, &asset_server, root, RunPhase::Siege);
    spawn_castle_sword(&mut commands, &asset_server, root);
    commands
        .spawn((
            Name::new("StartNow"),
            PhaseShown(RunPhase::Preparation),
            RoundButton::StartNow,
            BlocksWorldPointer,
            kit_button(&asset_server, Tone::Red),
            Node {
                height: Val::Px(44.0),
                margin: UiRect::top(Val::Px(-4.0)),
                padding: UiRect::new(Val::Px(14.0), Val::Px(16.0), Val::Px(0.0), Val::Px(4.0)),
                column_gap: Val::Px(8.0),
                align_items: AlignItems::Center,
                ..default()
            },
            ChildOf(root),
        ))
        .with_children(|button| {
            button.spawn(icon(&asset_server, Icon::Sword, 22.0));
            button.spawn((StartNowLabel, bold_text("", 18.0)));
        });
    commands.spawn((
        PhaseShown(RunPhase::Siege),
        bold_text(SIEGE_HINT, 13.0),
        Node {
            margin: UiRect::top(Val::Px(-6.0)),
            ..default()
        },
        ChildOf(root),
    ));
}

fn spawn_round_ribbon(
    commands: &mut Commands,
    asset_server: &AssetServer,
    root: Entity,
    phase: RunPhase,
) {
    let tint = if phase == RunPhase::Siege {
        Tint::Red
    } else {
        Tint::Blue
    };
    let label = commands
        .spawn((
            Name::new("RoundRibbon"),
            PhaseShown(phase),
            Node {
                display: Display::None,
                width: Val::Px(RIBBON_SIZE.x),
                height: Val::Px(RIBBON_SIZE.y),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                padding: UiRect::bottom(Val::Px(8.0)),
                ..default()
            },
            skin_image(asset_server, Skin::Ribbon(tint)),
            ChildOf(root),
        ))
        .id();
    let text = bold_text("", 20.0);
    if phase == RunPhase::Siege {
        commands.spawn((SiegeLabel, text, ChildOf(label)));
    } else {
        commands.spawn((RoundLabel, text, ChildOf(label)));
    }
}

fn spawn_castle_sword(commands: &mut Commands, asset_server: &AssetServer, root: Entity) {
    commands
        .spawn((
            Name::new("CastleBar"),
            CastleBar,
            Node {
                display: Display::None,
                width: Val::Px(PREPARATION_BAR_SIZE.x),
                height: Val::Px(PREPARATION_BAR_SIZE.y),
                margin: UiRect::top(Val::Px(-8.0)),
                ..default()
            },
            skin_image(asset_server, Skin::Sword(Tint::Blue)),
            ChildOf(root),
        ))
        .with_children(|sword| {
            sword
                .spawn((
                    CastleTrack,
                    Node {
                        position_type: PositionType::Absolute,
                        top: Val::Percent(34.0),
                        height: Val::Percent(30.0),
                        overflow: Overflow::clip(),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border_radius: BorderRadius::all(Val::Px(3.0)),
                        ..default()
                    },
                    BackgroundColor(TRACK_COLOR),
                ))
                .with_children(|track| {
                    track.spawn((
                        CastleFill,
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(0.0),
                            top: Val::Px(0.0),
                            bottom: Val::Px(0.0),
                            width: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(HEALTH_COLOR),
                    ));
                    let mut zone = bar_fill_image(asset_server);
                    zone.color = Color::WHITE.with_alpha(CAP_ZONE_ALPHA);
                    track.spawn((
                        CastleCapZone,
                        Node {
                            position_type: PositionType::Absolute,
                            top: Val::Px(0.0),
                            bottom: Val::Px(0.0),
                            left: Val::Percent(75.0),
                            width: Val::Percent(25.0),
                            ..default()
                        },
                        zone,
                    ));
                    track.spawn((CastleLabel, bold_text("", 11.0)));
                });
        });
}

fn overlay_node() -> Node {
    Node {
        display: Display::None,
        position_type: PositionType::Absolute,
        left: Val::Px(0.0),
        right: Val::Px(0.0),
        top: Val::Px(0.0),
        bottom: Val::Px(0.0),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..default()
    }
}

fn panel_node() -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: Val::Px(12.0),
        padding: UiRect::axes(Val::Px(40.0), Val::Px(24.0)),
        border_radius: BorderRadius::all(Val::Px(10.0)),
        ..default()
    }
}

fn spawn_button(parent: &mut ChildSpawnerCommands, action: RoundButton, label: &str) {
    parent
        .spawn((
            Button,
            Hovered::default(),
            action,
            Node {
                min_width: Val::Px(180.0),
                ..button_node()
            },
            BackgroundColor(BUTTON_COLOR),
        ))
        .with_child(text(label, 20.0));
}

fn spawn_kit_button(
    parent: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    action: RoundButton,
    tone: Tone,
    label: &str,
) {
    parent
        .spawn((
            action,
            kit_button(asset_server, tone),
            Node {
                width: Val::Px(200.0),
                height: Val::Px(50.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                padding: UiRect::bottom(Val::Px(4.0)),
                ..default()
            },
        ))
        .with_child(bold_text(label, 20.0));
}

fn spawn_pause_overlay(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands
        .spawn((
            Name::new("PauseOverlay"),
            PauseOverlay,
            BlocksWorldPointer,
            Hovered::default(),
            full_screen_shade(),
            BackgroundColor(PAUSE_SHADE),
            GlobalZIndex(10),
        ))
        .with_children(|overlay| {
            overlay
                .spawn((
                    Node {
                        width: Val::Px(PAUSE_PANEL_SIZE.x),
                        height: Val::Px(PAUSE_PANEL_SIZE.y),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(12.0),
                        padding: UiRect::new(
                            Val::Px(46.0),
                            Val::Px(40.0),
                            Val::Px(22.0),
                            Val::Px(56.0),
                        ),
                        ..default()
                    },
                    skin_image(&asset_server, Skin::Banner),
                ))
                .with_children(|panel| {
                    panel
                        .spawn((
                            Node {
                                width: Val::Px(220.0),
                                height: Val::Px(52.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                padding: UiRect::bottom(Val::Px(8.0)),
                                margin: UiRect::bottom(Val::Px(8.0)),
                                ..default()
                            },
                            skin_image(&asset_server, Skin::Ribbon(Tint::Blue)),
                        ))
                        .with_child(bold_text("Pausado", 24.0));
                    spawn_kit_button(
                        panel,
                        &asset_server,
                        RoundButton::Resume,
                        Tone::Blue,
                        "Continuar",
                    );
                    spawn_kit_button(panel, &asset_server, RoundButton::Quit, Tone::Red, "Sair");
                    panel.spawn(centered_text("Esc também continua", 14.0, MUTED_INK));
                });
        });
}

fn spawn_overlays(mut commands: Commands) {
    commands
        .spawn((
            Name::new("EndOverlay"),
            EndOverlay,
            BlocksWorldPointer,
            Hovered::default(),
            overlay_node(),
            BackgroundColor(SHADE_COLOR),
            GlobalZIndex(10),
        ))
        .with_children(|overlay| {
            overlay
                .spawn((panel_node(), BackgroundColor(VICTORY_COLOR), EndPanel))
                .with_children(|panel| {
                    panel.spawn((EndTitle, text("", 44.0)));
                    panel.spawn((EndDetail, text("", 20.0)));
                    spawn_button(panel, RoundButton::Quit, "Sair");
                });
        });
}

fn toggle_pause(
    keys: Res<ButtonInput<KeyCode>>,
    placement: Res<Placement>,
    phase: Res<State<RunPhase>>,
    pause: Res<State<PauseState>>,
    mut next: ResMut<NextState<PauseState>>,
) {
    if !keys.just_pressed(KeyCode::Escape) || placement.0.is_some() {
        return;
    }
    if matches!(phase.get(), RunPhase::Victory | RunPhase::Defeat) {
        return;
    }
    next.set(match pause.get() {
        PauseState::Running => PauseState::Paused,
        PauseState::Paused => PauseState::Running,
    });
}

fn press_round_button(
    activate: On<Activate>,
    buttons: Query<&RoundButton>,
    mut start_now: MessageWriter<StartSiegeNow>,
    mut pause: ResMut<NextState<PauseState>>,
    mut exit: MessageWriter<AppExit>,
) {
    let Ok(button) = buttons.get(activate.event().entity) else {
        return;
    };
    match button {
        RoundButton::StartNow => {
            start_now.write(StartSiegeNow);
        }
        RoundButton::Resume => pause.set(PauseState::Running),
        RoundButton::Quit => {
            exit.write(AppExit::Success);
        }
    }
}

fn set_display(node: &mut Node, visible: bool) {
    let wanted = if visible {
        Display::Flex
    } else {
        Display::None
    };
    if node.display != wanted {
        node.display = wanted;
    }
}

fn set_text(text: &mut Text, wanted: String) {
    if text.0 != wanted {
        text.0 = wanted;
    }
}

type HudTexts<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Text,
        Has<RoundLabel>,
        Has<StartNowLabel>,
        Has<SiegeLabel>,
    ),
    Or<(With<RoundLabel>, With<StartNowLabel>, With<SiegeLabel>)>,
>;

fn refresh_round_hud(
    phase: Res<State<RunPhase>>,
    round: Res<RoundState>,
    schedule: Res<WaveSchedule>,
    balance: Res<Balance>,
    enemies: Query<&Team, (With<Unit>, Without<Fleeing>)>,
    mut shown: Query<(&PhaseShown, &mut Node)>,
    mut texts: HudTexts,
) {
    let phase = *phase.get();
    for (only, mut node) in &mut shown {
        set_display(&mut node, only.0 == phase);
    }
    let alive = enemies.iter().filter(|team| **team == Team::Enemy).count();
    let remaining = alive + schedule.pending_units();
    for (mut text, is_round, is_start, is_siege) in &mut texts {
        let wanted = if is_round {
            preparation_label(
                round.round,
                balance.rounds.final_round,
                round.preparation_left,
            )
        } else if is_start {
            start_now_label(early_start_bonus(round.preparation_left, &balance.rounds))
        } else if is_siege {
            siege_label(round.round, remaining)
        } else {
            continue;
        };
        set_text(&mut text, wanted);
    }
}

type CastleBarParts<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Node,
        Has<CastleBar>,
        Has<CastleTrack>,
        Has<CastleFill>,
    ),
    Or<(
        With<CastleBar>,
        With<CastleTrack>,
        With<CastleFill>,
        With<CastleCapZone>,
    )>,
>;

fn refresh_castle_bar(
    phase: Res<State<RunPhase>>,
    round: Res<RoundState>,
    balance: Res<Balance>,
    asset_server: Res<AssetServer>,
    buildings: Query<(&Building, &Health)>,
    mut parts: CastleBarParts,
    mut sword: Single<&mut ImageNode, With<CastleBar>>,
    mut label: Single<&mut Text, With<CastleLabel>>,
    mut shown_siege: Local<Option<bool>>,
) {
    let phase = *phase.get();
    let castle = buildings
        .iter()
        .find(|(building, _)| building.kind == BuildingKind::Castle)
        .map(|(_, health)| *health);
    let shown = matches!(
        phase,
        RunPhase::Preparation | RunPhase::Siege | RunPhase::RoundEnd
    );
    let siege = phase == RunPhase::Siege;
    if *shown_siege != Some(siege) {
        *shown_siege = Some(siege);
        let tint = if siege { Tint::Red } else { Tint::Blue };
        sword.image = skin_image(&asset_server, Skin::Sword(tint)).image;
    }
    let size = if siege {
        SIEGE_BAR_SIZE
    } else {
        PREPARATION_BAR_SIZE
    };
    let (hilt, tip) = sword_insets(size.y);
    let health = castle.unwrap_or(Health::full(1.0));
    set_text(&mut label, castle_label(health));
    let fraction = health.fraction();
    let cap = castle_damage_cap(health.max, &balance.waves);
    let floor = castle_floor_fraction(health, round.castle_damage_this_round, cap);
    for (mut node, is_bar, is_track, is_fill) in &mut parts {
        if is_bar {
            set_display(&mut node, shown && castle.is_some());
            node.width = Val::Px(size.x);
            node.height = Val::Px(size.y);
        } else if is_track {
            node.left = Val::Px(hilt);
            node.right = Val::Px(tip * 0.6);
        } else if is_fill {
            node.width = Val::Percent(fraction * 100.0);
        } else {
            set_display(&mut node, siege);
            node.left = Val::Percent(floor * 100.0);
            node.width = Val::Percent((fraction - floor).max(0.0) * 100.0);
        }
    }
}

type OverlayParts<'w, 's> = Query<
    'w,
    's,
    (&'static mut Node, Has<PauseOverlay>),
    Or<(With<PauseOverlay>, With<EndOverlay>)>,
>;

fn refresh_overlays(
    phase: Res<State<RunPhase>>,
    pause: Res<State<PauseState>>,
    round: Res<RoundState>,
    mut overlays: OverlayParts,
    mut panels: Query<&mut BackgroundColor, With<EndPanel>>,
    mut titles: Query<(&mut Text, Has<EndTitle>), Or<(With<EndTitle>, With<EndDetail>)>>,
) {
    let phase = *phase.get();
    let ended = matches!(phase, RunPhase::Victory | RunPhase::Defeat);
    let paused = *pause.get() == PauseState::Paused && !ended;
    for (mut node, is_pause) in &mut overlays {
        set_display(&mut node, if is_pause { paused } else { ended });
    }
    if !ended {
        return;
    }
    let victory = phase == RunPhase::Victory;
    for mut color in &mut panels {
        let wanted = if victory { VICTORY_COLOR } else { DEFEAT_COLOR };
        if color.0 != wanted {
            color.0 = wanted;
        }
    }
    for (mut text, is_title) in &mut titles {
        let wanted = match (is_title, victory) {
            (true, true) => "Vitória!".to_string(),
            (true, false) => "Derrota".to_string(),
            (false, true) => format!("O castelo resistiu às {} rodadas", round.round),
            (false, false) => format!("O castelo caiu na rodada {}", round.round),
        };
        set_text(&mut text, wanted);
    }
}

fn paint_round_buttons(
    mut buttons: Query<
        (&Hovered, &mut BackgroundColor),
        (With<RoundButton>, Without<KitButton>, Changed<Hovered>),
    >,
) {
    for (hovered, mut color) in &mut buttons {
        color.0 = if hovered.get() {
            BUTTON_HOVER_COLOR
        } else {
            BUTTON_COLOR
        };
    }
}

fn splash_arrivals(
    mut commands: Commands,
    mut arrivals: MessageReader<WaveGroupSpawned>,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    for arrival in arrivals.read() {
        let sheet = Sheet::load(
            &asset_server,
            &mut layouts,
            SPLASH_PATH,
            UVec2::splat(SPLASH_FRAME),
            SPLASH_FRAMES,
        );
        for (_, pos) in &arrival.enemies {
            commands.spawn((
                Name::new("WaterSplash"),
                sheet.sprite(0),
                sheet.animation(SPLASH_FPS),
                Transform::from_translation(pos.extend(y_sort_z(pos.y) + SPLASH_Z_OFFSET)),
                EffectLifetime(Timer::from_seconds(
                    SPLASH_FRAMES as f32 / SPLASH_FPS,
                    TimerMode::Once,
                )),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_shows_minutes_and_seconds_rounded_up() {
        assert_eq!(format_clock(90.0), "1:30");
        assert_eq!(format_clock(59.2), "1:00");
        assert_eq!(format_clock(5.0), "0:05");
        assert_eq!(format_clock(0.0), "0:00");
        assert_eq!(format_clock(-2.0), "0:00");
    }

    #[test]
    fn castle_label_shows_current_over_max() {
        let health = Health {
            current: 819.4,
            max: 1000.0,
        };
        assert_eq!(castle_label(health), "820 / 1000");
    }

    #[test]
    fn sword_insets_shrink_with_a_smaller_sword() {
        assert_eq!(sword_insets(64.0), (SWORD_HILT * 0.5, SWORD_TIP * 0.5));
        let (hilt, tip) = sword_insets(32.0);
        assert_eq!((hilt, tip), (SWORD_HILT * 0.25, SWORD_TIP * 0.25));
    }

    #[test]
    fn labels_follow_the_gdd_wording() {
        assert_eq!(round_label(3, 15), "Rodada 3/15");
        assert_eq!(
            preparation_label(3, 15, 42.0),
            "Rodada 3/15 · Preparação · 0:42"
        );
        assert_eq!(start_now_label(45), "Começar já · +45 ouro");
        assert_eq!(siege_label(4, 12), "Rodada 4 · Cerco · 12 inimigos");
        assert_eq!(siege_label(4, 1), "Rodada 4 · Cerco · 1 inimigo");
    }
}
