use bevy::prelude::*;
use bevy::sprite::Text2dShadow;

use crate::board::Board;
use crate::board::slots::{LotSlot, slot_position};
use crate::cards::seals::{Seal, SealBalance, battles_left};
use crate::core::balance::Balance;

pub struct SealMarksPlugin;

impl Plugin for SealMarksPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, draw_seal_marks.run_if(resource_changed::<Board>));
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SealFigure {
    Text(String),
    Lock,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SealMark {
    pub figure: SealFigure,
    pub plate: Color,
}

pub fn seal_color(seal: Seal) -> Color {
    match seal {
        Seal::Golden => Color::srgb(0.78, 0.55, 0.08),
        Seal::Twin => Color::srgb(0.16, 0.42, 0.72),
        Seal::Ephemeral => Color::srgb(0.45, 0.45, 0.52),
        Seal::Leased => Color::srgb(0.7, 0.2, 0.16),
        Seal::Rooted => Color::srgb(0.24, 0.46, 0.2),
    }
}

pub fn seal_mark(seal: Seal, battles: u32, balance: &SealBalance) -> SealMark {
    let figure = match seal {
        Seal::Golden => SealFigure::Text(format!("+{}", balance.golden_income)),
        Seal::Twin => SealFigure::Text("×2".to_string()),
        Seal::Ephemeral => SealFigure::Text(format!("{}d", battles_left(battles, balance))),
        Seal::Leased => SealFigure::Text(format!("-{}", balance.leased_fee)),
        Seal::Rooted => SealFigure::Lock,
    };
    SealMark {
        figure,
        plate: seal_color(seal),
    }
}

#[derive(Component)]
struct SealMarker;

const RIM: f32 = 3.0;
const RIM_COLOR: Color = Color::srgb(0.98, 0.93, 0.8);
const FONT: f32 = 19.0;
const LOCK_BODY: Rect = Rect {
    min: Vec2::new(-8.0, -10.0),
    max: Vec2::new(8.0, 2.0),
};
const LOCK_SHACKLE: [Rect; 3] = [
    Rect {
        min: Vec2::new(-6.0, 2.0),
        max: Vec2::new(-3.0, 9.0),
    },
    Rect {
        min: Vec2::new(3.0, 2.0),
        max: Vec2::new(6.0, 9.0),
    },
    Rect {
        min: Vec2::new(-6.0, 8.0),
        max: Vec2::new(6.0, 11.0),
    },
];

fn draw_seal_marks(
    mut commands: Commands,
    board: Res<Board>,
    balance: Res<Balance>,
    markers: Query<Entity, With<SealMarker>>,
) {
    for marker in &markers {
        commands.entity(marker).despawn();
    }
    let size = LotSlot::Seal.rect().size();
    for lot in board.lots() {
        let record = board.record(lot);
        let Some(seal) = record.seal else {
            continue;
        };
        let mark = seal_mark(seal, record.battles, &balance.cards.seals);
        commands
            .spawn((
                Name::new("SealMark"),
                SealMarker,
                LotSlot::Seal,
                Sprite::from_color(RIM_COLOR, size),
                Transform::from_translation(slot_position(board.size(), lot, LotSlot::Seal)),
            ))
            .with_children(|marker| {
                marker.spawn((
                    Sprite::from_color(mark.plate, size - Vec2::splat(2.0 * RIM)),
                    Transform::from_xyz(0.0, 0.0, 0.01),
                ));
                match mark.figure {
                    SealFigure::Text(label) => {
                        marker.spawn((
                            Text2d::new(label),
                            TextFont::from_font_size(FONT),
                            TextColor(Color::WHITE),
                            Text2dShadow {
                                offset: Vec2::new(1.5, -1.5),
                                color: Color::BLACK.with_alpha(0.6),
                            },
                            Transform::from_xyz(0.0, 0.0, 0.02),
                        ));
                    }
                    SealFigure::Lock => {
                        for part in LOCK_SHACKLE.into_iter().chain([LOCK_BODY]) {
                            marker.spawn((
                                Sprite::from_color(Color::WHITE, part.size()),
                                Transform::from_translation(part.center().extend(0.02)),
                            ));
                        }
                    }
                }
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_seal_shows_its_effect_in_the_corner() {
        let balance = SealBalance::default();
        let figure = |seal, battles| seal_mark(seal, battles, &balance).figure;
        let text = |label: &str| SealFigure::Text(label.to_string());
        assert_eq!(figure(Seal::Golden, 0), text("+5"));
        assert_eq!(figure(Seal::Twin, 0), text("×2"));
        assert_eq!(figure(Seal::Leased, 0), text("-5"));
        assert_eq!(figure(Seal::Ephemeral, 1), text("2d"));
        assert_eq!(figure(Seal::Rooted, 0), SealFigure::Lock);
    }

    #[test]
    fn the_lock_fits_inside_the_plate() {
        let half = LotSlot::Seal.rect().half_size() - Vec2::splat(RIM);
        for part in LOCK_SHACKLE.into_iter().chain([LOCK_BODY]) {
            assert!(part.max.cmple(half).all() && part.min.cmpge(-half).all());
        }
    }
}
