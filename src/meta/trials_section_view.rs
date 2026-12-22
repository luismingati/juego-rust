use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use crate::core::balance::Balance;
use crate::meta::choice_plate::{choice_plate, plate_node};
use crate::meta::council_view::{CouncilSection, CouncilViewSet, section_body};
use crate::meta::loadout::RunLoadout;
use crate::meta::profile::Profile;
use crate::meta::trials::{ChooseTrial, Trial, TrialBalance, mark_label, trials_are_open};
use crate::rounds::RunPhase;
use crate::ui::kit::{INK, MUTED_INK, centered_text, text};

pub struct TrialsSectionViewPlugin;

impl Plugin for TrialsSectionViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(press_trial_plate)
            .add_systems(
                OnEnter(RunPhase::Council),
                fill_trials_section.in_set(CouncilViewSet::Sections),
            )
            .add_systems(Update, draw_trials.run_if(in_state(RunPhase::Council)));
    }
}

#[derive(Component)]
struct TrialList;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
struct TrialPlate(Option<Trial>);

const LIST_GAP: f32 = 10.0;
const PLATE_WIDTH: f32 = 440.0;
const RULE_INK: Color = Color::srgb(0.45, 0.22, 0.08);
const MARK_INK: Color = Color::srgb(0.54, 0.35, 0.0);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrialLine {
    pub trial: Option<Trial>,
    pub name: &'static str,
    pub rule: String,
    pub mark: Option<String>,
    pub won: bool,
    pub chosen: bool,
}

pub fn trial_lines(
    profile: &Profile,
    chosen: Option<Trial>,
    balance: &TrialBalance,
) -> Vec<TrialLine> {
    if !trials_are_open(profile) {
        return Vec::new();
    }
    let none = TrialLine {
        trial: None,
        name: "Nenhuma",
        rule: "A run segue as regras de sempre.".to_string(),
        mark: None,
        won: false,
        chosen: chosen.is_none(),
    };
    let trials = Trial::ALL.into_iter().map(|trial| {
        let mark = profile.trial_marks.of(trial);
        TrialLine {
            trial: Some(trial),
            name: trial.name(),
            rule: trial.rule(balance),
            mark: Some(mark_label(mark)),
            won: mark.is_some(),
            chosen: chosen == Some(trial),
        }
    });
    std::iter::once(none).chain(trials).collect()
}

fn fill_trials_section(mut commands: Commands, sections: Query<(Entity, &CouncilSection)>) {
    let Some(body) = section_body(&sections, CouncilSection::Trials) else {
        return;
    };
    commands.entity(body).with_child((
        TrialList,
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

fn draw_trials(
    mut commands: Commands,
    profile: Res<Profile>,
    loadout: Res<RunLoadout>,
    balance: Res<Balance>,
    lists: Query<(Entity, Ref<TrialList>)>,
) {
    for (list, marker) in &lists {
        if !(marker.is_added() || loadout.is_changed() || profile.is_changed()) {
            continue;
        }
        let lines = trial_lines(&profile, loadout.trial, &balance.trials);
        commands
            .entity(list)
            .despawn_related::<Children>()
            .with_children(|list| {
                if lines.is_empty() {
                    spawn_closed(list);
                }
                for line in lines {
                    spawn_trial_plate(list, line);
                }
            });
    }
}

fn spawn_closed(list: &mut ChildSpawnerCommands) {
    list.spawn(Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: Val::Px(8.0),
        ..default()
    })
    .with_children(|closed| {
        closed.spawn(centered_text("Fechadas", 26.0, INK));
        closed.spawn(centered_text(
            "Vença uma run para abrir as Provações",
            18.0,
            MUTED_INK,
        ));
    });
}

fn spawn_trial_plate(list: &mut ChildSpawnerCommands, line: TrialLine) {
    let width = if line.trial.is_some() {
        PLATE_WIDTH
    } else {
        PLATE_WIDTH * 2.0 + LIST_GAP
    };
    list.spawn((
        Name::new(line.name),
        TrialPlate(line.trial),
        choice_plate(line.chosen),
        Node {
            width: Val::Px(width),
            ..plate_node()
        },
    ))
    .with_children(|plate| {
        plate
            .spawn(Node {
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                width: Val::Percent(100.0),
                ..default()
            })
            .with_children(|header| {
                header.spawn(text(line.name, 19.0, INK));
                if let Some(mark) = line.mark {
                    let ink = if line.won { MARK_INK } else { MUTED_INK };
                    header.spawn(text(mark, 15.0, ink));
                }
            });
        plate.spawn(text(line.rule, 15.0, RULE_INK));
    });
}

fn press_trial_plate(
    activate: On<Activate>,
    plates: Query<&TrialPlate>,
    mut choose: MessageWriter<ChooseTrial>,
) {
    if let Ok(TrialPlate(trial)) = plates.get(activate.event().entity) {
        choose.write(ChooseTrial(*trial));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn before_the_first_victory_no_trial_is_named() {
        let lines = trial_lines(&Profile::default(), None, &TrialBalance::default());
        assert!(lines.is_empty());
    }

    #[test]
    fn the_list_opens_with_none_and_shows_the_mark_of_each_trial() {
        let mut profile = Profile {
            victories: 1,
            ..Profile::default()
        };
        profile.trial_marks.raise(Trial::Lawless, 2);
        profile.trial_marks.raise(Trial::GlassRealm, 0);
        let lines = trial_lines(&profile, Some(Trial::Inflation), &TrialBalance::default());
        assert_eq!(lines.len(), 1 + Trial::ALL.len());
        assert_eq!((lines[0].name, lines[0].chosen), ("Nenhuma", false));
        let marks: Vec<&str> = lines.iter().filter_map(|l| l.mark.as_deref()).collect();
        assert_eq!(
            marks,
            [
                "Sem marca",
                "Vencida no Brasão II",
                "Sem marca",
                "Sem marca",
                "Sem marca",
                "Vencida sem Brasão",
            ]
        );
        let chosen: Vec<&str> = lines.iter().filter(|l| l.chosen).map(|l| l.name).collect();
        assert_eq!(chosen, ["Inflação"]);
    }
}
