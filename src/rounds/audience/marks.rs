use bevy::prelude::*;

use crate::board::slots::{LotSlot, slot_position};
use crate::board::{Board, Lot};
use crate::core::balance::Balance;
use crate::rounds::audience::seer::{Promise, SeerMarks};
use crate::rounds::audience::visitors::PactBalance;

pub struct SeerMarksViewPlugin;

impl Plugin for SeerMarksViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            draw_seer_marks
                .run_if(resource_changed::<Board>.or_else(resource_changed::<SeerMarks>)),
        );
    }
}

pub fn promises_at(marks: &SeerMarks, lot: Lot) -> Vec<Promise> {
    marks
        .iter()
        .filter(|mark| mark.lot == lot)
        .map(|mark| mark.promise)
        .collect()
}

pub fn mark_label(promises: &[Promise], pacts: &PactBalance) -> String {
    promises
        .iter()
        .map(|promise| match promise {
            Promise::Level => format!("+{}", pacts.seer_levels),
            Promise::Double => "×2".to_string(),
        })
        .collect()
}

fn wait_label(days: u32) -> String {
    match days {
        0 | 1 => "amanhã".to_string(),
        days => format!("em {days} dias"),
    }
}

pub fn promise_note(promise: Promise, day: u32, today: u32, pacts: &PactBalance) -> String {
    let promised = match promise {
        Promise::Level => format!("a construção daqui sobe {} nível", pacts.seer_levels),
        Promise::Double => "o Esquadrão daqui dobra de tropas".to_string(),
    };
    let wait = wait_label(day.saturating_sub(today));
    format!("Vidente: {wait}, no dia {day}, {promised}")
}

#[derive(Component)]
struct SeerMarker;

const PLATE_SIZE: Vec2 = Vec2::new(36.0, 28.0);
const RIM: f32 = 3.0;
const RIM_COLOR: Color = Color::srgb(0.93, 0.82, 1.0);
const PLATE_COLOR: Color = Color::srgb(0.42, 0.2, 0.62);
const FONT: f32 = 17.0;
const CROWDED_FONT: f32 = 12.0;

fn plate_shift() -> Vec3 {
    Vec3::new(
        0.0,
        (LotSlot::Marks.rect().height() - PLATE_SIZE.y) / 2.0,
        0.0,
    )
}

fn draw_seer_marks(
    mut commands: Commands,
    board: Res<Board>,
    marks: Res<SeerMarks>,
    balance: Res<Balance>,
    markers: Query<Entity, With<SeerMarker>>,
) {
    for marker in &markers {
        commands.entity(marker).despawn();
    }
    for lot in board.lots() {
        let promises = promises_at(&marks, lot);
        if promises.is_empty() {
            continue;
        }
        let place = slot_position(board.size(), lot, LotSlot::Marks) + plate_shift();
        let font = match promises.len() {
            1 => FONT,
            _ => CROWDED_FONT,
        };
        commands
            .spawn((
                Name::new("SeerMark"),
                SeerMarker,
                LotSlot::Marks,
                Sprite::from_color(RIM_COLOR, PLATE_SIZE),
                Transform::from_translation(place),
            ))
            .with_children(|marker| {
                marker.spawn((
                    Sprite::from_color(PLATE_COLOR, PLATE_SIZE - Vec2::splat(2.0 * RIM)),
                    Transform::from_xyz(0.0, 0.0, 0.01),
                ));
                marker.spawn((
                    Text2d::new(mark_label(&promises, &balance.pacts)),
                    TextFont::from_font_size(font),
                    TextColor(Color::WHITE),
                    Transform::from_xyz(0.0, 0.0, 0.02),
                ));
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOT: Lot = Lot::new(0, 0);

    #[test]
    fn a_lot_shows_every_promise_made_to_it() {
        let pacts = PactBalance::default();
        let mut marks = SeerMarks::default();
        marks.mark(&[LOT, Lot::new(1, 1)], Promise::Level);
        marks.mark(&[LOT], Promise::Double);
        assert_eq!(mark_label(&promises_at(&marks, LOT), &pacts), "+1×2");
        assert_eq!(
            mark_label(&promises_at(&marks, Lot::new(1, 1)), &pacts),
            "+1"
        );
        assert!(promises_at(&marks, Lot::new(2, 2)).is_empty());
    }

    #[test]
    fn the_note_says_the_promise_and_the_days_left() {
        let pacts = PactBalance::default();
        assert_eq!(
            promise_note(Promise::Level, 10, 4, &pacts),
            "Vidente: em 6 dias, no dia 10, a construção daqui sobe 1 nível"
        );
        assert_eq!(
            promise_note(Promise::Double, 10, 9, &pacts),
            "Vidente: amanhã, no dia 10, o Esquadrão daqui dobra de tropas"
        );
    }

    #[test]
    fn the_plate_stays_above_the_ruins_inside_its_corner() {
        let slot = LotSlot::Marks.rect();
        let center = plate_shift().truncate();
        let plate = Rect::from_center_size(center, PLATE_SIZE);
        let local = Rect::from_center_size(Vec2::ZERO, slot.size());
        assert_eq!(plate.union(local), local);
        assert!(plate.min.y >= local.min.y + PLATE_SIZE.y);
    }
}
