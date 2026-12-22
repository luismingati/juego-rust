use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use crate::cards::decrees::Decrees;
use crate::meta::crests::crest_name;
use crate::meta::feats::{Feat, FeatLine, RunFeats, feat_lines};
use crate::meta::loadout::RunLoadout;
use crate::meta::profile::{Profile, record_label, record_run_end};
use crate::meta::tribute::Tribute;
use crate::meta::tribute_view::TributeSlot;
use crate::meta::victory_news::VictoryNews;
use crate::rounds::calendar::BossHistory;
use crate::rounds::reign::{EndReign, KeepReigning};
use crate::rounds::restart::RestartRun;
use crate::rounds::run_stats::{RunStats, TopDamage, format_play_time};
use crate::rounds::{RoundState, RunPhase};
use crate::ui::kit::{
    CREAM, INK, KitButton, MUTED_INK, SHADE, Skin, Tint, Tone, bold_text, centered_text,
    full_screen_shade, kit_button, set_button_enabled, skin_image, skin_image_scaled, text,
};
use crate::ui::pointer::BlocksWorldPointer;

pub struct EndScreenPlugin;

impl Plugin for EndScreenPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(press_end_button)
            .add_systems(OnEnter(RunPhase::Victory), show_end_screen)
            .add_systems(
                OnEnter(RunPhase::Retired),
                show_end_screen.before(record_run_end),
            )
            .add_systems(
                OnEnter(RunPhase::Defeat),
                show_end_screen.before(record_run_end),
            )
            .add_systems(OnExit(RunPhase::Victory), hide_end_screen)
            .add_systems(OnExit(RunPhase::Retired), hide_end_screen)
            .add_systems(OnExit(RunPhase::Defeat), hide_end_screen)
            .add_systems(Update, hold_play_again_for_tribute);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Victory,
    Retired,
    ReignFell,
    Defeat,
}

#[derive(Component)]
struct EndScreen;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
enum EndButton {
    KeepReigning,
    EndReign,
    PlayAgain,
    Quit,
}

const RIBBON_SIZE: Vec2 = Vec2::new(480.0, 84.0);
const VALUE_INK: Color = Color::srgb(0.45, 0.22, 0.08);

const FEAT_WIDTH: f32 = 190.0;
const FEAT_CORNER_SCALE: f32 = 0.18;
const FEAT_PLATE: Color = Color::srgb(0.94, 0.9, 0.82);
const BEATEN_PLATE: Color = Color::srgb(1.0, 0.86, 0.45);
const BEATEN_INK: Color = Color::srgb(0.62, 0.24, 0.05);

const VICTORY_HINT: &str = "A Vitória já está gravada. Encerrar entrega o Tributo agora.";

pub fn end_outcome(phase: RunPhase, won: bool) -> Outcome {
    match (phase, won) {
        (RunPhase::Victory, _) => Outcome::Victory,
        (RunPhase::Retired, _) => Outcome::Retired,
        (_, true) => Outcome::ReignFell,
        (_, false) => Outcome::Defeat,
    }
}

pub fn end_title(outcome: Outcome) -> &'static str {
    match outcome {
        Outcome::Victory => "Vitória!",
        Outcome::Retired | Outcome::ReignFell => "Fim do reinado",
        Outcome::Defeat => "Derrota",
    }
}

pub fn end_subtitle(outcome: Outcome, round: u32) -> String {
    match outcome {
        Outcome::Victory => "O chefe caiu e o reino está salvo.".to_string(),
        Outcome::Retired => format!("Você venceu e encerrou o reinado no dia {round}."),
        Outcome::ReignFell => format!("Você venceu e reinou até o dia {round}."),
        Outcome::Defeat => format!("O castelo caiu no dia {round}."),
    }
}

pub fn top_damage_line(top: Option<TopDamage>) -> String {
    match top {
        Some(top) => format!(
            "{} nv. {} ({})",
            top.construction.kind.name(),
            top.construction.level,
            top.damage.round() as u32
        ),
        None => "nenhuma".to_string(),
    }
}

