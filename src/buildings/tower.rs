use bevy::prelude::*;

use crate::board::influence::{UpgradeBoost, boosted_tower};
use crate::board::stance::Stance;
use crate::board::tower_doctrines::{HeatedAim, Salvo, StormEye};
use crate::buildings::{Building, BuildingKind};
use crate::core::balance::Balance;
use crate::core::grid::footprint_rect;
use crate::game::GameSet;
use crate::units::combat::{AttackCooldown, CombatStep, Health, are_enemies, in_range};
use crate::units::role::Role;
use crate::units::spatial::SpatialGrid;
use crate::units::troops::Projectile;
use crate::units::{Faction, Team, Unit};
use crate::world::map::{Footprint, TILE};

pub struct TowerPlugin;

impl Plugin for TowerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedUpdate, arm_towers.in_set(GameSet::Ai))
            .add_systems(FixedUpdate, fire_towers.in_set(CombatStep::Resolve));
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct TowerGun {
    pub center: Vec2,
}

#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Barrage;

#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TwinShot;

pub fn twin_targets<T: Copy>(targets: &[T], shots: usize) -> Vec<T> {
    targets
        .iter()
        .chain(targets)
        .copied()
        .take(2 * shots)
        .collect()
}

const MUZZLE_HEIGHT: f32 = 1.5 * TILE;

pub fn target_priority(role: Role) -> u8 {
    match role {
        Role::Runner => 0,
        Role::Besieger => 1,
        Role::Common => 2,
    }
}

pub fn tower_target(
    from: Vec2,
    range: f32,
    candidates: impl IntoIterator<Item = (Entity, Vec2, Role)>,
) -> Option<(Entity, Vec2)> {
    tower_targets(from, range, 1, candidates).pop()
}

pub fn tower_targets(
    from: Vec2,
    range: f32,
    count: usize,
    candidates: impl IntoIterator<Item = (Entity, Vec2, Role)>,
) -> Vec<(Entity, Vec2)> {
    let mut near: Vec<(Entity, Vec2, Role)> = candidates
        .into_iter()
        .filter(|(_, pos, _)| in_range(from, *pos, range))
        .collect();
    near.sort_by(|a, b| {
        target_priority(a.2).cmp(&target_priority(b.2)).then(
            a.1.distance_squared(from)
                .total_cmp(&b.1.distance_squared(from)),
        )
    });
    near.truncate(count);
    near.into_iter()
        .map(|(entity, pos, _)| (entity, pos))
        .collect()
}

pub fn barrage_targets(
    from: Vec2,
    range: f32,
    candidates: impl IntoIterator<Item = (Entity, Vec2, Role)>,
) -> Vec<(Entity, Vec2)> {
    candidates
        .into_iter()
        .filter(|(_, pos, _)| in_range(from, *pos, range))
        .map(|(entity, pos, _)| (entity, pos))
        .collect()
}

fn barrage_or_ranked(
    from: Vec2,
    range: f32,
    barrage: bool,
    candidates: impl IntoIterator<Item = (Entity, Vec2, Role)>,
) -> Vec<(Entity, Vec2)> {
    if barrage {
        barrage_targets(from, range, candidates)
    } else {
        tower_targets(from, range, usize::MAX, candidates)
    }
}

pub fn tower_center(footprint: &Footprint) -> Vec2 {
    footprint_rect(footprint).center()
}

fn arm_towers(
    mut commands: Commands,
    towers: Query<(Entity, &Building, &Footprint), Without<TowerGun>>,
) {
    for (entity, building, footprint) in &towers {
        if building.kind == BuildingKind::Tower {
            commands.entity(entity).insert((
                TowerGun {
                    center: tower_center(footprint),
                },
                AttackCooldown::default(),
            ));
        }
    }
}

