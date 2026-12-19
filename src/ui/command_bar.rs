use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use bevy::window::PrimaryWindow;

use crate::buildings::repair::{Repairing, can_demolish, demolish_refund};
use crate::buildings::{
    Building, BuildingKind, Constructing, Foundation, Population, RallyPoint, TrainingQueue,
    building_anchor, building_image_path, building_sprite, footprint_min_under, placement_valid,
};
use crate::cards::effects::Unlocks;
use crate::core::balance::Balance;
use crate::core::grid::Grid;
use crate::core::orders::{Order, OrderKind};
use crate::economy::{Gathering, ResourceKind, Source, Stockpile, footprint_rect};
use crate::ui::kit::{
    CREAM, HEALTH_COLOR, Icon, KitButton, MUTED_CREAM, Skin, TRACK_COLOR, Tone, WARNING_CREAM,
    avatar_path, bar_fill, bar_frame, bold_text, fill_width, icon_path, kit_button,
    set_button_enabled, set_text, set_width, skin_image, text,
};
use crate::ui::wave_preview::kind_name;
use crate::units::combat::Health;
use crate::units::selection::{Selected, WorldInput, cursor_world};
use crate::units::{Unit, UnitKind};
use crate::world::camera::MainCamera;
use crate::world::map::Footprint;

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
                    rebuild_selection_panel,
                    refresh_selection_panel,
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
struct SelectionPanel;

#[derive(Component, Clone, Copy)]
struct BarSize(Vec2);

#[derive(Component, Clone, Copy)]
struct HealthFill(Entity);

#[derive(Component, Clone, Copy)]
struct HealthText(Entity);

#[derive(Component, Clone, Copy)]
struct ActivityText(Entity);

#[derive(Component)]
struct PlacementPreview(BuildingKind);

#[derive(Component, Clone, Copy, Debug, PartialEq)]
enum CommandAction {
    Place(BuildingKind),
    Train { building: Entity, unit: UnitKind },
    CancelTraining { building: Entity, index: usize },
    CancelFoundation(Entity),
    Demolish(Entity),
    Stop,
    Hold,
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
    Troops,
    Building {
        entity: Entity,
        kind: BuildingKind,
        foundation: bool,
        queue: Vec<UnitKind>,
    },
}

const PREVIEW_VALID_COLOR: Color = Color::srgba(0.55, 1.0, 0.55, 0.7);
const PREVIEW_INVALID_COLOR: Color = Color::srgba(1.0, 0.4, 0.4, 0.7);
const PREVIEW_Z: f32 = 40.0;
const PROGRESS_COLOR: Color = Color::srgb(0.95, 0.78, 0.3);
pub const COMMAND_BAR_HEIGHT: f32 = 172.0;
pub const POWERS_AREA_WIDTH: f32 = 330.0;
const SELECTION_WIDTH: f32 = 300.0;
const TITLE_SIZE: f32 = 20.0;
const LABEL_SIZE: f32 = 15.0;
const SMALL_SIZE: f32 = 13.0;
const BUTTON_SIZE: Vec2 = Vec2::new(92.0, 108.0);
const QUEUE_SIZE: Vec2 = Vec2::new(64.0, 70.0);
const BUTTON_ART: f32 = 46.0;
const PORTRAIT_SIZE: f32 = 84.0;
const SMALL_PORTRAIT: f32 = 44.0;
const MAX_PORTRAITS: usize = 10;
const HEALTH_BAR_SIZE: Vec2 = Vec2::new(150.0, 22.0);
const MINI_BAR_SIZE: Vec2 = Vec2::new(40.0, 6.0);
const PROGRESS_BAR_SIZE: Vec2 = Vec2::new(200.0, 20.0);

pub fn unit_name(kind: UnitKind) -> &'static str {
    match kind {
        UnitKind::Pawn => "Peão",
        UnitKind::Warrior => "Guerreiro",
        UnitKind::Lancer => "Lanceiro",
        UnitKind::Archer => "Arqueiro",
        UnitKind::Monk => "Monge",
    }
}

