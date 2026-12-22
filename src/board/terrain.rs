use std::collections::BTreeMap;

use bevy::prelude::*;

use crate::board::influence::UpgradeBoost;
use crate::board::{
    Board, ConstructionKind, LOT_SIZE, Lot, STARTING_SIZE, expanded_size, lot_center,
};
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
    coming_terrains(board, 1)
}

pub fn coming_terrains(board: &Board, expansions: u32) -> Vec<(Lot, Terrain)> {
    let grown = match board.can_expand() {
        true => (0..expansions).fold(board.size(), |size, _| expanded_size(size).unwrap_or(size)),
        false => board.size(),
    };
    lots_added(board.size(), grown)
        .into_iter()
        .filter_map(|lot| Some((lot, board.known_terrain(lot)?)))
        .collect()
}

pub fn seen_terrain(board: &Board, lot: Lot) -> Option<Terrain> {
    board.terrain(lot).or_else(|| {
        let mut arriving = next_terrains(board).into_iter();
        arriving
            .find(|(other, _)| *other == lot)
            .map(|(_, terrain)| terrain)
    })
}

pub fn arriving_lot_at(board: &Board, world: Vec2) -> Option<Lot> {
    next_terrains(board)
        .into_iter()
        .map(|(lot, _)| lot)
        .find(|lot| {
            let center = lot_center(board.size(), *lot);
            Rect::from_center_size(center, Vec2::splat(LOT_SIZE)).contains(world)
        })
}

pub fn serves(terrain: Terrain, kind: ConstructionKind) -> bool {
    match terrain {
        Terrain::Grove => matches!(kind, ConstructionKind::Archery | ConstructionKind::Tower),
        Terrain::GoldVein => kind != ConstructionKind::House,
        Terrain::Pasture => kind.troop().is_some(),
    }
}

pub fn served_by(board: &Board, lot: Lot) -> Option<Terrain> {
    let kind = board.construction(lot)?.kind;
    board.terrain(lot).filter(|terrain| serves(*terrain, kind))
}

pub fn terrain_boost(board: &Board, lot: Lot, balance: &TerrainBalance) -> UpgradeBoost {
    let range = match served_by(board, lot) {
        Some(Terrain::Grove) => balance.grove_range,
        _ => 0.0,
    };
    UpgradeBoost {
        range,
        ..UpgradeBoost::default()
    }
}

