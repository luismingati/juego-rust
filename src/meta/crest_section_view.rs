use bevy::prelude::*;

use crate::meta::council_view::{
    CouncilSection, CouncilViewSet, SECTION_ART_SIZE, section_body, spawn_section_summary,
};
use crate::rounds::RunPhase;
use crate::ui::kit::{Icon, icon};

pub struct CrestSectionViewPlugin;

impl Plugin for CrestSectionViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(RunPhase::Council),
            fill_crest_section.in_set(CouncilViewSet::Sections),
        );
    }
}

fn fill_crest_section(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    sections: Query<(Entity, &CouncilSection)>,
) {
    let Some(body) = section_body(&sections, CouncilSection::Crest) else {
        return;
    };
    let art = icon(&asset_server, Icon::Shield, SECTION_ART_SIZE);
    commands.entity(body).with_children(|body| {
        spawn_section_summary(
            body,
            art,
            "Sem Brasão",
            "O desafio padrão do reino.",
            "Vencer uma run libera o Brasão I.",
        );
    });
}
