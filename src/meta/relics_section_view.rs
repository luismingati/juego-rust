use bevy::prelude::*;

use crate::meta::council_view::{
    CouncilSection, CouncilViewSet, SECTION_ART_SIZE, section_body, spawn_section_summary,
};
use crate::rounds::RunPhase;
use crate::ui::kit::slot_image;

pub struct RelicsSectionViewPlugin;

impl Plugin for RelicsSectionViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(RunPhase::Council),
            fill_relics_section.in_set(CouncilViewSet::Sections),
        );
    }
}

fn fill_relics_section(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    sections: Query<(Entity, &CouncilSection)>,
) {
    let Some(body) = section_body(&sections, CouncilSection::Relics) else {
        return;
    };
    let art = (
        slot_image(&asset_server),
        Node {
            width: Val::Px(SECTION_ART_SIZE),
            height: Val::Px(SECTION_ART_SIZE),
            ..default()
        },
    );
    commands.entity(body).with_children(|body| {
        spawn_section_summary(
            body,
            art,
            "Nenhuma Relíquia",
            "1 Espaço de Relíquia livre.",
            "Relíquias são conquistadas ao fim de cada run.",
        );
    });
}