pub fn vein_income(board: &Board, lot: Lot, income: u32, balance: &TerrainBalance) -> u32 {
    match served_by(board, lot) {
        Some(Terrain::GoldVein) => (income as f32 * (1.0 + balance.vein_gold)).round() as u32,
        _ => income,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VeinYield {
    pub gold: u32,
    pub dust: u32,
}

pub fn vein_yield(amount: u32, dust: u32, balance: &TerrainBalance) -> VeinYield {
    let hundredths = u64::from(amount) * u64::from(percent(balance.vein_gold)) + u64::from(dust);
    VeinYield {
        gold: u32::try_from(hundredths / 100).unwrap_or(u32::MAX),
        dust: (hundredths % 100) as u32,
    }
}

#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct VeinDust(BTreeMap<Lot, u32>);

impl VeinDust {
    pub fn mined(&mut self, board: &Board, lot: Lot, amount: u32, balance: &TerrainBalance) -> u32 {
        if served_by(board, lot) != Some(Terrain::GoldVein) {
            return 0;
        }
        let dust = self.0.entry(lot).or_default();
        let mined = vein_yield(amount, *dust, balance);
        *dust = mined.dust;
        mined.gold
    }
}

pub fn terrain_troops(board: &Board, lot: Lot, balance: &TerrainBalance) -> u32 {
    match served_by(board, lot) {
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
    use crate::meta::omens::Omen;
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
    fn a_small_realm_announces_no_terrain() {
        let mut sim = Sim::new_run_with(Omen::SmallRealm);
        sim.step();
        assert!(next_terrains(&sim.resource::<Board>()).is_empty());
        assert!(!next_terrains(&planning_run().resource::<Board>()).is_empty());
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

    #[test]
    fn the_vein_keeps_the_fraction_for_the_next_kills() {
        let balance = TerrainBalance::default();
        assert_eq!(vein_yield(1, 0, &balance), VeinYield { gold: 0, dust: 50 });
        assert_eq!(vein_yield(1, 50, &balance), VeinYield { gold: 1, dust: 0 });
        assert_eq!(vein_yield(7, 50, &balance), VeinYield { gold: 4, dust: 0 });
        let mut dust = 0;
        let paid: u32 = (0..9)
            .map(|_| {
                let mined = vein_yield(1, dust, &balance);
                dust = mined.dust;
                1 + mined.gold
            })
            .sum();
        assert_eq!((paid, dust), (13, 50));
    }

    fn at_the_edge(terrain: Terrain, kind: ConstructionKind) -> Board {
        let lot = Lot::new(3, 1);
        let mut board = Board::new(MAX_SIZE);
        board.set_terrains(Terrains::from([(lot, terrain)]));
        board.place(lot, Construction::new(kind));
        board
    }

    #[test]
    fn the_market_on_a_vein_rounds_half_up() {
        let balance = Balance::default().board;
        let market = at_the_edge(Terrain::GoldVein, ConstructionKind::Market);
        assert_eq!(crate::board::market_income(&market, &balance), 23);
        let moved = {
            let mut board = market.clone();
            board.swap(Lot::new(3, 1), Lot::new(0, 0));
            board
        };
        assert_eq!(crate::board::market_income(&moved, &balance), 15);
    }

    #[test]
    fn the_grove_only_stretches_archers_and_towers() {
        let balance = TerrainBalance::default();
        for kind in ConstructionKind::ALL {
            let shoots = matches!(kind, ConstructionKind::Archery | ConstructionKind::Tower);
            let boost = terrain_boost(&at_the_edge(Terrain::Grove, kind), Lot::new(3, 1), &balance);
            assert_eq!(boost.range > 0.0, shoots, "{kind:?}");
        }
    }

    mod battle {
        use super::*;
        use crate::board::doctrine_drill::{idle_foe, lost, still, sturdy, wave_foe};
        use crate::board::influence::UpgradeBoost;
        use crate::board::squads::SquadMember;
        use crate::board::{BoardBuilding, lot_center};
        use crate::core::grid::world_to_tile;
        use crate::rounds::traits::{WaveTrait, WaveTraits};
        use crate::rounds::waves::EnemySpec;
        use crate::units::UnitKind;
        use crate::units::combat::{Health, LastAttacker};
        use crate::world::map::TILE;

        const LOT: Lot = Lot::new(3, 1);

        fn field(terrain: Option<Terrain>, kind: ConstructionKind) -> Sim {
            let mut sim = Sim::with_balance(|balance| {
                still(balance);
                balance.detection_radius = 0.0;
                balance.waves.gold_per_point = 0.0;
            });
            let mut board = Board::new(MAX_SIZE);
            if let Some(terrain) = terrain {
                board.set_terrains(Terrains::from([(LOT, terrain)]));
            }
            board.place(LOT, Construction::new(kind));
            sim.world_mut().insert_resource(board);
            sim.step();
            sim
        }

        fn far_tower_hits(terrain: Option<Terrain>) -> bool {
            let mut sim = field(terrain, ConstructionKind::Tower);
            let reach = sim.resource::<Balance>().tower_attack.range / TILE;
            let tower = world_to_tile(lot_center(MAX_SIZE, LOT));
            let foe = idle_foe(
                &mut sim,
                UnitKind::Warrior,
                tower + IVec2::new(reach as i32 + 1, 0),
            );
            sturdy(&mut sim, foe);
            sim.run_until(4.0, |sim| lost(sim, foe) > 0.0)
        }

        #[test]
        fn a_tower_in_the_grove_reaches_farther() {
            assert!(!far_tower_hits(None));
            assert!(far_tower_hits(Some(Terrain::Grove)));
        }

        fn far_archer_hits(terrain: Option<Terrain>) -> bool {
            let mut sim = field(terrain, ConstructionKind::Archery);
            let balance = sim.resource::<Balance>();
            let board = sim.resource::<Board>();
            let boost = squad_for(&board, LOT, &balance.board).map(|squad| squad.boost);
            let from = IVec2::new(16, 10);
            let archer = sim.spawn_player(UnitKind::Archer, from);
            sim.world_mut()
                .entity_mut(archer)
                .insert((SquadMember { lot: LOT }, boost.unwrap_or_default()));
            let reach = (balance.archer_combat.range / TILE).ceil() as i32;
            let foe = idle_foe(&mut sim, UnitKind::Warrior, from + IVec2::new(reach, 0));
            sturdy(&mut sim, foe);
            sim.run_until(4.0, |sim| lost(sim, foe) > 0.0)
        }

        #[test]
        fn an_archer_from_the_grove_reaches_farther() {
            assert!(!far_archer_hits(None));
            assert!(far_archer_hits(Some(Terrain::Grove)));
        }

        fn gold_of_kills(sim: &mut Sim, kills: u32, traits: Option<WaveTrait>) -> u32 {
            let killer = sim
                .world_mut()
                .query_filtered::<Entity, With<BoardBuilding>>()
                .iter(sim.world())
                .next()
                .expect("tower");
            let before = sim.resource::<Treasury>().gold;
            for _ in 0..kills {
                let spec = EnemySpec::regular(UnitKind::Warrior);
                let foe = wave_foe(sim, spec, IVec2::new(22, 4));
                sim.world_mut().entity_mut(foe).insert(LastAttacker(killer));
                if let Some(wave_trait) = traits {
                    sim.world_mut()
                        .entity_mut(foe)
                        .insert(WaveTraits::one(wave_trait));
                }
                sim.edit::<Health>(foe, |health| health.current = 0.0);
                sim.step();
            }
            sim.resource::<Treasury>().gold - before
        }

        #[test]
        fn two_kills_of_one_gold_pay_three_on_a_vein() {
            let mut plain = field(None, ConstructionKind::Tower);
            assert_eq!(gold_of_kills(&mut plain, 2, None), 2);
            let mut sim = field(Some(Terrain::GoldVein), ConstructionKind::Tower);
            assert_eq!(gold_of_kills(&mut sim, 2, None), 3);
            assert_eq!(gold_of_kills(&mut sim, 4, Some(WaveTrait::Miserly)), 0);
        }

        #[test]
        fn the_boost_of_the_grove_leaves_with_the_tower() {
            let mut sim = field(Some(Terrain::Grove), ConstructionKind::Tower);
            sim.step();
            assert_eq!(sim.count::<UpgradeBoost>(), 1);
            sim.world_mut()
                .resource_mut::<Board>()
                .swap(LOT, Lot::new(0, 0));
            sim.step();
            sim.step();
            assert_eq!(sim.count::<UpgradeBoost>(), 0);
        }
    }

    #[test]
    fn an_arriving_terrain_can_be_inspected_but_takes_no_card() {
        use crate::board::lot_at;
        use crate::cards::{CardId, Refusal, lot_refusal};
        let mut board = Board::starting();
        let (seen, hidden) = (Lot::new(3, 1), Lot::new(0, 3));
        board.set_terrains(Terrains::from([
            (seen, Terrain::Grove),
            (hidden, Terrain::Pasture),
        ]));
        let at = |lot| lot_center(board.size(), lot);
        assert_eq!(arriving_lot_at(&board, at(seen)), Some(seen));
        assert_eq!(arriving_lot_at(&board, at(hidden)), None);
        assert_eq!(seen_terrain(&board, seen), Some(Terrain::Grove));
        assert_eq!(seen_terrain(&board, hidden), None);
        assert_eq!(lot_at(board.size(), at(seen)), None);
        assert_eq!(
            lot_refusal(CardId::Archery, Some(seen), &board),
            Some(Refusal::OutsideBoard)
        );
    }
}
