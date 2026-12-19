use bevy::picking::hover::Hovered;
use bevy::prelude::*;

use crate::economy::upkeep::{RoundSummary, SummaryClock};
use crate::rounds::RoundEndStep;
use crate::ui::command_bar::BlocksWorldPointer;
use crate::ui::kit::{
    INK, Icon, MUTED_INK, SHADE, Skin, Tint, bold_text, centered_text, full_screen_shade, icon,
    set_display, set_text, skin_image,
};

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
    Heading(usize),
    Body(usize),
    Countdown,
}

const CARD_COUNT: usize = 3;
const CARD_SIZE: Vec2 = Vec2::new(220.0, 170.0);
const CARD_ICONS: [Icon; CARD_COUNT] = [Icon::Sword, Icon::Shield, Icon::Meat];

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

pub fn countdown_label(secs: f32) -> String {
    format!("As cartas aparecem em {} s…", secs.max(0.0).ceil() as u32)
}

fn spawn_summary_overlay(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands
        .spawn((
            Name::new("SummaryOverlay"),
            SummaryOverlay,
            BlocksWorldPointer,
            Hovered::default(),
            Node {
                row_gap: Val::Px(16.0),
                ..full_screen_shade()
            },
            BackgroundColor(SHADE),
            GlobalZIndex(9),
        ))
        .with_children(|overlay| {
            overlay
                .spawn((
                    Node {
                        width: Val::Px(520.0),
                        height: Val::Px(64.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        padding: UiRect::bottom(Val::Px(10.0)),
                        ..default()
                    },
                    skin_image(&asset_server, Skin::Ribbon(Tint::Blue)),
                ))
                .with_child((SummaryText::Title, bold_text("", 28.0)));
            overlay
                .spawn(Node {
                    column_gap: Val::Px(14.0),
                    ..default()
                })
                .with_children(|row| {
                    for (index, card_icon) in CARD_ICONS.into_iter().enumerate() {
                        row.spawn((
                            Node {
                                width: Val::Px(CARD_SIZE.x),
                                height: Val::Px(CARD_SIZE.y),
                                flex_direction: FlexDirection::Column,
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                row_gap: Val::Px(4.0),
                                padding: UiRect::all(Val::Px(18.0)),
                                ..default()
                            },
                            skin_image(&asset_server, Skin::Paper),
                        ))
                        .with_children(|card| {
                            card.spawn(icon(&asset_server, card_icon, 44.0));
                            card.spawn((SummaryText::Heading(index), centered_text("", 20.0, INK)));
                            card.spawn((
                                SummaryText::Body(index),
                                centered_text("", 15.0, MUTED_INK),
                            ));
                        });
                    }
                });
            overlay.spawn((SummaryText::Countdown, bold_text("", 16.0)));
        });
}

fn refresh_summary(
    step: Option<Res<State<RoundEndStep>>>,
    summary: Res<RoundSummary>,
    clock: Res<SummaryClock>,
    mut overlay: Single<&mut Node, With<SummaryOverlay>>,
    mut texts: Query<(&mut Text, &SummaryText)>,
) {
    let shown = step.is_some_and(|step| *step.get() == RoundEndStep::Summary);
    set_display(&mut overlay, shown);
    if !shown {
        return;
    }
    let cards = summary_cards(&summary);
    for (mut text, slot) in &mut texts {
        let content = match slot {
            SummaryText::Title => summary_title(summary.round),
            SummaryText::Heading(index) => card_heading(&cards[*index]).to_owned(),
            SummaryText::Body(index) => card_body(&cards[*index]).to_owned(),
            SummaryText::Countdown => countdown_label(clock.left),
        };
        set_text(&mut text, content);
    }
}

fn card_heading(card: &str) -> &str {
    card.split_once('\n').map_or(card, |(head, _)| head)
}

fn card_body(card: &str) -> &str {
    card.split_once('\n').map_or("", |(_, body)| body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn countdown_rounds_up_the_seconds_left() {
        assert_eq!(countdown_label(2.2), "As cartas aparecem em 3 s…");
        assert_eq!(countdown_label(-1.0), "As cartas aparecem em 0 s…");
    }

    #[test]
    fn card_text_splits_heading_from_body() {
        assert_eq!(card_heading("Castelo\n-3 de vida"), "Castelo");
        assert_eq!(card_body("Castelo\n-3 de vida"), "-3 de vida");
        assert_eq!(card_body("Castelo"), "");
    }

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
