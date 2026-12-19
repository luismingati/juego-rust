use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button};

use crate::balance::Balance;
use crate::card_effects::PlayerCards;
use crate::card_offer::{CardOffer, ChooseCard, RerollOffer, SkipCard};
use crate::cards::{CardId, CardType, Rarity, card_def, skip_reward};
use crate::command_bar::BlocksWorldPointer;
use crate::economy::Stockpile;
use crate::round::{PauseState, RunPhase};
use crate::selection::WorldInput;

pub struct CardViewPlugin;

impl Plugin for CardViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(press_card_button)
            .add_systems(Startup, spawn_card_overlay)
            .add_systems(Update, press_card_keys.before(WorldInput))
            .add_systems(
                Update,
                (
                    rebuild_cards.run_if(resource_changed::<CardOffer>),
                    refresh_card_overlay,
                    paint_card_buttons,
                )
                    .chain(),
            );
        if std::env::var("JUEGO_SCREENSHOT").is_ok()
            && std::env::var("JUEGO_DEMO").as_deref() == Ok("cards")
        {
            app.add_systems(Update, run_cards_demo);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CardArt {
    pub path: &'static str,
    pub frame: Option<[f32; 4]>,
}

impl CardArt {
    const fn image(path: &'static str) -> Self {
        Self { path, frame: None }
    }

    const fn frame(path: &'static str, frame: [f32; 4]) -> Self {
        Self {
            path,
            frame: Some(frame),
        }
    }

    const fn unit(path: &'static str) -> Self {
        Self::frame(path, UNIT_CROP)
    }
}

const UNIT_CROP: [f32; 4] = [48.0, 40.0, 152.0, 144.0];
const PAWN_CROP: [f32; 4] = [50.0, 46.0, 146.0, 142.0];
const LANCER_CROP: [f32; 4] = [100.0, 90.0, 230.0, 220.0];

const PAWN: CardArt = CardArt::frame("tiny_swords/Units/Blue Units/Pawn/Pawn_Idle.png", PAWN_CROP);
const PAWN_AXE: CardArt = CardArt::frame(
    "tiny_swords/Units/Blue Units/Pawn/Pawn_Interact Axe.png",
    PAWN_CROP,
);
const PAWN_WOOD: CardArt = CardArt::frame(
    "tiny_swords/Units/Blue Units/Pawn/Pawn_Idle Wood.png",
    PAWN_CROP,
);
const PAWN_HAMMER: CardArt = CardArt::frame(
    "tiny_swords/Units/Blue Units/Pawn/Pawn_Interact Hammer.png",
    PAWN_CROP,
);
const WARRIOR: CardArt = CardArt::unit("tiny_swords/Units/Blue Units/Warrior/Warrior_Idle.png");
const WARRIOR_GUARD: CardArt =
    CardArt::unit("tiny_swords/Units/Blue Units/Warrior/Warrior_Guard.png");
const WARRIOR_RUN: CardArt = CardArt::unit("tiny_swords/Units/Blue Units/Warrior/Warrior_Run.png");
const WARRIOR_ATTACK: CardArt =
    CardArt::unit("tiny_swords/Units/Blue Units/Warrior/Warrior_Attack1.png");
const LANCER: CardArt = CardArt::frame(
    "tiny_swords/Units/Blue Units/Lancer/Lancer_Idle.png",
    LANCER_CROP,
);
const ARCHER: CardArt = CardArt::unit("tiny_swords/Units/Blue Units/Archer/Archer_Idle.png");
const MONK: CardArt = CardArt::unit("tiny_swords/Units/Blue Units/Monk/Idle.png");
const ARROW: CardArt = CardArt::image("tiny_swords/Units/Blue Units/Archer/Arrow.png");
const HEAL: CardArt = CardArt::frame(
    "tiny_swords/Units/Blue Units/Monk/Heal_Effect.png",
    [960.0, 0.0, 1152.0, 192.0],
);
const FIRE: CardArt = CardArt::frame(
    "tiny_swords/Particle FX/Fire_01.png",
    [192.0, 0.0, 256.0, 64.0],
);
const EXPLOSION: CardArt = CardArt::frame(
    "tiny_swords/Particle FX/Explosion_01.png",
    [576.0, 0.0, 768.0, 192.0],
);
const SWORD_ICON: CardArt = CardArt::image("tiny_swords/UI Elements/UI Elements/Icons/Icon_05.png");
const GOLD_ICON: CardArt = CardArt::image("tiny_swords/UI Elements/UI Elements/Icons/Icon_03.png");
const WOOD: CardArt =
    CardArt::image("tiny_swords/Terrain/Resources/Wood/Wood Resource/Wood Resource.png");
const GOLD: CardArt =
    CardArt::image("tiny_swords/Terrain/Resources/Gold/Gold Resource/Gold_Resource.png");
const MEAT: CardArt =
    CardArt::image("tiny_swords/Terrain/Resources/Meat/Meat Resource/Meat Resource.png");
const SHEEP: CardArt = CardArt::frame(
    "tiny_swords/Terrain/Resources/Meat/Sheep/Sheep_Idle.png",
    [0.0, 0.0, 128.0, 128.0],
);
const CASTLE: CardArt = CardArt::image("tiny_swords/Buildings/Blue Buildings/Castle.png");
const HOUSE: CardArt = CardArt::image("tiny_swords/Buildings/Blue Buildings/House1.png");
const BARRACKS: CardArt = CardArt::image("tiny_swords/Buildings/Blue Buildings/Barracks.png");
const TOWER: CardArt = CardArt::image("tiny_swords/Buildings/Blue Buildings/Tower.png");
const ARCHERY: CardArt = CardArt::image("tiny_swords/Buildings/Blue Buildings/Archery.png");
const MONASTERY: CardArt = CardArt::image("tiny_swords/Buildings/Blue Buildings/Monastery.png");

pub fn card_art(card: CardId) -> CardArt {
    match card {
        CardId::Lancers | CardId::LongSpears => LANCER,
        CardId::Archery => ARCHERY,
        CardId::Monastery => MONASTERY,
        CardId::SharpAxes | CardId::WoodShipment => WOOD,
        CardId::ReinforcedPickaxes | CardId::GoldChest | CardId::Plunder => GOLD,
        CardId::Herding => SHEEP,
        CardId::Taxes => GOLD_ICON,
        CardId::WideHouses => HOUSE,
        CardId::Backpacks => PAWN_WOOD,
        CardId::Rations | CardId::Feast => MEAT,
        CardId::Fencing => WARRIOR,
        CardId::IronArrows | CardId::ArrowRain => ARROW,
        CardId::Blessing => MONK,
        CardId::Boots => WARRIOR_RUN,
        CardId::Recruitment => BARRACKS,
        CardId::Shields => WARRIOR_GUARD,
        CardId::Longbow => ARCHER,
        CardId::Veterans => WARRIOR_ATTACK,
        CardId::Pilgrims | CardId::DivineHeal => HEAL,
        CardId::Masonry | CardId::CastleRepair | CardId::Restoration => CASTLE,
        CardId::Carpenters => PAWN_HAMMER,
        CardId::Watchtowers => TOWER,
        CardId::FireArrows | CardId::Wildfire => FIRE,
        CardId::WarCry => SWORD_ICON,
        CardId::Harvest => PAWN_AXE,
        CardId::Explosion => EXPLOSION,
        CardId::NewSettlers => PAWN,
    }
}

pub fn type_color(card_type: CardType) -> Color {
    match card_type {
        CardType::Upgrade => Color::srgb(0.2, 0.42, 0.75),
        CardType::Unlock => Color::srgb(0.85, 0.66, 0.14),
        CardType::Power => Color::srgb(0.72, 0.17, 0.14),
        CardType::Boon => Color::srgb(0.5, 0.28, 0.68),
    }
}

pub fn rarity_color(rarity: Rarity) -> Color {
    match rarity {
        Rarity::Common => Color::srgb(0.81, 0.76, 0.65),
        Rarity::Uncommon => Color::srgb(0.62, 0.78, 0.91),
        Rarity::Rare => Color::srgb(0.96, 0.77, 0.26),
    }
}

pub fn rarity_glow(rarity: Rarity) -> Option<(Color, f32)> {
    match rarity {
        Rarity::Common => None,
        Rarity::Uncommon => Some((Color::srgba(0.62, 0.78, 0.91, 0.75), 18.0)),
        Rarity::Rare => Some((Color::srgba(0.96, 0.77, 0.26, 0.85), 28.0)),
    }
}

pub fn reroll_label(price: u32) -> String {
    if price == 0 {
        "Trocar oferta (grátis)".to_string()
    } else {
        format!("Trocar oferta ({price} ouro)")
    }
}

pub fn skip_label(gold: u32) -> String {
    format!("Pular (+{gold} ouro)")
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
enum CardButton {
    Card(usize),
    Reroll,
    Skip,
}

#[derive(Component)]
struct CardOverlay;

#[derive(Component)]
struct CardRow;

#[derive(Component)]
struct RerollLabel;

#[derive(Component)]
struct SkipLabel;

const SHADE_COLOR: Color = Color::srgba(0.04, 0.05, 0.07, 0.72);
const CARD_COLOR: Color = Color::srgb(0.2, 0.15, 0.11);
const CARD_HOVER_COLOR: Color = Color::srgb(0.27, 0.2, 0.15);
const ART_BACK_COLOR: Color = Color::srgba(0.0, 0.0, 0.0, 0.25);
const TEXT_COLOR: Color = Color::srgb(0.95, 0.9, 0.77);
const MUTED_COLOR: Color = Color::srgb(0.74, 0.68, 0.56);
const REROLL_COLOR: Color = Color::srgb(0.2, 0.4, 0.7);
const REROLL_HOVER_COLOR: Color = Color::srgb(0.27, 0.5, 0.84);
const SKIP_COLOR: Color = Color::srgb(0.62, 0.18, 0.14);
const SKIP_HOVER_COLOR: Color = Color::srgb(0.76, 0.24, 0.18);
const DISABLED_COLOR: Color = Color::srgb(0.32, 0.3, 0.28);
const TITLE_COLOR: Color = Color::srgb(0.85, 0.66, 0.14);
const CARD_SIZE: Vec2 = Vec2::new(220.0, 320.0);
const ART_HEIGHT: f32 = 110.0;
const CARD_KEYS: [KeyCode; 3] = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3];

fn text(content: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(content),
        TextFont::from_font_size(size),
        TextColor(color),
        TextLayout::justify(Justify::Center),
    )
}

