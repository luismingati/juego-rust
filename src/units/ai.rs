use bevy::prelude::*;

use crate::cards::CardCollection;
use crate::cards::effects::PlayerCards;
use crate::cards::modifiers::{combat_stats, detection_radius, upgrades_for};
use crate::core::balance::Balance;
use crate::core::orders::ActiveOrder;
use crate::game::GameSet;
use crate::units::combat::{
    Health, Holding, LastAttacker, Post, Returning, Target, are_enemies, in_range, strike_point,
};
use crate::units::shelter::Sheltered;
use crate::units::{MoveTarget, Path, Team, Unit, UnitKind};
use crate::world::map::Footprint;

pub struct AiPlugin;

impl Plugin for AiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedUpdate, think.in_set(GameSet::Ai));
    }
}

pub const POST_TOLERANCE: f32 = 32.0;
const ESCORT_DISTANCE: f32 = 64.0;
const REPATH_DISTANCE: f32 = 24.0;

pub fn nearest_within(
    from: Vec2,
    radius: f32,
    candidates: impl IntoIterator<Item = (Entity, Vec2)>,
) -> Option<Entity> {
    candidates
        .into_iter()
        .map(|(entity, pos)| (entity, pos.distance_squared(from)))
        .filter(|(_, d2)| *d2 <= radius * radius)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(entity, _)| entity)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sight {
    pub detection: f32,
    pub keep: f32,
}

pub fn choose_target(
    from: Vec2,
    sight: Sight,
    current: Option<(Entity, Vec2)>,
    enemies: &[(Entity, Vec2)],
    retaliation: Option<Entity>,
) -> Option<Entity> {
    if let Some((entity, pos)) = current
        && in_range(from, pos, sight.keep)
    {
        return Some(entity);
    }
    nearest_within(from, sight.detection, enemies.iter().copied()).or(retaliation)
}

pub fn beyond_leash(pos: Vec2, post: Vec2, leash: f32) -> bool {
    !in_range(pos, post, leash)
}

pub fn needs_repath(current: Option<Vec2>, wanted: Vec2) -> bool {
    current.is_none_or(|current| !in_range(current, wanted, REPATH_DISTANCE))
}

#[derive(Clone, Copy)]
struct Snapshot {
    entity: Entity,
    pos: Vec2,
    team: Team,
}

type Brain<'a> = (
    Entity,
    &'a UnitKind,
    &'a Team,
    &'a Transform,
    &'a Post,
    Option<&'a Target>,
    Option<&'a LastAttacker>,
    Option<&'a MoveTarget>,
    Option<&'a ActiveOrder>,
    Has<Returning>,
    Has<Holding>,
);

