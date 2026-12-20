use std::collections::HashMap;

use bevy::prelude::*;

use crate::board::influence::{UpgradeBoost, boosted};
use crate::core::balance::Balance;
use crate::game::GameSet;
use crate::units::ai::{hold_line_x, needs_repath, steer_to_battle_line, think};
use crate::units::backline::{
    heal_limit, heal_spot, nearest_threat, reachable_from_behind, refuge_point,
};
use crate::units::combat::{
    AttackCooldown, AttackStyle, CombatStep, EffectLifetime, Health, Strike, Swing, are_enemies,
    attack_style, in_range,
};
use crate::units::enemy_line::{ENEMY_SIDE, Fighter, group_fronts};
use crate::units::fronts::{RearPost, within_band};
use crate::units::role::Role;
use crate::units::side::Side;
use crate::units::spatial::SpatialGrid;
use crate::units::{
    AttackPose, Facing, Faction, MoveTarget, Path, Team, Unit, UnitKind, step_towards,
};
use crate::world::map::walkable_rect;
use crate::world::sprites::{Sheet, YSort};

pub struct TroopsPlugin;

impl Plugin for TroopsPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Healed>()
            .add_systems(FixedUpdate, guide_monks.in_set(GameSet::Ai).after(think))
            .add_systems(
                FixedUpdate,
                (deliver_sweeps, fly_projectiles, fire_arrows, heal_allies)
                    .chain()
                    .in_set(CombatStep::Deliver),
            );
    }
}

pub struct TroopsViewPlugin;

