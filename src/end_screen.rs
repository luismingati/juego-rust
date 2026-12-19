use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button};

use crate::balance::Balance;
use crate::command_bar::BlocksWorldPointer;
use crate::restart::RestartRun;
use crate::round::{RoundState, RunPhase};
use crate::run_stats::{RunStats, format_play_time, rounds_survived};

pub struct EndScreenPlugin;

impl Plugin for EndScreenPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(press_end_button)
            .add_systems(OnEnter(RunPhase::Victory), show_victory)
            .add_systems(OnEnter(RunPhase::Defeat), show_defeat)
            .add_systems(OnExit(RunPhase::Victory), hide_end_screen)
            .add_systems(OnExit(RunPhase::Defeat), hide_end_screen)
            .add_systems(Update, light_hovered_buttons);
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

#[derive(Component)]
struct ButtonSkin;

const UI_DIR: &str = "tiny_swords/UI Elements/UI Elements";
const PAPER: &str = "Papers/RegularPaper.png";
const RIBBONS: &str = "Ribbons/BigRibbons.png";
const BLUE_BUTTON: &str = "Buttons/BigBlueButton_Regular.png";
const RED_BUTTON: &str = "Buttons/BigRedButton_Regular.png";
const SLICE_CELL: f32 = 64.0;
const SLICE_STRIDE: f32 = 128.0;
const RIBBON_CELL: f32 = 128.0;
const RIBBON_MIDDLE_X: f32 = 192.0;
const RIBBON_MIDDLE_WIDTH: f32 = 64.0;
const RIBBON_RIGHT_X: f32 = 320.0;
const BLUE_RIBBON_ROW: usize = 0;
const RED_RIBBON_ROW: usize = 1;
const RIBBON_HEIGHT: f32 = 110.0;
const PAPER_CORNER: f32 = 48.0;
const BUTTON_CORNER: f32 = 22.0;
const SHADE_COLOR: Color = Color::srgba(0.0, 0.0, 0.0, 0.6);
const LIGHT_TEXT: Color = Color::srgb(0.98, 0.95, 0.86);
const INK_COLOR: Color = Color::srgb(0.27, 0.18, 0.11);
const VALUE_COLOR: Color = Color::srgb(0.45, 0.22, 0.08);
const HOVER_TINT: Color = Color::srgb(0.82, 0.82, 0.82);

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

fn ui_image(asset_server: &AssetServer, file: &str) -> Handle<Image> {
    asset_server.load(format!("{UI_DIR}/{file}"))
}

fn piece(image: &Handle<Image>, rect: Rect) -> ImageNode {
    ImageNode {
        image: image.clone(),
        rect: Some(rect),
        image_mode: NodeImageMode::Stretch,
        ..default()
    }
}

fn span(index: usize, edge: f32) -> (Val, Val, Val) {
    match index {
        0 => (Val::Px(0.0), Val::Auto, Val::Px(edge)),
        1 => (Val::Px(edge), Val::Px(edge), Val::Auto),
        _ => (Val::Auto, Val::Px(0.0), Val::Px(edge)),
    }
}

fn spawn_nine_slice(
    parent: &mut ChildSpawnerCommands,
    image: &Handle<Image>,
    corner: f32,
    skin: bool,
) {
    for row in 0..3 {
        for col in 0..3 {
            let (left, right, width) = span(col, corner);
            let (top, bottom, height) = span(row, corner);
            let min = Vec2::new(col as f32, row as f32) * SLICE_STRIDE;
            let mut layer = parent.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left,
                    right,
                    top,
                    bottom,
                    width,
                    height,
                    ..default()
                },
                piece(image, Rect::from_corners(min, min + SLICE_CELL)),
                Pickable::IGNORE,
            ));
            if skin {
                layer.insert(ButtonSkin);
            }
        }
    }
}