fn spawn_card_overlay(mut commands: Commands) {
    commands
        .spawn((
            Name::new("CardOverlay"),
            CardOverlay,
            BlocksWorldPointer,
            Hovered::default(),
            Node {
                display: Display::None,
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                top: Val::Px(0.0),
                bottom: Val::Px(0.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: Val::Px(28.0),
                ..default()
            },
            BackgroundColor(SHADE_COLOR),
            GlobalZIndex(9),
        ))
        .with_children(|overlay| {
            overlay
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        padding: UiRect::axes(Val::Px(48.0), Val::Px(8.0)),
                        border_radius: BorderRadius::all(Val::Px(6.0)),
                        ..default()
                    },
                    BackgroundColor(TITLE_COLOR),
                ))
                .with_children(|title| {
                    title.spawn(text("Escolha uma carta", 28.0, Color::WHITE));
                    title.spawn(text("teclas 1, 2, 3", 13.0, Color::srgb(0.3, 0.2, 0.05)));
                });
            overlay.spawn((
                CardRow,
                Node {
                    column_gap: Val::Px(34.0),
                    align_items: AlignItems::Center,
                    ..default()
                },
            ));
            overlay
                .spawn(Node {
                    column_gap: Val::Px(14.0),
                    ..default()
                })
                .with_children(|row| {
                    spawn_action_button(row, CardButton::Reroll, RerollLabel, REROLL_COLOR);
                    spawn_action_button(row, CardButton::Skip, SkipLabel, SKIP_COLOR);
                });
        });
}

