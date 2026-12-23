use bevy::prelude::*;

use crate::board::seniority::leading_lot;
use crate::board::{Board, BoardBuilding, ConstructionKind, Lot};
use crate::rounds::embargo::{Embargo, EmbargoBalance, TodaysEmbargo};

#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Stance {
    #[default]
    Full,
    Halved,
    Silent,
}

impl Stance {
    pub fn is_silent(self) -> bool {
        self == Self::Silent
    }

    pub fn strength(self, balance: &EmbargoBalance) -> f32 {
        match self {
            Self::Full => 1.0,
            Self::Halved => balance.duplicate_strength,
            Self::Silent => 0.0,
        }
    }
}

pub fn fights(kind: ConstructionKind) -> bool {
    kind == ConstructionKind::Tower || kind.troop().is_some()
}

pub fn in_the_east(board: &Board, lot: Lot) -> bool {
    lot.x + 1 == board.size().x
}

pub fn stance(board: &Board, lot: Lot, embargo: Option<Embargo>) -> Stance {
    let Some(kind) = board
        .construction(lot)
        .map(|construction| construction.kind)
    else {
        return Stance::Full;
    };
    match embargo {
        Some(Embargo::ClosedFlank) if fights(kind) && in_the_east(board, lot) => Stance::Silent,
        Some(Embargo::MuteTowers) if kind == ConstructionKind::Tower => Stance::Silent,
        Some(Embargo::OneOfEach) if fights(kind) && leading_lot(board, kind) != Some(lot) => {
            Stance::Halved
        }
        _ => Stance::Full,
    }
}

pub fn has_duplicates(board: &Board) -> bool {
    ConstructionKind::ALL
        .into_iter()
        .any(|kind| fights(kind) && board.count(kind) > 1)
}

pub fn flank_fights(board: &Board) -> bool {
    board
        .constructions()
        .any(|(lot, construction)| fights(construction.kind) && in_the_east(board, lot))
}

pub fn stance_note(board: &Board, lot: Lot, embargo: Option<Embargo>) -> Option<String> {
    let kind = board.construction(lot)?.kind;
    let name = embargo?.name();
    match (stance(board, lot, embargo), kind) {
        (Stance::Full, _) => None,
        (Stance::Halved, ConstructionKind::Tower) => Some(format!("Metade do dano hoje: {name}")),
        (Stance::Halved, ConstructionKind::Monastery) => {
            Some(format!("Metade da vida hoje: {name}"))
        }
        (Stance::Halved, _) => Some(format!("Metade da vida e do dano hoje: {name}")),
        (Stance::Silent, ConstructionKind::Tower) => Some(format!("Não atira hoje: {name}")),
        (Stance::Silent, _) => Some(format!("Não luta hoje: {name}")),
    }
}

