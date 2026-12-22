use bevy::prelude::*;

use crate::board::influence::UpgradeBoost;
use crate::board::specializations::SplashShots;
use crate::core::balance::Balance;
use crate::core::rng::GameRng;
use crate::core::text::percent;
use crate::game::GameSet;
use crate::rounds::reinforcements::ReinforcementCall;
use crate::rounds::waves::{EnemyModifiers, EnemySpec};
use crate::rounds::{WaveEnemy, scale_wave_enemies};
use crate::units::UnitKind;
use crate::units::ai::{RearguardHunter, think};
use crate::units::combat::{Health, in_range};
use crate::units::damage_guard::DamageGuard;
use crate::units::role::Role;
use crate::world::map::TILE;

pub struct BossesPlugin;

impl Plugin for BossesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            (enrage_conqueror, shelter_guardian, arm_huntress)
                .in_set(GameSet::Ai)
                .after(scale_wave_enemies)
                .before(think),
        );
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Boss {
    Conqueror,
    Guardian,
    Huntress,
    Prophet,
}

impl Boss {
    pub const ALL: [Self; 4] = [
        Self::Conqueror,
        Self::Guardian,
        Self::Huntress,
        Self::Prophet,
    ];

    pub fn kind(self) -> UnitKind {
        match self {
            Self::Conqueror => UnitKind::Lancer,
            Self::Guardian => UnitKind::Warrior,
            Self::Huntress => UnitKind::Archer,
            Self::Prophet => UnitKind::Monk,
        }
    }

    pub fn role(self) -> Role {
        match self {
            Self::Conqueror | Self::Guardian | Self::Prophet => Role::Besieger,
            Self::Huntress => Role::Common,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Conqueror => "O Conquistador",
            Self::Guardian => "O Guardião",
            Self::Huntress => "A Caçadora",
            Self::Prophet => "O Profeta",
        }
    }

