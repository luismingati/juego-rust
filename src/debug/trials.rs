use bevy::prelude::*;

use crate::cards::decrees::{Decree, Decrees};
use crate::meta::lineage::Lineage;
use crate::meta::loadout::RunLoadout;
use crate::meta::mastery::MasteryMilestone;
use crate::meta::trials::Trial;
use crate::meta::victory_news::VictoryNews;

use super::{COMBAT_DEMO_FRAME, ScreenshotPlan, chronicles_demo_profile};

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
        Some("mastery-unlock") => {
            app.insert_resource(facing(Trial::GlassRealm))
                .insert_resource(chronicles_demo_profile())
                .insert_resource(UNLOCK_DEMO_NEWS);
        }
        _ => {}
    }
}

pub fn run_mastery_unlock_demo(plan: Res<ScreenshotPlan>, mut decrees: ResMut<Decrees>) {
    if plan.frame == COMBAT_DEMO_FRAME && demo_name().as_deref() == Some("mastery-unlock") {
        *decrees = Decrees::with(&Decree::ALL[..UNLOCK_DEMO_DECREES]);
    }
}
