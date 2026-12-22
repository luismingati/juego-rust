use bevy::ecs::query::QueryData;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::board::specializations::{DamageBlock, unblocked};
use crate::core::balance::Balance;
use crate::economy::Treasury;
use crate::meta::loadout::RunLoadout;
use crate::meta::trials::blow_limit;
use crate::units::Team;
use crate::units::combat::Health;
use crate::units::damage_guard::{ArrowGuard, DamageGuard, DamageSource, guarded_damage};
use crate::units::shield::{Shield, ShieldBroken, shield_blow};

pub struct DamagePlugin;

impl Plugin for DamagePlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<DamageDealt>();
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DamageOrigin {
    Troop,
    Tower,
    Keep,
    Power,
    Reaction,
    Unknown,
}

pub fn damage_origin(is_unit: bool, is_tower: bool, is_castle: bool) -> DamageOrigin {
    match (is_unit, is_tower, is_castle) {
        (true, ..) => DamageOrigin::Troop,
        (false, true, true) => DamageOrigin::Keep,
        (false, true, false) => DamageOrigin::Tower,
        (false, false, _) => DamageOrigin::Unknown,
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Vulnerability(pub f32);

pub fn vulnerability(factor: Option<&Vulnerability>) -> f32 {
    factor.map_or(1.0, |factor| factor.0.max(0.0))
}

#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct DamageDealt {
    pub target: Entity,
    pub team: Option<Team>,
    pub origin: DamageOrigin,
    pub amount: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Armor<'a> {
    pub vulnerability: Option<&'a Vulnerability>,
    pub guard: Option<&'a DamageGuard>,
    pub arrow_guard: Option<&'a ArrowGuard>,
    pub block: Option<&'a DamageBlock>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    pub amount: f32,
    pub origin: DamageOrigin,
    weapon: DamageSource,
    meets_guard: bool,
    meets_block: bool,
    meets_shield: bool,
}

impl Hit {
    pub fn strike(amount: f32, origin: DamageOrigin, weapon: DamageSource) -> Self {
        Self {
            amount,
            origin,
            weapon,
            meets_guard: true,
            meets_block: true,
            meets_shield: true,
        }
    }

    pub fn piercing(amount: f32, origin: DamageOrigin) -> Self {
        Self {
            amount,
            origin,
            weapon: DamageSource::Unknown,
            meets_guard: true,
            meets_block: false,
            meets_shield: false,
        }
    }

    pub fn power(amount: f32) -> Self {
        Self::piercing(amount, DamageOrigin::Power)
    }

    pub fn blast(amount: f32, target: Team) -> Self {
        Self {
            amount,
            origin: DamageOrigin::Reaction,
            weapon: DamageSource::Unknown,
            meets_guard: target == Team::Enemy,
            meets_block: false,
            meets_shield: true,
        }
    }

    pub fn mercy_blow(amount: f32, weapon: DamageSource) -> Self {
        Self {
            amount,
            origin: DamageOrigin::Reaction,
            weapon,
            meets_guard: true,
            meets_block: true,
            meets_shield: false,
        }
    }

    pub fn past_armor(self, armor: Armor) -> f32 {
        let raw = self.amount * vulnerability(armor.vulnerability);
        let guard = armor.guard.filter(|_| self.meets_guard);
        let block = armor.block.filter(|_| self.meets_block);
        unblocked(
            guarded_damage(raw, self.weapon, guard, armor.arrow_guard),
            block,
        )
    }
}

pub fn weighed_by_gold(amount: f32, team: Option<Team>, origin: DamageOrigin, limit: f32) -> f32 {
    if team == Some(Team::Enemy) && origin != DamageOrigin::Reaction {
        amount.min(limit)
    } else {
        amount
    }
}

#[derive(SystemParam)]
pub struct HitLedger<'w> {
    treasury: Res<'w, Treasury>,
    loadout: Res<'w, RunLoadout>,
    balance: Res<'w, Balance>,
    broken: MessageWriter<'w, ShieldBroken>,
    dealt: MessageWriter<'w, DamageDealt>,
}

impl HitLedger<'_> {
    fn weigh(&self, amount: f32, team: Option<Team>, origin: DamageOrigin) -> f32 {
        match blow_limit(self.loadout.trial, self.treasury.gold, &self.balance.trials) {
            Some(limit) => weighed_by_gold(amount, team, origin, limit as f32),
            None => amount,
        }
    }
}

