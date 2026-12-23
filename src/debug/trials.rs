use bevy::prelude::*;

use crate::cards::decrees::{Decree, Decrees};
use crate::cards::hand::Hand;
use crate::cards::run_rules::CardTally;
use crate::economy::Treasury;
use crate::meta::council::{ChooseCouncilTab, CouncilTab};
use crate::meta::crests::MAX_CREST;
use crate::meta::house_rules::{ChooseRuleVariant, RuleVariant};
use crate::meta::lineage::Lineage;
use crate::meta::loadout::RunLoadout;
use crate::meta::mastery::MasteryMilestone;
use crate::meta::profile::Profile;
use crate::meta::relics::RelicId;
use crate::meta::trials::{ChooseTrial, Trial};
use crate::meta::victory_news::VictoryNews;

use super::{COMBAT_DEMO_FRAME, ScreenshotPlan, chronicles_demo_profile};

const CARDS_DEMO_GOLD: u32 = 90;
const UNLOCK_DEMO_DECREES: usize = 10;
const UNLOCK_DEMO_NEWS: VictoryNews = VictoryNews {
    milestone: Some((Lineage::Iron, MasteryMilestone::AlternativeRule)),
    mark: Some((Trial::GlassRealm, 2)),
    title: true,
};

fn demo_name() -> Option<String> {
    std::env::var("JUEGO_DEMO").ok()
}

fn facing(trial: Trial) -> RunLoadout {
    RunLoadout {
        trial: Some(trial),
        ..default()
    }
}

pub fn prepare_trial_demo(app: &mut App) {
    match demo_name().as_deref() {
        Some("trial-weight") => {
            app.insert_resource(facing(Trial::GoldWeight));
        }
        Some("trial-scorched") => {
            app.insert_resource(facing(Trial::ScorchedEarth));
        }
        Some("trial-lawless" | "trial-lawless-elite") => {
            app.insert_resource(facing(Trial::Lawless));
        }
        Some("trial-cards") => {
            app.insert_resource(facing(Trial::SingleHand));
        }
        Some("mastery-unlock") => {
            app.insert_resource(facing(Trial::GlassRealm))
                .insert_resource(chronicles_demo_profile())
                .insert_resource(UNLOCK_DEMO_NEWS);
        }
        Some("council-kingdom" | "council-trials") => {
            app.insert_resource(veteran_profile());
        }
        Some("council-trials-locked") => {
            app.insert_resource(Profile::default());
        }
        _ => {}
    }
}

fn veteran_profile() -> Profile {
    let mut profile = Profile {
        runs_played: 88,
        victories: 40,
        best_round: 52,
        relics: RelicId::ALL.to_vec(),
        equipped_relics: vec![RelicId::OldBanner, RelicId::GoldenChalice, RelicId::WarHorn],
        best_crest_won: Some(MAX_CREST),
        last_crest: MAX_CREST,
        last_lineage: Lineage::Bow,
        ..default()
    };
    for (lineage, wins) in Lineage::ALL.into_iter().zip([12, 2, 1, 25]) {
        *profile.house_wins.of_mut(lineage) = wins;
    }
    for (trial, crest) in Trial::ALL.into_iter().zip([5, 4, 0, 5, 3, 5]) {
        profile.trial_marks.raise(trial, crest);
    }
    profile
}

pub fn run_council_demo(
    plan: Res<ScreenshotPlan>,
    mut tabs: MessageWriter<ChooseCouncilTab>,
    mut trials: MessageWriter<ChooseTrial>,
    mut variants: MessageWriter<ChooseRuleVariant>,
) {
    if plan.frame != COMBAT_DEMO_FRAME {
        return;
    }
    match demo_name().as_deref() {
        Some("council-kingdom") => {
            variants.write(ChooseRuleVariant(RuleVariant::Alternative));
            trials.write(ChooseTrial(Some(Trial::Lawless)));
        }
        Some("council-trials") => {
            tabs.write(ChooseCouncilTab(CouncilTab::Trials));
            trials.write(ChooseTrial(Some(Trial::ScorchedEarth)));
        }
        Some("council-trials-locked") => {
            tabs.write(ChooseCouncilTab(CouncilTab::Trials));
        }
        _ => {}
    }
}

pub fn run_trial_cards_demo(
    plan: Res<ScreenshotPlan>,
    mut hand: ResMut<Hand>,
    mut treasury: ResMut<Treasury>,
    mut tally: ResMut<CardTally>,
    mut decrees: ResMut<Decrees>,
) {
    if plan.frame == COMBAT_DEMO_FRAME && demo_name().as_deref() == Some("trial-cards") {
        *hand = Hand::dealt(Lineage::ALL.map(Lineage::exclusive_card).to_vec());
        *decrees = Decrees::with(&[Decree::Allowance, Decree::Allowance]);
        treasury.gold = CARDS_DEMO_GOLD;
        tally.count();
    }
}

pub fn run_mastery_unlock_demo(plan: Res<ScreenshotPlan>, mut decrees: ResMut<Decrees>) {
    if plan.frame == COMBAT_DEMO_FRAME && demo_name().as_deref() == Some("mastery-unlock") {
        *decrees = Decrees::with(&Decree::ALL[..UNLOCK_DEMO_DECREES]);
    }
}