pub fn decree_line(decrees: &Decrees) -> String {
    let names: Vec<String> = decrees
        .active()
        .map(|(decree, count)| match count {
            1 => decree.name().to_string(),
            _ => format!("{} ×{count}", decree.name()),
        })
        .collect();
    if names.is_empty() {
        "nenhum".to_string()
    } else {
        names.join(" · ")
    }
}

pub fn stat_lines(stats: &RunStats, survived: u32) -> Vec<(&'static str, String)> {
    vec![
        ("Dias sobrevividos", survived.to_string()),
        ("Inimigos abatidos", stats.enemies_killed.to_string()),
        ("Ouro ganho", stats.gold_earned.to_string()),
        ("Maior nível", stats.highest_level.to_string()),
        ("Tempo de jogo", format_play_time(stats.play_secs)),
        ("Mais dano", top_damage_line(stats.top_damage)),
    ]
}

struct EndContext<'a> {
    outcome: Outcome,
    stats: &'a RunStats,
    decrees: &'a Decrees,
    run_line: Vec<String>,
    news: Vec<String>,
    round: RoundState,
    record: u32,
    feats: [FeatLine; Feat::COUNT],
}

fn show_end_screen(
    commands: Commands,
    asset_server: Res<AssetServer>,
    phase: Res<State<RunPhase>>,
    bosses: Res<BossHistory>,
    stats: Res<RunStats>,
    decrees: Res<Decrees>,
    round: Res<RoundState>,
    profile: Res<Profile>,
    loadout: Res<RunLoadout>,
    feats: Res<RunFeats>,
    news: Res<VictoryNews>,
) {
    let context = EndContext {
        outcome: end_outcome(*phase.get(), bosses.won()),
        stats: &stats,
        decrees: &decrees,
        run_line: run_line(&loadout),
        news: news.lines(),
        round: round.clone(),
        record: profile.best_round.max(round.round),
        feats: feat_lines(&feats.0, &profile.feats),
    };
    spawn_end_screen(commands, &asset_server, context);
}

fn hide_end_screen(mut commands: Commands, screens: Query<Entity, With<EndScreen>>) {
    for screen in &screens {
        commands.entity(screen).despawn();
    }
}

fn ribbon_tint(outcome: Outcome) -> Tint {
    match outcome {
        Outcome::Victory | Outcome::Retired | Outcome::ReignFell => Tint::Blue,
        Outcome::Defeat => Tint::Red,
    }
}

fn spawn_end_screen(mut commands: Commands, asset_server: &AssetServer, context: EndContext) {
    let EndContext {
        outcome,
        stats,
        decrees,
        run_line,
        news,
        round,
        record,
        feats,
    } = context;
    let run_is_over = outcome != Outcome::Victory;
    let lines = stat_lines(stats, round.survived);
    let decrees = decree_line(decrees);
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
                        margin: UiRect::bottom(Val::Px(-24.0)),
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
                        row_gap: Val::Px(8.0),
                        padding: UiRect::new(
                            Val::Px(48.0),
                            Val::Px(48.0),
                            Val::Px(34.0),
                            Val::Px(20.0),
                        ),
                        ..default()
                    },
                    skin_image(asset_server, Skin::Paper),
                ))
                .with_children(|panel| {
                    panel.spawn(centered_text(end_subtitle(outcome, round.round), 22.0, INK));
                    panel
                        .spawn(Node {
                            column_gap: Val::Px(44.0),
                            ..default()
                        })
                        .with_children(|columns| {
                            spawn_stat_column(columns, left);
                            spawn_stat_column(columns, right);
                        });
                    spawn_feats(panel, asset_server, &feats);
                    panel
                        .spawn(Node {
                            max_width: Val::Px(600.0),
                            column_gap: Val::Px(12.0),
                            ..default()
                        })
                        .with_children(|row| {
                            row.spawn(text("Decretos", 19.0, MUTED_INK));
                            row.spawn(text(decrees, 19.0, VALUE_INK));
                        });
                    panel
                        .spawn(Node {
                            column_gap: Val::Px(12.0),
                            ..default()
                        })
                        .with_children(|row| {
                            for (index, part) in run_line.into_iter().enumerate() {
                                if index > 0 {
                                    row.spawn(text("·", 19.0, MUTED_INK));
                                }
                                row.spawn(text(part, 19.0, VALUE_INK));
                            }
                            if run_is_over {
                                row.spawn(text("·", 19.0, MUTED_INK));
                                row.spawn(text("Recorde", 19.0, MUTED_INK));
                                row.spawn(text(record_label(record), 19.0, VALUE_INK));
                            }
                        });
                    if run_is_over {
                        panel.spawn((
                            TributeSlot,
                            Node {
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                        ));
                    } else {
                        spawn_news(panel, asset_server, news);
                        panel.spawn(centered_text(VICTORY_HINT, 17.0, MUTED_INK));
                    }
                    panel
                        .spawn(Node {
                            column_gap: Val::Px(24.0),
                            ..default()
                        })
                        .with_children(|buttons| {
                            for (action, tone, label) in end_buttons(run_is_over) {
                                spawn_button(buttons, asset_server, action, tone, label);
                            }
                        });
                });
        });
}

