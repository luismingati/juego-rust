use bevy::prelude::*;

use crate::board::doctrines::{Doctrine, Milestone, followers};
use crate::board::exposure::Muster;
use crate::board::specializations::living_health_share;
use crate::core::balance::Balance;
use crate::game::GameSet;
use crate::rounds::WaveEnemy;
use crate::units::UnitKind;
use crate::units::burning::Burning;
use crate::units::combat::{Strike, despawn_dead};
use crate::units::damage::{Defenses, HitLedger};
use crate::units::damage_guard::{Attackers, DamageSource};
use crate::units::decree_effects::{DeathTrigger, DeathTriggerQueue, Ember};
use crate::units::kills::{EnemyKilled, KillCredit, credit_kills};
use crate::world::map::TILE;

pub struct ArcheryDoctrinesPlugin;

impl Plugin for ArcheryDoctrinesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            scatter_embers
                .in_set(GameSet::Cleanup)
                .after(credit_kills)
                .before(despawn_dead),
        );
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArcheryDoctrineBalance {
    pub ember_targets: Milestone<usize>,
    pub ember_reach: f32,
    pub furnace_exposure: Milestone<f32>,
    pub ricochet_bounces: Milestone<u32>,
    pub ricochet_reach: f32,
    pub heavy_tip_growth: Milestone<f32>,
    pub prize_kills: Milestone<u32>,
    pub prize_factor: u32,
    pub clean_kill_share: Milestone<f32>,
}