fn think(
    mut commands: Commands,
    balance: Res<Balance>,
    cards: Res<PlayerCards>,
    everyone: Query<(Entity, &Transform, &Team), (With<Unit>, With<Health>, Without<Sheltered>)>,
    brains: Query<Brain>,
    victims: Query<(&Transform, Option<&Footprint>), (With<Health>, Without<Sheltered>)>,
) {
    let snapshot: Vec<Snapshot> = everyone
        .iter()
        .map(|(entity, transform, team)| Snapshot {
            entity,
            pos: transform.translation.truncate(),
            team: *team,
        })
        .collect();
    let position_of = |entity: Entity| {
        snapshot
            .iter()
            .find(|s| s.entity == entity)
            .map(|s| (s.entity, s.pos))
    };
    for (
        entity,
        kind,
        team,
        transform,
        post,
        target,
        attacker,
        move_target,
        order,
        returning,
        holding,
    ) in &brains
    {
        if *team != Team::Player {
            continue;
        }
        let pos = transform.translation.truncate();
        let upgrades = upgrades_for(&cards, *team);
        let stats = combat_stats(&balance, upgrades, *kind);
        let armed = stats.damage > 0.0;
        let move_target = move_target.map(|m| m.0);
        let mut unit = commands.entity(entity);

        if let Some(ActiveOrder::Attack(victim)) = order {
            let victim_pos = victims.get(*victim).ok().map(|(transform, footprint)| {
                strike_point(pos, transform.translation.truncate(), footprint)
            });
            let reach = if armed { stats.range } else { ESCORT_DISTANCE };
            pursue(
                &mut unit,
                pos,
                (*victim, victim_pos),
                reach,
                armed,
                move_target,
            );
            continue;
        }

        if let Some(order) = order {
            if let (ActiveOrder::AttackMove(destination), true) = (order, armed) {
                let enemies = enemies_of(&snapshot, *team);
                let sight = sight_for(&balance, upgrades, *kind);
                let current = target.and_then(|t| position_of(t.0));
                if let Some(chosen) = choose_target(pos, sight, current, &enemies, None) {
                    let chosen_pos = position_of(chosen).map_or(pos, |(_, p)| p);
                    engage(
                        &mut unit,
                        pos,
                        (chosen, chosen_pos),
                        stats.range,
                        move_target,
                        true,
                    );
                    continue;
                }
                if target.is_some() {
                    unit.remove::<Target>();
                    unit.insert(MoveTarget(*destination));
                    continue;
                }
            }
            if move_target.is_none() {
                unit.remove::<ActiveOrder>();
                unit.insert(Post(pos));
            }
            continue;
        }

        if !armed {
            continue;
        }

        if returning {
            if move_target.is_none() {
                unit.remove::<Returning>();
            }
            continue;
        }

        let enemies = enemies_of(&snapshot, *team);
        let current = target.and_then(|t| position_of(t.0));
        let last_attacker = attacker.and_then(|a| position_of(a.0));

        if holding {
            let sight = Sight {
                detection: stats.range,
                keep: stats.range,
            };
            let retaliation = last_attacker
                .filter(|(_, p)| in_range(pos, *p, stats.range))
                .map(|(e, _)| e);
            match choose_target(pos, sight, current, &enemies, retaliation) {
                Some(chosen) => {
                    let chosen_pos = position_of(chosen).map_or(pos, |(_, p)| p);
                    engage(
                        &mut unit,
                        pos,
                        (chosen, chosen_pos),
                        stats.range,
                        move_target,
                        false,
                    );
                }
                None => {
                    unit.remove::<Target>();
                }
            }
            continue;
        }

        let sight = sight_for(&balance, upgrades, *kind);

        if beyond_leash(pos, post.0, balance.leash_radius) {
            unit.remove::<Target>();
            unit.insert((Returning, MoveTarget(post.0)));
            continue;
        }

        let retaliation = last_attacker
            .filter(|(_, p)| !beyond_leash(*p, post.0, balance.leash_radius))
            .map(|(e, _)| e);
        if attacker.is_some() && retaliation.is_none() {
            unit.remove::<LastAttacker>();
        }

        match choose_target(pos, sight, current, &enemies, retaliation) {
            Some(chosen) => {
                let chosen_pos = position_of(chosen).map_or(pos, |(_, p)| p);
                engage(
                    &mut unit,
                    pos,
                    (chosen, chosen_pos),
                    stats.range,
                    move_target,
                    true,
                );
            }
            None => {
                if target.is_some() {
                    unit.remove::<Target>();
                }
                if move_target.is_none() && !in_range(pos, post.0, POST_TOLERANCE) {
                    unit.insert(MoveTarget(post.0));
                }
            }
        }
    }
}

pub fn sight_for(balance: &Balance, upgrades: &CardCollection, kind: UnitKind) -> Sight {
    let detection = detection_radius(balance, upgrades, kind);
    Sight {
        detection,
        keep: detection * balance.target_keep_factor,
    }
}

fn enemies_of(snapshot: &[Snapshot], team: Team) -> Vec<(Entity, Vec2)> {
    snapshot
        .iter()
        .filter(|s| are_enemies(team, s.team))
        .map(|s| (s.entity, s.pos))
        .collect()
}

