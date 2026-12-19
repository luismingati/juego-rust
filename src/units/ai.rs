use bevy::prelude::*;

use crate::board::influence::{UpgradeBoost, boosted};
use crate::board::{MAX_SIZE, board_rect};
use crate::buildings::{Building, BuildingKind};
use crate::core::balance::Balance;
use crate::game::GameSet;
use crate::units::combat::{Health, Target, are_enemies, in_range};
use crate::units::role::Role;
use crate::units::runner::runner_in_reach;
use crate::units::{MoveTarget, Path, Team, Unit, UnitKind};
use crate::world::map::TILE;

pub struct AiPlugin;

impl Plugin for AiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedUpdate, think.in_set(GameSet::Ai));
    }
}

const REPATH_DISTANCE: f32 = 24.0;
const LINE_SLACK: f32 = 24.0;
const RALLY_GAP: f32 = 3.0 * TILE;
const CASTLE_THREAT_RADIUS: f32 = 8.0 * TILE;
const CASTLE_THREAT_BONUS: f32 = 10.0 * TILE;
const SWITCH_MARGIN: f32 = 2.0 * TILE;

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

pub fn threat_score(from: Vec2, enemy: Vec2, castle: Option<Vec2>) -> f32 {
    let near_castle = castle.is_some_and(|castle| in_range(enemy, castle, CASTLE_THREAT_RADIUS));
    let bonus = if near_castle {
        CASTLE_THREAT_BONUS
    } else {
        0.0
    };
    from.distance(enemy) - bonus
}

pub fn choose_battle_target(
    from: Vec2,
    current: Option<(Entity, Vec2)>,
    enemies: &[(Entity, Vec2)],
    castle: Option<Vec2>,
) -> Option<Entity> {
    let score = |pos: Vec2| threat_score(from, pos, castle);
    let best = enemies
        .iter()
        .map(|(entity, pos)| (*entity, score(*pos)))
        .min_by(|a, b| a.1.total_cmp(&b.1));
    match (current, best) {
        (Some((entity, pos)), Some((_, best_score)))
            if score(pos) <= best_score + SWITCH_MARGIN =>
        {
            Some(entity)
        }
        (_, best) => best.map(|(entity, _)| entity),
    }
}