impl Plugin for TroopsViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (attach_arrow_sprites, orient_arrows, show_heals).chain(),
        );
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Projectile {
    pub shooter: Entity,
    pub target: Entity,
    pub damage: f32,
    pub speed: f32,
    pub faction: Faction,
    pub heading: Vec2,
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Splash {
    pub radius: f32,
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct HealTarget(pub Entity);

#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct Healed {
    pub healer: Entity,
    pub target: Entity,
    pub from: Vec2,
    pub to: Vec2,
}

pub fn in_sweep(origin: Vec2, toward: Vec2, reach: f32, half_width: f32, point: Vec2) -> bool {
    let Some(axis) = (toward - origin).try_normalize() else {
        return point.distance(origin) <= half_width;
    };
    let offset = point - origin;
    let along = offset.dot(axis);
    let across = offset.perp_dot(axis).abs();
    (0.0..=reach).contains(&along) && across <= half_width
}

pub fn sweep_victims(
    origin: Vec2,
    toward: Vec2,
    reach: f32,
    half_width: f32,
    candidates: impl IntoIterator<Item = (Entity, Vec2)>,
) -> Vec<Entity> {
    candidates
        .into_iter()
        .filter(|(_, pos)| in_sweep(origin, toward, reach, half_width, *pos))
        .map(|(entity, _)| entity)
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Patient {
    pub entity: Entity,
    pub pos: Vec2,
    pub wounded: bool,
}

pub fn nearest_wounded(
    healer: Entity,
    from: Vec2,
    radius: f32,
    patients: &[Patient],
) -> Option<Patient> {
    patients
        .iter()
        .filter(|p| p.wounded && p.entity != healer && in_range(from, p.pos, radius))
        .min_by(|a, b| {
            a.pos
                .distance_squared(from)
                .total_cmp(&b.pos.distance_squared(from))
        })
        .copied()
}

pub fn heal_search_radius(team: Team, sight: f32) -> f32 {
    match team {
        Team::Player => f32::INFINITY,
        _ => sight,
    }
}

pub fn splash_victims(
    center: Vec2,
    radius: f32,
    candidates: impl IntoIterator<Item = (Entity, Vec2)>,
) -> Vec<Entity> {
    candidates
        .into_iter()
        .filter(|(_, pos)| in_range(center, *pos, radius))
        .map(|(entity, _)| entity)
        .collect()
}

pub fn heal_factor(boost: Option<&UpgradeBoost>) -> f32 {
    boost.map_or(1.0, |boost| 1.0 + boost.heal)
}

pub fn healed(health: Health, amount: f32) -> Health {
    Health {
        current: (health.current + amount).min(health.max),
        max: health.max,
    }
}

fn deliver_sweeps(
    balance: Res<Balance>,
    spatial: Res<SpatialGrid>,
    mut swings: MessageReader<Swing>,
    teams: Query<&Team>,
    units: Query<(Entity, &Team, &Transform), (With<Health>, With<Unit>)>,
    buildings: Query<(Entity, &Team, &Transform), (With<Health>, Without<Unit>)>,
    mut strikes: MessageWriter<Strike>,
) {
    let mut hits = Vec::new();
    for swing in swings.read() {
        if attack_style(swing.kind) != AttackStyle::Sweep {
            continue;
        }
        let Ok(team) = teams.get(swing.attacker) else {
            continue;
        };
        let reach = balance.combat(swing.kind).range;
        let nearby_units = spatial
            .candidates(swing.from, reach + balance.lancer_sweep_half_width)
            .into_iter()
            .filter_map(|near| units.get(near.entity).ok());
        let enemies = nearby_units
            .chain(buildings.iter())
            .filter(|(_, other, _)| are_enemies(*team, **other))
            .map(|(entity, _, transform)| (entity, transform.translation.truncate()));
        let mut victims = sweep_victims(
            swing.from,
            swing.to,
            reach,
            balance.lancer_sweep_half_width,
            enemies,
        );
        if !victims.contains(&swing.target) {
            victims.push(swing.target);
        }
        hits.extend(victims.into_iter().map(|victim| Strike {
            attacker: swing.attacker,
            target: victim,
            damage: swing.damage,
        }));
    }
    strikes.write_batch(hits);
}

fn fire_arrows(
    mut commands: Commands,
    balance: Res<Balance>,
    mut swings: MessageReader<Swing>,
    factions: Query<&Faction>,
) {
    for swing in swings.read() {
        if attack_style(swing.kind) != AttackStyle::Projectile {
            continue;
        }
        let faction = factions
            .get(swing.attacker)
            .copied()
            .unwrap_or(Faction::Blue);
        commands.spawn((
            Name::new("Arrow"),
            Projectile {
                shooter: swing.attacker,
                target: swing.target,
                damage: swing.damage,
                speed: balance.arrow_speed,
                faction,
                heading: (swing.to - swing.from).normalize_or(Vec2::X),
            },
            Transform::from_translation(swing.from.extend(0.0)),
        ));
    }
}

fn fly_projectiles(
    mut commands: Commands,
    time: Res<Time>,
    mut projectiles: Query<(Entity, &mut Projectile, &mut Transform, Option<&Splash>)>,
    targets: Query<(&Transform, &Health), Without<Projectile>>,
    teams: Query<&Team>,
    spatial: Res<SpatialGrid>,
    bystanders: Query<(Entity, &Team, &Transform, &Health), (With<Unit>, Without<Projectile>)>,
    mut strikes: MessageWriter<Strike>,
) {
    for (entity, mut projectile, mut transform, splash) in &mut projectiles {
        let target = targets
            .get(projectile.target)
            .ok()
            .filter(|(_, health)| !health.is_dead());
        let Some((target_transform, _)) = target else {
            commands.entity(entity).despawn();
            continue;
        };
        let pos = transform.translation.truncate();
        let goal = target_transform.translation.truncate();
        let (next, arrived) = step_towards(pos, goal, projectile.speed * time.delta_secs());
        if let Some(heading) = (next - pos).try_normalize() {
            projectile.heading = heading;
        }
        transform.translation.x = next.x;
        transform.translation.y = next.y;
        if arrived {
            strikes.write(Strike {
                attacker: projectile.shooter,
                target: projectile.target,
                damage: projectile.damage,
            });
            if let (Some(splash), Ok(team)) = (splash, teams.get(projectile.shooter)) {
                let around = spatial
                    .candidates(goal, splash.radius)
                    .into_iter()
                    .filter_map(|near| bystanders.get(near.entity).ok())
                    .filter(|(other, other_team, _, health)| {
                        *other != projectile.target
                            && are_enemies(*team, **other_team)
                            && !health.is_dead()
                    })
                    .map(|(other, _, t, _)| (other, t.translation.truncate()));
                let splashed: Vec<Strike> = splash_victims(goal, splash.radius, around)
                    .into_iter()
                    .map(|victim| Strike {
                        attacker: projectile.shooter,
                        target: victim,
                        damage: projectile.damage,
                    })
                    .collect();
                strikes.write_batch(splashed);
            }
            commands.entity(entity).despawn();
        }
    }
}

type MonkBrain<'a> = (
    Entity,
    &'a UnitKind,
    &'a Team,
    &'a Transform,
    Option<&'a HealTarget>,
    Option<&'a MoveTarget>,
);

fn enemy_monk_fronts(
    units: &Query<MonkView, With<Unit>>,
    balance: &Balance,
) -> HashMap<Entity, f32> {
    let threats: Vec<Fighter> = units
        .iter()
        .filter(|(_, team, _, _, _, role)| {
            **team == Team::Enemy && role.copied() != Some(Role::Runner)
        })
        .map(|(entity, _, kind, t, ..)| Fighter {
            entity,
            kind: *kind,
            pos: t.translation.truncate(),
            target: None,
        })
        .collect();
    group_fronts(&threats, ENEMY_SIDE, balance.formation.threat_group_radius)
}

type MonkView<'a> = (
    Entity,
    &'a Team,
    &'a UnitKind,
    &'a Transform,
    &'a Health,
    Option<&'a Role>,
);

