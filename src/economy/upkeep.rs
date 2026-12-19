use bevy::prelude::*;

use crate::cards::effects::PlayerCards;
use crate::cards::modifiers::{extra_sheep, pays_upkeep, sheep_respawn_speed_multiplier};
use crate::core::balance::Balance;
use crate::core::grid::Grid;
use crate::core::rng::GameRng;
use crate::economy::{ResourceKind, Source, Stockpile, Stump, source_for_prop};
use crate::game::GameSet;
use crate::rounds::{
    CompleteRoundEndStep, ManualRoundEndSteps, PauseState, RoundEndStep, RoundState, RunPhase,
    Starving,
};
use crate::units::combat::{Health, UnitDied};
use crate::units::{Team, Unit, UnitKind};
use crate::world::map::{PropKind, spawn_prop};

pub struct UpkeepPlugin;

impl Plugin for UpkeepPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ManualRoundEndSteps>()
            .init_resource::<SpawnCounter>()
            .init_resource::<RoundTally>()
            .init_resource::<UpkeepOutcome>()
            .init_resource::<RoundSummary>()
            .init_resource::<SummaryClock>()
            .init_resource::<SheepRegrowth>()
            .add_observer(stamp_spawn_order)
            .add_systems(OnEnter(RunPhase::Siege), open_tally)
            .add_systems(
                FixedUpdate,
                (count_kills, count_gold_earned)
                    .after(GameSet::Cleanup)
                    .run_if(in_state(RunPhase::Siege)),
            )
            .add_systems(
                OnEnter(RoundEndStep::Upkeep),
                (feed_units, regrow_trees, regrow_sheep),
            )
            .add_systems(OnEnter(RoundEndStep::Summary), open_summary)
            .add_systems(
                FixedUpdate,
                count_down_summary
                    .after(GameSet::Cleanup)
                    .run_if(in_state(RoundEndStep::Summary))
                    .run_if(in_state(PauseState::Running)),
            );
        app.world_mut()
            .resource_mut::<ManualRoundEndSteps>()
            .claim(RoundEndStep::Summary);
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct UpkeepBalance {
    pub meat_per_unit: u32,
    pub hunger_damage_factor: f32,
    pub summary_secs: f32,
    pub tree_regrow_rounds: u32,
    pub sheep_cap: u32,
    pub sheep_per_round: f32,
}

