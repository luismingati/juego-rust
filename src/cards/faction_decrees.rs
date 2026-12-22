use crate::board::influence::{Multipliers, UpgradeBoost};
use crate::board::{Board, ConstructionKind, Lot, cross};
use crate::cards::decrees::{Decree, Decrees};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FactionDecreeBalance {
    pub militia_bonus_per_copy: f32,
    pub clearing_bonus_per_lot: f32,
}

impl Default for FactionDecreeBalance {
    fn default() -> Self {
        Self {
            militia_bonus_per_copy: 1.0,
            clearing_bonus_per_lot: 0.08,
        }
    }
}

pub const MILITIA_LEVEL: u8 = 1;

pub fn militia_factor(level: u8, copies: u32, balance: &FactionDecreeBalance) -> f32 {
    match level <= MILITIA_LEVEL {
        true => 1.0 + copies as f32 * balance.militia_bonus_per_copy,
        false => 1.0,
    }
}

pub fn has_militia(board: &Board) -> bool {
    board.constructions().any(|(_, construction)| {
        construction.kind.troop().is_some() && construction.level <= MILITIA_LEVEL
    })
}

pub fn militia_multipliers(
    board: &Board,
    lot: Lot,
    decrees: &Decrees,
    balance: &FactionDecreeBalance,
) -> Multipliers {
    let factor = board
        .construction(lot)
        .filter(|construction| construction.kind.troop().is_some())
        .map_or(1.0, |construction| {
            militia_factor(construction.level, decrees.count(Decree::Militia), balance)
        });
    Multipliers {
        damage: factor,
        health: factor,
    }
}

pub fn empty_lots_around(board: &Board, lot: Lot) -> Vec<Lot> {
    cross(board, lot)
        .filter(|neighbor| board.is_free(*neighbor))
        .collect()
}

pub fn clearing_bonus(empty_lots: usize, copies: u32, balance: &FactionDecreeBalance) -> f32 {
    empty_lots as f32 * copies as f32 * balance.clearing_bonus_per_lot
}

