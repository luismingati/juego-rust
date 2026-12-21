use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use crate::cards::effects::PlayerCards;
use crate::cards::hand::Hand;
use crate::cards::powers::ReplacePower;
use crate::cards::reserve::{CardSource, ReplacePowerWithReserved, Reserve};
use crate::cards::{CardId, PowerSlot, card_def};
use crate::rounds::RunPhase;
use crate::ui::hand_view::card_art;
use crate::ui::kit::{
    MUTED_INK, Skin, Tint, Tone, bold_text, centered_text, full_screen_shade, kit_button,
    set_display, skin_image,
};
use crate::ui::pointer::{BlocksWorldPointer, PauseInput, WorldInput};

pub struct PowerDiscardViewPlugin;

impl Plugin for PowerDiscardViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<DiscardChoice>()
            .add_observer(press_discard_button)
            .add_systems(Startup, spawn_discard_overlay)
            .add_systems(
                Update,
                cancel_with_escape.before(WorldInput).before(PauseInput),
            )
            .add_systems(
                Update,
                (forget_stale_choice, rebuild_discard_options, show_overlay).chain(),
            );
        if std::env::var("JUEGO_SCREENSHOT").is_ok()
            && std::env::var("JUEGO_DEMO").as_deref() == Ok("discard")
        {
            app.add_systems(Update, run_discard_demo);
        }
    }
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DiscardChoice(pub Option<CardSource>);

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
enum DiscardButton {
    Power(usize),
    Cancel,
}

#[derive(Component)]
struct DiscardOverlay;

#[derive(Component)]
struct DiscardOptions;

#[derive(Component)]
struct DiscardTitle;

const OVERLAY_SHADE: Color = Color::srgba(0.04, 0.05, 0.07, 0.55);
const PANEL_SIZE: Vec2 = Vec2::new(560.0, 330.0);
const OPTION_SIZE: Vec2 = Vec2::new(104.0, 120.0);
const OPTION_ART: f32 = 44.0;

pub fn discard_title(card: CardId) -> String {
    format!("Descarte um Poder para {}", card_def(card).name)
}

pub fn uses_text(power: PowerSlot) -> String {
    let noun = if power.uses_per_round == 1 {
        "uso"
    } else {
        "usos"
    };
    format!("{} {noun}", power.uses_per_round)
}

