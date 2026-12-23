use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button};

use crate::board::Board;
use crate::cards::decrees::Decrees;
use crate::core::balance::Balance;
use crate::economy::Treasury;
use crate::economy::interest::{InterestCap, InterestForecast, round_interest};
use crate::meta::loadout::RunLoadout;
use crate::rounds::run_effects::RunEffects;
use crate::rounds::{PauseState, RoundState, RunPhase};
use crate::ui::hud_note::HudNote;
use crate::ui::kit::{Icon, Skin, bold_text, icon, set_text, skin_image_scaled};
use crate::ui::pointer::BlocksWorldPointer;

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(press_pause_button)
            .add_systems(Startup, spawn_resource_bar)
            .add_systems(Update, (update_resource_bar, update_lineage_label));
    }
}

#[derive(Component)]
struct GoldLabel;

#[derive(Component)]
struct LineageBadge;

#[derive(Component)]
struct LineageLabel;

#[derive(Component)]
pub struct HudBadgeSlot;

#[derive(Component)]
struct PauseButton;

pub const TOP_BAR_HEIGHT: f32 = 50.0;
const FONT_SIZE: f32 = 22.0;
const ICON_SIZE: f32 = 30.0;
const TOP_BAR_CORNER_SCALE: f32 = 0.22;

fn spawn_resource_bar(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands
        .spawn((
            Name::new("ResourceBar"),
            BlocksWorldPointer,
            Hovered::default(),
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(0.0),
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                height: Val::Px(TOP_BAR_HEIGHT),
                padding: UiRect::new(Val::Px(18.0), Val::Px(14.0), Val::Px(4.0), Val::Px(8.0)),
                column_gap: Val::Px(22.0),
                align_items: AlignItems::Center,
                ..default()
            },
            skin_image_scaled(&asset_server, Skin::Wood, TOP_BAR_CORNER_SCALE),
        ))
        .with_children(|bar| {
            bar.spawn(Node {
                align_items: AlignItems::Center,
                column_gap: Val::Px(6.0),
                ..default()
            })
            .with_children(|item| {
                item.spawn(icon(&asset_server, Icon::Gold, ICON_SIZE));
                item.spawn((GoldLabel, bold_text("0", FONT_SIZE)));
            });
            bar.spawn((LineageBadge, HudNote::default(), Node::default()))
                .with_child((LineageLabel, bold_text("", FONT_SIZE)));
            bar.spawn((
                HudBadgeSlot,
                Node {
                    align_items: AlignItems::Center,
                    ..default()
                },
            ));
            bar.spawn((
                PauseButton,
                Button,
                Hovered::default(),
                Node {
                    margin: UiRect::left(Val::Auto),
                    ..default()
                },
            ))
            .with_child(icon(&asset_server, Icon::Gear, ICON_SIZE));
        });
}

fn press_pause_button(
    activate: On<Activate>,
    buttons: Query<(), With<PauseButton>>,
    phase: Res<State<RunPhase>>,
    mut pause: ResMut<NextState<PauseState>>,
) {
    if buttons.contains(activate.event().entity) && phase.get().pausable() {
        pause.set(PauseState::Paused);
    }
}

pub fn gold_label(gold: u32, forecast: InterestForecast) -> String {
    let interest = forecast.amount;
    match forecast.ceiling {
        InterestCap::Limit(0) => format!("{gold} (sem Juros)"),
        InterestCap::Limit(limit) => format!("{gold} (+{interest}/{limit})"),
        InterestCap::NoLimit => format!("{gold} (+{interest}, sem teto)"),
        InterestCap::NoInterest => gold.to_string(),
    }
}

fn update_resource_bar(
    treasury: Res<Treasury>,
    balance: Res<Balance>,
    decrees: Res<Decrees>,
    loadout: Res<RunLoadout>,
    board: Res<Board>,
    round: Res<RoundState>,
    effects: Res<RunEffects>,
    mut labels: Query<&mut Text, With<GoldLabel>>,
) {
    let forecast = round_interest(
        treasury.gold,
        round.round,
        &decrees,
        &board,
        &loadout,
        &effects,
        &balance,
    );
    let wanted = gold_label(treasury.gold, forecast);
    for mut text in &mut labels {
        if text.0 != wanted {
            text.0 = wanted.clone();
        }
    }
}

fn update_lineage_label(
    loadout: Res<RunLoadout>,
    balance: Res<Balance>,
    mut labels: Query<&mut Text, With<LineageLabel>>,
    mut badges: Query<&mut HudNote, With<LineageBadge>>,
) {
    let rule = loadout.rule();
    for mut label in &mut labels {
        set_text(&mut label, rule.label());
    }
    for mut note in &mut badges {
        note.set_if_neq(HudNote {
            title: rule.label(),
            rule: rule.describe(&balance.lineages),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gold_label_shows_the_expected_interest_and_the_cap_of_the_round() {
        let capped = |amount, limit| InterestForecast {
            amount,
            ceiling: InterestCap::Limit(limit),
        };
        assert_eq!(gold_label(120, capped(6, 6)), "120 (+6/6)");
        assert_eq!(gold_label(47, capped(4, 15)), "47 (+4/15)");
        assert_eq!(gold_label(7, capped(0, 6)), "7 (+0/6)");
    }

    #[test]
    fn gold_label_says_there_is_no_cap_with_the_kings_treasure() {
        let forecast = InterestForecast {
            amount: 62,
            ceiling: InterestCap::NoLimit,
        };
        assert_eq!(gold_label(620, forecast), "620 (+62, sem teto)");
    }

    #[test]
    fn a_house_without_interest_shows_only_the_gold() {
        let forecast = InterestForecast {
            amount: 0,
            ceiling: InterestCap::NoInterest,
        };
        assert_eq!(gold_label(620, forecast), "620");
    }
}