fn spawn_action_button(
    parent: &mut ChildSpawnerCommands,
    action: CardButton,
    label: impl Component,
    color: Color,
) {
    parent
        .spawn((
            Button,
            Hovered::default(),
            action,
            Node {
                min_width: Val::Px(220.0),
                padding: UiRect::axes(Val::Px(18.0), Val::Px(10.0)),
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(color),
        ))
        .with_child((label, text("", 20.0, Color::WHITE)));
}

fn art_node(asset_server: &AssetServer, art: CardArt) -> impl Bundle {
    let mut image = ImageNode::new(asset_server.load(art.path));
    image.rect = art.frame.map(|[x0, y0, x1, y1]| Rect::new(x0, y0, x1, y1));
    (
        image,
        Node {
            height: Val::Px(ART_HEIGHT),
            max_width: Val::Px(CARD_SIZE.x - 40.0),
            ..default()
        },
    )
}

fn spawn_card(
    parent: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    index: usize,
    card: CardId,
    status: String,
) {
    let def = card_def(card);
    let rarity = rarity_color(def.rarity);
    let shadow = rarity_glow(def.rarity).map_or_else(BoxShadow::default, |(color, blur)| {
        BoxShadow::new(color, Val::ZERO, Val::ZERO, Val::Px(2.0), Val::Px(blur))
    });
    parent
        .spawn((
            Button,
            Hovered::default(),
            CardButton::Card(index),
            Node {
                width: Val::Px(CARD_SIZE.x),
                height: Val::Px(CARD_SIZE.y),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(6.0),
                padding: UiRect::new(Val::Px(12.0), Val::Px(12.0), Val::Px(0.0), Val::Px(10.0)),
                border: UiRect::all(Val::Px(3.0)),
                border_radius: BorderRadius::all(Val::Px(10.0)),
                ..default()
            },
            BackgroundColor(CARD_COLOR),
            BorderColor::all(rarity),
            shadow,
        ))
        .with_children(|body| {
            body.spawn((
                Node {
                    width: Val::Percent(100.0),
                    justify_content: JustifyContent::Center,
                    padding: UiRect::vertical(Val::Px(6.0)),
                    border_radius: BorderRadius::bottom(Val::Px(8.0)),
                    ..default()
                },
                BackgroundColor(type_color(def.card_type)),
            ))
            .with_child(text(def.card_type.label(), 16.0, Color::WHITE));
            body.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(ART_HEIGHT + 12.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border_radius: BorderRadius::all(Val::Px(6.0)),
                    ..default()
                },
                BackgroundColor(ART_BACK_COLOR),
            ))
            .with_child(art_node(asset_server, card_art(card)));
            body.spawn(text(def.name, 20.0, TEXT_COLOR));
            body.spawn(text(def.text, 14.0, TEXT_COLOR));
            body.spawn(text(status, 13.0, MUTED_COLOR));
            body.spawn((Node {
                width: Val::Percent(100.0),
                margin: UiRect::top(Val::Auto),
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            },))
                .with_children(|footer| {
                    footer.spawn(text(format!("[{}]", index + 1), 13.0, MUTED_COLOR));
                    footer.spawn(text(def.rarity.label(), 13.0, rarity));
                });
        });
}

