use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button};

use crate::board::Board;
use crate::board::refinements::refined_interest_cap;
use crate::cards::decrees::{Decrees, interest_cap};
use crate::core::balance::Balance;
use crate::economy::Treasury;
use crate::meta::loadout::RunLoadout;
use crate::meta::relics::loadout_effects;
use crate::rounds::{PauseState, RunPhase, treasure_interest_cap};
use crate::ui::kit::{Icon, Skin, bold_text, icon, skin_image_scaled};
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
            bar.spawn((LineageLabel, bold_text("", FONT_SIZE)));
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
    if buttons.contains(activate.event().entity)
        && !matches!(
            phase.get(),
            RunPhase::Council | RunPhase::Victory | RunPhase::Defeat
        )
    {
        pause.set(PauseState::Paused);
    }
}

pub fn gold_label(gold: u32, interest: u32) -> String {
    if interest == 0 {
        gold.to_string()
    } else {
        format!("{gold} (+{interest})")
    }
}

fn update_resource_bar(
    treasury: Res<Treasury>,
    balance: Res<Balance>,
    decrees: Res<Decrees>,
    loadout: Res<RunLoadout>,
    board: Res<Board>,
    mut labels: Query<&mut Text, With<GoldLabel>>,
) {
    let cap = treasure_interest_cap(
        &board,
        interest_cap(&decrees, &balance.decrees)
            + loadout.lineage.interest_cap_bonus(&balance.lineages)
            + refined_interest_cap(&board, &balance.board.refinements),
    );
    let expected = loadout_effects(&loadout, &balance).interest(
        treasury.gold,
        balance.rounds.interest_step,
        cap,
    );
    let wanted = gold_label(treasury.gold, expected);
    for mut text in &mut labels {
        if text.0 != wanted {
            text.0 = wanted.clone();
        }
    }
}

fn update_lineage_label(
    loadout: Res<RunLoadout>,
    mut labels: Query<&mut Text, With<LineageLabel>>,
) {
    let wanted = loadout.lineage.name();
    for mut text in &mut labels {
        if text.0 != wanted {
            text.0 = wanted.to_string();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gold_label_shows_the_expected_interest() {
        assert_eq!(gold_label(120, 5), "120 (+5)");
        assert_eq!(gold_label(7, 0), "7");
    }
}
