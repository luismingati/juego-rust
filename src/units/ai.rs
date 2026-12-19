use bevy::prelude::*;

use crate::cards::CardCollection;
use crate::cards::effects::PlayerCards;
use crate::cards::modifiers::{combat_stats, detection_radius, upgrades_for};
use crate::core::balance::Balance;
use crate::game::GameSet;
use crate::units::combat::{Health, LastAttacker, Target, are_enemies, in_range};
use crate::units::{MoveTarget, Path, Team, Unit, UnitKind};
use crate::world::map::{TILE, walkable_rect};

pub struct AiPlugin;

impl Plugin for AiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedUpdate, think.in_set(GameSet::Ai));
    }
}

const REPATH_DISTANCE: f32 = 24.0;
const LINE_SLACK: f32 = 24.0;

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

pub fn needs_repath(current: Option<Vec2>, wanted: Vec2) -> bool {
    current.is_none_or(|current| !in_range(current, wanted, REPATH_DISTANCE))
}

pub fn is_front_liner(kind: UnitKind) -> bool {
    matches!(kind, UnitKind::Warrior | UnitKind::Lancer)
}

pub fn front_line_x(front_liners: impl IntoIterator<Item = Vec2>) -> Option<f32> {
    front_liners.into_iter().map(|pos| pos.x).reduce(f32::max)
}

pub fn hold_line_x(kind: UnitKind, front: Option<f32>, range: f32, fraction: f32) -> Option<f32> {
    if is_front_liner(kind) {
        return None;
    }
    front.map(|x| x - range * fraction)
}

pub fn battle_goal(pos: Vec2, hold_x: Option<f32>, east_x: f32) -> Option<Vec2> {
    let off_line = match hold_x {
        Some(x) => (pos.x - x.min(east_x)).abs() > LINE_SLACK,
        None => pos.x < east_x - LINE_SLACK,
    };
    let goal_x = hold_x.map_or(east_x, |x| x.min(east_x));
    off_line.then(|| Vec2::new(goal_x, pos.y))
}

pub fn needs_new_goal(current: Option<Vec2>, goal: Vec2) -> bool {
    current.is_none_or(|current| (current.x - goal.x).abs() > REPATH_DISTANCE)
}

pub fn battle_east_x() -> f32 {
    walkable_rect().max.x - TILE
}

pub fn player_front_line(units: impl IntoIterator<Item = (Team, UnitKind, Vec2)>) -> Option<f32> {
    front_line_x(
        units
            .into_iter()
            .filter(|(team, kind, _)| *team == Team::Player && is_front_liner(*kind))
            .map(|(_, _, pos)| pos),
    )
}

pub fn steer_to_battle_line(
    unit: &mut EntityCommands,
    pos: Vec2,
    hold_x: Option<f32>,
    move_target: Option<Vec2>,
) {
    match battle_goal(pos, hold_x, battle_east_x()) {
        Some(goal) => {
            if needs_new_goal(move_target, goal) {
                unit.insert(MoveTarget(goal));
            }
        }
        None => {
            if move_target.is_some() {
                unit.remove::<(MoveTarget, Path)>();
            }
        }
    }
}

#[derive(Clone, Copy)]
struct Snapshot {
    entity: Entity,
    pos: Vec2,
    team: Team,
    kind: UnitKind,
}

type Brain<'a> = (
    Entity,
    &'a UnitKind,
    &'a Team,
    &'a Transform,
    Option<&'a Target>,
    Option<&'a LastAttacker>,
    Option<&'a MoveTarget>,
);

