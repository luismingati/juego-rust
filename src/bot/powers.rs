use bevy::math::Vec2;

use crate::cards::powers::{PowerCharges, UsePower, in_area};
use crate::cards::{CardCollection, CardId, PowerSlot};
use crate::units::battle_cry::BattleStage;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CryWatch {
    formed: bool,
}

impl CryWatch {
    pub fn sounded(&mut self, stage: BattleStage) -> bool {
        let sounded = self.formed && !stage.is_forming();
        self.formed = stage.is_forming();
        sounded
    }
}

pub fn mass_center(positions: &[Vec2]) -> Option<Vec2> {
    if positions.is_empty() {
        return None;
    }
    Some(positions.iter().sum::<Vec2>() / positions.len() as f32)
}

pub fn cry_volley(
    collection: &CardCollection,
    charges: &PowerCharges,
    enemies: &[Vec2],
) -> Vec<UsePower> {
    let center = mass_center(enemies);
    collection
        .powers()
        .iter()
        .enumerate()
        .filter(|(_, power)| power.card != CardId::DivineHeal)
        .flat_map(|(slot, power)| {
            let target = center.filter(|_| power.needs_target());
            let usable = target.is_some() || !power.needs_target();
            let uses = match usable {
                true => charges.remaining(collection, slot),
                false => 0,
            };
            (0..uses).map(move |_| UsePower { slot, target })
        })
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LivingTroop {
    pub position: Vec2,
    pub wounded: bool,
}

pub fn heal_slot(collection: &CardCollection, charges: &PowerCharges) -> Option<usize> {
    collection
        .power_slot_of(CardId::DivineHeal)
        .filter(|slot| charges.remaining(collection, *slot) > 0)
}

pub fn heal_shot(slot: usize, power: &PowerSlot, troops: &[LivingTroop]) -> Option<UsePower> {
    let center = heal_target(troops, power.area_radius().unwrap_or_default())?;
    let target = power.needs_target().then_some(center);
    Some(UsePower { slot, target })
}

fn heal_target(troops: &[LivingTroop], radius: f32) -> Option<Vec2> {
    let wounded: Vec<Vec2> = troops
        .iter()
        .filter(|troop| troop.wounded)
        .map(|troop| troop.position)
        .collect();
    if wounded.len() * 2 < troops.len() {
        return None;
    }
    let reached = |center: Vec2| {
        wounded
            .iter()
            .filter(|position| in_area(center, radius, **position))
            .count()
    };
    wounded
        .iter()
        .copied()
        .max_by_key(|center| reached(*center))
}

#[cfg(test)]
mod tests {
    use super::*;

    const RADIUS: f32 = 10.0;

    fn troops(wounded: &[f32], healthy: &[f32]) -> Vec<LivingTroop> {
        let at = |wounded: bool| {
            move |x: &f32| LivingTroop {
                position: Vec2::new(*x, 0.0),
                wounded,
            }
        };
        let hurt = wounded.iter().map(at(true));
        hurt.chain(healthy.iter().map(at(false))).collect()
    }

    #[test]
    fn the_heal_waits_until_half_of_the_living_troops_are_wounded() {
        assert_eq!(heal_target(&[], RADIUS), None);
        assert_eq!(heal_target(&troops(&[], &[0.0, 1.0]), RADIUS), None);
        assert_eq!(heal_target(&troops(&[0.0], &[1.0, 2.0]), RADIUS), None);
        let half = troops(&[5.0], &[1.0]);
        assert_eq!(heal_target(&half, RADIUS), Some(Vec2::new(5.0, 0.0)));
        let most = troops(&[5.0, 6.0], &[1.0]);
        assert!(heal_target(&most, RADIUS).is_some());
    }

    #[test]
    fn the_heal_is_aimed_where_it_reaches_the_most_wounded() {
        let scattered = troops(&[0.0, 100.0, 108.0, 116.0, 300.0], &[0.0, 1.0, 2.0]);
        assert_eq!(heal_target(&scattered, RADIUS), Some(Vec2::new(108.0, 0.0)));
    }

    #[test]
    fn from_the_tenth_copy_the_heal_waits_for_the_wounded_but_takes_no_target() {
        let half = troops(&[5.0], &[1.0]);
        let shot = |copies: usize, troops: &[LivingTroop]| {
            let collection = powers(&vec![CardId::DivineHeal; copies]);
            heal_shot(0, &collection.powers()[0], troops)
        };
        let used = |target| Some(UsePower { slot: 0, target });
        assert_eq!(shot(9, &half), used(Some(Vec2::new(5.0, 0.0))));
        assert_eq!(shot(10, &half), used(None));
        assert_eq!(shot(10, &troops(&[], &[1.0])), None);
    }

    #[test]
    fn the_heal_is_kept_out_of_the_volley_of_the_cry() {
        let collection = powers(&[CardId::DivineHeal, CardId::Explosion]);
        let mut charges = PowerCharges::default();
        let volley = cry_volley(&collection, &charges, &[Vec2::ZERO]);
        assert!(!volley.is_empty());
        assert!(volley.iter().all(|shot| shot.slot == 1));
        assert_eq!(heal_slot(&collection, &charges), Some(0));
        while charges.spend(&collection, 0).is_some() {}
        assert_eq!(heal_slot(&collection, &charges), None);
    }

    const SLOTS: usize = 4;

    fn forming() -> BattleStage {
        BattleStage::Forming {
            elapsed: 1.0,
            enrolled: true,
        }
    }

    fn powers(cards: &[CardId]) -> CardCollection {
        let mut collection = CardCollection::default();
        for card in cards {
            collection.take_power(*card, SLOTS);
        }
        collection
    }

    #[test]
    fn the_cry_sounds_once_when_the_formation_gives_way_to_the_fight() {
        let mut watch = CryWatch::default();
        assert!(!watch.sounded(BattleStage::Fighting));
        assert!(!watch.sounded(BattleStage::Fighting));
        assert!(!watch.sounded(forming()));
        assert!(!watch.sounded(forming()));
        assert!(watch.sounded(BattleStage::Fighting));
        assert!(!watch.sounded(BattleStage::Fighting));
    }

    #[test]
    fn the_mass_center_is_the_mean_of_the_enemy_positions() {
        assert_eq!(mass_center(&[]), None);
        let enemies = [
            Vec2::new(0.0, 0.0),
            Vec2::new(4.0, 0.0),
            Vec2::new(2.0, 6.0),
        ];
        assert_eq!(mass_center(&enemies), Some(Vec2::new(2.0, 2.0)));
    }

    #[test]
    fn every_use_of_every_power_is_aimed_at_the_mass_center() {
        let mut collection = powers(&[CardId::ArrowRain, CardId::Explosion]);
        collection.take_power(CardId::Explosion, SLOTS);
        let uses_of = |slot: usize| collection.uses_per_battle(slot) as usize;
        let enemies = [Vec2::new(10.0, 2.0), Vec2::new(20.0, 4.0)];
        let volley = cry_volley(&collection, &PowerCharges::default(), &enemies);
        let center = Some(Vec2::new(15.0, 3.0));
        assert_eq!(volley.len(), uses_of(0) + uses_of(1));
        assert!(volley.iter().all(|shot| shot.target == center));
        assert_eq!(
            volley.iter().filter(|shot| shot.slot == 1).count(),
            uses_of(1)
        );
    }

    #[test]
    fn spent_uses_are_not_fired_again() {
        let collection = powers(&[CardId::ArrowRain]);
        let mut charges = PowerCharges::default();
        while charges.spend(&collection, 0).is_some() {}
        let volley = cry_volley(&collection, &charges, &[Vec2::ZERO]);
        assert!(volley.is_empty());
    }

    #[test]
    fn without_enemies_only_the_untargeted_war_cry_is_used() {
        let collection = powers(&[CardId::ArrowRain, CardId::WarCry]);
        let volley = cry_volley(&collection, &PowerCharges::default(), &[]);
        assert!(!volley.is_empty());
        assert!(
            volley
                .iter()
                .all(|shot| shot.slot == 1 && shot.target.is_none())
        );
        assert!(collection.powers()[0].needs_target());
    }
}
