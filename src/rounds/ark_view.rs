use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button};

use crate::board::doctrine_view::spawn_lot_glow;
use crate::board::view::{
    ChooseLotHighlights, LotHighlights, PaintLotHighlights, construction_image_path,
};
use crate::board::{Board, Construction, ConstructionKind, Lot, lot_center};
use crate::cards::Rarity;
use crate::cards::fusions::Fusion;
use crate::rounds::RunPhase;
use crate::rounds::ark::{Ark, ArkGift, ArkGiven, ConfirmArk, ToggleGift};
use crate::rounds::ark_reveal::ArkReveal;
use crate::rounds::decisions::PendingDecision;
use crate::ui::beam::Beam;
use crate::ui::choice_view::{ChoiceScreenSet, PendingChoice};
use crate::ui::hand_reveal::{CardPose, back_display, pose_transform};
use crate::ui::hand_view::{card_glows, glows_shadow};
use crate::ui::kit::{
    CREAM, Icon, KitButton, Skin, Tint, Tone, bold_text, centered_text, full_screen_shade, icon,
    kit_button, set_button_enabled, set_display, skin_image,
};
use crate::ui::pointer::BlocksWorldPointer;

pub struct ArkViewPlugin;

impl Plugin for ArkViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ArkReveal>()
            .add_observer(press_gift)
            .add_observer(press_confirm)
            .add_systems(Startup, spawn_ark_screen)
            .add_systems(
                Update,
                (
                    track_reveal,
                    hold_later_choices.before(ChoiceScreenSet),
                    rebuild_ark_screen,
                    animate_ark,
                    highlight_gifts
                        .after(ChooseLotHighlights)
                        .before(PaintLotHighlights),
                    glow_raised_lots,
                )
                    .chain(),
            );
        if std::env::var("JUEGO_SCREENSHOT").is_ok()
            && std::env::var("JUEGO_DEMO").as_deref() == Ok("ark")
        {
            app.add_systems(Update, run_ark_demo.before(track_reveal));
        }
    }
}

pub fn gift_name(construction: Construction) -> &'static str {
    match construction.legendary {
        Some(fusion) => fusion.name(),
        None => construction.kind.name(),
    }
}

pub fn gift_levels(level: u8) -> String {
    format!("Do nível {level} ao {}", level.saturating_add(1))
}

pub fn gift_answer(accepted: bool) -> (&'static str, Tint) {
    match accepted {
        true => ("Aceito", Tint::Yellow),
        false => ("Recusado", Tint::Black),
    }
}

pub fn ark_title(count: usize) -> String {
    match count {
        1 => "1 nível de graça. Toque na construção para recusar".to_string(),
        _ => format!("{count} níveis de graça. Toque numa construção para recusar"),
    }
}

pub fn gift_highlights(gifts: &[ArkGift]) -> LotHighlights {
    let lots = |accepted: bool| -> Vec<Lot> {
        gifts
            .iter()
            .filter(|gift| gift.accepted == accepted)
            .map(|gift| gift.lot)
            .collect()
    };
    LotHighlights {
        marked: lots(true),
        valid: lots(false),
        ..default()
    }
}

#[derive(Component)]
struct ArkScreen;

#[derive(Component)]
struct ArkPanel;

#[derive(Component)]
struct ConfirmButton;

#[derive(Component)]
struct ArkBeam;

#[derive(Component)]
struct ArkChest;

#[derive(Component)]
struct ArkChestLid;

#[derive(Component)]
struct ArkBody;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
struct GiftBack(Lot);

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
struct GiftButton(Lot);

