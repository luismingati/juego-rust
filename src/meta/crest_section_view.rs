use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button};

use crate::core::balance::Balance;
use crate::meta::council_view::{CouncilSection, CouncilViewSet, section_body};
use crate::meta::crests::{
    ChooseCrest, MAX_CREST, crest_name, crest_rule_lines, highest_unlocked_crest, roman,
};
use crate::meta::loadout::RunLoadout;
use crate::meta::profile::Profile;
use crate::rounds::RunPhase;
use crate::ui::kit::{ALERT_INK, INK, Icon, MUTED_INK, centered_text, icon, icon_path, text};

pub struct CrestSectionViewPlugin;

impl Plugin for CrestSectionViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(RunPhase::Council),
            fill_crest_section.in_set(CouncilViewSet::Sections),
        )
        .add_systems(
            Update,
            refresh_crest_section.run_if(in_state(RunPhase::Council)),
        )
        .add_observer(press_crest_arrow);
    }
}

#[derive(Component, Default)]
struct CrestContent {
    shown: Option<u32>,
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
enum CrestArrow {
    Lower,
    Higher,
}

const ARROW_SIZE: f32 = 34.0;
const CREST_ART_SIZE: f32 = 52.0;
const PICKER_WIDTH: f32 = 180.0;
const RULES_WIDTH: f32 = 240.0;
const DISABLED_ARROW: Color = Color::srgba(1.0, 1.0, 1.0, 0.25);

pub fn crest_hint(chosen: u32, unlocked: u32) -> String {
    if unlocked >= MAX_CREST {
        "Todos os Brasões estão liberados.".to_string()
    } else if chosen == unlocked {
        format!("Vença aqui para liberar o Brasão {}.", roman(unlocked + 1))
    } else {
        format!("Liberado até o Brasão {}.", roman(unlocked))
    }
}

pub fn crest_details(level: u32, lines: Vec<String>) -> Vec<String> {
    if level == 0 {
        vec!["O desafio padrão do reino.".to_string()]
    } else {
        lines
    }
}

fn fill_crest_section(mut commands: Commands, sections: Query<(Entity, &CouncilSection)>) {
    let Some(body) = section_body(&sections, CouncilSection::Crest) else {
        return;
    };
    commands.entity(body).with_child((
        CrestContent::default(),
        Node {
            align_items: AlignItems::Center,
            column_gap: Val::Px(12.0),
            width: Val::Percent(100.0),
            ..default()
        },
    ));
}

fn refresh_crest_section(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    balance: Res<Balance>,
    profile: Res<Profile>,
    loadout: Res<RunLoadout>,
    mut contents: Query<(Entity, &mut CrestContent)>,
) {
    for (entity, mut content) in &mut contents {
        if content.shown == Some(loadout.crest) {
            continue;
        }
        content.shown = Some(loadout.crest);
        let unlocked = highest_unlocked_crest(&profile);
        let details = crest_details(
            loadout.crest,
            crest_rule_lines(loadout.crest, &balance.crests),
        );
        let mut entity = commands.entity(entity);
        entity.despawn_related::<Children>();
        entity.with_children(|content| {
            content
                .spawn(column_node(PICKER_WIDTH, AlignItems::Center))
                .with_children(|picker| {
                    spawn_crest_picker(picker, &asset_server, loadout.crest, unlocked);
                    picker.spawn(centered_text(crest_name(loadout.crest), 20.0, INK));
                    picker.spawn(centered_text(
                        crest_hint(loadout.crest, unlocked),
                        13.0,
                        MUTED_INK,
                    ));
                });
            content
                .spawn(column_node(RULES_WIDTH, AlignItems::FlexStart))
                .with_children(|rules| {
                    for line in details {
                        rules.spawn(text(line, 14.0, ALERT_INK));
                    }
                });
        });
    }
}

fn column_node(width: f32, align_items: AlignItems) -> Node {
    Node {
        width: Val::Px(width),
        flex_direction: FlexDirection::Column,
        align_items,
        row_gap: Val::Px(3.0),
        ..default()
    }
}

fn spawn_crest_picker(
    content: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    crest: u32,
    unlocked: u32,
) {
    content
        .spawn(Node {
            align_items: AlignItems::Center,
            column_gap: Val::Px(14.0),
            ..default()
        })
        .with_children(|row| {
            spawn_arrow(row, asset_server, CrestArrow::Lower, crest > 0);
            row.spawn(icon(asset_server, Icon::Shield, CREST_ART_SIZE));
            spawn_arrow(row, asset_server, CrestArrow::Higher, crest < unlocked);
        });
}

fn spawn_arrow(
    row: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    arrow: CrestArrow,
    enabled: bool,
) {
    let mut image = ImageNode::new(asset_server.load(icon_path(Icon::Play)));
    image.flip_x = arrow == CrestArrow::Lower;
    if !enabled {
        image.color = DISABLED_ARROW;
    }
    let node = Node {
        width: Val::Px(ARROW_SIZE),
        height: Val::Px(ARROW_SIZE),
        ..default()
    };
    if enabled {
        row.spawn((arrow, Button, Hovered::default(), image, node));
    } else {
        row.spawn((image, node));
    }
}

fn press_crest_arrow(
    activate: On<Activate>,
    arrows: Query<&CrestArrow>,
    loadout: Res<RunLoadout>,
    mut choices: MessageWriter<ChooseCrest>,
) {
    let Ok(arrow) = arrows.get(activate.event().entity) else {
        return;
    };
    let wanted = match arrow {
        CrestArrow::Lower => loadout.crest.saturating_sub(1),
        CrestArrow::Higher => loadout.crest + 1,
    };
    choices.write(ChooseCrest(wanted));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hint_points_to_the_next_crest_to_unlock() {
        assert_eq!(crest_hint(0, 0), "Vença aqui para liberar o Brasão I.");
        assert_eq!(crest_hint(1, 3), "Liberado até o Brasão III.");
        assert_eq!(crest_hint(3, 3), "Vença aqui para liberar o Brasão IV.");
        assert_eq!(
            crest_hint(2, MAX_CREST),
            "Todos os Brasões estão liberados."
        );
    }

    #[test]
    fn crest_zero_explains_the_standard_challenge() {
        assert_eq!(crest_details(0, Vec::new()), ["O desafio padrão do reino."]);
        let lines = vec!["a".to_string(), "b".to_string()];
        assert_eq!(crest_details(2, lines.clone()), lines);
    }
}
