use bevy::prelude::*;

use crate::meta::council_view::{
    ChroniclesSection, CouncilViewSet, chronicles_body, spawn_plate_strip,
};
use crate::meta::feats::{Feat, Feats};
use crate::meta::profile::Profile;
use crate::rounds::RunPhase;

pub struct FeatsViewPlugin;

impl Plugin for FeatsViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(RunPhase::Council),
            fill_feats.in_set(CouncilViewSet::Sections),
        );
    }
}

pub fn feat_plates(best: &Feats) -> [(&'static str, String); Feat::COUNT] {
    Feat::ALL.map(|feat| (feat.name(), feat.amount(best.value(feat))))
}

fn fill_feats(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    profile: Res<Profile>,
    sections: Query<(Entity, &ChroniclesSection)>,
) {
    let Some(body) = chronicles_body(&sections, ChroniclesSection::Feats) else {
        return;
    };
    commands
        .entity(body)
        .with_children(|body| spawn_plate_strip(body, &asset_server, feat_plates(&profile.feats)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_chronicles_list_the_three_feats_even_before_the_first_one() {
        assert_eq!(
            feat_plates(&Feats::new(870, 12, 0)),
            [
                ("Maior golpe", "870 de dano".to_string()),
                ("Maior cadeia", "12 abates".to_string()),
                ("Mais ouro num Espólio", "nenhum".to_string()),
            ]
        );
    }
}
