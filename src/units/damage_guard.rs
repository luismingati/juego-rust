use bevy::prelude::*;

use crate::units::UnitKind;

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct DamageGuard(pub f32);

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct ArrowGuard(pub f32);

pub fn guarded_damage(
    damage: f32,
    attacker: Option<UnitKind>,
    guard: Option<&DamageGuard>,
    arrow_guard: Option<&ArrowGuard>,
) -> f32 {
    let against_all = guard.map_or(0.0, |guard| guard.0);
    let against_arrows = match attacker {
        Some(UnitKind::Archer) => arrow_guard.map_or(0.0, |guard| guard.0),
        _ => 0.0,
    };
    damage * kept_fraction(against_all) * kept_fraction(against_arrows)
}

fn kept_fraction(reduction: f32) -> f32 {
    1.0 - reduction.clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const GUARD: DamageGuard = DamageGuard(0.35);
    const WALL: ArrowGuard = ArrowGuard(0.5);

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    #[test]
    fn unguarded_units_take_the_full_blow() {
        assert_eq!(
            guarded_damage(20.0, Some(UnitKind::Archer), None, None),
            20.0
        );
        assert_eq!(guarded_damage(20.0, None, None, None), 20.0);
    }

    #[test]
    fn the_guard_reduces_damage_from_any_source() {
        for attacker in [Some(UnitKind::Warrior), Some(UnitKind::Archer), None] {
            assert!(close(
                guarded_damage(20.0, attacker, Some(&GUARD), None),
                13.0
            ));
        }
    }

    #[test]
    fn the_shield_wall_only_stops_arrows() {
        let arrow = guarded_damage(20.0, Some(UnitKind::Archer), None, Some(&WALL));
        assert!(close(arrow, 10.0));
        for attacker in [Some(UnitKind::Warrior), Some(UnitKind::Lancer), None] {
            assert_eq!(guarded_damage(20.0, attacker, None, Some(&WALL)), 20.0);
        }
    }

    #[test]
    fn both_guards_multiply_against_arrows() {
        let arrow = guarded_damage(20.0, Some(UnitKind::Archer), Some(&GUARD), Some(&WALL));
        assert!(close(arrow, 20.0 * 0.65 * 0.5));
        let blade = guarded_damage(20.0, Some(UnitKind::Warrior), Some(&GUARD), Some(&WALL));
        assert!(close(blade, 13.0));
    }

    #[test]
    fn a_reduction_never_heals_nor_amplifies() {
        assert_eq!(
            guarded_damage(20.0, None, Some(&DamageGuard(1.5)), None),
            0.0
        );
        assert_eq!(
            guarded_damage(20.0, None, Some(&DamageGuard(-1.0)), None),
            20.0
        );
    }
}
