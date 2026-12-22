use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button};

use crate::board::view::{
    ChooseLotHighlights, LotHighlights, PaintLotHighlights, construction_image_path,
};
use crate::board::{Board, Construction, Lot};
use crate::rounds::RunPhase;
use crate::rounds::ark::{Ark, ArkGift, ConfirmArk, ToggleGift};
use crate::ui::kit::{
    CREAM, Skin, Tint, Tone, bold_text, centered_text, full_screen_shade, kit_button, set_display,
    skin_image,
};
use crate::ui::pointer::BlocksWorldPointer;

pub struct ArkViewPlugin;

impl Plugin for ArkViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(press_gift)
            .add_observer(press_confirm)
            .add_systems(Startup, spawn_ark_screen)
            .add_systems(
                Update,
                (
                    rebuild_ark_screen,
                    highlight_gifts
                        .after(ChooseLotHighlights)
                        .before(PaintLotHighlights),
                ),
            );
    }
}

pub fn gift_name(construction: Construction) -> &'static str {
    match construction.legendary {
        Some(fusion) => fusion.name(),
        None => construction.kind.name(),
    }
}

pub fn gift_levels(level: u8) -> String {
    format!("Nível {level} → {}", level.saturating_add(1))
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

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
struct GiftButton(Lot);

const GIFT_SIZE: Vec2 = Vec2::new(188.0, 158.0);
const GIFT_GAP: f32 = 12.0;
const GIFT_ART_HEIGHT: f32 = 58.0;
const ANSWER_HEIGHT: f32 = 34.0;
const ANSWER_RISE: f32 = 12.0;
const RIBBON_SIZE: Vec2 = Vec2::new(300.0, 56.0);
const PANEL_BOTTOM: f32 = 8.0;
const REFUSED_TINT: Color = Color::srgb(0.5, 0.5, 0.5);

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
    mut screen: Single<&mut Node, With<ArkScreen>>,
    panel: Single<Entity, With<ArkPanel>>,
) {
    if !ark.is_changed() && !phase.is_changed() {
        return;
    }
    let open = *phase.get() == RunPhase::Planning && !ark.gifts().is_empty();
    set_display(&mut screen, open);
    commands.entity(*panel).despawn_children();
    if open {
        commands
            .entity(*panel)
            .with_children(|panel| spawn_ark(panel, &asset_server, &board, ark.gifts()));
    }
}

fn spawn_ark(
    panel: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    board: &Board,
    gifts: &[ArkGift],
) {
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
    panel
        .spawn((
            Node {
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
                column_gap: Val::Px(GIFT_GAP),
                margin: UiRect::top(Val::Px(ANSWER_RISE)),
                ..default()
            })
            .with_children(|row| {
                for gift in gifts {
                    if let Some(construction) = board.construction(gift.lot) {
                        spawn_gift(row, asset_server, *gift, construction);
                    }
                }
            });
            spawn_confirm(body, asset_server);
        });
}

fn spawn_gift(
    row: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    gift: ArkGift,
    construction: Construction,
) {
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
    });
}

fn spawn_confirm(body: &mut ChildSpawnerCommands, asset_server: &AssetServer) {
    body.spawn((
        ConfirmButton,
        kit_button(asset_server, Tone::Blue),
        Node {
            width: Val::Px(180.0),
            height: Val::Px(50.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            padding: UiRect::bottom(Val::Px(6.0)),
            ..default()
        },
    ))
    .with_child(bold_text("Confirmar", 18.0));
}

fn highlight_gifts(
    phase: Res<State<RunPhase>>,
    ark: Res<Ark>,
    mut highlights: ResMut<LotHighlights>,
) {
    if *phase.get() != RunPhase::Planning || ark.gifts().is_empty() {
        return;
    }
    let wanted = gift_highlights(ark.gifts());
    if *highlights != wanted {
        *highlights = wanted;
    }
}

fn press_gift(
    activate: On<Activate>,
    buttons: Query<&GiftButton>,
    mut toggles: MessageWriter<ToggleGift>,
) {
    if let Ok(&GiftButton(lot)) = buttons.get(activate.event().entity) {
        toggles.write(ToggleGift { lot });
    }
}

fn press_confirm(
    activate: On<Activate>,
    buttons: Query<(), With<ConfirmButton>>,
    mut confirm: MessageWriter<ConfirmArk>,
) {
    if buttons.contains(activate.event().entity) {
        confirm.write(ConfirmArk);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::ConstructionKind;
    use crate::cards::fusions::Fusion;

    #[test]
    fn a_gift_shows_the_name_and_the_level_of_now_and_the_next() {
        let archery = Construction::at_level(ConstructionKind::Archery, 4);
        assert_eq!(gift_name(archery), "Arquearia");
        assert_eq!(gift_levels(archery.level), "Nível 4 → 5");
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
