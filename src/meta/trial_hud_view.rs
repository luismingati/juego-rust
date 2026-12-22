use bevy::prelude::*;

use crate::core::balance::Balance;
use crate::economy::Treasury;
use crate::meta::crest_hud_view::attach_crest_badge;
use crate::meta::loadout::RunLoadout;
use crate::meta::trials::{Trial, TrialBalance, blow_limit};
use crate::rounds::RunPhase;
use crate::ui::hud::HudBadgeSlot;
use crate::ui::hud_note::HudNote;
use crate::ui::kit::{Icon, bold_text, icon, set_display, set_text};

pub struct TrialHudViewPlugin;

impl Plugin for TrialHudViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (attach_trial_badge, refresh_trial_badge)
                .chain()
                .after(attach_crest_badge),
        );
    }
}

#[derive(Component)]
struct TrialBadge;

#[derive(Component)]
struct TrialBadgeLabel;

const BADGE_ICON_SIZE: f32 = 26.0;
const BADGE_FONT_SIZE: f32 = 20.0;

pub fn badge_label(trial: Trial, phase: RunPhase, gold: u32, balance: &TrialBalance) -> String {
    match blow_limit(Some(trial), gold, balance) {
        Some(limit) if phase == RunPhase::Battle => {
            format!("{}: até {limit} por golpe", trial.name())
        }
        _ => trial.name().to_string(),
    }
}

pub fn attach_trial_badge(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    slots: Query<Entity, Added<HudBadgeSlot>>,
) {
    for slot in &slots {
        commands.entity(slot).with_children(|slot| {
            slot.spawn((
                Name::new("TrialBadge"),
                TrialBadge,
                HudNote::default(),
                Node {
                    display: Display::None,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(6.0),
                    margin: UiRect::left(Val::Px(16.0)),
                    ..default()
                },
            ))
            .with_children(|badge| {
                badge.spawn(icon(&asset_server, Icon::Sword, BADGE_ICON_SIZE));
                badge.spawn((TrialBadgeLabel, bold_text("", BADGE_FONT_SIZE)));
            });
        });
    }
}

fn refresh_trial_badge(
    loadout: Res<RunLoadout>,
    balance: Res<Balance>,
    treasury: Res<Treasury>,
    phase: Res<State<RunPhase>>,
    mut badges: Query<(&mut Node, &mut HudNote), With<TrialBadge>>,
    mut labels: Query<&mut Text, With<TrialBadgeLabel>>,
) {
    for (mut node, mut note) in &mut badges {
        set_display(&mut node, loadout.trial.is_some());
        if let Some(trial) = loadout.trial {
            note.set_if_neq(HudNote {
                title: format!("Provação · {}", trial.name()),
                rule: trial.rule(&balance.trials),
            });
        }
    }
    let Some(trial) = loadout.trial else {
        return;
    };
    for mut label in &mut labels {
        let wanted = badge_label(trial, *phase.get(), treasury.gold, &balance.trials);
        set_text(&mut label, wanted);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_weight_of_gold_shows_the_limit_only_in_battle() {
        let balance = TrialBalance::default();
        let label = |trial, phase, gold| badge_label(trial, phase, gold, &balance);
        assert_eq!(
            label(Trial::GoldWeight, RunPhase::Battle, 45),
            "Peso do ouro: até 45 por golpe"
        );
        assert_eq!(
            label(Trial::GoldWeight, RunPhase::Battle, 3),
            "Peso do ouro: até 10 por golpe"
        );
        assert_eq!(
            label(Trial::GoldWeight, RunPhase::Planning, 45),
            "Peso do ouro"
        );
        assert_eq!(label(Trial::Lawless, RunPhase::Battle, 45), "Sem lei");
    }
}
