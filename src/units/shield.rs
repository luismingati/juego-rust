use bevy::prelude::*;

use crate::units::combat::Health;

#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct Shield {
    pub amount: f32,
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
            },
            to_health: 0.0,
            broken: None,
        };
    }
    Absorption {
        shield: Shield::default(),
        to_health: damage - taken,
        broken: Some(absorbed),
    }
}

pub fn shield_cap(health: Health, cap: f32) -> f32 {
    health.max * cap.max(0.0)
}

pub fn mended(health: Health, shield: Shield, amount: f32, cap: f32) -> (Health, Shield) {
    let total = health.current + amount.max(0.0);
    let mended = Health {
        current: total.min(health.max),
        max: health.max,
    };
    let room = (shield_cap(health, cap) - shield.amount).max(0.0);
    let gained = (total - health.max).clamp(0.0, room);
    let shield = Shield {
        amount: shield.amount + gained,
        absorbed: shield.absorbed,
    };
    (mended, shield)
}

pub fn takes_healing(health: Health, shield: Shield, cap: f32) -> bool {
    !health.is_dead() && (health.is_wounded() || shield.amount < shield_cap(health, cap))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::units::UnitKind;
    use crate::units::damage_guard::{DamageGuard, DamageSource, guarded_damage};

    fn shield(amount: f32) -> Shield {
        Shield {
            amount,
            absorbed: 0.0,
        }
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
}
