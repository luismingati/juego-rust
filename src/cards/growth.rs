use std::collections::BTreeMap;

use bevy::prelude::*;

use crate::board::demolition::Demolished;
use crate::board::influence::arenas_reaching;
use crate::board::{Board, Lot};
use crate::cards::decrees::{Decree, Decrees};
use crate::economy::bounty::RoundGold;
use crate::game::GameSet;
use crate::rounds::{BattleEndStep, BattleEnded, BattleOutcome, RunPhase, SpoilsStep};
use crate::units::combat::despawn_dead;
use crate::units::kills::{EnemyKilled, credit_kills};

pub struct GrowthPlugin;

impl Plugin for GrowthPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ArenaKills>()
            .add_systems(OnEnter(RunPhase::Battle), forget_arena_kills)
            .add_systems(
                OnExit(RunPhase::Battle),
                (settle_arena_kills, write_chronicle)
                    .chain()
                    .in_set(BattleEndStep::Growth),
            )
            .add_systems(
                OnEnter(RunPhase::Spoils),
                grow_royal_bank.in_set(SpoilsStep::Growth),
            )
            .add_systems(
                FixedUpdate,
                grow_ruin_spoils
                    .after(GameSet::Orders)
                    .before(GameSet::Economy),
            )
            .add_systems(
                FixedUpdate,
                count_arena_kills
                    .in_set(GameSet::Cleanup)
                    .after(credit_kills)
                    .before(despawn_dead)
                    .run_if(in_state(RunPhase::Battle)),
            );
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GrowthBalance {
    pub chronicle_damage_per_wave: f32,
    pub bank_income_per_spoils: u32,
    pub ruin_damage_per_demolition: f32,
}

impl Default for GrowthBalance {
    fn default() -> Self {
        Self {
            chronicle_damage_per_wave: 0.01,
            bank_income_per_spoils: 1,
            ruin_damage_per_demolition: 0.03,
        }
    }
}

#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct ArenaKills {
    kills: BTreeMap<Lot, u32>,
}

impl ArenaKills {
    fn count(&mut self, arena: Lot, kills: u32) {
        *self.kills.entry(arena).or_default() += kills;
    }
}

pub fn chronicle_bonus(decrees: &Decrees, balance: &GrowthBalance) -> f32 {
    decrees.growth(Decree::WarChronicle) as f32 * balance.chronicle_damage_per_wave
}

pub fn chronicle_factor(decrees: &Decrees, balance: &GrowthBalance) -> f32 {
    1.0 + chronicle_bonus(decrees, balance)
}

pub fn ruin_bonus(decrees: &Decrees, balance: &GrowthBalance) -> f32 {
    decrees.growth(Decree::RuinSpoils) as f32 * balance.ruin_damage_per_demolition
}

pub fn ruin_factor(decrees: &Decrees, balance: &GrowthBalance) -> f32 {
    1.0 + ruin_bonus(decrees, balance)
}

pub fn bank_income(decrees: &Decrees, balance: &GrowthBalance) -> u32 {
    decrees
        .growth(Decree::RoyalBank)
        .saturating_mul(balance.bank_income_per_spoils)
}

pub fn held_the_wave(ended: BattleEnded) -> bool {
    ended.outcome == BattleOutcome::WaveDefeated && ended.leak <= 0.0
}

fn write_chronicle(mut ended: MessageReader<BattleEnded>, mut decrees: ResMut<Decrees>) {
    let held = ended.read().filter(|ended| held_the_wave(**ended)).count();
    if decrees.has(Decree::WarChronicle) {
        for _ in 0..held {
            decrees.grow(Decree::WarChronicle);
        }
    }
}

fn grow_ruin_spoils(mut demolished: MessageReader<Demolished>, mut decrees: ResMut<Decrees>) {
    let fought = demolished.read().filter(|razed| razed.fought).count();
    if decrees.has(Decree::RuinSpoils) {
        for _ in 0..fought {
            decrees.grow(Decree::RuinSpoils);
        }
    }
}

pub fn grow_royal_bank(gold: Res<RoundGold>, mut decrees: ResMut<Decrees>) {
    if gold.interest_capped && decrees.has(Decree::RoyalBank) {
        decrees.grow(Decree::RoyalBank);
    }
}

fn forget_arena_kills(mut arenas: ResMut<ArenaKills>) {
    *arenas = ArenaKills::default();
}

fn count_arena_kills(
    board: Res<Board>,
    mut kills: MessageReader<EnemyKilled>,
    mut arenas: ResMut<ArenaKills>,
) {
    for kill in kills.read() {
        for arena in kill
            .credit
            .lot()
            .map_or_else(Vec::new, |lot| arenas_reaching(&board, lot))
        {
            arenas.count(arena, kill.count);
        }
    }
}

