use bevy::prelude::*;

use crate::board::influence::{
    UpgradeBalance, UpgradeKind, placed_upgrades_affecting, times_counted,
};
use crate::board::plans::PlanBalance;
use crate::board::{Board, Lot};
use crate::cards::growth::held_the_wave;
use crate::rounds::{BattleEndStep, BattleEnded, RunPhase};

pub struct GranaryPlugin;

impl Plugin for GranaryPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnExit(RunPhase::Battle),
            store_waves.in_set(BattleEndStep::Harvest),
        );
    }
}

pub fn granary_troops(waves: u32, balance: &UpgradeBalance) -> u32 {
    waves
        .checked_div(balance.granary_waves_per_troop)
        .unwrap_or(0)
}

pub fn waves_to_next_troop(waves: u32, balance: &UpgradeBalance) -> u32 {
    let each = balance.granary_waves_per_troop;
    each - waves.checked_rem(each).unwrap_or(0)
}

pub fn stored_troops(
    board: &Board,
    lot: Lot,
    balance: &UpgradeBalance,
    plans: &PlanBalance,
) -> u32 {
    placed_upgrades_affecting(board, lot)
        .into_iter()
        .filter(|(_, placed)| placed.kind == UpgradeKind::Granary)
        .map(|(origin, placed)| {
            granary_troops(placed.growth, balance) * times_counted(board, origin, plans)
        })
        .sum()
}

