use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use crate::board::view::level_label;
use crate::buildings::BuildingKind;
use crate::economy::bounty::RoundGold;
use crate::rounds::battle_report::{Fighter, ReportLine, Tally};
use crate::rounds::{RoundState, RunPhase};
use crate::ui::kit::{
    ALERT_INK, CREAM, INK, MUTED_INK, Skin, Tone, kit_button, set_display, set_text, skin_image,
    text,
};
use crate::ui::pointer::BlocksWorldPointer;

pub struct SpoilsDrawerPlugin;

impl Plugin for SpoilsDrawerPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(press_toggle)
            .add_systems(Update, show_open_drawer.run_if(in_state(RunPhase::Spoils)));
    }
}

#[derive(Component)]
struct DrawerToggle;

#[derive(Component)]
struct DrawerToggleLabel;

#[derive(Component)]
struct Drawer;

pub const SCREEN_MARGIN: f32 = 20.0;
const BAR_HEIGHT: f32 = 78.0;
const BAR_TOP: f32 = 8.0;
pub const BELOW_BAR: f32 = BAR_TOP + BAR_HEIGHT + 6.0;
const VALUE_INK: Color = Color::srgb(0.45, 0.22, 0.08);
const TITLE_SIZE: f32 = 17.0;
const GOLD_COLUMN_WIDTH: f32 = 290.0;
const REPORT_COLUMN_WIDTH: f32 = 390.0;
const REPORT_HEIGHT: f32 = 480.0;
const REPORT_CELLS: [f32; 3] = [220.0, 80.0, 70.0];
const TOP_SOURCES: usize = 3;

pub fn gold_sources(gold: &RoundGold, pays_interest: bool) -> Vec<(&'static str, u32)> {
    [
        ("Renda", gold.income, true),
        ("Mercado", gold.market, false),
        ("Abates", gold.from_kills, true),
        ("Juros", gold.interest, pays_interest),
        ("Prêmio", gold.reward, false),
        ("Pensão", gold.pension, false),
        ("Selos Dourados", gold.golden, false),
    ]
    .into_iter()
    .filter(|(_, amount, always)| *always || *amount > 0)
    .map(|(label, amount, _)| (label, amount))
    .collect()
}

pub fn top_sources(gold: &RoundGold) -> Vec<(&'static str, u32)> {
    let mut sources = gold_sources(gold, true);
    sources.retain(|(_, amount)| *amount > 0);
    sources.sort_by_key(|(_, amount)| std::cmp::Reverse(*amount));
    sources.truncate(TOP_SOURCES);
    sources
}

