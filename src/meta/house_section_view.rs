use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button};

use crate::board::view::construction_image_path;
use crate::core::balance::Balance;
use crate::meta::council_view::{CouncilSection, CouncilViewSet, section_body};
use crate::meta::house_rules::HouseRule;
use crate::meta::lineage::{ChooseLineage, Lineage, LineageBalance, is_unlocked};
use crate::meta::loadout::RunLoadout;
use crate::meta::profile::Profile;
use crate::rounds::RunPhase;
use crate::ui::kit::{INK, MUTED_INK, text};

pub struct HouseSectionViewPlugin;

impl Plugin for HouseSectionViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(press_house_choice)
            .add_systems(
                OnEnter(RunPhase::Council),
                fill_house_section.in_set(CouncilViewSet::Sections),
            )
            .add_systems(
                Update,
                (draw_house_choices, paint_hovered_choices)
                    .chain()
                    .run_if(in_state(RunPhase::Council)),
            );
    }
}

#[derive(Component)]
struct HouseChoices;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
struct HouseChoice {
    lineage: Lineage,
    selected: bool,
}

const CHOICE_ART_SIZE: f32 = 48.0;
const SELECTED_FILL: Color = Color::srgba(0.95, 0.75, 0.3, 0.38);
const HOVERED_FILL: Color = Color::srgba(0.95, 0.75, 0.3, 0.16);
const LOCKED_ART: Color = Color::srgba(0.25, 0.22, 0.2, 0.55);
const RULE_INK: Color = Color::srgb(0.45, 0.22, 0.08);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HouseLine {
    pub lineage: Lineage,
    pub unlocked: bool,
    pub selected: bool,
    pub detail: String,
}

pub fn house_lines(profile: &Profile, chosen: Lineage, balance: &LineageBalance) -> Vec<HouseLine> {
    Lineage::ALL
        .into_iter()
        .map(|lineage| {
            let unlocked = is_unlocked(lineage, profile);
            let detail = if unlocked {
                HouseRule::original(lineage).describe(balance)
            } else {
                format!("Bloqueada. {}", lineage.unlock().describe())
            };
            HouseLine {
                lineage,
                unlocked,
                selected: unlocked && lineage == chosen,
                detail,
            }
        })
        .collect()
}

fn fill_house_section(mut commands: Commands, sections: Query<(Entity, &CouncilSection)>) {
    let Some(body) = section_body(&sections, CouncilSection::House) else {
        return;
    };
    commands.entity(body).with_child((
        HouseChoices,
        Node {
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(4.0),
            width: Val::Percent(100.0),
            ..default()
        },
    ));
}

fn draw_house_choices(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    profile: Res<Profile>,
    loadout: Res<RunLoadout>,
    balance: Res<Balance>,
    lists: Query<(Entity, Ref<HouseChoices>)>,
) {
    for (list, marker) in &lists {
        if !(marker.is_added() || loadout.is_changed() || profile.is_changed()) {
            continue;
        }
        let lines = house_lines(&profile, loadout.lineage, &balance.lineages);
        commands
            .entity(list)
            .despawn_related::<Children>()
            .with_children(|list| {
                for line in lines {
                    spawn_house_line(list, &asset_server, line);
                }
            });
    }
}

fn spawn_house_line(list: &mut ChildSpawnerCommands, asset_server: &AssetServer, line: HouseLine) {
    let fill = if line.selected {
        SELECTED_FILL
    } else {
        Color::NONE
    };
    let art_tint = if line.unlocked {
        Color::WHITE
    } else {
        LOCKED_ART
    };
    let art_path =
        construction_image_path(HouseRule::original(line.lineage).starting_construction());
    let mut row = list.spawn((
        Name::new(line.lineage.name()),
        Node {
            align_items: AlignItems::Center,
            column_gap: Val::Px(8.0),
            padding: UiRect::axes(Val::Px(6.0), Val::Px(3.0)),
            border_radius: BorderRadius::all(Val::Px(8.0)),
            ..default()
        },
        BackgroundColor(fill),
    ));
    if line.unlocked {
        let choice = HouseChoice {
            lineage: line.lineage,
            selected: line.selected,
        };
        row.insert((choice, Button, Hovered::default()));
    }
    row.with_children(|row| {
        row.spawn((
            ImageNode::new(asset_server.load(art_path)).with_color(art_tint),
            Node {
                width: Val::Px(CHOICE_ART_SIZE),
                height: Val::Px(CHOICE_ART_SIZE),
                flex_shrink: 0.0,
                ..default()
            },
        ));
        row.spawn(Node {
            flex_direction: FlexDirection::Column,
            flex_shrink: 1.0,
            min_width: Val::Px(0.0),
            ..default()
        })
        .with_children(|words| {
            let name_ink = if line.unlocked { INK } else { MUTED_INK };
            let detail_ink = if line.unlocked { RULE_INK } else { MUTED_INK };
            words.spawn(text(line.lineage.name(), 17.0, name_ink));
            words.spawn(text(line.detail, 13.0, detail_ink));
        });
    });
}

fn press_house_choice(
    activate: On<Activate>,
    choices: Query<&HouseChoice>,
    mut choose: MessageWriter<ChooseLineage>,
) {
    if let Ok(choice) = choices.get(activate.event().entity) {
        choose.write(ChooseLineage(choice.lineage));
    }
}

fn paint_hovered_choices(
    mut choices: Query<(&HouseChoice, &Hovered, &mut BackgroundColor), Changed<Hovered>>,
) {
    for (choice, hovered, mut fill) in &mut choices {
        fill.0 = match (choice.selected, hovered.get()) {
            (true, _) => SELECTED_FILL,
            (false, true) => HOVERED_FILL,
            (false, false) => Color::NONE,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locked_houses_show_how_to_unlock_them() {
        let profile = Profile {
            best_round: 9,
            ..Profile::default()
        };
        let lines = house_lines(&profile, Lineage::Bow, &LineageBalance::default());
        let unlocked: Vec<bool> = lines.iter().map(|line| line.unlocked).collect();
        assert_eq!(unlocked, [true, true, false, false]);
        let selected: Vec<Lineage> = lines
            .iter()
            .filter(|line| line.selected)
            .map(|line| line.lineage)
            .collect();
        assert_eq!(selected, [Lineage::Bow]);
        assert_eq!(lines[2].detail, "Bloqueada. Vença uma run.");
        assert_eq!(lines[3].detail, "Bloqueada. Vença no Brasão II.");
        assert_eq!(lines[1].detail, "Arqueiros com +20% de alcance.");
    }
}
