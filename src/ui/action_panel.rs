use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use crate::board::Lot;
use crate::buildings::works::Work;
use crate::ui::kit::{
    ALERT_INK, CREAM, INK, KitButton, MUTED_INK, Skin, Tone, bold_text, kit_button, set_display,
    set_width, skin_image_scaled, text,
};
use crate::ui::move_view::PlanningHands;
use crate::ui::pointer::{BlocksWorldPointer, PauseInput, WorldInput, take_cancel};
use crate::world::camera::MainCamera;

pub struct ActionPanelPlugin;

impl Plugin for ActionPanelPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<OpenPanel>()
            .add_observer(press_action)
            .add_systems(
                Update,
                (
                    close_with_cancel.before(WorldInput).before(PauseInput),
                    close_stale_panel.after(WorldInput).before(ActionPanelSet),
                    (rebuild_panels, place_panels)
                        .chain()
                        .in_set(ActionPanelSet),
                ),
            );
    }
}

#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ActionPanelSet;

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OpenPanel {
    #[default]
    Closed,
    Construction(Lot),
    Works,
    Plans,
}

impl OpenPanel {
    pub fn is_open(self) -> bool {
        self != Self::Closed
    }

    pub fn construction(self) -> Option<Lot> {
        match self {
            Self::Construction(lot) => Some(lot),
            Self::Closed | Self::Works | Self::Plans => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanelCommand {
    Move(Lot),
    Raise(Lot),
    Buy(Work),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PanelAction {
    pub command: PanelCommand,
    pub label: String,
    pub detail: String,
    pub obstacle: Option<String>,
}

impl PanelAction {
    pub fn enabled(&self) -> bool {
        self.obstacle.is_none()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeBranch {
    pub name: String,
    pub lit: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeStep {
    pub level: u8,
    pub name: &'static str,
    pub next: bool,
    pub branches: Vec<TreeBranch>,
}

impl TreeStep {
    pub fn walked(&self) -> bool {
        self.branches.iter().any(|branch| branch.lit)
    }

    pub fn heading(&self) -> String {
        let next = if self.next {
            " · próxima escolha"
        } else {
            ""
        };
        format!("{}{next}", self.name)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PanelContent {
    pub title: String,
    pub tree: Vec<TreeStep>,
    pub anchor: Vec2,
    pub actions: Vec<PanelAction>,
    pub beside: Vec<Option<PanelAction>>,
}

impl PanelContent {
    fn columns(&self) -> usize {
        if self.beside.is_empty() { 1 } else { 2 }
    }
}

#[derive(Component, Clone, Debug, Default, PartialEq)]
pub struct ActionPanel(pub Option<PanelContent>);

#[derive(Event, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActionPressed(pub PanelCommand);

#[derive(Component, Clone, Copy, Debug)]
struct ActionButton(PanelCommand);

const COLUMN_WIDTH: f32 = 298.0;
const COLUMN_GAP: f32 = 14.0;
const PANEL_PADDING: f32 = 16.0;
const PANEL_MARGIN: f32 = 8.0;
const PANEL_Z: i32 = 4;
const PANEL_CORNER_SCALE: f32 = 0.3;
const TITLE_SIZE: f32 = 19.0;
const LABEL_SIZE: f32 = 17.0;
const DETAIL_SIZE: f32 = 14.0;
const BRANCH_SIZE: f32 = 12.5;
const SEAL_SIZE: f32 = 26.0;
const LIT_COLOR: Color = Color::srgb(0.24, 0.45, 0.6);
const DIM_COLOR: Color = Color::srgba(0.35, 0.28, 0.2, 0.16);

pub fn action_panel() -> impl Bundle {
    (
        ActionPanel::default(),
        Node {
            display: Display::None,
            position_type: PositionType::Absolute,
            width: Val::Px(panel_width(1)),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(6.0),
            padding: UiRect::new(
                Val::Px(PANEL_PADDING),
                Val::Px(PANEL_PADDING),
                Val::Px(12.0),
                Val::Px(PANEL_PADDING),
            ),
            ..default()
        },
        Hovered::default(),
        BlocksWorldPointer,
        GlobalZIndex(PANEL_Z),
    )
}

pub fn panel_width(columns: usize) -> f32 {
    let columns = columns as f32;
    columns * (COLUMN_WIDTH + COLUMN_GAP) - COLUMN_GAP + 2.0 * PANEL_PADDING
}

pub fn panel_position(anchor: Vec2, size: Vec2, viewport: Vec2) -> Vec2 {
    let margin = Vec2::splat(PANEL_MARGIN);
    let farthest = (viewport - size - margin).max(margin);
    anchor.clamp(margin, farthest)
}

fn close_with_cancel(
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut open: ResMut<OpenPanel>,
) {
    if open.is_open() && take_cancel(&mut mouse, &mut keys) {
        *open = OpenPanel::Closed;
    }
}

pub fn close_stale_panel(hands: PlanningHands, mut open: ResMut<OpenPanel>) {
    let vacant = open
        .construction()
        .is_some_and(|lot| hands.board.construction(lot).is_none());
    if open.is_open() && (vacant || !hands.free()) {
        *open = OpenPanel::Closed;
    }
}

fn rebuild_panels(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut panels: Query<(Entity, &ActionPanel, &mut Node), Changed<ActionPanel>>,
) {
    for (entity, panel, mut node) in &mut panels {
        set_display(&mut node, panel.0.is_some());
        let columns = panel.0.as_ref().map_or(1, PanelContent::columns);
        set_width(&mut node, Val::Px(panel_width(columns)));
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
            for step in &content.tree {
                spawn_tree_step(root, step);
            }
            for (row, action) in content.actions.iter().enumerate() {
                let beside = content.beside.get(row).and_then(Option::as_ref);
                spawn_actions(root, &asset_server, [Some(action), beside]);
            }
        });
    }
}

fn spawn_tree_step(root: &mut ChildSpawnerCommands, step: &TreeStep) {
    let (seal, seal_ink) = match step.walked() {
        true => (LIT_COLOR, CREAM),
        false => (DIM_COLOR, MUTED_INK),
    };
    root.spawn(Node {
        column_gap: Val::Px(8.0),
        align_items: AlignItems::Center,
        ..default()
    })
    .with_children(|row| {
        row.spawn((
            Node {
                width: Val::Px(SEAL_SIZE),
                height: Val::Px(SEAL_SIZE),
                flex_shrink: 0.0,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(seal),
        ))
        .with_child(text(step.level.to_string(), DETAIL_SIZE, seal_ink));
        row.spawn(Node {
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(2.0),
            flex_shrink: 1.0,
            ..default()
        })
        .with_children(|column| {
            column.spawn(text(step.heading(), BRANCH_SIZE, MUTED_INK));
            column
                .spawn(Node {
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: Val::Px(4.0),
                    row_gap: Val::Px(3.0),
                    ..default()
                })
                .with_children(|branches| {
                    for branch in &step.branches {
                        spawn_branch(branches, branch);
                    }
                });
        });
    });
}

fn spawn_branch(parent: &mut ChildSpawnerCommands, branch: &TreeBranch) {
    let (back, ink) = match branch.lit {
        true => (LIT_COLOR, CREAM),
        false => (DIM_COLOR, MUTED_INK),
    };
    parent
        .spawn((
            Node {
                padding: UiRect::axes(Val::Px(7.0), Val::Px(2.0)),
                border_radius: BorderRadius::all(Val::Px(5.0)),
                ..default()
            },
            BackgroundColor(back),
        ))
        .with_child(text(branch.name.clone(), BRANCH_SIZE, ink));
}

fn spawn_actions(
    root: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    actions: [Option<&PanelAction>; 2],
) {
    root.spawn(Node {
        column_gap: Val::Px(COLUMN_GAP),
        ..default()
    })
    .with_children(|row| {
        for action in actions.into_iter().flatten() {
            row.spawn(Node {
                width: Val::Px(COLUMN_WIDTH),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(4.0),
                ..default()
            })
            .with_children(|cell| spawn_action(cell, asset_server, action));
        }
    });
}

fn spawn_action(root: &mut ChildSpawnerCommands, asset_server: &AssetServer, action: &PanelAction) {
    root.spawn((
        kit_button(asset_server, Tone::Blue),
        ActionButton(action.command),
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
        commands.trigger(ActionPressed(button.0));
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
    fn cancelling_closes_whichever_panel_is_open_and_uses_up_the_input() {
        for panel in [
            OpenPanel::Works,
            OpenPanel::Plans,
            OpenPanel::Construction(Lot::new(0, 0)),
        ] {
            let mut app = App::new();
            app.insert_resource(panel)
                .init_resource::<ButtonInput<MouseButton>>()
                .init_resource::<ButtonInput<KeyCode>>()
                .add_systems(Update, close_with_cancel);
            let press_escape = |app: &mut App| {
                let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
                keys.reset_all();
                keys.press(KeyCode::Escape);
                app.update();
                let keys = app.world().resource::<ButtonInput<KeyCode>>();
                keys.just_pressed(KeyCode::Escape)
            };
            assert!(!press_escape(&mut app));
            assert_eq!(*app.world().resource::<OpenPanel>(), OpenPanel::Closed);
            assert!(press_escape(&mut app), "sem painel, o Esc segue adiante");
        }
    }

    #[test]
    fn an_obstacle_disables_the_action() {
        let free = PanelAction {
            command: PanelCommand::Move(Lot::new(0, 0)),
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
