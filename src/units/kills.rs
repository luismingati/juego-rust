use bevy::prelude::*;

use crate::board::influence::{kill_count, upgrade_boost};
use crate::board::squads::SquadMember;
use crate::board::{Board, BoardBuilding, Lot};
use crate::cards::decrees::{Decree, Decrees};
use crate::core::balance::Balance;
use crate::game::GameSet;
use crate::rounds::battle_report::BattleReport;
use crate::units::combat::{Health, LastAttacker, despawn_dead};
use crate::units::{Team, Unit};
use crate::world::map::TILE;

pub struct KillsPlugin;

impl Plugin for KillsPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<EnemyKilled>().add_systems(
            FixedUpdate,
            credit_kills.in_set(GameSet::Cleanup).before(despawn_dead),
        );
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KillBalance {
    pub bloodthirst_cadence_per_kill: f32,
    pub bloodthirst_max_cadence: f32,
    pub mercy_blow_share: f32,
    pub mercy_blow_reach: f32,
}

impl Default for KillBalance {
    fn default() -> Self {
        Self {
            bloodthirst_cadence_per_kill: 0.04,
            bloodthirst_max_cadence: 0.6,
            mercy_blow_share: 1.0,
            mercy_blow_reach: 3.0 * TILE,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum KillCredit {
    Squad(Lot),
    Tower(Lot),
    Nobody,
}

impl KillCredit {
    pub fn lot(self) -> Option<Lot> {
        match self {
            Self::Squad(lot) | Self::Tower(lot) => Some(lot),
            Self::Nobody => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blow {
    Troop(Option<Lot>),
    Tower(Lot),
    Power,
    Explosion(Option<Lot>),
}

pub fn kill_credit(blow: Blow) -> KillCredit {
    match blow {
        Blow::Troop(Some(lot)) | Blow::Explosion(Some(lot)) => KillCredit::Squad(lot),
        Blow::Tower(lot) => KillCredit::Tower(lot),
        Blow::Troop(None) | Blow::Explosion(None) | Blow::Power => KillCredit::Nobody,
    }
}

pub fn resolved_credit(claim: Option<KillCredit>, striker: Option<Blow>) -> KillCredit {
    claim
        .or(striker.map(kill_credit))
        .unwrap_or(KillCredit::Nobody)
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct KillClaim(pub KillCredit);

#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct EnemyKilled {
    pub enemy: Entity,
    pub position: Vec2,
    pub credit: KillCredit,
    pub attacker: Option<Entity>,
    pub count: u32,
    pub excess: f32,
}

pub fn slain(before: Health, after: Health) -> bool {
    !before.is_dead() && after.is_dead()
}

pub fn bloodthirst_cadence(kills: u32, decrees: &Decrees, balance: &KillBalance) -> f32 {
    let stacks = decrees.count(Decree::Bloodthirst) as f32;
    let earned = kills as f32 * balance.bloodthirst_cadence_per_kill;
    stacks * earned.min(balance.bloodthirst_max_cadence)
}

pub fn excess_damage(health: Health) -> f32 {
    (-health.current).max(0.0)
}

pub fn mercy_damage(excess: f32, decrees: &Decrees, balance: &KillBalance) -> f32 {
    excess * balance.mercy_blow_share * decrees.count(Decree::MercyBlow) as f32
}

pub fn credit_kills(
    board: Res<Board>,
    balance: Res<Balance>,
    report: Res<BattleReport>,
    fallen: Query<
        (
            Entity,
            &Team,
            &Health,
            &Transform,
            Option<&LastAttacker>,
            Option<&KillClaim>,
        ),
        With<Unit>,
    >,
    members: Query<&SquadMember>,
    buildings: Query<&BoardBuilding>,
    mut killed: MessageWriter<EnemyKilled>,
) {
    for (enemy, team, health, transform, attacker, claim) in &fallen {
        if *team != Team::Enemy || !health.is_dead() {
            continue;
        }
        let attacker = attacker.map(|attacker| attacker.0);
        let striker = attacker.map(|attacker| {
            let squad = members.get(attacker).ok().map(|member| member.lot);
            match buildings.get(attacker) {
                Ok(building) => Blow::Tower(building.lot),
                Err(_) => Blow::Troop(squad.or(report.source(attacker))),
            }
        });
        let credit = resolved_credit(claim.map(|claim| claim.0), striker);
        let trophies = credit.lot().map_or(0, |lot| {
            upgrade_boost(&board, lot, &balance.board.upgrades).trophies
        });
        killed.write(EnemyKilled {
            enemy,
            position: transform.translation.truncate(),
            credit,
            attacker: attacker.filter(|_| claim.is_none()),
            count: kill_count(trophies, &balance.board.upgrades),
            excess: excess_damage(*health),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_kill_belongs_to_the_squad_or_tower_that_struck_and_to_nobody_from_a_power() {
        let lot = Lot::new(1, 2);
        assert_eq!(kill_credit(Blow::Troop(Some(lot))), KillCredit::Squad(lot));
        assert_eq!(kill_credit(Blow::Troop(None)), KillCredit::Nobody);
        assert_eq!(kill_credit(Blow::Tower(lot)), KillCredit::Tower(lot));
        assert_eq!(kill_credit(Blow::Power), KillCredit::Nobody);
        assert_eq!(
            kill_credit(Blow::Explosion(Some(lot))),
            KillCredit::Squad(lot)
        );
        assert_eq!(kill_credit(Blow::Explosion(None)), KillCredit::Nobody);
        assert_eq!(KillCredit::Tower(lot).lot(), Some(lot));
        assert_eq!(KillCredit::Nobody.lot(), None);
    }

    #[test]
    fn a_claimed_kill_overrides_the_last_attacker() {
        let squad = KillCredit::Squad(Lot::new(0, 0));
        let striker = Blow::Tower(Lot::new(2, 2));
        assert_eq!(resolved_credit(Some(squad), Some(striker)), squad);
        assert_eq!(
            resolved_credit(Some(KillCredit::Nobody), Some(striker)),
            KillCredit::Nobody
        );
        assert_eq!(
            resolved_credit(None, Some(striker)),
            KillCredit::Tower(Lot::new(2, 2))
        );
        assert_eq!(resolved_credit(None, None), KillCredit::Nobody);
    }

    #[test]
    fn only_the_blow_that_takes_the_last_health_slays() {
        let alive = Health {
            current: 5.0,
            max: 10.0,
        };
        let dead = Health {
            current: -3.0,
            max: 10.0,
        };
        assert!(slain(alive, dead));
        assert!(!slain(alive, alive));
        assert!(!slain(dead, dead));
    }

    #[test]
    fn bloodthirst_adds_cadence_per_kill_up_to_the_cap_per_stack() {
        let b = KillBalance {
            bloodthirst_cadence_per_kill: 0.04,
            bloodthirst_max_cadence: 0.6,
            ..Default::default()
        };
        let none = Decrees::default();
        let one = Decrees::with(&[Decree::Bloodthirst]);
        let two = Decrees::with(&[Decree::Bloodthirst, Decree::Bloodthirst]);
        assert_eq!(bloodthirst_cadence(5, &none, &b), 0.0);
        assert!((bloodthirst_cadence(5, &one, &b) - 0.2).abs() < 1e-6);
        assert!((bloodthirst_cadence(100, &one, &b) - 0.6).abs() < 1e-6);
        assert!((bloodthirst_cadence(5, &two, &b) - 0.4).abs() < 1e-6);
        assert!((bloodthirst_cadence(100, &two, &b) - 1.2).abs() < 1e-6);
    }

    #[test]
    fn the_mercy_blow_carries_only_the_damage_past_the_kill() {
        let b = KillBalance::default();
        let none = Decrees::default();
        let one = Decrees::with(&[Decree::MercyBlow]);
        let two = Decrees::with(&[Decree::MercyBlow, Decree::MercyBlow]);
        let overkilled = Health {
            current: -7.0,
            max: 20.0,
        };
        let exact = Health {
            current: 0.0,
            max: 20.0,
        };
        let alive = Health {
            current: 3.0,
            max: 20.0,
        };
        assert_eq!(excess_damage(overkilled), 7.0);
        assert_eq!(excess_damage(exact), 0.0);
        assert_eq!(excess_damage(alive), 0.0);
        assert_eq!(mercy_damage(7.0, &none, &b), 0.0);
        assert_eq!(mercy_damage(7.0, &one, &b), 7.0);
        assert_eq!(mercy_damage(7.0, &two, &b), 14.0);
    }

    mod sim {
        use super::*;
        use crate::board::squads::SquadMember;
        use crate::board::{Construction, ConstructionKind};
        use crate::buildings::tower::TowerGun;
        use crate::cards::CardId;
        use crate::cards::powers::UsePower;
        use crate::cards::card_def;
        use crate::cards::effects::PlayerCards;
        use crate::core::balance::Balance;
        use crate::core::grid::{tile_center, world_to_tile};
        use crate::core::sim::Sim;
        use crate::units::UnitKind;
        use crate::units::combat::{DamageScale, LastAttacker, Target};
        use bevy::ecs::message::Messages;

        const LOT: Lot = Lot::new(1, 1);
        const OTHER: Lot = Lot::new(2, 2);

        fn squad_troop(sim: &mut Sim, lot: Lot, tile: IVec2) -> Entity {
            let troop = sim.spawn_player(UnitKind::Warrior, tile);
            sim.world_mut().entity_mut(troop).insert(SquadMember { lot });
            troop
        }

        fn idle_troop(sim: &mut Sim, lot: Lot, tile: IVec2) -> Entity {
            let troop = squad_troop(sim, lot, tile);
            sim.world_mut().entity_mut(troop).insert(DamageScale(0.0));
            troop
        }

        fn weak_enemy(sim: &mut Sim, tile: IVec2, health: f32) -> Entity {
            let enemy = sim.spawn_enemy(UnitKind::Warrior, tile);
            sim.world_mut().entity_mut(enemy).insert(DamageScale(0.0));
            sim.edit::<Health>(enemy, |h| h.current = health);
            enemy
        }

        fn board_tower(sim: &mut Sim, lot: Lot) -> IVec2 {
            sim.world_mut()
                .resource_mut::<Board>()
                .place(lot, Construction::new(ConstructionKind::Tower));
            sim.step();
            sim.step();
            let center = sim
                .world_mut()
                .query::<&TowerGun>()
                .single(sim.world())
                .expect("one tower")
                .center;
            world_to_tile(center)
        }

        fn kills_within(sim: &mut Sim, secs: f32) -> Vec<EnemyKilled> {
            let mut cursor = sim.world().resource::<Messages<EnemyKilled>>().get_cursor();
            let mut kills = Vec::new();
            sim.run_until(secs, |sim| {
                let messages = sim.world().resource::<Messages<EnemyKilled>>();
                kills.extend(cursor.read(messages).copied());
                false
            });
            kills
        }

        fn credits_within(sim: &mut Sim, secs: f32) -> Vec<KillCredit> {
            kills_within(sim, secs)
                .into_iter()
                .map(|kill| kill.credit)
                .collect()
        }

        #[test]
        fn a_kill_goes_to_the_squad_of_the_troop_that_struck() {
            let mut sim = Sim::new();
            let troop = squad_troop(&mut sim, LOT, IVec2::new(4, 4));
            let enemy = weak_enemy(&mut sim, IVec2::new(5, 4), 1.0);
            sim.world_mut().entity_mut(troop).insert(Target(enemy));
            assert_eq!(credits_within(&mut sim, 3.0), vec![KillCredit::Squad(LOT)]);
            assert!(!sim.is_alive(enemy));
        }

        #[test]
        fn a_kill_goes_to_the_tower_that_shot() {
            let mut sim = Sim::new();
            let tile = board_tower(&mut sim, LOT);
            weak_enemy(&mut sim, tile + IVec2::new(3, 0), 1.0);
            assert_eq!(credits_within(&mut sim, 3.0), vec![KillCredit::Tower(LOT)]);
        }

        #[test]
        fn a_kill_by_a_power_belongs_to_nobody_even_after_a_troop_struck() {
            let mut sim = Sim::new();
            let slots = sim.resource::<Balance>().cards.max_power_slots;
            sim.world_mut()
                .resource_mut::<PlayerCards>()
                .collection
                .take_power(CardId::Explosion, slots);
            let troop = idle_troop(&mut sim, LOT, IVec2::new(4, 4));
            let enemy = weak_enemy(&mut sim, IVec2::new(12, 8), 10.0);
            sim.world_mut().entity_mut(enemy).insert(LastAttacker(troop));
            sim.step();
            assert!(card_def(CardId::Explosion).values.amount > 10.0);
            sim.world_mut().write_message(UsePower {
                slot: 0,
                target: Some(tile_center(IVec2::new(12, 8))),
            });
            assert_eq!(credits_within(&mut sim, 0.5), vec![KillCredit::Nobody]);
        }

        #[test]
        fn the_explosive_death_gives_the_kill_to_the_squad_of_the_troop_that_exploded() {
            let mut sim = Sim::new();
            sim.world_mut()
                .insert_resource(Decrees::with(&[Decree::ExplosiveDeath]));
            let martyr = idle_troop(&mut sim, LOT, IVec2::new(10, 10));
            let striker = idle_troop(&mut sim, OTHER, IVec2::new(3, 3));
            let enemy = weak_enemy(&mut sim, IVec2::new(11, 10), 10.0);
            sim.world_mut()
                .entity_mut(enemy)
                .insert(LastAttacker(striker));
            sim.edit::<Health>(martyr, |h| h.current = 0.0);
            assert_eq!(credits_within(&mut sim, 0.5), vec![KillCredit::Squad(LOT)]);
            assert!(!sim.is_alive(enemy));
        }
    }
}