fn spawn_ribbon(parent: &mut ChildSpawnerCommands, image: &Handle<Image>, row: usize) {
    let top = row as f32 * RIBBON_CELL;
    let cap = RIBBON_HEIGHT;
    let parts = [
        (0.0, RIBBON_CELL, (Val::Px(0.0), Val::Auto, Val::Px(cap))),
        (
            RIBBON_MIDDLE_X,
            RIBBON_MIDDLE_WIDTH,
            (Val::Px(cap), Val::Px(cap), Val::Auto),
        ),
        (
            RIBBON_RIGHT_X,
            RIBBON_CELL,
            (Val::Auto, Val::Px(0.0), Val::Px(cap)),
        ),
    ];
    for (x, width, (left, right, node_width)) in parts {
        parent.spawn((
            Node {
                position_type: PositionType::Absolute,
                left,
                right,
                top: Val::Px(0.0),
                bottom: Val::Px(0.0),
                width: node_width,
                ..default()
            },
            piece(image, Rect::new(x, top, x + width, top + RIBBON_CELL)),
            Pickable::IGNORE,
        ));
    }
}

fn text(content: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(content),
        TextFont::from_font_size(size),
        TextColor(color),
        Pickable::IGNORE,
    )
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

fn spawn_end_screen(
    mut commands: Commands,
    asset_server: &AssetServer,
    outcome: Outcome,
    stats: &RunStats,
    round: u32,
    final_round: u32,
) {
    let ribbons = ui_image(asset_server, RIBBONS);
    let paper = ui_image(asset_server, PAPER);
    let blue = ui_image(asset_server, BLUE_BUTTON);
    let red = ui_image(asset_server, RED_BUTTON);
    let ribbon_row = match outcome {
        Outcome::Victory => BLUE_RIBBON_ROW,
        Outcome::Defeat => RED_RIBBON_ROW,
    };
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
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                top: Val::Px(0.0),
                bottom: Val::Px(0.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: Val::Px(4.0),
                ..default()
            },
            BackgroundColor(SHADE_COLOR),
            GlobalZIndex(20),
        ))
        .with_children(|screen| {
            screen
                .spawn(Node {
                    height: Val::Px(RIBBON_HEIGHT),
                    min_width: Val::Px(520.0),
                    padding: UiRect::axes(Val::Px(RIBBON_HEIGHT), Val::Px(0.0)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|ribbon| {
                    spawn_ribbon(ribbon, &ribbons, ribbon_row);
                    ribbon.spawn(text(end_title(outcome), 52.0, LIGHT_TEXT));
                });
            screen
                .spawn(Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(14.0),
                    padding: UiRect::axes(Val::Px(56.0), Val::Px(44.0)),
                    ..default()
                })
                .with_children(|panel| {
                    spawn_nine_slice(panel, &paper, PAPER_CORNER, false);
                    panel.spawn(text(end_subtitle(outcome, round), 24.0, INK_COLOR));
                    panel
                        .spawn(Node {
                            column_gap: Val::Px(48.0),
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
                            spawn_button(buttons, &blue, EndButton::PlayAgain, "Jogar de novo");
                            spawn_button(buttons, &red, EndButton::Quit, "Sair");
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
                        min_width: Val::Px(280.0),
                        justify_content: JustifyContent::SpaceBetween,
                        column_gap: Val::Px(16.0),
                        ..default()
                    })
                    .with_children(|row| {
                        row.spawn(text(*label, 20.0, INK_COLOR));
                        row.spawn(text(value.clone(), 20.0, VALUE_COLOR));
                    });
            }
        });
}

fn spawn_button(
    parent: &mut ChildSpawnerCommands,
    image: &Handle<Image>,
    action: EndButton,
    label: &str,
) {
    parent
        .spawn((
            Button,
            Hovered::default(),
            action,
            Node {
                min_width: Val::Px(210.0),
                height: Val::Px(60.0),
                padding: UiRect::axes(Val::Px(28.0), Val::Px(0.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
        ))
        .with_children(|button| {
            spawn_nine_slice(button, image, BUTTON_CORNER, true);
            button.spawn(text(label, 22.0, LIGHT_TEXT));
        });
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

fn light_hovered_buttons(
    buttons: Query<(&Hovered, &Children), (With<EndButton>, Changed<Hovered>)>,
    mut skins: Query<&mut ImageNode, With<ButtonSkin>>,
) {
    for (hovered, children) in &buttons {
        let tint = if hovered.get() {
            HOVER_TINT
        } else {
            Color::WHITE
        };
        for child in children.iter() {
            if let Ok(mut image) = skins.get_mut(child) {
                image.color = tint;
            }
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
