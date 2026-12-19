use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button};

use crate::board::levels::{
    ChooseSpecialization, Specialization, pending_specialization, specialization_options,
};
use crate::board::view::construction_image_path;
use crate::board::{Board, Construction, ConstructionKind, Lot};
use crate::rounds::RunPhase;
use crate::ui::hand_view::SPECIALIZE_FIRST_HINT;
use crate::ui::kit::{
    ALERT_INK, CREAM, MUTED_INK, Skin, Tint, bold_text, centered_text, full_screen_shade,
    set_display, skin_image,
};
use crate::ui::pointer::BlocksWorldPointer;

pub struct SpecializationViewPlugin;

impl Plugin for SpecializationViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(press_choice)
            .add_systems(Startup, spawn_choice_screen)
            .add_systems(Update, (show_choice_screen, rebuild_choices).chain());
        if std::env::var("JUEGO_SCREENSHOT").is_ok()
            && std::env::var("JUEGO_DEMO").as_deref() == Ok("specialize")
        {
            app.add_systems(Update, run_specialize_demo);
        }
    }
}

#[derive(Component)]
struct ChoiceScreen;

#[derive(Component)]
struct ChoiceRow;

#[derive(Component)]
struct ChoiceTitle;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
struct ChoiceButton {
    lot: Lot,
    specialization: Specialization,
}

const RIBBON_SIZE: Vec2 = Vec2::new(420.0, 72.0);
const CHOICE_SIZE: Vec2 = Vec2::new(230.0, 250.0);
const ART_HEIGHT: f32 = 80.0;
const BACKDROP: Color = Color::srgba(0.04, 0.05, 0.07, 0.55);

pub fn choice_title(kind: ConstructionKind) -> String {
    format!(
        "{} chegou ao nível 3: escolha uma Especialização",
        kind.name()
    )
}

pub fn awaiting_choice(phase: RunPhase, board: &Board) -> Option<(Lot, Construction)> {
    (phase == RunPhase::Planning)
        .then(|| pending_specialization(board))
        .flatten()
}

fn spawn_choice_screen(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands
        .spawn((
            Name::new("SpecializationScreen"),
            ChoiceScreen,
            BlocksWorldPointer,
            Hovered::default(),
            full_screen_shade(),
            BackgroundColor(BACKDROP),
            GlobalZIndex(7),
        ))
        .with_children(|screen| {
            screen
                .spawn((
                    Node {
                        width: Val::Px(RIBBON_SIZE.x),
                        height: Val::Px(RIBBON_SIZE.y),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        padding: UiRect::bottom(Val::Px(10.0)),
                        margin: UiRect::bottom(Val::Px(-12.0)),
                        ..default()
                    },
                    skin_image(&asset_server, Skin::Ribbon(Tint::Blue)),
                    GlobalZIndex(8),
                ))
                .with_child(bold_text("Especialização", 30.0));
            screen
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(14.0),
                        padding: UiRect::new(
                            Val::Px(40.0),
                            Val::Px(40.0),
                            Val::Px(34.0),
                            Val::Px(30.0),
                        ),
                        ..default()
                    },
                    skin_image(&asset_server, Skin::Paper),
                ))
                .with_children(|panel| {
                    panel.spawn((ChoiceTitle, centered_text("", 18.0, MUTED_INK)));
                    panel.spawn((
                        ChoiceRow,
                        Node {
                            column_gap: Val::Px(20.0),
                            ..default()
                        },
                    ));
                    panel.spawn(centered_text(SPECIALIZE_FIRST_HINT, 15.0, ALERT_INK));
                });
        });
}

fn show_choice_screen(
    phase: Res<State<RunPhase>>,
    board: Res<Board>,
    mut screen: Single<&mut Node, With<ChoiceScreen>>,
) {
    let open = awaiting_choice(*phase.get(), &board).is_some();
    set_display(&mut screen, open);
}

fn rebuild_choices(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    phase: Res<State<RunPhase>>,
    board: Res<Board>,
    row: Single<Entity, With<ChoiceRow>>,
    mut title: Single<&mut Text, With<ChoiceTitle>>,
) {
    if !board.is_changed() && !phase.is_changed() {
        return;
    }
    let row = *row;
    commands.entity(row).despawn_children();
    let Some((lot, construction)) = awaiting_choice(*phase.get(), &board) else {
        return;
    };
    let Some(options) = specialization_options(construction.kind) else {
        return;
    };
    title.0 = choice_title(construction.kind);
    let server = asset_server.clone();
    commands.entity(row).with_children(|parent| {
        for specialization in options {
            let button = ChoiceButton {
                lot,
                specialization,
            };
            spawn_choice(parent, &server, construction.kind, button);
        }
    });
}

fn spawn_choice(
    parent: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    kind: ConstructionKind,
    button: ChoiceButton,
) {
    parent
        .spawn((
            Button,
            Hovered::default(),
            button,
            Node {
                width: Val::Px(CHOICE_SIZE.x),
                height: Val::Px(CHOICE_SIZE.y),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(8.0),
                padding: UiRect::new(Val::Px(18.0), Val::Px(18.0), Val::Px(0.0), Val::Px(18.0)),
                ..default()
            },
            skin_image(asset_server, Skin::SpecialPaper),
        ))
        .with_children(|body| {
            body.spawn((
                Node {
                    width: Val::Px(CHOICE_SIZE.x - 6.0),
                    height: Val::Px(40.0),
                    margin: UiRect::top(Val::Px(-14.0)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    padding: UiRect::bottom(Val::Px(7.0)),
                    flex_shrink: 0.0,
                    ..default()
                },
                skin_image(asset_server, Skin::Ribbon(Tint::Yellow)),
            ))
            .with_child(bold_text("Nível 3", 14.0));
            body.spawn((
                ImageNode::new(asset_server.load(construction_image_path(kind))),
                Node {
                    height: Val::Px(ART_HEIGHT),
                    max_width: Val::Px(CHOICE_SIZE.x - 50.0),
                    ..default()
                },
            ));
            body.spawn(centered_text(button.specialization.name(), 20.0, CREAM));
            body.spawn(centered_text(button.specialization.text(), 14.0, CREAM));
        });
}

fn press_choice(
    activate: On<Activate>,
    buttons: Query<&ChoiceButton>,
    mut choices: MessageWriter<ChooseSpecialization>,
) {
    if let Ok(button) = buttons.get(activate.event().entity) {
        choices.write(ChooseSpecialization {
            lot: button.lot,
            specialization: button.specialization,
        });
    }
}

const DEMO_FRAME: u32 = 30;

fn run_specialize_demo(mut frame: Local<u32>, mut board: ResMut<Board>) {
    *frame += 1;
    if *frame == DEMO_FRAME {
        let lot = Lot::new(0, 2);
        board.place(lot, Construction::at_level(ConstructionKind::Archery, 3));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_names_the_building_that_reached_level_three() {
        assert_eq!(
            choice_title(ConstructionKind::Archery),
            "Arquearia chegou ao nível 3: escolha uma Especialização"
        );
    }

    #[test]
    fn choice_only_opens_in_planning_with_a_pending_building() {
        let mut board = Board::starting();
        assert_eq!(awaiting_choice(RunPhase::Planning, &board), None);
        let tower = Construction::at_level(ConstructionKind::Tower, 3);
        board.place(Lot::new(0, 0), tower);
        assert_eq!(
            awaiting_choice(RunPhase::Planning, &board),
            Some((Lot::new(0, 0), tower))
        );
        assert_eq!(awaiting_choice(RunPhase::Battle, &board), None);
    }
}
