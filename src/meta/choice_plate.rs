use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::Button;

pub struct ChoicePlatePlugin;

impl Plugin for ChoicePlatePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, paint_hovered_plates);
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
struct ChoicePlate {
    selected: bool,
}

const SELECTED_FILL: Color = Color::srgba(0.95, 0.75, 0.3, 0.45);
const HOVERED_FILL: Color = Color::srgba(0.95, 0.75, 0.3, 0.2);
const IDLE_FILL: Color = Color::srgba(0.45, 0.3, 0.12, 0.07);
const CLOSED_FILL: Color = Color::srgba(0.2, 0.17, 0.13, 0.16);
const SELECTED_EDGE: Color = Color::srgb(0.79, 0.54, 0.06);
const IDLE_EDGE: Color = Color::srgba(0.45, 0.3, 0.12, 0.35);

fn plate_fill(selected: bool, hovered: bool) -> Color {
    match (selected, hovered) {
        (true, _) => SELECTED_FILL,
        (false, true) => HOVERED_FILL,
        (false, false) => IDLE_FILL,
    }
}

pub fn choice_plate(selected: bool) -> impl Bundle {
    let edge = if selected { SELECTED_EDGE } else { IDLE_EDGE };
    (
        ChoicePlate { selected },
        Button,
        Hovered::default(),
        BackgroundColor(plate_fill(selected, false)),
        BorderColor::all(edge),
    )
}

pub fn open_plate() -> impl Bundle {
    (BackgroundColor(IDLE_FILL), BorderColor::all(IDLE_EDGE))
}

pub fn closed_plate() -> impl Bundle {
    (BackgroundColor(CLOSED_FILL), BorderColor::all(IDLE_EDGE))
}

pub fn plate_node() -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        row_gap: Val::Px(2.0),
        padding: UiRect::axes(Val::Px(8.0), Val::Px(5.0)),
        border: UiRect::all(Val::Px(2.0)),
        border_radius: BorderRadius::all(Val::Px(7.0)),
        ..default()
    }
}

fn paint_hovered_plates(
    mut plates: Query<(&ChoicePlate, &Hovered, &mut BackgroundColor), Changed<Hovered>>,
) {
    for (plate, hovered, mut fill) in &mut plates {
        fill.0 = plate_fill(plate.selected, hovered.get());
    }
}
