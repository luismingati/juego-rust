use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button};
use bevy::window::PrimaryWindow;

use crate::balance::Balance;
use crate::buildings::{
    Building, BuildingKind, Foundation, Population, RallyPoint, TrainingQueue, building_anchor,
    building_sprite, footprint_min_under, placement_valid,
};
use crate::camera::MainCamera;
use crate::economy::{Source, Stockpile, footprint_rect};
use crate::grid::Grid;
use crate::map::Footprint;
use crate::orders::{Order, OrderKind};
use crate::repair::{can_demolish, demolish_refund};
use crate::selection::{Selected, WorldInput, cursor_world};
use crate::units::{Unit, UnitKind};
use crate::unlocks::Unlocks;

pub struct CommandBarPlugin;

impl Plugin for CommandBarPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Placement>()
            .init_resource::<PointerOverUi>()
            .init_resource::<FallbackCursor>()
            .init_resource::<BarView>()
            .add_observer(press_command_button)
            .add_systems(Startup, spawn_command_bar)
            .add_systems(Update, track_pointer_over_ui.before(WorldInput))
            .add_systems(
                Update,
                (
                    place_or_cancel,
                    show_placement_preview,
                    rebuild_command_bar,
                    refresh_command_bar,
                )
                    .chain()
                    .after(WorldInput),
            );
    }
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Placement(pub Option<BuildingKind>);

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PointerOverUi(pub bool);

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct FallbackCursor(pub Option<Vec2>);

#[derive(Component)]
struct CommandBarRoot;

#[derive(Component, Clone, Copy, Debug, Default)]
pub struct BlocksWorldPointer;

#[derive(Component)]
struct BarHint;

#[derive(Component)]
struct PlacementPreview(BuildingKind);

#[derive(Component, Clone, Copy, Debug, PartialEq)]
enum CommandAction {
    Place(BuildingKind),
    Train { building: Entity, unit: UnitKind },
    CancelTraining { building: Entity, index: usize },
    CancelFoundation(Entity),
    Demolish(Entity),
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
enum ProgressOf {
    Foundation(Entity),
    Training(Entity, usize),
}

#[derive(Resource, Clone, Debug, Default, PartialEq)]
enum BarView {
    #[default]
    Hidden,
    Pawns,
    Building {
        entity: Entity,
        kind: BuildingKind,
        foundation: bool,
        queue: Vec<UnitKind>,
    },
}

const BAR_COLOR: Color = Color::srgba(0.12, 0.09, 0.07, 0.9);
const BUTTON_COLOR: Color = Color::srgb(0.32, 0.22, 0.14);
const BUTTON_HOVER_COLOR: Color = Color::srgb(0.45, 0.32, 0.2);
const BUTTON_DISABLED_COLOR: Color = Color::srgb(0.2, 0.17, 0.15);
const TEXT_COLOR: Color = Color::srgb(0.98, 0.94, 0.84);
const DISABLED_TEXT_COLOR: Color = Color::srgb(0.55, 0.5, 0.45);
const WARNING_COLOR: Color = Color::srgb(1.0, 0.55, 0.4);
const PROGRESS_BACK_COLOR: Color = Color::srgb(0.08, 0.06, 0.05);
const PROGRESS_FILL_COLOR: Color = Color::srgb(0.45, 0.8, 0.35);
const PREVIEW_VALID_COLOR: Color = Color::srgba(0.55, 1.0, 0.55, 0.7);
const PREVIEW_INVALID_COLOR: Color = Color::srgba(1.0, 0.4, 0.4, 0.7);
const PREVIEW_Z: f32 = 40.0;
const TITLE_SIZE: f32 = 20.0;
const LABEL_SIZE: f32 = 16.0;
const SMALL_SIZE: f32 = 13.0;

pub fn unit_name(kind: UnitKind) -> &'static str {
    match kind {
        UnitKind::Pawn => "Peão",
        UnitKind::Warrior => "Guerreiro",
        UnitKind::Lancer => "Lanceiro",
        UnitKind::Archer => "Arqueiro",
        UnitKind::Monk => "Monge",
    }
}