#[derive(QueryData)]
#[query_data(mutable)]
pub struct Defenses {
    pub health: &'static mut Health,
    pub shield: Option<&'static mut Shield>,
    team: Option<&'static Team>,
    vulnerability: Option<&'static Vulnerability>,
    guard: Option<&'static DamageGuard>,
    arrow_guard: Option<&'static ArrowGuard>,
    block: Option<&'static DamageBlock>,
}

impl DefensesItem<'_, '_> {
    pub fn finish(&mut self, victim: Entity, origin: DamageOrigin, ledger: &mut HitLedger) {
        let team = self.team.copied();
        let amount = ledger.weigh(self.health.current.max(0.0), team, origin);
        self.health.current -= amount;
        ledger.dealt.write(DamageDealt {
            target: victim,
            team,
            origin,
            amount,
        });
    }

    pub fn suffer(&mut self, victim: Entity, hit: Hit, ledger: &mut HitLedger) -> f32 {
        let received = hit.past_armor(Armor {
            vulnerability: self.vulnerability,
            guard: self.guard,
            arrow_guard: self.arrow_guard,
            block: self.block,
        });
        let received = ledger.weigh(received, self.team.copied(), hit.origin);
        let amount = match &mut self.shield {
            Some(shield) if hit.meets_shield => {
                shield_blow(victim, shield, received, &mut ledger.broken)
            }
            _ => received,
        };
        self.health.current -= amount;
        ledger.dealt.write(DamageDealt {
            target: victim,
            team: self.team.copied(),
            origin: hit.origin,
            amount,
        });
        amount
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::message::MessageCursor;

    use super::*;
    use crate::board::Lot;
    use crate::board::legendaries::Thorns;
    use crate::board::specializations::RoleBane;
    use crate::buildings::BuildingKind;
    use crate::buildings::tower::TowerGun;
    use crate::cards::CardId;
    use crate::cards::effects::PlayerCards;
    use crate::cards::powers::UsePower;
    use crate::core::grid::tile_center;
    use crate::core::sim::Sim;
    use crate::meta::feats::{Feat, RunFeats};
    use crate::meta::trials::Trial;
    use crate::units::UnitKind;
    use crate::units::combat::Strike;
    use crate::units::decree_effects::{DeathTrigger, DeathTriggerQueue};
    use crate::units::kills::KillCredit;
    use crate::units::role::Role;

    const ARCHER: DamageSource = DamageSource::Unit(UnitKind::Archer);
    const GUARD: DamageGuard = DamageGuard(0.5);
    const ARMORED: ArrowGuard = ArrowGuard(0.5);
    const BLOCK: DamageBlock = DamageBlock(0.25);
    const TILE: IVec2 = IVec2::new(12, 8);

    fn full_armor() -> Armor<'static> {
        Armor {
            vulnerability: None,
            guard: Some(&GUARD),
            arrow_guard: Some(&ARMORED),
            block: Some(&BLOCK),
        }
    }

    #[test]
    fn a_strike_meets_every_reduction_of_the_target() {
        let arrow = Hit::strike(80.0, DamageOrigin::Troop, ARCHER);
        assert_eq!(arrow.past_armor(full_armor()), 15.0);
        let blade = Hit::strike(
            80.0,
            DamageOrigin::Troop,
            DamageSource::Unit(UnitKind::Warrior),
        );
        assert_eq!(blade.past_armor(full_armor()), 30.0);
        assert_eq!(blade.past_armor(Armor::default()), 80.0);
    }

    #[test]
    fn a_power_ignores_the_armored_trait_and_the_block_but_not_the_guardian() {
        assert_eq!(Hit::power(80.0).past_armor(full_armor()), 40.0);
        let armored_only = Armor {
            arrow_guard: Some(&ARMORED),
            ..default()
        };
        assert_eq!(Hit::power(80.0).past_armor(armored_only), 80.0);
    }

    #[test]
    fn a_blast_meets_only_the_guard_and_only_on_enemies() {
        assert_eq!(Hit::blast(80.0, Team::Enemy).past_armor(full_armor()), 40.0);
        assert_eq!(
            Hit::blast(80.0, Team::Player).past_armor(full_armor()),
            80.0
        );
    }

    #[test]
    fn a_mercy_blow_is_reduced_like_the_hit_it_came_from() {
        assert_eq!(Hit::mercy_blow(80.0, ARCHER).past_armor(full_armor()), 15.0);
        assert_eq!(
            Hit::mercy_blow(80.0, DamageSource::Unknown).past_armor(full_armor()),
            30.0
        );
    }