pub fn unit_avatar(kind: UnitKind) -> u32 {
    match kind {
        UnitKind::Warrior => 1,
        UnitKind::Archer => 2,
        UnitKind::Lancer => 3,
        UnitKind::Monk => 4,
        UnitKind::Pawn => 5,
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

pub fn health_label(health: Health) -> String {
    format!(
        "Vida {}/{}",
        health.current.max(0.0).ceil() as u32,
        health.max.round() as u32
    )
}

pub fn pawn_activity(
    gathering: Option<ResourceKind>,
    constructing: bool,
    repairing: bool,
) -> &'static str {
    match (gathering, constructing, repairing) {
        (Some(ResourceKind::Wood), ..) => "Cortando madeira",
        (Some(ResourceKind::Gold), ..) => "Minerando ouro",
        (Some(ResourceKind::Meat), ..) => "Caçando ovelhas",
        (None, true, _) => "Construindo",
        (None, false, true) => "Reparando",
        (None, false, false) => "Parado",
    }
}

pub fn selection_summary(kinds: &[UnitKind]) -> String {
    let mut parts: Vec<String> = Vec::new();
    for kind in [
        UnitKind::Warrior,
        UnitKind::Lancer,
        UnitKind::Archer,
        UnitKind::Monk,
        UnitKind::Pawn,
    ] {
        let count = kinds.iter().filter(|k| **k == kind).count();
        if count > 0 {
            parts.push(format!("{count} {}", kind_name(kind, count)));
        }
    }
    parts.join(" · ")
}

fn is_unlocked(action: CommandAction, unlocks: &Unlocks) -> bool {
    match action {
        CommandAction::Place(kind) => unlocks.allows_building(kind),
        CommandAction::Train { unit, .. } => unlocks.allows_unit(unit),
        CommandAction::CancelTraining { .. }
        | CommandAction::CancelFoundation(_)
        | CommandAction::Demolish(_)
        | CommandAction::Stop
        | CommandAction::Hold => true,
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

fn spawn_command_bar(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands
        .spawn((
            Name::new("CommandBar"),
            BlocksWorldPointer,
            Hovered::default(),
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(0.0),
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                height: Val::Px(COMMAND_BAR_HEIGHT),
                padding: UiRect::new(Val::Px(26.0), Val::Px(24.0), Val::Px(20.0), Val::Px(28.0)),
                column_gap: Val::Px(14.0),
                align_items: AlignItems::Center,
                ..default()
            },
            skin_image(&asset_server, Skin::Wood),
        ))
        .with_children(|bar| {
            bar.spawn((
                SelectionPanel,
                Node {
                    width: Val::Px(SELECTION_WIDTH),
                    height: Val::Percent(100.0),
                    flex_shrink: 0.0,
                    column_gap: Val::Px(12.0),
                    align_items: AlignItems::Center,
                    ..default()
                },
            ));
            bar.spawn((
                CommandBarRoot,
                Node {
                    flex_grow: 1.0,
                    height: Val::Percent(100.0),
                    column_gap: Val::Px(10.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
            ));
            bar.spawn(Node {
                width: Val::Px(POWERS_AREA_WIDTH),
                flex_shrink: 0.0,
                ..default()
            });
        });
}

fn current_view(
    units: &Query<&UnitKind, (With<Selected>, With<Unit>)>,
    buildings: &Query<(Entity, &Building, Has<Foundation>, Option<&TrainingQueue>), With<Selected>>,
) -> BarView {
    if units.iter().any(|kind| *kind == UnitKind::Pawn) {
        return BarView::Pawns;
    }
    if !units.is_empty() {
        return BarView::Troops;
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
    asset_server: Res<AssetServer>,
    balance: Res<Balance>,
    unlocks: Res<Unlocks>,
    mut view: ResMut<BarView>,
    units: Query<&UnitKind, (With<Selected>, With<Unit>)>,
    buildings: Query<(Entity, &Building, Has<Foundation>, Option<&TrainingQueue>), With<Selected>>,
    root: Single<Entity, With<CommandBarRoot>>,
) {
    let wanted = current_view(&units, &buildings);
    if *view == wanted && !unlocks.is_changed() {
        return;
    }
    let root = *root;
    commands.entity(root).despawn_children();
    let mut bar = BarBuilder {
        commands: &mut commands,
        asset_server: &asset_server,
        balance: &balance,
        unlocks: &unlocks,
    };
    match &wanted {
        BarView::Hidden => bar.hidden_panel(root),
        BarView::Pawns => bar.build_panel(root),
        BarView::Troops => bar.troop_panel(root),
        BarView::Building {
            entity,
            kind,
            foundation: true,
            ..
        } => bar.foundation_panel(root, *entity, *kind),
        BarView::Building {
            entity,
            kind,
            queue,
            ..
        } => bar.building_panel(root, *entity, *kind, queue),
    }
    *view = wanted;
}

enum ButtonArt {
    Image(&'static str),
    Avatar(UnitKind),
    Icon(Icon),
}

struct BarBuilder<'a, 'w, 's> {
    commands: &'a mut Commands<'w, 's>,
    asset_server: &'a AssetServer,
    balance: &'a Balance,
    unlocks: &'a Unlocks,
}

impl BarBuilder<'_, '_, '_> {
    fn column(&mut self, parent: Entity) -> Entity {
        self.commands
            .spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::Center,
                    row_gap: Val::Px(4.0),
                    ..default()
                },
                ChildOf(parent),
            ))
            .id()
    }

    fn row(&mut self, parent: Entity) -> Entity {
        self.commands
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

    fn label(&mut self, parent: Entity, content: impl Into<String>, size: f32, color: Color) {
        self.commands
            .spawn((text(content, size, color), ChildOf(parent)));
    }

    fn hint(&mut self, parent: Entity) {
        self.commands.spawn((
            BarHint,
            text("", SMALL_SIZE, WARNING_CREAM),
            ChildOf(parent),
        ));
    }

    fn art(&mut self, parent: Entity, art: ButtonArt, size: f32) {
        let image = match art {
            ButtonArt::Image(path) => ImageNode::new(self.asset_server.load(path)),
            ButtonArt::Avatar(kind) => {
                ImageNode::new(self.asset_server.load(avatar_path(unit_avatar(kind))))
            }
            ButtonArt::Icon(kind) => ImageNode::new(self.asset_server.load(icon_path(kind))),
        };
        self.commands.spawn((
            image,
            Node {
                height: Val::Px(size),
                max_width: Val::Px(size * 1.4),
                ..default()
            },
            ChildOf(parent),
        ));
    }

    fn button(
        &mut self,
        parent: Entity,
        action: CommandAction,
        art: ButtonArt,
        lines: [String; 2],
        size: Vec2,
    ) -> Entity {
        let [title, detail] = lines;
        let tone = match action {
            CommandAction::CancelTraining { .. }
            | CommandAction::CancelFoundation(_)
            | CommandAction::Demolish(_) => Tone::Red,
            _ => Tone::Blue,
        };
        let button = self
            .commands
            .spawn((
                action,
                kit_button(self.asset_server, tone),
                Node {
                    width: Val::Px(size.x),
                    height: Val::Px(size.y),
                    flex_shrink: 0.0,
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(1.0),
                    padding: UiRect::bottom(Val::Px(4.0)),
                    ..default()
                },
                ChildOf(parent),
            ))
            .id();
        let art_size = if size.y < BUTTON_SIZE.y {
            size.y * 0.45
        } else {
            BUTTON_ART
        };
        self.art(button, art, art_size);
        let title_size = if size.y < BUTTON_SIZE.y {
            SMALL_SIZE - 1.0
        } else {
            LABEL_SIZE
        };
        self.commands
            .spawn((bold_text(title, title_size), ChildOf(button)));
        if !detail.is_empty() {
            self.commands
                .spawn((bold_text(detail, SMALL_SIZE - 1.0), ChildOf(button)));
        }
        button
    }

    fn progress_bar(&mut self, parent: Entity, of: ProgressOf, size: Vec2) {
        let frame = self
            .commands
            .spawn((bar_frame(self.asset_server, size), ChildOf(parent)))
            .id();
        self.commands.spawn((
            of,
            BarSize(size),
            bar_fill(size.y, PROGRESS_COLOR),
            ChildOf(frame),
        ));
    }

    fn hidden_panel(&mut self, root: Entity) {
        let info = self.column(root);
        self.label(
            info,
            "Selecione peões para construir",
            LABEL_SIZE,
            MUTED_CREAM,
        );
        self.label(
            info,
            "ou uma construção para treinar tropas",
            LABEL_SIZE,
            MUTED_CREAM,
        );
    }

    fn build_panel(&mut self, root: Entity) {
        let column = self.column(root);
        let buttons = self.row(column);
        for kind in BuildingKind::BUILDABLE {
            let cost = wood_label(self.balance.building(kind).wood_cost);
            let unlocked = self.unlocks.allows_building(kind);
            self.button(
                buttons,
                CommandAction::Place(kind),
                ButtonArt::Image(building_image_path(kind)),
                [kind.name().to_owned(), cost_or_locked(unlocked, cost)],
                BUTTON_SIZE,
            );
        }
        self.hint(column);
    }

    fn troop_panel(&mut self, root: Entity) {
        let column = self.column(root);
        let buttons = self.row(column);
        self.button(
            buttons,
            CommandAction::Stop,
            ButtonArt::Icon(Icon::Close),
            ["Parar".to_owned(), "X".to_owned()],
            BUTTON_SIZE,
        );
        self.button(
            buttons,
            CommandAction::Hold,
            ButtonArt::Icon(Icon::Shield),
            ["Segurar".to_owned(), "H".to_owned()],
            BUTTON_SIZE,
        );
        self.label(
            column,
            "A + clique direito: mover atacando",
            SMALL_SIZE,
            MUTED_CREAM,
        );
    }

    fn foundation_panel(&mut self, root: Entity, entity: Entity, kind: BuildingKind) {
        let info = self.column(root);
        self.label(info, "Obra em andamento", LABEL_SIZE, CREAM);
        self.progress_bar(info, ProgressOf::Foundation(entity), PROGRESS_BAR_SIZE);
        self.hint(info);
        let refund = self.balance.building(kind).wood_cost;
        self.button(
            root,
            CommandAction::CancelFoundation(entity),
            ButtonArt::Icon(Icon::Close),
            ["Cancelar".to_owned(), format!("+{}", wood_label(refund))],
            BUTTON_SIZE,
        );
    }

    fn building_panel(
        &mut self,
        root: Entity,
        entity: Entity,
        kind: BuildingKind,
        queue: &[UnitKind],
    ) {
        let info = self.column(root);
        if kind == BuildingKind::House {
            self.label(
                info,
                format!("+{} de população", self.balance.house_population_bonus),
                LABEL_SIZE,
                CREAM,
            );
        }
        self.hint(info);
        self.training_controls(root, entity, kind, queue);
        if can_demolish(kind, false) {
            let refund = demolish_refund(
                self.balance.building(kind).wood_cost,
                self.balance.demolish_refund_fraction,
            );
            self.button(
                root,
                CommandAction::Demolish(entity),
                ButtonArt::Icon(Icon::Hammer),
                ["Demolir".to_owned(), format!("+{}", wood_label(refund))],
                BUTTON_SIZE,
            );
        }
    }

    fn training_controls(
        &mut self,
        root: Entity,
        entity: Entity,
        kind: BuildingKind,
        queue: &[UnitKind],
    ) {
        if kind.trains().is_empty() {
            return;
        }
        let buttons = self.row(root);
        for unit in kind.trains() {
            let cost = gold_label(self.balance.training(*unit).gold_cost);
            let unlocked = self.unlocks.allows_unit(*unit);
            self.button(
                buttons,
                CommandAction::Train {
                    building: entity,
                    unit: *unit,
                },
                ButtonArt::Avatar(*unit),
                [unit_name(*unit).to_owned(), cost_or_locked(unlocked, cost)],
                BUTTON_SIZE,
            );
        }
        if queue.is_empty() {
            return;
        }
        let slots = self.row(root);
        for (index, unit) in queue.iter().enumerate() {
            let slot = self.column(slots);
            self.button(
                slot,
                CommandAction::CancelTraining {
                    building: entity,
                    index,
                },
                ButtonArt::Avatar(*unit),
                ["cancelar".to_owned(), String::new()],
                QUEUE_SIZE,
            );
            self.progress_bar(
                slot,
                ProgressOf::Training(entity, index),
                Vec2::new(QUEUE_SIZE.x, 14.0),
            );
        }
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
        | CommandAction::Demolish(_)
        | CommandAction::Stop
        | CommandAction::Hold => true,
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
    mut buttons: Query<(&CommandAction, &mut KitButton)>,
    mut fills: Query<(&ProgressOf, &BarSize, &mut Node)>,
    mut hints: Query<&mut Text, With<BarHint>>,
) {
    for (action, mut button) in &mut buttons {
        let enabled = is_enabled(
            *action,
            &balance,
            &unlocks,
            &stockpile,
            &population,
            &queues,
        );
        set_button_enabled(&mut button, enabled);
    }
    for (of, size, mut node) in &mut fills {
        let fraction = match *of {
            ProgressOf::Foundation(entity) => foundations.get(entity).map_or(1.0, |f| f.progress),
            ProgressOf::Training(entity, index) => queues
                .get(entity)
                .ok()
                .and_then(|q| q.items.get(index))
                .map_or(0.0, |t| t.elapsed / balance.training(t.unit).train_secs),
        };
        set_width(&mut node, Val::Px(fill_width(size.0.x, size.0.y, fraction)));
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
        set_text(&mut text, hint);
    }
}

fn bar_entity(view: &BarView) -> Entity {
    match view {
        BarView::Building { entity, .. } => *entity,
        _ => Entity::PLACEHOLDER,
    }
}

#[derive(Clone, Debug, PartialEq)]
enum SelectionView {
    Empty,
    Units(Vec<(Entity, UnitKind)>),
    Building(Entity, BuildingKind, bool),
}

fn current_selection(
    units: &Query<(Entity, &UnitKind), (With<Selected>, With<Unit>)>,
    buildings: &Query<(Entity, &Building, Has<Foundation>), With<Selected>>,
) -> SelectionView {
    let mut picked: Vec<(Entity, UnitKind)> = units.iter().map(|(e, k)| (e, *k)).collect();
    if !picked.is_empty() {
        picked.sort_by_key(|(entity, _)| entity.index_u32());
        return SelectionView::Units(picked);
    }
    match buildings.iter().next() {
        Some((entity, building, foundation)) => {
            SelectionView::Building(entity, building.kind, foundation)
        }
        None => SelectionView::Empty,
    }
}

fn rebuild_selection_panel(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut shown: Local<Option<SelectionView>>,
    units: Query<(Entity, &UnitKind), (With<Selected>, With<Unit>)>,
    buildings: Query<(Entity, &Building, Has<Foundation>), With<Selected>>,
    panel: Single<Entity, With<SelectionPanel>>,
) {
    let wanted = current_selection(&units, &buildings);
    if shown.as_ref() == Some(&wanted) {
        return;
    }
    let panel = *panel;
    commands.entity(panel).despawn_children();
    let asset_server = asset_server.clone();
    commands.entity(panel).with_children(|panel| match &wanted {
        SelectionView::Empty => {
            panel.spawn(text("Nada selecionado", LABEL_SIZE, MUTED_CREAM));
        }
        SelectionView::Units(picked) if picked.len() == 1 => {
            let (entity, kind) = picked[0];
            spawn_portrait_card(
                panel,
                &asset_server,
                entity,
                ImageNode::new(asset_server.load(avatar_path(unit_avatar(kind)))),
                unit_name(kind).to_owned(),
                kind == UnitKind::Pawn,
            );
        }
        SelectionView::Units(picked) => spawn_group(panel, &asset_server, picked),
        SelectionView::Building(entity, kind, foundation) => {
            let name = if *foundation {
                format!("{} · fundação", kind.name())
            } else {
                kind.name().to_owned()
            };
            spawn_portrait_card(
                panel,
                &asset_server,
                *entity,
                ImageNode::new(asset_server.load(building_image_path(*kind))),
                name,
                false,
            );
        }
    });
    *shown = Some(wanted);
}

fn spawn_portrait_card(
    panel: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    entity: Entity,
    portrait: ImageNode,
    name: String,
    show_activity: bool,
) {
    panel.spawn((
        portrait,
        Node {
            height: Val::Px(PORTRAIT_SIZE),
            max_width: Val::Px(PORTRAIT_SIZE * 1.3),
            flex_shrink: 0.0,
            ..default()
        },
    ));
    panel
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(4.0),
            ..default()
        })
        .with_children(|info| {
            info.spawn(text(name, TITLE_SIZE, CREAM));
            info.spawn((HealthText(entity), text("", SMALL_SIZE, CREAM)));
            info.spawn(bar_frame(asset_server, HEALTH_BAR_SIZE))
                .with_child((
                    HealthFill(entity),
                    BarSize(HEALTH_BAR_SIZE),
                    bar_fill(HEALTH_BAR_SIZE.y, HEALTH_COLOR),
                ));
            if show_activity {
                info.spawn((ActivityText(entity), text("", SMALL_SIZE, MUTED_CREAM)));
            }
        });
}

fn spawn_group(
    panel: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    picked: &[(Entity, UnitKind)],
) {
    let kinds: Vec<UnitKind> = picked.iter().map(|(_, kind)| *kind).collect();
    panel
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(6.0),
            ..default()
        })
        .with_children(|column| {
            column
                .spawn(Node {
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: Val::Px(4.0),
                    row_gap: Val::Px(2.0),
                    width: Val::Px(SELECTION_WIDTH),
                    ..default()
                })
                .with_children(|grid| {
                    for (entity, kind) in picked.iter().take(MAX_PORTRAITS) {
                        grid.spawn(Node {
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            ..default()
                        })
                        .with_children(|cell| {
                            cell.spawn((
                                ImageNode::new(asset_server.load(avatar_path(unit_avatar(*kind)))),
                                Node {
                                    width: Val::Px(SMALL_PORTRAIT),
                                    height: Val::Px(SMALL_PORTRAIT),
                                    ..default()
                                },
                            ));
                            cell.spawn((
                                Node {
                                    width: Val::Px(MINI_BAR_SIZE.x),
                                    height: Val::Px(MINI_BAR_SIZE.y),
                                    ..default()
                                },
                                BackgroundColor(TRACK_COLOR),
                            ))
                            .with_child((
                                HealthFill(*entity),
                                BarSize(Vec2::ZERO),
                                Node {
                                    height: Val::Percent(100.0),
                                    width: Val::Percent(100.0),
                                    ..default()
                                },
                                BackgroundColor(HEALTH_COLOR),
                            ));
                        });
                    }
                });
            column.spawn(text(selection_summary(&kinds), LABEL_SIZE, CREAM));
        });
}