fn spawn_discard_overlay(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands
        .spawn((
            Name::new("PowerDiscard"),
            DiscardOverlay,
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
                    Node {
                        width: Val::Px(PANEL_SIZE.x),
                        height: Val::Px(PANEL_SIZE.y),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(12.0),
                        padding: UiRect::new(
                            Val::Px(46.0),
                            Val::Px(46.0),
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
                        .with_child((DiscardTitle, bold_text("", 18.0)));
                    panel.spawn((
                        DiscardOptions,
                        Node {
                            column_gap: Val::Px(10.0),
                            ..default()
                        },
                    ));
                    panel
                        .spawn((
                            DiscardButton::Cancel,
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

fn spawn_option(
    parent: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    slot: usize,
    power: PowerSlot,
) {
    let art = card_art(power.card);
    let mut image = ImageNode::new(asset_server.load(art.path));
    image.rect = art.frame.map(|[x0, y0, x1, y1]| Rect::new(x0, y0, x1, y1));
    parent
        .spawn((
            DiscardButton::Power(slot),
            kit_button(asset_server, Tone::Red),
            Node {
                width: Val::Px(OPTION_SIZE.x),
                height: Val::Px(OPTION_SIZE.y),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: Val::Px(2.0),
                padding: UiRect::bottom(Val::Px(6.0)),
                ..default()
            },
        ))
        .with_children(|button| {
            button.spawn((
                image,
                Node {
                    height: Val::Px(OPTION_ART),
                    max_width: Val::Px(OPTION_SIZE.x - 24.0),
                    ..default()
                },
                Pickable::IGNORE,
            ));
            button.spawn((bold_text(card_def(power.card).name, 13.0), Pickable::IGNORE));
            button.spawn((bold_text(uses_text(power), 12.0), Pickable::IGNORE));
        });
}

fn chosen_card(choice: &DiscardChoice, hand: &Hand, reserve: &Reserve) -> Option<CardId> {
    choice.0.and_then(|source| source.card(hand, reserve))
}

fn forget_stale_choice(
    phase: Res<State<RunPhase>>,
    hand: Res<Hand>,
    reserve: Res<Reserve>,
    mut choice: ResMut<DiscardChoice>,
) {
    let stale =
        *phase.get() != RunPhase::Planning || chosen_card(&choice, &hand, &reserve).is_none();
    if stale && choice.0.is_some() {
        choice.0 = None;
    }
}

fn rebuild_discard_options(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    choice: Res<DiscardChoice>,
    hand: Res<Hand>,
    reserve: Res<Reserve>,
    cards: Res<PlayerCards>,
    options: Single<Entity, With<DiscardOptions>>,
    mut title: Single<&mut Text, With<DiscardTitle>>,
) {
    if !choice.is_changed() && !cards.is_changed() {
        return;
    }
    let Some(card) = chosen_card(&choice, &hand, &reserve) else {
        return;
    };
    title.0 = discard_title(card);
    let powers: Vec<PowerSlot> = cards.collection.powers().to_vec();
    let server = asset_server.clone();
    commands
        .entity(*options)
        .despawn_children()
        .with_children(|row| {
            for (slot, power) in powers.into_iter().enumerate() {
                spawn_option(row, &server, slot, power);
            }
        });
}

fn show_overlay(choice: Res<DiscardChoice>, mut overlay: Single<&mut Node, With<DiscardOverlay>>) {
    set_display(&mut overlay, choice.0.is_some());
}

fn cancel_with_escape(
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut choice: ResMut<DiscardChoice>,
) {
    if choice.0.is_none() {
        return;
    }
    if keys.clear_just_pressed(KeyCode::Escape) | mouse.clear_just_pressed(MouseButton::Right) {
        choice.0 = None;
    }
}

fn press_discard_button(
    activate: On<Activate>,
    buttons: Query<&DiscardButton>,
    mut choice: ResMut<DiscardChoice>,
    mut replacements: MessageWriter<ReplacePower>,
    mut reserved: MessageWriter<ReplacePowerWithReserved>,
) {
    let Ok(button) = buttons.get(activate.event().entity) else {
        return;
    };
    let Some(source) = choice.0.take() else {
        return;
    };
    let DiscardButton::Power(discard) = *button else {
        return;
    };
    match source {
        CardSource::Hand(slot_in_hand) => {
            replacements.write(ReplacePower {
                slot_in_hand,
                discard,
            });
        }
        CardSource::Reserve(space) => {
            reserved.write(ReplacePowerWithReserved { space, discard });
        }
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
    balance: Res<crate::core::balance::Balance>,
    mut hand: ResMut<Hand>,
    mut cards: ResMut<PlayerCards>,
    mut choice: ResMut<DiscardChoice>,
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
    choice.0 = Some(CardSource::Hand(0));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_name_the_new_power_and_the_uses() {
        assert_eq!(
            discard_title(CardId::Explosion),
            "Descarte um Poder para Explosão"
        );
        let one = PowerSlot {
            card: CardId::WarCry,
            uses_per_round: 1,
        };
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
        let chosen = |source| chosen_card(&DiscardChoice(source), &hand, &reserve);
        assert_eq!(chosen(Some(CardSource::Hand(0))), Some(CardId::Explosion));
        assert_eq!(chosen(Some(CardSource::Hand(2))), None);
        assert_eq!(chosen(Some(CardSource::Reserve(1))), Some(CardId::WarCry));
        assert_eq!(chosen(None), None);
        let empty = Reserve::default();
        let source = DiscardChoice(Some(CardSource::Reserve(0)));
        assert_eq!(chosen_card(&source, &hand, &empty), None);
    }
}