pub fn clearing_boost(
    board: &Board,
    lot: Lot,
    decrees: &Decrees,
    balance: &FactionDecreeBalance,
) -> UpgradeBoost {
    let Some(construction) = board
        .construction(lot)
        .filter(|construction| construction.kind.fights())
    else {
        return UpgradeBoost::default();
    };
    let empty = empty_lots_around(board, lot).len();
    let bonus = clearing_bonus(empty, decrees.count(Decree::Clearing), balance);
    UpgradeBoost {
        damage: bonus,
        health: match construction.kind {
            ConstructionKind::Tower => 0.0,
            _ => bonus,
        },
        ..UpgradeBoost::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::influence::UpgradeKind;
    use crate::board::multipliers::fielded_boost;
    use crate::board::sheet::building_sheet;
    use crate::board::squads::SquadMember;
    use crate::board::{BoardBuilding, Construction};
    use crate::core::balance::Balance;
    use crate::core::sim::Sim;
    use crate::meta::loadout::RunLoadout;
    use crate::rounds::StartBattle;
    use crate::units::combat::Health;
    use bevy::prelude::*;

    fn balance() -> FactionDecreeBalance {
        FactionDecreeBalance::default()
    }

    fn board_with(placed: &[((u32, u32), ConstructionKind, u8)]) -> Board {
        let mut board = Board::new(UVec2::splat(3));
        for ((x, y), kind, level) in placed {
            board.place(Lot::new(*x, *y), Construction::at_level(*kind, *level));
        }
        board
    }

    #[test]
    fn the_militia_doubles_only_the_first_level_and_copies_add_up() {
        let factor = |level, copies| militia_factor(level, copies, &balance());
        assert_eq!([factor(1, 0), factor(1, 1), factor(1, 2)], [1.0, 2.0, 3.0]);
        assert_eq!([factor(2, 1), factor(5, 3)], [1.0, 1.0]);
    }

    #[test]
    fn only_a_troop_construction_of_the_first_level_makes_a_militia() {
        use ConstructionKind::{Barracks, Monastery, Tower};
        let has = |kind, level| has_militia(&board_with(&[((1, 1), kind, level)]));
        assert!(has(Barracks, 1) && has(Monastery, 1));
        assert!(!has(Barracks, 2) && !has(Tower, 1));
    }

    #[test]
    fn the_clearing_counts_empty_lots_of_the_cross_but_not_the_border() {
        let mut board = board_with(&[((0, 0), ConstructionKind::Barracks, 1)]);
        let corner = Lot::new(0, 0);
        assert_eq!(empty_lots_around(&board, corner).len(), 2);
        assert_eq!(empty_lots_around(&board, Lot::new(1, 1)).len(), 4);
        board.place_upgrade(Lot::new(1, 0), UpgradeKind::Forge);
        assert_eq!(empty_lots_around(&board, corner), [Lot::new(0, 1)]);
        assert!((clearing_bonus(3, 2, &balance()) - 0.48).abs() < 1e-6);
        assert_eq!(clearing_bonus(3, 0, &balance()), 0.0);
    }

    fn boost(board: &Board, decrees: &[Decree]) -> UpgradeBoost {
        fielded_boost(
            board,
            Lot::new(1, 1),
            (&Decrees::with(decrees)).into(),
            &Balance::default(),
        )
    }

    #[test]
    fn the_great_work_leaves_the_clearing_alone() {
        let board = board_with(&[((1, 1), ConstructionKind::Barracks, 2)]);
        let plain = boost(&board, &[Decree::Clearing]);
        assert!((plain.damage - 0.32).abs() < 1e-6 && (plain.health - 0.32).abs() < 1e-6);
        assert_eq!(boost(&board, &[Decree::Clearing, Decree::GreatWork]), plain);
    }

    #[test]
    fn the_tower_takes_the_clearing_damage_and_never_the_militia() {
        let board = board_with(&[((1, 1), ConstructionKind::Tower, 1)]);
        let tower = boost(&board, &[Decree::Clearing, Decree::Militia]);
        assert!((tower.damage - 0.32).abs() < 1e-6);
        assert_eq!(
            (tower.health, tower.multipliers),
            (0.0, Multipliers::default())
        );
    }

    #[test]
    fn the_sheet_names_both_each_in_its_layer() {
        let board = board_with(&[
            ((1, 1), ConstructionKind::Barracks, 1),
            ((0, 1), ConstructionKind::Tower, 1),
        ]);
        let decrees = Decrees::with(&[Decree::Militia, Decree::Clearing]);
        let sheet = building_sheet(
            &board,
            &decrees,
            Lot::new(1, 1),
            &Balance::default(),
            &RunLoadout::default(),
            0,
        )
        .unwrap();
        assert_eq!(
            sheet.effect_lines(),
            [
                "Dano +24% Clareira ×3",
                "Vida +24% Clareira ×3",
                "Multiplicador de dano ×2 Milícia",
                "Multiplicador de vida ×2 Milícia",
            ]
        );
    }

    fn fielded(board: Board, decrees: &[Decree]) -> (f32, UpgradeBoost) {
        let mut sim = Sim::new_run();
        sim.step();
        *sim.world_mut().resource_mut::<Board>() = board;
        sim.world_mut().insert_resource(Decrees::with(decrees));
        sim.step();
        sim.world_mut().write_message(StartBattle);
        sim.run_secs(0.1);
        let (_, health, boost) = sim
            .world_mut()
            .query::<(&SquadMember, &Health, &UpgradeBoost)>()
            .iter(sim.world())
            .find(|(member, ..)| member.lot == Lot::new(1, 1))
            .expect("tropa do Quartel");
        (health.max, *boost)
    }

    #[test]
    fn a_first_level_barracks_fights_twice_as_hard_until_it_grows() {
        let barracks = |level| board_with(&[((1, 1), ConstructionKind::Barracks, level)]);
        let (plain, _) = fielded(barracks(1), &[Decree::Clearing]);
        let (doubled, militia) = fielded(barracks(1), &[Decree::Clearing, Decree::Militia]);
        assert!((doubled - 2.0 * plain).abs() < 1e-3);
        assert_eq!(militia.multipliers.damage, 2.0);
        let (_, grown) = fielded(barracks(2), &[Decree::Clearing, Decree::Militia]);
        assert_eq!(grown.multipliers, Multipliers::default());
    }

    fn tower_damage(sim: &mut Sim) -> f32 {
        sim.world_mut()
            .query::<(&BoardBuilding, Option<&UpgradeBoost>)>()
            .iter(sim.world())
            .find(|(building, _)| building.lot == Lot::new(1, 1))
            .and_then(|(_, boost)| boost.map(|boost| boost.damage))
            .unwrap_or(0.0)
    }

    #[test]
    fn the_clearing_follows_every_change_of_the_board() {
        let mut sim = Sim::new_run();
        sim.step();
        *sim.world_mut().resource_mut::<Board>() = board_with(&[
            ((1, 1), ConstructionKind::Tower, 1),
            ((0, 1), ConstructionKind::Barracks, 1),
        ]);
        sim.world_mut()
            .insert_resource(Decrees::with(&[Decree::Clearing]));
        sim.run_secs(0.1);
        assert!((tower_damage(&mut sim) - 0.24).abs() < 1e-6);
        sim.world_mut()
            .resource_mut::<Board>()
            .swap(Lot::new(0, 1), Lot::new(0, 0));
        sim.run_secs(0.1);
        assert!((tower_damage(&mut sim) - 0.32).abs() < 1e-6);
    }
}