fn store_waves(mut ended: MessageReader<BattleEnded>, mut board: ResMut<Board>) {
    let held = ended.read().filter(|ended| held_the_wave(**ended)).count();
    if held == 0 {
        return;
    }
    let granaries: Vec<Lot> = board
        .upgrades()
        .filter(|(_, kind)| *kind == UpgradeKind::Granary)
        .map(|(lot, _)| lot)
        .collect();
    for lot in granaries {
        board.feed_upgrade(lot, held as u32);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::levels::MoveConstruction;
    use crate::board::squads::mustered_squad;
    use crate::board::{Construction, ConstructionKind, squad_for};
    use crate::cards::decrees::Decrees;
    use crate::cards::faction::days::{day_after, end_battle, next_day};
    use crate::cards::fusions::Fusion;
    use crate::core::balance::Balance;
    use crate::core::sim::Sim;
    use crate::meta::loadout::RunLoadout;
    use crate::rounds::enemy_choice::FactionReward;

    const GRANARY: Lot = Lot::new(0, 0);
    const ABOVE: Lot = Lot::new(0, 1);

    fn farm(waves: u32) -> Board {
        let mut board = Board::new(UVec2::new(3, 3));
        board.place_upgrade(GRANARY, UpgradeKind::Granary);
        board.feed_upgrade(GRANARY, waves);
        board.place(ABOVE, Construction::new(ConstructionKind::Barracks));
        board
    }

    fn size(board: &Board, lot: Lot) -> u32 {
        squad_for(board, lot, &Balance::default().board).map_or(0, |squad| squad.size)
    }

    #[test]
    fn every_three_waves_store_a_troop() {
        let balance = UpgradeBalance::default();
        let stored = [0, 2, 3, 5, 6, 300].map(|waves| granary_troops(waves, &balance));
        assert_eq!(stored, [0, 0, 1, 1, 2, 100]);
        let missing = [0, 1, 2, 3].map(|waves| waves_to_next_troop(waves, &balance));
        assert_eq!(missing, [3, 2, 1, 3]);
    }

    #[test]
    fn only_the_troops_right_above_grow_and_the_top_row_reaches_nothing() {
        let empty = farm(0);
        let mut board = farm(6);
        assert_eq!(size(&board, ABOVE), size(&empty, ABOVE) + 2);
        board.place(
            Lot::new(1, 0),
            Construction::new(ConstructionKind::Barracks),
        );
        assert_eq!(size(&board, Lot::new(1, 0)), size(&empty, ABOVE));
        board.place(ABOVE, Construction::new(ConstructionKind::Tower));
        assert_eq!(size(&board, ABOVE), 0);
        let top = Lot::new(2, 2);
        board.place_upgrade(top, UpgradeKind::Granary);
        assert!(UpgradeKind::Granary.area(top, board.size()).is_empty());
        while board.size().y == 3 {
            assert!(board.expand());
        }
        assert_eq!(
            UpgradeKind::Granary.area(top, board.size()),
            [Lot::new(2, 3)]
        );
    }

    #[test]
    fn a_mirror_repeats_the_number_and_two_granaries_count_apart() {
        let mut board = farm(6);
        board.place_upgrade(Lot::new(1, 0), UpgradeKind::Mirror);
        board.place_upgrade(Lot::new(2, 0), UpgradeKind::Granary);
        board.feed_upgrade(Lot::new(2, 0), 3);
        let balance = UpgradeBalance::default();
        let stored = [0, 1, 2]
            .map(|x| stored_troops(&board, Lot::new(x, 1), &balance, &PlanBalance::default()));
        assert_eq!(stored, [2, 2, 1]);
    }

    #[test]
    fn a_courtyard_doubles_the_troops_given_and_not_the_waves_stored() {
        let middle = Lot::new(1, 1);
        let mut board = Board::new(UVec2::new(3, 3));
        board.place_upgrade(middle, UpgradeKind::Granary);
        board.feed_upgrade(middle, 6);
        let around = [
            (Lot::new(1, 2), ConstructionKind::Barracks),
            (Lot::new(0, 1), ConstructionKind::Archery),
            (Lot::new(1, 0), ConstructionKind::Lancery),
        ];
        for (lot, kind) in around {
            board.place(lot, Construction::new(kind));
        }
        let open = size(&board, Lot::new(1, 2));
        board.place(Lot::new(2, 1), Construction::new(ConstructionKind::Tower));
        assert_eq!(size(&board, Lot::new(1, 2)), open + 2);
        let waves = board.placed_upgrade(middle).map(|placed| placed.growth);
        assert_eq!(waves, Some(6));
    }

    #[test]
    fn the_citadel_doubles_the_stored_troops() {
        let mut board = farm(6);
        let house = Lot::new(1, 1);
        board.place(house, Construction::new(ConstructionKind::House));
        let balance = Balance::default();
        let mustered = |board: &Board| {
            mustered_squad(
                board,
                ABOVE,
                &Decrees::default(),
                &RunLoadout::default(),
                0,
                &balance,
            )
            .map(|squad| squad.size)
        };
        let plain = mustered(&board).expect("Esquadrão");
        assert!(board.transform(house, Fusion::Citadel));
        assert_eq!(size(&board, ABOVE), plain);
        assert_eq!(
            mustered(&board),
            Some(plain * balance.constructions.legendaries.citadel_squads)
        );
    }

    fn stored_waves(sim: &Sim, lot: Lot) -> u32 {
        sim.resource::<Board>()
            .placed_upgrade(lot)
            .expect("Celeiro")
            .growth
    }

    #[test]
    fn a_wave_held_inside_the_courtyard_is_stored_once() {
        let middle = Lot::new(1, 1);
        let above = Lot::new(1, 2);
        let fought = [ConstructionKind::Barracks, ConstructionKind::Tower].map(|fourth| {
            let mut board = Board::new(UVec2::new(3, 3));
            board.place_upgrade(middle, UpgradeKind::Granary);
            board.feed_upgrade(middle, 2);
            board.place(above, Construction::new(ConstructionKind::Barracks));
            board.place(Lot::new(0, 1), Construction::new(ConstructionKind::Archery));
            board.place(Lot::new(1, 0), Construction::new(ConstructionKind::Lancery));
            board.place(Lot::new(2, 1), Construction::new(fourth));
            let mut sim = Sim::new_run();
            sim.step();
            sim.close_the_court();
            *sim.world_mut().resource_mut::<Board>() = board;
            sim.step();
            let before = size(&sim.resource::<Board>(), above);
            end_battle(&mut sim);
            let grown = size(&sim.resource::<Board>(), above) - before;
            (stored_waves(&sim, middle), grown)
        });
        assert_eq!(fought, [(3, 1), (3, 2)]);
    }

    #[test]
    fn three_held_waves_give_a_troop_a_leak_gives_none_and_moving_keeps_them() {
        let mut sim = Sim::new_run();
        sim.step();
        sim.close_the_court();
        let to = Lot::new(2, 0);
        let mut board = farm(0);
        board.place(to, Construction::new(ConstructionKind::House));
        *sim.world_mut().resource_mut::<Board>() = board;
        sim.step();
        let base = size(&sim.resource::<Board>(), ABOVE);
        for wave in 1..=3 {
            end_battle(&mut sim);
            assert_eq!(stored_waves(&sim, GRANARY), wave);
            next_day(&mut sim, FactionReward::Nothing);
        }
        assert_eq!(size(&sim.resource::<Board>(), ABOVE), base + 1);
        day_after(&mut sim);
        assert_eq!(stored_waves(&sim, GRANARY), 3);
        sim.world_mut().write_message(MoveConstruction {
            from: to,
            to: GRANARY,
        });
        sim.step();
        assert_eq!(stored_waves(&sim, to), 3);
    }
}