fn guide_monks(
    mut commands: Commands,
    balance: Res<Balance>,
    rear: Res<RearPost>,
    monks: Query<MonkBrain>,
    units: Query<MonkView, With<Unit>>,
) {
    let enemy_fronts = enemy_monk_fronts(&units, &balance);
    for (entity, kind, team, transform, heal_target, move_target) in &monks {
        if *kind != UnitKind::Monk {
            continue;
        }
        let side = Side::of(*team);
        let front = match team {
            Team::Player => rear.front_x,
            Team::Enemy => enemy_fronts.get(&entity).copied(),
        };
        let mut monk = commands.entity(entity);
        let mut limit = None;
        let pos = transform.translation.truncate();
        let reach = balance.combat(UnitKind::Monk).range;
        let radius = heal_search_radius(*team, balance.detection_for(UnitKind::Monk));
        let patients: Vec<Patient> = units
            .iter()
            .filter(|(_, other, ..)| *other == team)
            .map(|(other, _, _, t, health, _)| Patient {
                entity: other,
                pos: t.translation.truncate(),
                wounded: health.is_wounded() && !health.is_dead(),
            })
            .collect();
        let move_target = move_target.map(|m| m.0);
        let hold = hold_line_x(*kind, front, reach, balance.backline_range_fraction);
        if *team == Team::Player || front.is_some() {
            let foes: Vec<(Entity, Vec2)> = units
                .iter()
                .filter(|(_, other, ..)| are_enemies(*team, **other))
                .map(|(foe, _, _, t, ..)| (foe, t.translation.truncate()))
                .collect();
            let rules = &balance.backline;
            if let Some(threat) = nearest_threat(pos, rules.threat_radius, &foes) {
                let bounds = side.view_rect(walkable_rect());
                let refuge = side.view(refuge_point(
                    side.view(pos),
                    side.view(threat),
                    front,
                    rules,
                    bounds,
                ));
                if move_target.is_none_or(|m| !in_range(m, refuge, rules.retreat_step / 2.0)) {
                    monk.insert(MoveTarget(refuge));
                }
                continue;
            }
            limit = heal_limit(!foes.is_empty(), hold);
        }
        let reachable = reach * balance.backline.heal_reach_share;
        let patients: Vec<Patient> = patients
            .into_iter()
            .map(|p| Patient {
                wounded: p.wounded
                    && reachable_from_behind(side.view(p.pos), limit, reachable)
                    && (*team == Team::Enemy || within_band(p.pos.y, rear.band, reachable)),
                ..p
            })
            .collect();
        match nearest_wounded(entity, pos, radius, &patients) {
            Some(patient) => {
                monk.insert(HealTarget(patient.entity));
                let spot = side.view(heal_spot(side.view(patient.pos), limit));
                if in_range(pos, patient.pos, reach) {
                    if move_target.is_some() {
                        monk.remove::<(MoveTarget, Path)>();
                    }
                } else if needs_repath(move_target, spot) {
                    monk.insert(MoveTarget(spot));
                }
            }
            None => {
                if heal_target.is_some() {
                    monk.remove::<HealTarget>();
                }
                if *team == Team::Player {
                    steer_to_battle_line(&mut monk, pos, hold, rear.band, move_target);
                }
            }
        }
    }
}

