use bevy::prelude::*;

pub mod council;
pub mod council_view;
pub mod crest_section_view;
pub mod house_section_view;
pub mod lineage;
pub mod loadout;
pub mod profile;
pub mod profile_file;
pub mod relics_section_view;

pub struct MetaPlugin;

impl Plugin for MetaPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            profile::ProfilePlugin,
            loadout::LoadoutPlugin,
            council::CouncilPlugin,
            lineage::LineagePlugin,
        ));
    }
}

pub struct MetaViewPlugin;

impl Plugin for MetaViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            council_view::CouncilViewPlugin,
            house_section_view::HouseSectionViewPlugin,
            crest_section_view::CrestSectionViewPlugin,
            relics_section_view::RelicsSectionViewPlugin,
        ));
    }
}
