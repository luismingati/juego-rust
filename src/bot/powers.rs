use bevy::math::Vec2;

use crate::cards::CardCollection;
use crate::cards::powers::{PowerCharges, UsePower, needs_target};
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
        .flat_map(|(slot, power)| {
            let target = center.filter(|_| needs_target(power.card));
            let usable = target.is_some() || !needs_target(power.card);
            let uses = match usable {
                true => charges.remaining(collection, slot),
                false => 0,
            };
            (0..uses).map(move |_| UsePower { slot, target })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::CardId;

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
        let uses_of = |slot: usize| collection.powers()[slot].uses_per_round as usize;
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
        assert!(needs_target(CardId::ArrowRain));
    }
}
