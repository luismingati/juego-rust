use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button};

use crate::board::Board;
use crate::board::lot_at;
use crate::board::view::{ChooseLotHighlights, LotHighlights, PaintLotHighlights};
use crate::rounds::RunPhase;
use crate::rounds::audience::offers::Realms;
use crate::rounds::audience::scene::{
    AudienceTable, Press, Scene, SceneCard, Stage, respond, scene,
};
use crate::rounds::audience::{AnswerAudience, Audience, Tidings};
use crate::ui::hand_view::CardArt;
use crate::ui::kit::{
    CREAM, INK, MUTED_INK, Skin, Tint, Tone, WARNING_CREAM, avatar_path, bold_text, centered_text,
    full_screen_shade, hint_plate, kit_button, set_display, set_text, skin_image, text,
};
use crate::ui::move_view::Cursor;
use crate::ui::pointer::{BlocksWorldPointer, PointerOverUi, WorldInput};

pub struct AudienceViewPlugin;

impl Plugin for AudienceViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AudienceTable>()
            .init_resource::<StagedScene>()
            .add_observer(press_button)
            .add_systems(Startup, (spawn_stages, spawn_tidings))
            .add_systems(
                Update,
                (
                    clear_table.run_if(resource_changed::<Audience>),
                    aim_on_the_board.before(WorldInput),
                    stage_scene,
                    rebuild_stages.run_if(resource_changed::<StagedScene>),
                )
                    .chain(),
            )
            .add_systems(
                Update,
                (
                    highlight_audience_lots
                        .after(ChooseLotHighlights)
                        .after(stage_scene)
                        .before(PaintLotHighlights),
                    tell_tidings,
                ),
            );
    }
}

#[derive(Resource, Clone, Debug, Default, PartialEq)]
struct StagedScene(Option<Scene>);

#[derive(Component)]
struct AudienceScreen;

#[derive(Component)]
struct AudienceBar;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
struct PressButton(Press);

#[derive(Component)]
struct TidingsPlate {
    left: f32,
}

#[derive(Component)]
struct TidingsText;

const BACKDROP: Color = Color::srgba(0.04, 0.05, 0.07, 0.55);
const GAIN: Color = Color::srgb(0.72, 1.0, 0.62);
const RIBBON_SIZE: Vec2 = Vec2::new(440.0, 72.0);
const AVATAR_SIZE: f32 = 92.0;
const CARD_SIZE: Vec2 = Vec2::new(280.0, 270.0);
const NARROW_CARD: f32 = 230.0;
const ART_HEIGHT: f32 = 72.0;
const BADGE_RISE: f32 = 14.0;
const BUTTON_SIZE: Vec2 = Vec2::new(210.0, 50.0);
const BAR_TOP: f32 = 58.0;
const TIDINGS_TOP: f32 = 118.0;
const TIDINGS_SECS: f32 = 5.0;

fn spawn_stages(mut commands: Commands) {
    commands.spawn((
        Name::new("AudienceScreen"),
        AudienceScreen,
        BlocksWorldPointer,
        Hovered::default(),
        full_screen_shade(),
        BackgroundColor(BACKDROP),
        GlobalZIndex(7),
    ));
    commands
        .spawn((
            Name::new("AudienceBarRow"),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                top: Val::Px(BAR_TOP),
                justify_content: JustifyContent::Center,
                ..default()
            },
            GlobalZIndex(7),
            Pickable::IGNORE,
        ))
        .with_child((
            Name::new("AudienceBar"),
            AudienceBar,
            BlocksWorldPointer,
            Hovered::default(),
            Node {
                display: Display::None,
                align_items: AlignItems::Center,
                column_gap: Val::Px(14.0),
                ..default()
            },
        ));
}

fn clear_table(mut table: ResMut<AudienceTable>) {
    table.set_if_neq(AudienceTable::default());
}

fn stage_scene(
    phase: Res<State<RunPhase>>,
    audience: Res<Audience>,
    table: Res<AudienceTable>,
    realms: Realms,
    mut staged: ResMut<StagedScene>,
) {
    let wanted = audience
        .visit
        .as_ref()
        .filter(|_| *phase.get() == RunPhase::Planning)
        .map(|visit| scene(visit, &table, &realms.realm()));
    staged.set_if_neq(StagedScene(wanted));
}

fn press(
    press: Press,
    audience: &Audience,
    realms: &Realms,
    table: &mut AudienceTable,
    answers: &mut MessageWriter<AnswerAudience>,
) {
    let answer = audience
        .visit
        .as_ref()
        .and_then(|visit| respond(press, table, visit, &realms.realm()));
    if let Some(answer) = answer {
        answers.write(answer);
    }
}

