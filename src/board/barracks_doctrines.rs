use bevy::prelude::*;

use crate::board::doctrines::{Doctrine, Milestone};
use crate::board::influence::revive_fallen_troops;
use crate::board::legendaries::{reflect_hits, strike_back};
use crate::board::specializations::DamageBlock;
use crate::core::balance::Balance;
use crate::game::GameSet;
use crate::units::combat::{CombatStep, Health, Strike, StrikeLanded};
use crate::units::damage::{Armor, Defenses, Hit, HitLedger, Vulnerability};
use crate::units::damage_guard::{ArrowGuard, Attackers};
use crate::units::shield::{Shield, queue_retributions};
use crate::units::spatial::{SpatialGrid, rebuild_spatial_grid};
use crate::units::troops::TroopHealing;
use crate::units::{Team, Unit, UnitKind};
use crate::world::map::TILE;

pub struct BarracksDoctrinesPlugin;

impl Plugin for BarracksDoctrinesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            close_ranks.in_set(GameSet::Ai).after(rebuild_spatial_grid),
        )
        .add_systems(
            FixedUpdate,
            (return_blocked_hits, drink_blood)
                .chain()
                .in_set(GameSet::Combat)
                .after(CombatStep::Apply)
                .after(reflect_hits)
                .before(queue_retributions),
        )
        .add_systems(
            FixedUpdate,
            hold_the_last_breath
                .in_set(GameSet::Cleanup)
                .before(revive_fallen_troops),
        );
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BarracksDoctrineBalance {
    pub rampart_factor: Milestone<f32>,
    pub rampart_reach: f32,
    pub rampart_cap: f32,
    pub riposte_factor: Milestone<f32>,
    pub blood_share: Milestone<f32>,
    pub last_breath_secs: Milestone<f32>,
    pub taunt_radius: Milestone<f32>,
    pub oath_reduction: Milestone<f32>,
}