const GIFT_SIZE: Vec2 = Vec2::new(188.0, 146.0);
const GIFT_GAP: f32 = 12.0;
const GIFT_ART_HEIGHT: f32 = 46.0;
const ANSWER_HEIGHT: f32 = 34.0;
const ANSWER_RISE: f32 = 12.0;
const RIBBON_SIZE: Vec2 = Vec2::new(300.0, 56.0);
const PANEL_BOTTOM: f32 = 8.0;
const ARK_GOLD: Color = Color::srgb(1.0, 0.78, 0.25);
const CHEST_SIZE: Vec2 = Vec2::new(200.0, 170.0);
const CHEST_ART_HEIGHT: f32 = 110.0;
const CREST_SIZE: f32 = 56.0;
const CHEST_ART: &str = "tiny_swords/Terrain/Resources/Gold/Gold Resource/Gold_Resource.png";
const REFUSED_TINT: Color = Color::srgb(0.5, 0.5, 0.5);

fn is_open(phase: RunPhase, ark: &Ark) -> bool {
    phase == RunPhase::Planning && !ark.gifts().is_empty()
}

fn track_reveal(
    phase: Res<State<RunPhase>>,
    ark: Res<Ark>,
    time: Res<Time<Real>>,
    mut reveal: ResMut<ArkReveal>,
) {
    if !ark.is_changed() && !phase.is_changed() {
        return;
    }
    let gifts = ark.gifts().iter().map(|gift| gift.lot);
    let lots = gifts
        .filter(|_| is_open(*phase.get(), &ark))
        .collect::<Vec<Lot>>();
    reveal.observe(lots, time.elapsed_secs());
}

fn hold_later_choices(
    phase: Res<State<RunPhase>>,
    ark: Res<Ark>,
    mut pending: ResMut<PendingChoice>,
) {
    let open = is_open(*phase.get(), &ark);
    if open != pending.is_answered_elsewhere(PendingDecision::Ark) {
        pending.answer_elsewhere(open.then_some(PendingDecision::Ark));
    }
}

fn skip_reveal(_: On<PointerClick>, mut reveal: ResMut<ArkReveal>) {
    reveal.skip();
}

fn spawn_ark_screen(mut commands: Commands) {
    commands
        .spawn((
            Name::new("ArkScreen"),
            ArkScreen,
            BlocksWorldPointer,
            Hovered::default(),
            Node {
                justify_content: JustifyContent::FlexEnd,
                padding: UiRect::bottom(Val::Px(PANEL_BOTTOM)),
                ..full_screen_shade()
            },
            GlobalZIndex(7),
        ))
        .observe(skip_reveal)
        .with_child((
            ArkPanel,
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                ..default()
            },
        ));
}

fn rebuild_ark_screen(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    phase: Res<State<RunPhase>>,
    ark: Res<Ark>,
    board: Res<Board>,
    reveal: Res<ArkReveal>,
    time: Res<Time<Real>>,
    mut screen: Single<&mut Node, With<ArkScreen>>,
    panel: Single<Entity, With<ArkPanel>>,
) {
    if !ark.is_changed() && !phase.is_changed() {
        return;
    }
    let open = is_open(*phase.get(), &ark);
    let stage = Stage {
        reveal: &reveal,
        now: time.elapsed_secs(),
    };
    set_display(&mut screen, open);
    commands.entity(*panel).despawn_children();
    if open {
        commands
            .entity(*panel)
            .with_children(|panel| spawn_ark(panel, &asset_server, &board, ark.gifts(), stage));
    }
}

#[derive(Clone, Copy)]
struct Stage<'a> {
    reveal: &'a ArkReveal,
    now: f32,
}

impl Stage<'_> {
    fn closed(self) -> bool {
        self.reveal.chest_closed(self.now)
    }

    fn pose(self, lot: Lot) -> CardPose {
        self.reveal.gift(lot, self.now)
    }
}

fn shown(visible: bool) -> Display {
    match visible {
        true => Display::Flex,
        false => Display::None,
    }
}

fn gift_glow(pose: CardPose) -> BoxShadow {
    glows_shadow(card_glows(Some(Rarity::Rare), false, pose.glow))
}