impl Default for ArcheryDoctrineBalance {
    fn default() -> Self {
        Self {
            ember_targets: Milestone::new(1, 3),
            ember_reach: 2.5 * TILE,
            furnace_exposure: Milestone::new(0.25, 0.5),
            ricochet_bounces: Milestone::new(1, 3),
            ricochet_reach: 4.0 * TILE,
            heavy_tip_growth: Milestone::new(0.2, 0.4),
            prize_kills: Milestone::new(1, 3),
            prize_factor: 3,
            clean_kill_share: Milestone::new(0.15, 0.3),
        }
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Ricochet {
    pub bounces: u32,
    pub reach: f32,
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct HeavyTip(pub f32);

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct PrizeHunter {
    pub kills_left: u32,
    pub factor: u32,
}

impl PrizeHunter {
    pub fn claim(&mut self) -> u32 {
        if self.kills_left == 0 {
            return 1;
        }
        self.kills_left -= 1;
        self.factor
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct CleanKill(pub f32);

pub fn equip_archery_doctrine(
    archer: &mut EntityCommands,
    doctrine: Doctrine,
    apex: bool,
    balance: &Balance,
) {
    let balance = &balance.board.doctrines.archery;
    match doctrine {
        Doctrine::Ricochet => {
            archer.insert(Ricochet {
                bounces: balance.ricochet_bounces.at(apex),
                reach: balance.ricochet_reach,
            });
        }
        Doctrine::HeavyTip => {
            archer.insert(HeavyTip(balance.heavy_tip_growth.at(apex)));
        }
        Doctrine::PrizeHunt => {
            archer.insert(PrizeHunter {
                kills_left: balance.prize_kills.at(apex),
                factor: balance.prize_factor,
            });
        }
        Doctrine::CleanKill => {
            archer.insert(CleanKill(balance.clean_kill_share.at(apex)));
        }
        _ => {}
    }
}

pub fn tip_damage(damage: f32, crossed_before: i32, tip: Option<&HeavyTip>) -> f32 {
    let growth = tip.map_or(0.0, |tip| tip.0);
    damage * (1.0 + growth).powi(crossed_before)
}

fn scatter_embers(
    muster: Muster,
    mut kills: MessageReader<EnemyKilled>,
    burning: Query<(), With<Burning>>,
    mut queue: ResMut<DeathTriggerQueue>,
) {
    let doctrines = &muster.balance.board.doctrines.archery;
    let fire = muster.balance.constructions.specializations.fire_damage;
    for kill in kills.read().filter(|kill| burning.contains(kill.enemy)) {
        for (lot, apex) in followers(&muster.board, Doctrine::Ember) {
            let Some(arrow) = muster.troop_damage(lot) else {
                continue;
            };
            let ember = Ember {
                damage: arrow * fire,
                reach: doctrines.ember_reach,
                targets: doctrines.ember_targets.at(apex),
                credit: KillCredit::Squad(lot),
                source: DamageSource::Unit(UnitKind::Archer),
            };
            let trigger = DeathTrigger::Ember {
                at: kill.position,
                ember,
            };
            queue.push_linked(trigger, Some(kill.chain), &muster.balance.limits);
        }
    }
}

pub fn finish_the_weak(
    mut strikes: MessageReader<Strike>,
    marksmen: Query<&CleanKill>,
    attackers: Attackers,
    mut victims: Query<(Defenses, Option<&WaveEnemy>)>,
    mut ledger: HitLedger,
) {
    for strike in strikes.read() {
        let Ok(CleanKill(share)) = marksmen.get(strike.attacker) else {
            continue;
        };
        let Ok((mut defenses, enemy)) = victims.get_mut(strike.target) else {
            continue;
        };
        let boss = enemy.is_some_and(|enemy| enemy.spec.is_boss());
        if !boss && living_health_share(*defenses.health).is_some_and(|left| left < *share) {
            let origin = attackers.origin(strike.attacker);
            defenses.finish(strike.target, origin, &mut ledger);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::Construction;
    use crate::board::doctrine_drill::{
        LOT, drill, drill_battle, first_loss, foes, following, idle_foe, left_with, lost, recruit,
        sturdy_foe, tire, undecided, wave_foe,
    };
    use crate::core::sim::Sim;
    use crate::economy::Treasury;
    use crate::economy::Treasury;
    use crate::meta::loadout::RunLoadout;
    use crate::meta::trials::Trial;
    use crate::rounds::bosses::Boss;
    use crate::rounds::waves::{EnemySpec, gold_for_kill};
    use crate::units::combat::{Health, LastAttacker};
    use crate::units::damage::Vulnerability;
    use crate::units::decree_effects::DeathTriggerStats;
    use bevy::ecs::message::Messages;

    const ARCHER: IVec2 = IVec2::new(10, 10);
    const TARGET: IVec2 = IVec2::new(14, 10);
    const BESIDE: IVec2 = IVec2::new(14, 12);

    fn arrow(sim: &Sim, construction: Construction) -> f32 {
        let balance = sim.resource::<Balance>();
        let rank = crate::board::levels::troop_rank(construction.level, &balance.constructions);
        balance.archer_combat.damage * rank.damage
    }

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.05
    }

    fn ablaze(sim: &mut Sim, enemy: Entity) {
        let mark = sim.resource::<Balance>().burning.mark();
        sim.world_mut().entity_mut(enemy).insert(mark);
    }

    fn slay(sim: &mut Sim, enemy: Entity) {
        left_with(sim, enemy, 0.0);
        sim.step();
        sim.step();
    }

    #[test]
    fn the_heavy_tip_grows_with_each_enemy_crossed() {
        let tip = HeavyTip(0.2);
        assert!(close(tip_damage(10.0, 1, Some(&tip)), 12.0));
        assert!(close(tip_damage(10.0, 2, Some(&tip)), 14.4));
        assert_eq!(tip_damage(10.0, 2, None), 10.0);
    }

    #[test]
    fn the_prize_is_paid_only_for_the_first_kills() {
        let mut hunter = PrizeHunter {
            kills_left: 2,
            factor: 3,
        };
        assert_eq!([(); 3].map(|()| hunter.claim()), [3, 3, 1]);
    }

    fn scorched_by_an_ember(apex: bool) -> Vec<f32> {
        let mut sim = drill(following(Doctrine::Ember, apex));
        let dying = sturdy_foe(&mut sim, TARGET);
        let around = [(15, 10), (14, 11), (13, 10), (14, 9)]
            .map(|(x, y)| sturdy_foe(&mut sim, IVec2::new(x, y)));
        ablaze(&mut sim, dying);
        slay(&mut sim, dying);
        around
            .into_iter()
            .filter(|foe| sim.has::<Burning>(*foe))
            .map(|foe| lost(&sim, foe))
            .collect()
    }

    #[test]
    fn who_dies_in_flames_passes_the_fire_of_the_arrow_on() {
        for (apex, expected) in [(false, 1), (true, 3)] {
            let construction = following(Doctrine::Ember, apex);
            let sim = drill(construction);
            let fire = sim
                .resource::<Balance>()
                .constructions
                .specializations
                .fire_damage;
            let wounds = scorched_by_an_ember(apex);
            assert_eq!(wounds.len(), expected);
            for wound in wounds {
                assert!(close(wound, arrow(&sim, construction) * fire), "{wound}");
            }
        }
    }

    #[test]
    fn an_ember_needs_the_flames_and_credits_its_archery() {
        let mut sim = drill(following(Doctrine::Ember, false));
        let cold = sturdy_foe(&mut sim, TARGET);
        let near = idle_foe(&mut sim, UnitKind::Warrior, IVec2::new(15, 10));
        left_with(&mut sim, near, 1.0);
        slay(&mut sim, cold);
        assert!(sim.is_alive(near));
        let hot = sturdy_foe(&mut sim, TARGET);
        ablaze(&mut sim, hot);
        left_with(&mut sim, hot, 0.0);
        let mut kills = Vec::new();
        let mut cursor = sim
            .world()
            .resource::<Messages<EnemyKilled>>()
            .get_cursor_current();
        for _ in 0..4 {
            sim.step();
            let messages = sim.world().resource::<Messages<EnemyKilled>>();
            kills.extend(cursor.read(messages).map(|kill| (kill.enemy, kill.credit)));
        }
        assert!(kills.contains(&(near, KillCredit::Squad(LOT))), "{kills:?}");
    }

    #[test]
    fn a_long_chain_of_embers_respects_the_cap_of_reactions_per_step() {
        let mut sim = drill(following(Doctrine::Ember, true));
        for x in 0..12 {
            for y in 0..5 {
                let foe = idle_foe(&mut sim, UnitKind::Warrior, IVec2::new(4 + x, 8 + y));
                ablaze(&mut sim, foe);
                left_with(&mut sim, foe, if x == 0 { 0.0 } else { 1.0 });
            }
        }
        sim.run_secs(3.0);
        let stats = sim.resource::<DeathTriggerStats>();
        let limits = sim.resource::<Balance>().limits;
        assert!(stats.fired > 10, "{stats:?}");
        assert!(stats.peak_per_step <= limits.max_death_triggers_per_step);
    }

    #[test]
    fn an_exhausted_enemy_in_flames_spreads_nothing() {
        let wave = [EnemySpec::regular(UnitKind::Monk); 6];
        let mut sim = drill_battle(following(Doctrine::Ember, true), &wave);
        let enemies = foes(&mut sim);
        assert_eq!(enemies.len(), wave.len());
        for foe in &enemies {
            sim.world_mut()
                .entity_mut(*foe)
                .insert(Burning { remaining: 60.0 });
        }
        tire(&mut sim);
        left_with(&mut sim, enemies[0], 0.01);
        assert!(sim.run_until(3.0, |sim| !sim.is_alive(enemies[0])));
        sim.step();
        assert_eq!(sim.resource::<DeathTriggerStats>().fired, 0);
    }

    #[test]
    fn the_furnace_opens_whoever_burns_to_every_source() {
        for (apex, factor) in [(false, 1.25), (true, 1.5)] {
            let mut sim = drill(following(Doctrine::Furnace, apex));
            let burning = sturdy_foe(&mut sim, TARGET);
            let cold = sturdy_foe(&mut sim, BESIDE);
            ablaze(&mut sim, burning);
            sim.step();
            assert_eq!(sim.get::<Vulnerability>(burning), Vulnerability(factor));
            assert!(!sim.has::<Vulnerability>(cold));
            sim.run_secs(5.0);
            assert!(!sim.has::<Burning>(burning));
            assert!(!sim.has::<Vulnerability>(burning));
        }
    }

    #[test]
    fn the_flames_alone_change_no_damage() {
        let mut sim = drill(undecided(following(Doctrine::Furnace, false)));
        let burning = sturdy_foe(&mut sim, TARGET);
        ablaze(&mut sim, burning);
        sim.run_secs(1.0);
        assert!(sim.has::<Burning>(burning));
        assert!(!sim.has::<Vulnerability>(burning));
        assert_eq!(lost(&sim, burning), 0.0);
    }

    fn shot_past(doctrine: Option<Doctrine>, apex: bool, others: &[IVec2]) -> (f32, Vec<f32>) {
        let base = following(doctrine.unwrap_or(Doctrine::Ricochet), apex);
        let construction = Construction { doctrine, ..base };
        let mut sim = drill(construction);
        recruit(&mut sim, UnitKind::Archer, ARCHER);
        let target = sturdy_foe(&mut sim, TARGET);
        let others: Vec<Entity> = others
            .iter()
            .map(|tile| sturdy_foe(&mut sim, *tile))
            .collect();
        first_loss(&mut sim, target);
        sim.step();
        let wounds = others.iter().map(|foe| lost(&sim, *foe)).collect();
        (lost(&sim, target), wounds)
    }

    #[test]
    fn the_ricochet_comes_back_to_the_nearest_enemy() {
        let (plain, untouched) = shot_past(None, false, &[BESIDE]);
        assert_eq!(untouched, vec![0.0]);
        let (_, hurt) = shot_past(Some(Doctrine::Ricochet), false, &[BESIDE]);
        let share = Balance::default()
            .constructions
            .specializations
            .pierce_damage;
        assert!(close(hurt[0], plain * share), "{hurt:?} vs {plain}");
    }

    #[test]
    fn at_the_apex_the_arrow_bounces_three_times() {
        let far = [BESIDE, IVec2::new(14, 14), IVec2::new(14, 16)];
        let (_, once) = shot_past(Some(Doctrine::Ricochet), false, &far);
        assert_eq!(once.iter().filter(|wound| **wound > 0.0).count(), 1);
        let (_, thrice) = shot_past(Some(Doctrine::Ricochet), true, &far);
        assert!(thrice.iter().sum::<f32>() > 1.5 * once[0], "{thrice:?}");
    }

    #[test]
    fn the_ricochet_of_a_lone_target_finds_nobody() {
        let (plain, _) = shot_past(None, true, &[]);
        let (alone, _) = shot_past(Some(Doctrine::Ricochet), true, &[]);
        assert_eq!(plain, alone);
    }

    #[test]
    fn the_heavy_tip_hits_harder_the_further_it_goes() {
        let line = [IVec2::new(15, 10), IVec2::new(16, 10)];
        let (first, plain) = shot_past(None, false, &line);
        assert!(close(plain[0], plain[1]));
        let (_, heavy) = shot_past(Some(Doctrine::HeavyTip), false, &line);
        assert!(close(heavy[0], plain[0] * 1.2), "{heavy:?} vs {plain:?}");
        assert!(close(heavy[1], plain[0] * 1.44));
        let (apex_first, apex) = shot_past(Some(Doctrine::HeavyTip), true, &line);
        assert!(close(apex[1] / apex_first, plain[0] / first * 1.96));
    }

    fn gold_from_kills(construction: Construction, kills: u32) -> Vec<u32> {
        let mut sim = drill(construction);
        let archer = recruit(&mut sim, UnitKind::Archer, ARCHER);
        sim.step();
        (0..kills)
            .map(|_| {
                let before = sim.resource::<Treasury>().gold;
                let spec = EnemySpec::regular(UnitKind::Warrior);
                let foe = wave_foe(&mut sim, spec, IVec2::new(20, 16));
                sim.world_mut().entity_mut(foe).insert(LastAttacker(archer));
                left_with(&mut sim, foe, 0.0);
                sim.step();
                sim.resource::<Treasury>().gold - before
            })
            .collect()
    }

    #[test]
    fn the_first_kills_of_each_archer_pay_triple() {
        let balance = Balance::default();
        let hunt = balance.constructions.specializations.hunting_arrows_gold;
        let plain = gold_for_kill(balance.waves.warrior.points, &balance.waves) + hunt;
        let base = following(Doctrine::PrizeHunt, false);
        assert_eq!(gold_from_kills(undecided(base), 2), vec![plain; 2]);
        assert_eq!(gold_from_kills(base, 2), vec![3 * plain, plain]);
        let apex = following(Doctrine::PrizeHunt, true);
        let triple = 3 * plain;
        assert_eq!(
            gold_from_kills(apex, 4),
            vec![triple, triple, triple, plain]
        );
    }

    fn survives_a_hit(spec: EnemySpec, share_left: f32, apex: bool) -> bool {
        let mut sim = drill(following(Doctrine::CleanKill, apex));
        recruit(&mut sim, UnitKind::Archer, ARCHER);
        let foe = wave_foe(&mut sim, spec, TARGET);
        sim.edit::<Health>(foe, |health| {
            *health = Health {
                current: 10_000.0 * share_left,
                max: 10_000.0,
            };
        });
        sim.run_secs(3.0);
        sim.is_alive(foe)
    }

    #[test]
    fn the_clean_kill_finishes_the_weak_but_never_the_boss() {
        let common = EnemySpec::regular(UnitKind::Warrior);
        assert!(survives_a_hit(common, 0.2, false));
        assert!(!survives_a_hit(common, 0.14, false));
        assert!(!survives_a_hit(common, 0.28, true));
        assert!(survives_a_hit(common, 0.35, true));
        assert!(survives_a_hit(EnemySpec::boss(Boss::Conqueror), 0.1, true));
    }

    #[test]
    fn under_the_weight_of_gold_the_clean_kill_takes_only_the_limit() {
        let mut sim = drill(following(Doctrine::CleanKill, true));
        sim.world_mut().resource_mut::<RunLoadout>().trial = Some(Trial::GoldWeight);
        sim.world_mut().resource_mut::<Treasury>().gold = 50;
        recruit(&mut sim, UnitKind::Archer, ARCHER);
        let foe = wave_foe(&mut sim, EnemySpec::regular(UnitKind::Warrior), TARGET);
        sim.edit::<Health>(foe, |health| {
            *health = Health {
                current: 2_000.0,
                max: 10_000.0,
            };
        });
        let wounded = |sim: &Sim| sim.get::<Health>(foe).current;
        assert!(sim.run_until(8.0, |sim| wounded(sim) < 2_000.0));
        assert!(wounded(&sim) >= 1_900.0);
    }

    #[test]
    fn fire_arrows_leave_the_target_and_who_is_around_in_flames() {
        let mut sim = drill(undecided(following(Doctrine::Ember, false)));
        recruit(&mut sim, UnitKind::Archer, ARCHER);
        let target = sturdy_foe(&mut sim, TARGET);
        let beside = sturdy_foe(&mut sim, IVec2::new(14, 11));
        let far = sturdy_foe(&mut sim, IVec2::new(14, 15));
        first_loss(&mut sim, target);
        sim.step();
        assert!(sim.has::<Burning>(target) && sim.has::<Burning>(beside));
        assert!(!sim.has::<Burning>(far));
    }
}