pub fn take_stances(
    board: Res<Board>,
    embargo: TodaysEmbargo,
    mut buildings: Query<(&BoardBuilding, &mut Stance)>,
) {
    let embargo = embargo.get();
    for (building, mut current) in &mut buildings {
        current.set_if_neq(stance(&board, building.lot, embargo));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::influence::{UpgradeBoost, UpgradeKind};
    use crate::board::squads::{FieldedSquad, SquadMember, fielded_squads};
    use crate::board::{Construction, STARTING_SIZE};
    use crate::buildings::tower::TowerGun;
    use crate::cards::decrees::Decrees;
    use crate::core::balance::Balance;
    use crate::core::sim::Sim;
    use crate::meta::loadout::RunLoadout;
    use crate::rounds::embargo_drill::{
        impose, next_planning, planning_on, start_battle, win_battle,
    };
    use crate::units::combat::Health;
    use crate::units::troops::Projectile;

    const EAST: Lot = Lot::new(2, 0);
    const WEST: Lot = Lot::new(0, 0);

    fn board_with(contents: &[(Lot, ConstructionKind)]) -> Board {
        let mut board = Board::new(STARTING_SIZE);
        for (lot, kind) in contents {
            board.place(*lot, Construction::new(*kind));
        }
        board
    }

    #[test]
    fn a_closed_flank_silences_only_the_fighters_of_the_east_column() {
        let board = board_with(&[
            (EAST, ConstructionKind::Monastery),
            (Lot::new(2, 1), ConstructionKind::Tower),
            (Lot::new(2, 2), ConstructionKind::Market),
            (WEST, ConstructionKind::Barracks),
        ]);
        let closed = Some(Embargo::ClosedFlank);
        let stances = |lot| stance(&board, lot, closed);
        assert_eq!(stances(EAST), Stance::Silent);
        assert_eq!(stances(Lot::new(2, 1)), Stance::Silent);
        assert_eq!(stances(Lot::new(2, 2)), Stance::Full);
        assert_eq!(stances(WEST), Stance::Full);
        assert_eq!(stance(&board, EAST, None), Stance::Full);
    }

    #[test]
    fn the_flank_is_the_east_column_of_the_board_as_it_stands() {
        let mut board = board_with(&[(EAST, ConstructionKind::Barracks)]);
        board.expand();
        assert_eq!(
            stance(&board, EAST, Some(Embargo::ClosedFlank)),
            Stance::Full
        );
    }

    #[test]
    fn mute_towers_silence_the_towers_anywhere() {
        let board = board_with(&[
            (WEST, ConstructionKind::Tower),
            (EAST, ConstructionKind::Archery),
        ]);
        let mute = Some(Embargo::MuteTowers);
        assert_eq!(stance(&board, WEST, mute), Stance::Silent);
        assert_eq!(stance(&board, EAST, mute), Stance::Full);
    }

    #[test]
    fn the_sheet_says_why_a_construction_does_not_fight() {
        let board = board_with(&[
            (EAST, ConstructionKind::Barracks),
            (WEST, ConstructionKind::Tower),
        ]);
        let note = |lot, embargo| stance_note(&board, lot, Some(embargo));
        assert_eq!(
            note(EAST, Embargo::ClosedFlank).as_deref(),
            Some("Não luta hoje: Flanco fechado")
        );
        assert_eq!(
            note(WEST, Embargo::MuteTowers).as_deref(),
            Some("Não atira hoje: Torres mudas")
        );
        assert_eq!(note(WEST, Embargo::ClosedFlank), None);
        assert_eq!(stance_note(&board, EAST, None), None);
    }

    fn fielded_lots(sim: &mut Sim) -> Vec<Lot> {
        let mut lots: Vec<Lot> = sim
            .world_mut()
            .query::<&SquadMember>()
            .iter(sim.world())
            .map(|member| member.lot)
            .collect();
        lots.sort();
        lots.dedup();
        lots
    }

    fn silent_lots(sim: &mut Sim) -> Vec<Lot> {
        sim.step();
        let mut lots: Vec<Lot> = sim
            .world_mut()
            .query::<(&BoardBuilding, &Stance)>()
            .iter(sim.world())
            .filter(|(_, stance)| stance.is_silent())
            .map(|(building, _)| building.lot)
            .collect();
        lots.sort();
        lots
    }

    fn tower_shots(sim: &mut Sim) -> usize {
        let towers: Vec<Entity> = sim
            .world_mut()
            .query_filtered::<Entity, With<TowerGun>>()
            .iter(sim.world())
            .collect();
        let mut shots = 0;
        sim.run_until(20.0, |sim| {
            shots += sim
                .world_mut()
                .query::<&Projectile>()
                .iter(sim.world())
                .filter(|projectile| towers.contains(&projectile.shooter))
                .count();
            shots > 0
        });
        shots
    }

    fn far_reaching(sim: &mut Sim) {
        let mut balance = sim
            .world_mut()
            .resource_mut::<crate::core::balance::Balance>();
        balance.tower_attack.range = 1e5;
    }

    #[test]
    fn a_closed_flank_lasts_one_day_and_moving_out_of_it_in_time_works() {
        let mut sim = planning_on(3);
        let monks = Lot::new(2, 1);
        *sim.world_mut().resource_mut::<Board>() = board_with(&[
            (WEST, ConstructionKind::Barracks),
            (EAST, ConstructionKind::Barracks),
            (monks, ConstructionKind::Monastery),
        ]);
        impose(&mut sim, Embargo::ClosedFlank);
        assert_eq!(silent_lots(&mut sim), [EAST, monks]);
        let refuge = Lot::new(1, 0);
        sim.world_mut().resource_mut::<Board>().swap(EAST, refuge);
        assert_eq!(silent_lots(&mut sim), [monks]);
        start_battle(&mut sim);
        assert_eq!(fielded_lots(&mut sim), [WEST, refuge]);
        win_battle(&mut sim);
        next_planning(&mut sim);
        assert!(silent_lots(&mut sim).is_empty());
        start_battle(&mut sim);
        assert_eq!(fielded_lots(&mut sim), [WEST, refuge, monks]);
    }

    #[test]
    fn mute_towers_do_not_shoot_that_day_and_shoot_the_next() {
        let mut sim = planning_on(3);
        far_reaching(&mut sim);
        *sim.world_mut().resource_mut::<Board>() = board_with(&[
            (WEST, ConstructionKind::Tower),
            (EAST, ConstructionKind::Barracks),
        ]);
        impose(&mut sim, Embargo::MuteTowers);
        assert_eq!(silent_lots(&mut sim), [WEST]);
        sim.hold_the_line();
        start_battle(&mut sim);
        assert_eq!(tower_shots(&mut sim), 0);
        win_battle(&mut sim);
        next_planning(&mut sim);
        assert!(silent_lots(&mut sim).is_empty());
        start_battle(&mut sim);
        assert!(tower_shots(&mut sim) > 0);
    }

    #[test]
    fn one_of_each_halves_everyone_but_the_leader_of_each_kind() {
        let mut board = board_with(&[
            (EAST, ConstructionKind::Barracks),
            (WEST, ConstructionKind::Barracks),
            (Lot::new(1, 1), ConstructionKind::Tower),
        ]);
        let one = Some(Embargo::OneOfEach);
        assert_eq!(stance(&board, EAST, one), Stance::Full);
        assert_eq!(stance(&board, WEST, one), Stance::Halved);
        assert_eq!(stance(&board, Lot::new(1, 1), one), Stance::Full);
        let raised = Construction::at_level(ConstructionKind::Barracks, 2);
        board.place(WEST, raised);
        assert_eq!(stance(&board, WEST, one), Stance::Full);
        assert_eq!(stance(&board, EAST, one), Stance::Halved);
    }

    fn crowded(contents: &[(Lot, ConstructionKind)], embargo: Embargo) -> Vec<FieldedSquad> {
        let mut balance = Balance::default();
        balance.limits.max_allied_troops = 4;
        fielded_squads(
            &board_with(contents),
            &Decrees::default(),
            &RunLoadout::default(),
            0,
            &balance,
            Some(embargo),
        )
    }

    #[test]
    fn a_silent_building_takes_no_place_under_the_cap() {
        let barracks = [
            (EAST, ConstructionKind::Barracks),
            (WEST, ConstructionKind::Barracks),
        ];
        let open = crowded(&barracks, Embargo::Silence);
        assert_eq!(open.len(), 2);
        assert!(open.iter().all(|fielded| fielded.squad.size == 2));
        let closed = crowded(&barracks, Embargo::ClosedFlank);
        assert_eq!(closed.len(), 1);
        assert_eq!(
            (closed[0].lot, closed[0].squad.size),
            (WEST, open[0].requested.min(4))
        );
    }

    #[test]
    fn the_half_of_one_of_each_multiplies_the_extra_force() {
        let barracks = [
            (EAST, ConstructionKind::Barracks),
            (WEST, ConstructionKind::Barracks),
        ];
        let halved = crowded(&barracks, Embargo::OneOfEach);
        let full = crowded(&barracks, Embargo::Silence);
        for (half, whole) in halved.iter().zip(&full) {
            let expected = if half.lot == EAST { 1.0 } else { 0.5 };
            assert_eq!(half.strength, whole.strength);
            assert!(half.strength > 1.0);
            let factor = |fielded: &FieldedSquad| fielded.squad.boost.multipliers.damage;
            assert_eq!(factor(half), factor(whole) * expected);
        }
    }

    fn squad_strength(sim: &mut Sim, lot: Lot) -> (f32, f32, usize) {
        let troops: Vec<(f32, f32)> = sim
            .world_mut()
            .query::<(&SquadMember, &Health, &UpgradeBoost)>()
            .iter(sim.world())
            .filter(|(member, ..)| member.lot == lot)
            .map(|(_, health, boost)| (health.max, boost.multipliers.damage))
            .collect();
        (troops[0].0, troops[0].1, troops.len())
    }

    fn first_shots(sim: &mut Sim) -> Vec<(Lot, f32)> {
        let mut shots: Vec<(Lot, f32)> = Vec::new();
        sim.run_until(20.0, |sim| {
            let flying: Vec<(Entity, f32)> = sim
                .world_mut()
                .query::<&Projectile>()
                .iter(sim.world())
                .map(|arrow| (arrow.shooter, arrow.damage))
                .collect();
            for (shooter, damage) in flying {
                if let Some(building) = sim.world().get::<BoardBuilding>(shooter)
                    && shots.iter().all(|(lot, _)| *lot != building.lot)
                {
                    shots.push((building.lot, damage));
                }
            }
            shots.len() == 2
        });
        shots.sort_by_key(|(lot, _)| *lot);
        shots
    }

    #[test]
    fn one_of_each_lasts_one_day_for_squads_and_towers() {
        const NEWER_TOWER: Lot = Lot::new(1, 2);
        const OLDER_TOWER: Lot = Lot::new(0, 2);
        let day = |embargo: Option<Embargo>| {
            let mut sim = planning_on(3);
            far_reaching(&mut sim);
            let mut board = board_with(&[
                (EAST, ConstructionKind::Barracks),
                (OLDER_TOWER, ConstructionKind::Tower),
                (NEWER_TOWER, ConstructionKind::Tower),
            ]);
            board.place(WEST, Construction::at_level(ConstructionKind::Barracks, 2));
            *sim.world_mut().resource_mut::<Board>() = board;
            if let Some(embargo) = embargo {
                impose(&mut sim, embargo);
            }
            sim
        };
        let mut free = day(None);
        start_battle(&mut free);
        let mut cut = day(Some(Embargo::OneOfEach));
        start_battle(&mut cut);
        assert_eq!(
            squad_strength(&mut cut, WEST),
            squad_strength(&mut free, WEST)
        );
        let (health, damage, size) = squad_strength(&mut free, EAST);
        let halved = (health * 0.5, damage * 0.5, size);
        assert_eq!(squad_strength(&mut cut, EAST), halved);
        let shots = first_shots(&mut cut);
        assert_eq!(shots[0].0, OLDER_TOWER);
        assert_eq!(shots[1], (NEWER_TOWER, shots[0].1 * 0.5));

        win_battle(&mut cut);
        next_planning(&mut cut);
        start_battle(&mut cut);
        assert_eq!(squad_strength(&mut cut, EAST), (health, damage, size));
        let shots = first_shots(&mut cut);
        assert_eq!(shots[0].1, shots[1].1);
    }

    #[test]
    fn who_comes_back_to_life_comes_back_with_the_same_half() {
        let mut sim = planning_on(3);
        let mut board = board_with(&[
            (WEST, ConstructionKind::Barracks),
            (EAST, ConstructionKind::Barracks),
        ]);
        board.place_upgrade(Lot::new(2, 1), UpgradeKind::Graveyard);
        *sim.world_mut().resource_mut::<Board>() = board;
        impose(&mut sim, Embargo::OneOfEach);
        start_battle(&mut sim);
        let (whole, ..) = squad_strength(&mut sim, WEST);
        let fallen = sim
            .world_mut()
            .query::<(Entity, &SquadMember)>()
            .iter(sim.world())
            .find(|(_, member)| member.lot == EAST)
            .map(|(entity, _)| entity)
            .unwrap();
        sim.edit::<Health>(fallen, |health| health.current = 0.0);
        sim.step();
        assert!(sim.is_alive(fallen));
        assert_eq!(sim.get::<Health>(fallen).max, whole * 0.5);
        assert_eq!(sim.get::<UpgradeBoost>(fallen).multipliers.damage, 0.5);
    }
}