fn engage(
    unit: &mut EntityCommands,
    pos: Vec2,
    (target, target_pos): (Entity, Vec2),
    range: f32,
    move_target: Option<Vec2>,
    may_chase: bool,
) {
    unit.insert(Target(target));
    if in_range(pos, target_pos, range) {
        if move_target.is_some() {
            unit.remove::<(MoveTarget, Path)>();
        }
        return;
    }
    if may_chase && needs_repath(move_target, target_pos) {
        unit.insert(MoveTarget(target_pos));
    }
}

fn pursue(
    unit: &mut EntityCommands,
    pos: Vec2,
    (victim, victim_pos): (Entity, Option<Vec2>),
    reach: f32,
    armed: bool,
    move_target: Option<Vec2>,
) {
    let Some(victim_pos) = victim_pos else {
        unit.remove::<(ActiveOrder, Target, MoveTarget, Path)>();
        unit.insert(Post(pos));
        return;
    };
    if armed {
        engage(unit, pos, (victim, victim_pos), reach, move_target, true);
        return;
    }
    if in_range(pos, victim_pos, reach) {
        unit.remove::<(ActiveOrder, MoveTarget, Path)>();
        unit.insert(Post(pos));
    } else if needs_repath(move_target, victim_pos) {
        unit.insert(MoveTarget(victim_pos));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::grid::tile_center;
    use crate::core::orders::OrderKind;
    use crate::core::sim::Sim;

    fn entity(n: u32) -> Entity {
        Entity::from_raw_u32(n).unwrap()
    }

    const SIGHT: Sight = Sight {
        detection: 100.0,
        keep: 150.0,
    };

    #[test]
    fn nearest_within_picks_closest_in_radius() {
        let candidates = [
            (entity(1), Vec2::new(80.0, 0.0)),
            (entity(2), Vec2::new(30.0, 0.0)),
            (entity(3), Vec2::new(500.0, 0.0)),
        ];
        assert_eq!(
            nearest_within(Vec2::ZERO, 100.0, candidates),
            Some(entity(2))
        );
        assert_eq!(nearest_within(Vec2::ZERO, 10.0, candidates), None);
    }

    #[test]
    fn keeps_current_target_while_within_keep_radius() {
        let enemies = [(entity(2), Vec2::new(10.0, 0.0))];
        let current = Some((entity(1), Vec2::new(120.0, 0.0)));
        assert_eq!(
            choose_target(Vec2::ZERO, SIGHT, current, &enemies, None),
            Some(entity(1))
        );
    }

    #[test]
    fn drops_current_target_beyond_keep_radius() {
        let enemies = [(entity(2), Vec2::new(90.0, 0.0))];
        let current = Some((entity(1), Vec2::new(200.0, 0.0)));
        assert_eq!(
            choose_target(Vec2::ZERO, SIGHT, current, &enemies, None),
            Some(entity(2))
        );
    }

    #[test]
    fn retaliates_only_when_nobody_is_in_detection_radius() {
        let near = [(entity(2), Vec2::new(50.0, 0.0))];
        assert_eq!(
            choose_target(Vec2::ZERO, SIGHT, None, &near, Some(entity(9))),
            Some(entity(2))
        );
        assert_eq!(
            choose_target(Vec2::ZERO, SIGHT, None, &[], Some(entity(9))),
            Some(entity(9))
        );
        assert_eq!(choose_target(Vec2::ZERO, SIGHT, None, &[], None), None);
    }

    #[test]
    fn leash_is_measured_from_post() {
        let post = Vec2::new(100.0, 100.0);
        assert!(!beyond_leash(Vec2::new(150.0, 100.0), post, 60.0));
        assert!(beyond_leash(Vec2::new(170.0, 100.0), post, 60.0));
    }

    #[test]
    fn repath_only_when_target_moved_enough() {
        assert!(needs_repath(None, Vec2::ZERO));
        assert!(!needs_repath(Some(Vec2::new(5.0, 0.0)), Vec2::ZERO));
        assert!(needs_repath(Some(Vec2::new(100.0, 0.0)), Vec2::ZERO));
    }

    fn health(sim: &Sim, unit: Entity) -> f32 {
        sim.get::<Health>(unit).current
    }

    fn full_health(sim: &Sim, unit: Entity) -> bool {
        let health = sim.get::<Health>(unit);
        health.current >= health.max
    }

    #[test]
    fn troop_attacks_enemy_entering_detection_radius_and_kills_it() {
        let mut sim = Sim::new();
        let warrior = sim.spawn_player(UnitKind::Warrior, IVec2::new(5, 10));
        let enemy = sim.spawn_enemy(UnitKind::Pawn, IVec2::new(20, 10));
        sim.run_secs(2.0);
        assert!(full_health(&sim, enemy));
        assert!(sim.pos(warrior).distance(tile_center(IVec2::new(5, 10))) < 1.0);

        sim.order_single_move(enemy, tile_center(IVec2::new(9, 10)));
        let killed = sim.run_until(20.0, |sim| !sim.is_alive(enemy));
        assert!(killed);
        assert!(sim.is_alive(warrior));
        assert!(full_health(&sim, warrior));
    }

    #[test]
    fn troop_chasing_past_the_leash_returns_to_post() {
        let mut sim = Sim::new();
        let post = tile_center(IVec2::new(4, 10));
        let warrior = sim.spawn_player(UnitKind::Warrior, IVec2::new(4, 10));
        let enemy = sim.spawn_enemy(UnitKind::Pawn, IVec2::new(7, 10));
        sim.order_single_move(enemy, tile_center(IVec2::new(30, 10)));
        let leash = sim.resource::<Balance>().leash_radius;

        let mut farthest: f32 = 0.0;
        for _ in 0..(15 * 64) {
            sim.step();
            farthest = farthest.max(sim.pos(warrior).distance(post));
        }
        assert!(farthest > leash);
        assert!(farthest < leash + 64.0);
        assert!(sim.pos(warrior).distance(post) < POST_TOLERANCE);
        assert!(sim.is_alive(enemy));
    }

    #[test]
    fn troop_retaliates_attacker_outside_radius_within_leash() {
        let mut sim = Sim::with_balance(|b| {
            b.detection_radius = 200.0;
            b.leash_radius = 500.0;
            b.warrior_combat.range = 300.0;
        });
        let warrior = sim.spawn_player(UnitKind::Warrior, IVec2::new(4, 10));
        let enemy = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(8, 10));
        sim.run_secs(3.0);
        assert!(full_health(&sim, enemy));
        assert!(full_health(&sim, warrior));

        sim.world_mut().entity_mut(enemy).insert(Target(warrior));
        let struck_back = sim.run_until(3.0, |sim| !full_health(sim, enemy));
        assert!(struck_back);
        assert!(health(&sim, warrior) < sim.get::<Health>(warrior).max);
    }

    #[test]
    fn troop_ignores_attacker_beyond_leash() {
        let mut sim = Sim::with_balance(|b| {
            b.detection_radius = 100.0;
            b.leash_radius = 150.0;
            b.target_keep_factor = 3.0;
            b.warrior_combat.range = 300.0;
        });
        let warrior = sim.spawn_player(UnitKind::Warrior, IVec2::new(4, 10));
        let enemy = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(8, 10));
        sim.world_mut().entity_mut(enemy).insert(Target(warrior));
        sim.run_secs(3.0);
        assert!(!full_health(&sim, warrior));
        assert!(full_health(&sim, enemy));
    }

    #[test]
    fn move_order_walks_past_enemies_without_stopping() {
        let mut sim = Sim::new();
        let warrior = sim.spawn_player(UnitKind::Warrior, IVec2::new(2, 10));
        let enemy = sim.spawn_enemy(UnitKind::Pawn, IVec2::new(10, 11));
        let destination = tile_center(IVec2::new(18, 10));
        sim.order(&[warrior], OrderKind::Move(destination));
        let arrived = sim.run_until(8.0, |sim| sim.pos(warrior).distance(destination) < 1.0);
        assert!(arrived);
        assert!(full_health(&sim, enemy));
        sim.run_secs(1.0);
        assert!(!sim.has::<ActiveOrder>(warrior));
        assert!(sim.get::<Post>(warrior).0.distance(destination) < 1.0);
    }

    #[test]
    fn attack_move_stops_to_fight_then_continues() {
        let mut sim = Sim::new();
        let warrior = sim.spawn_player(UnitKind::Warrior, IVec2::new(2, 10));
        let enemy = sim.spawn_enemy(UnitKind::Pawn, IVec2::new(10, 11));
        let destination = tile_center(IVec2::new(18, 10));
        sim.order(&[warrior], OrderKind::AttackMove(destination));
        let hit = sim.run_until(8.0, |sim| !full_health(sim, enemy));
        assert!(hit);
        assert!(sim.pos(warrior).distance(destination) > 4.0 * 64.0);

        let killed = sim.run_until(10.0, |sim| !sim.is_alive(enemy));
        assert!(killed);
        let arrived = sim.run_until(10.0, |sim| !sim.has::<ActiveOrder>(warrior));
        assert!(arrived);
        assert!(sim.pos(warrior).distance(destination) < POST_TOLERANCE);
    }

    #[test]
    fn hold_position_prevents_chasing() {
        let mut sim = Sim::new();
        let spot = tile_center(IVec2::new(5, 10));
        let warrior = sim.spawn_player(UnitKind::Warrior, IVec2::new(5, 10));
        sim.order(&[warrior], OrderKind::HoldPosition);
        sim.step();
        let enemy = sim.spawn_enemy(UnitKind::Pawn, IVec2::new(8, 10));
        sim.run_secs(3.0);
        assert!(sim.pos(warrior).distance(spot) < 1.0);
        assert!(full_health(&sim, enemy));

        sim.order_single_move(enemy, spot + Vec2::new(50.0, 0.0));
        let hit = sim.run_until(3.0, |sim| !full_health(sim, enemy));
        assert!(hit);
        assert!(sim.pos(warrior).distance(spot) < 40.0);
    }

    #[test]
    fn stop_cancels_move_and_sets_post_where_it_stands() {
        let mut sim = Sim::new();
        let warrior = sim.spawn_player(UnitKind::Warrior, IVec2::new(2, 10));
        sim.order(&[warrior], OrderKind::Move(tile_center(IVec2::new(20, 10))));
        sim.run_secs(1.0);
        sim.order(&[warrior], OrderKind::Stop);
        sim.step();
        let stopped_at = sim.pos(warrior);
        sim.run_secs(2.0);
        assert!(sim.pos(warrior).distance(stopped_at) < 1.0);
        assert!(sim.get::<Post>(warrior).0.distance(stopped_at) < 1.0);
    }

    #[test]
    fn attack_order_chases_a_moving_enemy_and_kills_it() {
        let mut sim = Sim::new();
        let warrior = sim.spawn_player(UnitKind::Warrior, IVec2::new(2, 10));
        let enemy = sim.spawn_enemy(UnitKind::Pawn, IVec2::new(12, 10));
        let decoy = sim.spawn_enemy(UnitKind::Pawn, IVec2::new(4, 14));
        sim.order_single_move(enemy, tile_center(IVec2::new(25, 6)));
        sim.order(&[warrior], OrderKind::Attack(enemy));
        let killed = sim.run_until(20.0, |sim| !sim.is_alive(enemy));
        assert!(killed);
        assert!(sim.is_alive(decoy));
        assert!(full_health(&sim, decoy));
    }

    #[test]
    fn attack_order_against_a_crowd_stops_in_range_and_strikes() {
        let mut sim = Sim::with_balance(|b| b.warrior_combat.max_health = 10_000.0);
        let warrior = sim.spawn_player(UnitKind::Warrior, IVec2::new(4, 10));
        let target = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(12, 10));
        let crowd: Vec<Entity> = [(13, 10), (12, 11), (12, 9), (13, 11)]
            .into_iter()
            .map(|(x, y)| sim.spawn_enemy(UnitKind::Warrior, IVec2::new(x, y)))
            .collect();
        sim.order(&[warrior], OrderKind::Attack(target));
        let hit = sim.run_until(8.0, |sim| !full_health(sim, target));
        assert!(hit);
        let range = sim.resource::<Balance>().warrior_combat.range;
        for _ in 0..(3 * 64) {
            sim.step();
            if !sim.is_alive(target) {
                break;
            }
            assert!(sim.pos(warrior).distance(sim.pos(target)) <= range + 8.0);
            assert!(sim.pos(warrior).x < sim.pos(target).x + 8.0);
        }
        assert!(crowd.iter().all(|e| sim.is_alive(*e)));
    }

    #[test]
    fn attack_order_ends_on_kill_and_the_unit_fights_the_neighbor() {
        let mut sim = Sim::new();
        let warrior = sim.spawn_player(UnitKind::Warrior, IVec2::new(4, 10));
        let target = sim.spawn_enemy(UnitKind::Pawn, IVec2::new(10, 10));
        let neighbor = sim.spawn_enemy(UnitKind::Pawn, IVec2::new(11, 12));
        sim.order(&[warrior], OrderKind::Attack(target));
        let killed = sim.run_until(15.0, |sim| !sim.is_alive(target));
        assert!(killed);
        assert!(full_health(&sim, neighbor));
        sim.step();
        assert!(!sim.has::<ActiveOrder>(warrior));
        let hit = sim.run_until(8.0, |sim| !full_health(sim, neighbor));
        assert!(hit);
    }

    #[test]
    fn pawn_with_attack_order_only_walks_to_the_target() {
        let mut sim = Sim::new();
        let pawn = sim.spawn_player(UnitKind::Pawn, IVec2::new(4, 10));
        let enemy = sim.spawn_enemy(UnitKind::Pawn, IVec2::new(12, 10));
        sim.order(&[pawn], OrderKind::Attack(enemy));
        sim.step();
        assert!(sim.has::<ActiveOrder>(pawn));
        let arrived = sim.run_until(8.0, |sim| !sim.has::<ActiveOrder>(pawn));
        assert!(arrived);
        assert!(sim.pos(pawn).distance(sim.pos(enemy)) <= ESCORT_DISTANCE);
        assert!(!sim.has::<Target>(pawn));
        sim.run_secs(2.0);
        assert!(full_health(&sim, enemy));
    }

    #[test]
    fn attack_move_into_a_crowd_holds_range_on_its_target() {
        let mut sim = Sim::with_balance(|b| b.warrior_combat.max_health = 10_000.0);
        let warrior = sim.spawn_player(UnitKind::Warrior, IVec2::new(4, 10));
        let crowd: Vec<Entity> = [(12, 10), (13, 10), (12, 11), (12, 9), (13, 11)]
            .into_iter()
            .map(|(x, y)| sim.spawn_enemy(UnitKind::Warrior, IVec2::new(x, y)))
            .collect();
        sim.order(
            &[warrior],
            OrderKind::AttackMove(tile_center(IVec2::new(13, 10))),
        );
        let hit = sim.run_until(8.0, |sim| crowd.iter().any(|e| !full_health(sim, *e)));
        assert!(hit);
        let range = sim.resource::<Balance>().warrior_combat.range;
        for _ in 0..(3 * 64) {
            sim.step();
            let Some(Target(target)) = sim.world().get::<Target>(warrior).copied() else {
                continue;
            };
            if sim.is_alive(target) {
                assert!(sim.pos(warrior).distance(sim.pos(target)) <= range + 8.0);
            }
        }
    }
}
