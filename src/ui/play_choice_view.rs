use bevy::ecs::system::SystemParam;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use crate::board::Board;
use crate::board::plans::{PlanBalance, PlanKind, formed_kinds, plan_step_text};
use crate::board::plans_panel::spawn_drawing;
use crate::buildings::seal_house::{SealReserved, seal_targets};
use crate::buildings::works::{Work, Works, work_price};
use crate::cards::decrees::{Decree, Decrees};
use crate::cards::effects::PlayerCards;
use crate::cards::hand::Hand;
use crate::cards::powers::ReplacePower;
use crate::cards::reserve::{CardSource, ReplacePowerWithReserved, Reserve};
use crate::cards::royal_copy::CopyDecree;
use crate::cards::royal_design::RaisePlan;
use crate::cards::run_rules::{CardTally, RunRules, day_rules};
use crate::cards::seals::{Card, Landing, Seal, SealRoom, effect_copies};
use crate::cards::{CardId, PowerSlot, card_def};
use crate::core::balance::{Balance, CardBalance};
use crate::meta::loadout::RunLoadout;
use crate::rounds::RunPhase;
use crate::ui::decrees_view::count_label;
use crate::ui::hand_view::card_art;
use crate::ui::kit::{
    MUTED_INK, Skin, Tint, Tone, bold_text, centered_text, full_screen_shade, kit_button,
    set_display, skin_image,
};
use crate::ui::pointer::{BlocksWorldPointer, PauseInput, WorldInput};

pub struct PlayChoiceViewPlugin;