fn rebuild_cards(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    balance: Res<Balance>,
    offer: Res<CardOffer>,
    cards: Res<PlayerCards>,
    row: Single<Entity, With<CardRow>>,
) {
    let row = *row;
    commands.entity(row).despawn_children();
    let statuses: Vec<String> = offer
        .cards
        .iter()
        .map(|card| cards.collection.status_of(*card, &balance.cards).label())
        .collect();
    let offered = offer.cards.clone();
    let server = asset_server.clone();
    commands.entity(row).with_children(|parent| {
        for (index, (card, status)) in offered.into_iter().zip(statuses).enumerate() {
            spawn_card(parent, &server, index, card, status);
        }
    });
}

fn set_text(text: &mut Text, wanted: String) {
    if text.0 != wanted {
        text.0 = wanted;
    }
}

type ActionLabels<'w, 's> =
    Query<'w, 's, (&'static mut Text, Has<RerollLabel>), Or<(With<RerollLabel>, With<SkipLabel>)>>;

fn refresh_card_overlay(
    balance: Res<Balance>,
    offer: Res<CardOffer>,
    cards: Res<PlayerCards>,
    mut overlay: Single<&mut Node, With<CardOverlay>>,
    mut labels: ActionLabels,
) {
    let wanted = if offer.is_open() {
        Display::Flex
    } else {
        Display::None
    };
    if overlay.display != wanted {
        overlay.display = wanted;
    }
    if !offer.is_open() {
        return;
    }
    let price = offer.reroll_price(&cards, &balance);
    for (mut label, is_reroll) in &mut labels {
        let content = if is_reroll {
            reroll_label(price)
        } else {
            skip_label(skip_reward(&balance.cards))
        };
        set_text(&mut label, content);
    }
}

fn button_color(action: CardButton, hovered: bool, can_afford_reroll: bool) -> Color {
    match action {
        CardButton::Card(_) if hovered => CARD_HOVER_COLOR,
        CardButton::Card(_) => CARD_COLOR,
        CardButton::Reroll if !can_afford_reroll => DISABLED_COLOR,
        CardButton::Reroll if hovered => REROLL_HOVER_COLOR,
        CardButton::Reroll => REROLL_COLOR,
        CardButton::Skip if hovered => SKIP_HOVER_COLOR,
        CardButton::Skip => SKIP_COLOR,
    }
}

fn paint_card_buttons(
    balance: Res<Balance>,
    offer: Res<CardOffer>,
    cards: Res<PlayerCards>,
    stockpile: Res<Stockpile>,
    mut buttons: Query<(&CardButton, &Hovered, &mut BackgroundColor, &mut Node)>,
) {
    let can_afford = stockpile.gold >= offer.reroll_price(&cards, &balance);
    for (action, hovered, mut background, mut node) in &mut buttons {
        let color = button_color(*action, hovered.get(), can_afford);
        if background.0 != color {
            background.0 = color;
        }
        if let CardButton::Card(_) = action {
            let lift = if hovered.get() { -8.0 } else { 0.0 };
            if node.top != Val::Px(lift) {
                node.top = Val::Px(lift);
            }
        }
    }
}

fn press_card_keys(
    keys: Res<ButtonInput<KeyCode>>,
    offer: Res<CardOffer>,
    pause: Res<State<PauseState>>,
    mut choices: MessageWriter<ChooseCard>,
) {
    if !offer.is_open() || *pause.get() == PauseState::Paused {
        return;
    }
    if let Some(index) = CARD_KEYS.iter().position(|key| keys.just_pressed(*key)) {
        choices.write(ChooseCard(index));
    }
}

fn press_card_button(
    activate: On<Activate>,
    buttons: Query<&CardButton>,
    offer: Res<CardOffer>,
    mut choices: MessageWriter<ChooseCard>,
    mut rerolls: MessageWriter<RerollOffer>,
    mut skips: MessageWriter<SkipCard>,
) {
    let Ok(button) = buttons.get(activate.event().entity) else {
        return;
    };
    if !offer.is_open() {
        return;
    }
    match button {
        CardButton::Card(index) => {
            choices.write(ChooseCard(*index));
        }
        CardButton::Reroll => {
            rerolls.write(RerollOffer);
        }
        CardButton::Skip => {
            skips.write(SkipCard);
        }
    }
}

const DEMO_ROUND_END_FRAME: u32 = 5;

fn run_cards_demo(
    mut frame: Local<u32>,
    phase: Res<State<RunPhase>>,
    mut next: ResMut<NextState<RunPhase>>,
) {
    *frame += 1;
    if *frame == DEMO_ROUND_END_FRAME && *phase.get() == RunPhase::Preparation {
        next.set(RunPhase::RoundEnd);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::catalog;
    use std::path::Path;

    #[test]
    fn every_card_has_art_from_the_pack() {
        for def in catalog() {
            let art = card_art(def.id);
            let path = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("assets")
                .join(art.path);
            assert!(path.exists(), "{:?} art missing: {}", def.id, art.path);
            if let Some([x0, y0, x1, y1]) = art.frame {
                assert!(x1 > x0 && y1 > y0, "{:?} has an empty frame", def.id);
            }
        }
    }

    #[test]
    fn unlock_and_unit_cards_show_their_unit_or_building() {
        assert!(card_art(CardId::Archery).path.ends_with("Archery.png"));
        assert!(card_art(CardId::Monastery).path.ends_with("Monastery.png"));
        assert!(card_art(CardId::Lancers).path.contains("Lancer"));
        assert!(card_art(CardId::Fencing).path.contains("Warrior"));
    }

    #[test]
    fn reroll_label_says_free_or_price() {
        assert_eq!(reroll_label(0), "Trocar oferta (grátis)");
        assert_eq!(reroll_label(25), "Trocar oferta (25 ouro)");
        assert_eq!(skip_label(20), "Pular (+20 ouro)");
    }

    #[test]
    fn only_uncommon_and_rare_cards_glow() {
        assert!(rarity_glow(Rarity::Common).is_none());
        assert!(rarity_glow(Rarity::Uncommon).is_some());
        assert!(rarity_glow(Rarity::Rare).is_some());
    }

    #[test]
    fn each_card_type_has_its_own_color() {
        let colors: Vec<Color> = CardType::ALL.iter().map(|t| type_color(*t)).collect();
        for (i, a) in colors.iter().enumerate() {
            for b in &colors[i + 1..] {
                assert_ne!(a, b);
            }
        }
    }
}