    #[test]
    fn a_vulnerable_target_takes_more_from_every_kind_of_hit() {
        let exposed = Vulnerability(1.25);
        let armor = Armor {
            vulnerability: Some(&exposed),
            ..default()
        };
        let hits = [
            Hit::strike(80.0, DamageOrigin::Tower, DamageSource::Tower),
            Hit::piercing(80.0, DamageOrigin::Troop),
            Hit::power(80.0),
            Hit::blast(80.0, Team::Enemy),
            Hit::mercy_blow(80.0, ARCHER),
        ];
        for hit in hits {
            assert_eq!(hit.past_armor(armor), 100.0);
            assert_eq!(hit.past_armor(Armor::default()), 80.0);
        }
    }

    #[test]
    fn the_origin_tells_troop_tower_and_keep_apart() {
        assert_eq!(damage_origin(true, false, false), DamageOrigin::Troop);
        assert_eq!(damage_origin(false, true, false), DamageOrigin::Tower);
        assert_eq!(damage_origin(false, true, true), DamageOrigin::Keep);
        assert_eq!(damage_origin(false, false, true), DamageOrigin::Unknown);
        assert_eq!(damage_origin(false, false, false), DamageOrigin::Unknown);
    }

    fn peaceful(balance: &mut Balance) {
        balance.warrior_combat.damage = 0.0;
        balance.archer_combat.damage = 0.0;
    }

    struct Watch(MessageCursor<DamageDealt>);

    impl Watch {
        fn start(sim: &Sim) -> Self {
            Self(sim.world().resource::<Messages<DamageDealt>>().get_cursor())
        }

        fn new_hits(&mut self, sim: &Sim) -> Vec<DamageDealt> {
            let messages = sim.world().resource::<Messages<DamageDealt>>();
            self.0.read(messages).copied().collect()
        }
    }

    fn sturdy_enemy(sim: &mut Sim, tile: IVec2) -> Entity {
        let enemy = sim.spawn_enemy(UnitKind::Warrior, tile);
        sim.edit::<Health>(enemy, |health| *health = Health::full(1000.0));
        enemy
    }

    fn lost(sim: &Sim, unit: Entity) -> f32 {
        let health = sim.get::<Health>(unit);
        health.max - health.current
    }

    fn strike(sim: &mut Sim, attacker: Entity, target: Entity, damage: f32) {
        sim.world_mut().write_message(Strike {
            attacker,
            target,
            damage,
        });
        sim.step();
    }

    fn only_hit(watch: &mut Watch, sim: &Sim) -> DamageDealt {
        let hits = watch.new_hits(sim);
        assert_eq!(hits.len(), 1, "acertos: {hits:?}");
        hits[0]
    }

    #[test]
    fn a_troop_hit_is_published_with_what_reached_the_health() {
        let mut sim = Sim::with_balance(peaceful);
        let troop = sim.spawn_player(UnitKind::Warrior, TILE + IVec2::new(-6, 0));
        let enemy = sturdy_enemy(&mut sim, TILE);
        sim.world_mut().entity_mut(enemy).insert(GUARD);
        sim.step();
        let mut watch = Watch::start(&sim);
        strike(&mut sim, troop, enemy, 40.0);
        let hit = only_hit(&mut watch, &sim);
        assert_eq!(
            hit,
            DamageDealt {
                target: enemy,
                team: Some(Team::Enemy),
                origin: DamageOrigin::Troop,
                amount: 20.0,
            }
        );
        assert_eq!(lost(&sim, enemy), 20.0);
    }

    #[test]
    fn the_published_hit_leaves_out_what_the_shield_absorbed() {
        let mut sim = Sim::with_balance(peaceful);
        let enemy = sim.spawn_enemy(UnitKind::Warrior, TILE + IVec2::new(-6, 0));
        let troop = sim.spawn_player(UnitKind::Warrior, TILE);
        sim.edit::<Shield>(troop, |shield| shield.amount = 30.0);
        sim.step();
        let mut watch = Watch::start(&sim);
        strike(&mut sim, enemy, troop, 40.0);
        let hit = only_hit(&mut watch, &sim);
        assert_eq!(hit.team, Some(Team::Player));
        assert_eq!(hit.amount, 10.0);
    }