fn press_button(
    activate: On<Activate>,
    buttons: Query<&PressButton>,
    audience: Res<Audience>,
    realms: Realms,
    mut table: ResMut<AudienceTable>,
    mut answers: MessageWriter<AnswerAudience>,
) {
    if let Ok(&PressButton(pressed)) = buttons.get(activate.event().entity) {
        press(pressed, &audience, &realms, &mut table, &mut answers);
    }
}

fn aim_on_the_board(
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    over_ui: Res<PointerOverUi>,
    board: Res<Board>,
    cursor: Cursor,
    staged: Res<StagedScene>,
    audience: Res<Audience>,
    realms: Realms,
    mut table: ResMut<AudienceTable>,
    mut answers: MessageWriter<AnswerAudience>,
) {
    let Some(scene) = staged.0.as_ref().filter(|_| !over_ui.0) else {
        return;
    };
    if scene.targets.is_empty() || !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    let lot = cursor.world().and_then(|at| lot_at(board.size(), at));
    let aimed = scene
        .targets
        .iter()
        .find(|target| lot.is_some() && target.lot() == lot);
    if let Some(target) = aimed {
        press(
            Press::Aim(*target),
            &audience,
            &realms,
            &mut table,
            &mut answers,
        );
        mouse.clear_just_pressed(MouseButton::Left);
    }
}

fn highlight_audience_lots(
    staged: Res<StagedScene>,
    board: Res<Board>,
    cursor: Cursor,
    mut highlights: ResMut<LotHighlights>,
) {
    let Some(scene) = &staged.0 else {
        return;
    };
    let hovered = cursor.world().and_then(|at| lot_at(board.size(), at));
    highlights.set_if_neq(LotHighlights {
        hovered,
        ..scene.highlights.clone()
    });
}

fn rebuild_stages(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    staged: Res<StagedScene>,
    screen: Single<(Entity, &mut Node), (With<AudienceScreen>, Without<AudienceBar>)>,
    bar: Single<(Entity, &mut Node), (With<AudienceBar>, Without<AudienceScreen>)>,
) {
    let (screen, mut screen_node) = screen.into_inner();
    let (bar, mut bar_node) = bar.into_inner();
    let stage = staged.0.as_ref().map(|scene| scene.stage);
    set_display(&mut screen_node, stage == Some(Stage::Screen));
    set_display(&mut bar_node, stage == Some(Stage::Bar));
    commands.entity(screen).despawn_children();
    commands.entity(bar).despawn_children();
    let Some(scene) = &staged.0 else {
        return;
    };
    match scene.stage {
        Stage::Screen => commands
            .entity(screen)
            .with_children(|parent| spawn_screen(parent, &asset_server, scene)),
        Stage::Bar => commands
            .entity(bar)
            .with_children(|parent| spawn_bar(parent, &asset_server, scene)),
    };
}

fn spawn_screen(parent: &mut ChildSpawnerCommands, asset_server: &AssetServer, scene: &Scene) {
    parent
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
            skin_image(asset_server, Skin::Ribbon(Tint::Purple)),
            GlobalZIndex(8),
        ))
        .with_child(bold_text(scene.visitor.name(), 30.0));
    parent
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(12.0),
                padding: UiRect::new(Val::Px(30.0), Val::Px(30.0), Val::Px(26.0), Val::Px(28.0)),
                ..default()
            },
            skin_image(asset_server, Skin::Paper),
        ))
        .with_children(|panel| {
            panel
                .spawn(Node {
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(14.0),
                    ..default()
                })
                .with_children(|header| {
                    header.spawn(portrait(asset_server, scene, AVATAR_SIZE));
                    header.spawn(text(scene.title.clone(), 18.0, MUTED_INK));
                });
            panel
                .spawn(Node {
                    column_gap: Val::Px(20.0),
                    align_items: AlignItems::Stretch,
                    ..default()
                })
                .with_children(|row| {
                    for card in &scene.cards {
                        spawn_card(row, asset_server, card);
                    }
                });
            panel
                .spawn(Node {
                    column_gap: Val::Px(16.0),
                    ..default()
                })
                .with_children(|row| spawn_buttons(row, asset_server, scene));
        });
}

