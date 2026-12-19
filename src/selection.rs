use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::camera::MainCamera;
use crate::economy::Source;
use crate::orders::{Order, OrderKind};
use crate::units::{Team, Unit, UnitKind};

pub struct SelectionPlugin;

impl Plugin for SelectionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<DragSelection>().add_systems(
            Update,
            (
                select_units,
                order_move,
                order_stop_or_hold,
                draw_selection_box,
                draw_selected_markers,
            ),
        );
    }
}

#[derive(Component)]
pub struct Selected;

#[derive(Resource, Default)]
struct DragSelection {
    start_world: Option<Vec2>,
    start_screen: Option<Vec2>,
}

const CLICK_THRESHOLD: f32 = 6.0;
const CLICK_RADIUS: f32 = 40.0;
const BODY_OFFSET: Vec2 = Vec2::new(0.0, 28.0);

const BOX_COLOR: Color = Color::srgb(1.0, 1.0, 1.0);
const MARKER_COLOR: Color = Color::srgb(0.45, 1.0, 0.45);

type CameraQuery<'w, 's> =
    Single<'w, 's, (&'static Camera, &'static GlobalTransform), With<MainCamera>>;

pub fn cursor_world(
    window: &Window,
    camera: &Camera,
    camera_transform: &GlobalTransform,
) -> Option<Vec2> {
    let cursor = window.cursor_position()?;
    camera.viewport_to_world_2d(camera_transform, cursor).ok()
}

pub fn rect_from_corners(a: Vec2, b: Vec2) -> Rect {
    Rect::from_corners(a, b)
}

pub fn closest_within<T: Copy>(
    point: Vec2,
    radius: f32,
    candidates: impl IntoIterator<Item = (T, Vec2)>,
) -> Option<T> {
    candidates
        .into_iter()
        .map(|(id, pos)| (id, pos.distance_squared(point)))
        .filter(|(_, d2)| *d2 <= radius * radius)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(id, _)| id)
}

fn select_units(
    mut commands: Commands,
    buttons: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: CameraQuery,
    mut drag: ResMut<DragSelection>,
    units: Query<(Entity, &Transform, &Team), With<Unit>>,
    selected: Query<Entity, With<Selected>>,
) {
    let (camera, camera_transform) = *camera;
    let world = cursor_world(&window, camera, camera_transform);

    if buttons.just_pressed(MouseButton::Left) {
        drag.start_world = world;
        drag.start_screen = window.cursor_position();
        return;
    }
    if !buttons.just_released(MouseButton::Left) {
        return;
    }

    let (Some(start_world), Some(start_screen), Some(end_world), Some(end_screen)) = (
        drag.start_world.take(),
        drag.start_screen.take(),
        world,
        window.cursor_position(),
    ) else {
        return;
    };

    let additive = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    if !additive {
        for entity in &selected {
            commands.entity(entity).remove::<Selected>();
        }
    }

    let positions = units
        .iter()
        .filter(|(_, _, team)| **team == Team::Player)
        .map(|(e, t, _)| (e, t.translation.truncate()));
    if start_screen.distance(end_screen) < CLICK_THRESHOLD {
        let bodies = positions.map(|(e, p)| (e, p + BODY_OFFSET));
        if let Some(entity) = closest_within(end_world, CLICK_RADIUS, bodies) {
            commands.entity(entity).insert(Selected);
        }
    } else {
        let area = rect_from_corners(start_world, end_world);
        for (entity, pos) in positions {
            if area.contains(pos) || area.contains(pos + BODY_OFFSET) {
                commands.entity(entity).insert(Selected);
            }
        }
    }
}

const SOURCE_CLICK_RADIUS: f32 = 48.0;
const SOURCE_BODY_OFFSET: Vec2 = Vec2::new(0.0, 24.0);
pub const ATTACK_MOVE_KEY: KeyCode = KeyCode::KeyA;
const STOP_KEY: KeyCode = KeyCode::KeyX;
const HOLD_KEY: KeyCode = KeyCode::KeyH;

fn order_move(
    buttons: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: CameraQuery,
    selected: Query<(Entity, &UnitKind), (With<Selected>, With<Unit>)>,
    sources: Query<(Entity, &Transform), With<Source>>,
    mut orders: MessageWriter<Order>,
) {
    if !buttons.just_pressed(MouseButton::Right) {
        return;
    }
    let (camera, camera_transform) = *camera;
    let Some(target) = cursor_world(&window, camera, camera_transform) else {
        return;
    };
    let units: Vec<Entity> = selected.iter().map(|(e, _)| e).collect();
    if units.is_empty() {
        return;
    }
    let has_pawn = selected.iter().any(|(_, kind)| *kind == UnitKind::Pawn);
    let clicked_source = closest_within(
        target,
        SOURCE_CLICK_RADIUS,
        sources
            .iter()
            .map(|(e, t)| (e, t.translation.truncate() + SOURCE_BODY_OFFSET)),
    );
    let kind = match clicked_source {
        Some(source) if has_pawn => OrderKind::Gather(source),
        _ if keys.pressed(ATTACK_MOVE_KEY) => OrderKind::AttackMove(target),
        _ => OrderKind::Move(target),
    };
    orders.write(Order { units, kind });
}

fn order_stop_or_hold(
    keys: Res<ButtonInput<KeyCode>>,
    selected: Query<Entity, (With<Selected>, With<Unit>)>,
    mut orders: MessageWriter<Order>,
) {
    let kind = if keys.just_pressed(STOP_KEY) {
        OrderKind::Stop
    } else if keys.just_pressed(HOLD_KEY) {
        OrderKind::HoldPosition
    } else {
        return;
    };
    let units: Vec<Entity> = selected.iter().collect();
    if !units.is_empty() {
        orders.write(Order { units, kind });
    }
}

fn draw_selection_box(
    mut gizmos: Gizmos,
    buttons: Res<ButtonInput<MouseButton>>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: CameraQuery,
    drag: Res<DragSelection>,
) {
    if !buttons.pressed(MouseButton::Left) {
        return;
    }
    let (camera, camera_transform) = *camera;
    let (Some(start), Some(end)) = (
        drag.start_world,
        cursor_world(&window, camera, camera_transform),
    ) else {
        return;
    };
    let area = rect_from_corners(start, end);
    gizmos.rect_2d(area.center(), area.size(), BOX_COLOR);
}

fn draw_selected_markers(
    mut gizmos: Gizmos,
    selected: Query<&Transform, (With<Selected>, With<Unit>)>,
) {
    for transform in &selected {
        let feet = transform.translation.truncate();
        gizmos.ellipse_2d(feet, Vec2::new(26.0, 11.0), MARKER_COLOR);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rect_from_any_two_corners() {
        let rect = rect_from_corners(Vec2::new(10.0, -5.0), Vec2::new(-2.0, 7.0));
        assert_eq!(rect.min, Vec2::new(-2.0, -5.0));
        assert_eq!(rect.max, Vec2::new(10.0, 7.0));
    }

    #[test]
    fn closest_within_picks_nearest_in_radius() {
        let candidates = [
            (1, Vec2::new(30.0, 0.0)),
            (2, Vec2::new(5.0, 0.0)),
            (3, Vec2::new(-100.0, 0.0)),
        ];
        assert_eq!(closest_within(Vec2::ZERO, 40.0, candidates), Some(2));
    }

    #[test]
    fn closest_within_ignores_far_candidates() {
        let candidates = [(1, Vec2::new(100.0, 0.0))];
        assert_eq!(closest_within(Vec2::ZERO, 40.0, candidates), None);
    }
}
