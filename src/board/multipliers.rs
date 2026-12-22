use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::board::influence::{
    Multipliers, UpgradeBalance, UpgradeBoost, UpgradeKind, placed_upgrades_affecting, source_name,
    times_counted,
};
use crate::board::refinements::amplified_construction_boost;
use crate::board::{Board, ConstructionKind, Lot, PlacedUpgrade};
use crate::buildings::works::{Work, WorkBalance, Works};
use crate::cards::decrees::{Decree, Decrees, great_work_factor};
use crate::cards::faction_decrees::{clearing_boost, militia_multipliers};
use crate::core::balance::Balance;
use crate::rounds::audience::visitors::Pact;
use crate::rounds::run_effects::{RunEffect, RunEffects};

#[derive(Clone, Copy, Debug)]
pub struct RunSources<'a> {
    pub decrees: &'a Decrees,
    pub works: &'a Works,
    pub effects: &'a RunEffects,
}

#[cfg(test)]
static NO_WORKS: Works = Works::new();

#[cfg(test)]
static NO_EFFECTS: RunEffects = RunEffects::new();

#[cfg(test)]
impl<'a> From<&'a Decrees> for RunSources<'a> {
    fn from(decrees: &'a Decrees) -> Self {
        Self {
            decrees,
            works: &NO_WORKS,
            effects: &NO_EFFECTS,
        }
    }
}

#[derive(SystemParam)]
pub struct RunState<'w> {
    decrees: Res<'w, Decrees>,
    works: Res<'w, Works>,
    effects: Res<'w, RunEffects>,
}

