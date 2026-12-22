use bevy::prelude::*;

use crate::core::balance::Balance;
use crate::core::grid::Grid;
use crate::core::rng::GameRng;
use crate::game::GameSet;
use crate::rounds::bosses::Boss;
use crate::rounds::traits::WaveTraits;
use crate::rounds::waves::{EnemySpec, WaveBalance, composition_weights};
use crate::rounds::{WaveArrived, WaveEnemy, WaveSchedule, spawn_wave_enemies};
use crate::units::Faction;
use crate::units::battle_cry::battle_unleashed;
use crate::units::combat::Health;
use crate::units::exhaustion::Exhaustion;

pub struct ReinforcementsPlugin;

impl Plugin for ReinforcementsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            (appoint_prophet, call_reinforcements)
                .chain()
                .in_set(GameSet::Economy)
                .run_if(battle_unleashed),
        );
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReinforcementCall {
    pub enemies: usize,
    pub interval_secs: f32,
    pub limit: u32,
}

#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Reinforcement;

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Summoner {
    pub until_next: f32,
    pub calls_left: u32,
}

impl Summoner {
    pub fn new(call: &ReinforcementCall) -> Self {
        Self {
            until_next: call.interval_secs,
            calls_left: call.limit,
        }
    }

    pub fn calls_after(&mut self, dt: f32, call: &ReinforcementCall) -> bool {
        if self.calls_left == 0 {
            return false;
        }
        self.until_next -= dt;
        if self.until_next > 0.0 {
            return false;
        }
        self.until_next += call.interval_secs;
        self.calls_left -= 1;
        true
    }
}

pub fn reinforcement_count(wanted: usize, alive: usize, cap: usize) -> usize {
    wanted.min(cap.saturating_sub(alive))
}

pub fn draw_reinforcements(
    count: usize,
    faction: Faction,
    round: u32,
    balance: &WaveBalance,
    rng: &mut GameRng,
) -> Vec<EnemySpec> {
    let mix = composition_weights(faction, round, balance);
    let weights: Vec<f32> = mix.iter().map(|(_, weight)| *weight).collect();
    (0..count)
        .filter_map(|_| rng.weighted_index(&weights))
        .map(|index| EnemySpec::regular(mix[index].0))
        .collect()
}