fn heal_allies(
    balance: Res<Balance>,
    mut monks: Query<(
        Entity,
        &Team,
        &Transform,
        &HealTarget,
        &mut AttackCooldown,
        &mut Facing,
        Option<&UpgradeBoost>,
    )>,
    mut patients: Query<(Entity, &Team, &Transform, &mut Health), With<Unit>>,
    mut heals: MessageWriter<Healed>,
) {
    for (entity, team, transform, target, mut cooldown, mut facing, boost) in &mut monks {
        let stats = boosted(*balance.combat(UnitKind::Monk), boost);
        if cooldown.0 > 0.0 || target.0 == entity {
            continue;
        }
        let Ok((_, patient_team, patient_transform, mut health)) = patients.get_mut(target.0)
        else {
            continue;
        };
        let from = transform.translation.truncate();
        let to = patient_transform.translation.truncate();
        if patient_team != team
            || !health.is_wounded()
            || health.is_dead()
            || !in_range(from, to, stats.range)
        {
            continue;
        }
        *health = healed(*health, balance.monk_heal * heal_factor(boost));
        cooldown.0 = stats.attack_interval;
        if (to.x - from.x).abs() > f32::EPSILON {
            facing.left = to.x < from.x;
        }
        heals.write(Healed {
            healer: entity,
            target: target.0,
            from,
            to,
        });
    }
}

const ARROW_FILE: &str = "Archer/Arrow.png";
const ARROW_HEIGHT: f32 = 44.0;
const HEAL_EFFECT_FILE: &str = "Monk/Heal_Effect.png";
const HEAL_EFFECT_FRAME: u32 = 192;
const HEAL_EFFECT_FRAMES: usize = 11;
const HEAL_EFFECT_FPS: f32 = 14.0;
const HEAL_EFFECT_OFFSET: Vec3 = Vec3::new(0.0, 36.0, 0.02);

#[derive(Component)]
struct ArrowSprite(Entity);

fn faction_file(faction: Faction, file: &str) -> String {
    format!("tiny_swords/Units/{} Units/{file}", faction.folder())
}

fn attach_arrow_sprites(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    arrows: Query<(Entity, &Projectile), Added<Projectile>>,
) {
    for (entity, projectile) in &arrows {
        let sprite = commands
            .spawn((
                Sprite::from_image(asset_server.load(faction_file(projectile.faction, ARROW_FILE))),
                Transform::from_xyz(0.0, ARROW_HEIGHT, 0.0)
                    .with_rotation(heading_rotation(projectile.heading)),
                ChildOf(entity),
            ))
            .id();
        commands
            .entity(entity)
            .insert((ArrowSprite(sprite), Visibility::default(), YSort));
    }
}

pub fn heading_rotation(heading: Vec2) -> Quat {
    Quat::from_rotation_z(heading.to_angle())
}

fn orient_arrows(
    arrows: Query<(&Projectile, &ArrowSprite), Changed<Projectile>>,
    mut sprites: Query<&mut Transform>,
) {
    for (projectile, sprite) in &arrows {
        if let Ok(mut transform) = sprites.get_mut(sprite.0) {
            transform.rotation = heading_rotation(projectile.heading);
        }
    }
}

