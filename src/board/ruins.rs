use bevy::prelude::*;

use crate::board::refinements::entry_level;
use crate::board::slots::{LotSlot, slot_position};
use crate::board::{Board, Lot, MAX_CARD_LEVEL};
use crate::cards::decrees::{Decree, Decrees};
use crate::cards::seals::{Seal, extra_levels};

pub struct RuinsPlugin;

impl Plugin for RuinsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            draw_ruins.run_if(resource_changed::<Board>.or_else(resource_changed::<Decrees>)),
        );
    }
}

pub fn foundation_levels(board: &Board, lot: Lot, decrees: &Decrees) -> u8 {
    match board.is_ruined(lot) {
        true => decrees
            .count(Decree::Foundations)
            .min(MAX_CARD_LEVEL.into()) as u8,
        false => 0,
    }
}

pub fn lot_entry_extra(board: &Board, lot: Lot, seal: Option<Seal>, decrees: &Decrees) -> u8 {
    let foundations = match board.content(lot) {
        None => foundation_levels(board, lot, decrees),
        Some(_) => 0,
    };
    extra_levels(seal) + foundations
}

pub fn foundation_note(board: &Board, lot: Lot, decrees: &Decrees) -> Option<String> {
    let extra = foundation_levels(board, lot, decrees);
    (extra > 0).then(|| {
        let level = entry_level(0, extra);
        match board.content(lot) {
            None => format!("Construção jogada aqui entra no nível {level}"),
            Some(_) => format!("Alicerces: vazio, o Lote recebe construções no nível {level}"),
        }
    })
}

pub fn marked_ruins(board: &Board, decrees: &Decrees) -> Vec<Lot> {
    board
        .lots()
        .filter(|lot| foundation_levels(board, *lot, decrees) > 0)
        .collect()
}

#[derive(Component)]
struct RuinMark;

const PLATE_SIZE: Vec2 = Vec2::new(36.0, 28.0);
const PLATE_COLOR: Color = Color::srgba(0.16, 0.13, 0.11, 0.85);
const STONE_COLORS: [Color; 3] = [
    Color::srgb(0.78, 0.75, 0.7),
    Color::srgb(0.68, 0.65, 0.6),
    Color::srgb(0.86, 0.83, 0.77),
];
const STONES: [(Vec2, Vec2); 3] = [
    (Vec2::new(-6.0, -4.0), Vec2::new(11.0, 7.0)),
    (Vec2::new(6.0, -4.0), Vec2::new(11.0, 7.0)),
    (Vec2::new(0.0, 5.0), Vec2::new(11.0, 7.0)),
];

fn plate_shift() -> Vec3 {
    Vec3::new(
        0.0,
        (PLATE_SIZE.y - LotSlot::Marks.rect().height()) / 2.0,
        0.0,
    )
}

