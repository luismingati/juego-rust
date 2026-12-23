use bevy::prelude::*;

use crate::meta::crests::crest_name;
use crate::meta::loadout::RunLoadout;
use crate::meta::omens::Omen;
use crate::meta::profile::Profile;
use crate::meta::relics::relic_slots;
use crate::meta::trials::Trial;
use crate::rounds::RunPhase;
use crate::ui::kit::{INK, hint_plate, set_text, text};

pub struct RunSummaryPlugin;

impl Plugin for RunSummaryPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            refresh_run_summary.run_if(in_state(RunPhase::Council)),
        );
    }
}

#[derive(Component)]
struct RunSummary;

const SUMMARY_FONT_SIZE: f32 = 17.0;

fn trial_label(trial: Trial) -> String {
    format!("Provação {}", trial.name())
}

fn omen_label(omen: Omen) -> String {
    format!("Presságio {}", omen.name())
}

pub fn run_line(loadout: &RunLoadout) -> Vec<String> {
    [loadout.rule().label(), crest_name(loadout.crest)]
        .into_iter()
        .chain(loadout.trial.map(trial_label))
        .chain(loadout.omen.map(omen_label))
        .collect()
}

pub fn council_summary(loadout: &RunLoadout, slots: usize) -> String {
    let word = if slots == 1 {
        "Relíquia"
    } else {
        "Relíquias"
    };
    [
        loadout.rule().label(),
        crest_name(loadout.crest),
        loadout
            .trial
            .map_or("Sem Provação".to_string(), trial_label),
        format!("{} de {slots} {word}", loadout.relics.len()),
    ]
    .join(" · ")
}

pub fn spawn_run_summary(row: &mut ChildSpawnerCommands, asset_server: &AssetServer) {
    row.spawn(hint_plate(asset_server))
        .with_child((RunSummary, text("", SUMMARY_FONT_SIZE, INK)));
}

fn refresh_run_summary(
    loadout: Res<RunLoadout>,
    profile: Res<Profile>,
    mut summaries: Query<&mut Text, With<RunSummary>>,
) {
    for mut summary in &mut summaries {
        set_text(
            &mut summary,
            council_summary(&loadout, relic_slots(&profile)),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::meta::house_rules::RuleVariant;
    use crate::meta::lineage::Lineage;
    use crate::meta::relics::RelicId;

    #[test]
    fn the_summary_names_house_rule_crest_trial_and_relics() {
        let mut loadout = RunLoadout::default();
        assert_eq!(
            council_summary(&loadout, 1),
            "Casa do Ferro · Sem Brasão · Sem Provação · 0 de 1 Relíquia"
        );
        loadout.lineage = Lineage::Coin;
        loadout.variant = RuleVariant::Alternative;
        loadout.crest = 5;
        loadout.trial = Some(Trial::GlassRealm);
        loadout.relics = vec![RelicId::Mill, RelicId::WarHorn];
        assert_eq!(
            council_summary(&loadout, 3),
            "Casa da Moeda (alternativa) · Brasão V · Provação Reino de vidro · 2 de 3 Relíquias"
        );
    }

    #[test]
    fn the_final_screens_only_speak_of_a_trial_that_was_chosen() {
        let mut loadout = RunLoadout::default();
        assert_eq!(run_line(&loadout), ["Casa do Ferro", "Sem Brasão"]);
        loadout.trial = Some(Trial::Inflation);
        assert_eq!(run_line(&loadout)[2], "Provação Inflação");
    }
}