fn spawn_bar(parent: &mut ChildSpawnerCommands, asset_server: &AssetServer, scene: &Scene) {
    parent
        .spawn(hint_plate(asset_server))
        .with_children(|plate| {
            plate.spawn(portrait(asset_server, scene, 40.0));
            plate.spawn(text(scene.title.clone(), 17.0, INK));
        });
    spawn_buttons(parent, asset_server, scene);
}

fn portrait(asset_server: &AssetServer, scene: &Scene, size: f32) -> impl Bundle {
    (
        ImageNode::new(asset_server.load(avatar_path(scene.visitor.avatar()))),
        Node {
            width: Val::Px(size),
            height: Val::Px(size),
            margin: UiRect::right(Val::Px(6.0)),
            flex_shrink: 0.0,
            ..default()
        },
    )
}

fn spawn_buttons(parent: &mut ChildSpawnerCommands, asset_server: &AssetServer, scene: &Scene) {
    for press in &scene.buttons {
        let tone = match press {
            Press::Refuse | Press::Back => Tone::Red,
            _ => Tone::Blue,
        };
        parent
            .spawn((
                PressButton(*press),
                Node {
                    width: Val::Px(BUTTON_SIZE.x),
                    height: Val::Px(BUTTON_SIZE.y),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    padding: UiRect::bottom(Val::Px(6.0)),
                    ..default()
                },
                kit_button(asset_server, tone),
            ))
            .with_child(bold_text(press.label(), 17.0));
    }
}

fn art_image(asset_server: &AssetServer, art: CardArt) -> impl Bundle {
    let mut image = ImageNode::new(asset_server.load(art.path));
    image.rect = art.frame.map(|[x0, y0, x1, y1]| Rect::new(x0, y0, x1, y1));
    (
        image,
        Node {
            height: Val::Px(ART_HEIGHT),
            max_width: Val::Px(NARROW_CARD - 50.0),
            ..default()
        },
    )
}

fn spawn_card(parent: &mut ChildSpawnerCommands, asset_server: &AssetServer, card: &SceneCard) {
    let width = match card.cost {
        Some(_) => CARD_SIZE.x,
        None => NARROW_CARD,
    };
    parent
        .spawn((
            PressButton(card.press),
            Button,
            Hovered::default(),
            Node {
                width: Val::Px(width),
                min_height: Val::Px(CARD_SIZE.y),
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
                    width: Val::Px(width - 6.0),
                    height: Val::Px(40.0),
                    margin: UiRect::top(Val::Px(-BADGE_RISE)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    padding: UiRect::bottom(Val::Px(7.0)),
                    flex_shrink: 0.0,
                    ..default()
                },
                skin_image(asset_server, Skin::Ribbon(Tint::Yellow)),
            ))
            .with_child(bold_text(card.badge, 14.0));
            body.spawn(art_image(asset_server, card.art));
            body.spawn(centered_text(card.name.clone(), 20.0, CREAM));
            match &card.cost {
                Some(cost) => {
                    body.spawn(centered_text("Ganho", 13.0, CREAM));
                    body.spawn(centered_text(card.text.clone(), 15.0, GAIN));
                    body.spawn(centered_text("Custo", 13.0, CREAM));
                    body.spawn(centered_text(cost.clone(), 15.0, WARNING_CREAM));
                }
                None => {
                    body.spawn(centered_text(card.text.clone(), 14.0, CREAM));
                }
            }
        });
}

fn spawn_tidings(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands
        .spawn((
            Name::new("Tidings"),
            TidingsPlate { left: 0.0 },
            Node {
                display: Display::None,
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                top: Val::Px(TIDINGS_TOP),
                justify_content: JustifyContent::Center,
                ..default()
            },
            GlobalZIndex(8),
            Pickable::IGNORE,
        ))
        .with_children(|row| {
            row.spawn((hint_plate(&asset_server), Pickable::IGNORE))
                .with_child((TidingsText, text("", 18.0, INK)));
        });
}

fn tell_tidings(
    time: Res<Time<Real>>,
    mut tidings: MessageReader<Tidings>,
    plate: Single<(&mut TidingsPlate, &mut Node)>,
    mut label: Single<&mut Text, With<TidingsText>>,
) {
    let (mut plate, mut node) = plate.into_inner();
    let fresh: Vec<&str> = tidings.read().map(|news| news.0.as_str()).collect();
    if fresh.is_empty() {
        plate.left = (plate.left - time.delta_secs()).max(0.0);
    } else {
        plate.left = TIDINGS_SECS;
        set_text(&mut label, fresh.join("\n"));
    }
    set_display(&mut node, plate.left > 0.0);
}