fn refresh_selection_panel(
    healths: Query<&Health>,
    pawns: Query<(Option<&Gathering>, Has<Constructing>, Has<Repairing>)>,
    mut fills: Query<(&HealthFill, &BarSize, &mut Node)>,
    mut labels: Query<(&mut Text, Option<&HealthText>, Option<&ActivityText>)>,
) {
    for (fill, size, mut node) in &mut fills {
        let fraction = healths.get(fill.0).map_or(0.0, |h| h.fraction());
        let wanted = if size.0 == Vec2::ZERO {
            Val::Percent(fraction.clamp(0.0, 1.0) * 100.0)
        } else {
            Val::Px(fill_width(size.0.x, size.0.y, fraction))
        };
        set_width(&mut node, wanted);
    }
    for (mut text, health_of, activity_of) in &mut labels {
        if let Some(HealthText(entity)) = health_of {
            if let Ok(health) = healths.get(*entity) {
                set_text(&mut text, health_label(*health));
            }
        } else if let Some(ActivityText(entity)) = activity_of
            && let Ok((gathering, constructing, repairing)) = pawns.get(*entity)
        {
            let activity = pawn_activity(gathering.map(|g| g.kind), constructing, repairing);
            set_text(&mut text, activity);
        }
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
    selected_units: Query<Entity, (With<Selected>, With<Unit>)>,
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
    let mut units = Vec::new();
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
        CommandAction::Stop | CommandAction::Hold => {
            units = selected_units.iter().collect();
            if *action == CommandAction::Stop {
                OrderKind::Stop
            } else {
                OrderKind::HoldPosition
            }
        }
    };
    orders.write(Order { units, kind });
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
    fn selection_summary_groups_units_by_kind() {
        let kinds = [
            UnitKind::Pawn,
            UnitKind::Warrior,
            UnitKind::Warrior,
            UnitKind::Archer,
        ];
        assert_eq!(
            selection_summary(&kinds),
            "2 Guerreiros · 1 Arqueiro · 1 Peão"
        );
        assert_eq!(selection_summary(&[]), "");
    }

    #[test]
    fn pawn_activity_names_the_current_job() {
        assert_eq!(
            pawn_activity(Some(ResourceKind::Wood), false, false),
            "Cortando madeira"
        );
        assert_eq!(pawn_activity(None, true, false), "Construindo");
        assert_eq!(pawn_activity(None, false, true), "Reparando");
        assert_eq!(pawn_activity(None, false, false), "Parado");
    }

    #[test]
    fn health_label_rounds_up_current_life() {
        let health = Health {
            current: 12.2,
            max: 40.0,
        };
        assert_eq!(health_label(health), "Vida 13/40");
    }

    #[test]
    fn every_unit_has_its_own_avatar_from_the_pack() {
        let kinds = [
            UnitKind::Pawn,
            UnitKind::Warrior,
            UnitKind::Lancer,
            UnitKind::Archer,
            UnitKind::Monk,
        ];
        for (i, a) in kinds.iter().enumerate() {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("assets")
                .join(avatar_path(unit_avatar(*a)));
            assert!(path.exists(), "{a:?}");
            for b in &kinds[i + 1..] {
                assert_ne!(unit_avatar(*a), unit_avatar(*b));
            }
        }
    }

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
        let cursor = crate::core::grid::tile_center(IVec2::new(12, 6));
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