fn settle_arena_kills(mut arenas: ResMut<ArenaKills>, mut board: ResMut<Board>) {
    for (arena, kills) in std::mem::take(&mut arenas.kills) {
        board.feed_upgrade(arena, kills);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::demolition::Demolish;
    use crate::board::influence::{UpgradeKind, upgrade_boost};
    use crate::board::levels::MoveConstruction;
    use crate::board::squads::SquadMember;
    use crate::board::{Construction, ConstructionKind};
    use crate::cards::faction::days::{end_battle, next_day, planning_day};
    use crate::cards::fusions::Fusion;
    use crate::cards::seals::Seal;
    use crate::core::balance::Balance;
    use crate::core::sim::Sim;
    use crate::economy::Treasury;
    use crate::meta::council::BeginRun;
    use crate::rounds::enemy_choice::{ChooseFaction, FactionReward};
    use crate::rounds::restart::RestartRun;
    use crate::rounds::{StartBattle, WaveEnemy};
    use crate::units::combat::{DamageScale, Health, LastAttacker};
    use crate::units::{Team, Unit};

    const LOT: Lot = Lot::new(1, 1);
    const ARENA: Lot = Lot::new(0, 1);
    const HOARD: u32 = 5_000;

    fn grown(decree: Decree, triggers: usize) -> Decrees {
        let mut decrees = Decrees::with(&[decree]);
        for _ in 0..triggers {
            decrees.grow(decree);
        }
        decrees
    }

    #[test]
    fn the_chronicle_adds_one_percent_per_held_wave_without_a_cap() {
        let balance = GrowthBalance::default();
        let bonus = |waves| chronicle_bonus(&grown(Decree::WarChronicle, waves), &balance);
        assert_eq!(bonus(0), 0.0);
        assert!((bonus(7) - 0.07).abs() < 1e-6);
        assert!((bonus(1_000) - 10.0).abs() < 1e-4);
        let decrees = grown(Decree::WarChronicle, 7);
        assert!((chronicle_factor(&decrees, &balance) - 1.07).abs() < 1e-6);
    }

    #[test]
    fn the_bank_adds_one_of_income_per_capped_spoils_without_a_cap() {
        let balance = GrowthBalance::default();
        let income = |spoils| bank_income(&grown(Decree::RoyalBank, spoils), &balance);
        assert_eq!(income(0), 0);
        assert_eq!(income(4), 4);
        assert_eq!(income(1_000), 1_000);
    }

    #[test]
    fn only_a_defeated_wave_without_a_leak_is_held() {
        let ended = |outcome, leak| BattleEnded {
            round: 1,
            outcome,
            leak,
        };
        assert!(held_the_wave(ended(BattleOutcome::WaveDefeated, 0.0)));
        assert!(!held_the_wave(ended(BattleOutcome::TroopsDefeated, 30.0)));
        assert!(!held_the_wave(ended(BattleOutcome::TroopsDefeated, 0.0)));
    }

    fn phase(sim: &Sim) -> RunPhase {
        *sim.world().resource::<State<RunPhase>>().get()
    }

    fn planning(decrees: &[Decree], gold: u32, build: impl FnOnce(&mut Board)) -> Sim {
        let mut sim = Sim::new_run();
        sim.step();
        build(&mut sim.world_mut().resource_mut::<Board>());
        sim.world_mut().insert_resource(Decrees::with(decrees));
        sim.world_mut().resource_mut::<Treasury>().gold = gold;
        sim.step();
        sim
    }

    fn fight(sim: &mut Sim) {
        sim.world_mut().write_message(StartBattle);
        sim.step();
        sim.step();
        assert_eq!(phase(sim), RunPhase::Battle);
    }

    fn wave(sim: &mut Sim) -> Vec<Entity> {
        sim.world_mut()
            .query_filtered::<Entity, With<WaveEnemy>>()
            .iter(sim.world())
            .collect()
    }

    fn troops(sim: &mut Sim) -> Vec<Entity> {
        sim.world_mut()
            .query_filtered::<(Entity, &Team), With<Unit>>()
            .iter(sim.world())
            .filter(|(_, team)| **team == Team::Player)
            .map(|(entity, _)| entity)
            .collect()
    }

    fn troop_of(sim: &mut Sim, lot: Lot) -> Entity {
        sim.world_mut()
            .query::<(Entity, &SquadMember)>()
            .iter(sim.world())
            .find(|(_, member)| member.lot == lot)
            .map(|(entity, _)| entity)
            .expect("a troop of the lot")
    }

    fn strike_down(sim: &mut Sim, fallen: &[Entity]) {
        for entity in fallen {
            sim.edit::<Health>(*entity, |health| health.current = 0.0);
        }
    }

    fn until_spoils(sim: &mut Sim) {
        assert!(sim.run_until(10.0, |sim| phase(sim) == RunPhase::Spoils));
    }

    fn hold(sim: &mut Sim) {
        fight(sim);
        let enemies = wave(sim);
        strike_down(sim, &enemies);
        until_spoils(sim);
    }

    fn leave_spoils(sim: &mut Sim) {
        sim.world_mut().write_message(ChooseFaction { option: 0 });
        assert!(sim.run_until(1.0, |sim| phase(sim) == RunPhase::Planning));
    }

    fn growth(sim: &Sim, decree: Decree) -> u32 {
        sim.resource::<Decrees>().growth(decree)
    }

    mod chronicle {
        use super::*;

        const CHRONICLE: Decree = Decree::WarChronicle;

        #[test]
        fn a_held_wave_grows_it_once_per_copy_and_the_troops_hit_harder() {
            let mut sim = planning(&[CHRONICLE, CHRONICLE], 0, |_| {});
            hold(&mut sim);
            assert_eq!(growth(&sim, CHRONICLE), 2);
            leave_spoils(&mut sim);
            assert_eq!(growth(&sim, CHRONICLE), 2);
            fight(&mut sim);
            sim.step();
            let troop = troop_of(&mut sim, LOT);
            let damage = sim.get::<crate::units::decree_effects::DecreeDamage>(troop);
            assert!((damage.0 - 1.02).abs() < 1e-6);
        }

        #[test]
        fn a_leak_does_not_grow_it() {
            let mut sim = planning(&[CHRONICLE], 0, |_| {});
            fight(&mut sim);
            let fallen = troops(&mut sim);
            strike_down(&mut sim, &fallen);
            until_spoils(&mut sim);
            assert_eq!(growth(&sim, CHRONICLE), 0);
        }

        #[test]
        fn both_sides_falling_together_to_the_exhaustion_still_grows_it() {
            let mut sim = planning(&[CHRONICLE], 0, |_| {});
            fight(&mut sim);
            let everyone = [troops(&mut sim), wave(&mut sim)].concat();
            for fighter in &everyone {
                sim.edit::<Health>(*fighter, |health| *health = Health::full(50.0));
                sim.world_mut()
                    .entity_mut(*fighter)
                    .insert(DamageScale(0.0));
            }
            until_exhausted(&mut sim);
            assert_eq!(growth(&sim, CHRONICLE), 1);
        }

        fn until_exhausted(sim: &mut Sim) {
            assert!(sim.run_until(240.0, |sim| phase(sim) == RunPhase::Spoils));
        }

        #[test]
        fn a_new_run_starts_without_the_growth() {
            let mut sim = planning(&[CHRONICLE], 0, |_| {});
            hold(&mut sim);
            assert_eq!(growth(&sim, CHRONICLE), 1);
            sim.world_mut().write_message(RestartRun);
            sim.step();
            sim.world_mut().write_message(BeginRun);
            assert!(sim.run_until(1.0, |sim| phase(sim) == RunPhase::Planning));
            assert_eq!(growth(&sim, CHRONICLE), 0);
        }
    }

    mod bank {
        use super::*;

        const BANK: Decree = Decree::RoyalBank;

        #[test]
        fn capped_interest_grows_the_income_of_the_next_spoils() {
            let mut sim = planning(&[BANK, BANK], HOARD, |_| {});
            hold(&mut sim);
            let first = sim.resource::<RoundGold>();
            assert!(first.interest_capped);
            assert_eq!(growth(&sim, BANK), 2);
            leave_spoils(&mut sim);
            hold(&mut sim);
            assert_eq!(sim.resource::<RoundGold>().income, first.income + 2);
        }

        #[test]
        fn interest_below_the_cap_does_not_grow_it() {
            let mut sim = planning(&[BANK], 0, |_| {});
            hold(&mut sim);
            assert!(!sim.resource::<RoundGold>().interest_capped);
            assert_eq!(growth(&sim, BANK), 0);
        }

        #[test]
        fn the_kings_treasure_has_no_cap_to_reach() {
            let mut sim = planning(&[BANK], HOARD, |board| {
                board.place(ARENA, Construction::new(ConstructionKind::Market));
                board.transform(ARENA, Fusion::KingsTreasure);
            });
            hold(&mut sim);
            assert!(!sim.resource::<RoundGold>().interest_capped);
            assert_eq!(growth(&sim, BANK), 0);
        }
    }

    mod arena {
        use super::*;

        fn kills(sim: &Sim, lot: Lot) -> u32 {
            let placed = sim.world().resource::<Board>().placed_upgrade(lot);
            placed.expect("an upgrade").growth
        }

        fn wave_felled_by(sim: &mut Sim, killer: Entity) -> u32 {
            let enemies = wave(sim);
            for enemy in &enemies {
                sim.world_mut()
                    .entity_mut(*enemy)
                    .insert(LastAttacker(killer));
            }
            strike_down(sim, &enemies);
            until_spoils(sim);
            enemies.len() as u32
        }

        #[test]
        fn the_kills_of_the_cross_stay_in_the_arena_from_wave_to_wave() {
            let mut sim = planning(&[], 0, |board| {
                board.place_upgrade(ARENA, UpgradeKind::Arena);
                board.feed_upgrade(ARENA, 8);
            });
            fight(&mut sim);
            let killer = troop_of(&mut sim, LOT);
            let felled = wave_felled_by(&mut sim, killer);
            assert!(felled >= 2);
            assert_eq!(kills(&sim, ARENA), 8 + felled);
            let board = sim.resource::<Board>();
            let balance = sim.resource::<Balance>().board;
            assert!(upgrade_boost(&board, LOT, &balance).damage > 0.0);
        }

        #[test]
        fn a_kill_from_outside_the_cross_does_not_feed_it() {
            let far = Lot::new(0, 0);
            let mut sim = planning(&[], 0, |board| {
                board.place_upgrade(far, UpgradeKind::Arena);
            });
            fight(&mut sim);
            let killer = troop_of(&mut sim, LOT);
            wave_felled_by(&mut sim, killer);
            assert_eq!(kills(&sim, far), 0);
        }

        #[test]
        fn with_trophies_each_kill_counts_twice() {
            let mut sim = planning(&[], 0, |board| {
                board.place_upgrade(Lot::new(1, 0), UpgradeKind::Arena);
                board.place_upgrade(ARENA, UpgradeKind::Trophies);
            });
            fight(&mut sim);
            let killer = troop_of(&mut sim, LOT);
            let felled = wave_felled_by(&mut sim, killer);
            assert_eq!(kills(&sim, Lot::new(1, 0)), 2 * felled);
        }

        #[test]
        fn the_growth_follows_the_arena_when_a_construction_takes_its_lot() {
            let mut sim = planning(&[], 1_000, |board| {
                board.place_upgrade(ARENA, UpgradeKind::Arena);
                board.feed_upgrade(ARENA, 42);
            });
            sim.world_mut().write_message(MoveConstruction {
                from: LOT,
                to: ARENA,
            });
            sim.step();
            sim.step();
            let board = sim.resource::<Board>();
            assert!(board.construction(ARENA).is_some());
            assert_eq!(board.upgrade(LOT), Some(UpgradeKind::Arena));
            assert_eq!(kills(&sim, LOT), 42);
        }
    }

    fn razed(decrees: Decrees, fought: bool) -> (Decrees, u32) {
        let mut sim = Sim::new_run();
        sim.step();
        let lot = Lot::new(0, 0);
        let mut board = Board::starting();
        board.place(lot, Construction::new(ConstructionKind::Tower));
        if fought {
            board.count_battle();
        }
        sim.world_mut().insert_resource(board);
        sim.world_mut().insert_resource(decrees);
        sim.world_mut().write_message(Demolish { lot });
        sim.step();
        sim.step();
        let decrees = sim.resource::<Decrees>();
        let growth = decrees.growth(Decree::RuinSpoils);
        (decrees, growth)
    }

    #[test]
    fn the_ruin_spoils_grow_with_the_ephemeral_that_fades_while_the_player_reads_the_spoils() {
        let mut sim = planning_day(2);
        let lot = Lot::new(0, 0);
        let mut board = Board::starting();
        board.place(lot, Construction::new(ConstructionKind::Tower));
        board.grant_seal(lot, Some(Seal::Ephemeral));
        board.count_battle();
        board.count_battle();
        sim.world_mut().insert_resource(board);
        sim.world_mut()
            .insert_resource(Decrees::with(&[Decree::RuinSpoils]));
        end_battle(&mut sim);
        sim.run_secs(3.0);
        assert!(sim.resource::<Board>().is_free(lot));
        next_day(&mut sim, FactionReward::Nothing);
        assert_eq!(sim.resource::<Decrees>().growth(Decree::RuinSpoils), 1);
    }

    #[test]
    fn the_ruin_spoils_grow_per_copy_with_each_demolition_that_fought() {
        let copies = |count: usize| Decrees::with(&vec![Decree::RuinSpoils; count]);
        assert_eq!(razed(copies(1), true).1, 1);
        assert_eq!(razed(copies(2), true).1, 2);
        assert_eq!(razed(copies(1), false).1, 0);
        assert_eq!(razed(copies(0), true).1, 0);
        let balance = GrowthBalance::default();
        let (decrees, _) = razed(copies(2), true);
        assert!((ruin_factor(&decrees, &balance) - 1.06).abs() < 1e-6);
    }
}
