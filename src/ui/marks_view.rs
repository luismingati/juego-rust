use bevy::picking::hover::Hovered;
use bevy::prelude::*;

use crate::board::doctrine_view::celebrate;
use crate::board::view::crowded_board;
use crate::board::{Board, board_rect};
use crate::cards::copies::copies_count;
use crate::cards::effects::PlayerCards;
use crate::cards::hand::Hand;
use crate::cards::powers::marks::{Mark, MarksReached, PowerMark, power_marks};
use crate::cards::seals::{Card, Seal};
use crate::cards::{CardCollection, CardId, PowerSlot};
use crate::core::balance::Balance;
use crate::economy::Treasury;
use crate::rounds::RunPhase;
use crate::ui::hand_reveal::HandReveal;
use crate::ui::hand_view::MARK_COLOR;
use crate::ui::kit::{CREAM, Skin, set_display, set_text, skin_image_scaled, text};
use crate::ui::powers_view::{PANEL_CORNER_SCALE, PanelBuilt, PowerButton, PowerPanel};

pub struct MarksViewPlugin;

impl Plugin for MarksViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PinnedMarks>()
            .add_systems(Startup, spawn_marks_note.after(PanelBuilt))
            .add_systems(Update, (show_marks_note, celebrate_marks));
        if std::env::var("JUEGO_SCREENSHOT").is_ok()
            && std::env::var("JUEGO_DEMO").as_deref() == Ok("power-marks")
        {
            app.add_systems(Update, run_power_marks_demo);
        }
    }
}

const NOTE_WIDTH: f32 = 236.0;
const NOTE_GAP: f32 = 6.0;
const TITLE_SIZE: f32 = 14.0;
const MARK_SIZE: f32 = 13.0;
const UNLIT_COLOR: Color = Color::srgba(0.98, 0.93, 0.82, 0.5);

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PinnedMarks(pub Option<usize>);