fn fire_towers(
    mut commands: Commands,
    balance: Res<Balance>,
    mut towers: Query<(
        Entity,
        &Team,
        &TowerGun,
        &mut AttackCooldown,
        Option<&UpgradeBoost>,
        Has<Barrage>,
        Option<&mut Salvo>,
        Option<&mut HeatedAim>,
        Has<StormEye>,
        Option<&Stance>,
        Has<TwinShot>,
    )>,
    spatial: Res<SpatialGrid>,
    units: Query<(Entity, &Team, &Transform, &Health, Option<&Role>), With<Unit>>,
) {
    for (tower, team, gun, mut cooldown, boost, barrage, salvo, aim, storm, stance, twin) in
        &mut towers
    {
        let stats = boosted_tower(balance.tower_attack, boost);
        let strength = stance
            .copied()
            .unwrap_or_default()
            .strength(&balance.embargoes);
        if cooldown.0 > 0.0 || stats.damage * strength <= 0.0 {
            continue;
        }
        let center = gun.center;
        let enemies = spatial
            .candidates(center, stats.range)
            .into_iter()
            .filter_map(|near| units.get(near.entity).ok())
            .filter(|(_, other, _, health, _)| are_enemies(*team, **other) && !health.is_dead())
            .map(|(entity, _, transform, _, role)| {
                (
                    entity,
                    transform.translation.truncate(),
                    role.copied().unwrap_or_default(),
                )
            });
        let mut targets = barrage_or_ranked(center, stats.range, barrage, enemies);
        if targets.is_empty() {
            continue;
        }
        let shots = match barrage {
            true => targets.len(),
            false => salvo.map_or(1, |mut salvo| salvo.next_targets()),
        };
        match twin {
            true => targets = twin_targets(&targets, shots),
            false => targets.truncate(shots),
        }
        let aimed: Vec<Entity> = targets.iter().map(|(target, _)| *target).collect();
        let heat = aim.map_or_else(|| vec![1.0; aimed.len()], |mut aim| aim.aim(&aimed, storm));
        cooldown.0 = stats.attack_interval;
        let muzzle = center + Vec2::Y * MUZZLE_HEIGHT;
        for ((target, target_pos), heat) in targets.into_iter().zip(heat) {
            commands.spawn((
                Name::new("TowerArrow"),
                Projectile {
                    shooter: tower,
                    target,
                    damage: stats.damage * heat * strength,
                    speed: balance.arrow_speed,
                    faction: Faction::Blue,
                    heading: (target_pos - muzzle).normalize_or(Vec2::X),
                },
                Transform::from_translation(muzzle.extend(0.0)),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_twin_tower_spreads_its_arrows_before_repeating_a_target() {
        assert_eq!(twin_targets(&['a', 'b', 'c'], 1), ['a', 'b']);
        assert_eq!(twin_targets(&['a'], 1), ['a', 'a']);
        assert_eq!(twin_targets(&['a', 'b'], 3), ['a', 'b', 'a', 'b']);
        assert_eq!(twin_targets(&['a', 'b'], 2), ['a', 'b', 'a', 'b']);
    }
    use crate::core::sim::Sim;
    use crate::units::UnitKind;

    const TOWER_MIN: IVec2 = IVec2::new(12, 6);

    fn tower_sim() -> Sim {
        Sim::with_balance(|b| {
            b.tower_attack.damage = 20.0;
            b.tower_attack.attack_interval = 0.5;
            b.warrior_combat.max_health = 60.0;
            b.detection_radius = 0.0;
        })
    }

    fn tiles_away(tiles: f32) -> IVec2 {
        TOWER_MIN + IVec2::new(tiles as i32, 0)
    }

    fn entity(n: u32) -> Entity {
        Entity::from_raw_u32(n).unwrap()
    }

    #[test]
    fn tower_target_picks_closest_inside_radius_among_equals() {
        let candidates = [
            (entity(1), Vec2::new(50.0, 0.0), Role::Common),
            (entity(2), Vec2::new(20.0, 0.0), Role::Common),
            (entity(3), Vec2::new(500.0, 0.0), Role::Common),
        ];
        assert_eq!(
            tower_target(Vec2::ZERO, 100.0, candidates).map(|t| t.0),
            Some(entity(2))
        );
        assert_eq!(tower_target(Vec2::ZERO, 10.0, candidates), None);
    }

    #[test]
    fn tower_target_shoots_besiegers_before_the_nearest_enemy() {
        let candidates = [
            (entity(1), Vec2::new(20.0, 0.0), Role::Common),
            (entity(2), Vec2::new(90.0, 0.0), Role::Besieger),
            (entity(3), Vec2::new(60.0, 0.0), Role::Besieger),
        ];
        assert_eq!(
            tower_target(Vec2::ZERO, 100.0, candidates).map(|t| t.0),
            Some(entity(3))
        );
        assert_eq!(
            tower_target(Vec2::ZERO, 50.0, candidates).map(|t| t.0),
            Some(entity(1))
        );
    }

    #[test]
    fn tower_target_shoots_runners_before_besiegers_and_the_nearest_enemy() {
        let candidates = [
            (entity(1), Vec2::new(20.0, 0.0), Role::Common),
            (entity(2), Vec2::new(40.0, 0.0), Role::Besieger),
            (entity(3), Vec2::new(90.0, 0.0), Role::Runner),
        ];
        assert_eq!(
            tower_target(Vec2::ZERO, 100.0, candidates).map(|t| t.0),
            Some(entity(3))
        );
        assert_eq!(
            tower_target(Vec2::ZERO, 60.0, candidates).map(|t| t.0),
            Some(entity(2))
        );
    }

    #[test]
    fn a_barrage_marks_every_enemy_in_range_at_once() {
        let entity = |n: u32| Entity::from_raw_u32(n).unwrap();
        let near = (entity(1), Vec2::new(50.0, 0.0), Role::Common);
        let runner = (entity(2), Vec2::new(0.0, 90.0), Role::Runner);
        let far = (entity(3), Vec2::new(500.0, 0.0), Role::Common);
        assert_eq!(
            barrage_targets(Vec2::ZERO, 100.0, [near, far, runner]),
            vec![(near.0, near.1), (runner.0, runner.1)]
        );
        assert!(barrage_targets(Vec2::ZERO, 100.0, [far]).is_empty());
    }

    #[test]
    fn runners_outrank_besiegers_who_outrank_common_enemies() {
        assert!(target_priority(Role::Runner) < target_priority(Role::Besieger));
        assert!(target_priority(Role::Besieger) < target_priority(Role::Common));
    }

    #[test]
    fn tower_outranges_the_archer() {
        let balance = Balance::default();
        assert!(balance.tower_attack.range > balance.archer_combat.range);
    }

    #[test]
    fn tower_shoots_and_kills_enemy_in_range() {
        let mut sim = tower_sim();
        sim.spawn_building(BuildingKind::Tower, TOWER_MIN);
        let enemy = sim.spawn_enemy(UnitKind::Warrior, tiles_away(5.0));
        sim.step();
        let arrows = sim.count::<Projectile>();
        assert!(arrows > 0);
        assert!(sim.run_until(10.0, |sim| !sim.is_alive(enemy)));
    }

    #[test]
    fn tower_ignores_enemy_out_of_range() {
        let mut sim = tower_sim();
        sim.spawn_building(BuildingKind::Tower, TOWER_MIN);
        let range_tiles = Balance::default().tower_attack.range / TILE;
        let enemy = sim.spawn_enemy(UnitKind::Warrior, tiles_away(range_tiles + 3.0));
        sim.run_secs(3.0);
        assert!(sim.is_alive(enemy));
        assert_eq!(sim.get::<Health>(enemy).current, 60.0);
    }
}
