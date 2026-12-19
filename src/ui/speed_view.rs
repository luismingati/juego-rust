use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use crate::rounds::speed::{BattleSpeed, CycleBattleSpeed};
use crate::rounds::{PauseState, RunPhase};
use crate::ui::kit::{
    INK, Icon, Tone, bold_text, hint_plate, icon, kit_button, set_display, set_text, text,
};
use crate::ui::pointer::{BlocksWorldPointer, WorldInput};

pub struct SpeedViewPlugin;

impl Plugin for SpeedViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(press_speed_button)
            .add_systems(Startup, spawn_speed_button)
            .add_systems(Update, press_tab.before(WorldInput))
            .add_systems(Update, refresh_speed_button);
        if std::env::var("JUEGO_SCREENSHOT").is_ok()
            && std::env::var("JUEGO_DEMO").as_deref() == Ok("speed")
        {
            app.add_systems(Update, run_speed_demo);
        }
    }
}

#[derive(Component)]
struct SpeedPanel;

#[derive(Component)]
struct SpeedButton;

#[derive(Component)]
struct SpeedLabel;

const PANEL_LEFT: f32 = 12.0;
const PANEL_BOTTOM: f32 = 24.0;
const BUTTON_SIZE: Vec2 = Vec2::new(176.0, 50.0);
const HINT_SIZE: f32 = 13.0;

pub fn speed_label(speed: BattleSpeed) -> String {
    format!("Velocidade {}", speed.label())
}

fn spawn_speed_button(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands
        .spawn((
            Name::new("SpeedPanel"),
            SpeedPanel,
            BlocksWorldPointer,
            Hovered::default(),
            Node {
                display: Display::None,
                position_type: PositionType::Absolute,
                left: Val::Px(PANEL_LEFT),
                bottom: Val::Px(PANEL_BOTTOM),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(6.0),
                ..default()
            },
        ))
        .with_children(|panel| {
            panel
                .spawn((
                    SpeedButton,
                    kit_button(&asset_server, Tone::Blue),
                    Node {
                        width: Val::Px(BUTTON_SIZE.x),
                        height: Val::Px(BUTTON_SIZE.y),
                        column_gap: Val::Px(8.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        padding: UiRect::bottom(Val::Px(5.0)),
                        ..default()
                    },
                ))
                .with_children(|button| {
                    button.spawn(icon(&asset_server, Icon::Play, 22.0));
                    button.spawn((SpeedLabel, bold_text("", 18.0)));
                });
            panel.spawn(hint_plate(&asset_server)).with_child(text(
                "Tab ou Espaço alterna",
                HINT_SIZE,
                INK,
            ));
        });
}

fn press_tab(
    keys: Res<ButtonInput<KeyCode>>,
    phase: Res<State<RunPhase>>,
    pause: Res<State<PauseState>>,
    mut cycles: MessageWriter<CycleBattleSpeed>,
) {
    let battling = *phase.get() == RunPhase::Battle && *pause.get() == PauseState::Running;
    if battling && keys.just_pressed(KeyCode::Tab) {
        cycles.write(CycleBattleSpeed);
    }
}

fn press_speed_button(
    activate: On<Activate>,
    buttons: Query<(), With<SpeedButton>>,
    pause: Res<State<PauseState>>,
    mut cycles: MessageWriter<CycleBattleSpeed>,
) {
    if buttons.contains(activate.event().entity) && *pause.get() == PauseState::Running {
        cycles.write(CycleBattleSpeed);
    }
}

fn refresh_speed_button(
    phase: Res<State<RunPhase>>,
    speed: Res<BattleSpeed>,
    mut panel: Single<&mut Node, With<SpeedPanel>>,
    mut label: Single<&mut Text, With<SpeedLabel>>,
) {
    set_display(&mut panel, *phase.get() == RunPhase::Battle);
    set_text(&mut label, speed_label(*speed));
}

const DEMO_FRAME: u32 = 30;

fn run_speed_demo(
    mut frame: Local<u32>,
    phase: Res<State<RunPhase>>,
    speed: Res<BattleSpeed>,
    mut battles: MessageWriter<crate::rounds::StartBattle>,
    mut cycles: MessageWriter<CycleBattleSpeed>,
) {
    *frame += 1;
    if *frame == DEMO_FRAME {
        battles.write(crate::rounds::StartBattle);
    }
    if *phase.get() == RunPhase::Battle && *speed != BattleSpeed::Quadruple && !speed.is_changed() {
        cycles.write(CycleBattleSpeed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn label_shows_the_current_speed() {
        assert_eq!(speed_label(BattleSpeed::Normal), "Velocidade 1×");
        assert_eq!(speed_label(BattleSpeed::Quadruple), "Velocidade 4×");
    }
}