pub fn run_line(loadout: &RunLoadout) -> Vec<String> {
    let trial = loadout
        .trial
        .map(|trial| format!("Provação {}", trial.name()));
    let omen = loadout
        .omen
        .map(|omen| format!("Presságio {}", omen.name()));
    [loadout.rule().label(), crest_name(loadout.crest)]
        .into_iter()
        .chain(trial)
        .chain(omen)
        .collect()
}

fn spawn_news(panel: &mut ChildSpawnerCommands, asset_server: &AssetServer, news: Vec<String>) {
    if news.is_empty() {
        return;
    }
    let mut plate = skin_image_scaled(asset_server, Skin::Paper, FEAT_CORNER_SCALE);
    plate.color = BEATEN_PLATE;
    panel
        .spawn((
            Name::new("VictoryNews"),
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                padding: UiRect::axes(Val::Px(18.0), Val::Px(6.0)),
                ..default()
            },
            plate,
        ))
        .with_children(|plate| {
            for line in news {
                plate.spawn(text(line, 17.0, BEATEN_INK));
            }
        });
}

pub fn feat_note(line: &FeatLine) -> Option<&'static str> {
    line.beaten.then_some("novo!")
}

fn spawn_feats(panel: &mut ChildSpawnerCommands, asset_server: &AssetServer, feats: &[FeatLine]) {
    panel
        .spawn(Node {
            column_gap: Val::Px(12.0),
            align_items: AlignItems::Stretch,
            ..default()
        })
        .with_children(|row| {
            for line in feats {
                spawn_feat(row, asset_server, line);
            }
        });
}

fn spawn_feat(row: &mut ChildSpawnerCommands, asset_server: &AssetServer, line: &FeatLine) {
    let mut plate = skin_image_scaled(asset_server, Skin::Paper, FEAT_CORNER_SCALE);
    plate.color = if line.beaten {
        BEATEN_PLATE
    } else {
        FEAT_PLATE
    };
    row.spawn((
        Name::new(line.name),
        Node {
            min_width: Val::Px(FEAT_WIDTH),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            padding: UiRect::axes(Val::Px(10.0), Val::Px(5.0)),
            ..default()
        },
        plate,
    ))
    .with_children(|plate| {
        plate.spawn(text(line.name, 15.0, MUTED_INK));
        plate
            .spawn(Node {
                column_gap: Val::Px(8.0),
                align_items: AlignItems::Baseline,
                ..default()
            })
            .with_children(|row| {
                row.spawn(text(line.amount.clone(), 19.0, VALUE_INK));
                if let Some(note) = feat_note(line) {
                    row.spawn(text(note, 15.0, BEATEN_INK));
                }
            });
    });
}