    #[test]
    fn tower_and_keep_arrows_name_their_origin() {
        let mut sim = Sim::with_balance(peaceful);
        let tower = sim.spawn_building(BuildingKind::Tower, IVec2::new(4, 4));
        let castle = sim.spawn_castle();
        let gun = TowerGun { center: Vec2::ZERO };
        sim.world_mut().entity_mut(tower).insert(gun);
        sim.world_mut().entity_mut(castle).insert(gun);
        let enemy = sturdy_enemy(&mut sim, TILE);
        sim.world_mut().entity_mut(enemy).insert(ARMORED);
        sim.step();
        let mut watch = Watch::start(&sim);
        strike(&mut sim, tower, enemy, 40.0);
        let from_tower = only_hit(&mut watch, &sim);
        strike(&mut sim, castle, enemy, 40.0);
        let from_keep = only_hit(&mut watch, &sim);
        assert_eq!(from_tower.origin, DamageOrigin::Tower);
        assert_eq!(from_keep.origin, DamageOrigin::Keep);
        assert_eq!((from_tower.amount, from_keep.amount), (20.0, 20.0));
    }

    #[test]
    fn a_power_hit_is_published_as_a_power() {
        let mut sim = Sim::with_balance(peaceful);
        let slots = sim.resource::<Balance>().cards.max_power_slots;
        sim.world_mut()
            .resource_mut::<PlayerCards>()
            .collection
            .take_power(CardId::ArrowRain, slots);
        let enemy = sturdy_enemy(&mut sim, TILE);
        sim.world_mut().entity_mut(enemy).insert(ARMORED);
        sim.step();
        let mut watch = Watch::start(&sim);
        sim.world_mut().write_message(UsePower {
            slot: 0,
            target: Some(tile_center(TILE)),
        });
        sim.step();
        let hit = only_hit(&mut watch, &sim);
        assert_eq!(hit.origin, DamageOrigin::Power);
        assert_eq!(hit.amount, CardId::ArrowRain.def().values.amount);
        assert_eq!(lost(&sim, enemy), hit.amount);
    }

    fn weighing(gold: u32) -> Sim {
        let mut sim = Sim::with_balance(peaceful);
        sim.world_mut().resource_mut::<RunLoadout>().trial = Some(Trial::GoldWeight);
        sim.world_mut().resource_mut::<Treasury>().gold = gold;
        sim
    }

    #[test]
    fn under_the_weight_of_gold_no_blow_passes_the_gold_of_the_moment() {
        let mut sim = weighing(30);
        let troop = sim.spawn_player(UnitKind::Warrior, TILE + IVec2::new(-6, 0));
        let enemy = sturdy_enemy(&mut sim, TILE);
        sim.step();
        let mut watch = Watch::start(&sim);
        strike(&mut sim, troop, enemy, 80.0);
        assert_eq!(only_hit(&mut watch, &sim).amount, 30.0);
        sim.world_mut().resource_mut::<Treasury>().earn(15);
        strike(&mut sim, troop, enemy, 80.0);
        assert_eq!(only_hit(&mut watch, &sim).amount, 45.0);
        sim.world_mut().resource_mut::<Treasury>().gold = 0;
        strike(&mut sim, troop, enemy, 80.0);
        assert_eq!(only_hit(&mut watch, &sim).amount, 10.0);
        strike(&mut sim, enemy, troop, 60.0);
        assert_eq!(only_hit(&mut watch, &sim).amount, 60.0);
        assert_eq!(sim.resource::<RunFeats>().0.value(Feat::StrongestHit), 45);
    }

    #[test]
    fn a_chain_reaction_passes_the_weight_of_gold() {
        let mut sim = weighing(30);
        let enemy = sturdy_enemy(&mut sim, TILE);
        sim.step();
        let mut watch = Watch::start(&sim);
        let blast = DeathTrigger::Explosion {
            at: tile_center(TILE),
            damage: 80.0,
            radius: 50.0,
            target: Team::Enemy,
            origin: None,
        };
        fire(&mut sim, blast);
        assert_eq!(only_hit(&mut watch, &sim).amount, 80.0);
        assert_eq!(lost(&sim, enemy), 80.0);
    }

    #[test]
    fn the_weight_of_gold_holds_every_blow_against_an_enemy() {
        let weighed = |team, origin| weighed_by_gold(80.0, team, origin, 30.0);
        for origin in [
            DamageOrigin::Troop,
            DamageOrigin::Tower,
            DamageOrigin::Keep,
            DamageOrigin::Power,
            DamageOrigin::Unknown,
        ] {
            assert_eq!(weighed(Some(Team::Enemy), origin), 30.0);
            assert_eq!(weighed(Some(Team::Player), origin), 80.0);
        }
        assert_eq!(weighed(Some(Team::Enemy), DamageOrigin::Reaction), 80.0);
    }