pub fn wood_label(amount: u32) -> String {
    format!("{amount} madeira")
}

pub fn gold_label(amount: u32) -> String {
    format!("{amount} ouro")
}

pub const LOCKED_LABEL: &str = "Desbloqueio";

fn cost_or_locked(unlocked: bool, cost: String) -> String {
    if unlocked {
        cost
    } else {
        LOCKED_LABEL.to_owned()
    }
}

fn is_unlocked(action: CommandAction, unlocks: &Unlocks) -> bool {
    match action {
        CommandAction::Place(kind) => unlocks.allows_building(kind),
        CommandAction::Train { unit, .. } => unlocks.allows_unit(unit),
        CommandAction::CancelTraining { .. }
        | CommandAction::CancelFoundation(_)
        | CommandAction::Demolish(_) => true,
    }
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

fn spawn_command_bar(mut commands: Commands) {
    commands
        .spawn((
            Name::new("CommandBarFrame"),
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(10.0),
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_child((
            Name::new("CommandBar"),
            CommandBarRoot,
            BlocksWorldPointer,
            Hovered::default(),
            Node {
                display: Display::None,
                min_width: Val::Px(320.0),
                min_height: Val::Px(84.0),
                padding: UiRect::all(Val::Px(10.0)),
                column_gap: Val::Px(10.0),
                align_items: AlignItems::Center,
                border_radius: BorderRadius::all(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(BAR_COLOR),
        ));
}

fn current_view(
    pawns: &Query<&UnitKind, (With<Selected>, With<Unit>)>,
    buildings: &Query<(Entity, &Building, Has<Foundation>, Option<&TrainingQueue>), With<Selected>>,
) -> BarView {
    if pawns.iter().any(|kind| *kind == UnitKind::Pawn) {
        return BarView::Pawns;
    }
    let Some((entity, building, foundation, queue)) = buildings.iter().next() else {
        return BarView::Hidden;
    };
    BarView::Building {
        entity,
        kind: building.kind,
        foundation,
        queue: queue
            .map(|q| q.items.iter().map(|t| t.unit).collect())
            .unwrap_or_default(),
    }
}

fn rebuild_command_bar(
    mut commands: Commands,
    balance: Res<Balance>,
    unlocks: Res<Unlocks>,
    mut view: ResMut<BarView>,
    pawns: Query<&UnitKind, (With<Selected>, With<Unit>)>,
    buildings: Query<(Entity, &Building, Has<Foundation>, Option<&TrainingQueue>), With<Selected>>,
    root: Single<(Entity, &mut Node), With<CommandBarRoot>>,
) {
    let wanted = current_view(&pawns, &buildings);
    if *view == wanted && !unlocks.is_changed() {
        return;
    }
    let (root, mut node) = root.into_inner();
    commands.entity(root).despawn_children();
    node.display = match wanted {
        BarView::Hidden => Display::None,
        _ => Display::Flex,
    };
    match &wanted {
        BarView::Hidden => {}
        BarView::Pawns => spawn_build_panel(&mut commands, root, &balance, &unlocks),
        BarView::Building {
            entity,
            kind,
            foundation: true,
            ..
        } => spawn_foundation_panel(&mut commands, root, &balance, *entity, *kind),
        BarView::Building {
            entity,
            kind,
            queue,
            ..
        } => spawn_building_panel(
            &mut commands,
            root,
            &balance,
            &unlocks,
            *entity,
            *kind,
            queue,
        ),
    }
    *view = wanted;
}

fn text(content: impl Into<String>, size: f32) -> impl Bundle {
    (
        Text::new(content),
        TextFont::from_font_size(size),
        TextColor(TEXT_COLOR),
    )
}

fn column(commands: &mut Commands, parent: Entity) -> Entity {
    commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(4.0),
                ..default()
            },
            ChildOf(parent),
        ))
        .id()
}

fn row(commands: &mut Commands, parent: Entity) -> Entity {
    commands
        .spawn((
            Node {
                column_gap: Val::Px(8.0),
                align_items: AlignItems::Center,
                ..default()
            },
            ChildOf(parent),
        ))
        .id()
}

fn spawn_button(
    commands: &mut Commands,
    parent: Entity,
    action: CommandAction,
    lines: [String; 2],
    width: f32,
) -> Entity {
    let [title, detail] = lines;
    commands
        .spawn((
            Button,
            Hovered::default(),
            action,
            Node {
                width: Val::Px(width),
                height: Val::Px(60.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: Val::Px(2.0),
                border_radius: BorderRadius::all(Val::Px(6.0)),
                ..default()
            },
            BackgroundColor(BUTTON_COLOR),
            ChildOf(parent),
        ))
        .with_children(|button| {
            button.spawn(text(title, LABEL_SIZE));
            button.spawn(text(detail, SMALL_SIZE));
        })
        .id()
}

fn spawn_progress_bar(commands: &mut Commands, parent: Entity, of: ProgressOf, width: f32) {
    commands
        .spawn((
            Node {
                width: Val::Px(width),
                height: Val::Px(8.0),
                border_radius: BorderRadius::all(Val::Px(3.0)),
                ..default()
            },
            BackgroundColor(PROGRESS_BACK_COLOR),
            ChildOf(parent),
        ))
        .with_child((
            of,
            Node {
                width: Val::Percent(0.0),
                height: Val::Percent(100.0),
                border_radius: BorderRadius::all(Val::Px(3.0)),
                ..default()
            },
            BackgroundColor(PROGRESS_FILL_COLOR),
        ));
}

fn spawn_hint(commands: &mut Commands, parent: Entity) {
    commands.spawn((
        BarHint,
        Text::new(""),
        TextFont::from_font_size(SMALL_SIZE),
        TextColor(WARNING_COLOR),
        ChildOf(parent),
    ));
}

fn spawn_build_panel(commands: &mut Commands, root: Entity, balance: &Balance, unlocks: &Unlocks) {
    let info = column(commands, root);
    commands.spawn((text("Construir", TITLE_SIZE), ChildOf(info)));
    spawn_hint(commands, info);
    let buttons = row(commands, root);
    for kind in BuildingKind::BUILDABLE {
        let cost = wood_label(balance.building(kind).wood_cost);
        spawn_button(
            commands,
            buttons,
            CommandAction::Place(kind),
            [
                kind.name().to_owned(),
                cost_or_locked(unlocks.allows_building(kind), cost),
            ],
            104.0,
        );
    }
}

fn spawn_foundation_panel(
    commands: &mut Commands,
    root: Entity,
    balance: &Balance,
    entity: Entity,
    kind: BuildingKind,
) {
    let info = column(commands, root);
    commands.spawn((
        text(format!("{} - Fundação", kind.name()), TITLE_SIZE),
        ChildOf(info),
    ));
    spawn_progress_bar(commands, info, ProgressOf::Foundation(entity), 200.0);
    spawn_hint(commands, info);
    let refund = balance.building(kind).wood_cost;
    spawn_button(
        commands,
        root,
        CommandAction::CancelFoundation(entity),
        ["Cancelar".to_owned(), format!("+{}", wood_label(refund))],
        104.0,
    );
}

fn spawn_building_panel(
    commands: &mut Commands,
    root: Entity,
    balance: &Balance,
    unlocks: &Unlocks,
    entity: Entity,
    kind: BuildingKind,
    queue: &[UnitKind],
) {
    let info = column(commands, root);
    commands.spawn((text(kind.name(), TITLE_SIZE), ChildOf(info)));
    if kind == BuildingKind::House {
        commands.spawn((
            text(
                format!("+{} de população", balance.house_population_bonus),
                SMALL_SIZE,
            ),
            ChildOf(info),
        ));
    }
    spawn_hint(commands, info);
    spawn_training_controls(commands, root, balance, unlocks, entity, kind, queue);
    if can_demolish(kind, false) {
        let refund = demolish_refund(
            balance.building(kind).wood_cost,
            balance.demolish_refund_fraction,
        );
        spawn_button(
            commands,
            root,
            CommandAction::Demolish(entity),
            ["Demolir".to_owned(), format!("+{}", wood_label(refund))],
            104.0,
        );
    }
}

fn spawn_training_controls(
    commands: &mut Commands,
    root: Entity,
    balance: &Balance,
    unlocks: &Unlocks,
    entity: Entity,
    kind: BuildingKind,
    queue: &[UnitKind],
) {
    if kind.trains().is_empty() {
        return;
    }
    let buttons = row(commands, root);
    for unit in kind.trains() {
        let cost = gold_label(balance.training(*unit).gold_cost);
        spawn_button(
            commands,
            buttons,
            CommandAction::Train {
                building: entity,
                unit: *unit,
            },
            [
                unit_name(*unit).to_owned(),
                cost_or_locked(unlocks.allows_unit(*unit), cost),
            ],
            104.0,
        );
    }
    if queue.is_empty() {
        return;
    }
    let slots = row(commands, root);
    for (index, unit) in queue.iter().enumerate() {
        let slot = column(commands, slots);
        spawn_button(
            commands,
            slot,
            CommandAction::CancelTraining {
                building: entity,
                index,
            },
            [unit_name(*unit).to_owned(), "cancelar".to_owned()],
            84.0,
        );
        spawn_progress_bar(commands, slot, ProgressOf::Training(entity, index), 84.0);
    }
}

fn is_enabled(
    action: CommandAction,
    balance: &Balance,
    unlocks: &Unlocks,
    stockpile: &Stockpile,
    population: &Population,
    queues: &Query<&TrainingQueue>,
) -> bool {
    if !is_unlocked(action, unlocks) {
        return false;
    }
    match action {
        CommandAction::Place(kind) => stockpile.wood >= balance.building(kind).wood_cost,
        CommandAction::Train { building, unit } => {
            let queue_full = queues
                .get(building)
                .is_ok_and(|q| q.items.len() >= balance.training_queue_limit);
            stockpile.gold >= balance.training(unit).gold_cost
                && population.has_room()
                && !queue_full
        }
        CommandAction::CancelTraining { .. }
        | CommandAction::CancelFoundation(_)
        | CommandAction::Demolish(_) => true,
    }
}

fn refresh_command_bar(
    balance: Res<Balance>,
    unlocks: Res<Unlocks>,
    stockpile: Res<Stockpile>,
    population: Res<Population>,
    placement: Res<Placement>,
    view: Res<BarView>,
    queues: Query<&TrainingQueue>,
    foundations: Query<&Foundation>,
    rally_points: Query<(), With<RallyPoint>>,
    mut buttons: Query<(&CommandAction, &Hovered, &mut BackgroundColor, &Children)>,
    mut texts: Query<&mut TextColor>,
    mut fills: Query<(&ProgressOf, &mut Node)>,
    mut hints: Query<&mut Text, With<BarHint>>,
) {
    for (action, hovered, mut background, children) in &mut buttons {
        let enabled = is_enabled(
            *action,
            &balance,
            &unlocks,
            &stockpile,
            &population,
            &queues,
        );
        background.0 = match (enabled, hovered.get()) {
            (false, _) => BUTTON_DISABLED_COLOR,
            (true, false) => BUTTON_COLOR,
            (true, true) => BUTTON_HOVER_COLOR,
        };
        for child in children {
            if let Ok(mut color) = texts.get_mut(*child) {
                color.0 = if enabled {
                    TEXT_COLOR
                } else {
                    DISABLED_TEXT_COLOR
                };
            }
        }
    }
    for (of, mut node) in &mut fills {
        let fraction = match *of {
            ProgressOf::Foundation(entity) => foundations.get(entity).map_or(1.0, |f| f.progress),
            ProgressOf::Training(entity, index) => queues
                .get(entity)
                .ok()
                .and_then(|q| q.items.get(index))
                .map_or(0.0, |t| t.elapsed / balance.training(t.unit).train_secs),
        };
        node.width = Val::Percent(fraction.clamp(0.0, 1.0) * 100.0);
    }
    let hint = match &*view {
        BarView::Pawns if placement.0.is_some() => "Clique esquerdo posiciona, Esc cancela",
        BarView::Building {
            kind,
            foundation: false,
            ..
        } if !kind.trains().is_empty() => {
            match (
                population.has_room(),
                rally_points.contains(bar_entity(&view)),
            ) {
                (false, _) => "População cheia: construa casas",
                (true, false) => "Clique direito: ponto de encontro",
                (true, true) => "",
            }
        }
        _ => "",
    };
    for mut text in &mut hints {
        if text.0 != hint {
            text.0 = hint.to_owned();
        }
    }
}

fn bar_entity(view: &BarView) -> Entity {
    match view {
        BarView::Building { entity, .. } => *entity,
        _ => Entity::PLACEHOLDER,
    }
}

fn press_command_button(
    activate: On<Activate>,
    balance: Res<Balance>,
    unlocks: Res<Unlocks>,
    stockpile: Res<Stockpile>,
    population: Res<Population>,
    queues: Query<&TrainingQueue>,
    mut placement: ResMut<Placement>,
    buttons: Query<&CommandAction>,
    mut orders: MessageWriter<Order>,
) {
    let Ok(action) = buttons.get(activate.event().entity) else {
        return;
    };
    if !is_enabled(
        *action,
        &balance,
        &unlocks,
        &stockpile,
        &population,
        &queues,
    ) {
        return;
    }
    let kind = match *action {
        CommandAction::Place(kind) => {
            placement.0 = Some(kind);
            return;
        }
        CommandAction::Train { building, unit } => OrderKind::Train { building, unit },
        CommandAction::CancelTraining { building, index } => {
            OrderKind::CancelTraining { building, index }
        }
        CommandAction::CancelFoundation(entity) => OrderKind::CancelFoundation(entity),
        CommandAction::Demolish(entity) => OrderKind::Demolish(entity),
    };
    orders.write(Order {
        units: Vec::new(),
        kind,
    });
}

type CameraQuery<'w, 's> =
    Single<'w, 's, (&'static Camera, &'static GlobalTransform), With<MainCamera>>;

struct PlacementCheck {
    min: IVec2,
    footprint: Footprint,
    valid: bool,
}

fn check_placement(
    kind: BuildingKind,
    cursor: Vec2,
    balance: &Balance,
    stockpile: &Stockpile,
    grid: &Grid,
    blockers: impl IntoIterator<Item = Vec2>,
) -> PlacementCheck {
    let stats = balance.building(kind);
    let min = footprint_min_under(cursor, stats.size);
    let valid = stockpile.wood >= stats.wood_cost
        && placement_valid(grid, min, stats.size, blockers, balance.unit_radius);
    PlacementCheck {
        min,
        footprint: Footprint {
            min,
            size: stats.size,
        },
        valid,
    }
}

type BlockerQuery<'w, 's> = Query<
    'w,
    's,
    &'static Transform,
    (
        Or<(With<Unit>, (With<Source>, Without<Footprint>))>,
        Without<PlacementPreview>,
    ),
>;

fn blocker_positions(blockers: &BlockerQuery) -> Vec<Vec2> {
    blockers.iter().map(|t| t.translation.truncate()).collect()
}

fn place_or_cancel(
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    over_ui: Res<PointerOverUi>,
    balance: Res<Balance>,
    stockpile: Res<Stockpile>,
    grid: Res<Grid>,
    mut placement: ResMut<Placement>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: CameraQuery,
    blockers: BlockerQuery,
    selected: Query<(Entity, &UnitKind), (With<Selected>, With<Unit>)>,
    mut orders: MessageWriter<Order>,
) {
    let Some(kind) = placement.0 else {
        return;
    };
    if keys.just_pressed(KeyCode::Escape) || mouse.just_pressed(MouseButton::Right) {
        placement.0 = None;
        return;
    }
    if !mouse.just_pressed(MouseButton::Left) || over_ui.0 {
        return;
    }
    let (camera, camera_transform) = *camera;
    let Some(cursor) = cursor_world(&window, camera, camera_transform) else {
        return;
    };
    let check = check_placement(
        kind,
        cursor,
        &balance,
        &stockpile,
        &grid,
        blocker_positions(&blockers),
    );
    if !check.valid {
        return;
    }
    let units = selected
        .iter()
        .filter(|(_, kind)| **kind == UnitKind::Pawn)
        .map(|(e, _)| e)
        .collect();
    orders.write(Order {
        units,
        kind: OrderKind::Build {
            kind,
            tile: check.min,
        },
    });
    if !keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]) {
        placement.0 = None;
    }
}

fn show_placement_preview(
    mut commands: Commands,
    mut gizmos: Gizmos,
    asset_server: Res<AssetServer>,
    balance: Res<Balance>,
    stockpile: Res<Stockpile>,
    grid: Res<Grid>,
    placement: Res<Placement>,
    fallback: Res<FallbackCursor>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: CameraQuery,
    blockers: BlockerQuery,
    mut preview: Query<(Entity, &PlacementPreview, &mut Transform, &mut Sprite)>,
) {
    let Some(kind) = placement.0 else {
        for (entity, ..) in &preview {
            commands.entity(entity).despawn();
        }
        return;
    };
    let (camera, camera_transform) = *camera;
    let Some(cursor) = cursor_world(&window, camera, camera_transform).or(fallback.0) else {
        return;
    };
    let check = check_placement(
        kind,
        cursor,
        &balance,
        &stockpile,
        &grid,
        blocker_positions(&blockers),
    );
    let color = if check.valid {
        PREVIEW_VALID_COLOR
    } else {
        PREVIEW_INVALID_COLOR
    };
    let area = footprint_rect(&check.footprint);
    gizmos.rect_2d(area.center(), area.size(), color);
    let position = building_anchor(&check.footprint).extend(PREVIEW_Z);
    match preview.single_mut() {
        Ok((_, shown, mut transform, mut sprite)) if shown.0 == kind => {
            transform.translation = position;
            sprite.color = color;
        }
        Ok((entity, ..)) => {
            commands.entity(entity).despawn();
        }
        Err(_) => {
            let (mut sprite, anchor) = building_sprite(&asset_server, kind, 0);
            sprite.color = color;
            commands.spawn((
                Name::new("PlacementPreview"),
                PlacementPreview(kind),
                sprite,
                anchor,
                Transform::from_translation(position),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cost_labels_name_the_resource() {
        assert_eq!(wood_label(40), "40 madeira");
        assert_eq!(gold_label(25), "25 ouro");
    }

    #[test]
    fn locked_buttons_show_unlock_label_instead_of_cost() {
        assert_eq!(cost_or_locked(false, wood_label(80)), "Desbloqueio");
        assert_eq!(cost_or_locked(true, wood_label(80)), "80 madeira");
    }

    #[test]
    fn without_unlocks_lancer_archery_and_monastery_buttons_are_unavailable() {
        let locked = Unlocks::default();
        let building = Entity::PLACEHOLDER;
        let lancer = CommandAction::Train {
            building,
            unit: UnitKind::Lancer,
        };
        let warrior = CommandAction::Train {
            building,
            unit: UnitKind::Warrior,
        };
        let archery = CommandAction::Place(BuildingKind::Archery);
        let monastery = CommandAction::Place(BuildingKind::Monastery);
        let house = CommandAction::Place(BuildingKind::House);
        for action in [lancer, archery, monastery] {
            assert!(!is_unlocked(action, &locked));
            assert!(is_unlocked(action, &Unlocks::all()));
        }
        assert!(is_unlocked(warrior, &locked));
        assert!(is_unlocked(house, &locked));
    }

    #[test]
    fn placement_check_requires_wood_and_free_grass() {
        let balance = Balance::default();
        let grid = Grid::default();
        let cursor = crate::grid::tile_center(IVec2::new(12, 6));
        let rich = Stockpile {
            wood: 500,
            ..default()
        };
        let poor = Stockpile::default();
        assert!(check_placement(BuildingKind::House, cursor, &balance, &rich, &grid, []).valid);
        assert!(!check_placement(BuildingKind::House, cursor, &balance, &poor, &grid, []).valid);
        assert!(
            !check_placement(
                BuildingKind::House,
                cursor,
                &balance,
                &rich,
                &grid,
                [cursor]
            )
            .valid
        );
    }
}
