use bevy::prelude::*;

use crate::core::balance::Balance;
use crate::meta::choice_plate::{closed_plate, open_plate, plate_node};
use crate::meta::council_view::{CouncilSection, CouncilViewSet, section_body};
use crate::meta::omens::{Omen, OmenBalance};
use crate::meta::profile::Profile;
use crate::rounds::RunPhase;
use crate::ui::kit::{INK, MUTED_INK, centered_text, text};

pub struct OmensSectionViewPlugin;

impl Plugin for OmensSectionViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(RunPhase::Council),
            fill_omens_section.in_set(CouncilViewSet::Sections),
        )
        .add_systems(Update, draw_omens.run_if(in_state(RunPhase::Council)));
    }
}

#[derive(Component)]
struct OmenList;

const PLATE_WIDTH: f32 = 318.0;
const LIST_GAP: f32 = 6.0;
const RULE_INK: Color = Color::srgb(0.45, 0.22, 0.08);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OmenLine {
    pub name: &'static str,
    pub text: String,
    pub unlocked: bool,
}

pub fn omen_lines(profile: &Profile, balance: &OmenBalance) -> Vec<OmenLine> {
    Omen::ALL
        .into_iter()
        .map(|omen| {
            let missing = omen
                .milestone()
                .filter(|milestone| !milestone.reached(profile));
            OmenLine {
                name: omen.name(),
                text: missing.map_or_else(|| omen.rule(balance), |milestone| milestone.condition()),
                unlocked: missing.is_none(),
            }
        })
        .collect()
}

pub fn omen_count_label(lines: &[OmenLine]) -> String {
    let unlocked = lines.iter().filter(|line| line.unlocked).count();
    format!(
        "{unlocked} de {} liberados · a escolha é no dia 1 da run",
        lines.len()
    )
}

fn fill_omens_section(mut commands: Commands, sections: Query<(Entity, &CouncilSection)>) {
    let Some(body) = section_body(&sections, CouncilSection::Omens) else {
        return;
    };
    commands.entity(body).with_child((
        OmenList,
        Node {
            flex_wrap: FlexWrap::Wrap,
            justify_content: JustifyContent::Center,
            column_gap: Val::Px(LIST_GAP),
            row_gap: Val::Px(LIST_GAP),
            width: Val::Percent(100.0),
            ..default()
        },
    ));
}

fn draw_omens(
    mut commands: Commands,
    profile: Res<Profile>,
    balance: Res<Balance>,
    lists: Query<(Entity, Ref<OmenList>)>,
) {
    for (list, marker) in &lists {
        if !(marker.is_added() || profile.is_changed()) {
            continue;
        }
        let lines = omen_lines(&profile, &balance.omens);
        commands
            .entity(list)
            .despawn_related::<Children>()
            .with_children(|list| {
                list.spawn((
                    centered_text(omen_count_label(&lines), 15.0, MUTED_INK),
                    Node {
                        width: Val::Percent(100.0),
                        ..default()
                    },
                ));
                for line in lines {
                    spawn_omen_plate(list, line);
                }
            });
    }
}

fn spawn_omen_plate(list: &mut ChildSpawnerCommands, line: OmenLine) {
    let (name_ink, text_ink) = match line.unlocked {
        true => (INK, RULE_INK),
        false => (MUTED_INK, MUTED_INK),
    };
    let node = Node {
        width: Val::Px(PLATE_WIDTH),
        ..plate_node()
    };
    let mut plate = match line.unlocked {
        true => list.spawn((Name::new(line.name), open_plate(), node)),
        false => list.spawn((Name::new(line.name), closed_plate(), node)),
    };
    plate.with_children(|plate| {
        plate.spawn(text(line.name, 16.0, name_ink));
        plate.spawn(text(line.text, 12.0, text_ink));
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::sim::Sim;

    fn unlocked(profile: &Profile) -> usize {
        omen_lines(profile, &OmenBalance::default())
            .iter()
            .filter(|line| line.unlocked)
            .count()
    }

    #[test]
    fn a_fresh_profile_sees_five_and_the_first_victory_opens_the_sixth() {
        let mut sim = Sim::at_council();
        sim.step();
        assert_eq!(unlocked(&sim.resource::<Profile>()), 5);
        sim.world_mut().resource_mut::<Profile>().victories = 1;
        assert_eq!(unlocked(&sim.resource::<Profile>()), 6);
    }

    #[test]
    fn a_closed_omen_shows_its_milestone_and_hides_the_rule() {
        let balance = OmenBalance::default();
        let lines = omen_lines(&Profile::default(), &balance);
        let names: Vec<&str> = lines.iter().map(|line| line.name).collect();
        assert_eq!(names, Omen::ALL.map(Omen::name));
        for (omen, line) in Omen::ALL.into_iter().zip(&lines) {
            let shown = match omen.milestone() {
                Some(milestone) => milestone.condition(),
                None => omen.rule(&balance),
            };
            assert_eq!(line.text, shown);
        }
        assert_eq!(
            omen_count_label(&lines),
            "5 de 8 liberados · a escolha é no dia 1 da run"
        );
    }
}