    pub fn rule(self, balance: &BossBalance) -> String {
        match self {
            Self::Conqueror => format!(
                "Com {}% da vida, fica furioso: +{}% de cadência e +{}% de velocidade",
                percent(balance.fury_below),
                percent(balance.fury_cadence),
                percent(balance.fury_speed)
            ),
            Self::Guardian => format!(
                "Com escolta por perto, recebe {}% menos dano, até de Poderes",
                percent(balance.guardian_guard)
            ),
            Self::Huntress => {
                "Mira arqueiros e monges primeiro, com flechas que explodem".to_string()
            }
            Self::Prophet => format!(
                "Cura os aliados e chama {} reforços a cada {} s, até {} vezes",
                balance.prophet_call.enemies,
                balance.prophet_call.interval_secs,
                balance.prophet_call.limit
            ),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BossBalance {
    pub conqueror: EnemyModifiers,
    pub fury_below: f32,
    pub fury_cadence: f32,
    pub fury_speed: f32,
    pub guardian: EnemyModifiers,
    pub guardian_guard: f32,
    pub guardian_escort_reach: f32,
    pub huntress: EnemyModifiers,
    pub huntress_blast_radius: f32,
    pub huntress_blast_share: f32,
    pub prophet: EnemyModifiers,
    pub prophet_call: ReinforcementCall,
    pub escort_flight_boost: f32,
}

impl Default for BossBalance {
    fn default() -> Self {
        Self {
            conqueror: EnemyModifiers {
                health: 18.0,
                damage: 2.2,
            },
            fury_below: 0.5,
            fury_cadence: 0.5,
            fury_speed: 0.3,
            guardian: EnemyModifiers {
                health: 14.0,
                damage: 2.2,
            },
            guardian_guard: 0.5,
            guardian_escort_reach: 3.0 * TILE,
            huntress: EnemyModifiers {
                health: 110.0,
                damage: 10.0,
            },
            huntress_blast_radius: 1.25 * TILE,
            huntress_blast_share: 1.0,
            prophet: EnemyModifiers {
                health: 100.0,
                damage: 1.0,
            },
            prophet_call: ReinforcementCall {
                enemies: 8,
                interval_secs: 10.0,
                limit: 6,
            },
            escort_flight_boost: 3.0,
        }
    }
}

impl BossBalance {
    pub fn modifiers(&self, boss: Boss) -> EnemyModifiers {
        match boss {
            Boss::Conqueror => self.conqueror,
            Boss::Guardian => self.guardian,
            Boss::Huntress => self.huntress,
            Boss::Prophet => self.prophet,
        }
    }
}

pub fn draw_boss(previous: Option<Boss>, rng: &mut GameRng) -> Boss {
    let pool: Vec<Boss> = Boss::ALL
        .into_iter()
        .filter(|boss| Some(*boss) != previous)
        .collect();
    pool[rng.below(pool.len())]
}

pub fn is_furious(health: Health, balance: &BossBalance) -> bool {
    !health.is_dead() && health.fraction() <= balance.fury_below
}

fn fury(balance: &BossBalance) -> UpgradeBoost {
    UpgradeBoost {
        speed: balance.fury_speed,
        cadence: balance.fury_cadence,
        ..default()
    }
}

#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Furious;

fn enrage_conqueror(
    mut commands: Commands,
    balance: Res<Balance>,
    calm: Query<(Entity, &WaveEnemy, &Health), Without<Furious>>,
) {
    let bosses = &balance.waves.bosses;
    for (entity, enemy, health) in &calm {
        if enemy.spec.boss == Some(Boss::Conqueror) && is_furious(*health, bosses) {
            commands.entity(entity).insert((Furious, fury(bosses)));
        }
    }
}

fn arm_huntress(
    mut commands: Commands,
    balance: Res<Balance>,
    unarmed: Query<(Entity, &WaveEnemy), Without<RearguardHunter>>,
) {
    let bosses = &balance.waves.bosses;
    for (entity, enemy) in &unarmed {
        if enemy.spec.boss == Some(Boss::Huntress) {
            commands.entity(entity).insert((
                RearguardHunter,
                SplashShots {
                    radius: bosses.huntress_blast_radius,
                    fraction: bosses.huntress_blast_share,
                },
            ));
        }
    }
}

pub fn has_escort_near(
    center: Vec2,
    wave: impl IntoIterator<Item = (EnemySpec, Health, Vec2)>,
    reach: f32,
) -> bool {
    wave.into_iter().any(|(spec, health, at)| {
        !spec.is_boss() && !health.is_dead() && in_range(center, at, reach)
    })
}

fn shelter_guardian(
    mut commands: Commands,
    balance: Res<Balance>,
    wave: Query<(Entity, &WaveEnemy, &Transform, &Health, Has<DamageGuard>)>,
) {
    let bosses = &balance.waves.bosses;
    for (entity, enemy, transform, _, sheltered) in &wave {
        if enemy.spec.boss != Some(Boss::Guardian) {
            continue;
        }
        let nearby = wave
            .iter()
            .map(|(_, other, at, health, _)| (other.spec, *health, at.translation.truncate()));
        let center = transform.translation.truncate();
        let escorted = has_escort_near(center, nearby, bosses.guardian_escort_reach);
        if escorted && !sheltered {
            commands
                .entity(entity)
                .insert(DamageGuard(bosses.guardian_guard));
        } else if !escorted && sheltered {
            commands.entity(entity).remove::<DamageGuard>();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::specializations::DamageBlock;
    use crate::cards::CardId;
    use crate::cards::decrees::{Decree, Decrees};
    use crate::cards::effects::PlayerCards;
    use crate::cards::powers::UsePower;
    use crate::core::grid::tile_center;
    use crate::core::sim::Sim;
    use crate::economy::Treasury;
    use crate::rounds::calendar::BossHistory;
    use crate::rounds::run_stats::RunStats;
    use crate::rounds::{RoundState, RunPhase, StartBattle, WaveSchedule};
    use crate::units::battle_cry::BattleStage;
    use crate::units::combat::{DamageScale, Strike, Swing, Target};
    use crate::units::decree_effects::{DeathTrigger, DeathTriggerQueue};
    use crate::units::shield::Shield;
    use crate::units::{Team, Unit};
    use bevy::ecs::message::Messages;

    const ARENA: IVec2 = IVec2::new(16, 6);
    const HUGE: f32 = 100_000.0;

    #[test]
    fn the_draw_covers_every_boss_and_skips_the_previous_one() {
        let first: Vec<Boss> = (0..30)
            .map(|seed| draw_boss(None, &mut GameRng::seeded(seed)))
            .collect();
        for boss in Boss::ALL {
            assert!(first.contains(&boss));
            for seed in 0..30 {
                assert_ne!(draw_boss(Some(boss), &mut GameRng::seeded(seed)), boss);
            }
        }
    }

    #[test]
    fn the_rules_read_with_the_numbers_of_the_balance() {
        let balance = BossBalance::default();
        assert_eq!(
            Boss::Conqueror.rule(&balance),
            "Com 50% da vida, fica furioso: +50% de cadência e +30% de velocidade"
        );
        assert_eq!(
            Boss::Guardian.rule(&balance),
            "Com escolta por perto, recebe 50% menos dano, até de Poderes"
        );
        assert_eq!(
            Boss::Huntress.rule(&balance),
            "Mira arqueiros e monges primeiro, com flechas que explodem"
        );
        assert_eq!(
            Boss::Prophet.rule(&balance),
            "Cura os aliados e chama 8 reforços a cada 10 s, até 6 vezes"
        );
    }

    fn still_sim() -> Sim {
        Sim::with_balance(|b| {
            for kind in [
                UnitKind::Warrior,
                UnitKind::Lancer,
                UnitKind::Archer,
                UnitKind::Monk,
            ] {
                b.unit_mut(kind).speed = 0.0;
            }
        })
    }

    fn spawn_wave_enemy(sim: &mut Sim, spec: EnemySpec, tile: IVec2) -> Entity {
        let enemy = sim.spawn_enemy(spec.kind, tile);
        sim.world_mut()
            .entity_mut(enemy)
            .insert((WaveEnemy { spec, position: 15 }, spec.role));
        sim.edit::<Health>(enemy, |health| *health = Health::full(HUGE));
        enemy
    }

    fn left_with(sim: &mut Sim, unit: Entity, fraction: f32) {
        sim.edit::<Health>(unit, |health| health.current = health.max * fraction);
    }

    fn swings_in(sim: &mut Sim, attacker: Entity, secs: f32) -> usize {
        let mut cursor = sim.world().resource::<Messages<Swing>>().get_cursor();
        let mut count = 0;
        sim.run_until(secs, |sim| {
            let swings = sim.world().resource::<Messages<Swing>>();
            count += cursor
                .read(swings)
                .filter(|swing| swing.attacker == attacker)
                .count();
            false
        });
        count
    }

    fn conqueror_swings(fractions: &[f32]) -> usize {
        let mut sim = still_sim();
        let boss = spawn_wave_enemy(&mut sim, EnemySpec::boss(Boss::Conqueror), ARENA);
        sim.world_mut().entity_mut(boss).insert(Role::Common);
        let troop = sim.spawn_player(UnitKind::Warrior, ARENA - IVec2::X);
        sim.edit::<Health>(troop, |health| *health = Health::full(HUGE));
        for fraction in fractions {
            left_with(&mut sim, boss, *fraction);
            sim.step();
        }
        swings_in(&mut sim, boss, 30.0)
    }

    #[test]
    fn the_conqueror_strikes_half_again_as_often_below_half_health() {
        let calm = conqueror_swings(&[0.6]);
        let furious = conqueror_swings(&[0.49]);
        assert!((19..=21).contains(&calm), "{calm} golpes calmo");
        assert!((29..=31).contains(&furious), "{furious} golpes furioso");
        assert_eq!(conqueror_swings(&[0.49, 0.9]), furious, "a fúria passou");
    }

    fn conqueror_walk(fraction: f32) -> f32 {
        let mut sim = Sim::new();
        let boss = spawn_wave_enemy(&mut sim, EnemySpec::boss(Boss::Conqueror), ARENA);
        left_with(&mut sim, boss, fraction);
        sim.step();
        let from = sim.pos(boss);
        sim.walk_to(boss, from + Vec2::X * 10.0 * TILE);
        sim.run_secs(1.0);
        sim.pos(boss).distance(from)
    }

    #[test]
    fn the_furious_conqueror_walks_thirty_percent_faster() {
        let ratio = conqueror_walk(0.4) / conqueror_walk(1.0);
        assert!((ratio - 1.3).abs() < 0.03, "{ratio}");
    }

    fn sturdy_troop(sim: &mut Sim, kind: UnitKind, tile: IVec2) -> Entity {
        let troop = sim.spawn_player(kind, tile);
        sim.edit::<Health>(troop, |health| *health = Health::full(HUGE));
        troop
    }

    fn huntress_facing(troops: &[(UnitKind, i32)]) -> (Sim, Entity, Vec<Entity>) {
        let mut sim = still_sim();
        sim.spawn_castle();
        let boss = spawn_wave_enemy(&mut sim, EnemySpec::boss(Boss::Huntress), ARENA);
        let troops = troops
            .iter()
            .map(|(kind, gap)| sturdy_troop(&mut sim, *kind, ARENA - IVec2::X * *gap))
            .collect();
        sim.run_secs(0.5);
        (sim, boss, troops)
    }

    #[test]
    fn the_huntress_prefers_archers_and_monks_to_closer_front_liners() {
        for prey in [UnitKind::Archer, UnitKind::Monk] {
            let lineup = [(UnitKind::Warrior, 1), (UnitKind::Lancer, 2), (prey, 4)];
            let (mut sim, boss, troops) = huntress_facing(&lineup);
            assert_eq!(sim.get::<Target>(boss).0, troops[2]);
            sim.edit::<Health>(troops[2], |health| health.current = 0.0);
            sim.run_secs(0.5);
            assert_eq!(sim.get::<Target>(boss).0, troops[0]);
            let recruit = sturdy_troop(&mut sim, prey, ARENA - IVec2::X * 5);
            sim.run_secs(0.5);
            assert_eq!(sim.get::<Target>(boss).0, recruit, "largou a Retaguarda");
        }
    }

    #[test]
    fn the_huntress_leaves_the_castle_alone_while_a_troop_stands() {
        let mut sim = Sim::new();
        let castle = sim.spawn_castle();
        let gates = IVec2::new(10, 10);
        let boss = spawn_wave_enemy(&mut sim, EnemySpec::boss(Boss::Huntress), gates);
        let troop = sturdy_troop(&mut sim, UnitKind::Warrior, IVec2::new(24, 10));
        sim.world_mut().entity_mut(troop).insert(DamageScale(0.0));
        sim.run_secs(6.0);
        assert_eq!(loss(&sim, castle), 0.0);
        assert!(loss(&sim, troop) > 0.0);
        sim.edit::<Health>(troop, |health| health.current = 0.0);
        assert!(sim.run_until(20.0, |sim| loss(sim, castle) > 0.0));
        assert!(sim.is_alive(boss));
    }

    #[test]
    fn the_arrow_of_the_huntress_hurts_everyone_around_the_target() {
        let (mut sim, boss, troops) = huntress_facing(&[
            (UnitKind::Archer, 4),
            (UnitKind::Warrior, 3),
            (UnitKind::Warrior, 2),
        ]);
        sim.world_mut().entity_mut(boss).insert(DamageScale(4.0));
        let before: Vec<f32> = troops.iter().map(|troop| loss(&sim, *troop)).collect();
        assert!(sim.run_until(4.0, |sim| loss(sim, troops[0]) > before[0]));
        sim.step();
        let hurt: Vec<f32> = troops.iter().map(|troop| loss(&sim, *troop)).collect();
        assert!(hurt[0] > 0.0);
        assert_eq!(hurt[0], hurt[1]);
        assert_eq!(hurt[2], 0.0);
    }

    fn volley_on(
        neighbor: impl FnOnce(&mut Sim, Entity),
        bystander: Option<i32>,
    ) -> (Sim, Entity, Entity, Option<Entity>) {
        let (mut sim, boss, troops) =
            huntress_facing(&[(UnitKind::Archer, 4), (UnitKind::Warrior, 3)]);
        for troop in &troops {
            sim.world_mut().entity_mut(*troop).insert(DamageScale(0.0));
            left_with(&mut sim, *troop, 1.0);
        }
        let bystander = bystander.map(|gap| {
            let at = ARENA - IVec2::X * gap + IVec2::Y;
            let regular = EnemySpec::regular(UnitKind::Monk);
            spawn_wave_enemy(&mut sim, regular, at)
        });
        neighbor(&mut sim, troops[1]);
        sim.world_mut().entity_mut(boss).insert(DamageScale(4.0));
        assert!(sim.run_until(4.0, |sim| loss(sim, troops[0]) > 0.0));
        sim.step();
        (sim, troops[0], troops[1], bystander)
    }

    #[test]
    fn the_blast_of_the_huntress_hits_the_shield_of_a_neighbor_before_its_health() {
        let shielded = |sim: &mut Sim, troop: Entity| {
            sim.edit::<Shield>(troop, |shield| shield.amount = 10_000.0);
        };
        let (sim, target, neighbor, _) = volley_on(shielded, None);
        assert_eq!(loss(&sim, neighbor), 0.0);
        let absorbed = sim.get::<Shield>(neighbor).absorbed;
        assert_eq!(absorbed, loss(&sim, target));
    }

    #[test]
    fn the_blast_of_the_huntress_is_blocked_by_a_shieldbearer_neighbor() {
        let blocking = |sim: &mut Sim, troop: Entity| {
            sim.world_mut().entity_mut(troop).insert(DamageBlock(0.4));
        };
        let (sim, target, neighbor, _) = volley_on(blocking, None);
        let ratio = loss(&sim, neighbor) / loss(&sim, target);
        assert!((ratio - 0.6).abs() < 1e-3, "{ratio}");
    }

    #[test]
    fn a_shield_broken_by_the_blast_of_the_huntress_triggers_retribution() {
        let fragile = |sim: &mut Sim, troop: Entity| {
            sim.world_mut()
                .insert_resource(Decrees::with(&[Decree::Retribution]));
            sim.edit::<Shield>(troop, |shield| shield.amount = 5.0);
        };
        let (mut sim, target, neighbor, bystander) = volley_on(fragile, Some(3));
        assert!((loss(&sim, target) - loss(&sim, neighbor) - 5.0).abs() < 0.1);
        sim.step();
        assert_eq!(loss(&sim, bystander.expect("inimigo vizinho")), 5.0);
    }

    #[test]
    fn only_the_huntress_is_no_besieger() {
        for boss in Boss::ALL {
            let common = boss.role() == Role::Common;
            assert_eq!(common, boss == Boss::Huntress);
        }
    }

    fn loss(sim: &Sim, unit: Entity) -> f32 {
        let health = sim.get::<Health>(unit);
        health.max - health.current
    }

    #[test]
    fn the_escort_counts_only_alive_near_and_when_it_is_not_a_boss() {
        let warrior = EnemySpec::regular(UnitKind::Warrior);
        let alive = Health::full(10.0);
        let dead = Health {
            current: 0.0,
            max: 10.0,
        };
        let near = Vec2::new(3.0, 0.0);
        let escorted = |spec, health, at| has_escort_near(Vec2::ZERO, [(spec, health, at)], 3.0);
        assert!(escorted(warrior, alive, near));
        assert!(!escorted(warrior, alive, Vec2::new(3.1, 0.0)));
        assert!(!escorted(warrior, dead, near));
        assert!(!escorted(
            EnemySpec::boss(Boss::Guardian),
            alive,
            Vec2::ZERO
        ));
        assert!(!has_escort_near(Vec2::ZERO, [], 3.0));
    }

    fn guardian_with_escort_at(gap: i32) -> (Sim, Entity, Entity) {
        let mut sim = still_sim();
        let boss = spawn_wave_enemy(&mut sim, EnemySpec::boss(Boss::Guardian), ARENA);
        let escort = spawn_wave_enemy(
            &mut sim,
            EnemySpec::regular(UnitKind::Warrior),
            ARENA + IVec2::X * gap,
        );
        sim.step();
        sim.step();
        (sim, boss, escort)
    }

    fn strike(sim: &mut Sim, target: Entity) -> f32 {
        let before = loss(sim, target);
        let attacker = sim.world_mut().spawn_empty().id();
        sim.world_mut().write_message(Strike {
            attacker,
            target,
            damage: 100.0,
        });
        sim.step();
        loss(sim, target) - before
    }

    #[test]
    fn the_guardian_takes_half_damage_only_with_the_escort_within_three_tiles() {
        let (mut sim, boss, escort) = guardian_with_escort_at(3);
        assert_eq!(strike(&mut sim, boss), 50.0);
        assert_eq!(strike(&mut sim, escort), 100.0);
        let far = tile_center(ARENA + IVec2::X * 4);
        sim.edit::<Transform>(escort, |at| at.translation = far.extend(0.0));
        sim.step();
        assert_eq!(strike(&mut sim, boss), 100.0);
        let near = tile_center(ARENA + IVec2::X * 2);
        sim.edit::<Transform>(escort, |at| at.translation = near.extend(0.0));
        sim.step();
        assert_eq!(strike(&mut sim, boss), 50.0);
        sim.edit::<Health>(escort, |health| health.current = 0.0);
        sim.step();
        sim.step();
        assert_eq!(strike(&mut sim, boss), 100.0);
    }

    fn power_loss(card: CardId, gap: i32) -> f32 {
        let (mut sim, boss, _) = guardian_with_escort_at(gap);
        let slots = sim.resource::<Balance>().cards.max_power_slots;
        sim.world_mut()
            .resource_mut::<PlayerCards>()
            .collection
            .take_power(card, slots);
        sim.step();
        sim.world_mut().write_message(UsePower {
            slot: 0,
            target: Some(tile_center(ARENA)),
        });
        sim.run_secs(2.0);
        loss(&sim, boss)
    }

    #[test]
    fn powers_also_lose_half_against_the_escorted_guardian() {
        for card in [CardId::ArrowRain, CardId::Explosion, CardId::Wildfire] {
            let alone = power_loss(card, 6);
            let escorted = power_loss(card, 2);
            assert!(alone > 0.0);
            assert!((escorted * 2.0 - alone).abs() < 0.1, "{card:?}");
        }
    }

    #[test]
    fn blasts_of_the_troops_also_lose_half_against_the_escorted_guardian() {
        for (gap, expected) in [(2, 50.0), (6, 100.0)] {
            let (mut sim, boss, _) = guardian_with_escort_at(gap);
            let limits = sim.resource::<Balance>().limits;
            sim.world_mut().resource_mut::<DeathTriggerQueue>().push(
                DeathTrigger::Explosion {
                    at: tile_center(ARENA),
                    damage: 100.0,
                    radius: TILE,
                    target: Team::Enemy,
                    origin: None,
                },
                &limits,
            );
            sim.run_secs(0.2);
            assert_eq!(loss(&sim, boss), expected);
        }
    }

    fn wave(sim: &mut Sim) -> Vec<(Entity, WaveEnemy)> {
        sim.world_mut()
            .query::<(Entity, &WaveEnemy)>()
            .iter(sim.world())
            .map(|(entity, enemy)| (entity, *enemy))
            .collect()
    }

    fn battle_against(boss: Boss, survivor: Option<Health>) -> (Sim, Entity) {
        let mut sim = Sim::new();
        sim.spawn_castle();
        sim.world_mut().resource_mut::<RoundState>().round = 15;
        let mut bosses = sim.world_mut().resource_mut::<BossHistory>();
        bosses.current = Some(boss);
        bosses.survivor = survivor;
        sim.start_rounds();
        sim.hold_the_line();
        sim.world_mut().write_message(StartBattle);
        assert!(sim.run_until(5.0, |sim| !wave(sim).is_empty()));
        sim.step();
        let lead = wave(&mut sim)
            .into_iter()
            .find(|(_, enemy)| enemy.spec.boss == Some(boss))
            .expect("Onda sem o Chefe anunciado");
        (sim, lead.0)
    }

    #[test]
    fn a_rematch_below_half_health_starts_furious() {
        let half = |current| {
            Some(Health {
                current,
                max: 4000.0,
            })
        };
        for (survivor, furious) in [(None, false), (half(3000.0), false), (half(1500.0), true)] {
            let (sim, boss) = battle_against(Boss::Conqueror, survivor);
            assert_eq!(sim.has::<Furious>(boss), furious, "{survivor:?}");
        }
    }

    #[test]
    fn the_same_seed_brings_the_same_announced_boss_to_the_battle() {
        let meet = || {
            let mut sim = Sim::new();
            sim.world_mut().resource_mut::<RoundState>().round = 12;
            sim.start_rounds();
            let announced = sim.resource::<BossHistory>().current;
            sim.world_mut().resource_mut::<RoundState>().round = 15;
            sim.world_mut()
                .run_system_cached(crate::rounds::begin_planning)
                .unwrap();
            let plan = sim.resource::<WaveSchedule>().plan.unwrap();
            assert!(announced.is_some());
            assert_eq!(plan.enemies[0].boss, announced);
            announced
        };
        assert_eq!(meet(), meet());
    }

    #[test]
    fn the_escort_flees_without_fighting_or_paying_when_the_boss_falls() {
        let (mut sim, boss) = battle_against(Boss::Guardian, None);
        assert!(sim.run_until(12.0, |sim| !sim.resource::<BattleStage>().is_forming()));
        let escort: Vec<Entity> = wave(&mut sim)
            .into_iter()
            .map(|(entity, _)| entity)
            .filter(|entity| *entity != boss)
            .collect();
        assert!(!escort.is_empty());
        let camp = tile_center(ARENA);
        for (index, enemy) in escort.iter().enumerate() {
            let at = camp + Vec2::new(0.0, (index % 5) as f32 * TILE);
            sim.edit::<Transform>(*enemy, |t| t.translation = at.extend(0.0));
        }
        sim.edit::<Health>(boss, |health| health.current = 0.0);
        sim.step();
        let troop = sim.spawn_player(UnitKind::Warrior, ARENA);
        sim.world_mut().entity_mut(troop).insert(DamageScale(1e6));
        sim.edit::<Health>(troop, |health| *health = Health::full(HUGE));
        let gold = sim.resource::<Treasury>().gold;
        let kills = sim.resource::<RunStats>().enemies_killed;
        let unhurt = sim.get::<Health>(troop).current;
        let started: Vec<Vec2> = escort.iter().map(|enemy| sim.pos(*enemy)).collect();
        sim.run_secs(0.8);
        assert_eq!(
            *sim.world().resource::<State<RunPhase>>().get(),
            RunPhase::Battle
        );
        for (enemy, from) in escort.iter().zip(started) {
            assert!(sim.is_alive(*enemy));
            assert!(sim.pos(*enemy).x > from.x + TILE, "não fugiu");
        }
        assert!(sim.run_until(1.0, |sim| wave(sim).is_empty()));
        assert_eq!(sim.get::<Health>(troop).current, unhurt);
        assert_eq!(sim.resource::<Treasury>().gold, gold);
        assert_eq!(sim.resource::<RunStats>().enemies_killed, kills);
        assert_eq!(sim.count::<Unit>(), 2);
    }
}
