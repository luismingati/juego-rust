use bevy::prelude::*;

use crate::buildings::{Building, BuildingKind, Foundation};
use crate::cards::effects::PlayerCards;
use crate::cards::modifiers::{tower_range_multiplier, tower_splash_radius, upgrades_for};
use crate::core::balance::Balance;
use crate::economy::footprint_rect;
use crate::game::GameSet;
use crate::units::combat::{AttackCooldown, CombatStep, Health, are_enemies, in_range};
use crate::units::shelter::Sheltered;
use crate::units::troops::{Projectile, Splash};
use crate::units::{Faction, Team, Unit};
use crate::world::map::{Footprint, TILE};

pub struct TowerPlugin;

impl Plugin for TowerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedUpdate, arm_towers.in_set(GameSet::Ai))
            .add_systems(FixedUpdate, fire_towers.in_set(CombatStep::Resolve));
    }
}

#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TowerGun;

const MUZZLE_HEIGHT: f32 = 1.5 * TILE;

pub fn nearest_in_range(
    from: Vec2,
    range: f32,
    candidates: impl IntoIterator<Item = (Entity, Vec2)>,
) -> Option<(Entity, Vec2)> {
    candidates
        .into_iter()
        .filter(|(_, pos)| in_range(from, *pos, range))
        .min_by(|a, b| {
            a.1.distance_squared(from)
                .total_cmp(&b.1.distance_squared(from))
        })
}

pub fn tower_center(footprint: &Footprint) -> Vec2 {
    footprint_rect(footprint).center()
}

fn arm_towers(
    mut commands: Commands,
    towers: Query<(Entity, &Building), (Without<TowerGun>, Without<Foundation>)>,
) {
    for (entity, building) in &towers {
        if building.kind == BuildingKind::Tower {
            commands
                .entity(entity)
                .insert((TowerGun, AttackCooldown::default()));
        }
    }
}

fn fire_towers(
    mut commands: Commands,
    balance: Res<Balance>,
    cards: Res<PlayerCards>,
    mut towers: Query<(Entity, &Team, &Footprint, &mut AttackCooldown), With<TowerGun>>,
    units: Query<(Entity, &Team, &Transform, &Health), (With<Unit>, Without<Sheltered>)>,
) {
    let stats = balance.tower_attack;
    for (tower, team, footprint, mut cooldown) in &mut towers {
        if cooldown.0 > 0.0 || stats.damage <= 0.0 {
            continue;
        }
        let upgrades = upgrades_for(&cards, *team);
        let range = stats.range * tower_range_multiplier(upgrades);
        let center = tower_center(footprint);
        let enemies = units
            .iter()
            .filter(|(_, other, _, health)| are_enemies(*team, **other) && !health.is_dead())
            .map(|(entity, _, transform, _)| (entity, transform.translation.truncate()));
        let Some((target, target_pos)) = nearest_in_range(center, range, enemies) else {
            continue;
        };
        cooldown.0 = stats.attack_interval;
        let muzzle = center + Vec2::Y * MUZZLE_HEIGHT;
        let mut arrow = commands.spawn((
            Name::new("TowerArrow"),
            Projectile {
                shooter: tower,
                target,
                damage: stats.damage,
                speed: balance.arrow_speed,
                faction: Faction::Blue,
                heading: (target_pos - muzzle).normalize_or(Vec2::X),
            },
            Transform::from_translation(muzzle.extend(0.0)),
        ));
        if let Some(radius) = tower_splash_radius(upgrades) {
            arrow.insert(Splash { radius });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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

    #[test]
    fn nearest_in_range_picks_closest_inside_radius() {
        let a = Entity::from_raw_u32(1).unwrap();
        let b = Entity::from_raw_u32(2).unwrap();
        let c = Entity::from_raw_u32(3).unwrap();
        let candidates = [
            (a, Vec2::new(50.0, 0.0)),
            (b, Vec2::new(20.0, 0.0)),
            (c, Vec2::new(500.0, 0.0)),
        ];
        assert_eq!(
            nearest_in_range(Vec2::ZERO, 100.0, candidates).map(|t| t.0),
            Some(b)
        );
        assert_eq!(nearest_in_range(Vec2::ZERO, 10.0, candidates), None);
    }

    #[test]
    fn tower_outranges_the_archer() {
        let balance = Balance::default();
        assert!(balance.tower_attack.range > balance.archer_combat.range);
    }

    #[test]
    fn tower_is_offered_in_the_build_menu() {
        assert!(BuildingKind::Tower.is_buildable());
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

    #[test]
    fn unfinished_tower_does_not_shoot() {
        let mut sim = tower_sim();
        let tower = sim.spawn_building(BuildingKind::Tower, TOWER_MIN);
        sim.world_mut()
            .entity_mut(tower)
            .insert(Foundation::default());
        let enemy = sim.spawn_enemy(UnitKind::Warrior, tiles_away(4.0));
        sim.run_secs(2.0);
        assert_eq!(sim.get::<Health>(enemy).current, 60.0);
    }
}