fn end_buttons(run_is_over: bool) -> [(EndButton, Tone, &'static str); 2] {
    if run_is_over {
        [
            (EndButton::PlayAgain, Tone::Blue, "Jogar de novo"),
            (EndButton::Quit, Tone::Red, "Sair"),
        ]
    } else {
        [
            (EndButton::KeepReigning, Tone::Blue, "Continuar reinando"),
            (EndButton::EndReign, Tone::Red, "Encerrar"),
        ]
    }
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
                height: Val::Px(56.0),
                padding: UiRect::new(Val::Px(28.0), Val::Px(28.0), Val::Px(0.0), Val::Px(8.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
        ))
        .with_child(text(label, 22.0, CREAM));
}

fn hold_play_again_for_tribute(
    tribute: Res<Tribute>,
    mut buttons: Query<(&EndButton, &mut KitButton)>,
) {
    for (button, mut kit) in &mut buttons {
        if *button == EndButton::PlayAgain {
            set_button_enabled(&mut kit, !tribute.pending());
        }
    }
}

fn press_end_button(
    activate: On<Activate>,
    buttons: Query<&EndButton>,
    tribute: Res<Tribute>,
    mut keep_reigning: MessageWriter<KeepReigning>,
    mut end_reign: MessageWriter<EndReign>,
    mut restart: MessageWriter<RestartRun>,
    mut exit: MessageWriter<AppExit>,
) {
    let Ok(button) = buttons.get(activate.event().entity) else {
        return;
    };
    match button {
        EndButton::KeepReigning => {
            keep_reigning.write(KeepReigning);
        }
        EndButton::EndReign => {
            end_reign.write(EndReign);
        }
        EndButton::PlayAgain if tribute.pending() => {}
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

    use crate::board::{Construction, ConstructionKind};
    use crate::cards::decrees::Decree;
    use crate::meta::omens::Omen;

    #[test]
    fn the_run_line_names_the_omen_only_when_there_was_one() {
        let plain = RunLoadout::default();
        let marked = RunLoadout {
            omen: Some(Omen::Blindfold),
            ..default()
        };
        let mut wanted = run_line(&plain);
        wanted.push("Presságio Olhos vendados".to_string());
        assert_eq!(run_line(&marked), wanted);
    }

    #[test]
    fn titles_follow_the_outcome() {
        assert_eq!(end_title(Outcome::Victory), "Vitória!");
        assert_eq!(end_title(Outcome::Defeat), "Derrota");
        assert_eq!(end_subtitle(Outcome::Defeat, 7), "O castelo caiu no dia 7.");
    }

    #[test]
    fn falling_after_the_victory_still_tells_the_player_won() {
        let fell = end_outcome(RunPhase::Defeat, true);
        assert_eq!(end_title(fell), "Fim do reinado");
        assert_eq!(end_subtitle(fell, 23), "Você venceu e reinou até o dia 23.");
        assert_eq!(end_outcome(RunPhase::Defeat, false), Outcome::Defeat);
        assert_eq!(end_outcome(RunPhase::Victory, true), Outcome::Victory);
        let retired = end_outcome(RunPhase::Retired, true);
        assert!(end_subtitle(retired, 15).starts_with("Você venceu"));
    }

    #[test]
    fn stat_lines_show_every_run_statistic() {
        let stats = RunStats {
            enemies_killed: 42,
            gold_earned: 977,
            highest_level: 3,
            top_damage: Some(TopDamage {
                construction: Construction::at_level(ConstructionKind::Archery, 3),
                damage: 2340.4,
            }),
            play_secs: 754.0,
        };
        let lines = stat_lines(&stats, 6);
        let value = |label: &str| {
            lines
                .iter()
                .find(|(l, _)| *l == label)
                .map(|(_, v)| v.clone())
                .unwrap()
        };
        assert_eq!(lines.len(), 6);
        assert_eq!(value("Dias sobrevividos"), "6");
        assert_eq!(value("Inimigos abatidos"), "42");
        assert_eq!(value("Ouro ganho"), "977");
        assert_eq!(value("Maior nível"), "3");
        assert_eq!(value("Mais dano"), "Arquearia nv. 3 (2340)");
        assert_eq!(value("Tempo de jogo"), "12:34");
        assert_eq!(top_damage_line(None), "nenhuma");
    }

    #[test]
    fn decree_line_lists_active_decrees_with_their_stacks() {
        assert_eq!(decree_line(&Decrees::default()), "nenhum");
        let decrees =
            Decrees::with(&[Decree::Fury, Decree::ExplosiveDeath, Decree::ExplosiveDeath]);
        let line = decree_line(&decrees);
        assert!(line.contains(&format!("{} ×2", Decree::ExplosiveDeath.name())));
        assert!(line.contains(Decree::Fury.name()));
        assert!(line.contains(" · "));
    }
}
