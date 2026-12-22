use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::board::influence::{
    Multipliers, UpgradeBalance, UpgradeBoost, UpgradeKind, placed_upgrades_affecting, source_name,
};
use crate::board::refinements::amplified_construction_boost;
use crate::board::{Board, Lot, PlacedUpgrade};
use crate::cards::decrees::{Decrees, great_work_factor};
use crate::core::balance::Balance;

#[derive(Clone, Copy, Debug)]
pub struct RunSources<'a> {
    pub decrees: &'a Decrees,
}

#[cfg(test)]
impl<'a> From<&'a Decrees> for RunSources<'a> {
    fn from(decrees: &'a Decrees) -> Self {
        Self { decrees }
    }
}

#[derive(SystemParam)]
pub struct RunState<'w> {
    decrees: Res<'w, Decrees>,
}

impl RunState<'_> {
    pub fn sources(&self) -> RunSources<'_> {
        RunSources {
            decrees: &self.decrees,
        }
    }

    pub fn changed(&self) -> bool {
        self.decrees.is_changed()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MultiplierSource {
    pub name: &'static str,
    pub lot: Option<Lot>,
    pub gives: Multipliers,
}

fn upgrade_multipliers(placed: PlacedUpgrade, balance: &UpgradeBalance) -> Multipliers {
    match placed.kind {
        UpgradeKind::Arsenal => Multipliers {
            damage: balance.arsenal_damage,
            ..Multipliers::default()
        },
        _ => Multipliers::default(),
    }
}

pub fn multiplier_sources(board: &Board, lot: Lot, balance: &Balance) -> Vec<MultiplierSource> {
    let fights = board
        .construction(lot)
        .is_some_and(|construction| construction.kind.fights());
    if !fights {
        return Vec::new();
    }
    placed_upgrades_affecting(board, lot)
        .into_iter()
        .map(|(origin, placed)| MultiplierSource {
            name: source_name(board, origin, placed.kind),
            lot: Some(origin),
            gives: upgrade_multipliers(placed, &balance.board.upgrades),
        })
        .filter(|source| source.gives != Multipliers::default())
        .collect()
}

pub fn fielded_boost(board: &Board, lot: Lot, run: RunSources, balance: &Balance) -> UpgradeBoost {
    let works = great_work_factor(run.decrees, &balance.decrees);
    UpgradeBoost {
        multipliers: multiplier_sources(board, lot, balance)
            .into_iter()
            .fold(Multipliers::default(), |total, source| {
                total.times(source.gives)
            }),
        ..amplified_construction_boost(board, lot, &balance.board, works)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::influence::boosted_health;
    use crate::board::{Construction, ConstructionKind};
    use crate::cards::decrees::Decree;

    fn armed(kind: ConstructionKind) -> Board {
        let mut board = Board::new(UVec2::new(3, 3));
        board.place(Lot::new(1, 1), Construction::new(kind));
        board.place_upgrade(Lot::new(0, 1), UpgradeKind::Arsenal);
        board.place_upgrade(Lot::new(1, 0), UpgradeKind::Forge);
        board
    }

    fn sources(kind: ConstructionKind) -> Vec<MultiplierSource> {
        multiplier_sources(&armed(kind), Lot::new(1, 1), &Balance::default())
    }

    #[test]
    fn only_multiplying_upgrades_are_sources_and_they_name_their_lot() {
        let arsenal = MultiplierSource {
            name: "Arsenal",
            lot: Some(Lot::new(0, 1)),
            gives: Multipliers {
                damage: 1.5,
                health: 1.0,
            },
        };
        for kind in [ConstructionKind::Barracks, ConstructionKind::Tower] {
            assert_eq!(sources(kind), vec![arsenal], "{kind:?}");
        }
        for kind in [ConstructionKind::Market, ConstructionKind::House] {
            assert!(sources(kind).is_empty(), "{kind:?}");
        }
    }

    #[test]
    fn the_great_work_never_amplifies_a_multiplier() {
        let board = armed(ConstructionKind::Barracks);
        let balance = Balance::default();
        let boost = |decrees: &Decrees| {
            fielded_boost(&board, Lot::new(1, 1), decrees.into(), &balance)
        };
        let plain = boost(&Decrees::default());
        let worked = boost(&Decrees::with(&[Decree::GreatWork]));
        assert!(worked.damage > plain.damage);
        assert_eq!(worked.multipliers, plain.multipliers);
    }

    #[test]
    fn health_multiplies_after_the_sum_and_stands_still_without_a_source() {
        let summed = UpgradeBoost {
            health: 0.5,
            ..default()
        };
        assert_eq!(boosted_health(100.0, &UpgradeBoost::default()), 100.0);
        assert_eq!(boosted_health(100.0, &summed), 150.0);
        let multiplied = UpgradeBoost {
            multipliers: Multipliers {
                health: 2.0,
                ..default()
            },
            ..summed
        };
        assert_eq!(boosted_health(100.0, &multiplied), 300.0);
        let twice = multiplied.multipliers.times(multiplied.multipliers);
        assert_eq!((twice.health, twice.damage), (4.0, 1.0));
    }
}