#[derive(Component)]
struct MarksNote;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
enum NoteLine {
    Title,
    Mark(usize),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MarkLine {
    pub text: String,
    pub lit: bool,
}

pub fn mark_lines(power: PowerSlot) -> Vec<MarkLine> {
    power_marks(power.card)
        .into_iter()
        .map(|PowerMark { mark, text }| MarkLine {
            text: format!("{} cópias: {text}", mark.copies()),
            lit: mark.reached(power.copies()),
        })
        .collect()
}

pub fn celebration_notice(reached: &MarksReached) -> String {
    let texts: Vec<&str> = reached.marks.iter().map(|mark| mark.text).collect();
    format!("{}!\n{}", reached.card.def().name, texts.join("\n"))
}

fn spawn_marks_note(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    panel: Single<Entity, With<PowerPanel>>,
) {
    commands
        .spawn((
            Name::new("MarksNote"),
            MarksNote,
            Node {
                display: Display::None,
                position_type: PositionType::Absolute,
                width: Val::Px(NOTE_WIDTH),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(3.0),
                padding: UiRect::axes(Val::Px(14.0), Val::Px(12.0)),
                ..default()
            },
            skin_image_scaled(&asset_server, Skin::Wood, PANEL_CORNER_SCALE),
            GlobalZIndex(9),
            Pickable::IGNORE,
            ChildOf(*panel),
        ))
        .with_children(|note| {
            note.spawn((
                NoteLine::Title,
                text("", TITLE_SIZE, CREAM),
                Pickable::IGNORE,
            ));
            for index in 0..Mark::ALL.len() {
                note.spawn((
                    NoteLine::Mark(index),
                    text("", MARK_SIZE, UNLIT_COLOR),
                    Pickable::IGNORE,
                ));
            }
        });
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct NotePlace {
    top: Val,
    bottom: Val,
    right: Val,
    margin: UiRect,
}

fn note_place(phase: RunPhase) -> NotePlace {
    if phase == RunPhase::Planning {
        NotePlace {
            top: Val::Px(0.0),
            bottom: Val::Auto,
            right: Val::Percent(100.0),
            margin: UiRect::right(Val::Px(NOTE_GAP)),
        }
    } else {
        NotePlace {
            top: Val::Auto,
            bottom: Val::Percent(100.0),
            right: Val::Px(0.0),
            margin: UiRect::bottom(Val::Px(NOTE_GAP)),
        }
    }
}

fn place_note(note: &mut Mut<Node>, phase: RunPhase) {
    let wanted = note_place(phase);
    let current = NotePlace {
        top: note.top,
        bottom: note.bottom,
        right: note.right,
        margin: note.margin,
    };
    if current != wanted {
        note.top = wanted.top;
        note.bottom = wanted.bottom;
        note.right = wanted.right;
        note.margin = wanted.margin;
    }
}

fn show_marks_note(
    cards: Res<PlayerCards>,
    pinned: Res<PinnedMarks>,
    phase: Res<State<RunPhase>>,
    buttons: Query<(&PowerButton, &Hovered)>,
    mut note: Single<&mut Node, With<MarksNote>>,
    mut lines: Query<(&NoteLine, &mut Text, &mut TextColor)>,
) {
    let hovered = buttons
        .iter()
        .find(|(_, hovered)| hovered.get())
        .map(|(button, _)| button.0);
    let power = hovered
        .or(pinned.0)
        .and_then(|slot| cards.collection.powers().get(slot));
    let marks = power.map(|power| mark_lines(*power)).unwrap_or_default();
    set_display(&mut note, !marks.is_empty());
    place_note(&mut note, *phase.get());
    let Some(power) = power.filter(|_| !marks.is_empty()) else {
        return;
    };
    for (line, mut content, mut color) in &mut lines {
        let (label, wanted) = match line {
            NoteLine::Title => (
                format!(
                    "{} · {}",
                    power.card.def().name,
                    copies_count(power.copies())
                ),
                CREAM,
            ),
            NoteLine::Mark(index) => match marks.get(*index) {
                Some(mark) if mark.lit => (mark.text.clone(), MARK_COLOR),
                Some(mark) => (mark.text.clone(), UNLIT_COLOR),
                None => (String::new(), UNLIT_COLOR),
            },
        };
        set_text(&mut content, label);
        if color.0 != wanted {
            color.0 = wanted;
        }
    }
}

fn celebrate_marks(
    mut commands: Commands,
    mut reached: MessageReader<MarksReached>,
    board: Res<Board>,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    let notices: Vec<String> = reached.read().map(celebration_notice).collect();
    if notices.is_empty() {
        return;
    }
    celebrate(
        &mut commands,
        &asset_server,
        &mut layouts,
        board_rect(board.size()).center(),
        notices.join("\n"),
    );
}

const DEMO_FRAME: u32 = 30;
const DEMO_GOLD: u32 = 300;
const DEMO_POWERS: [(CardId, u32); 4] = [
    (CardId::ArrowRain, 9),
    (CardId::WarCry, 7),
    (CardId::DivineHeal, 5),
    (CardId::Wildfire, 1),
];
const DEMO_HAND: [Card; 3] = [
    Card {
        id: CardId::ArrowRain,
        seal: None,
    },
    Card::sealed(CardId::ArrowRain, Seal::Twin),
    Card {
        id: CardId::WarCry,
        seal: None,
    },
];

fn holding(powers: &[(CardId, u32)], slots: usize) -> CardCollection {
    let mut collection = CardCollection::default();
    for (card, copies) in powers {
        for _ in 0..*copies {
            collection.take_power(*card, slots);
        }
    }
    collection
}

fn run_power_marks_demo(
    mut frame: Local<u32>,
    balance: Res<Balance>,
    mut board: ResMut<Board>,
    mut cards: ResMut<PlayerCards>,
    mut hand: ResMut<Hand>,
    mut treasury: ResMut<Treasury>,
    mut reveal: ResMut<HandReveal>,
    mut pinned: ResMut<PinnedMarks>,
) {
    *frame += 1;
    if *frame != DEMO_FRAME {
        return;
    }
    *board = crowded_board();
    cards.collection = holding(&DEMO_POWERS, balance.cards.max_power_slots);
    *hand = Hand::dealt(DEMO_HAND.to_vec());
    *reveal = HandReveal::settled(&hand);
    treasury.gold = DEMO_GOLD;
    pinned.0 = Some(0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::powers::marks::marks_reached;

    fn held(card: CardId, copies: u32) -> PowerSlot {
        holding(&[(card, copies)], 4).powers()[0]
    }

    #[test]
    fn the_panel_lists_the_three_marks_and_lights_the_reached_ones() {
        let lines = mark_lines(held(CardId::ArrowRain, 10));
        assert_eq!(lines[0].text, "5 cópias: Área 50% maior");
        let lit: Vec<bool> = lines.iter().map(|line| line.lit).collect();
        assert_eq!(lit, [true, true, false]);
        assert!(mark_lines(PowerSlot::new(CardId::Forge, None)).is_empty());
    }

    #[test]
    fn the_party_names_the_power_and_every_mark_it_reached() {
        let reached = MarksReached {
            card: CardId::ArrowRain,
            marks: marks_reached(CardId::ArrowRain, 4, 10),
        };
        assert_eq!(
            celebration_notice(&reached),
            "Chuva de flechas!\nÁrea 50% maior\nDeixa alvos em chamas"
        );
    }
}