pub fn is_chased(role: Role, pos: Vec2, castle: Option<Vec2>) -> bool {
    role != Role::Runner || castle.is_some_and(|castle| in_range(pos, castle, CASTLE_THREAT_RADIUS))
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

pub fn battle_goal(pos: Vec2, hold_x: Option<f32>, rally_x: f32) -> Option<Vec2> {
    let goal_x = hold_x.unwrap_or(rally_x);
    ((pos.x - goal_x).abs() > LINE_SLACK).then(|| Vec2::new(goal_x, pos.y))
}

pub fn needs_new_goal(current: Option<Vec2>, goal: Vec2) -> bool {
    current.is_none_or(|current| (current.x - goal.x).abs() > REPATH_DISTANCE)
}

pub fn rally_x() -> f32 {
    board_rect(MAX_SIZE).max.x + RALLY_GAP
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
    match battle_goal(pos, hold_x, rally_x()) {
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
    role: Role,
}

type Brain<'a> = (
    Entity,
    &'a UnitKind,
    &'a Team,
    &'a Transform,
    Option<&'a Target>,
    Option<&'a MoveTarget>,
    Option<&'a UpgradeBoost>,
);

fn think(
    mut commands: Commands,
    balance: Res<Balance>,
    everyone: Query<
        (Entity, &Transform, &Team, &UnitKind, Option<&Role>),
        (With<Unit>, With<Health>),
    >,
    brains: Query<Brain>,
    buildings: Query<(&Building, &Transform)>,
) {
    let castle = buildings
        .iter()
        .find(|(building, _)| building.kind == BuildingKind::Castle)
        .map(|(_, transform)| transform.translation.truncate());
    let snapshot: Vec<Snapshot> = everyone
        .iter()
        .map(|(entity, transform, team, kind, role)| Snapshot {
            entity,
            pos: transform.translation.truncate(),
            team: *team,
            kind: *kind,
            role: role.copied().unwrap_or_default(),
        })
        .collect();
    let position_of = |entity: Entity| {
        snapshot
            .iter()
            .find(|s| s.entity == entity)
            .map(|s| (s.entity, s.pos))
    };
    let front = player_front_line(snapshot.iter().map(|s| (s.team, s.kind, s.pos)));
    for (entity, kind, team, transform, target, move_target, boost) in &brains {
        if *team != Team::Player {
            continue;
        }
        let pos = transform.translation.truncate();
        let stats = boosted(*balance.combat(*kind), boost);
        if stats.damage <= 0.0 {
            continue;
        }
        let move_target = move_target.map(|m| m.0);
        let mut unit = commands.entity(entity);
        let (enemies, runners) = enemies_of(&snapshot, *team, castle);
        let current = target
            .and_then(|t| position_of(t.0))
            .filter(|(e, _)| enemies.iter().any(|(other, _)| other == e));
        let engaged = current.is_some_and(|(_, p)| in_range(pos, p, stats.range));
        let is_archer = *kind == UnitKind::Archer;
        if let Some(runner) = runner_in_reach(pos, stats.range, engaged, is_archer, front, &runners)
        {
            strike_in_place(&mut unit, target, runner, move_target);
            continue;
        }
        match choose_battle_target(pos, current, &enemies, castle) {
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

pub fn sight_for(balance: &Balance, kind: UnitKind) -> Sight {
    let detection = balance.detection_for(kind);
    Sight {
        detection,
        keep: detection * balance.target_keep_factor,
    }
}

type Foes = Vec<(Entity, Vec2)>;

fn enemies_of(snapshot: &[Snapshot], team: Team, castle: Option<Vec2>) -> (Foes, Foes) {
    let (mut chased, mut runners) = (Vec::new(), Vec::new());
    for s in snapshot.iter().filter(|s| are_enemies(team, s.team)) {
        let list = if is_chased(s.role, s.pos, castle) {
            &mut chased
        } else {
            &mut runners
        };
        list.push((s.entity, s.pos));
    }
    (chased, runners)
}

fn strike_in_place(
    unit: &mut EntityCommands,
    current: Option<&Target>,
    runner: Entity,
    move_target: Option<Vec2>,
) {
    if current.map(|t| t.0) != Some(runner) {
        unit.insert(Target(runner));
    }
    if move_target.is_some() {
        unit.remove::<(MoveTarget, Path)>();
    }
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
    fn troops_chase_runners_only_once_they_threaten_the_castle() {
        let castle = Some(Vec2::ZERO);
        let afield = Vec2::new(20.0 * TILE, 0.0);
        let at_the_gates = Vec2::new(3.0 * TILE, 0.0);
        assert!(!is_chased(Role::Runner, afield, castle));
        assert!(is_chased(Role::Runner, at_the_gates, castle));
        assert!(is_chased(Role::Common, afield, castle));
        assert!(is_chased(Role::Besieger, afield, None));
        assert!(!is_chased(Role::Runner, at_the_gates, None));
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
    fn front_liners_regroup_at_the_rally_line_from_either_side() {
        let rally = 800.0;
        assert_eq!(
            battle_goal(Vec2::new(0.0, 30.0), None, rally),
            Some(Vec2::new(800.0, 30.0))
        );
        assert_eq!(
            battle_goal(Vec2::new(1400.0, 30.0), None, rally),
            Some(Vec2::new(800.0, 30.0))
        );
        assert_eq!(battle_goal(Vec2::new(795.0, 30.0), None, rally), None);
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
            Some(Vec2::new(2000.0, 5.0))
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
        assert!((front - rally_x()).abs() <= LINE_SLACK + 1.0);
        let behind = front - sim.pos(archer).x;
        assert!(
            (behind - gap).abs() <= LINE_SLACK + 8.0,
            "archer {behind} behind"
        );
    }

    #[test]
    fn lone_archer_leads_the_advance() {
        let mut sim = Sim::new();
        sim.spawn_player(UnitKind::Archer, IVec2::new(4, 10));
        let enemy = sim.spawn_enemy(UnitKind::Monk, IVec2::new(30, 10));
        let killed = sim.run_until(30.0, |sim| !sim.is_alive(enemy));
        assert!(killed);
    }

    #[test]
    fn battle_target_ignores_distance_limits() {
        let far = (entity(1), Vec2::new(3000.0, 0.0));
        assert_eq!(
            choose_battle_target(Vec2::ZERO, None, &[far], None),
            Some(entity(1))
        );
    }

    #[test]
    fn enemies_near_the_castle_take_priority() {
        let castle = Vec2::ZERO;
        let raider = (entity(1), Vec2::new(4.0 * TILE, 0.0));
        let brawler = (entity(2), Vec2::new(14.0 * TILE, 0.0));
        let from = Vec2::new(12.0 * TILE, 0.0);
        assert_eq!(
            choose_battle_target(from, None, &[raider, brawler], Some(castle)),
            Some(entity(1))
        );
    }

    #[test]
    fn keeps_current_target_unless_another_is_clearly_better() {
        let current = (entity(1), Vec2::new(400.0, 0.0));
        let slightly_closer = (entity(2), Vec2::new(350.0, 0.0));
        let much_closer = (entity(3), Vec2::new(-50.0, 0.0));
        assert_eq!(
            choose_battle_target(Vec2::ZERO, Some(current), &[current, slightly_closer], None),
            Some(entity(1))
        );
        assert_eq!(
            choose_battle_target(
                Vec2::ZERO,
                Some(current),
                &[current, slightly_closer, much_closer],
                None
            ),
            Some(entity(3))
        );
    }

    #[test]
    fn idle_troops_wait_in_front_of_the_board_not_at_the_edge() {
        let mut sim = Sim::new();
        let warrior = sim.spawn_player(UnitKind::Warrior, IVec2::new(8, 4));
        sim.run_secs(15.0);
        assert!((sim.pos(warrior).x - rally_x()).abs() <= LINE_SLACK + 1.0);
    }

    #[test]
    fn troops_chase_an_enemy_on_the_far_side_of_the_field() {
        let mut sim = Sim::new();
        let warrior = sim.spawn_player(UnitKind::Warrior, IVec2::new(20, 17));
        let enemy = sim.spawn_enemy(UnitKind::Monk, IVec2::new(30, 2));
        let killed = sim.run_until(40.0, |sim| !sim.is_alive(enemy));
        assert!(killed);
        assert!(sim.is_alive(warrior));
    }

    #[test]
    fn backliners_follow_front_liners_fighting_beyond_the_rally_line() {
        let mut sim = Sim::new();
        sim.spawn_player(UnitKind::Warrior, IVec2::new(16, 10));
        let monk = sim.spawn_player(UnitKind::Monk, IVec2::new(12, 11));
        let brute = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(33, 10));
        sim.edit::<Health>(brute, |h| *h = Health::full(100_000.0));
        let followed = sim.run_until(20.0, |sim| sim.pos(monk).x > rally_x() + 4.0 * TILE);
        assert!(followed, "monk stayed at {}", sim.pos(monk).x / TILE);
    }

    #[test]
    fn the_whole_army_regroups_at_the_rally_line_after_a_horde() {
        let mut sim = Sim::new();
        let warrior = sim.spawn_player(UnitKind::Warrior, IVec2::new(30, 10));
        let archer = sim.spawn_player(UnitKind::Archer, IVec2::new(26, 10));
        sim.run_secs(20.0);
        assert!((sim.pos(warrior).x - rally_x()).abs() <= LINE_SLACK + 1.0);
        assert!(sim.pos(archer).x < sim.pos(warrior).x);
        assert!(rally_x() - sim.pos(archer).x < 6.0 * TILE);
    }
}