impl Plugin for PlayChoiceViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayChoice>()
            .add_observer(press_choice_button)
            .add_systems(Startup, spawn_choice_overlay)
            .add_systems(
                Update,
                cancel_with_escape.before(WorldInput).before(PauseInput),
            )
            .add_systems(
                Update,
                (forget_stale_choice, rebuild_options, show_overlay).chain(),
            );
        if std::env::var("JUEGO_SCREENSHOT").is_ok()
            && std::env::var("JUEGO_DEMO").as_deref() == Ok("discard")
        {
            app.add_systems(Update, run_discard_demo);
        }
        if std::env::var("JUEGO_SCREENSHOT").is_ok()
            && std::env::var("JUEGO_DEMO").as_deref() == Ok("royal-copy")
        {
            app.add_systems(Update, run_royal_copy_demo);
        }
        if std::env::var("JUEGO_SCREENSHOT").is_ok()
            && std::env::var("JUEGO_DEMO").as_deref() == Ok("seal-house")
        {
            app.add_systems(Update, run_seal_house_demo);
        }
        if std::env::var("JUEGO_SCREENSHOT").is_ok()
            && std::env::var("JUEGO_DEMO").as_deref() == Ok("royal-design")
        {
            app.add_systems(Update, run_royal_design_demo);
        }
    }
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlayChoice(pub Option<ChoiceMatter>);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChoiceMatter {
    Play(CardSource),
    Seal,
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
enum PlayChoiceButton {
    Discard(usize),
    Copy(Decree),
    Seal(SealReserved),
    Design(PlanKind),
    Cancel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OptionArt {
    Card(CardId),
    Plan(PlanKind),
}

#[derive(Clone, Debug, PartialEq)]
struct PlayOption {
    button: PlayChoiceButton,
    art: OptionArt,
    name: &'static str,
    detail: String,
}

impl PlayOption {
    fn of_card(button: PlayChoiceButton, card: CardId, detail: String) -> Self {
        Self {
            button,
            art: OptionArt::Card(card),
            name: card_def(card).name,
            detail,
        }
    }
}

#[derive(Component)]
struct PlayChoiceOverlay;

#[derive(Component)]
struct PlayChoicePanel;

#[derive(Component)]
struct PlayChoiceOptions;

#[derive(Component)]
struct PlayChoiceTitle;

const OVERLAY_SHADE: Color = Color::srgba(0.04, 0.05, 0.07, 0.55);
const PANEL_SIZE: Vec2 = Vec2::new(560.0, 330.0);
const OPTION_SIZE: Vec2 = Vec2::new(104.0, 120.0);
const SEAL_OPTION_SIZE: Vec2 = Vec2::new(136.0, 172.0);
const OPTION_GAP: f32 = 10.0;
const OPTIONS_PER_ROW: usize = 10;
const PANEL_SIDE: f32 = 46.0;
const OPTION_ART: f32 = 44.0;

pub fn choice_title(card: impl Into<Card>) -> String {
    let card = card.into();
    match (card.id, effect_copies(card.seal)) {
        (CardId::RoyalCopy, _) => "Escolha o Decreto que a Cópia régia repete".into(),
        (CardId::RoyalDesign, 1) => "Escolha a Planta que sobe 1 nível".into(),
        (CardId::RoyalDesign, levels) => format!("Escolha a Planta que sobe {levels} níveis"),
        (id, _) => format!("Descarte um Poder para {}", card_def(id).name),
    }
}

pub fn uses_text(power: PowerSlot) -> String {
    let noun = if power.uses_per_round == 1 {
        "uso"
    } else {
        "usos"
    };
    format!("{} {noun}", power.uses_per_round)
}

fn spawn_choice_overlay(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands
        .spawn((
            Name::new("PlayChoice"),
            PlayChoiceOverlay,
            BlocksWorldPointer,
            Hovered::default(),
            Node {
                display: Display::None,
                ..full_screen_shade()
            },
            BackgroundColor(OVERLAY_SHADE),
            GlobalZIndex(8),
        ))
        .with_children(|overlay| {
            overlay
                .spawn((
                    PlayChoicePanel,
                    Node {
                        width: Val::Px(PANEL_SIZE.x),
                        height: Val::Px(PANEL_SIZE.y),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(12.0),
                        padding: UiRect::new(
                            Val::Px(PANEL_SIDE),
                            Val::Px(PANEL_SIDE),
                            Val::Px(22.0),
                            Val::Px(50.0),
                        ),
                        ..default()
                    },
                    skin_image(&asset_server, Skin::Banner),
                ))
                .with_children(|panel| {
                    panel
                        .spawn((
                            Node {
                                width: Val::Px(PANEL_SIZE.x - 60.0),
                                height: Val::Px(52.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                padding: UiRect::bottom(Val::Px(8.0)),
                                ..default()
                            },
                            skin_image(&asset_server, Skin::Ribbon(Tint::Red)),
                        ))
                        .with_child((PlayChoiceTitle, bold_text("", 18.0)));
                    panel.spawn((
                        PlayChoiceOptions,
                        Node {
                            column_gap: Val::Px(OPTION_GAP),
                            row_gap: Val::Px(OPTION_GAP),
                            flex_wrap: FlexWrap::Wrap,
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                    ));
                    panel
                        .spawn((
                            PlayChoiceButton::Cancel,
                            kit_button(&asset_server, Tone::Blue),
                            Node {
                                width: Val::Px(170.0),
                                height: Val::Px(46.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                padding: UiRect::bottom(Val::Px(4.0)),
                                ..default()
                            },
                        ))
                        .with_child(bold_text("Cancelar", 18.0));
                    panel.spawn(centered_text(
                        "Nada é pago se cancelar · Esc cancela",
                        13.0,
                        MUTED_INK,
                    ));
                });
        });
}

fn plan_options(levels: u32, board: &Board, balance: &PlanBalance) -> Vec<PlayOption> {
    formed_kinds(board)
        .into_iter()
        .map(|kind| PlayOption {
            button: PlayChoiceButton::Design(kind),
            art: OptionArt::Plan(kind),
            name: kind.name(),
            detail: plan_step_text(kind, levels, board, balance),
        })
        .collect()
}

fn play_options(card: CardId, powers: &[PowerSlot], decrees: &Decrees) -> Vec<PlayOption> {
    if card == CardId::RoyalCopy {
        return decrees
            .copyable()
            .map(|(decree, count)| {
                let button = PlayChoiceButton::Copy(decree);
                PlayOption::of_card(button, decree.card(), count_label(count))
            })
            .collect();
    }
    powers
        .iter()
        .enumerate()
        .map(|(slot, power)| {
            let button = PlayChoiceButton::Discard(slot);
            PlayOption::of_card(button, power.card, uses_text(*power))
        })
        .collect()
}

fn option_size(matter: ChoiceMatter) -> Vec2 {
    match matter {
        ChoiceMatter::Play(_) => OPTION_SIZE,
        ChoiceMatter::Seal => SEAL_OPTION_SIZE,
    }
}

pub fn panel_size(options: usize, option: Vec2) -> Vec2 {
    let columns = options.clamp(1, OPTIONS_PER_ROW) as f32;
    let extra_rows = options.div_ceil(OPTIONS_PER_ROW).max(1) - 1;
    let row_width = columns * option.x + (columns - 1.0) * OPTION_GAP;
    Vec2::new(
        PANEL_SIZE.x.max(row_width + 2.0 * PANEL_SIDE),
        PANEL_SIZE.y + option.y - OPTION_SIZE.y + extra_rows as f32 * (option.y + OPTION_GAP),
    )
}

fn seal_choices(
    reserve: &Reserve,
    room: SealRoom,
    rules: RunRules,
    balance: &CardBalance,
) -> Vec<PlayOption> {
    seal_targets(reserve, room)
        .into_iter()
        .filter_map(|target| {
            let sealed = Card::sealed(reserve.card(target.space)?.id, target.seal);
            Some(PlayOption {
                button: PlayChoiceButton::Seal(target),
                art: OptionArt::Card(sealed.id),
                name: card_def(sealed.id).name,
                detail: format!(
                    "{}\n{}\nCarta por {}",
                    target.seal.name(),
                    target.seal.rule(&balance.seals),
                    rules.price(sealed, Landing::Fresh, balance)
                ),
            })
        })
        .collect()
}

pub fn seal_title(price: u32) -> String {
    format!("Casa dos selos: escolha a carta e o Selo ({price})")
}

fn spawn_option_art(
    button: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    option_art: OptionArt,
) {
    let card = match option_art {
        OptionArt::Plan(kind) => return spawn_drawing(button, kind),
        OptionArt::Card(card) => card,
    };
    let art = card_art(card);
    let mut image = ImageNode::new(asset_server.load(art.path));
    image.rect = art.frame.map(|[x0, y0, x1, y1]| Rect::new(x0, y0, x1, y1));
    button.spawn((
        image,
        Node {
            height: Val::Px(OPTION_ART),
            max_width: Val::Px(OPTION_SIZE.x - 24.0),
            ..default()
        },
        Pickable::IGNORE,
    ));
}

fn spawn_option(
    parent: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    option: PlayOption,
    size: Vec2,
) {
    let tone = match option.button {
        PlayChoiceButton::Discard(_) => Tone::Red,
        _ => Tone::Blue,
    };
    parent
        .spawn((
            option.button,
            kit_button(asset_server, tone),
            Node {
                width: Val::Px(size.x),
                height: Val::Px(size.y),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: Val::Px(2.0),
                padding: UiRect::bottom(Val::Px(6.0)),
                ..default()
            },
        ))
        .with_children(|button| {
            spawn_option_art(button, asset_server, option.art);
            button.spawn((
                centered_text(option.name, 13.0, Color::WHITE),
                Pickable::IGNORE,
            ));
            button.spawn((bold_text(&option.detail, 12.0), Pickable::IGNORE));
        });
}

fn chosen_card(choice: &PlayChoice, hand: &Hand, reserve: &Reserve) -> Option<Card> {
    match choice.0? {
        ChoiceMatter::Play(source) => source.card(hand, reserve),
        ChoiceMatter::Seal => None,
    }
}

#[derive(SystemParam)]
struct ChoiceTable<'w> {
    hand: Res<'w, Hand>,
    reserve: Res<'w, Reserve>,
    cards: Res<'w, PlayerCards>,
    decrees: Res<'w, Decrees>,
    board: Res<'w, Board>,
    works: Res<'w, Works>,
    loadout: Res<'w, RunLoadout>,
    tally: Res<'w, CardTally>,
    balance: Res<'w, Balance>,
}

impl ChoiceTable<'_> {
    fn changed(&self) -> bool {
        self.cards.is_changed()
            || self.decrees.is_changed()
            || self.reserve.is_changed()
            || self.board.is_changed()
    }

    fn offer(&self, choice: &PlayChoice) -> Option<(String, Vec<PlayOption>)> {
        if choice.0? == ChoiceMatter::Seal {
            let room = SealRoom::of(&self.board);
            let rules = day_rules(&self.loadout, *self.tally, &self.decrees, &self.balance);
            let options = seal_choices(&self.reserve, room, rules, &self.balance.cards);
            let price = work_price(Work::SealHouse, &self.works, &self.balance.works);
            return (!options.is_empty()).then(|| (seal_title(price), options));
        }
        let card = chosen_card(choice, &self.hand, &self.reserve)?;
        let options = match card.id {
            CardId::RoyalDesign => {
                let copies = effect_copies(card.seal);
                plan_options(copies, &self.board, &self.balance.board.plans)
            }
            _ => play_options(card.id, self.cards.collection.powers(), &self.decrees),
        };
        Some((choice_title(card), options))
    }
}

fn forget_stale_choice(
    phase: Res<State<RunPhase>>,
    table: ChoiceTable,
    mut choice: ResMut<PlayChoice>,
) {
    if choice.0.is_none() {
        return;
    }
    if *phase.get() != RunPhase::Planning || table.offer(&choice).is_none() {
        choice.0 = None;
    }
}

fn rebuild_options(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    choice: Res<PlayChoice>,
    table: ChoiceTable,
    row: Single<Entity, With<PlayChoiceOptions>>,
    mut panel: Single<&mut Node, With<PlayChoicePanel>>,
    mut title: Single<&mut Text, With<PlayChoiceTitle>>,
) {
    if !choice.is_changed() && !table.changed() {
        return;
    }
    let (Some(matter), Some((heading, options))) = (choice.0, table.offer(&choice)) else {
        return;
    };
    title.0 = heading;
    let option = option_size(matter);
    let size = panel_size(options.len(), option);
    panel.width = Val::Px(size.x);
    panel.height = Val::Px(size.y);
    let server = asset_server.clone();
    commands
        .entity(*row)
        .despawn_children()
        .with_children(|row| {
            for choice in options {
                spawn_option(row, &server, choice, option);
            }
        });
}

fn show_overlay(choice: Res<PlayChoice>, mut overlay: Single<&mut Node, With<PlayChoiceOverlay>>) {
    set_display(&mut overlay, choice.0.is_some());
}

fn cancel_with_escape(
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut choice: ResMut<PlayChoice>,
) {
    if choice.0.is_none() {
        return;
    }
    if keys.clear_just_pressed(KeyCode::Escape) | mouse.clear_just_pressed(MouseButton::Right) {
        choice.0 = None;
    }
}

fn press_choice_button(
    activate: On<Activate>,
    buttons: Query<&PlayChoiceButton>,
    mut choice: ResMut<PlayChoice>,
    mut replacements: MessageWriter<ReplacePower>,
    mut reserved: MessageWriter<ReplacePowerWithReserved>,
    mut copies: MessageWriter<CopyDecree>,
    mut seals: MessageWriter<SealReserved>,
    mut designs: MessageWriter<RaisePlan>,
) {
    let Ok(button) = buttons.get(activate.event().entity) else {
        return;
    };
    let Some(matter) = choice.0.take() else {
        return;
    };
    match (*button, matter) {
        (
            PlayChoiceButton::Discard(discard),
            ChoiceMatter::Play(CardSource::Hand(slot_in_hand)),
        ) => {
            replacements.write(ReplacePower {
                slot_in_hand,
                discard,
            });
        }
        (PlayChoiceButton::Discard(discard), ChoiceMatter::Play(CardSource::Reserve(space))) => {
            reserved.write(ReplacePowerWithReserved { space, discard });
        }
        (PlayChoiceButton::Copy(decree), ChoiceMatter::Play(source)) => {
            copies.write(CopyDecree { source, decree });
        }
        (PlayChoiceButton::Design(plan), ChoiceMatter::Play(source)) => {
            designs.write(RaisePlan { source, plan });
        }
        (PlayChoiceButton::Seal(order), ChoiceMatter::Seal) => {
            seals.write(order);
        }
        _ => {}
    }
}

const DEMO_FRAME: u32 = 30;
const DEMO_POWERS: [CardId; 4] = [
    CardId::ArrowRain,
    CardId::WarCry,
    CardId::DivineHeal,
    CardId::Wildfire,
];

fn run_discard_demo(
    mut frame: Local<u32>,
    balance: Res<Balance>,
    mut hand: ResMut<Hand>,
    mut cards: ResMut<PlayerCards>,
    mut choice: ResMut<PlayChoice>,
    mut reveal: ResMut<crate::ui::hand_reveal::HandReveal>,
) {
    *frame += 1;
    if *frame != DEMO_FRAME {
        return;
    }
    for power in DEMO_POWERS {
        cards
            .collection
            .take_power(power, balance.cards.max_power_slots);
    }
    *hand = Hand::dealt(vec![CardId::Explosion, CardId::Archery, CardId::GoldChest]);
    *reveal = crate::ui::hand_reveal::HandReveal::settled(&hand);
    choice.0 = Some(ChoiceMatter::Play(CardSource::Hand(0)));
}

const COPY_DEMO_REPEATED: [Decree; 3] = [Decree::Fury, Decree::Usury, Decree::Usury];

fn run_royal_copy_demo(
    mut frame: Local<u32>,
    mut hand: ResMut<Hand>,
    mut decrees: ResMut<Decrees>,
    mut treasury: ResMut<crate::economy::Treasury>,
    mut choice: ResMut<PlayChoice>,
    mut reveal: ResMut<crate::ui::hand_reveal::HandReveal>,
) {
    *frame += 1;
    if *frame != DEMO_FRAME {
        return;
    }
    *decrees = Decrees::with(&Decree::ALL);
    for decree in COPY_DEMO_REPEATED {
        decrees.enact(decree);
    }
    treasury.gold = 200;
    *hand = Hand::dealt(vec![CardId::RoyalCopy, CardId::Archery, CardId::GoldChest]);
    *reveal = crate::ui::hand_reveal::HandReveal::settled(&hand);
    choice.0 = Some(ChoiceMatter::Play(CardSource::Hand(0)));
}

const SEAL_DEMO_RESERVE: [Option<Card>; 2] = [
    Some(Card {
        id: CardId::Tower,
        seal: None,
    }),
    Some(Card::sealed(CardId::Barracks, Seal::Leased)),
];

fn run_seal_house_demo(
    mut frame: Local<u32>,
    mut reserve: ResMut<Reserve>,
    mut treasury: ResMut<crate::economy::Treasury>,
    mut choice: ResMut<PlayChoice>,
) {
    *frame += 1;
    if *frame != DEMO_FRAME {
        return;
    }
    treasury.gold = 900;
    *reserve = Reserve::holding(&SEAL_DEMO_RESERVE);
    choice.0 = Some(ChoiceMatter::Seal);
}

fn run_royal_design_demo(
    mut frame: Local<u32>,
    mut hand: ResMut<Hand>,
    mut board: ResMut<Board>,
    mut choice: ResMut<PlayChoice>,
    mut reveal: ResMut<crate::ui::hand_reveal::HandReveal>,
) {
    *frame += 1;
    if *frame != DEMO_FRAME {
        return;
    }
    *board = crate::board::plans_panel::demo_board();
    board.raise_plan(PlanKind::Row);
    *hand = Hand::dealt(vec![
        CardId::RoyalDesign,
        CardId::Archery,
        CardId::GoldChest,
    ]);
    *reveal = crate::ui::hand_reveal::HandReveal::settled(&hand);
    choice.0 = Some(ChoiceMatter::Play(CardSource::Hand(0)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_seal_house_offers_each_seal_with_its_rule_and_the_new_price() {
        let reserve = Reserve::holding(&[Some(Card::sealed(CardId::Forge, Seal::Golden))]);
        let balance = CardBalance::default();
        let room = SealRoom {
            expansions: 0,
            burnable: 0,
        };
        let rules = RunRules {
            surcharge: 7,
            ..RunRules::STANDARD
        };
        let offered = seal_choices(&reserve, room, rules, &balance);
        let price = rules.price(
            Card::sealed(CardId::Forge, Seal::Twin),
            Landing::Fresh,
            &balance,
        );
        assert_eq!(offered.len(), 1);
        assert_eq!(
            offered[0].detail,
            format!("Gêmea\nEfeito vale duas vezes\nCarta por {price}")
        );
        let size = panel_size(6, SEAL_OPTION_SIZE);
        assert!(size.x < 1_280.0 && size.y < 720.0);
    }

    #[test]
    fn the_royal_copy_offers_each_active_decree_once() {
        let decrees = Decrees::with(&[
            Decree::Usury,
            Decree::Fury,
            Decree::Usury,
            Decree::SameBlade,
        ]);
        let offered: Vec<_> = play_options(CardId::RoyalCopy, &[], &decrees)
            .into_iter()
            .map(|option| (option.button, option.detail))
            .collect();
        assert_eq!(
            offered,
            [
                (PlayChoiceButton::Copy(Decree::Fury), "×1".to_string()),
                (PlayChoiceButton::Copy(Decree::Usury), "×2".to_string()),
            ]
        );
    }

    #[test]
    fn a_new_power_offers_the_powers_to_discard() {
        let power = PowerSlot::new(CardId::WarCry, 1);
        let decrees = Decrees::with(&[Decree::Fury]);
        let offered = play_options(CardId::Explosion, &[power], &decrees);
        assert_eq!(offered.len(), 1);
        assert_eq!(offered[0].button, PlayChoiceButton::Discard(0));
    }

    #[test]
    fn the_panel_grows_with_the_options() {
        let size = |options| panel_size(options, OPTION_SIZE);
        let row = OPTIONS_PER_ROW;
        assert_eq!(size(0), PANEL_SIZE);
        assert_eq!(size(4), PANEL_SIZE);
        assert!(size(6).x > PANEL_SIZE.x);
        assert_eq!(size(6).y, PANEL_SIZE.y);
        assert_eq!(size(row + 1).x, size(row).x);
        assert!(size(2 * row + 1).y > size(2 * row).y);
        assert!(size(Decree::COUNT).x <= 1280.0 && size(Decree::COUNT).y <= 720.0);
    }

    #[test]
    fn labels_name_the_new_power_and_the_uses() {
        assert_eq!(
            choice_title(CardId::Explosion),
            "Descarte um Poder para Explosão"
        );
        let one = PowerSlot::new(CardId::WarCry, 1);
        assert_eq!(uses_text(one), "1 uso");
        let two = PowerSlot {
            uses_per_round: 2,
            ..one
        };
        assert_eq!(uses_text(two), "2 usos");
    }

    #[test]
    fn choice_without_its_card_has_nothing_to_play() {
        let hand = Hand::dealt(vec![CardId::Explosion]);
        let reserve = Reserve::holding(&[None, Some(CardId::WarCry)]);
        let chosen = |source: Option<CardSource>| {
            chosen_card(&PlayChoice(source.map(ChoiceMatter::Play)), &hand, &reserve)
                .map(|card| card.id)
        };
        assert_eq!(chosen(Some(CardSource::Hand(0))), Some(CardId::Explosion));
        assert_eq!(chosen(Some(CardSource::Hand(2))), None);
        assert_eq!(chosen(Some(CardSource::Reserve(1))), Some(CardId::WarCry));
        assert_eq!(chosen(None), None);
        let empty = Reserve::default();
        let source = PlayChoice(Some(ChoiceMatter::Play(CardSource::Reserve(0))));
        assert_eq!(chosen_card(&source, &hand, &empty), None);
    }

    #[test]
    fn the_title_of_the_royal_design_says_how_many_levels_it_raises() {
        let twin = Card::sealed(CardId::RoyalDesign, crate::cards::seals::Seal::Twin);
        assert_eq!(
            choice_title(CardId::RoyalDesign),
            "Escolha a Planta que sobe 1 nível"
        );
        assert_eq!(choice_title(twin), "Escolha a Planta que sobe 2 níveis");
    }

    #[test]
    fn the_royal_design_offers_each_formed_plan_with_both_bonuses() {
        let board = crate::board::plans::tests::sketch(&["la.", "mt.", "qqq"]);
        let offered: Vec<_> = plan_options(1, &board, &PlanBalance::default())
            .into_iter()
            .map(|option| (option.button, option.name, option.detail))
            .collect();
        let step = || "+40% para +60%".to_string();
        assert_eq!(
            offered,
            [
                (PlayChoiceButton::Design(PlanKind::Row), "Fileira", step()),
                (PlayChoiceButton::Design(PlanKind::Square), "Praça", step()),
            ]
        );
    }
}
