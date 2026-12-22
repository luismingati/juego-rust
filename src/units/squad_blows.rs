use std::collections::BTreeMap;

use bevy::prelude::*;

use crate::board::Lot;
use crate::board::influence::{UpgradeBoost, boosted};
use crate::board::squads::SquadMember;
use crate::cards::decrees::{Decree, Decrees};
use crate::core::balance::Balance;
use crate::rounds::RunPhase;
use crate::units::UnitKind;
use crate::units::combat::{CombatStep, Swing, resolve_attacks};

pub struct SquadBlowsPlugin;

impl Plugin for SquadBlowsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SquadBlows>()
            .add_systems(OnEnter(RunPhase::Battle), forget_blows)
            .add_systems(
                FixedUpdate,
                strengthen_tenth_blows
                    .after(resolve_attacks)
                    .in_set(CombatStep::Resolve),
            );
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SquadBlowBalance {
    pub blows_per_strong_one: u32,
    pub strong_blow_factor: f32,
}

impl Default for SquadBlowBalance {
    fn default() -> Self {
        Self {
            blows_per_strong_one: 10,
            strong_blow_factor: 5.0,
        }
    }
}

#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct SquadBlows {
    counts: BTreeMap<Lot, u32>,
}

impl SquadBlows {
    pub fn strike(&mut self, lot: Lot) -> u32 {
        let count = self.counts.entry(lot).or_default();
        *count += 1;
        *count
    }
}

pub fn blow_factor(blow: u32, copies: u32, balance: &SquadBlowBalance) -> f32 {
    let strong = blow > 0 && blow.is_multiple_of(balance.blows_per_strong_one);
    match strong && copies > 0 {
        true => strong_blow(copies, balance),
        false => 1.0,
    }
}

pub fn strong_blow(copies: u32, balance: &SquadBlowBalance) -> f32 {
    copies as f32 * balance.strong_blow_factor
}

pub fn blade_damage(kind: UnitKind, boost: Option<&UpgradeBoost>, balance: &Balance) -> f32 {
    boosted(*balance.combat(kind), boost).damage
}

pub fn strongest_blade<T>(blades: impl IntoIterator<Item = (T, f32)>) -> Option<(T, f32)> {
    blades
        .into_iter()
        .filter(|(_, damage)| *damage > 0.0)
        .reduce(|best, next| if next.1 > best.1 { next } else { best })
}

pub fn blade_factor(own: f32, strongest: Option<f32>) -> f32 {
    match strongest {
        Some(strongest) if own > 0.0 => (strongest / own).max(1.0),
        _ => 1.0,
    }
}

fn forget_blows(mut blows: ResMut<SquadBlows>) {
    *blows = SquadBlows::default();
}

