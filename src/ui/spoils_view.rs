use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use crate::economy::bounty::RoundGold;
use crate::rounds::{LeaveSpoils, RoundState, RunPhase, begin_spoils};
use crate::ui::kit::{
    ALERT_INK, CREAM, INK, MUTED_INK, Skin, Tint, Tone, bold_text, centered_text, kit_button,
    set_text, skin_image, text,
};
use crate::ui::pointer::BlocksWorldPointer;

pub struct SpoilsViewPlugin;

impl Plugin for SpoilsViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(press_continue)
            .add_systems(OnEnter(RunPhase::Spoils), show_spoils.after(begin_spoils))
            .add_systems(OnExit(RunPhase::Spoils), hide_spoils)
            .add_systems(Update, count_down_spoils.run_if(in_state(RunPhase::Spoils)));
    }
}

#[derive(Component)]
struct SpoilsPanel;

#[derive(Component)]
struct ContinueButton;

#[derive(Component)]
struct CountdownLabel;

const RIBBON_SIZE: Vec2 = Vec2::new(360.0, 72.0);
const VALUE_INK: Color = Color::srgb(0.45, 0.22, 0.08);
const LINE_SIZE: f32 = 21.0;

pub fn spoils_lines(gold: &RoundGold) -> Vec<(&'static str, String)> {
    vec![
        ("Renda", format!("+{}", gold.income)),
        ("Abates", format!("+{}", gold.from_kills)),
        ("Total", format!("+{} ouro", gold.total())),
    ]
}

pub fn leak_line(leak: f32) -> Option<String> {
    (leak > 0.0).then(|| format!("Vazamento: o castelo perdeu {}", leak.round() as u32))
}

pub fn countdown_label(secs_left: f32) -> String {
    format!(
        "Espaço também continua · {}s",
        secs_left.max(0.0).ceil() as u32
    )
}

fn show_spoils(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    gold: Res<RoundGold>,
    round: Res<RoundState>,
) {
    let lines = spoils_lines(&gold);
    let leak = leak_line(round.last_leak);
    commands
        .spawn((
            Name::new("SpoilsPanel"),
            SpoilsPanel,
            BlocksWorldPointer,
            Hovered::default(),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                top: Val::Px(0.0),
                bottom: Val::Px(0.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
            GlobalZIndex(5),
        ))
        .with_children(|screen| {
            screen
                .spawn((
                    Node {
                        width: Val::Px(RIBBON_SIZE.x),
                        height: Val::Px(RIBBON_SIZE.y),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        padding: UiRect::bottom(Val::Px(10.0)),
                        margin: UiRect::bottom(Val::Px(-12.0)),
                        ..default()
                    },
                    skin_image(&asset_server, Skin::Ribbon(Tint::Yellow)),
                    GlobalZIndex(6),
                ))
                .with_child(bold_text("Espólio", 32.0));
            screen
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(8.0),
                        padding: UiRect::new(
                            Val::Px(44.0),
                            Val::Px(44.0),
                            Val::Px(34.0),
                            Val::Px(28.0),
                        ),
                        ..default()
                    },
                    skin_image(&asset_server, Skin::Paper),
                ))
                .with_children(|panel| {
                    for (label, value) in &lines {
                        panel
                            .spawn(Node {
                                min_width: Val::Px(260.0),
                                justify_content: JustifyContent::SpaceBetween,
                                column_gap: Val::Px(16.0),
                                ..default()
                            })
                            .with_children(|row| {
                                row.spawn(text(*label, LINE_SIZE, MUTED_INK));
                                row.spawn(text(value.clone(), LINE_SIZE, VALUE_INK));
                            });
                    }
                    if let Some(leak) = &leak {
                        panel.spawn(centered_text(leak.clone(), 18.0, ALERT_INK));
                    }
                    panel
                        .spawn((
                            ContinueButton,
                            kit_button(&asset_server, Tone::Blue),
                            Node {
                                min_width: Val::Px(200.0),
                                height: Val::Px(58.0),
                                margin: UiRect::top(Val::Px(8.0)),
                                padding: UiRect::new(
                                    Val::Px(24.0),
                                    Val::Px(24.0),
                                    Val::Px(0.0),
                                    Val::Px(6.0),
                                ),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                        ))
                        .with_child(text("Continuar", 22.0, CREAM));
                    panel.spawn((CountdownLabel, centered_text("", 14.0, INK)));
                });
        });
}

fn hide_spoils(mut commands: Commands, panels: Query<Entity, With<SpoilsPanel>>) {
    for panel in &panels {
        commands.entity(panel).despawn();
    }
}

fn count_down_spoils(round: Res<RoundState>, mut labels: Query<&mut Text, With<CountdownLabel>>) {
    for mut label in &mut labels {
        set_text(&mut label, countdown_label(round.spoils_left));
    }
}

fn press_continue(
    activate: On<Activate>,
    buttons: Query<(), With<ContinueButton>>,
    mut leave: MessageWriter<LeaveSpoils>,
) {
    if buttons.contains(activate.event().entity) {
        leave.write(LeaveSpoils);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spoils_show_income_kills_and_total() {
        let gold = RoundGold {
            income: 40,
            from_kills: 12,
        };
        assert_eq!(
            spoils_lines(&gold),
            vec![
                ("Renda", "+40".to_string()),
                ("Abates", "+12".to_string()),
                ("Total", "+52 ouro".to_string()),
            ]
        );
    }

    #[test]
    fn leak_line_only_when_the_castle_was_hit() {
        assert_eq!(leak_line(0.0), None);
        assert_eq!(
            leak_line(149.6).as_deref(),
            Some("Vazamento: o castelo perdeu 150")
        );
    }

    #[test]
    fn countdown_rounds_up_the_seconds_left() {
        assert_eq!(countdown_label(4.2), "Espaço também continua · 5s");
        assert_eq!(countdown_label(-1.0), "Espaço também continua · 0s");
    }
}
