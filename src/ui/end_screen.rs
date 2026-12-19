use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use crate::core::balance::Balance;
use crate::rounds::restart::RestartRun;
use crate::rounds::run_stats::{RunStats, format_play_time, rounds_survived};
use crate::rounds::{RoundState, RunPhase};
use crate::ui::command_bar::BlocksWorldPointer;
use crate::ui::kit::{
    CREAM, INK, MUTED_INK, SHADE, Skin, Tint, Tone, bold_text, centered_text, full_screen_shade,
    kit_button, skin_image, text,
};

pub struct EndScreenPlugin;

impl Plugin for EndScreenPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(press_end_button)
            .add_systems(OnEnter(RunPhase::Victory), show_victory)
            .add_systems(OnEnter(RunPhase::Defeat), show_defeat)
            .add_systems(OnExit(RunPhase::Victory), hide_end_screen)
            .add_systems(OnExit(RunPhase::Defeat), hide_end_screen);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Victory,
    Defeat,
}

#[derive(Component)]
struct EndScreen;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
enum EndButton {
    PlayAgain,
    Quit,
}

const RIBBON_SIZE: Vec2 = Vec2::new(480.0, 84.0);
const VALUE_INK: Color = Color::srgb(0.45, 0.22, 0.08);

pub fn end_title(outcome: Outcome) -> &'static str {
    match outcome {
        Outcome::Victory => "Vitória!",
        Outcome::Defeat => "Derrota",
    }
}

pub fn end_subtitle(outcome: Outcome, round: u32) -> String {
    match outcome {
        Outcome::Victory => "O chefe caiu e o reino está salvo.".to_string(),
        Outcome::Defeat => format!("O castelo caiu na rodada {round}."),
    }
}

pub fn stat_lines(stats: &RunStats, rounds: u32, final_round: u32) -> Vec<(&'static str, String)> {
    vec![
        ("Rodadas sobrevividas", format!("{rounds}/{final_round}")),
        ("Inimigos abatidos", stats.enemies_killed.to_string()),
        ("Ouro por abates", stats.kill_gold.to_string()),
        ("Ouro coletado", stats.gold_gathered.to_string()),
        ("Madeira coletada", stats.wood_gathered.to_string()),
        ("Carne coletada", stats.meat_gathered.to_string()),
        ("Unidades treinadas", stats.units_trained.to_string()),
        ("Unidades perdidas", stats.units_lost.to_string()),
        ("Construções erguidas", stats.buildings_built.to_string()),
        ("Cartas escolhidas", stats.cards_chosen.to_string()),
        ("Tempo de jogo", format_play_time(stats.play_secs)),
    ]
}

fn show_victory(
    commands: Commands,
    asset_server: Res<AssetServer>,
    stats: Res<RunStats>,
    round: Res<RoundState>,
    balance: Res<Balance>,
) {
    spawn_end_screen(
        commands,
        &asset_server,
        Outcome::Victory,
        &stats,
        round.round,
        balance.rounds.final_round,
    );
}

fn show_defeat(
    commands: Commands,
    asset_server: Res<AssetServer>,
    stats: Res<RunStats>,
    round: Res<RoundState>,
    balance: Res<Balance>,
) {
    spawn_end_screen(
        commands,
        &asset_server,
        Outcome::Defeat,
        &stats,
        round.round,
        balance.rounds.final_round,
    );
}

fn hide_end_screen(mut commands: Commands, screens: Query<Entity, With<EndScreen>>) {
    for screen in &screens {
        commands.entity(screen).despawn();
    }
}

fn ribbon_tint(outcome: Outcome) -> Tint {
    match outcome {
        Outcome::Victory => Tint::Blue,
        Outcome::Defeat => Tint::Red,
    }
}