fn show_heals(
    mut commands: Commands,
    mut heals: MessageReader<Healed>,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    factions: Query<&Faction>,
) {
    for heal in heals.read() {
        commands
            .entity(heal.healer)
            .try_insert(AttackPose::new(UnitKind::Monk, heal.to - heal.from));
        let Ok(faction) = factions.get(heal.healer) else {
            continue;
        };
        let Ok(mut target) = commands.get_entity(heal.target) else {
            continue;
        };
        let sheet = Sheet::load(
            &asset_server,
            &mut layouts,
            &faction_file(*faction, HEAL_EFFECT_FILE),
            UVec2::splat(HEAL_EFFECT_FRAME),
            HEAL_EFFECT_FRAMES,
        );
        let lifetime = HEAL_EFFECT_FRAMES as f32 / HEAL_EFFECT_FPS;
        target.with_child((
            Name::new("HealEffect"),
            sheet.sprite(0),
            sheet.animation(HEAL_EFFECT_FPS),
            Transform::from_translation(HEAL_EFFECT_OFFSET),
            EffectLifetime(Timer::from_seconds(lifetime, TimerMode::Once)),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::grid::tile_center;
    use crate::core::sim::Sim;
    use crate::world::map::TILE;

    fn entity(n: u32) -> Entity {
        Entity::from_raw_u32(n).unwrap()
    }

    #[test]
    fn sweep_covers_a_strip_ahead_up_to_reach() {
        let origin = Vec2::ZERO;
        let toward = Vec2::new(10.0, 0.0);
        assert!(in_sweep(origin, toward, 100.0, 20.0, Vec2::new(50.0, 0.0)));
        assert!(in_sweep(origin, toward, 100.0, 20.0, Vec2::new(95.0, 15.0)));
        assert!(!in_sweep(
            origin,
            toward,
            100.0,
            20.0,
            Vec2::new(50.0, 30.0)
        ));
        assert!(!in_sweep(
            origin,
            toward,
            100.0,
            20.0,
            Vec2::new(130.0, 0.0)
        ));
        assert!(!in_sweep(
            origin,
            toward,
            100.0,
            20.0,
            Vec2::new(-30.0, 0.0)
        ));
    }

    #[test]
    fn sweep_follows_diagonal_direction() {
        let toward = Vec2::new(1.0, 1.0);
        assert!(in_sweep(
            Vec2::ZERO,
            toward,
            100.0,
            10.0,
            Vec2::new(60.0, 60.0)
        ));
        assert!(!in_sweep(
            Vec2::ZERO,
            toward,
            100.0,
            10.0,
            Vec2::new(60.0, 0.0)
        ));
    }

    #[test]
    fn sweep_victims_lists_everyone_in_the_strip() {
        let candidates = [
            (entity(1), Vec2::new(40.0, 0.0)),
            (entity(2), Vec2::new(90.0, -5.0)),
            (entity(3), Vec2::new(40.0, 60.0)),
        ];
        assert_eq!(
            sweep_victims(Vec2::ZERO, Vec2::X, 100.0, 20.0, candidates),
            vec![entity(1), entity(2)]
        );
    }

    #[test]
    fn nearest_wounded_skips_healthy_far_and_self() {
        let patients = [
            Patient {
                entity: entity(1),
                pos: Vec2::ZERO,
                wounded: true,
            },
            Patient {
                entity: entity(2),
                pos: Vec2::new(30.0, 0.0),
                wounded: false,
            },
            Patient {
                entity: entity(3),
                pos: Vec2::new(80.0, 0.0),
                wounded: true,
            },
            Patient {
                entity: entity(4),
                pos: Vec2::new(60.0, 0.0),
                wounded: true,
            },
            Patient {
                entity: entity(5),
                pos: Vec2::new(500.0, 0.0),
                wounded: true,
            },
        ];
        let chosen = nearest_wounded(entity(1), Vec2::ZERO, 100.0, &patients);
        assert_eq!(chosen.map(|p| p.entity), Some(entity(4)));
        assert_eq!(
            nearest_wounded(entity(1), Vec2::ZERO, 50.0, &patients),
            None
        );
    }

    #[test]
    fn healing_never_exceeds_max_health() {
        let health = Health {
            current: 95.0,
            max: 100.0,
        };
        assert_eq!(healed(health, 10.0).current, 100.0);
        assert_eq!(healed(health, 3.0).current, 98.0);
    }

    fn wound(sim: &mut Sim, unit: Entity, current: f32) {
        sim.edit::<Health>(unit, |h| h.current = current);
    }

    fn current(sim: &Sim, unit: Entity) -> f32 {
        sim.get::<Health>(unit).current
    }

    fn full(sim: &Sim, unit: Entity) -> bool {
        !sim.get::<Health>(unit).is_wounded()
    }

    #[test]
    fn lancer_sweep_hits_every_enemy_in_line_within_reach() {
        let mut sim = Sim::with_balance(|b| {
            b.lancer_combat.range = 2.0 * TILE;
            b.lancer_combat.attack_interval = 10.0;
            b.warrior_combat.damage = 0.0;
        });
        let lancer = sim.spawn_player(UnitKind::Lancer, IVec2::new(5, 10));
        let origin = sim.pos(lancer);
        let spawn_at = |sim: &mut Sim, offset: Vec2| {
            let enemy = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(0, 0));
            sim.world_mut()
                .entity_mut(enemy)
                .insert(Transform::from_translation((origin + offset).extend(0.0)));
            enemy
        };
        let first = spawn_at(&mut sim, Vec2::new(50.0, 0.0));
        let second = spawn_at(&mut sim, Vec2::new(105.0, 4.0));
        let aside = spawn_at(&mut sim, Vec2::new(50.0, 70.0));
        let beyond = spawn_at(&mut sim, Vec2::new(200.0, 0.0));
        let struck = sim.run_until(2.0, |sim| !full(sim, first));
        assert!(struck);
        sim.step();
        assert!(!full(&sim, second));
        assert!(full(&sim, aside));
        assert!(full(&sim, beyond));
        assert_eq!(current(&sim, first), current(&sim, second));
    }

    #[test]
    fn archer_detects_and_shoots_from_its_long_range() {
        let mut sim = Sim::with_balance(|b| {
            b.detection_radius = 3.0 * TILE;
            b.archer_combat.range = 6.0 * TILE;
        });
        let archer = sim.spawn_player(UnitKind::Archer, IVec2::new(4, 10));
        let enemy = sim.spawn_enemy(UnitKind::Monk, IVec2::new(9, 10));
        let hit = sim.run_until(4.0, |sim| !full(sim, enemy));
        assert!(hit);
        assert!(sim.pos(archer).distance(tile_center(IVec2::new(4, 10))) < 1.0);
    }

    #[test]
    fn arrow_hits_moving_target_and_vanishes_if_target_dies() {
        let mut sim = Sim::with_balance(|b| b.archer_combat.attack_interval = 100.0);
        sim.spawn_player(UnitKind::Archer, IVec2::new(4, 10));
        let runner = sim.spawn_enemy(UnitKind::Monk, IVec2::new(9, 10));
        let fired = sim.run_until(2.0, |sim| sim.count::<Projectile>() > 0);
        assert!(fired);
        sim.walk_to(runner, tile_center(IVec2::new(9, 2)));
        let hit = sim.run_until(3.0, |sim| !full(sim, runner));
        assert!(hit);
        assert_eq!(sim.count::<Projectile>(), 0);
        assert!(sim.pos(runner).distance(tile_center(IVec2::new(9, 10))) > 20.0);

        let mut sim = Sim::with_balance(|b| b.archer_combat.attack_interval = 100.0);
        sim.spawn_player(UnitKind::Archer, IVec2::new(4, 10));
        let doomed = sim.spawn_enemy(UnitKind::Monk, IVec2::new(9, 10));
        let fired = sim.run_until(2.0, |sim| sim.count::<Projectile>() > 0);
        assert!(fired);
        wound(&mut sim, doomed, 0.0);
        sim.run_secs(0.1);
        assert!(!sim.is_alive(doomed));
        assert_eq!(sim.count::<Projectile>(), 0);
    }

    #[test]
    fn monk_heals_nearest_wounded_ally_and_not_buildings() {
        let mut sim = Sim::with_balance(|b| b.monk_heal = 5.0);
        let monk = sim.spawn_player(UnitKind::Monk, IVec2::new(6, 10));
        let near = sim.spawn_player(UnitKind::Warrior, IVec2::new(7, 10));
        let far = sim.spawn_player(UnitKind::Warrior, IVec2::new(6, 13));
        let building = sim
            .world_mut()
            .spawn((
                Team::Player,
                Transform::from_translation(tile_center(IVec2::new(5, 10)).extend(0.0)),
                Health {
                    current: 10.0,
                    max: 100.0,
                },
            ))
            .id();
        wound(&mut sim, near, 50.0);
        wound(&mut sim, far, 50.0);
        wound(&mut sim, monk, 30.0);
        sim.run_secs(0.2);
        assert!(current(&sim, near) > 50.0);
        assert_eq!(current(&sim, far), 50.0);
        assert_eq!(current(&sim, monk), 30.0);

        let healed_all = sim.run_until(60.0, |sim| full(sim, near) && full(sim, far));
        assert!(healed_all);
        assert_eq!(sim.get::<Health>(building).current, 10.0);
        assert_eq!(current(&sim, monk), 30.0);
    }

    #[test]
    fn enemy_monk_heals_enemies_only() {
        let mut sim = Sim::with_balance(|b| b.warrior_combat.damage = 0.0);
        let monk = sim.spawn_enemy(UnitKind::Monk, IVec2::new(6, 10));
        let enemy = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(7, 10));
        let ally = sim.spawn_player(UnitKind::Warrior, IVec2::new(3, 10));
        wound(&mut sim, enemy, 40.0);
        wound(&mut sim, ally, 10.0);
        let healed = sim.run_until(1.0, |sim| current(sim, enemy) > 40.0);
        assert!(healed);
        assert_eq!(current(&sim, ally), 10.0);
        assert!(sim.has::<HealTarget>(monk));
    }

    #[test]
    fn monk_heals_a_wounded_ally_then_keeps_behind_the_front() {
        let mut sim = Sim::new();
        let monk = sim.spawn_player(UnitKind::Monk, IVec2::new(4, 10));
        let ally = sim.spawn_player(UnitKind::Warrior, IVec2::new(8, 10));
        wound(&mut sim, ally, 30.0);
        let healed = sim.run_until(30.0, |sim| full(sim, ally));
        assert!(healed);
        sim.run_secs(15.0);
        assert!(!sim.has::<HealTarget>(monk));
        let behind = sim.pos(ally).x - sim.pos(monk).x;
        assert!(behind > 0.0, "monk {behind} behind the warrior");
        assert!(behind < 3.0 * TILE);
    }

    #[test]
    fn monk_never_attacks() {
        let mut sim = Sim::new();
        sim.spawn_player(UnitKind::Monk, IVec2::new(4, 10));
        let enemy = sim.spawn_enemy(UnitKind::Monk, IVec2::new(5, 10));
        sim.run_secs(3.0);
        assert!(full(&sim, enemy));
    }

    #[test]
    fn monk_walks_to_heal_a_wounded_ally_beyond_its_sight() {
        let mut sim = Sim::new();
        sim.spawn_player(UnitKind::Monk, IVec2::new(4, 10));
        let ally = sim.spawn_player(UnitKind::Warrior, IVec2::new(4, 10));
        let sight = sim.resource::<Balance>().detection_for(UnitKind::Monk);
        sim.edit::<Transform>(ally, |t| t.translation.x += sight + 4.0 * TILE);
        sim.world_mut().entity_mut(ally).remove::<MoveTarget>();
        wound(&mut sim, ally, 30.0);
        let healed = sim.run_until(20.0, |sim| current(sim, ally) > 30.0);
        assert!(healed);
    }

    #[test]
    fn only_player_monks_search_the_whole_field() {
        assert_eq!(heal_search_radius(Team::Player, 100.0), f32::INFINITY);
        assert_eq!(heal_search_radius(Team::Enemy, 100.0), 100.0);
    }
}
