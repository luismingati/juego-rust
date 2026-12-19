use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button};

use crate::buildings::Population;
use crate::economy::{ResourceKind, Stockpile};
use crate::rounds::{PauseState, RunPhase};
use crate::ui::command_bar::BlocksWorldPointer;
use crate::ui::kit::{Icon, Skin, avatar_path, bold_text, icon, skin_image_scaled};

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(press_pause_button)
            .add_systems(Startup, spawn_resource_bar)
            .add_systems(Update, update_resource_bar);
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
enum HudField {
    Stock(ResourceKind),
    Population,
}

#[derive(Component)]
pub struct HudBadgeSlot;

#[derive(Component)]
struct PauseButton;

pub const TOP_BAR_HEIGHT: f32 = 50.0;
const FONT_SIZE: f32 = 22.0;
const ICON_SIZE: f32 = 30.0;
const PAWN_AVATAR: u32 = 5;
const TOP_BAR_CORNER_SCALE: f32 = 0.22;

const STOCKS: [(ResourceKind, Icon); 3] = [
    (ResourceKind::Wood, Icon::Wood),
    (ResourceKind::Gold, Icon::Gold),
    (ResourceKind::Meat, Icon::Meat),
];

pub fn population_label(population: Population) -> String {
    format!("{}/{}", population.used, population.limit)
}

fn field_item(parent: &mut ChildSpawnerCommands, image: impl Bundle, field: HudField) {
    parent
        .spawn(Node {
            align_items: AlignItems::Center,
            column_gap: Val::Px(6.0),
            ..default()
        })
        .with_children(|item| {
            item.spawn(image);
            item.spawn((field, bold_text("0", FONT_SIZE)));
        });
}

fn spawn_resource_bar(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands
        .spawn((
            Name::new("ResourceBar"),
            BlocksWorldPointer,
            Hovered::default(),
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(0.0),
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                height: Val::Px(TOP_BAR_HEIGHT),
                padding: UiRect::new(Val::Px(18.0), Val::Px(14.0), Val::Px(4.0), Val::Px(8.0)),
                column_gap: Val::Px(22.0),
                align_items: AlignItems::Center,
                ..default()
            },
            skin_image_scaled(&asset_server, Skin::Wood, TOP_BAR_CORNER_SCALE),
        ))
        .with_children(|bar| {
            for (kind, kind_icon) in STOCKS {
                field_item(
                    bar,
                    icon(&asset_server, kind_icon, ICON_SIZE),
                    HudField::Stock(kind),
                );
            }
            field_item(
                bar,
                (
                    ImageNode::new(asset_server.load(avatar_path(PAWN_AVATAR))),
                    Node {
                        width: Val::Px(ICON_SIZE + 4.0),
                        height: Val::Px(ICON_SIZE + 4.0),
                        ..default()
                    },
                ),
                HudField::Population,
            );
            bar.spawn((
                HudBadgeSlot,
                Node {
                    align_items: AlignItems::Center,
                    ..default()
                },
            ));
            bar.spawn((
                PauseButton,
                Button,
                Hovered::default(),
                Node {
                    margin: UiRect::left(Val::Auto),
                    ..default()
                },
            ))
            .with_child(icon(&asset_server, Icon::Gear, ICON_SIZE));
        });
}

fn press_pause_button(
    activate: On<Activate>,
    buttons: Query<(), With<PauseButton>>,
    phase: Res<State<RunPhase>>,
    mut pause: ResMut<NextState<PauseState>>,
) {
    if buttons.contains(activate.event().entity)
        && !matches!(phase.get(), RunPhase::Victory | RunPhase::Defeat)
    {
        pause.set(PauseState::Paused);
    }
}

fn update_resource_bar(
    stockpile: Res<Stockpile>,
    population: Res<Population>,
    mut labels: Query<(&HudField, &mut Text)>,
) {
    for (field, mut text) in &mut labels {
        let wanted = match field {
            HudField::Stock(kind) => stockpile.get(*kind).to_string(),
            HudField::Population => population_label(*population),
        };
        if text.0 != wanted {
            text.0 = wanted;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::buildings::{BuildingKind, tally_population};
    use crate::core::balance::Balance;

    #[test]
    fn population_label_shows_current_over_limit() {
        assert_eq!(population_label(Population { used: 5, limit: 10 }), "5/10");
    }

    #[test]
    fn population_label_includes_house_bonus_and_queued_units() {
        let balance = Balance {
            base_population: 10,
            house_population_bonus: 5,
            ..Balance::default()
        };
        let structures = [
            (BuildingKind::Castle, 1),
            (BuildingKind::House, 0),
            (BuildingKind::House, 0),
        ];
        let population = tally_population(&balance, &Default::default(), 5, structures);
        assert_eq!(population_label(population), "6/20");
    }
}
