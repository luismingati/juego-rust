use bevy::prelude::*;

use crate::board::ConstructionKind;
use crate::board::view::construction_image_path;
use crate::meta::council_view::{
    CouncilSection, CouncilViewSet, SECTION_ART_SIZE, section_body, spawn_section_summary,
};
use crate::rounds::RunPhase;

pub struct HouseSectionViewPlugin;

impl Plugin for HouseSectionViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(RunPhase::Council),
            fill_house_section.in_set(CouncilViewSet::Sections),
        );
    }
}

fn fill_house_section(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    sections: Query<(Entity, &CouncilSection)>,
) {
    let Some(body) = section_body(&sections, CouncilSection::House) else {
        return;
    };
    let art = (
        ImageNode::new(asset_server.load(construction_image_path(ConstructionKind::Barracks))),
        Node {
            height: Val::Px(SECTION_ART_SIZE),
            ..default()
        },
    );
    commands.entity(body).with_children(|body| {
        spawn_section_summary(
            body,
            art,
            "Casa do Ferro",
            "Começa com um Quartel.",
            "Outras Casas são liberadas por marcos do Perfil.",
        );
    });
}