impl Default for BarracksDoctrineBalance {
    fn default() -> Self {
        Self {
            rampart_factor: Milestone::new(2.0, 3.0),
            rampart_reach: 1.25 * TILE,
            rampart_cap: 0.9,
            riposte_factor: Milestone::new(1.0, 2.0),
            blood_share: Milestone::new(0.1, 0.25),
            last_breath_secs: Milestone::new(3.0, 6.0),
            taunt_radius: Milestone::new(2.0 * TILE, 4.0 * TILE),
            oath_reduction: Milestone::new(0.2, 0.4),
        }
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Rampart {
    pub alone: f32,
    pub together: f32,
    pub reach: f32,
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Riposte(pub f32);

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct BloodDrinker(pub f32);

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct LastBreath {
    pub secs: f32,
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Gasping {
    pub remaining: f32,
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Taunt {
    pub radius: f32,
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Oath {
    pub reduction: f32,
}

pub fn rampart_block(block: f32, factor: f32, cap: f32) -> f32 {
    (block * factor).min(cap).max(block)
}

pub fn equip_barracks_doctrine(
    warrior: &mut EntityCommands,
    doctrine: Doctrine,
    apex: bool,
    balance: &Balance,
) {
    let shield_block = balance.constructions.specializations.shield_block;
    let balance = &balance.board.doctrines.barracks;
    match doctrine {
        Doctrine::Rampart => {
            warrior.insert(Rampart {
                alone: shield_block,
                together: rampart_block(
                    shield_block,
                    balance.rampart_factor.at(apex),
                    balance.rampart_cap,
                ),
                reach: balance.rampart_reach,
            });
        }
        Doctrine::Riposte => {
            warrior.insert(Riposte(balance.riposte_factor.at(apex)));
        }
        Doctrine::Thirst => {
            warrior.insert(BloodDrinker(balance.blood_share.at(apex)));
        }
        Doctrine::LastBreath => {
            warrior.insert(LastBreath {
                secs: balance.last_breath_secs.at(apex),
            });
        }
        Doctrine::Taunt => {
            warrior.insert(Taunt {
                radius: balance.taunt_radius.at(apex),
            });
        }
        Doctrine::Oath => {
            warrior.insert(Oath {
                reduction: balance.oath_reduction.at(apex),
            });
        }
        _ => {}
    }
}

fn close_ranks(
    spatial: Res<SpatialGrid>,
    mut shields: Query<(Entity, &Team, &Transform, &Rampart, &mut DamageBlock)>,
    kinds: Query<&UnitKind>,
) {
    for (entity, team, transform, rampart, mut block) in &mut shields {
        let accompanied = spatial
            .within(transform.translation.truncate(), rampart.reach)
            .iter()
            .any(|near| {
                near.entity != entity
                    && near.team == *team
                    && kinds.get(near.entity) == Ok(&UnitKind::Warrior)
            });
        let wanted = match accompanied {
            true => rampart.together,
            false => rampart.alone,
        };
        block.set_if_neq(DamageBlock(wanted));
    }
}

pub fn blocked_damage(hit: Hit, armor: Armor) -> f32 {
    let unblocked = hit.past_armor(Armor {
        block: None,
        ..armor
    });
    unblocked - hit.past_armor(armor)
}

fn return_blocked_hits(
    mut commands: Commands,
    mut strikes: MessageReader<Strike>,
    shields: Query<(
        &Riposte,
        &DamageBlock,
        Option<&ArrowGuard>,
        Option<&Vulnerability>,
    )>,
    sources: Attackers,
    mut attackers: Query<Defenses, With<Unit>>,
    mut ledger: HitLedger,
) {
    for strike in strikes.read() {
        let Ok((riposte, block, arrow_guard, vulnerability)) = shields.get(strike.target) else {
            continue;
        };
        let armor = Armor {
            vulnerability,
            guard: None,
            arrow_guard,
            block: Some(block),
        };
        let hit = sources.strike(strike.attacker, strike.damage);
        let back = blocked_damage(hit, armor) * riposte.0;
        strike_back(&mut commands, &mut attackers, &mut ledger, *strike, back);
    }
}

fn drink_blood(
    mut landed: MessageReader<StrikeLanded>,
    mut drinkers: Query<(&BloodDrinker, &Team, &mut Health, &mut Shield), Without<Gasping>>,
    healing: Res<TroopHealing>,
) {
    for hit in landed.read() {
        if let Ok((drinker, team, mut health, mut shield)) = drinkers.get_mut(hit.attacker)
            && !health.is_dead()
        {
            let healing = healing.of(*team);
            healing.mend(&mut health, &mut shield, hit.damage * drinker.0);
        }
    }
}

const THREAD_OF_LIFE: f32 = 0.001;

fn hold_the_last_breath(
    mut commands: Commands,
    time: Res<Time>,
    mut warriors: Query<(Entity, &LastBreath, &mut Health, Option<&mut Gasping>)>,
) {
    for (entity, breath, mut health, gasping) in &mut warriors {
        let Some(mut gasping) = gasping else {
            if health.is_dead() {
                health.current = THREAD_OF_LIFE;
                commands.entity(entity).insert(Gasping {
                    remaining: breath.secs,
                });
            }
            continue;
        };
        gasping.remaining -= time.delta_secs();
        if gasping.remaining > 0.0 {
            health.current = THREAD_OF_LIFE;
        } else {
            health.current = 0.0;
            commands.entity(entity).remove::<Gasping>();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::doctrine_drill::{
        LOT, drill, drill_with, first_loss, following, idle_foe, left_with, lost, recruit, sturdy,
        sturdy_foe, undecided, wave_foe,
    };
    use crate::cards::decrees::{Decree, Decrees};
    use crate::core::sim::Sim;
    use crate::rounds::bosses::Boss;
    use crate::rounds::waves::EnemySpec;
    use crate::units::combat::{DamageScale, Target};
    use crate::units::kills::{EnemyKilled, KillCredit};
    use crate::units::role::Role;
    use bevy::ecs::message::Messages;

    const WARRIOR: IVec2 = IVec2::new(10, 10);
    const BESIDE: IVec2 = IVec2::new(10, 11);
    const FOE: IVec2 = IVec2::new(11, 10);

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.05
    }

    fn blow_taken(doctrine: Doctrine, apex: bool, accompanied: bool) -> f32 {
        let mut sim = drill(following(doctrine, apex));
        let warrior = recruit(&mut sim, UnitKind::Warrior, WARRIOR);
        sim.step();
        sturdy(&mut sim, warrior);
        if accompanied {
            let other = recruit(&mut sim, UnitKind::Warrior, BESIDE);
            sim.step();
            sturdy(&mut sim, other);
        }
        let foe = sim.spawn_enemy(UnitKind::Warrior, FOE);
        sturdy(&mut sim, foe);
        sim.world_mut().entity_mut(foe).insert(Target(warrior));
        first_loss(&mut sim, warrior)
    }

    #[test]
    fn the_rampart_multiplies_the_block_up_to_its_cap() {
        assert!(close(rampart_block(0.4, 2.0, 0.9), 0.8));
        assert!(close(rampart_block(0.4, 3.0, 0.9), 0.9));
        assert!(close(rampart_block(0.95, 3.0, 0.9), 0.95));
    }

    #[test]
    fn a_shieldbearer_beside_another_warrior_blocks_double() {
        let alone = blow_taken(Doctrine::Rampart, false, false);
        let together = blow_taken(Doctrine::Rampart, false, true);
        assert!(close(together, alone * 0.2 / 0.6), "{together} vs {alone}");
        let apex = blow_taken(Doctrine::Rampart, true, true);
        assert!(close(apex, alone * 0.1 / 0.6), "{apex} vs {alone}");
    }

    fn returned(apex: Option<bool>) -> (f32, f32) {
        let base = following(Doctrine::Riposte, apex.unwrap_or(false));
        let construction = match apex {
            Some(_) => base,
            None => undecided(base),
        };
        let mut sim = drill(construction);
        let warrior = recruit(&mut sim, UnitKind::Warrior, WARRIOR);
        sim.step();
        sturdy(&mut sim, warrior);
        sim.world_mut().entity_mut(warrior).insert(DamageScale(0.0));
        let foe = sim.spawn_enemy(UnitKind::Archer, IVec2::new(14, 10));
        sturdy(&mut sim, foe);
        let taken = first_loss(&mut sim, warrior);
        sim.step();
        (taken, lost(&sim, foe))
    }

    #[test]
    fn the_riposte_gives_back_what_the_shield_blocked() {
        let (_, plain) = returned(None);
        assert_eq!(plain, 0.0);
        let (taken, back) = returned(Some(false));
        assert!(close(back, taken * 0.4 / 0.6), "{back} vs {taken}");
        let (taken, double) = returned(Some(true));
        assert!(close(double, 2.0 * taken * 0.4 / 0.6));
    }

    #[test]
    fn who_falls_to_the_riposte_is_a_kill_of_the_barracks() {
        let mut sim = drill(following(Doctrine::Riposte, false));
        let warrior = recruit(&mut sim, UnitKind::Warrior, WARRIOR);
        sim.step();
        sturdy(&mut sim, warrior);
        let foe = sim.spawn_enemy(UnitKind::Archer, IVec2::new(14, 10));
        left_with(&mut sim, foe, 0.1);
        let mut credits = Vec::new();
        let mut cursor = sim.world().resource::<Messages<EnemyKilled>>().get_cursor();
        sim.run_until(5.0, |sim| {
            let messages = sim.world().resource::<Messages<EnemyKilled>>();
            credits.extend(cursor.read(messages).map(|kill| kill.credit));
            !credits.is_empty()
        });
        assert_eq!(credits, vec![KillCredit::Squad(LOT)]);
    }

    fn drunk(apex: bool, decrees: &[Decree], halted: bool) -> (f32, f32, f32) {
        let mut sim = drill(following(Doctrine::Thirst, apex));
        sim.world_mut().insert_resource(Decrees::with(decrees));
        let warrior = recruit(&mut sim, UnitKind::Warrior, WARRIOR);
        sim.step();
        let full = sim.get::<Health>(warrior).max;
        let start = if decrees.is_empty() { full / 2.0 } else { full };
        left_with(&mut sim, warrior, start);
        sim.world_mut().resource_mut::<TroopHealing>().exhausted = halted;
        let foe = sturdy_foe(&mut sim, FOE);
        let dealt = first_loss(&mut sim, foe);
        let gained = sim.get::<Health>(warrior).current - start;
        (dealt, gained, sim.get::<Shield>(warrior).amount)
    }

    #[test]
    fn the_thirst_heals_by_the_damage_dealt_and_counts_as_healing() {
        let (dealt, gained, _) = drunk(false, &[], false);
        assert!(close(gained, dealt * 0.1), "{gained} vs {dealt}");
        let (dealt, gained, _) = drunk(true, &[], false);
        assert!(close(gained, dealt * 0.25));
        let (dealt, _, shield) = drunk(true, &[Decree::Aegis], false);
        assert!(close(shield, dealt * 0.25), "{shield} vs {dealt}");
        let (_, gained, _) = drunk(true, &[], true);
        assert_eq!(gained, 0.0);
    }

    fn breath_of(apex: bool) -> f32 {
        let mut sim = drill(following(Doctrine::LastBreath, apex));
        let warrior = recruit(&mut sim, UnitKind::Warrior, WARRIOR);
        sim.step();
        let foe = sturdy_foe(&mut sim, FOE);
        left_with(&mut sim, warrior, 0.0);
        sim.step();
        let mut secs = 0.0;
        while sim.is_alive(warrior) && secs < 10.0 {
            left_with(&mut sim, warrior, if secs < 1.0 { 90.0 } else { -50.0 });
            sim.step();
            secs += 1.0 / crate::core::sim::STEPS_PER_SEC;
        }
        assert!(lost(&sim, foe) > 0.0);
        secs
    }

    #[test]
    fn the_last_breath_keeps_the_warrior_fighting_for_a_while() {
        assert!((breath_of(false) - 3.0).abs() < 0.1);
        assert!((breath_of(true) - 6.0).abs() < 0.1);
    }

    #[test]
    fn a_gasping_warrior_takes_no_healing_nor_the_attention_of_the_monks() {
        let mut sim = drill(following(Doctrine::LastBreath, true));
        let warrior = recruit(&mut sim, UnitKind::Warrior, WARRIOR);
        sim.step();
        left_with(&mut sim, warrior, 0.0);
        sim.step();
        let monk = sim.spawn_player(UnitKind::Monk, IVec2::new(9, 10));
        sim.run_secs(1.0);
        assert!(sim.get::<Health>(warrior).current < 0.01);
        assert!(!sim.has::<crate::units::troops::HealTarget>(monk));
    }

    fn provoked(spec: EnemySpec, apex: bool, guard: IVec2) -> bool {
        let mut sim = drill(following(Doctrine::Taunt, apex));
        let guard = recruit(&mut sim, UnitKind::Warrior, guard);
        let decoy = sim.spawn_player(UnitKind::Archer, IVec2::new(13, 10));
        let foe = wave_foe(&mut sim, spec, IVec2::new(14, 10));
        sim.world_mut().entity_mut(foe).insert(spec.role);
        sim.step();
        sturdy(&mut sim, guard);
        sturdy(&mut sim, decoy);
        sim.run_secs(0.2);
        sim.world().get::<Target>(foe) == Some(&Target(guard))
    }

    #[test]
    fn enemies_in_the_radius_prefer_the_guard_except_bosses_and_runners() {
        let near = IVec2::new(16, 10);
        let far = IVec2::new(17, 10);
        let common = EnemySpec::regular(UnitKind::Warrior);
        let with_role = |role| EnemySpec { role, ..common };
        assert!(provoked(common, false, near));
        assert!(!provoked(common, false, far));
        assert!(provoked(common, true, far));
        assert!(provoked(with_role(Role::Besieger), false, near));
        assert!(!provoked(with_role(Role::Runner), false, near));
        assert!(!provoked(EnemySpec::boss(Boss::Conqueror), false, near));
    }

    fn rear_damage(apex: bool, guarded: bool) -> f32 {
        let mut sim = drill(following(Doctrine::Oath, apex));
        if guarded {
            recruit(&mut sim, UnitKind::Warrior, IVec2::new(4, 4));
        }
        let archer = sim.spawn_player(UnitKind::Archer, IVec2::new(14, 10));
        let foe = sim.spawn_enemy(UnitKind::Archer, IVec2::new(18, 10));
        sturdy(&mut sim, foe);
        sturdy(&mut sim, archer);
        first_loss(&mut sim, archer)
    }

    #[test]
    fn the_oath_shelters_the_rear_while_a_guard_lives() {
        let bare = rear_damage(false, false);
        assert!(close(rear_damage(false, true), bare * 0.8));
        assert!(close(rear_damage(true, true), bare * 0.6));
        let mut sim = drill(following(Doctrine::Oath, false));
        let guard = recruit(&mut sim, UnitKind::Warrior, WARRIOR);
        let archer = sim.spawn_player(UnitKind::Archer, IVec2::new(4, 4));
        let lancer = sim.spawn_player(UnitKind::Lancer, IVec2::new(4, 6));
        sim.step();
        sim.step();
        assert_eq!(sim.get::<Vulnerability>(archer), Vulnerability(0.8));
        assert!(!sim.has::<Vulnerability>(lancer));
        left_with(&mut sim, guard, 0.0);
        sim.step();
        sim.step();
        assert!(!sim.has::<Vulnerability>(archer));
    }

    #[test]
    fn a_strike_lands_for_the_life_it_takes() {
        let mut sim = drill_with(following(Doctrine::Thirst, false), |_| {});
        let warrior = recruit(&mut sim, UnitKind::Warrior, WARRIOR);
        sim.step();
        let foe = idle_foe(&mut sim, UnitKind::Warrior, FOE);
        left_with(&mut sim, foe, 2.0);
        let mut landed = Vec::new();
        let mut cursor = sim
            .world()
            .resource::<Messages<StrikeLanded>>()
            .get_cursor();
        sim.run_until(3.0, |sim: &mut Sim| {
            let messages = sim.world().resource::<Messages<StrikeLanded>>();
            let struck = cursor.read(messages).copied();
            landed.extend(struck.filter(|strike| strike.attacker == warrior));
            !landed.is_empty()
        });
        assert_eq!(landed[0].damage, 2.0);
    }
}
