use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::board::demolition::Demolitions;
use crate::board::influence::{
    Multipliers, UpgradeBalance, UpgradeBoost, UpgradeKind, placed_upgrades_affecting, source_name,
    times_counted,
};
use crate::board::refinements::amplified_construction_boost;
use crate::board::{Board, ConstructionKind, Lot, PlacedUpgrade};
use crate::buildings::works::{Work, WorkBalance, Works};
use crate::cards::decrees::{Decree, Decrees, great_work_factor};
use crate::cards::faction_decrees::{clearing_boost, militia_multipliers};
use crate::cards::fusions::Fusion;
use crate::core::balance::Balance;
use crate::rounds::audience::visitors::Pact;
use crate::rounds::run_effects::{RunEffect, RunEffects};

#[derive(Clone, Copy, Debug)]
pub struct RunSources<'a> {
    pub decrees: &'a Decrees,
    pub works: &'a Works,
    pub effects: &'a RunEffects,
    pub demolitions: u32,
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
            demolitions: 0,
        }
    }
}

#[derive(SystemParam)]
pub struct RunState<'w> {
    decrees: Res<'w, Decrees>,
    works: Res<'w, Works>,
    effects: Res<'w, RunEffects>,
    demolitions: Res<'w, Demolitions>,
}

impl RunState<'_> {
    pub fn sources(&self) -> RunSources<'_> {
        RunSources {
            decrees: &self.decrees,
            works: &self.works,
            effects: &self.effects,
            demolitions: self.demolitions.counted,
        }
    }

    pub fn changed(&self) -> bool {
        self.decrees.is_changed()
            || self.works.is_changed()
            || self.effects.is_changed()
            || self.demolitions.is_changed()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MultiplierSource {
    pub name: &'static str,
    pub lot: Option<Lot>,
    pub count: u32,
    pub gives: Multipliers,
    pub because: Option<Because>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Because {
    Demolitions(u32),
    EmptyLots,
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

pub fn ruin_forge_damage(demolitions: u32, balance: &UpgradeBalance) -> f32 {
    1.0 + demolitions as f32 * balance.ruin_forge_step
}

fn upgrade_multipliers(
    placed: PlacedUpgrade,
    demolitions: u32,
    balance: &UpgradeBalance,
) -> Multipliers {
    let damage = match (placed.kind, placed.legendary) {
        (UpgradeKind::Arsenal, _) => balance.arsenal_damage,
        (_, Some(Fusion::RuinForge)) => ruin_forge_damage(demolitions, balance),
        _ => return Multipliers::default(),
    };
    Multipliers {
        damage,
        ..Multipliers::default()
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
        because: None,
    }
}

pub fn empty_lots(board: &Board) -> u32 {
    board
        .lots()
        .filter(|lot| board.content(*lot).is_none())
        .count() as u32
}

fn wilds_source(board: &Board, lot: Lot, balance: &UpgradeBalance) -> MultiplierSource {
    MultiplierSource {
        name: Fusion::WildsTower.name(),
        lot: None,
        count: match board.legendary(lot) {
            Some(Fusion::WildsTower) => empty_lots(board),
            _ => 0,
        },
        gives: Multipliers {
            damage: balance.wilds_tower_damage,
            ..Multipliers::default()
        },
        because: Some(Because::EmptyLots),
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
        because: None,
        gives: militia_multipliers(board, lot, run.decrees, &balance.cards.faction_decrees),
    };
    let works = Work::ALL.into_iter().map(|work| MultiplierSource {
        name: work.name(),
        lot: None,
        count: run.works.count(work),
        gives: work_multipliers(work, construction.kind, &balance.works),
        because: None,
    });
    placed_upgrades_affecting(board, lot)
        .into_iter()
        .map(|(origin, placed)| MultiplierSource {
            name: source_name(board, origin, placed.kind),
            lot: Some(origin),
            count: times_counted(board, origin, &balance.board.plans),
            gives: upgrade_multipliers(placed, run.demolitions, &balance.board.upgrades),
            because: (placed.legendary == Some(Fusion::RuinForge))
                .then_some(Because::Demolitions(run.demolitions)),
        })
        .chain(works)
        .chain([
            wilds_source(board, lot, &balance.board.upgrades),
            militia,
            temper_source(run, construction.kind, balance),
        ])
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
    use crate::cards::seals::Seal;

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
            because: None,
        };
        for kind in [ConstructionKind::Barracks, ConstructionKind::Tower] {
            assert_eq!(sources(kind), vec![arsenal], "{kind:?}");
        }
        for kind in [ConstructionKind::Market, ConstructionKind::House] {
            assert!(sources(kind).is_empty(), "{kind:?}");
        }
    }

    #[test]
    fn the_wilds_tower_multiplies_for_every_empty_lot_of_the_whole_board() {
        let mut board = Board::new(UVec2::new(3, 3));
        let (tower, other) = (Lot::new(0, 0), Lot::new(2, 2));
        board.place(tower, Construction::new(ConstructionKind::Tower));
        board.place(other, Construction::new(ConstructionKind::Tower));
        board.transform(tower, Fusion::WildsTower);
        let none = Decrees::default();
        let balance = Balance::default();
        let damage = |board: &Board, lot| {
            fielded_boost(board, lot, (&none).into(), &balance)
                .multipliers
                .damage
        };
        let grown = |empty: i32| 1.15f32.powi(empty);
        assert!((damage(&board, tower) - grown(7)).abs() < 1e-4);
        assert_eq!(damage(&board, other), 1.0);
        board.place_upgrade(Lot::new(1, 1), UpgradeKind::Forge);
        assert!((damage(&board, tower) - grown(6)).abs() < 1e-4);
        board.expand();
        let empty = board.lots().count() as i32 - 3;
        assert!(empty > 6);
        assert!((damage(&board, tower) - grown(empty)).abs() < 1e-3);
    }

    fn ruined_forge(kind: ConstructionKind) -> Board {
        let mut board = Board::new(UVec2::new(3, 3));
        board.place(Lot::new(1, 1), Construction::new(kind));
        board.place_upgrade(Lot::new(1, 0), UpgradeKind::Forge);
        board.transform(Lot::new(1, 0), Fusion::RuinForge);
        board
    }

    fn ruined_boost(board: &Board, demolitions: u32, decrees: &Decrees) -> UpgradeBoost {
        let run = RunSources {
            demolitions,
            ..decrees.into()
        };
        fielded_boost(board, Lot::new(1, 1), run, &Balance::default())
    }

    #[test]
    fn the_ruin_forge_adds_ten_points_per_demolition_and_keeps_the_forge() {
        let none = Decrees::default();
        for kind in [ConstructionKind::Barracks, ConstructionKind::Tower] {
            let board = ruined_forge(kind);
            let multiplier =
                |demolitions| ruined_boost(&board, demolitions, &none).multipliers.damage;
            for (demolitions, expected) in [(0, 1.0), (1, 1.1), (10, 2.0), (100, 11.0)] {
                assert!(
                    (multiplier(demolitions) - expected).abs() < 1e-4,
                    "{kind:?}"
                );
            }
            assert_eq!(ruined_boost(&board, 10, &none).damage, 0.25);
        }
        let apart = {
            let mut board = Board::new(UVec2::new(3, 3));
            board.place(
                Lot::new(1, 1),
                Construction::new(ConstructionKind::Barracks),
            );
            board.place_upgrade(Lot::new(0, 0), UpgradeKind::Forge);
            board.transform(Lot::new(0, 0), Fusion::RuinForge);
            board
        };
        assert_eq!(ruined_boost(&apart, 10, &none), UpgradeBoost::default());
    }

    #[test]
    fn a_mirror_and_a_twin_repeat_the_ruin_forge_and_the_great_work_leaves_it_alone() {
        let mut board = ruined_forge(ConstructionKind::Barracks);
        let plain = ruined_boost(&board, 10, &Decrees::default());
        let worked = ruined_boost(&board, 10, &Decrees::with(&[Decree::GreatWork]));
        assert!(worked.damage > plain.damage);
        assert_eq!(worked.multipliers, plain.multipliers);
        board.grant_seal(Lot::new(1, 0), Some(Seal::Twin));
        let twin = ruined_boost(&board, 10, &Decrees::default());
        assert_eq!((twin.damage, twin.multipliers.damage), (0.5, 4.0));

        let mut board = Board::new(UVec2::new(3, 3));
        board.place(
            Lot::new(2, 1),
            Construction::new(ConstructionKind::Barracks),
        );
        board.place_upgrade(Lot::new(0, 1), UpgradeKind::Forge);
        board.transform(Lot::new(0, 1), Fusion::RuinForge);
        board.place_upgrade(Lot::new(1, 1), UpgradeKind::Mirror);
        let none = Decrees::default();
        let run = RunSources {
            demolitions: 10,
            ..(&none).into()
        };
        let mirrored = fielded_boost(&board, Lot::new(2, 1), run, &Balance::default());
        assert_eq!((mirrored.damage, mirrored.multipliers.damage), (0.25, 2.0));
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
