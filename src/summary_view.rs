use bevy::picking::hover::Hovered;
use bevy::prelude::*;

use crate::command_bar::BlocksWorldPointer;
use crate::round::RoundEndStep;
use crate::upkeep::RoundSummary;

pub struct SummaryViewPlugin;

impl Plugin for SummaryViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_summary_overlay)
            .add_systems(Update, refresh_summary);
    }
}

#[derive(Component)]
struct SummaryOverlay;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
enum SummaryText {
    Title,
    Card(usize),
}

const SHADE_COLOR: Color = Color::srgba(0.0, 0.0, 0.0, 0.45);
const RIBBON_COLOR: Color = Color::srgb(0.2, 0.45, 0.62);
const RIBBON_TEXT_COLOR: Color = Color::srgb(0.98, 0.94, 0.84);
const PAPER_COLOR: Color = Color::srgb(0.93, 0.87, 0.74);
const PAPER_BORDER_COLOR: Color = Color::srgb(0.17, 0.15, 0.2);
const INK_COLOR: Color = Color::srgb(0.24, 0.17, 0.12);
const CARD_COUNT: usize = 3;
const CARD_WIDTH: f32 = 230.0;
const CARD_HEIGHT: f32 = 150.0;

pub fn summary_title(round: u32) -> String {
    format!("Rodada {round} concluída")
}

pub fn summary_cards(summary: &RoundSummary) -> [String; CARD_COUNT] {
    let kills = if summary.kills == 1 {
        "1 inimigo abatido".to_string()
    } else {
        format!("{} inimigos abatidos", summary.kills)
    };
    let hunger = match summary.starving {
        0 => "Todos alimentados".to_string(),
        1 => "1 unidade com Fome".to_string(),
        n => format!("{n} unidades com Fome"),
    };
    [
        format!("Abatidos\n{kills}\n+{} ouro", summary.gold_earned),
        format!(
            "Castelo\n-{} de vida",
            summary.castle_damage.max(0.0).round() as u32
        ),
        format!("Manutenção\n-{} carne\n{hunger}", summary.meat_spent),
    ]
}

fn spawn_summary_overlay(mut commands: Commands) {
    commands
        .spawn((
            Name::new("SummaryOverlay"),
            SummaryOverlay,
            BlocksWorldPointer,
            Hovered::default(),
            Node {
                display: Display::None,
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                top: Val::Px(0.0),
                bottom: Val::Px(0.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: Val::Px(24.0),
                ..default()
            },
            BackgroundColor(SHADE_COLOR),
            GlobalZIndex(9),
        ))
        .with_children(|overlay| {
            overlay
                .spawn((
                    Node {
                        padding: UiRect::axes(Val::Px(48.0), Val::Px(10.0)),
                        border: UiRect::all(Val::Px(3.0)),
                        border_radius: BorderRadius::all(Val::Px(6.0)),
                        ..default()
                    },
                    BorderColor::all(PAPER_BORDER_COLOR),
                    BackgroundColor(RIBBON_COLOR),
                ))
                .with_child((
                    SummaryText::Title,
                    Text::new(""),
                    TextFont::from_font_size(34.0),
                    TextColor(RIBBON_TEXT_COLOR),
                ));
            overlay
                .spawn(Node {
                    column_gap: Val::Px(20.0),
                    ..default()
                })
                .with_children(|row| {
                    for index in 0..CARD_COUNT {
                        row.spawn((
                            Node {
                                width: Val::Px(CARD_WIDTH),
                                height: Val::Px(CARD_HEIGHT),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                border: UiRect::all(Val::Px(3.0)),
                                border_radius: BorderRadius::all(Val::Px(8.0)),
                                ..default()
                            },
                            BorderColor::all(PAPER_BORDER_COLOR),
                            BackgroundColor(PAPER_COLOR),
                        ))
                        .with_child((
                            SummaryText::Card(index),
                            Text::new(""),
                            TextFont::from_font_size(20.0),
                            TextColor(INK_COLOR),
                            TextLayout::justify(Justify::Center),
                        ));
                    }
                });
        });
}

fn refresh_summary(
    step: Option<Res<State<RoundEndStep>>>,
    summary: Res<RoundSummary>,
    mut overlay: Single<&mut Node, With<SummaryOverlay>>,
    mut texts: Query<(&mut Text, &SummaryText)>,
) {
    let shown = step.is_some_and(|step| *step.get() == RoundEndStep::Summary);
    let wanted = if shown { Display::Flex } else { Display::None };
    if overlay.display != wanted {
        overlay.display = wanted;
    }
    if !shown {
        return;
    }
    let cards = summary_cards(&summary);
    for (mut text, slot) in &mut texts {
        let content = match slot {
            SummaryText::Title => summary_title(summary.round),
            SummaryText::Card(index) => cards[*index].clone(),
        };
        if text.0 != content {
            text.0 = content;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_names_the_finished_round() {
        assert_eq!(summary_title(4), "Rodada 4 concluída");
    }

    #[test]
    fn cards_show_the_round_numbers() {
        let summary = RoundSummary {
            round: 3,
            kills: 12,
            gold_earned: 35,
            castle_damage: 120.4,
            meat_spent: 6,
            starving: 2,
        };
        let cards = summary_cards(&summary);
        assert_eq!(cards[0], "Abatidos\n12 inimigos abatidos\n+35 ouro");
        assert_eq!(cards[1], "Castelo\n-120 de vida");
        assert_eq!(cards[2], "Manutenção\n-6 carne\n2 unidades com Fome");
    }

    #[test]
    fn cards_use_singular_and_well_fed_wording() {
        let summary = RoundSummary {
            kills: 1,
            ..default()
        };
        let cards = summary_cards(&summary);
        assert!(cards[0].contains("1 inimigo abatido\n"));
        assert!(cards[2].ends_with("Todos alimentados"));
    }
}
