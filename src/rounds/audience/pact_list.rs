use bevy::prelude::*;

use crate::core::balance::Balance;
use crate::rounds::run_effects::RunEffects;
use crate::rounds::{RoundState, RunPhase};
use crate::ui::decrees_view::RunColumn;
use crate::ui::kit::{INK, hint_plate, set_display, text};

pub struct PactListPlugin;

impl Plugin for PactListPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                attach_pact_list,
                fill_pact_list.run_if(
                    resource_changed::<RunEffects>
                        .or_else(resource_changed::<RoundState>)
                        .or_else(any_match_filter::<Added<PactList>>),
                ),
                show_pact_list,
            )
                .chain(),
        );
    }
}

#[derive(Component)]
struct PactList;

const LINE_FONT: f32 = 12.0;
const LIST_WIDTH: f32 = 176.0;
const LINE_WIDTH: f32 = LIST_WIDTH - 24.0;

fn attach_pact_list(mut commands: Commands, columns: Query<Entity, Added<RunColumn>>) {
    for column in &columns {
        commands.spawn((
            Name::new("PactList"),
            PactList,
            Node {
                display: Display::None,
                width: Val::Px(LIST_WIDTH),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexStart,
                row_gap: Val::Px(2.0),
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(column),
        ));
    }
}

fn fill_pact_list(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    balance: Res<Balance>,
    effects: Res<RunEffects>,
    round: Res<RoundState>,
    lists: Query<Entity, With<PactList>>,
) {
    for list in &lists {
        commands
            .entity(list)
            .despawn_children()
            .with_children(|list| {
                for active in effects.active() {
                    let label = active.label(round.round, &balance.effects);
                    list.spawn((hint_plate(&asset_server), Pickable::IGNORE))
                        .with_child((
                            text(label, LINE_FONT, INK),
                            Node {
                                max_width: Val::Px(LINE_WIDTH),
                                ..default()
                            },
                            Pickable::IGNORE,
                        ));
                }
            });
    }
}

fn list_visible(phase: RunPhase, effects: &RunEffects) -> bool {
    matches!(phase, RunPhase::Planning | RunPhase::Battle) && !effects.active().is_empty()
}

fn show_pact_list(
    phase: Res<State<RunPhase>>,
    effects: Res<RunEffects>,
    mut lists: Query<&mut Node, With<PactList>>,
) {
    for mut list in &mut lists {
        set_display(&mut list, list_visible(*phase.get(), &effects));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rounds::run_effects::{RunEffect, Term};

    #[test]
    fn the_list_only_shows_during_the_run_and_with_a_pact_in_force() {
        let mut effects = RunEffects::default();
        assert!(!list_visible(RunPhase::Planning, &effects));
        effects.grant(RunEffect::DearWork, Term::NextUse);
        assert!(list_visible(RunPhase::Planning, &effects));
        assert!(list_visible(RunPhase::Battle, &effects));
        assert!(!list_visible(RunPhase::Spoils, &effects));
    }
}
