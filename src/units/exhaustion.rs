use bevy::prelude::*;

use crate::core::balance::Balance;
use crate::game::GameSet;
use crate::rounds::{RunPhase, WaveEnemy, world_running};
use crate::units::Unit;
use crate::units::battle_cry::battle_unleashed;
use crate::units::combat::Health;
use crate::units::troops::TroopHealing;

pub struct ExhaustionPlugin;

impl Plugin for ExhaustionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Exhaustion>()
            .add_message::<ExhaustionBegan>()
            .add_message::<UnitWithered>()
            .add_systems(OnEnter(RunPhase::Battle), rest_armies)
            .add_systems(OnExit(RunPhase::Battle), rest_armies)
            .add_systems(
                FixedUpdate,
                exhaust_armies
                    .after(GameSet::Combat)
                    .before(GameSet::Cleanup)
                    .run_if(
                        in_state(RunPhase::Battle)
                            .and_then(world_running)
                            .and_then(battle_unleashed),
                    ),
            );
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExhaustionBalance {
    pub start_secs: f32,
    pub first_drain: f32,
    pub drain_growth: f32,
}

impl Default for ExhaustionBalance {
    fn default() -> Self {
        Self {
            start_secs: 90.0,
            first_drain: 0.01,
            drain_growth: 0.005,
        }
    }
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct Exhaustion {
    pub fought_secs: f32,
    pub begun: bool,
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExhaustionBegan;

#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct UnitWithered {
    pub position: Vec2,
}

pub fn has_begun(fought_secs: f32, balance: &ExhaustionBalance) -> bool {
    fought_secs >= balance.start_secs
}

pub fn drained_share(from_secs: f32, to_secs: f32, balance: &ExhaustionBalance) -> f32 {
    let whole_secs = |fought: f32| (fought - balance.start_secs).max(0.0).floor() as u32;
    (whole_secs(from_secs)..whole_secs(to_secs))
        .map(|second| balance.first_drain + balance.drain_growth * second as f32)
        .sum()
}

pub fn rest_armies(mut exhaustion: ResMut<Exhaustion>, mut healing: ResMut<TroopHealing>) {
    *exhaustion = Exhaustion::default();
    healing.exhausted = false;
}

fn exhaust_armies(
    mut commands: Commands,
    time: Res<Time>,
    balance: Res<Balance>,
    mut exhaustion: ResMut<Exhaustion>,
    mut healing: ResMut<TroopHealing>,
    mut units: Query<(Entity, &Transform, &mut Health, Option<&WaveEnemy>), With<Unit>>,
    mut began: MessageWriter<ExhaustionBegan>,
    mut withered: MessageWriter<UnitWithered>,
) {
    let before = exhaustion.fought_secs;
    exhaustion.fought_secs += time.delta_secs();
    if !has_begun(exhaustion.fought_secs, &balance.exhaustion) {
        return;
    }
    if !exhaustion.begun {
        exhaustion.begun = true;
        healing.exhausted = true;
        began.write(ExhaustionBegan);
    }
    let share = drained_share(before, exhaustion.fought_secs, &balance.exhaustion);
    if share <= 0.0 {
        return;
    }
    for (entity, transform, mut health, enemy) in &mut units {
        if health.is_dead() || enemy.is_some_and(|enemy| enemy.spec.is_boss()) {
            continue;
        }
        health.current -= health.max * share;
        if health.is_dead() {
            withered.write(UnitWithered {
                position: transform.translation.truncate(),
            });
            commands.entity(entity).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::Lot;
    use crate::board::influence::UpgradeBoost;
    use crate::board::squads::SquadMember;
    use crate::cards::decrees::{Decree, Decrees};
    use crate::core::sim::{STEPS_PER_SEC, Sim};
    use crate::economy::Treasury;
    use crate::rounds::bosses::Boss;
    use crate::rounds::speed::CycleBattleSpeed;
    use crate::rounds::traits::{WaveTrait, WaveTraits};
    use crate::rounds::waves::EnemySpec;
    use crate::rounds::{BattleEnded, BattleOutcome, StartBattle, WaveSchedule};
    use crate::units::battle_cry::BattleStage;
    use crate::units::decree_effects::DeathTriggerStats;
    use crate::units::kills::EnemyKilled;
    use crate::units::shield::Shield;
    use crate::units::{Team, UnitKind};
    use bevy::ecs::message::Messages;

    const CAMP: IVec2 = IVec2::new(16, 6);

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    #[test]
    fn the_drain_starts_after_ninety_seconds_and_grows_every_second() {
        let b = ExhaustionBalance::default();
        assert!(!has_begun(89.9, &b));
        assert!(has_begun(90.0, &b));
        assert_eq!(drained_share(0.0, 90.5, &b), 0.0);
        assert!(close(drained_share(90.5, 91.0, &b), 0.01));
        assert_eq!(drained_share(91.0, 91.5, &b), 0.0);
        assert!(close(drained_share(91.5, 92.0, &b), 0.015));
        assert!(close(drained_share(99.5, 100.0, &b), 0.055));
    }

    #[test]
    fn the_drain_empties_a_full_unit_within_twenty_seconds() {
        let b = ExhaustionBalance::default();
        assert!(drained_share(90.0, 100.0, &b) < 1.0);
        assert!(drained_share(90.0, 110.0, &b) >= 1.0);
    }

    fn phase(sim: &Sim) -> RunPhase {
        *sim.world().resource::<State<RunPhase>>().get()
    }

    fn battle_of(troops: &[UnitKind], wave: &[EnemySpec], traits: WaveTraits) -> Sim {
        let mut sim = Sim::with_balance(|b| {
            for kind in [UnitKind::Warrior, UnitKind::Lancer, UnitKind::Archer] {
                b.unit_mut(kind).speed = 0.0;
            }
        });
        sim.spawn_castle();
        sim.start_rounds();
        for (row, kind) in troops.iter().enumerate() {
            sim.spawn_player(*kind, CAMP + IVec2::Y * row as i32);
        }
        let mut schedule = sim.world_mut().resource_mut::<WaveSchedule>();
        let plan = schedule.plan.as_mut().unwrap();
        plan.enemies = wave.to_vec();
        plan.traits = traits;
        sim.world_mut().write_message(StartBattle);
        let cried = sim.run_until(12.0, |sim| {
            phase(sim) == RunPhase::Battle
                && sim.world().resource::<WaveSchedule>().released
                && !sim.resource::<BattleStage>().is_forming()
        });
        assert!(cried);
        sim
    }

    fn regular(kind: UnitKind) -> EnemySpec {
        EnemySpec::regular(kind)
    }

    fn tire(sim: &mut Sim) {
        let start = sim.resource::<Balance>().exhaustion.start_secs;
        sim.world_mut().resource_mut::<Exhaustion>().fought_secs = start;
        sim.step();
    }

    fn units(sim: &mut Sim, team: Team) -> Vec<Entity> {
        sim.world_mut()
            .query_filtered::<(Entity, &Team), With<Unit>>()
            .iter(sim.world())
            .filter(|(_, other)| **other == team)
            .map(|(entity, _)| entity)
            .collect()
    }

    fn outlast(sim: &mut Sim) -> Vec<BattleOutcome> {
        let mut ended = sim.world().resource::<Messages<BattleEnded>>().get_cursor();
        let mut outcomes = Vec::new();
        sim.run_until(150.0, |sim| {
            let messages = sim.world().resource::<Messages<BattleEnded>>();
            outcomes.extend(ended.read(messages).map(|battle| battle.outcome));
            phase(sim) != RunPhase::Battle
        });
        outcomes
    }

    #[test]
    fn a_battle_with_only_monks_ends_and_a_simultaneous_fall_beats_the_wave() {
        let monks = [UnitKind::Monk; 3];
        let wave = [regular(UnitKind::Monk); 3];
        let mut sim = battle_of(&monks, &wave, WaveTraits::NONE);
        sim.run_secs(89.0);
        assert_eq!(phase(&sim), RunPhase::Battle);
        assert!(!sim.resource::<TroopHealing>().exhausted);
        assert_eq!(outlast(&mut sim), vec![BattleOutcome::WaveDefeated]);
        assert_eq!(phase(&sim), RunPhase::Spoils);
        assert!(!sim.resource::<TroopHealing>().exhausted);
        assert_eq!(sim.resource::<Exhaustion>(), Exhaustion::default());
    }

    #[test]
    fn the_drain_of_exhaustion_is_not_a_published_hit() {
        use crate::units::damage::DamageDealt;
        let wave = [regular(UnitKind::Monk); 2];
        let mut sim = battle_of(&[UnitKind::Monk; 2], &wave, WaveTraits::NONE);
        let mut hits = sim.world().resource::<Messages<DamageDealt>>().get_cursor();
        tire(&mut sim);
        sim.run_secs(2.0);
        for unit in units(&mut sim, Team::Enemy) {
            assert!(sim.get::<Health>(unit).is_wounded());
        }
        let messages = sim.world().resource::<Messages<DamageDealt>>();
        assert_eq!(hits.read(messages).count(), 0);
    }

    #[test]
    fn the_boss_does_not_tire_while_everyone_else_does() {
        let wave = [EnemySpec::boss(Boss::Guardian), regular(UnitKind::Monk)];
        let mut sim = battle_of(&[UnitKind::Monk], &wave, WaveTraits::NONE);
        tire(&mut sim);
        sim.run_secs(5.0);
        for (enemy, health) in sim
            .world_mut()
            .query::<(&WaveEnemy, &Health)>()
            .iter(sim.world())
        {
            assert_eq!(health.is_wounded(), !enemy.spec.is_boss());
        }
        let troop = units(&mut sim, Team::Player)[0];
        assert!(sim.get::<Health>(troop).is_wounded());
        assert_eq!(outlast(&mut sim), vec![BattleOutcome::TroopsDefeated]);
    }

    #[test]
    fn healing_and_shield_stop_on_both_sides_and_the_drain_ignores_the_shield() {
        let wave = [regular(UnitKind::Monk); 2];
        let mut sim = battle_of(
            &[UnitKind::Monk; 2],
            &wave,
            WaveTraits::one(WaveTrait::Regenerating),
        );
        sim.world_mut()
            .insert_resource(Decrees::with(&[Decree::Aegis]));
        let armies = [units(&mut sim, Team::Player), units(&mut sim, Team::Enemy)].concat();
        tire(&mut sim);
        for unit in &armies {
            sim.edit::<Health>(*unit, |health| *health = Health::full(1000.0));
            sim.edit::<Shield>(*unit, |shield| shield.amount = 5.0);
        }
        sim.run_secs(2.5);
        for unit in armies {
            let health = sim.get::<Health>(unit).current;
            assert!((health - 975.0).abs() < 1e-2, "vida {health}");
            assert_eq!(sim.get::<Shield>(unit).amount, 5.0);
        }
    }

    #[test]
    fn a_death_by_exhaustion_pays_nothing_and_sets_off_no_blast_nor_return() {
        let wave = [EnemySpec::boss(Boss::Guardian), regular(UnitKind::Warrior)];
        let mut sim = battle_of(
            &[UnitKind::Warrior; 2],
            &wave,
            WaveTraits::one(WaveTrait::Vengeful),
        );
        sim.world_mut()
            .insert_resource(Decrees::with(&[Decree::ExplosiveDeath, Decree::MercyBlow]));
        let troops = units(&mut sim, Team::Player);
        let undying = UpgradeBoost {
            revives: 1,
            ..default()
        };
        let member = SquadMember {
            lot: Lot::new(1, 1),
        };
        sim.world_mut()
            .entity_mut(troops[0])
            .insert((undying, member));
        sim.edit::<Health>(troops[1], |health| health.current = 1e6);
        let gold = sim.resource::<Treasury>().gold;
        let mut kills = sim.world().resource::<Messages<EnemyKilled>>().get_cursor();
        let mut killed = 0;
        tire(&mut sim);
        sim.run_until(25.0, |sim| {
            let messages = sim.world().resource::<Messages<EnemyKilled>>();
            killed += kills.read(messages).count();
            units(sim, Team::Enemy).len() == 1 && !sim.is_alive(troops[0])
        });
        sim.step();
        assert_eq!(units(&mut sim, Team::Enemy).len(), 1);
        assert_eq!(units(&mut sim, Team::Player), vec![troops[1]]);
        assert_eq!(phase(&sim), RunPhase::Battle);
        assert_eq!(killed, 0);
        assert_eq!(sim.resource::<Treasury>().gold, gold);
        assert_eq!(sim.resource::<DeathTriggerStats>().fired, 0);
    }

    fn real_secs_to_exhaustion(speed_presses: usize) -> f32 {
        let monks = [UnitKind::Monk; 2];
        let mut sim = battle_of(&monks, &[regular(UnitKind::Monk)], WaveTraits::NONE);
        for _ in 0..speed_presses {
            sim.world_mut().write_message(CycleBattleSpeed);
        }
        let mut updates = 0;
        sim.run_until(100.0, |sim| {
            updates += 1;
            sim.resource::<TroopHealing>().exhausted
        });
        assert!(sim.resource::<TroopHealing>().exhausted);
        updates as f32 / STEPS_PER_SEC
    }

    #[test]
    fn the_exhaustion_follows_the_battle_speed() {
        assert!((real_secs_to_exhaustion(0) - 90.0).abs() < 0.2);
        assert!((real_secs_to_exhaustion(2) - 22.5).abs() < 0.2);
    }
}