fn spawn_chest(panel: &mut ChildSpawnerCommands, asset_server: &AssetServer, stage: Stage) {
    let pose = stage.reveal.chest(stage.now);
    panel
        .spawn((
            ArkChest,
            Node {
                display: shown(stage.closed()),
                width: Val::Px(CHEST_SIZE.x),
                height: Val::Px(CHEST_SIZE.y),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            skin_image(asset_server, Skin::SpecialPaper),
            pose_transform(pose, stage.now),
        ))
        .with_children(|chest| {
            chest.spawn((
                ImageNode::new(asset_server.load(CHEST_ART)),
                Node {
                    height: Val::Px(CHEST_ART_HEIGHT),
                    ..default()
                },
            ));
            spawn_lid(chest, asset_server, ArkChestLid, pose);
        });
}

fn spawn_lid(
    parent: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    marker: impl Component,
    pose: CardPose,
) {
    parent
        .spawn((
            marker,
            Node {
                display: back_display(pose),
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                top: Val::Px(-ANSWER_RISE),
                bottom: Val::Px(0.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            skin_image(asset_server, Skin::Wood),
            Pickable::IGNORE,
        ))
        .with_child((icon(asset_server, Icon::Gold, CREST_SIZE), Pickable::IGNORE));
}

fn spawn_beam(panel: &mut ChildSpawnerCommands, stage: Stage) {
    panel
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(50.0),
                margin: UiRect::left(Val::Px(-CHEST_SIZE.x / 2.0)),
                width: Val::Px(CHEST_SIZE.x),
                height: Val::Percent(100.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_child((ArkBeam, Beam::of(stage.reveal.chest(stage.now), ARK_GOLD)));
}

fn spawn_ark(
    panel: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    board: &Board,
    gifts: &[ArkGift],
    stage: Stage,
) {
    spawn_beam(panel, stage);
    panel
        .spawn((
            Node {
                width: Val::Px(RIBBON_SIZE.x),
                height: Val::Px(RIBBON_SIZE.y),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                padding: UiRect::bottom(Val::Px(8.0)),
                margin: UiRect::bottom(Val::Px(-14.0)),
                ..default()
            },
            skin_image(asset_server, Skin::Ribbon(Tint::Yellow)),
            ZIndex(1),
        ))
        .with_child(bold_text("Arca", 24.0));
    spawn_chest(panel, asset_server, stage);
    panel
        .spawn((
            ArkBody,
            Node {
                display: shown(!stage.closed()),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(8.0),
                padding: UiRect::new(Val::Px(30.0), Val::Px(30.0), Val::Px(24.0), Val::Px(18.0)),
                ..default()
            },
            skin_image(asset_server, Skin::Wood),
        ))
        .with_children(|body| {
            body.spawn(centered_text(ark_title(gifts.len()), 16.0, CREAM));
            body.spawn(Node {
                align_items: AlignItems::Center,
                column_gap: Val::Px(GIFT_GAP),
                margin: UiRect::top(Val::Px(ANSWER_RISE)),
                ..default()
            })
            .with_children(|row| {
                for gift in gifts {
                    if let Some(construction) = board.construction(gift.lot) {
                        spawn_gift(row, asset_server, *gift, construction, stage);
                    }
                }
                spawn_confirm(row, asset_server);
            });
        });
}

fn spawn_gift(
    row: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    gift: ArkGift,
    construction: Construction,
    stage: Stage,
) {
    let pose = stage.pose(gift.lot);
    let (answer, ribbon) = gift_answer(gift.accepted);
    let tint = if gift.accepted {
        Color::WHITE
    } else {
        REFUSED_TINT
    };
    row.spawn((
        Button,
        Hovered::default(),
        GiftButton(gift.lot),
        Node {
            width: Val::Px(GIFT_SIZE.x),
            height: Val::Px(GIFT_SIZE.y),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: Val::Px(2.0),
            padding: UiRect::horizontal(Val::Px(12.0)),
            ..default()
        },
        ImageNode {
            color: tint,
            ..skin_image(asset_server, Skin::SpecialPaper)
        },
        pose_transform(pose, stage.now),
        gift_glow(pose),
    ))
    .with_children(|body| {
        body.spawn((
            Node {
                width: Val::Px(GIFT_SIZE.x - 20.0),
                height: Val::Px(ANSWER_HEIGHT),
                margin: UiRect::top(Val::Px(-ANSWER_RISE)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                padding: UiRect::bottom(Val::Px(6.0)),
                flex_shrink: 0.0,
                ..default()
            },
            skin_image(asset_server, Skin::Ribbon(ribbon)),
        ))
        .with_child(bold_text(answer, 14.0));
        body.spawn((
            ImageNode::new(asset_server.load(construction_image_path(construction.kind)))
                .with_color(tint),
            Node {
                height: Val::Px(GIFT_ART_HEIGHT),
                ..default()
            },
        ));
        body.spawn(centered_text(gift_name(construction), 16.0, CREAM));
        body.spawn(centered_text(gift_levels(construction.level), 15.0, CREAM));
        spawn_lid(body, asset_server, GiftBack(gift.lot), pose);
    });
}

fn spawn_confirm(row: &mut ChildSpawnerCommands, asset_server: &AssetServer) {
    row.spawn((
        ConfirmButton,
        kit_button(asset_server, Tone::Blue),
        Node {
            width: Val::Px(150.0),
            height: Val::Px(50.0),
            margin: UiRect::left(Val::Px(4.0)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            padding: UiRect::bottom(Val::Px(6.0)),
            ..default()
        },
    ))
    .with_child(bold_text("Confirmar", 18.0));
}

#[allow(clippy::type_complexity)]
fn animate_ark(
    reveal: Res<ArkReveal>,
    time: Res<Time<Real>>,
    mut settling: Local<bool>,
    mut nodes: ParamSet<(
        Query<&mut Node, With<ArkChest>>,
        Query<&mut Node, With<ArkChestLid>>,
        Query<&mut Node, With<ArkBody>>,
        Query<(&GiftBack, &mut Node)>,
    )>,
    mut chests: Query<&mut UiTransform, (With<ArkChest>, Without<GiftButton>)>,
    mut gifts: Query<(&GiftButton, &mut UiTransform, &mut BoxShadow)>,
    mut beams: Query<&mut Beam, With<ArkBeam>>,
    mut confirm: Query<&mut KitButton, With<ConfirmButton>>,
) {
    let now = time.elapsed_secs();
    let animating = reveal.animating(now);
    for mut button in &mut confirm {
        set_button_enabled(&mut button, !animating);
    }
    if !animating && !*settling {
        return;
    }
    *settling = animating;
    let (closed, chest) = (reveal.chest_closed(now), reveal.chest(now));
    for mut node in &mut nodes.p0() {
        node.display = shown(closed);
    }
    for mut node in &mut nodes.p1() {
        node.display = back_display(chest);
    }
    for mut node in &mut nodes.p2() {
        node.display = shown(!closed);
    }
    for (back, mut node) in &mut nodes.p3() {
        node.display = back_display(reveal.gift(back.0, now));
    }
    for mut transform in &mut chests {
        transform.set_if_neq(pose_transform(chest, now));
    }
    for mut beam in &mut beams {
        beam.set_if_neq(Beam::of(chest, ARK_GOLD));
    }
    for (gift, mut transform, mut shadow) in &mut gifts {
        let pose = reveal.gift(gift.0, now);
        transform.set_if_neq(pose_transform(pose, now));
        shadow.set_if_neq(gift_glow(pose));
    }
}

fn glow_raised_lots(
    mut commands: Commands,
    mut given: MessageReader<ArkGiven>,
    board: Res<Board>,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    for lot in given.read().flat_map(|given| &given.lots) {
        let center = lot_center(board.size(), *lot);
        spawn_lot_glow(&mut commands, &asset_server, &mut layouts, center, ARK_GOLD);
    }
}

fn highlight_gifts(
    phase: Res<State<RunPhase>>,
    ark: Res<Ark>,
    reveal: Res<ArkReveal>,
    time: Res<Time<Real>>,
    mut highlights: ResMut<LotHighlights>,
) {
    if !is_open(*phase.get(), &ark) {
        return;
    }
    let now = time.elapsed_secs();
    let revealed = ark.gifts().iter().copied();
    let revealed: Vec<ArkGift> = revealed
        .filter(|gift| reveal.gift(gift.lot, now).face_up())
        .collect();
    let wanted = gift_highlights(&revealed);
    if *highlights != wanted {
        *highlights = wanted;
    }
}

fn press_gift(
    activate: On<Activate>,
    buttons: Query<&GiftButton>,
    time: Res<Time<Real>>,
    mut reveal: ResMut<ArkReveal>,
    mut toggles: MessageWriter<ToggleGift>,
) {
    let Ok(&GiftButton(lot)) = buttons.get(activate.event().entity) else {
        return;
    };
    if reveal.animating(time.elapsed_secs()) {
        reveal.skip();
    } else {
        toggles.write(ToggleGift { lot });
    }
}

fn press_confirm(
    activate: On<Activate>,
    buttons: Query<(), With<ConfirmButton>>,
    time: Res<Time<Real>>,
    mut reveal: ResMut<ArkReveal>,
    mut confirm: MessageWriter<ConfirmArk>,
) {
    if !buttons.contains(activate.event().entity) {
        return;
    }
    if reveal.animating(time.elapsed_secs()) {
        reveal.skip();
    } else {
        confirm.write(ConfirmArk);
    }
}

const DEMO_FRAME: u32 = 30;

fn demo_constructions() -> [(Lot, Construction); 5] {
    let of = |kind, level, legendary| Construction {
        legendary,
        ..Construction::at_level(kind, level)
    };
    [
        (
            Lot::new(0, 0),
            of(ConstructionKind::Lancery, 12, Some(Fusion::HorizonSpears)),
        ),
        (
            Lot::new(2, 0),
            of(ConstructionKind::Barracks, 38, Some(Fusion::IronFortress)),
        ),
        (Lot::new(0, 1), of(ConstructionKind::Monastery, 2, None)),
        (Lot::new(1, 2), of(ConstructionKind::Market, 7, None)),
        (Lot::new(2, 2), of(ConstructionKind::House, 2, None)),
    ]
}

fn run_ark_demo(
    mut frame: Local<u32>,
    mut board: ResMut<Board>,
    mut ark: ResMut<Ark>,
    mut reveal: ResMut<ArkReveal>,
) {
    *frame += 1;
    if *frame != DEMO_FRAME {
        return;
    }
    let constructions = demo_constructions();
    for (lot, construction) in constructions {
        board.place(lot, construction);
    }
    let lots = constructions.map(|(lot, _)| lot);
    *ark = Ark::opened(lots);
    ark.toggle(lots[2]);
    *reveal = ArkReveal::settled(lots.to_vec());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gift_shows_the_name_and_the_level_of_now_and_the_next() {
        let archery = Construction::at_level(ConstructionKind::Archery, 4);
        assert_eq!(gift_name(archery), "Arquearia");
        assert_eq!(gift_levels(archery.level), "Do nível 4 ao 5");
        let rain = Construction {
            legendary: Some(Fusion::EternalRain),
            ..archery
        };
        assert_eq!(gift_name(rain), "Chuva eterna");
    }

    #[test]
    fn every_gift_has_its_lot_lit_and_the_refused_one_is_dimmer() {
        let (kept, refused) = (Lot::new(0, 1), Lot::new(2, 2));
        let mut ark = Ark::opened([kept, refused]);
        ark.toggle(refused);
        let highlights = gift_highlights(ark.gifts());
        assert_eq!(highlights.marked, [kept]);
        assert_eq!(highlights.valid, [refused]);
    }
}