    fn fire(sim: &mut Sim, trigger: DeathTrigger) {
        let limits = sim.resource::<Balance>().limits;
        sim.world_mut()
            .resource_mut::<DeathTriggerQueue>()
            .push(trigger, &limits);
        sim.step();
    }

    #[test]
    fn blasts_and_mercy_blows_are_published_as_reactions() {
        let mut sim = Sim::with_balance(peaceful);
        let enemy = sturdy_enemy(&mut sim, TILE);
        sim.world_mut().entity_mut(enemy).insert(BLOCK);
        sim.step();
        let at = tile_center(TILE);
        let mut watch = Watch::start(&sim);
        fire(
            &mut sim,
            DeathTrigger::Explosion {
                at,
                damage: 40.0,
                radius: 50.0,
                target: Team::Enemy,
                origin: Some(Lot::new(1, 1)),
            },
        );
        let blast = only_hit(&mut watch, &sim);
        fire(
            &mut sim,
            DeathTrigger::MercyBlow {
                at,
                damage: 40.0,
                reach: 50.0,
                credit: KillCredit::Nobody,
                source: DamageSource::Unknown,
            },
        );
        let mercy = only_hit(&mut watch, &sim);
        assert_eq!(blast.origin, DamageOrigin::Reaction);
        assert_eq!(mercy.origin, DamageOrigin::Reaction);
        assert_eq!((blast.amount, mercy.amount), (40.0, 30.0));
        assert_eq!(lost(&sim, enemy), 70.0);
    }

    #[test]
    fn the_extra_damage_of_hunters_is_a_second_hit_of_the_troop() {
        let mut sim = Sim::with_balance(peaceful);
        let troop = sim.spawn_player(UnitKind::Archer, TILE + IVec2::new(-9, 0));
        sim.world_mut().entity_mut(troop).insert(RoleBane {
            runners: 1.5,
            besiegers: 1.0,
        });
        let enemy = sturdy_enemy(&mut sim, TILE);
        sim.world_mut().entity_mut(enemy).insert(Role::Runner);
        sim.step();
        let mut watch = Watch::start(&sim);
        strike(&mut sim, troop, enemy, 40.0);
        let hits = watch.new_hits(&sim);
        let amounts: Vec<f32> = hits.iter().map(|hit| hit.amount).collect();
        assert_eq!(amounts, vec![40.0, 20.0]);
        assert!(hits.iter().all(|hit| hit.origin == DamageOrigin::Troop));
        assert_eq!(lost(&sim, enemy), 60.0);
    }

    #[test]
    fn the_blow_given_back_by_thorns_is_published_as_a_reaction() {
        let mut sim = Sim::with_balance(peaceful);
        let troop = sim.spawn_player(UnitKind::Warrior, TILE + IVec2::new(-6, 0));
        sim.world_mut().entity_mut(troop).insert(Thorns(0.5));
        let enemy = sturdy_enemy(&mut sim, TILE);
        sim.step();
        let mut watch = Watch::start(&sim);
        strike(&mut sim, enemy, troop, 40.0);
        let given_back: Vec<DamageDealt> = watch
            .new_hits(&sim)
            .into_iter()
            .filter(|hit| hit.target == enemy)
            .collect();
        assert_eq!(given_back.len(), 1);
        assert_eq!(given_back[0].origin, DamageOrigin::Reaction);
        assert_eq!(given_back[0].amount, 20.0);
        assert_eq!(lost(&sim, enemy), 20.0);
    }

    #[test]
    fn a_vulnerable_enemy_loses_more_health_to_strikes_and_powers() {
        let mut sim = Sim::with_balance(peaceful);
        let slots = sim.resource::<Balance>().cards.max_power_slots;
        sim.world_mut()
            .resource_mut::<PlayerCards>()
            .collection
            .take_power(CardId::ArrowRain, slots);
        let troop = sim.spawn_player(UnitKind::Warrior, TILE + IVec2::new(-6, 0));
        let enemy = sturdy_enemy(&mut sim, TILE);
        sim.world_mut().entity_mut(enemy).insert(Vulnerability(1.5));
        sim.step();
        strike(&mut sim, troop, enemy, 40.0);
        assert_eq!(lost(&sim, enemy), 60.0);
        sim.world_mut().write_message(UsePower {
            slot: 0,
            target: Some(tile_center(TILE)),
        });
        sim.step();
        let rain = CardId::ArrowRain.def().values.amount;
        assert_eq!(lost(&sim, enemy), 60.0 + rain * 1.5);
    }
}