fn sources_label(sources: &[(&'static str, u32)]) -> String {
    sources
        .iter()
        .map(|(label, amount)| format!("{label} +{amount}"))
        .collect::<Vec<_>>()
        .join(", ")
}

pub fn best_line(lines: &[ReportLine]) -> Option<&ReportLine> {
    lines.iter().find(|line| line.tally != Tally::default())
}

fn fighter_name(fighter: Fighter) -> String {
    match fighter {
        Fighter::Castle => BuildingKind::Castle.name().to_string(),
        Fighter::Construction(construction) => match level_label(construction.level) {
            Some(level) => format!("{} {level}", construction.kind.name()),
            None => construction.kind.name().to_string(),
        },
    }
}

pub fn best_label(lines: &[ReportLine]) -> String {
    match best_line(lines) {
        Some(line) => {
            let kills = match line.tally.kills {
                1 => "1 abate".to_string(),
                kills => format!("{kills} abates"),
            };
            format!("Melhor: {}, {kills}", fighter_name(line.fighter))
        }
        None => "Nenhuma construção lutou".to_string(),
    }
}

pub fn leased_line(gold: &RoundGold) -> Option<String> {
    (gold.leased > 0).then(|| format!("−{}", gold.leased))
}

pub fn leak_line(leak: f32) -> Option<String> {
    (leak > 0.0).then(|| format!("Vazamento: o castelo perdeu {}", leak.round() as u32))
}

pub fn report_row(line: &ReportLine) -> [String; 3] {
    [
        fighter_name(line.fighter),
        format!("{}", line.tally.damage.round() as u32),
        line.tally.kills.to_string(),
    ]
}

fn toggle_label(open: bool) -> &'static str {
    if open { "Fechar" } else { "Ver tudo" }
}

pub fn spawn_result_bar(
    parent: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    gold: &RoundGold,
    lines: &[ReportLine],
    losses: &[String],
) {
    parent
        .spawn((
            Name::new("SpoilsBar"),
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(BAR_TOP),
                left: Val::Px(SCREEN_MARGIN),
                right: Val::Px(SCREEN_MARGIN),
                height: Val::Px(BAR_HEIGHT),
                align_items: AlignItems::Center,
                column_gap: Val::Px(28.0),
                padding: UiRect::horizontal(Val::Px(32.0)),
                ..default()
            },
            skin_image(asset_server, Skin::Paper),
        ))
        .with_children(|bar| {
            bar.spawn(text(format!("+{} de ouro", gold.total()), 28.0, INK));
            bar.spawn(Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                row_gap: Val::Px(2.0),
                ..default()
            })
            .with_children(|facts| {
                facts
                    .spawn(Node {
                        column_gap: Val::Px(28.0),
                        ..default()
                    })
                    .with_children(|row| {
                        row.spawn(text(sources_label(&top_sources(gold)), 17.0, VALUE_INK));
                        row.spawn(text(best_label(lines), 17.0, INK));
                    });
                facts
                    .spawn(Node {
                        column_gap: Val::Px(28.0),
                        ..default()
                    })
                    .with_children(|row| {
                        for loss in losses {
                            row.spawn(text(loss.clone(), 16.0, ALERT_INK));
                        }
                    });
            });
            bar.spawn((
                DrawerToggle,
                kit_button(asset_server, Tone::Blue),
                Node {
                    width: Val::Px(150.0),
                    height: Val::Px(50.0),
                    flex_shrink: 0.0,
                    padding: UiRect::bottom(Val::Px(6.0)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
            ))
            .with_child((DrawerToggleLabel, text(toggle_label(false), 19.0, CREAM)));
        });
}

pub fn spawn_drawer(
    parent: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    gold: &RoundGold,
    pays_interest: bool,
    lines: &[ReportLine],
    losses: &[String],
) {
    parent
        .spawn((
            Name::new("SpoilsDrawer"),
            Drawer,
            BlocksWorldPointer,
            Hovered::default(),
            Node {
                display: Display::None,
                position_type: PositionType::Absolute,
                top: Val::Px(BELOW_BAR),
                left: Val::Px(SCREEN_MARGIN),
                right: Val::Px(SCREEN_MARGIN),
                bottom: Val::Px(BAR_TOP),
                column_gap: Val::Px(70.0),
                padding: UiRect::axes(Val::Px(48.0), Val::Px(40.0)),
                ..default()
            },
            skin_image(asset_server, Skin::Paper),
            ZIndex(1),
        ))
        .with_children(|drawer| {
            spawn_gold_column(drawer, gold, pays_interest, losses);
            spawn_report_column(drawer, lines);
        });
}

fn spawn_gold_column(
    parent: &mut ChildSpawnerCommands,
    gold: &RoundGold,
    pays_interest: bool,
    losses: &[String],
) {
    parent
        .spawn(Node {
            width: Val::Px(GOLD_COLUMN_WIDTH),
            flex_shrink: 0.0,
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(4.0),
            ..default()
        })
        .with_children(|column| {
            column.spawn(text("OURO DO DIA", TITLE_SIZE, ALERT_INK));
            for (label, amount) in gold_sources(gold, pays_interest) {
                spawn_gold_line(column, label, format!("+{amount}"), MUTED_INK);
            }
            spawn_gold_line(column, "Total", format!("+{} de ouro", gold.total()), INK);
            if let Some(leased) = leased_line(gold) {
                spawn_gold_line(column, "Arrendadas", leased, ALERT_INK);
            }
            for loss in losses {
                column.spawn(text(loss.clone(), 16.0, ALERT_INK));
            }
        });
}

fn spawn_gold_line(parent: &mut ChildSpawnerCommands, label: &str, value: String, ink: Color) {
    parent
        .spawn(Node {
            justify_content: JustifyContent::SpaceBetween,
            ..default()
        })
        .with_children(|row| {
            row.spawn(text(label, 19.0, ink));
            row.spawn(text(value, 19.0, VALUE_INK));
        });
}

fn spawn_report_column(parent: &mut ChildSpawnerCommands, lines: &[ReportLine]) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(4.0),
            ..default()
        })
        .with_children(|report| {
            report.spawn(text("RELATÓRIO DA BATALHA", TITLE_SIZE, ALERT_INK));
            if lines.is_empty() {
                report.spawn(text("Nenhuma construção lutou", 16.0, MUTED_INK));
                return;
            }
            report
                .spawn(Node {
                    flex_direction: FlexDirection::Column,
                    flex_wrap: FlexWrap::Wrap,
                    align_content: AlignContent::FlexStart,
                    height: Val::Px(REPORT_HEIGHT),
                    column_gap: Val::Px(20.0),
                    row_gap: Val::Px(5.0),
                    ..default()
                })
                .with_children(|table| {
                    let header = ["Construção".into(), "Dano".into(), "Abates".into()];
                    spawn_report_row(table, &header, MUTED_INK);
                    for line in lines {
                        spawn_report_row(table, &report_row(line), INK);
                    }
                });
        });
}

