use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::buildings::tower::TowerGun;
use crate::buildings::{Building, BuildingKind};
use crate::units::UnitKind;
use crate::units::damage::{DamageOrigin, Hit, damage_origin};

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct DamageGuard(pub f32);

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct ArrowGuard(pub f32);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DamageSource {
    Unit(UnitKind),
    Tower,
    Unknown,
}

impl DamageSource {
    pub fn shoots_arrows(self) -> bool {
        matches!(self, Self::Unit(UnitKind::Archer) | Self::Tower)
    }
}

pub fn damage_source(kind: Option<UnitKind>, is_tower: bool) -> DamageSource {
    match kind {
        Some(kind) => DamageSource::Unit(kind),
        None if is_tower => DamageSource::Tower,
        None => DamageSource::Unknown,
    }
}

#[derive(SystemParam)]
pub struct Attackers<'w, 's> {
    attackers: Query<
        'w,
        's,
        (
            Option<&'static UnitKind>,
            Has<TowerGun>,
            Option<&'static Building>,
        ),
    >,
}

impl Attackers<'_, '_> {
    pub fn source(&self, attacker: Entity) -> DamageSource {
        self.attackers
            .get(attacker)
            .map_or(DamageSource::Unknown, |(kind, is_tower, _)| {
                damage_source(kind.copied(), is_tower)
            })
    }

    pub fn origin(&self, attacker: Entity) -> DamageOrigin {
        self.attackers
            .get(attacker)
            .map_or(DamageOrigin::Unknown, |(kind, is_tower, building)| {
                let is_castle = building.is_some_and(|b| b.kind == BuildingKind::Castle);
                damage_origin(kind.is_some(), is_tower, is_castle)
            })
    }

    pub fn strike(&self, attacker: Entity, amount: f32) -> Hit {
        Hit::strike(amount, self.origin(attacker), self.source(attacker))
    }
}

pub fn guarded_damage(
    damage: f32,
    source: DamageSource,
    guard: Option<&DamageGuard>,
    arrow_guard: Option<&ArrowGuard>,
) -> f32 {
    let against_all = guard.map_or(0.0, |guard| guard.0);
    let against_arrows = if source.shoots_arrows() {
        arrow_guard.map_or(0.0, |guard| guard.0)
    } else {
        0.0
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
    const ARCHER: DamageSource = DamageSource::Unit(UnitKind::Archer);
    const WARRIOR: DamageSource = DamageSource::Unit(UnitKind::Warrior);

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    #[test]
    fn unguarded_units_take_the_full_blow() {
        assert_eq!(guarded_damage(20.0, ARCHER, None, None), 20.0);
        assert_eq!(
            guarded_damage(20.0, DamageSource::Unknown, None, None),
            20.0
        );
    }

    #[test]
    fn the_guard_reduces_damage_from_any_source() {
        for attacker in [WARRIOR, ARCHER, DamageSource::Unknown] {
            assert!(close(
                guarded_damage(20.0, attacker, Some(&GUARD), None),
                13.0
            ));
        }
    }

    #[test]
    fn the_shield_wall_only_stops_arrows() {
        let arrow = guarded_damage(20.0, ARCHER, None, Some(&WALL));
        assert!(close(arrow, 10.0));
        for attacker in [
            WARRIOR,
            DamageSource::Unit(UnitKind::Lancer),
            DamageSource::Unknown,
        ] {
            assert_eq!(guarded_damage(20.0, attacker, None, Some(&WALL)), 20.0);
        }
    }

    #[test]
    fn tower_arrows_are_stopped_like_archer_arrows() {
        assert_eq!(damage_source(None, true), DamageSource::Tower);
        assert_eq!(damage_source(Some(UnitKind::Archer), false), ARCHER);
        assert_eq!(damage_source(None, false), DamageSource::Unknown);
        let arrow = guarded_damage(20.0, DamageSource::Tower, None, Some(&WALL));
        assert!(close(arrow, 10.0));
    }

    #[test]
    fn both_guards_multiply_against_arrows() {
        let arrow = guarded_damage(20.0, ARCHER, Some(&GUARD), Some(&WALL));
        assert!(close(arrow, 20.0 * 0.65 * 0.5));
        let blade = guarded_damage(20.0, WARRIOR, Some(&GUARD), Some(&WALL));
        assert!(close(blade, 13.0));
    }

    #[test]
    fn a_reduction_never_heals_nor_amplifies() {
        assert_eq!(
            guarded_damage(20.0, DamageSource::Unknown, Some(&DamageGuard(1.5)), None),
            0.0
        );
        assert_eq!(
            guarded_damage(20.0, DamageSource::Unknown, Some(&DamageGuard(-1.0)), None),
            20.0
        );
    }
}
