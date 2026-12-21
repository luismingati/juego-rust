use bevy::picking::hover::Hovered;
use bevy::prelude::*;

pub struct PointerPlugin;

impl Plugin for PointerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PointerOverUi>()
            .init_resource::<FallbackCursor>()
            .add_systems(Update, track_pointer_over_ui.before(WorldInput));
    }
}

#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WorldInput;

#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PauseInput;

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PointerOverUi(pub bool);

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct FallbackCursor(pub Option<Vec2>);

#[derive(Component)]
pub struct BlocksWorldPointer;

pub fn cursor_world(
    window: &Window,
    camera: &Camera,
    camera_transform: &GlobalTransform,
) -> Option<Vec2> {
    let cursor = window.cursor_position()?;
    camera.viewport_to_world_2d(camera_transform, cursor).ok()
}

pub fn take_cancel(mouse: &mut ButtonInput<MouseButton>, keys: &mut ButtonInput<KeyCode>) -> bool {
    keys.clear_just_pressed(KeyCode::Escape) | mouse.clear_just_pressed(MouseButton::Right)
}

fn track_pointer_over_ui(
    mut over: ResMut<PointerOverUi>,
    panels: Query<(&Hovered, &Node), With<BlocksWorldPointer>>,
) {
    let hovered = panels
        .iter()
        .any(|(hovered, node)| hovered.get() && node.display != Display::None);
    if over.0 != hovered {
        over.0 = hovered;
    }
}