impl RunState<'_> {
    pub fn sources(&self) -> RunSources<'_> {
        RunSources {
            decrees: &self.decrees,
            works: &self.works,
            effects: &self.effects,
        }
    }

    pub fn changed(&self) -> bool {
        self.decrees.is_changed() || self.works.is_changed() || self.effects.is_changed()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MultiplierSource {
    pub name: &'static str,
    pub lot: Option<Lot>,
    pub count: u32,
    pub gives: Multipliers,
}

impl MultiplierSource {
    fn total(self) -> Multipliers {
        let times = self.count as i32;
        Multipliers {
            damage: self.gives.damage.powi(times),
            health: self.gives.health.powi(times),
        }
    }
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

fn work_multipliers(work: Work, kind: ConstructionKind, balance: &WorkBalance) -> Multipliers {
    match work {
        Work::Battlements if kind.troop().is_some() => Multipliers {
            health: balance.battlements_health,
            ..Multipliers::default()
        },
        Work::Armory => Multipliers {
            damage: balance.armory_damage,
            ..Multipliers::default()
        },
        _ => Multipliers::default(),
    }
}

fn temper_source(run: RunSources, kind: ConstructionKind, balance: &Balance) -> MultiplierSource {
    let gives = match kind.troop() {
        Some(_) => Multipliers {
            damage: balance.effects.temper_damage,
            health: balance.effects.temper_health,
        },
        None => Multipliers::default(),
    };
    MultiplierSource {
        name: Pact::HotTemper.name(),
        lot: None,
        count: run.effects.count(RunEffect::HotTemper),
        gives,
    }
}

pub fn multiplier_sources(
    board: &Board,
    lot: Lot,
    run: RunSources,
    balance: &Balance,
) -> Vec<MultiplierSource> {
    let Some(construction) = board
        .construction(lot)
        .filter(|construction| construction.kind.fights())
    else {
        return Vec::new();
    };
    let militia = MultiplierSource {
        name: Decree::Militia.name(),
        lot: None,
        count: 1,
        gives: militia_multipliers(board, lot, run.decrees, &balance.cards.faction_decrees),
    };
    let works = Work::ALL.into_iter().map(|work| MultiplierSource {
        name: work.name(),
        lot: None,
        count: run.works.count(work),
        gives: work_multipliers(work, construction.kind, &balance.works),
    });
    placed_upgrades_affecting(board, lot)
        .into_iter()
        .map(|(origin, placed)| MultiplierSource {
            name: source_name(board, origin, placed.kind),
            lot: Some(origin),
            count: times_counted(board, origin, &balance.board.plans),
            gives: upgrade_multipliers(placed, &balance.board.upgrades),
        })
        .chain(works)
        .chain([militia, temper_source(run, construction.kind, balance)])
        .filter(|source| source.count > 0 && source.gives != Multipliers::default())
        .collect()
}

pub fn fielded_boost(board: &Board, lot: Lot, run: RunSources, balance: &Balance) -> UpgradeBoost {
    let works = great_work_factor(run.decrees, &balance.decrees);
    UpgradeBoost {
        multipliers: multiplier_sources(board, lot, run, balance)
            .into_iter()
            .fold(Multipliers::default(), |total, source| {
                total.times(source.total())
            }),
        ..amplified_construction_boost(board, lot, &balance.board, works).plus(clearing_boost(
            board,
            lot,
            run.decrees,
            &balance.cards.faction_decrees,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::Construction;
    use crate::board::influence::boosted_health;

    fn armed(kind: ConstructionKind) -> Board {
        let mut board = Board::new(UVec2::new(3, 3));
        board.place(Lot::new(1, 1), Construction::new(kind));
        board.place_upgrade(Lot::new(0, 1), UpgradeKind::Arsenal);
        board.place_upgrade(Lot::new(1, 0), UpgradeKind::Forge);
        board
    }

    fn sources(kind: ConstructionKind) -> Vec<MultiplierSource> {
        multiplier_sources(
            &armed(kind),
            Lot::new(1, 1),
            (&Decrees::default()).into(),
            &Balance::default(),
        )
    }

    #[test]
    fn only_multiplying_upgrades_are_sources_and_they_name_their_lot() {
        let arsenal = MultiplierSource {
            name: "Arsenal",
            lot: Some(Lot::new(0, 1)),
            count: 1,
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
        let boost =
            |decrees: &Decrees| fielded_boost(&board, Lot::new(1, 1), decrees.into(), &balance);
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

    #[test]
    fn the_hot_temper_multiplies_troops_and_never_the_towers() {
        use crate::rounds::run_effects::Term;
        let decrees = Decrees::default();
        let mut effects = RunEffects::default();
        effects.grant(RunEffect::HotTemper, Term::Forever);
        let run = RunSources {
            effects: &effects,
            ..(&decrees).into()
        };
        let temper = |kind| {
            multiplier_sources(&armed(kind), Lot::new(1, 1), run, &Balance::default())
                .into_iter()
                .find(|source| source.name == Pact::HotTemper.name())
                .map(|source| source.gives)
        };
        let gives = Multipliers {
            damage: 1.1,
            health: 0.9,
        };
        assert_eq!(temper(ConstructionKind::Barracks), Some(gives));
        assert_eq!(temper(ConstructionKind::Tower), None);
        assert_eq!(temper(ConstructionKind::Market), None);
    }

    #[test]
    fn every_purchase_of_a_work_is_a_source_and_battlements_skip_the_towers() {
        let works = Works::owning(&[(Work::Battlements, 2), (Work::Armory, 1), (Work::Walls, 3)]);
        let decrees = Decrees::default();
        let run = RunSources {
            works: &works,
            ..(&decrees).into()
        };
        let names = |kind| -> Vec<(&'static str, u32)> {
            multiplier_sources(&armed(kind), Lot::new(1, 1), run, &Balance::default())
                .into_iter()
                .map(|source| (source.name, source.count))
                .collect()
        };
        assert_eq!(
            names(ConstructionKind::Barracks),
            [("Arsenal", 1), ("Ameias", 2), ("Armaria", 1)]
        );
        assert_eq!(
            names(ConstructionKind::Tower),
            [("Arsenal", 1), ("Armaria", 1)]
        );
        assert!(names(ConstructionKind::Market).is_empty());
    }
}