impl Default for UpkeepBalance {
    fn default() -> Self {
        Self {
            meat_per_unit: 1,
            hunger_damage_factor: 0.75,
            summary_secs: 3.0,
            tree_regrow_rounds: 3,
            sheep_cap: 5,
            sheep_per_round: 1.0,
        }
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct SpawnOrder(pub u64);

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SpawnCounter(pub u64);

#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StumpAge(pub u32);

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RoundTally {
    pub kills: u32,
    pub gold_earned: u32,
    pub last_gold: u32,
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UpkeepOutcome {
    pub meat_spent: u32,
    pub starving: u32,
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct RoundSummary {
    pub round: u32,
    pub kills: u32,
    pub gold_earned: u32,
    pub castle_damage: f32,
    pub meat_spent: u32,
    pub starving: u32,
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct SummaryClock {
    pub left: f32,
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct SheepRegrowth {
    pub progress: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Eater<T> {
    pub id: T,
    pub kind: UnitKind,
    pub order: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Feeding<T> {
    pub fed: Vec<T>,
    pub hungry: Vec<T>,
    pub meat_spent: u32,
}

pub const PASTURE_MIN: IVec2 = IVec2::new(14, 14);
pub const PASTURE_MAX: IVec2 = IVec2::new(18, 17);
const PASTURE_ATTEMPTS: usize = 12;
const SHEEP_JITTER: f32 = 0.3;

pub fn feeding_queue<T: Copy>(eaters: &[Eater<T>]) -> Vec<Eater<T>> {
    let mut queue = eaters.to_vec();
    queue.sort_by_key(|eater| (eater.kind != UnitKind::Pawn, eater.order));
    queue
}

pub fn feed<T: Copy>(
    eaters: &[Eater<T>],
    meat: u32,
    meat_per_unit: u32,
    pays: impl Fn(UnitKind) -> bool,
) -> Feeding<T> {
    let mut feeding = Feeding {
        fed: Vec::new(),
        hungry: Vec::new(),
        meat_spent: 0,
    };
    for eater in feeding_queue(eaters) {
        if !pays(eater.kind) {
            continue;
        }
        if meat - feeding.meat_spent >= meat_per_unit {
            feeding.meat_spent += meat_per_unit;
            feeding.fed.push(eater.id);
        } else {
            feeding.hungry.push(eater.id);
        }
    }
    feeding
}

pub fn hunger_damage_factor(starving: bool, balance: &UpkeepBalance) -> f32 {
    if starving {
        balance.hunger_damage_factor
    } else {
        1.0
    }
}

pub fn stump_regrows(rounds_as_stump: u32, balance: &UpkeepBalance) -> bool {
    rounds_as_stump >= balance.tree_regrow_rounds
}

pub fn sheep_cap(balance: &UpkeepBalance, extra: u32) -> u32 {
    balance.sheep_cap + extra
}

pub fn sheep_regrowth(alive: u32, cap: u32, progress: f32, rate: f32) -> (u32, f32) {
    let room = cap.saturating_sub(alive);
    if room == 0 {
        return (0, 0.0);
    }
    let progress = progress + rate.max(0.0);
    let born = (progress.floor() as u32).min(room);
    let left = if born == room {
        0.0
    } else {
        progress - born as f32
    };
    (born, left)
}

pub fn in_pasture(tile: IVec2) -> bool {
    tile.cmpge(PASTURE_MIN).all() && tile.cmple(PASTURE_MAX).all()
}

fn stamp_spawn_order(
    add: On<Add<Unit>>,
    mut commands: Commands,
    mut counter: ResMut<SpawnCounter>,
) {
    counter.0 += 1;
    commands
        .entity(add.event().entity)
        .insert(SpawnOrder(counter.0));
}

fn open_tally(stockpile: Res<Stockpile>, mut tally: ResMut<RoundTally>) {
    *tally = RoundTally {
        kills: 0,
        gold_earned: 0,
        last_gold: stockpile.gold,
    };
}

fn count_kills(mut deaths: MessageReader<UnitDied>, mut tally: ResMut<RoundTally>) {
    let kills = deaths.read().filter(|d| d.team == Team::Enemy).count() as u32;
    if kills > 0 {
        tally.kills += kills;
    }
}

fn count_gold_earned(stockpile: Res<Stockpile>, mut tally: ResMut<RoundTally>) {
    if stockpile.gold == tally.last_gold {
        return;
    }
    tally.gold_earned += stockpile.gold.saturating_sub(tally.last_gold);
    tally.last_gold = stockpile.gold;
}

fn feed_units(
    mut commands: Commands,
    balance: Res<Balance>,
    cards: Res<PlayerCards>,
    mut stockpile: ResMut<Stockpile>,
    mut outcome: ResMut<UpkeepOutcome>,
    units: Query<(Entity, &Team, &UnitKind, Option<&SpawnOrder>, &Health), With<Unit>>,
    starving: Query<Entity, With<Starving>>,
) {
    for entity in &starving {
        commands.entity(entity).remove::<Starving>();
    }
    let eaters: Vec<Eater<Entity>> = units
        .iter()
        .filter(|(_, team, _, _, health)| **team == Team::Player && !health.is_dead())
        .map(|(id, _, kind, order, _)| Eater {
            id,
            kind: *kind,
            order: order.map_or(u64::MAX, |o| o.0),
        })
        .collect();
    let feeding = feed(
        &eaters,
        stockpile.meat,
        balance.upkeep.meat_per_unit,
        |kind| pays_upkeep(&cards.collection, kind),
    );
    stockpile.meat -= feeding.meat_spent;
    for entity in &feeding.hungry {
        commands.entity(*entity).insert(Starving);
    }
    *outcome = UpkeepOutcome {
        meat_spent: feeding.meat_spent,
        starving: feeding.hungry.len() as u32,
    };
}

fn regrow_trees(
    mut commands: Commands,
    balance: Res<Balance>,
    mut stumps: Query<(Entity, &PropKind, Option<&mut StumpAge>), With<Stump>>,
) {
    for (entity, kind, age) in &mut stumps {
        let rounds = age.as_ref().map_or(0, |a| a.0) + 1;
        if !stump_regrows(rounds, &balance.upkeep) {
            match age {
                Some(mut age) => age.0 = rounds,
                None => {
                    commands.entity(entity).insert(StumpAge(rounds));
                }
            }
            continue;
        }
        let amount = balance.gather(ResourceKind::Wood).source_amount;
        commands
            .entity(entity)
            .remove::<(Stump, StumpAge, PropKind)>()
            .insert((*kind, Source::new(ResourceKind::Wood, amount)));
    }
}

fn pasture_spot(grid: &Grid, rng: &mut GameRng) -> Option<Vec2> {
    let size = PASTURE_MAX - PASTURE_MIN + IVec2::ONE;
    for _ in 0..PASTURE_ATTEMPTS {
        let tile = PASTURE_MIN
            + IVec2::new(
                rng.below(size.x as usize) as i32,
                rng.below(size.y as usize) as i32,
            );
        if grid.is_free(tile) {
            let jitter = Vec2::new(rng.next_f32(), rng.next_f32()) * 2.0 - Vec2::ONE;
            return Some(tile.as_vec2() + jitter * SHEEP_JITTER);
        }
    }
    None
}

fn regrow_sheep(
    mut commands: Commands,
    balance: Res<Balance>,
    cards: Res<PlayerCards>,
    mut grid: ResMut<Grid>,
    mut rng: ResMut<GameRng>,
    mut regrowth: ResMut<SheepRegrowth>,
    props: Query<&PropKind, With<Source>>,
) {
    let alive = props.iter().filter(|k| **k == PropKind::Sheep).count() as u32;
    let cap = sheep_cap(&balance.upkeep, extra_sheep(&cards.collection));
    let rate = balance.upkeep.sheep_per_round * sheep_respawn_speed_multiplier(&cards.collection);
    let (born, progress) = sheep_regrowth(alive, cap, regrowth.progress, rate);
    regrowth.progress = progress;
    let source = source_for_prop(PropKind::Sheep, &balance);
    for _ in 0..born {
        let Some(spot) = pasture_spot(&grid, &mut rng) else {
            break;
        };
        let sheep = spawn_prop(&mut commands, &mut grid, PropKind::Sheep, spot.x, spot.y);
        if let Some(source) = source {
            commands.entity(sheep).insert(source);
        }
    }
}

fn open_summary(
    balance: Res<Balance>,
    round: Res<RoundState>,
    tally: Res<RoundTally>,
    outcome: Res<UpkeepOutcome>,
    mut summary: ResMut<RoundSummary>,
    mut clock: ResMut<SummaryClock>,
) {
    *summary = RoundSummary {
        round: round.round,
        kills: tally.kills,
        gold_earned: tally.gold_earned,
        castle_damage: round.castle_damage_this_round,
        meat_spent: outcome.meat_spent,
        starving: outcome.starving,
    };
    clock.left = balance.upkeep.summary_secs;
}

fn count_down_summary(
    time: Res<Time>,
    mut clock: ResMut<SummaryClock>,
    mut completed: MessageWriter<CompleteRoundEndStep>,
) {
    if clock.left <= 0.0 {
        return;
    }
    clock.left = (clock.left - time.delta_secs()).max(0.0);
    if clock.left <= 0.0 {
        completed.write(CompleteRoundEndStep(RoundEndStep::Summary));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::buildings::{Building, BuildingKind};
    use crate::cards::CardId;
    use crate::core::balance::CardBalance;
    use crate::core::sim::{STEPS_PER_SEC, Sim};
    use crate::rounds::{RoundState, StartSiegeNow, WaveSchedule};

    fn eater(id: u32, kind: UnitKind, order: u64) -> Eater<u32> {
        Eater { id, kind, order }
    }

    fn everyone_pays(_: UnitKind) -> bool {
        true
    }

    #[test]
    fn pawns_eat_first_then_oldest_troops() {
        let eaters = [
            eater(1, UnitKind::Warrior, 5),
            eater(2, UnitKind::Pawn, 9),
            eater(3, UnitKind::Archer, 2),
            eater(4, UnitKind::Pawn, 3),
            eater(5, UnitKind::Lancer, 7),
        ];
        let queue: Vec<u32> = feeding_queue(&eaters).iter().map(|e| e.id).collect();
        assert_eq!(queue, vec![4, 2, 3, 1, 5]);
    }

    #[test]
    fn short_meat_leaves_the_newest_troops_hungry() {
        let eaters = [
            eater(1, UnitKind::Warrior, 5),
            eater(2, UnitKind::Pawn, 9),
            eater(3, UnitKind::Archer, 2),
            eater(4, UnitKind::Warrior, 8),
        ];
        let feeding = feed(&eaters, 2, 1, everyone_pays);
        assert_eq!(feeding.fed, vec![2, 3]);
        assert_eq!(feeding.hungry, vec![1, 4]);
        assert_eq!(feeding.meat_spent, 2);
    }

    #[test]
    fn no_meat_means_everyone_hungry_and_plenty_means_nobody() {
        let eaters = [eater(1, UnitKind::Pawn, 1), eater(2, UnitKind::Warrior, 2)];
        let starving = feed(&eaters, 0, 1, everyone_pays);
        assert_eq!(starving.hungry, vec![1, 2]);
        assert_eq!(starving.meat_spent, 0);
        let full = feed(&eaters, 10, 1, everyone_pays);
        assert!(full.hungry.is_empty());
        assert_eq!(full.meat_spent, 2);
    }

    #[test]
    fn pawns_exempt_from_upkeep_neither_eat_nor_starve() {
        let eaters = [
            eater(1, UnitKind::Pawn, 1),
            eater(2, UnitKind::Warrior, 2),
            eater(3, UnitKind::Warrior, 3),
        ];
        let feeding = feed(&eaters, 1, 1, |kind| kind != UnitKind::Pawn);
        assert_eq!(feeding.fed, vec![2]);
        assert_eq!(feeding.hungry, vec![3]);
    }

    #[test]
    fn hunger_cuts_a_quarter_of_the_damage() {
        let b = UpkeepBalance::default();
        assert_eq!(hunger_damage_factor(false, &b), 1.0);
        assert_eq!(hunger_damage_factor(true, &b), 0.75);
    }

    #[test]
    fn stumps_regrow_after_the_set_rounds() {
        let b = UpkeepBalance::default();
        assert!(!stump_regrows(2, &b));
        assert!(stump_regrows(3, &b));
    }

    #[test]
    fn sheep_return_until_the_cap() {
        assert_eq!(sheep_regrowth(3, 5, 0.0, 1.0), (1, 0.0));
        assert_eq!(sheep_regrowth(4, 5, 0.0, 3.0), (1, 0.0));
        assert_eq!(sheep_regrowth(5, 5, 0.7, 1.0), (0, 0.0));
        let (born, left) = sheep_regrowth(0, 5, 0.0, 1.25);
        assert_eq!(born, 1);
        assert!((left - 0.25).abs() < 1e-6);
        let (born, left) = sheep_regrowth(1, 5, 0.75, 1.25);
        assert_eq!(born, 2);
        assert!(left.abs() < 1e-6);
    }

    #[test]
    fn pasture_holds_the_starting_sheep() {
        for (kind, x, y) in crate::world::map::PROP_PLACEMENTS {
            if *kind == PropKind::Sheep {
                let tile =
                    crate::core::grid::world_to_tile(crate::world::map::tile_to_world(*x, *y));
                assert!(in_pasture(tile), "sheep at {x},{y} outside the pasture");
            }
        }
    }

    fn phase(sim: &Sim) -> RunPhase {
        *sim.world().resource::<State<RunPhase>>().get()
    }

    fn step(sim: &Sim) -> Option<RoundEndStep> {
        sim.world()
            .get_resource::<State<RoundEndStep>>()
            .map(|s| *s.get())
    }

    fn rounds_sim(edit: impl FnOnce(&mut Balance)) -> Sim {
        let mut sim = Sim::with_balance(|b| {
            b.starting_stock = Stockpile::default();
            edit(b);
        });
        sim.spawn_castle();
        sim.start_rounds();
        sim
    }

    fn enemies(sim: &mut Sim) -> Vec<Entity> {
        sim.world_mut()
            .query_filtered::<(Entity, &Team), With<Unit>>()
            .iter(sim.world())
            .filter(|(_, team)| **team == Team::Enemy)
            .map(|(entity, _)| entity)
            .collect()
    }

    fn finish_siege(sim: &mut Sim) {
        sim.world_mut().write_message(StartSiegeNow);
        sim.step();
        sim.run_until(60.0, |sim| !enemies(sim).is_empty());
        assert!(sim.run_until(60.0, |sim| {
            if sim.resource::<WaveSchedule>().pending_units() == 0 {
                for enemy in enemies(sim) {
                    sim.edit::<Health>(enemy, |h| h.current = 0.0);
                }
            }
            phase(sim) != RunPhase::Siege
        }));
    }

    fn reach_summary(sim: &mut Sim) {
        finish_siege(sim);
        assert!(sim.run_until(1.0, |sim| step(sim) == Some(RoundEndStep::Summary)));
    }

    fn next_preparation(sim: &mut Sim) {
        finish_siege(sim);
        assert!(sim.run_until(10.0, |sim| phase(sim) == RunPhase::Preparation));
        sim.step();
    }

    fn give_card(sim: &mut Sim, card: CardId) {
        sim.world_mut()
            .resource_mut::<PlayerCards>()
            .collection
            .apply_pick(card, &CardBalance::default());
    }

    fn set_meat(sim: &mut Sim, meat: u32) {
        sim.world_mut().resource_mut::<Stockpile>().meat = meat;
    }

    #[test]
    fn units_get_spawn_order_in_creation_order() {
        let mut sim = Sim::new();
        let first = sim.spawn_player(UnitKind::Warrior, IVec2::new(5, 5));
        let second = sim.spawn_player(UnitKind::Warrior, IVec2::new(7, 5));
        assert!(sim.get::<SpawnOrder>(first) < sim.get::<SpawnOrder>(second));
    }

    #[test]
    fn upkeep_feeds_pawns_first_and_starves_the_newest_troop() {
        let mut sim = rounds_sim(|_| {});
        let old = sim.spawn_player(UnitKind::Warrior, IVec2::new(10, 4));
        let new = sim.spawn_player(UnitKind::Warrior, IVec2::new(10, 2));
        let pawn = sim.spawn_player(UnitKind::Pawn, IVec2::new(12, 4));
        set_meat(&mut sim, 2);
        reach_summary(&mut sim);
        assert_eq!(sim.resource::<Stockpile>().meat, 0);
        assert!(!sim.has::<Starving>(pawn));
        assert!(!sim.has::<Starving>(old));
        assert!(sim.has::<Starving>(new));
        let summary = sim.resource::<RoundSummary>();
        assert_eq!(summary.meat_spent, 2);
        assert_eq!(summary.starving, 1);
    }

    #[test]
    fn rations_let_pawns_skip_upkeep() {
        let mut sim = rounds_sim(|_| {});
        give_card(&mut sim, CardId::Rations);
        let pawn = sim.spawn_player(UnitKind::Pawn, IVec2::new(12, 4));
        let warrior = sim.spawn_player(UnitKind::Warrior, IVec2::new(10, 4));
        set_meat(&mut sim, 1);
        reach_summary(&mut sim);
        assert!(!sim.has::<Starving>(pawn));
        assert!(!sim.has::<Starving>(warrior));
        assert_eq!(sim.resource::<Stockpile>().meat, 0);
    }

    #[test]
    fn starving_unit_hits_softer_and_is_not_healed_next_preparation() {
        let mut sim = rounds_sim(|_| {});
        let fed = sim.spawn_player(UnitKind::Warrior, IVec2::new(10, 4));
        let hungry = sim.spawn_player(UnitKind::Warrior, IVec2::new(10, 2));
        set_meat(&mut sim, 1);
        finish_siege(&mut sim);
        sim.edit::<Health>(fed, |h| h.current = 10.0);
        sim.edit::<Health>(hungry, |h| h.current = 10.0);
        assert!(sim.run_until(10.0, |sim| phase(sim) == RunPhase::Preparation));
        sim.step();
        assert!(sim.has::<Starving>(hungry));
        let healed = sim.get::<Health>(fed);
        assert_eq!(healed.current, healed.max);
        assert_eq!(sim.get::<Health>(hungry).current, 10.0);

        sim.world_mut().entity_mut(fed).despawn();
        let full = sim.resource::<Balance>().warrior_combat.damage;
        let tile = crate::core::grid::world_to_tile(sim.pos(hungry)) + IVec2::X;
        let dummy = sim.spawn_enemy(UnitKind::Pawn, tile);
        sim.edit::<Health>(dummy, |h| *h = Health::full(10_000.0));
        sim.world_mut()
            .entity_mut(hungry)
            .insert(crate::units::combat::Target(dummy));
        assert!(sim.run_until(3.0, |s| s.get::<Health>(dummy).is_wounded()));
        let dealt = 10_000.0 - sim.get::<Health>(dummy).current;
        assert!((dealt - full * 0.75).abs() < 1e-3, "dealt {dealt}");
    }

    #[test]
    fn hunger_lasts_a_single_round() {
        let mut sim = rounds_sim(|_| {});
        let hungry = sim.spawn_player(UnitKind::Warrior, IVec2::new(10, 2));
        next_preparation(&mut sim);
        assert!(sim.has::<Starving>(hungry));
        set_meat(&mut sim, 5);
        next_preparation(&mut sim);
        assert!(!sim.has::<Starving>(hungry));
        assert_eq!(sim.resource::<Stockpile>().meat, 4);
    }

    #[test]
    fn nobody_dies_of_hunger() {
        let mut sim = rounds_sim(|_| {});
        let hungry = sim.spawn_player(UnitKind::Warrior, IVec2::new(10, 2));
        next_preparation(&mut sim);
        next_preparation(&mut sim);
        assert!(sim.is_alive(hungry));
    }

    #[test]
    fn stump_turns_back_into_a_full_tree_after_the_set_rounds() {
        let mut sim = rounds_sim(|b| b.upkeep.tree_regrow_rounds = 2);
        let tree = sim.spawn_prop(PropKind::Tree, IVec2::new(20, 15));
        sim.step();
        sim.world_mut()
            .entity_mut(tree)
            .remove::<Source>()
            .insert(Stump);
        next_preparation(&mut sim);
        assert!(sim.has::<Stump>(tree));
        assert!(!sim.has::<Source>(tree));
        next_preparation(&mut sim);
        assert!(!sim.has::<Stump>(tree));
        let source = sim.get::<Source>(tree);
        let full = sim.resource::<Balance>().wood.source_amount;
        assert_eq!(source.kind, ResourceKind::Wood);
        assert_eq!(source.amount, full);
        assert_eq!(sim.get::<PropKind>(tree), PropKind::Tree);
    }

    fn sheep(sim: &mut Sim) -> Vec<Entity> {
        sim.world_mut()
            .query_filtered::<(Entity, &PropKind), With<Source>>()
            .iter(sim.world())
            .filter(|(_, kind)| **kind == PropKind::Sheep)
            .map(|(entity, _)| entity)
            .collect()
    }

    #[test]
    fn sheep_come_back_to_the_pasture_up_to_the_cap() {
        let mut sim = rounds_sim(|b| {
            b.upkeep.sheep_cap = 3;
            b.upkeep.sheep_per_round = 2.0;
        });
        sim.spawn_prop(PropKind::Sheep, IVec2::new(15, 15));
        next_preparation(&mut sim);
        assert_eq!(sheep(&mut sim).len(), 3);
        for entity in sheep(&mut sim) {
            let tile = crate::core::grid::world_to_tile(sim.pos(entity));
            assert!(in_pasture(tile), "sheep born outside the pasture at {tile}");
        }
        next_preparation(&mut sim);
        assert_eq!(sheep(&mut sim).len(), 3);
    }

    #[test]
    fn herding_raises_the_sheep_cap() {
        let mut sim = rounds_sim(|b| {
            b.upkeep.sheep_cap = 1;
            b.upkeep.sheep_per_round = 10.0;
        });
        give_card(&mut sim, CardId::Herding);
        next_preparation(&mut sim);
        assert_eq!(sheep(&mut sim).len(), 3);
    }

    #[test]
    fn summary_holds_for_three_seconds_then_the_round_moves_on() {
        let mut sim = rounds_sim(|_| {});
        reach_summary(&mut sim);
        let mut steps = 0;
        assert!(sim.run_until(5.0, |sim| {
            steps += 1;
            phase(sim) == RunPhase::Preparation
        }));
        let secs = steps as f32 / STEPS_PER_SEC;
        assert!((secs - 3.0).abs() < 0.1, "summary lasted {secs}");
        assert_eq!(sim.resource::<RoundState>().round, 2);
    }

    #[test]
    fn summary_reports_kills_castle_damage_and_gold() {
        let mut sim = rounds_sim(|_| {});
        sim.world_mut().write_message(StartSiegeNow);
        sim.step();
        sim.run_until(60.0, |sim| !enemies(sim).is_empty());
        sim.world_mut().resource_mut::<Stockpile>().gold += 7;
        let castle = sim
            .world_mut()
            .query::<(Entity, &Building)>()
            .iter(sim.world())
            .find(|(_, b)| b.kind == BuildingKind::Castle)
            .map(|(e, _)| e)
            .unwrap();
        sim.edit::<Health>(castle, |h| h.current -= 50.0);
        let mut killed = 0;
        assert!(sim.run_until(60.0, |sim| {
            if sim.resource::<WaveSchedule>().pending_units() == 0 {
                let alive = enemies(sim);
                killed += alive.len();
                for enemy in alive {
                    sim.edit::<Health>(enemy, |h| h.current = 0.0);
                }
            }
            phase(sim) != RunPhase::Siege
        }));
        assert!(sim.run_until(1.0, |sim| step(sim) == Some(RoundEndStep::Summary)));
        let summary = sim.resource::<RoundSummary>();
        assert_eq!(summary.round, 1);
        assert_eq!(summary.kills as usize, killed);
        assert!(summary.gold_earned >= 7);
        assert!((summary.castle_damage - 50.0).abs() < 1e-3);
    }

    #[test]
    fn taxes_raise_the_preparation_income() {
        let mut sim = rounds_sim(|_| {});
        give_card(&mut sim, CardId::Taxes);
        finish_siege(&mut sim);
        let before = sim.resource::<Stockpile>().gold;
        assert!(sim.run_until(10.0, |sim| phase(sim) == RunPhase::Preparation));
        sim.step();
        assert_eq!(sim.resource::<Stockpile>().gold, before + 60);
    }
}