fn spawn_end_screen(
    mut commands: Commands,
    asset_server: &AssetServer,
    outcome: Outcome,
    stats: &RunStats,
    round: u32,
    final_round: u32,
) {
    let rounds = rounds_survived(round, outcome == Outcome::Victory);
    let lines = stat_lines(stats, rounds, final_round);
    let (left, right) = lines.split_at(lines.len().div_ceil(2));
    commands
        .spawn((
            Name::new("EndScreen"),
            EndScreen,
            BlocksWorldPointer,
            Hovered::default(),
            Node {
                display: Display::Flex,
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: Val::Px(0.0),
                ..full_screen_shade()
            },
            BackgroundColor(SHADE),
            GlobalZIndex(20),
        ))
        .with_children(|screen| {
            screen
                .spawn((
                    Node {
                        width: Val::Px(RIBBON_SIZE.x),
                        height: Val::Px(RIBBON_SIZE.y),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        padding: UiRect::bottom(Val::Px(12.0)),
                        margin: UiRect::bottom(Val::Px(-14.0)),
                        ..default()
                    },
                    skin_image(asset_server, Skin::Ribbon(ribbon_tint(outcome))),
                    GlobalZIndex(21),
                ))
                .with_child(bold_text(end_title(outcome), 40.0));
            screen
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(14.0),
                        padding: UiRect::new(
                            Val::Px(48.0),
                            Val::Px(48.0),
                            Val::Px(40.0),
                            Val::Px(32.0),
                        ),
                        ..default()
                    },
                    skin_image(asset_server, Skin::Paper),
                ))
                .with_children(|panel| {
                    panel.spawn(centered_text(end_subtitle(outcome, round), 22.0, INK));
                    panel
                        .spawn(Node {
                            column_gap: Val::Px(44.0),
                            ..default()
                        })
                        .with_children(|columns| {
                            spawn_stat_column(columns, left);
                            spawn_stat_column(columns, right);
                        });
                    panel
                        .spawn(Node {
                            column_gap: Val::Px(24.0),
                            margin: UiRect::top(Val::Px(8.0)),
                            ..default()
                        })
                        .with_children(|buttons| {
                            spawn_button(
                                buttons,
                                asset_server,
                                EndButton::PlayAgain,
                                Tone::Blue,
                                "Jogar de novo",
                            );
                            spawn_button(buttons, asset_server, EndButton::Quit, Tone::Red, "Sair");
                        });
                });
        });
}

fn spawn_stat_column(parent: &mut ChildSpawnerCommands, lines: &[(&'static str, String)]) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(6.0),
            ..default()
        })
        .with_children(|column| {
            for (label, value) in lines {
                column
                    .spawn(Node {
                        min_width: Val::Px(270.0),
                        justify_content: JustifyContent::SpaceBetween,
                        column_gap: Val::Px(16.0),
                        ..default()
                    })
                    .with_children(|row| {
                        row.spawn(text(*label, 19.0, MUTED_INK));
                        row.spawn(text(value.clone(), 19.0, VALUE_INK));
                    });
            }
        });
}

fn spawn_button(
    parent: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    action: EndButton,
    tone: Tone,
    label: &str,
) {
    parent
        .spawn((
            kit_button(asset_server, tone),
            action,
            Node {
                min_width: Val::Px(210.0),
                height: Val::Px(64.0),
                padding: UiRect::new(Val::Px(28.0), Val::Px(28.0), Val::Px(0.0), Val::Px(8.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
        ))
        .with_child(text(label, 22.0, CREAM));
}

fn press_end_button(
    activate: On<Activate>,
    buttons: Query<&EndButton>,
    mut restart: MessageWriter<RestartRun>,
    mut exit: MessageWriter<AppExit>,
) {
    let Ok(button) = buttons.get(activate.event().entity) else {
        return;
    };
    match button {
        EndButton::PlayAgain => {
            restart.write(RestartRun);
        }
        EndButton::Quit => {
            exit.write(AppExit::Success);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles_follow_the_outcome() {
        assert_eq!(end_title(Outcome::Victory), "Vitória!");
        assert_eq!(end_title(Outcome::Defeat), "Derrota");
        assert_eq!(
            end_subtitle(Outcome::Defeat, 7),
            "O castelo caiu na rodada 7."
        );
    }

    #[test]
    fn stat_lines_show_every_run_statistic() {
        let stats = RunStats {
            enemies_killed: 42,
            units_lost: 3,
            units_trained: 9,
            buildings_built: 5,
            cards_chosen: 6,
            wood_gathered: 120,
            gold_gathered: 300,
            meat_gathered: 80,
            kill_gold: 77,
            play_secs: 754.0,
        };
        let lines = stat_lines(&stats, 6, 15);
        let value = |label: &str| {
            lines
                .iter()
                .find(|(l, _)| *l == label)
                .map(|(_, v)| v.clone())
                .unwrap()
        };
        assert_eq!(lines.len(), 11);
        assert_eq!(value("Rodadas sobrevividas"), "6/15");
        assert_eq!(value("Inimigos abatidos"), "42");
        assert_eq!(value("Ouro coletado"), "300");
        assert_eq!(value("Unidades perdidas"), "3");
        assert_eq!(value("Construções erguidas"), "5");
        assert_eq!(value("Tempo de jogo"), "12:34");
    }
}
