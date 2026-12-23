use bevy::prelude::*;

pub mod choice_plate;
pub mod codex;
pub mod codex_view;
pub mod council;
pub mod council_view;
pub mod crest_hud_view;
pub mod crest_section_view;
pub mod crests;
pub mod feats;
pub mod feats_view;
pub mod house_rules;
pub mod house_section_view;
pub mod lineage;
pub mod loadout;
pub mod mastery;
pub mod omen_hud_view;
pub mod omen_view;
pub mod omens;
pub mod omens_section_view;
pub mod profile;
pub mod profile_file;
pub mod relic_card;
pub mod relics;
pub mod relics_section_view;
pub mod run_summary;
pub mod trial_hud_view;
pub mod trials;
pub mod trials_section_view;
pub mod tribute;
pub mod tribute_view;
pub mod victory_news;

pub struct MetaPlugin;

impl Plugin for MetaPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            profile::ProfilePlugin,
            feats::FeatsPlugin,
            loadout::LoadoutPlugin,
            omens::OmensPlugin,
            council::CouncilPlugin,
            relics::RelicsPlugin,
            tribute::TributePlugin,
            crests::CrestsPlugin,
            lineage::LineagePlugin,
            house_rules::HouseRulesPlugin,
            trials::TrialsPlugin,
        ));
    }
}

pub struct MetaViewPlugin;

impl Plugin for MetaViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            council_view::CouncilViewPlugin,
            codex_view::CodexViewPlugin,
            feats_view::FeatsViewPlugin,
            house_section_view::HouseSectionViewPlugin,
            crest_section_view::CrestSectionViewPlugin,
            relics_section_view::RelicsSectionViewPlugin,
            trials_section_view::TrialsSectionViewPlugin,
            omens_section_view::OmensSectionViewPlugin,
            choice_plate::ChoicePlatePlugin,
            run_summary::RunSummaryPlugin,
            tribute_view::TributeViewPlugin,
            crest_hud_view::CrestHudViewPlugin,
            omen_hud_view::OmenHudViewPlugin,
            omen_view::OmenViewPlugin,
            trial_hud_view::TrialHudViewPlugin,
        ));
    }
}