fn think(
    mut commands: Commands,
    balance: Res<Balance>,
    cards: Res<PlayerCards>,
    everyone: Query<(Entity, &Transform, &Team, &UnitKind), (With<Unit>, With<Health>)>,
    brains: Query<Brain>,
) {
    let snapshot: Vec<Snapshot> = everyone
        .iter()
        .map(|(entity, transform, team, kind)| Snapshot {
            entity,
            pos: transform.translation.truncate(),
            team: *team,
            kind: *kind,
        })
        .collect();
    let position_of = |entity: Entity| {
        snapshot
            .iter()
            .find(|s| s.entity == entity)
            .map(|s| (s.entity, s.pos))
    };
    let front = player_front_line(snapshot.iter().map(|s| (s.team, s.kind, s.pos)));
    for (entity, kind, team, transform, target, attacker, move_target) in &brains {
        if *team != Team::Player {
            continue;
        }
        let pos = transform.translation.truncate();
        let upgrades = upgrades_for(&cards, *team);
        let stats = combat_stats(&balance, upgrades, *kind);
        if stats.damage <= 0.0 {
            continue;
        }
        let move_target = move_target.map(|m| m.0);
        let mut unit = commands.entity(entity);
        let enemies = enemies_of(&snapshot, *team);
        let current = target.and_then(|t| position_of(t.0));
        let retaliation = attacker.and_then(|a| position_of(a.0)).map(|(e, _)| e);
        if attacker.is_some() && retaliation.is_none() {
            unit.remove::<LastAttacker>();
        }
        let sight = sight_for(&balance, upgrades, *kind);
        match choose_target(pos, sight, current, &enemies, retaliation) {
            Some(chosen) => {
                let chosen_pos = position_of(chosen).map_or(pos, |(_, p)| p);
                engage(
                    &mut unit,
                    pos,
                    (chosen, chosen_pos),
                    stats.range,
                    move_target,
                );
            }
            None => {
                if target.is_some() {
                    unit.remove::<Target>();
                }
                let hold = hold_line_x(*kind, front, stats.range, balance.backline_range_fraction);
                steer_to_battle_line(&mut unit, pos, hold, move_target);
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
) {
    unit.insert(Target(target));
    if in_range(pos, target_pos, range) {
        if move_target.is_some() {
            unit.remove::<(MoveTarget, Path)>();
        }
        return;
    }
    if needs_repath(move_target, target_pos) {
        unit.insert(MoveTarget(target_pos));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::grid::tile_center;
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
    fn repath_only_when_target_moved_enough() {
        assert!(needs_repath(None, Vec2::ZERO));
        assert!(!needs_repath(Some(Vec2::new(5.0, 0.0)), Vec2::ZERO));
        assert!(needs_repath(Some(Vec2::new(100.0, 0.0)), Vec2::ZERO));
    }

    #[test]
    fn front_line_is_the_most_advanced_front_liner() {
        assert_eq!(front_line_x([]), None);
        let units = [
            (Team::Player, UnitKind::Warrior, Vec2::new(100.0, 0.0)),
            (Team::Player, UnitKind::Lancer, Vec2::new(250.0, 40.0)),
            (Team::Player, UnitKind::Archer, Vec2::new(900.0, 0.0)),
            (Team::Enemy, UnitKind::Warrior, Vec2::new(800.0, 0.0)),
        ];
        assert_eq!(player_front_line(units), Some(250.0));
    }

    #[test]
    fn archers_and_monks_hold_behind_the_front_by_a_share_of_their_range() {
        assert_eq!(hold_line_x(UnitKind::Warrior, Some(500.0), 64.0, 0.5), None);
        assert_eq!(
            hold_line_x(UnitKind::Archer, Some(500.0), 200.0, 0.5),
            Some(400.0)
        );
        assert_eq!(
            hold_line_x(UnitKind::Monk, Some(500.0), 100.0, 0.6),
            Some(440.0)
        );
        assert_eq!(hold_line_x(UnitKind::Archer, None, 200.0, 0.5), None);
    }

    #[test]
    fn front_liners_march_east_until_the_far_side() {
        let pos = Vec2::new(0.0, 30.0);
        assert_eq!(battle_goal(pos, None, 800.0), Some(Vec2::new(800.0, 30.0)));
        assert_eq!(battle_goal(Vec2::new(795.0, 30.0), None, 800.0), None);
    }

    #[test]
    fn backliners_step_to_their_line_from_either_side() {
        let hold = Some(300.0);
        assert_eq!(
            battle_goal(Vec2::new(0.0, 5.0), hold, 800.0),
            Some(Vec2::new(300.0, 5.0))
        );
        assert_eq!(
            battle_goal(Vec2::new(500.0, 5.0), hold, 800.0),
            Some(Vec2::new(300.0, 5.0))
        );
        assert_eq!(battle_goal(Vec2::new(310.0, 5.0), hold, 800.0), None);
        assert_eq!(
            battle_goal(Vec2::new(0.0, 5.0), Some(2000.0), 800.0),
            Some(Vec2::new(800.0, 5.0))
        );
    }

    #[test]
    fn new_goal_only_when_the_line_moved_enough() {
        let goal = Vec2::new(300.0, 0.0);
        assert!(needs_new_goal(None, goal));
        assert!(!needs_new_goal(Some(Vec2::new(310.0, 90.0)), goal));
        assert!(needs_new_goal(Some(Vec2::new(200.0, 0.0)), goal));
    }

    fn full_health(sim: &Sim, unit: Entity) -> bool {
        let health = sim.get::<Health>(unit);
        health.current >= health.max
    }

    #[test]
    fn troop_marches_east_and_kills_the_enemy_it_meets() {
        let mut sim = Sim::new();
        let warrior = sim.spawn_player(UnitKind::Warrior, IVec2::new(5, 10));
        let enemy = sim.spawn_enemy(UnitKind::Monk, IVec2::new(24, 10));
        let killed = sim.run_until(30.0, |sim| !sim.is_alive(enemy));
        assert!(killed);
        assert!(sim.is_alive(warrior));
        assert!(full_health(&sim, warrior));
        assert!(sim.pos(warrior).x > tile_center(IVec2::new(20, 10)).x);
    }

    #[test]
    fn archer_keeps_behind_the_warrior_without_enemies() {
        let mut sim = Sim::new();
        let warrior = sim.spawn_player(UnitKind::Warrior, IVec2::new(8, 10));
        let archer = sim.spawn_player(UnitKind::Archer, IVec2::new(4, 10));
        sim.run_secs(20.0);
        let balance = sim.resource::<Balance>();
        let gap = balance.archer_combat.range * balance.backline_range_fraction;
        let front = sim.pos(warrior).x;
        assert!((front - battle_east_x()).abs() <= LINE_SLACK + 1.0);
        let behind = front - sim.pos(archer).x;
        assert!(
            (behind - gap).abs() <= LINE_SLACK + 8.0,
            "archer {behind} behind"
        );
    }

    #[test]
    fn lone_archer_leads_the_advance() {
        let mut sim = Sim::new();
        let archer = sim.spawn_player(UnitKind::Archer, IVec2::new(4, 10));
        let enemy = sim.spawn_enemy(UnitKind::Monk, IVec2::new(30, 10));
        let killed = sim.run_until(30.0, |sim| !sim.is_alive(enemy));
        assert!(killed);
        assert!(sim.pos(archer).x > tile_center(IVec2::new(18, 10)).x);
    }
}
