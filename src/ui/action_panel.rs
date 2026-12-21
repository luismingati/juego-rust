use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use crate::ui::kit::{
    ALERT_INK, INK, KitButton, MUTED_INK, Skin, Tone, bold_text, kit_button, set_display,
    skin_image_scaled, text,
};
use crate::ui::pointer::BlocksWorldPointer;
use crate::world::camera::MainCamera;

pub struct ActionPanelPlugin;

impl Plugin for ActionPanelPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(press_action).add_systems(
            Update,
            (rebuild_panels, place_panels)
                .chain()
                .in_set(ActionPanelSet),
        );
    }
}

#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ActionPanelSet;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PanelAction {
    pub label: String,
    pub detail: String,
    pub obstacle: Option<String>,
}

impl PanelAction {
    pub fn enabled(&self) -> bool {
        self.obstacle.is_none()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PanelContent {
    pub title: String,
    pub anchor: Vec2,
    pub actions: Vec<PanelAction>,
}

#[derive(Component, Clone, Debug, Default, PartialEq)]
pub struct ActionPanel(pub Option<PanelContent>);

#[derive(EntityEvent, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActionPressed {
    #[event_target]
    pub panel: Entity,
    pub index: usize,
}

#[derive(Component, Clone, Copy, Debug)]
struct ActionButton {
    panel: Entity,
    index: usize,
}

const PANEL_WIDTH: f32 = 330.0;
const PANEL_MARGIN: f32 = 8.0;
const PANEL_Z: i32 = 4;
const PANEL_CORNER_SCALE: f32 = 0.3;
const TITLE_SIZE: f32 = 19.0;
const LABEL_SIZE: f32 = 17.0;
const DETAIL_SIZE: f32 = 14.0;

pub fn action_panel() -> impl Bundle {
    (
        ActionPanel::default(),
        Node {
            display: Display::None,
            position_type: PositionType::Absolute,
            width: Val::Px(PANEL_WIDTH),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(6.0),
            padding: UiRect::new(Val::Px(16.0), Val::Px(16.0), Val::Px(12.0), Val::Px(16.0)),
            ..default()
        },
        Hovered::default(),
        BlocksWorldPointer,
        GlobalZIndex(PANEL_Z),
    )
}

pub fn panel_position(anchor: Vec2, size: Vec2, viewport: Vec2) -> Vec2 {
    let margin = Vec2::splat(PANEL_MARGIN);
    let farthest = (viewport - size - margin).max(margin);
    anchor.clamp(margin, farthest)
}

fn rebuild_panels(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut panels: Query<(Entity, &ActionPanel, &mut Node), Changed<ActionPanel>>,
) {
    for (entity, panel, mut node) in &mut panels {
        set_display(&mut node, panel.0.is_some());
        let mut root = commands.entity(entity);
        root.despawn_children();
        let Some(content) = &panel.0 else {
            continue;
        };
        root.insert(skin_image_scaled(
            &asset_server,
            Skin::Paper,
            PANEL_CORNER_SCALE,
        ))
        .with_children(|root| {
            root.spawn(text(content.title.clone(), TITLE_SIZE, INK));
            for (index, action) in content.actions.iter().enumerate() {
                let button = ActionButton {
                    panel: entity,
                    index,
                };
                spawn_action(root, &asset_server, button, action);
            }
        });
    }
}

fn spawn_action(
    root: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    button: ActionButton,
    action: &PanelAction,
) {
    root.spawn((
        kit_button(asset_server, Tone::Blue),
        button,
        Node {
            justify_content: JustifyContent::Center,
            padding: UiRect::new(Val::Px(14.0), Val::Px(14.0), Val::Px(7.0), Val::Px(11.0)),
            ..default()
        },
    ))
    .insert(KitButton {
        tone: Tone::Blue,
        enabled: action.enabled(),
    })
    .with_child((
        bold_text(action.label.clone(), LABEL_SIZE),
        Pickable::IGNORE,
    ));
    if !action.detail.is_empty() {
        root.spawn(text(action.detail.clone(), DETAIL_SIZE, MUTED_INK));
    }
    if let Some(obstacle) = &action.obstacle {
        root.spawn(text(obstacle.clone(), DETAIL_SIZE, ALERT_INK));
    }
}

fn place_panels(
    camera: Single<(&Camera, &GlobalTransform), With<MainCamera>>,
    mut panels: Query<(&ActionPanel, &ComputedNode, &mut Node)>,
) {
    let (camera, transform) = *camera;
    let Some(viewport) = camera.logical_viewport_size() else {
        return;
    };
    for (panel, computed, mut node) in &mut panels {
        let Some(anchor) = panel.0.as_ref().and_then(|content| {
            camera
                .world_to_viewport(transform, content.anchor.extend(0.0))
                .ok()
        }) else {
            continue;
        };
        let size = computed.size() * computed.inverse_scale_factor();
        let at = panel_position(anchor, size, viewport);
        let (left, top) = (Val::Px(at.x), Val::Px(at.y));
        if node.left != left || node.top != top {
            node.left = left;
            node.top = top;
        }
    }
}

fn press_action(
    activate: On<Activate>,
    mut commands: Commands,
    buttons: Query<(&ActionButton, &KitButton)>,
) {
    let Ok((button, look)) = buttons.get(activate.event().entity) else {
        return;
    };
    if look.enabled {
        commands.trigger(ActionPressed {
            panel: button.panel,
            index: button.index,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_panel_follows_its_anchor_but_never_leaves_the_screen() {
        let size = Vec2::new(300.0, 200.0);
        let screen = Vec2::new(1280.0, 720.0);
        let at = |x, y| panel_position(Vec2::new(x, y), size, screen);
        assert_eq!(at(400.0, 100.0), Vec2::new(400.0, 100.0));
        assert_eq!(at(1200.0, 700.0), Vec2::new(972.0, 512.0));
        assert_eq!(at(-50.0, -50.0), Vec2::new(8.0, 8.0));
        let tiny = panel_position(Vec2::ZERO, size, Vec2::new(200.0, 100.0));
        assert_eq!(tiny, Vec2::new(8.0, 8.0));
    }

    #[test]
    fn an_obstacle_disables_the_action() {
        let free = PanelAction {
            label: "Mover (15)".to_string(),
            detail: String::new(),
            obstacle: None,
        };
        assert!(free.enabled());
        let blocked = PanelAction {
            obstacle: Some("Ouro insuficiente".to_string()),
            ..free
        };
        assert!(!blocked.enabled());
    }
}