fn appoint_prophet(
    mut commands: Commands,
    balance: Res<Balance>,
    enemies: Query<(Entity, &WaveEnemy), Without<Summoner>>,
) {
    for (entity, enemy) in &enemies {
        if enemy.spec.boss == Some(Boss::Prophet) {
            commands
                .entity(entity)
                .insert(Summoner::new(&balance.waves.bosses.prophet_call));
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn call_reinforcements(
    mut commands: Commands,
    time: Res<Time>,
    balance: Res<Balance>,
    grid: Res<Grid>,
    schedule: Res<WaveSchedule>,
    exhaustion: Res<Exhaustion>,
    mut rng: ResMut<GameRng>,
    mut summoners: Query<(&mut Summoner, &WaveEnemy, &Faction, &Health)>,
    wave: Query<&Health, With<WaveEnemy>>,
    mut arrived: MessageWriter<WaveArrived>,
) {
    if exhaustion.begun {
        return;
    }
    let waves = &balance.waves;
    let call = &waves.bosses.prophet_call;
    let traits = schedule
        .plan
        .as_ref()
        .map_or(WaveTraits::NONE, |plan| plan.traits);
    for (mut summoner, enemy, faction, health) in &mut summoners {
        if health.is_dead() || !summoner.calls_after(time.delta_secs(), call) {
            continue;
        }
        let alive = wave.iter().filter(|health| !health.is_dead()).count();
        let count = reinforcement_count(call.enemies, alive, waves.enemy_cap);
        if count == 0 {
            continue;
        }
        let units = draw_reinforcements(count, *faction, enemy.position, waves, &mut rng);
        let reinforcements = spawn_wave_enemies(
            &mut commands,
            &grid,
            &balance,
            *faction,
            traits,
            enemy.position,
            &units,
        );
        reinforcements.empower(&mut commands, schedule.empowerment());
        for (entity, _) in &reinforcements.enemies {
            commands.entity(*entity).insert(Reinforcement);
        }
        arrived.write(reinforcements);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::specializations::KillBonus;
    use crate::cards::decrees::{Decree, Decrees};
    use crate::core::sim::Sim;
    use crate::economy::Treasury;
    use crate::rounds::reign::VictoryWon;
    use crate::rounds::traits::WaveTrait;
    use crate::rounds::{BattleEnded, BattleOutcome, RunPhase, StartBattle, entry_position};
    use crate::units::UnitKind;
    use crate::units::battle_cry::BattleStage;
    use crate::units::combat::LastAttacker;
    use crate::units::role::Role;
    use crate::units::troops::TroopHealing;
    use crate::world::map::TILE;
    use bevy::ecs::message::Messages;

    const CALL: ReinforcementCall = ReinforcementCall {
        enemies: 6,
        interval_secs: 12.0,
        limit: 5,
    };
    const CAMP: IVec2 = IVec2::new(16, 6);
    const HUGE: f32 = 1e7;

    #[test]
    fn the_summoner_calls_every_twelve_seconds_up_to_five_times() {
        let mut summoner = Summoner::new(&CALL);
        let calls: Vec<u32> = (1..=100)
            .filter(|_| summoner.calls_after(1.0, &CALL))
            .collect();
        assert_eq!(calls, [12, 24, 36, 48, 60]);
    }

    #[test]
    fn the_cap_cuts_the_call_short() {
        assert_eq!(reinforcement_count(6, 100, 250), 6);
        assert_eq!(reinforcement_count(6, 247, 250), 3);
        assert_eq!(reinforcement_count(6, 250, 250), 0);
        assert_eq!(reinforcement_count(6, 260, 250), 0);
    }

    #[test]
    fn the_reinforcements_are_plain_enemies_of_the_faction() {
        let balance = WaveBalance::default();
        let mut rng = GameRng::seeded(3);
        let drawn = draw_reinforcements(60, Faction::Black, 15, &balance, &mut rng);
        assert_eq!(drawn.len(), 60);
        assert!(
            drawn
                .iter()
                .all(|spec| !spec.elite && !spec.is_boss() && spec.role == Role::Common)
        );
        for kind in [UnitKind::Warrior, UnitKind::Archer, UnitKind::Lancer] {
            assert!(drawn.iter().any(|spec| spec.kind == kind));
        }
    }

    fn phase(sim: &Sim) -> RunPhase {
        *sim.world().resource::<State<RunPhase>>().get()
    }

    fn battle_with(boss: Boss, edit: impl FnOnce(&mut Balance)) -> (Sim, Entity) {
        let mut sim = Sim::with_balance(edit);
        sim.spawn_castle();
        sim.start_rounds();
        let monk = sim.spawn_player(UnitKind::Monk, CAMP);
        sim.edit::<Health>(monk, |health| *health = Health::full(HUGE));
        let mut schedule = sim.world_mut().resource_mut::<WaveSchedule>();
        let plan = schedule.plan.as_mut().unwrap();
        plan.faction = Faction::Black;
        plan.enemies = vec![EnemySpec::boss(boss)];
        plan.traits = WaveTraits::one(WaveTrait::Armored);
        plan.empowerment = 2.0;
        sim.world_mut().write_message(StartBattle);
        assert!(sim.run_until(12.0, |sim| {
            phase(sim) == RunPhase::Battle
                && sim.world().resource::<WaveSchedule>().released
                && !sim.resource::<BattleStage>().is_forming()
        }));
        let lead = sim
            .world_mut()
            .query_filtered::<Entity, With<WaveEnemy>>()
            .single(sim.world())
            .unwrap();
        (sim, lead)
    }

    fn still(balance: &mut Balance) {
        for kind in [
            UnitKind::Warrior,
            UnitKind::Lancer,
            UnitKind::Archer,
            UnitKind::Monk,
        ] {
            balance.unit_mut(kind).speed = 0.0;
        }
    }

    fn standoff(edit: impl FnOnce(&mut Balance)) -> (Sim, Entity) {
        let (mut sim, prophet) = battle_with(Boss::Prophet, |balance| {
            still(balance);
            edit(balance);
        });
        sim.edit::<Health>(prophet, |health| *health = Health::full(HUGE));
        (sim, prophet)
    }

    fn reinforcements(sim: &mut Sim) -> Vec<Entity> {
        sim.world_mut()
            .query_filtered::<Entity, With<Reinforcement>>()
            .iter(sim.world())
            .collect()
    }

    #[test]
    fn the_prophet_calls_eight_enemies_through_the_entry_every_ten_seconds() {
        let (mut sim, _) = standoff(|_| {});
        sim.run_secs(9.5);
        assert!(reinforcements(&mut sim).is_empty());
        sim.run_secs(1.0);
        let first = reinforcements(&mut sim);
        assert_eq!(first.len(), 8);
        let entry = entry_position(sim.grid());
        let fresh = sim.resource::<Balance>();
        for enemy in &first {
            let spec = sim.get::<WaveEnemy>(*enemy).spec;
            assert!(!spec.elite && !spec.is_boss());
            assert!(sim.pos(*enemy).distance(entry) < 3.0 * TILE);
            assert!(sim.get::<WaveTraits>(*enemy).has(WaveTrait::Armored));
            let common = fresh.combat(spec.kind).max_health;
            assert_eq!(sim.get::<Health>(*enemy).max, 2.0 * common);
        }
        sim.run_secs(10.0);
        assert_eq!(reinforcements(&mut sim).len(), 16);
        sim.run_secs(50.0);
        assert_eq!(reinforcements(&mut sim).len(), 48);
    }

    #[test]
    fn the_other_bosses_call_nobody() {
        let (mut sim, _) = battle_with(Boss::Guardian, still);
        sim.run_secs(13.0);
        assert!(reinforcements(&mut sim).is_empty());
    }

    #[test]
    fn the_reinforcements_respect_the_cap_of_living_enemies() {
        let (mut sim, _) = standoff(|balance| balance.waves.enemy_cap = 10);
        sim.run_secs(25.0);
        let called = reinforcements(&mut sim);
        assert_eq!(called.len(), 9);
        for enemy in &called[..4] {
            sim.edit::<Health>(*enemy, |health| health.current = 0.0);
        }
        sim.run_secs(12.0);
        assert_eq!(reinforcements(&mut sim).len(), 9);
    }

    #[test]
    fn the_exhaustion_silences_the_prophet() {
        let (mut sim, _) = standoff(|balance| balance.exhaustion.first_drain = 0.0);
        let start = sim.resource::<Balance>().exhaustion.start_secs;
        sim.world_mut().resource_mut::<Exhaustion>().fought_secs = start;
        sim.run_secs(14.0);
        assert!(reinforcements(&mut sim).is_empty());
    }

    #[test]
    fn a_reinforcement_counts_as_a_kill_but_pays_no_gold_of_any_kind() {
        let (mut sim, _) = standoff(|_| {});
        sim.world_mut()
            .insert_resource(Decrees::with(&[Decree::WarSpoils]));
        sim.run_secs(10.5);
        let hunter = sim.world_mut().spawn(KillBonus(7)).id();
        let gold = sim.resource::<Treasury>().gold;
        let stats = |sim: &Sim| {
            sim.resource::<crate::rounds::run_stats::RunStats>()
                .enemies_killed
        };
        let kills = stats(&sim);
        for enemy in reinforcements(&mut sim) {
            sim.world_mut()
                .entity_mut(enemy)
                .insert(LastAttacker(hunter));
            sim.edit::<Health>(enemy, |health| health.current = 0.0);
        }
        sim.run_secs(0.2);
        assert!(reinforcements(&mut sim).is_empty());
        assert_eq!(stats(&sim), kills + 8);
        assert_eq!(sim.resource::<Treasury>().gold, gold);
    }

    #[test]
    fn the_battle_is_won_only_when_the_prophet_falls() {
        let (mut sim, prophet) = standoff(|_| {});
        sim.run_secs(12.5);
        for enemy in reinforcements(&mut sim) {
            sim.edit::<Health>(enemy, |health| health.current = 0.0);
        }
        sim.run_secs(5.0);
        assert_eq!(phase(&sim), RunPhase::Battle);
        let mut won = sim.world().resource::<Messages<VictoryWon>>().get_cursor();
        sim.edit::<Health>(prophet, |health| health.current = 0.0);
        sim.step();
        let messages = sim.world().resource::<Messages<VictoryWon>>();
        assert_eq!(won.read(messages).count(), 1);
        assert!(sim.run_until(5.0, |sim| phase(sim) != RunPhase::Battle));
    }

    #[test]
    fn the_prophet_heals_a_wounded_ally() {
        let (mut sim, prophet) = standoff(|_| {});
        let at = sim.pos(prophet);
        let ally = sim.spawn_enemy(UnitKind::Warrior, CAMP);
        sim.edit::<Transform>(ally, |t| t.translation = (at + Vec2::X * TILE).extend(0.0));
        sim.edit::<Health>(ally, |health| health.current = 50.0);
        sim.run_secs(1.0);
        assert!(sim.get::<Health>(ally).current > 50.0);
    }

    #[test]
    fn a_fight_nobody_can_win_against_the_prophet_still_ends() {
        let (mut sim, _) = battle_with(Boss::Prophet, |_| {});
        for row in 1..4 {
            sim.spawn_player(UnitKind::Monk, CAMP + IVec2::Y * row);
            let warrior = sim.spawn_player(UnitKind::Warrior, CAMP + IVec2::new(2, row));
            sim.edit::<Health>(warrior, |health| *health = Health::full(1e6));
        }
        sim.world_mut()
            .query::<(&crate::units::Team, &mut Health)>()
            .iter_mut(sim.app.world_mut())
            .filter(|(team, _)| **team == crate::units::Team::Enemy)
            .for_each(|(_, mut health)| *health = Health::full(HUGE));
        let mut ended = sim.world().resource::<Messages<BattleEnded>>().get_cursor();
        let mut outcome = None;
        sim.run_until(125.0, |sim| {
            let messages = sim.world().resource::<Messages<BattleEnded>>();
            outcome = outcome.or(ended.read(messages).last().map(|battle| battle.outcome));
            phase(sim) != RunPhase::Battle
        });
        assert_eq!(outcome, Some(BattleOutcome::TroopsDefeated));
    }

    #[test]
    fn the_prophet_still_calls_on_a_day_of_fasting() {
        let (mut sim, _) = standoff(|_| {});
        sim.world_mut().resource_mut::<TroopHealing>().fasting = true;
        sim.run_secs(10.5);
        assert_eq!(reinforcements(&mut sim).len(), 8);
    }
}
