use std::collections::BTreeMap;

use bevy::prelude::*;

use crate::board::{Board, Lot, STARTING_SIZE, expanded_size};
use crate::core::rng::GameRng;
use crate::core::text::percent;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Terrain {
    Grove,
    GoldVein,
    Pasture,
}

pub type Terrains = BTreeMap<Lot, Terrain>;

impl Terrain {
    pub const ALL: [Self; 3] = [Self::Grove, Self::GoldVein, Self::Pasture];

    pub fn name(self) -> &'static str {
        match self {
            Self::Grove => "Bosque",
            Self::GoldVein => "Veio de ouro",
            Self::Pasture => "Pasto",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TerrainBalance {
    pub grove_range: f32,
    pub vein_gold: f32,
    pub pasture_troops: u32,
}

impl Default for TerrainBalance {
    fn default() -> Self {
        Self {
            grove_range: 0.2,
            vein_gold: 0.5,
            pasture_troops: 1,
        }
    }
}

pub fn terrain_text(terrain: Terrain, balance: &TerrainBalance) -> String {
    match terrain {
        Terrain::Grove => format!(
            "Arqueiros e Torres com +{}% de alcance",
            percent(balance.grove_range)
        ),
        Terrain::GoldVein => format!(
            "Abates e Mercado pagam +{}% de ouro",
            percent(balance.vein_gold)
        ),
        Terrain::Pasture => format!("+{} tropa no Esquadrão", balance.pasture_troops),
    }
}

fn lots_added(from: UVec2, to: UVec2) -> Vec<Lot> {
    (0..to.y)
        .flat_map(|y| (0..to.x).map(move |x| Lot::new(x, y)))
        .filter(|lot| lot.x >= from.x || lot.y >= from.y)
        .collect()
}

fn draw_two<T: Copy>(options: &[T], rng: &mut GameRng) -> [T; 2] {
    let first = rng.below(options.len());
    let second = (first + 1 + rng.below(options.len() - 1)) % options.len();
    [options[first], options[second]]
}

pub fn roll_terrains(rng: &mut GameRng) -> Terrains {
    let mut terrains = Terrains::new();
    let mut size = STARTING_SIZE;
    while let Some(next) = expanded_size(size) {
        let lots = draw_two(&lots_added(size, next), rng);
        terrains.extend(lots.into_iter().zip(draw_two(&Terrain::ALL, rng)));
        size = next;
    }
    terrains
}

pub fn next_terrains(board: &Board) -> Vec<(Lot, Terrain)> {
    let Some(next) = expanded_size(board.size()) else {
        return Vec::new();
    };
    lots_added(board.size(), next)
        .into_iter()
        .filter_map(|lot| Some((lot, board.known_terrain(lot)?)))
        .collect()
}

pub fn terrain_troops(board: &Board, lot: Lot, balance: &TerrainBalance) -> u32 {
    match board.terrain(lot) {
        Some(Terrain::Pasture) => balance.pasture_troops,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::levels::MoveConstruction;
    use crate::board::squads::mustered_squad;
    use crate::board::{Construction, ConstructionKind, MAX_SIZE, squad_for};
    use crate::cards::CardId;
    use crate::cards::decrees::Decrees;
    use crate::cards::fusions::Fusion;
    use crate::cards::hand::{Hand, PlayCard};
    use crate::core::balance::Balance;
    use crate::core::sim::Sim;
    use crate::economy::Treasury;
    use crate::meta::loadout::RunLoadout;
    use crate::meta::relics::RelicId;
    use crate::rounds::restart::RestartRun;

    #[test]
    fn each_expansion_brings_two_different_terrains_on_its_own_lots() {
        for seed in 0..500 {
            let terrains = roll_terrains(&mut GameRng::seeded(seed));
            assert_eq!(terrains.len(), 8);
            let mut size = STARTING_SIZE;
            while let Some(next) = expanded_size(size) {
                let added: Vec<Terrain> = lots_added(size, next)
                    .into_iter()
                    .filter_map(|lot| terrains.get(&lot).copied())
                    .collect();
                assert_eq!(added.len(), 2, "seed {seed}, {next}");
                assert_ne!(added[0], added[1], "seed {seed}, {next}");
                size = next;
            }
            assert!(
                terrains
                    .keys()
                    .all(|lot| lot.x >= STARTING_SIZE.x || lot.y >= STARTING_SIZE.y)
            );
        }
    }

    #[test]
    fn the_same_seed_rolls_the_same_terrains_and_every_kind_shows_up() {
        let roll = |seed| roll_terrains(&mut GameRng::seeded(seed));
        assert_eq!(roll(7), roll(7));
        assert_ne!(roll(7), roll(8));
        for terrain in Terrain::ALL {
            assert!((0..20).any(|seed| roll(seed).values().any(|found| *found == terrain)));
        }
    }

    fn pasture_board(lot: Lot) -> Board {
        let mut board = Board::new(MAX_SIZE);
        board.set_terrains(Terrains::from([(lot, Terrain::Pasture)]));
        board
    }

    #[test]
    fn the_terrain_stays_on_its_lot_and_leaves_it_free() {
        let lot = Lot::new(3, 1);
        let mut board = pasture_board(lot);
        assert!(board.is_free(lot));
        assert_eq!(board.free_lots().count(), 25);
        board.place(lot, Construction::new(ConstructionKind::Archery));
        board.swap(lot, Lot::new(0, 0));
        assert_eq!(board.terrain(lot), Some(Terrain::Pasture));
        assert_eq!(board.terrain(Lot::new(0, 0)), None);
    }

    #[test]
    fn the_pasture_adds_a_troop_only_to_squads() {
        let balance = Balance::default().board;
        let lot = Lot::new(3, 1);
        for kind in ConstructionKind::ALL {
            let mut plain = Board::new(MAX_SIZE);
            plain.place(lot, Construction::new(kind));
            let mut grazing = pasture_board(lot);
            grazing.place(lot, Construction::new(kind));
            let size = |board: &Board| squad_for(board, lot, &balance).map(|squad| squad.size);
            assert_eq!(
                size(&grazing),
                size(&plain).map(|size| size + 1),
                "{kind:?}"
            );
        }
    }

    #[test]
    fn the_citadel_doubles_the_troop_of_the_pasture_too() {
        let lot = Lot::new(3, 1);
        let mut board = pasture_board(lot);
        board.place(lot, Construction::new(ConstructionKind::Barracks));
        board.place(Lot::new(3, 2), Construction::new(ConstructionKind::House));
        board.transform(Lot::new(3, 2), Fusion::Citadel);
        let balance = Balance::default();
        let squad = mustered_squad(
            &board,
            lot,
            &Decrees::default(),
            &RunLoadout::default(),
            0,
            &balance,
        );
        let single = balance.board.squad_sizes[0]
            + balance.board.house_bonus
            + balance.board.terrains.pasture_troops;
        assert_eq!(squad.map(|squad| squad.size), Some(2 * single));
    }

    fn planning_run() -> Sim {
        let mut sim = Sim::new_run();
        sim.step();
        sim.world_mut().resource_mut::<Treasury>().gold = 10_000;
        sim
    }

    #[test]
    fn the_first_expansion_reveals_the_two_terrains_known_beforehand() {
        let mut sim = planning_run();
        let promised = next_terrains(&sim.resource::<Board>());
        assert_eq!(promised.len(), 2);
        assert_ne!(promised[0].1, promised[1].1);
        assert!(
            promised
                .iter()
                .all(|(lot, _)| sim.resource::<Board>().terrain(*lot).is_none())
        );
        *sim.world_mut().resource_mut::<Hand>() = Hand::dealt(vec![CardId::Expand]);
        sim.world_mut().write_message(PlayCard {
            slot_in_hand: 0,
            lot: None,
        });
        sim.step();
        sim.step();
        let board = sim.resource::<Board>();
        assert_eq!(board.size(), UVec2::new(4, 3));
        let revealed: Vec<(Lot, Terrain)> = board.terrains().collect();
        assert_eq!(revealed, promised);
        assert_eq!(next_terrains(&board).len(), 2);
    }

    #[test]
    fn moving_a_building_off_a_pasture_leaves_the_terrain_behind() {
        let mut sim = planning_run();
        let pasture = Lot::new(3, 0);
        let center = sim.resource::<Board>().center();
        {
            let mut board = sim.world_mut().resource_mut::<Board>();
            board.set_terrains(Terrains::from([(pasture, Terrain::Pasture)]));
            board.expand();
        }
        let base = sim.resource::<Balance>().board.squad_sizes[0];
        let size = |sim: &Sim, lot| {
            squad_for(
                &sim.resource::<Board>(),
                lot,
                &sim.resource::<Balance>().board,
            )
            .map(|squad| squad.size)
        };
        let shift = |sim: &mut Sim, from, to| {
            sim.world_mut().write_message(MoveConstruction { from, to });
            sim.step();
            sim.step();
        };
        shift(&mut sim, center, pasture);
        assert_eq!(size(&sim, pasture), Some(base + 1));
        shift(&mut sim, pasture, center);
        assert_eq!(size(&sim, center), Some(base));
        assert_eq!(
            sim.resource::<Board>().terrain(pasture),
            Some(Terrain::Pasture)
        );
    }

    #[test]
    fn the_relic_that_expands_the_start_already_shows_its_terrains() {
        let mut sim = Sim::at_council();
        sim.world_mut().resource_mut::<RunLoadout>().relics = vec![RelicId::FertileLands];
        sim.world_mut()
            .run_schedule(crate::rounds::restart::RunSetup);
        let board = sim.resource::<Board>();
        assert_ne!(board.size(), STARTING_SIZE);
        assert_eq!(board.terrains().count(), 2);
    }

    #[test]
    fn a_new_run_rolls_other_terrains() {
        let mut sim = planning_run();
        let known = |sim: &Sim| next_terrains(&sim.resource::<Board>());
        let mut seen = vec![known(&sim)];
        for _ in 0..3 {
            sim.world_mut().write_message(RestartRun);
            sim.step();
            sim.step();
            sim.begin_run();
            seen.push(known(&sim));
        }
        assert!(seen.iter().any(|terrains| *terrains != seen[0]));
    }
}
