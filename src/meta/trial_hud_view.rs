use bevy::prelude::*;

use crate::cards::decrees::Decrees;
use crate::cards::run_rules::{CardTally, RunRules, day_rules};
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

pub fn cards_left_label(left: u32) -> String {
    match left {
        0 => "nenhuma carta hoje".to_string(),
        1 => "mais 1 carta hoje".to_string(),
        left => format!("mais {left} cartas hoje"),
    }
}

pub fn badge_label(
    trial: Trial,
    phase: RunPhase,
    gold: u32,
    rules: &RunRules,
    balance: &TrialBalance,
) -> String {
    if let Some(left) = rules.plays_left.filter(|_| phase == RunPhase::Planning) {
        return format!("{}: {}", trial.name(), cards_left_label(left));
    }
    if rules.surcharge > 0 && phase == RunPhase::Planning {
        return format!("{}: cartas +{}", trial.name(), rules.surcharge);
    }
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
    tally: Res<CardTally>,
    decrees: Res<Decrees>,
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
    let rules = day_rules(&loadout, *tally, &decrees, &balance);
    for mut label in &mut labels {
        let wanted = badge_label(trial, *phase.get(), treasury.gold, &rules, &balance.trials);
        set_text(&mut label, wanted);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_weight_of_gold_shows_the_limit_only_in_battle() {
        let balance = TrialBalance::default();
        let label =
            |trial, phase, gold| badge_label(trial, phase, gold, &RunRules::STANDARD, &balance);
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

    #[test]
    fn the_card_trials_show_their_counts_in_the_planning() {
        let label =
            |trial, phase, rules| badge_label(trial, phase, 0, &rules, &TrialBalance::default());
        let left = |left| RunRules {
            plays_left: Some(left),
            ..RunRules::STANDARD
        };
        let hand = |cards| label(Trial::SingleHand, RunPhase::Planning, left(cards));
        assert_eq!(hand(2), "Mão única: mais 2 cartas hoje");
        assert_eq!(hand(1), "Mão única: mais 1 carta hoje");
        assert_eq!(hand(0), "Mão única: nenhuma carta hoje");
        let battle = label(Trial::SingleHand, RunPhase::Battle, left(1));
        assert_eq!(battle, "Mão única");
        let dearer = RunRules {
            surcharge: 4,
            ..RunRules::STANDARD
        };
        assert_eq!(
            label(Trial::Inflation, RunPhase::Planning, dearer),
            "Inflação: cartas +4"
        );
    }
}