fn strengthen_tenth_blows(
    balance: Res<Balance>,
    decrees: Res<Decrees>,
    members: Query<&SquadMember>,
    mut swings: MessageMutator<Swing>,
    mut blows: ResMut<SquadBlows>,
) {
    let copies = decrees.count(Decree::TenthBlow);
    for swing in swings.read() {
        if let Ok(member) = members.get(swing.attacker)
            && copies > 0
        {
            swing.damage *= blow_factor(blows.strike(member.lot), copies, &balance.squad_blows);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::CardId;
    use crate::cards::hand::{Hand, PlayCard, RerollHand};
    use crate::cards::{CardCollection, Kingdom, Refusal, playable_somewhere};
    use crate::core::sim::Sim;
    use crate::economy::Treasury;
    use crate::rounds::StartBattle;
    use crate::units::combat::Health;
    use bevy::ecs::message::{MessageCursor, Messages};

    fn balance() -> SquadBlowBalance {
        SquadBlowBalance::default()
    }

    #[test]
    fn every_tenth_blow_is_strong_and_copies_add_up() {
        let strong: Vec<u32> = (0..=30)
            .filter(|blow| blow_factor(*blow, 1, &balance()) == 5.0)
            .collect();
        assert_eq!(strong, [10, 20, 30]);
        assert_eq!(blow_factor(10, 2, &balance()), 10.0);
        assert_eq!(blow_factor(10, 0, &balance()), 1.0);
        assert_eq!(blow_factor(9, 3, &balance()), 1.0);
    }

    #[test]
    fn the_strongest_blade_ignores_the_unarmed_and_never_weakens() {
        assert_eq!(
            strongest_blade([(1, 4.0), (2, 9.0), (3, 9.0)]),
            Some((2, 9.0))
        );
        assert_eq!(strongest_blade([(1, 0.0)]), None);
        assert_eq!(blade_factor(4.0, Some(10.0)), 2.5);
        assert_eq!(blade_factor(10.0, Some(10.0)), 1.0);
        assert_eq!(blade_factor(0.0, Some(10.0)), 1.0);
        assert_eq!(blade_factor(4.0, None), 1.0);
    }

    const WEAK: Lot = Lot::new(0, 0);
    const STRONG: Lot = Lot::new(1, 0);

    struct Drill {
        sim: Sim,
        swings: MessageCursor<Swing>,
    }

    impl Drill {
        fn new(decrees: &[Decree]) -> Self {
            let mut sim = Sim::with_balance(|b| {
                b.warrior_combat.max_health = 1e6;
                b.archer_combat.max_health = 1e6;
            });
            sim.world_mut().insert_resource(Decrees::with(decrees));
            Self {
                sim,
                swings: MessageCursor::default(),
            }
        }

        fn troop(&mut self, kind: UnitKind, lot: Lot, row: i32, damage: f32) -> Entity {
            let troop = self.sim.spawn_player(kind, IVec2::new(12, row));
            let foe = self.sim.spawn_enemy(UnitKind::Monk, IVec2::new(13, row));
            self.sim
                .world_mut()
                .entity_mut(foe)
                .insert(Health::full(1e6));
            self.sim.world_mut().entity_mut(troop).insert((
                SquadMember { lot },
                UpgradeBoost {
                    damage,
                    ..default()
                },
            ));
            troop
        }

        fn step(&mut self) -> Vec<Swing> {
            self.sim.step();
            self.swings
                .read(self.sim.world().resource::<Messages<Swing>>())
                .copied()
                .collect()
        }

        fn blows(&mut self, secs: f32) -> Vec<Swing> {
            let steps = (secs * 60.0) as usize;
            (0..steps).flat_map(|_| self.step()).collect()
        }
    }

    fn strong_blows(blows: &[Swing], attackers: &[Entity]) -> Vec<usize> {
        let mine: Vec<&Swing> = blows
            .iter()
            .filter(|blow| attackers.contains(&blow.attacker))
            .collect();
        let usual = mine[0].damage;
        mine.iter()
            .enumerate()
            .filter(|(_, blow)| (blow.damage - 5.0 * usual).abs() < 1e-3)
            .map(|(index, _)| index + 1)
            .collect()
    }

    #[test]
    fn two_troops_of_a_squad_share_the_count_and_squads_do_not() {
        let mut drill = Drill::new(&[Decree::TenthBlow]);
        let pair = [4, 6].map(|row| drill.troop(UnitKind::Warrior, WEAK, row, 0.0));
        let alone = [drill.troop(UnitKind::Warrior, STRONG, 9, 0.0)];
        let blows = drill.blows(12.0);
        assert_eq!(strong_blows(&blows, &pair).first(), Some(&10));
        assert!(
            strong_blows(&blows, &pair)
                .iter()
                .all(|blow| blow % 10 == 0)
        );
        let mine = blows
            .iter()
            .filter(|blow| blow.attacker == alone[0])
            .count();
        assert_eq!(strong_blows(&blows, &alone).len(), mine / 10);
    }

    #[test]
    fn a_volley_counts_as_one_blow() {
        let mut drill = Drill::new(&[Decree::TenthBlow]);
        let archer = drill.troop(UnitKind::Archer, WEAK, 6, 0.0);
        drill
            .sim
            .world_mut()
            .entity_mut(archer)
            .insert(crate::board::legendaries::Volley {
                arrows: 3,
                fraction: 0.5,
            });
        let blows = drill.blows(20.0);
        assert_eq!(strong_blows(&blows, &[archer]).first(), Some(&10));
    }

    #[test]
    fn the_next_battle_starts_counting_again() {
        let mut sim = Sim::new_run();
        sim.step();
        sim.close_the_court();
        sim.world_mut().resource_mut::<SquadBlows>().strike(WEAK);
        sim.world_mut().write_message(StartBattle);
        sim.step();
        sim.step();
        assert_eq!(sim.resource::<SquadBlows>(), SquadBlows::default());
    }

    fn damage_of(blows: &[Swing], attacker: Entity) -> f32 {
        blows
            .iter()
            .rev()
            .find(|blow| blow.attacker == attacker)
            .expect("ataque")
            .damage
    }

    #[test]
    fn the_weak_squad_strikes_as_the_strongest_one_standing() {
        let mut drill = Drill::new(&[Decree::SameBlade, Decree::Fury]);
        let weak = drill.troop(UnitKind::Warrior, WEAK, 4, 0.0);
        let strong = drill.troop(UnitKind::Warrior, STRONG, 6, 3.0);
        let middle = drill.troop(UnitKind::Warrior, Lot::new(2, 0), 9, 1.0);
        let base = drill.sim.resource::<Balance>().warrior_combat.damage;
        let blows = drill.blows(4.0);
        for troop in [weak, strong, middle] {
            assert!((damage_of(&blows, troop) - 4.0 * base).abs() < 1e-3);
        }
        drill
            .sim
            .edit::<Health>(weak, |health| health.current = 0.4 * health.max);
        let blows = drill.blows(4.0);
        assert!((damage_of(&blows, weak) - 6.0 * base).abs() < 1e-3);
        assert!((damage_of(&blows, middle) - 4.0 * base).abs() < 1e-3);
        drill
            .sim
            .edit::<Health>(strong, |health| health.current = 0.0);
        let blows = drill.blows(4.0);
        assert!((damage_of(&blows, middle) - 2.0 * base).abs() < 1e-3);
        assert!((damage_of(&blows, weak) - 3.0 * base).abs() < 1e-3);
    }

    #[test]
    fn the_same_blade_never_comes_twice() {
        let mut sim = Sim::new_run();
        sim.step();
        sim.close_the_court();
        sim.world_mut()
            .insert_resource(Decrees::with(&[Decree::SameBlade]));
        *sim.world_mut().resource_mut::<Hand>() = Hand::dealt(vec![CardId::SameBlade]);
        sim.world_mut().resource_mut::<Treasury>().gold = 1000;
        sim.world_mut().write_message(PlayCard {
            slot_in_hand: 0,
            lot: None,
        });
        sim.step();
        sim.step();
        let decrees = sim.resource::<Decrees>();
        assert_eq!(decrees.count(Decree::SameBlade), 1);
        assert_eq!(decrees.copyable().count(), 0);
        let board = sim.resource::<crate::board::Board>();
        let collection = CardCollection::default();
        let kingdom = Kingdom {
            board: &board,
            collection: &collection,
            decrees: &decrees,
            castle_wounded: false,
            dawn: default(),
            rules: crate::cards::run_rules::RunRules::STANDARD,
        };
        let refusal = |card| playable_somewhere(card, &kingdom).err();
        assert_eq!(
            refusal(CardId::SameBlade),
            Some(Refusal::BladeAlreadyShared)
        );
        assert_eq!(refusal(CardId::RoyalCopy), Some(Refusal::NoActiveDecree));
        sim.world_mut().write_message(RerollHand);
        sim.step();
        assert!(
            !sim.resource::<Hand>()
                .cards()
                .any(|card| card.id == CardId::SameBlade)
        );
    }
}
