use bevy::prelude::*;

use crate::board::influence::UpgradeBoost;
use crate::board::squads::SquadMember;
use crate::cards::decrees::{Decrees, aegis_cap, retribution_damage};
use crate::core::balance::Balance;
use crate::game::GameSet;
use crate::meta::loadout::RunLoadout;
use crate::units::Team;
use crate::units::chains::KillChains;
use crate::units::combat::{CombatStep, Health};
use crate::units::decree_effects::{DeathTrigger, DeathTriggerQueue, fire_death_triggers};
use crate::units::troops::TroopHealing;

pub struct ShieldPlugin;

impl Plugin for ShieldPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<ShieldBroken>()
            .add_systems(
                FixedUpdate,
                (raise_aegis, unbind_bulwark_shields).before(GameSet::Ai),
            )
            .add_systems(
                FixedUpdate,
                queue_retributions
                    .in_set(GameSet::Combat)
                    .after(CombatStep::Apply)
                    .before(fire_death_triggers),
            );
    }
}

pub fn queue_retributions(
    balance: Res<Balance>,
    decrees: Res<Decrees>,
    mut broken: MessageReader<ShieldBroken>,
    troops: Query<(&Transform, Option<&SquadMember>)>,
    mut chains: ResMut<KillChains>,
    mut queue: ResMut<DeathTriggerQueue>,
) {
    for shield in broken.read() {
        let damage = retribution_damage(shield.absorbed, &decrees, &balance.decrees);
        let Ok((transform, member)) = troops.get(shield.troop) else {
            continue;
        };
        if damage > 0.0 {
            let blast = DeathTrigger::Explosion {
                at: transform.translation.truncate(),
                damage,
                radius: balance.decrees.retribution_radius,
                target: Team::Enemy,
                origin: member.map(|member| member.lot),
            };
            queue.push_linked(blast, Some(chains.open()), &balance.limits);
        }
    }
}

pub fn sanctuary_factor(shield: Shield, boost: Option<&UpgradeBoost>) -> f32 {
    match boost {
        Some(boost) if shield.amount > 0.0 => 1.0 + boost.shield_damage,
        _ => 1.0,
    }
}

fn raise_aegis(
    balance: Res<Balance>,
    decrees: Res<Decrees>,
    loadout: Res<RunLoadout>,
    mut healing: ResMut<TroopHealing>,
) {
    let cap = aegis_cap(&decrees, &loadout, &balance);
    if healing.shield_cap != cap {
        healing.shield_cap = cap;
    }
}

fn unbind_bulwark_shields(mut troops: Query<(&UpgradeBoost, &mut Shield), Added<UpgradeBoost>>) {
    for (boost, mut shield) in &mut troops {
        if boost.boundless_shield {
            shield.boundless = true;
        }
    }
}

#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct Shield {
    pub amount: f32,
    pub absorbed: f32,
    pub boundless: bool,
}

impl Shield {
    pub fn emptied(self) -> Self {
        Self {
            boundless: self.boundless,
            ..Self::default()
        }
    }
}

#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct ShieldBroken {
    pub troop: Entity,
    pub absorbed: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Absorption {
    pub shield: Shield,
    pub to_health: f32,
    pub broken: Option<f32>,
}

pub fn absorb(shield: Shield, damage: f32) -> Absorption {
    if shield.amount <= 0.0 || damage <= 0.0 {
        return Absorption {
            shield,
            to_health: damage.max(0.0),
            broken: None,
        };
    }
    let taken = damage.min(shield.amount);
    let absorbed = shield.absorbed + taken;
    if taken < shield.amount {
        return Absorption {
            shield: Shield {
                amount: shield.amount - taken,
                absorbed,
                ..shield
            },
            to_health: 0.0,
            broken: None,
        };
    }
    Absorption {
        shield: shield.emptied(),
        to_health: damage - taken,
        broken: Some(absorbed),
    }
}