fn draw_ruins(
    mut commands: Commands,
    board: Res<Board>,
    decrees: Res<Decrees>,
    marks: Query<Entity, With<RuinMark>>,
) {
    for mark in &marks {
        commands.entity(mark).despawn();
    }
    for lot in marked_ruins(&board, &decrees) {
        commands
            .spawn((
                Name::new("RuinMark"),
                RuinMark,
                LotSlot::Marks,
                Sprite::from_color(PLATE_COLOR, PLATE_SIZE),
                Transform::from_translation(
                    slot_position(board.size(), lot, LotSlot::Marks) + plate_shift(),
                ),
            ))
            .with_children(|mark| {
                for ((center, size), color) in STONES.into_iter().zip(STONE_COLORS) {
                    mark.spawn((
                        Sprite::from_color(color, size),
                        Transform::from_translation(center.extend(0.01)),
                    ));
                }
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::demolition::Demolish;
    use crate::board::levels::{MoveConstruction, pending_specialization};
    use crate::board::refinements::pending_refinement;
    use crate::board::{Construction, ConstructionKind};
    use crate::cards::CardId;
    use crate::cards::hand::{Hand, PlayCard};
    use crate::cards::seals::Card;
    use crate::core::sim::Sim;
    use crate::economy::Treasury;

    const LOT: Lot = Lot::new(0, 0);
    const TOWER: Lot = Lot::new(2, 0);

    fn sim_with_ruins(decrees: Decrees) -> Sim {
        let mut board = Board::default();
        board.place(LOT, Construction::new(ConstructionKind::Tower));
        board.place(TOWER, Construction::new(ConstructionKind::Tower));
        board.count_battle();
        let mut sim = Sim::new_run();
        sim.step();
        sim.world_mut().insert_resource(board);
        sim.world_mut().insert_resource(decrees);
        sim.world_mut().insert_resource(Treasury { gold: 900 });
        send(&mut sim, Demolish { lot: LOT });
        sim
    }

    fn send(sim: &mut Sim, message: impl Message) {
        sim.world_mut().write_message(message);
        sim.step();
        sim.step();
    }

    fn play(sim: &mut Sim, card: impl Into<Card>, lot: Lot) {
        sim.world_mut()
            .insert_resource(Hand::dealt(vec![card.into()]));
        send(
            sim,
            PlayCard {
                slot_in_hand: 0,
                lot: Some(lot),
            },
        );
    }

    fn level(sim: &Sim, lot: Lot) -> u8 {
        sim.resource::<Board>().construction(lot).unwrap().level
    }

    fn foundations(copies: usize) -> Decrees {
        Decrees::with(&vec![Decree::Foundations; copies])
    }

    #[test]
    fn a_construction_on_a_ruined_lot_enters_one_level_above() {
        let mut sim = sim_with_ruins(foundations(1));
        play(&mut sim, CardId::Barracks, LOT);
        assert_eq!(level(&sim, LOT), 2);
        assert!(pending_refinement(&sim.resource::<Board>()).is_some());
        assert_eq!(sim.resource::<Board>().record(LOT).paid, 30);
    }

    #[test]
    fn two_copies_enter_at_the_third_level_with_its_choices() {
        let mut sim = sim_with_ruins(foundations(2));
        play(&mut sim, CardId::Barracks, LOT);
        assert_eq!(level(&sim, LOT), 3);
        assert!(pending_specialization(&sim.resource::<Board>()).is_some());
    }

    #[test]
    fn the_foundations_and_a_rooted_card_stop_at_the_third_level() {
        let rooted = Card::sealed(CardId::Barracks, Seal::Rooted);
        for copies in [1, 4] {
            let mut sim = sim_with_ruins(foundations(copies));
            play(&mut sim, rooted, LOT);
            assert_eq!(level(&sim, LOT), 3);
        }
    }

    #[test]
    fn the_mark_waits_for_a_decree_bought_later() {
        let mut sim = sim_with_ruins(Decrees::default());
        assert!(marked_ruins(&sim.resource::<Board>(), &Decrees::default()).is_empty());
        play(&mut sim, CardId::Foundations, LOT);
        let decrees = sim.resource::<Decrees>();
        assert_eq!(marked_ruins(&sim.resource::<Board>(), &decrees), [LOT]);
        play(&mut sim, CardId::Barracks, LOT);
        assert_eq!(level(&sim, LOT), 2);
    }

    #[test]
    fn the_mark_stays_in_the_lot_when_constructions_move_and_the_board_grows() {
        let mut sim = sim_with_ruins(foundations(1));
        send(
            &mut sim,
            MoveConstruction {
                from: TOWER,
                to: LOT,
            },
        );
        let mut board = sim.resource::<Board>();
        assert!(board.construction(LOT).is_some());
        assert!(board.is_ruined(LOT) && !board.is_ruined(TOWER));
        while board.expand() {
            assert_eq!(marked_ruins(&board, &foundations(1)), [LOT]);
        }
    }

    #[test]
    fn leveling_up_and_upgrades_ignore_the_mark() {
        let mut board = Board::default();
        board.ruin(LOT);
        let extra = |board: &Board| lot_entry_extra(board, LOT, None, &foundations(1));
        assert_eq!(extra(&board), 1);
        board.place(LOT, Construction::new(ConstructionKind::Tower));
        assert_eq!(extra(&board), 0);
    }

    #[test]
    fn demolishing_what_never_fought_leaves_no_mark() {
        let mut sim = sim_with_ruins(foundations(1));
        play(&mut sim, CardId::Tower, Lot::new(1, 1));
        send(
            &mut sim,
            Demolish {
                lot: Lot::new(1, 1),
            },
        );
        assert!(!sim.resource::<Board>().is_ruined(Lot::new(1, 1)));
    }

    #[test]
    fn the_note_tells_the_entry_level_of_a_marked_lot() {
        let mut board = Board::default();
        assert_eq!(foundation_note(&board, LOT, &foundations(1)), None);
        board.ruin(LOT);
        assert_eq!(
            foundation_note(&board, LOT, &foundations(1)).as_deref(),
            Some("Construção jogada aqui entra no nível 2")
        );
        assert_eq!(foundation_note(&board, LOT, &Decrees::default()), None);
    }

    #[test]
    fn the_stones_fit_inside_the_plate() {
        let half = PLATE_SIZE / 2.0;
        assert!(PLATE_SIZE.cmple(LotSlot::Marks.rect().size()).all());
        for (center, size) in STONES {
            assert!((center.abs() + size / 2.0).cmple(half).all());
        }
    }
}