fn spawn_report_row(parent: &mut ChildSpawnerCommands, cells: &[String; 3], ink: Color) {
    parent
        .spawn(Node {
            width: Val::Px(REPORT_COLUMN_WIDTH),
            ..default()
        })
        .with_children(|row| {
            for (cell, width) in cells.iter().zip(REPORT_CELLS) {
                row.spawn((
                    Node {
                        width: Val::Px(width),
                        ..default()
                    },
                    children![text(cell.clone(), 17.0, ink)],
                ));
            }
        });
}

fn press_toggle(
    activate: On<Activate>,
    toggles: Query<(), With<DrawerToggle>>,
    mut round: ResMut<RoundState>,
) {
    if toggles.contains(activate.event().entity) {
        round.report_open = !round.report_open;
    }
}

fn show_open_drawer(
    round: Res<RoundState>,
    mut drawers: Query<&mut Node, With<Drawer>>,
    mut labels: Query<&mut Text, With<DrawerToggleLabel>>,
) {
    for mut node in &mut drawers {
        set_display(&mut node, round.report_open);
    }
    for mut label in &mut labels {
        set_text(&mut label, toggle_label(round.report_open));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::{Construction, ConstructionKind, Lot};
    use crate::rounds::battle_report::ReportSource;

    fn line(kind: ConstructionKind, level: u8, damage: f32, kills: u32) -> ReportLine {
        ReportLine {
            source: Lot::new(0, 0).into(),
            fighter: Fighter::Construction(Construction::at_level(kind, level)),
            tally: Tally { damage, kills },
        }
    }

    #[test]
    fn gold_by_source_hides_market_and_reward_until_they_pay() {
        let gold = RoundGold {
            income: 40,
            from_kills: 12,
            ..default()
        };
        assert_eq!(
            gold_sources(&gold, true),
            [("Renda", 40), ("Abates", 12), ("Juros", 0)]
        );
        assert_eq!(gold_sources(&gold, false), [("Renda", 40), ("Abates", 12)]);
        let labels: Vec<&str> = gold_sources(
            &RoundGold {
                market: 30,
                reward: 24,
                pension: 3,
                golden: 5,
                ..gold
            },
            true,
        )
        .iter()
        .map(|(label, _)| *label)
        .collect();
        assert_eq!(
            labels,
            [
                "Renda",
                "Mercado",
                "Abates",
                "Juros",
                "Prêmio",
                "Pensão",
                "Selos Dourados"
            ]
        );
    }

    #[test]
    fn the_bar_names_the_three_biggest_sources() {
        let gold = RoundGold {
            income: 40,
            market: 45,
            from_kills: 131,
            interest: 5,
            reward: 24,
            ..default()
        };
        let top = top_sources(&gold);
        assert_eq!(top, [("Abates", 131), ("Mercado", 45), ("Renda", 40)]);
        assert_eq!(sources_label(&top), "Abates +131, Mercado +45, Renda +40");
        let poor = RoundGold {
            income: 40,
            ..default()
        };
        assert_eq!(top_sources(&poor), [("Renda", 40)]);
        assert!(top_sources(&RoundGold::default()).is_empty());
    }

    #[test]
    fn the_best_building_is_the_first_that_fought() {
        let lines = [
            line(ConstructionKind::Barracks, 5, 900.0, 14),
            line(ConstructionKind::Archery, 1, 300.0, 20),
        ];
        assert_eq!(best_line(&lines), Some(&lines[0]));
        assert_eq!(best_label(&lines), "Melhor: Quartel V, 14 abates");
        let one = [line(ConstructionKind::Archery, 1, 30.0, 1)];
        assert!(best_label(&one).ends_with(", 1 abate"));
        let idle = [line(ConstructionKind::Barracks, 1, 0.0, 0)];
        assert_eq!(best_line(&idle), None);
        assert_eq!(best_label(&idle), "Nenhuma construção lutou");
        assert_eq!(best_label(&[]), "Nenhuma construção lutou");
    }

    #[test]
    fn report_row_names_the_level_and_rounds_the_damage() {
        let archery = line(ConstructionKind::Archery, 2, 123.6, 4);
        assert_eq!(report_row(&archery), ["Arquearia II", "124", "4"]);
        let castle = ReportLine {
            source: ReportSource::Castle,
            fighter: Fighter::Castle,
            ..archery
        };
        assert_eq!(report_row(&castle)[0], "Castelo");
    }

    #[test]
    fn the_leased_fee_has_its_own_line_and_stays_out_of_the_sources() {
        let gold = RoundGold {
            leased: 10,
            ..default()
        };
        assert_eq!(leased_line(&gold).as_deref(), Some("−10"));
        assert_eq!(leased_line(&RoundGold::default()), None);
        assert!(top_sources(&gold).is_empty());
    }

    #[test]
    fn leak_line_only_when_the_castle_was_hit() {
        assert_eq!(leak_line(0.0), None);
        assert_eq!(
            leak_line(149.6).as_deref(),
            Some("Vazamento: o castelo perdeu 150")
        );
    }
}