pub fn shield_blow(
    troop: Entity,
    shield: &mut Mut<Shield>,
    damage: f32,
    broken: &mut MessageWriter<ShieldBroken>,
) -> f32 {
    let blow = absorb(**shield, damage);
    shield.set_if_neq(blow.shield);
    if let Some(absorbed) = blow.broken {
        broken.write(ShieldBroken { troop, absorbed });
    }
    blow.to_health
}

pub fn shield_cap(health: Health, cap: f32) -> f32 {
    health.max * cap.max(0.0)
}

pub fn shield_limit(health: Health, shield: Shield, cap: f32) -> f32 {
    match shield.boundless {
        true => f32::INFINITY,
        false => shield_cap(health, cap),
    }
}

pub fn mended(health: Health, shield: Shield, amount: f32, cap: f32) -> (Health, Shield) {
    let total = health.current + amount.max(0.0);
    let mended = Health {
        current: total.min(health.max),
        max: health.max,
    };
    let room = (shield_limit(health, shield, cap) - shield.amount).max(0.0);
    let gained = (total - health.max).clamp(0.0, room);
    let shield = Shield {
        amount: shield.amount + gained,
        ..shield
    };
    (mended, shield)
}

pub fn takes_healing(health: Health, shield: Shield, cap: f32) -> bool {
    !health.is_dead() && (health.is_wounded() || shield.amount < shield_limit(health, shield, cap))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::influence::UpgradeKind;
    use crate::cards::decrees::{Decree, Decrees};
    use crate::core::balance::Balance;
    use crate::core::sim::Sim;
    use crate::rounds::traits::{WaveTrait, WaveTraits};
    use crate::units::UnitKind;
    use crate::units::combat::DamageScale;
    use crate::units::damage_guard::{DamageGuard, DamageSource, guarded_damage};
    use crate::units::decree_effects::DeathTriggerStats;
    use crate::units::troops::HealTarget;

    fn shield(amount: f32) -> Shield {
        Shield {
            amount,
            ..Shield::default()
        }
    }

    #[test]
    fn a_boundless_shield_takes_all_the_healing_that_is_left_over() {
        let boundless = Shield {
            boundless: true,
            ..Shield::default()
        };
        let full = Health::full(100.0);
        let (_, capped) = mended(full, Shield::default(), 400.0, 0.5);
        assert_eq!(capped.amount, 50.0);
        let (health, grown) = mended(full, boundless, 400.0, 0.5);
        assert_eq!(health, full);
        assert_eq!(grown.amount, 400.0);
        assert!(grown.boundless);
        assert!(!takes_healing(full, capped, 0.5));
        assert!(takes_healing(full, grown, 0.5));
    }

    #[test]
    fn a_boundless_shield_stays_boundless_after_it_breaks() {
        let boundless = Shield {
            amount: 30.0,
            boundless: true,
            ..Shield::default()
        };
        let blow = absorb(boundless, 10.0);
        assert!(blow.shield.boundless);
        let broken = absorb(blow.shield, 50.0);
        assert_eq!(broken.broken, Some(30.0));
        assert_eq!(broken.shield.amount, 0.0);
        assert!(broken.shield.boundless);
    }

    #[test]
    fn the_shield_takes_the_blow_before_health_and_after_the_reductions() {
        let guard = DamageGuard(0.5);
        let warrior = DamageSource::Unit(UnitKind::Warrior);
        let received = guarded_damage(40.0, warrior, Some(&guard), None);
        let blow = absorb(shield(30.0), received);
        assert_eq!(blow.shield.amount, 10.0);
        assert_eq!(blow.to_health, 0.0);
        assert_eq!(blow.broken, None);
    }

    #[test]
    fn a_blow_larger_than_the_shield_breaks_it_and_the_rest_reaches_health() {
        let first = absorb(shield(30.0), 10.0);
        assert_eq!(first.shield.absorbed, 10.0);
        let last = absorb(first.shield, 50.0);
        assert_eq!(last.shield, Shield::default());
        assert_eq!(last.to_health, 30.0);
        assert_eq!(last.broken, Some(30.0));
    }

    #[test]
    fn without_a_shield_the_whole_blow_reaches_health() {
        let blow = absorb(Shield::default(), 25.0);
        assert_eq!(blow.to_health, 25.0);
        assert_eq!(blow.broken, None);
    }

    #[test]
    fn healing_left_over_on_a_full_troop_becomes_shield_up_to_the_cap() {
        let hurt = Health {
            current: 90.0,
            max: 100.0,
        };
        let (health, gained) = mended(hurt, Shield::default(), 30.0, 0.5);
        assert_eq!(health, Health::full(100.0));
        assert_eq!(gained.amount, 20.0);
        let (health, capped) = mended(health, gained, 45.0, 0.5);
        assert_eq!(health, Health::full(100.0));
        assert_eq!(capped.amount, 50.0);
    }

    #[test]
    fn without_a_cap_the_left_over_healing_is_lost() {
        let (health, same) = mended(Health::full(100.0), Shield::default(), 30.0, 0.0);
        assert_eq!(health, Health::full(100.0));
        assert_eq!(same, Shield::default());
    }

    #[test]
    fn a_shield_keeps_what_it_absorbed_when_topped_up() {
        let worn = Shield {
            amount: 5.0,
            absorbed: 12.0,
            ..Shield::default()
        };
        let (_, topped) = mended(Health::full(100.0), worn, 10.0, 0.5);
        assert_eq!(topped.amount, 15.0);
        assert_eq!(topped.absorbed, 12.0);
    }

    #[test]
    fn healing_reaches_the_wounded_and_with_a_cap_the_full_troops_with_room() {
        let full = Health::full(100.0);
        let hurt = Health {
            current: 40.0,
            max: 100.0,
        };
        let dead = Health {
            current: 0.0,
            max: 100.0,
        };
        assert!(takes_healing(hurt, Shield::default(), 0.0));
        assert!(!takes_healing(full, Shield::default(), 0.0));
        assert!(takes_healing(full, Shield::default(), 0.5));
        assert!(takes_healing(full, shield(49.0), 0.5));
        assert!(!takes_healing(full, shield(50.0), 0.5));
        assert!(!takes_healing(dead, Shield::default(), 0.5));
    }

    fn enact(sim: &mut Sim, decrees: &[Decree]) {
        sim.world_mut().insert_resource(Decrees::with(decrees));
    }

    fn shield_of(sim: &Sim, troop: Entity) -> f32 {
        sim.get::<Shield>(troop).amount
    }

    #[test]
    fn with_the_aegis_a_monk_heals_a_full_troop_and_the_healing_becomes_shield() {
        let mut sim = Sim::new();
        enact(&mut sim, &[Decree::Aegis]);
        let monk = sim.spawn_player(UnitKind::Monk, IVec2::new(6, 10));
        let troop = sim.spawn_player(UnitKind::Warrior, IVec2::new(7, 10));
        let shielded = sim.run_until(5.0, |sim| shield_of(sim, troop) > 0.0);
        assert!(shielded);
        assert_eq!(shield_of(&sim, troop), sim.resource::<Balance>().monk_heal);
        assert_eq!(shield_of(&sim, monk), 0.0);
        assert!(!sim.get::<Health>(troop).is_wounded());
    }

    #[test]
    fn silenced_monks_heal_nobody_until_the_effect_ends() {
        use crate::rounds::run_effects::{RunEffect, RunEffects, Term};
        let mut sim = Sim::new();
        sim.world_mut()
            .resource_mut::<RunEffects>()
            .grant(RunEffect::SilentMonks, Term::NextUse);
        sim.spawn_player(UnitKind::Monk, IVec2::new(6, 10));
        let troop = sim.spawn_player(UnitKind::Warrior, IVec2::new(7, 10));
        sim.edit::<Health>(troop, |health| health.current = 1.0);
        sim.run_secs(5.0);
        assert_eq!(sim.get::<Health>(troop).current, 1.0);
        sim.world_mut()
            .resource_mut::<RunEffects>()
            .use_up(RunEffect::SilentMonks);
        assert!(sim.run_until(5.0, |sim| sim.get::<Health>(troop).current > 1.0));
    }

    #[test]
    fn without_the_aegis_a_monk_ignores_full_troops() {
        let mut sim = Sim::new();
        let monk = sim.spawn_player(UnitKind::Monk, IVec2::new(6, 10));
        let troop = sim.spawn_player(UnitKind::Warrior, IVec2::new(7, 10));
        sim.run_secs(5.0);
        assert_eq!(shield_of(&sim, troop), 0.0);
        assert!(!sim.has::<HealTarget>(monk));
    }

    fn give_shield(sim: &mut Sim, troop: Entity, amount: f32) {
        sim.edit::<Shield>(troop, |shield| shield.amount = amount);
    }

    #[test]
    fn a_blow_on_a_shielded_troop_takes_no_health_until_the_shield_breaks() {
        let mut sim = Sim::with_balance(|b| {
            b.warrior_combat.damage = 10.0;
            b.warrior_combat.max_health = 1000.0;
        });
        let troop = sim.spawn_player(UnitKind::Warrior, IVec2::new(6, 10));
        sim.spawn_enemy(UnitKind::Warrior, IVec2::new(7, 10));
        give_shield(&mut sim, troop, 25.0);
        let struck = sim.run_until(10.0, |sim| shield_of(sim, troop) < 25.0);
        assert!(struck);
        assert_eq!(shield_of(&sim, troop), 15.0);
        assert!(!sim.get::<Health>(troop).is_wounded());
        let broken = sim.run_until(10.0, |sim| shield_of(sim, troop) == 0.0);
        assert!(broken);
        assert_eq!(sim.get::<Health>(troop).current, 995.0);
    }

    #[test]
    fn the_shield_from_healing_never_passes_half_of_the_max_health() {
        let mut sim = Sim::with_balance(|b| b.monk_heal = 40.0);
        enact(&mut sim, &[Decree::Aegis]);
        let monk = sim.spawn_player(UnitKind::Monk, IVec2::new(6, 10));
        let troop = sim.spawn_player(UnitKind::Warrior, IVec2::new(7, 10));
        let cap = sim.get::<Health>(troop).max * 0.5;
        let mut peak: f32 = 0.0;
        sim.run_until(40.0, |sim| {
            peak = peak.max(shield_of(sim, troop));
            false
        });
        assert_eq!(peak, cap);
        assert!(!sim.has::<HealTarget>(monk));
    }

    fn retribution_on(decrees: &[Decree]) -> (f32, f32) {
        let mut sim = Sim::with_balance(|b| {
            b.warrior_combat.damage = 10.0;
            b.warrior_combat.max_health = 1000.0;
            b.unit_mut(UnitKind::Warrior).speed = 0.0;
        });
        enact(&mut sim, decrees);
        let troop = sim.spawn_player(UnitKind::Warrior, IVec2::new(6, 10));
        sim.world_mut().entity_mut(troop).insert(DamageScale(0.0));
        let beside = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(7, 10));
        let far = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(20, 10));
        give_shield(&mut sim, troop, 25.0);
        let broken = sim.run_until(10.0, |sim| shield_of(sim, troop) == 0.0);
        assert!(broken);
        sim.run_secs(0.1);
        let lost = |unit| 1000.0 - sim.get::<Health>(unit).current;
        (lost(beside), lost(far))
    }

    #[test]
    fn with_retribution_a_shield_that_breaks_hurts_the_enemy_beside_by_what_it_absorbed() {
        assert_eq!(retribution_on(&[]), (0.0, 0.0));
        assert_eq!(retribution_on(&[Decree::Retribution]), (25.0, 0.0));
        assert_eq!(
            retribution_on(&[Decree::Retribution, Decree::Retribution]),
            (50.0, 0.0)
        );
    }

    #[test]
    fn retributions_go_through_the_capped_queue_of_chain_reactions() {
        let mut sim = Sim::with_balance(|b| b.unit_mut(UnitKind::Warrior).speed = 0.0);
        enact(&mut sim, &[Decree::Retribution]);
        let limits = sim.resource::<Balance>().limits;
        let breaks = limits.max_death_triggers_per_step + 3;
        let troops: Vec<Entity> = (0..breaks as i32)
            .map(|row| sim.spawn_player(UnitKind::Warrior, IVec2::new(6, 4 + row)))
            .collect();
        sim.step();
        for troop in troops {
            sim.world_mut().write_message(ShieldBroken {
                troop,
                absorbed: 5.0,
            });
        }
        sim.step();
        let stats = sim.resource::<DeathTriggerStats>();
        assert_eq!(stats.fired as usize, limits.max_death_triggers_per_step);
        sim.step();
        assert_eq!(sim.resource::<DeathTriggerStats>().fired as usize, breaks);
    }

    #[test]
    fn a_vengeful_blast_hits_the_shield_before_the_health() {
        let mut sim = Sim::with_balance(|b| b.unit_mut(UnitKind::Warrior).speed = 0.0);
        let troop = sim.spawn_player(UnitKind::Warrior, IVec2::new(6, 10));
        sim.world_mut().entity_mut(troop).insert(DamageScale(0.0));
        let vengeful = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(7, 10));
        sim.world_mut()
            .entity_mut(vengeful)
            .insert((DamageScale(0.0), WaveTraits::one(WaveTrait::Vengeful)));
        give_shield(&mut sim, troop, 1000.0);
        sim.step();
        sim.edit::<Health>(vengeful, |health| health.current = 0.0);
        sim.run_secs(0.2);
        let blast = sim.resource::<Balance>().traits.vengeful_damage;
        assert_eq!(shield_of(&sim, troop), 1000.0 - blast);
        assert!(!sim.get::<Health>(troop).is_wounded());
    }

    fn first_blow(boost: UpgradeBoost, shield: f32) -> f32 {
        let mut sim = Sim::with_balance(|b| b.unit_mut(UnitKind::Warrior).speed = 0.0);
        let troop = sim.spawn_player(UnitKind::Warrior, IVec2::new(6, 10));
        sim.world_mut().entity_mut(troop).insert(boost);
        give_shield(&mut sim, troop, shield);
        let enemy = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(7, 10));
        sim.world_mut().entity_mut(enemy).insert(DamageScale(0.0));
        sim.edit::<Health>(enemy, |health| *health = Health::full(1000.0));
        let lost = |sim: &Sim| 1000.0 - sim.get::<Health>(enemy).current;
        assert!(sim.run_until(5.0, |sim| lost(sim) > 0.0));
        lost(&sim)
    }

    #[test]
    fn under_a_sanctuary_a_troop_hits_harder_only_while_it_has_a_shield() {
        let balance = Balance::default();
        let sanctuary =
            UpgradeBoost::default().with(UpgradeKind::Sanctuary, &balance.board.upgrades);
        let plain = first_blow(UpgradeBoost::default(), 30.0);
        let bare = first_blow(sanctuary, 0.0);
        let shielded = first_blow(sanctuary, 30.0);
        assert_eq!(bare, plain);
        let bonus = balance.board.upgrades.sanctuary_damage;
        assert!((shielded - plain * (1.0 + bonus)).abs() < 1e-3);
    }

    #[test]
    fn two_sanctuaries_add_their_bonus() {
        let boost = UpgradeBoost {
            shield_damage: 0.5,
            ..default()
        };
        assert_eq!(sanctuary_factor(Shield::default(), Some(&boost)), 1.0);
        assert_eq!(sanctuary_factor(shield(1.0), Some(&boost)), 1.5);
        assert_eq!(sanctuary_factor(shield(1.0), None), 1.0);
    }

    fn shield_after_healing(boost: UpgradeBoost) -> f32 {
        let mut sim = Sim::with_balance(|b| {
            b.warrior_combat.max_health = 20.0;
            b.unit_mut(UnitKind::Warrior).speed = 0.0;
        });
        enact(&mut sim, &[Decree::Aegis]);
        sim.spawn_player(UnitKind::Monk, IVec2::new(6, 10));
        let full = sim.spawn_player(UnitKind::Warrior, IVec2::new(7, 10));
        sim.world_mut().entity_mut(full).insert(boost);
        sim.run_secs(20.0);
        shield_of(&sim, full)
    }

    #[test]
    fn a_troop_of_the_holy_bulwark_column_grows_its_shield_past_the_aegis_cap() {
        let balance = Balance::default();
        let bulwark = crate::board::PlacedUpgrade {
            legendary: Some(crate::cards::fusions::Fusion::HolyBulwark),
            ..crate::board::PlacedUpgrade::new(UpgradeKind::Sanctuary)
        };
        let sanctuary =
            UpgradeBoost::default().with(UpgradeKind::Sanctuary, &balance.board.upgrades);
        let boundless = UpgradeBoost::default().with_placed(bulwark, &balance.board.upgrades);
        assert_eq!(boundless.shield_damage, sanctuary.shield_damage);
        assert_eq!(shield_after_healing(sanctuary), 10.0);
        assert!(shield_after_healing(boundless) > 10.0);
    }

    #[test]
    fn with_the_aegis_a_monk_still_heals_the_wounded_before_the_full_troops() {
        let mut sim = Sim::with_balance(|b| {
            b.warrior_combat.max_health = 1000.0;
            b.unit_mut(UnitKind::Warrior).speed = 0.0;
        });
        enact(&mut sim, &[Decree::Aegis]);
        sim.spawn_player(UnitKind::Monk, IVec2::new(6, 10));
        let full = sim.spawn_player(UnitKind::Warrior, IVec2::new(7, 10));
        let wounded = sim.spawn_player(UnitKind::Warrior, IVec2::new(6, 12));
        sim.edit::<Health>(wounded, |health| health.current = 900.0);
        sim.run_secs(5.0);
        assert!(sim.get::<Health>(wounded).current > 900.0);
        assert!(sim.get::<Health>(wounded).is_wounded());
        assert_eq!(shield_of(&sim, full), 0.0);
    }

    #[test]
    fn a_kill_by_retribution_belongs_to_the_squad_whose_shield_broke() {
        use crate::board::Lot;
        use crate::units::kills::{EnemyKilled, KillCredit};
        use bevy::ecs::message::Messages;
        let mut sim = Sim::with_balance(|b| b.unit_mut(UnitKind::Warrior).speed = 0.0);
        enact(&mut sim, &[Decree::Retribution]);
        let lot = Lot::new(1, 2);
        let troop = sim.spawn_player(UnitKind::Warrior, IVec2::new(6, 10));
        sim.world_mut()
            .entity_mut(troop)
            .insert((SquadMember { lot }, DamageScale(0.0)));
        let enemy = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(7, 10));
        sim.world_mut().entity_mut(enemy).insert(DamageScale(0.0));
        sim.step();
        sim.edit::<Health>(enemy, |health| health.current = 5.0);
        sim.world_mut().write_message(ShieldBroken {
            troop,
            absorbed: 20.0,
        });
        let mut cursor = sim.world().resource::<Messages<EnemyKilled>>().get_cursor();
        let mut credits = Vec::new();
        sim.run_until(0.5, |sim| {
            let messages = sim.world().resource::<Messages<EnemyKilled>>();
            credits.extend(cursor.read(messages).map(|kill| kill.credit));
            false
        });
        assert_eq!(credits, vec![KillCredit::Squad(lot)]);
    }
}
