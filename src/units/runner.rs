use bevy::prelude::*;

use crate::units::ai::nearest_within;
use crate::world::map::TILE;

#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RunnerHunter;

pub fn hunted_runner(
    hunter: bool,
    from: Vec2,
    sight: f32,
    runners: &[(Entity, Vec2)],
) -> Option<Entity> {
    hunter
        .then(|| nearest_within(from, sight, runners.iter().copied()))
        .flatten()
}

pub const FLANK_CLEARANCE_RADII: f32 = 2.5;
pub const FLANK_DEPTH: f32 = 2.0 * TILE;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flank {
    pub clearance: f32,
    pub depth: f32,
    pub bounds: Rect,
}

impl Flank {
    pub fn new(unit_radius: f32, bounds: Rect) -> Self {
        Self {
            clearance: unit_radius * FLANK_CLEARANCE_RADII,
            depth: FLANK_DEPTH,
            bounds,
        }
    }
}

pub fn flank_waypoint(pos: Vec2, goal: Vec2, blockers: &[Vec2], flank: Flank) -> Option<Vec2> {
    let heading = goal.x - pos.x;
    if heading.abs() <= f32::EPSILON {
        return None;
    }
    let heading = heading.signum();
    let ahead = |b: Vec2| {
        (b.x - pos.x) * heading > flank.clearance * 0.25
            && (goal.x - b.x) * heading > 0.0
            && distance_to_segment(b, pos, goal) <= flank.clearance * 2.0
    };
    let first = blockers
        .iter()
        .copied()
        .filter(|b| ahead(*b))
        .min_by(|a, b| (a.x - pos.x).abs().total_cmp(&(b.x - pos.x).abs()))?;
    let rank: Vec<Vec2> = blockers
        .iter()
        .copied()
        .filter(|b| (b.x - first.x).abs() <= flank.depth)
        .collect();
    let ys: Vec<f32> = rank.iter().map(|b| b.y).collect();
    let (low, high) = line_ends(first.y, &ys, flank.clearance * 2.0);
    let far_x = rank
        .iter()
        .map(|b| b.x * heading)
        .fold(first.x * heading, f32::max)
        * heading;
    [high + flank.clearance, low - flank.clearance]
        .into_iter()
        .filter(|y| (flank.bounds.min.y..=flank.bounds.max.y).contains(y))
        .min_by(|a, b| detour(pos.y, goal.y, *a).total_cmp(&detour(pos.y, goal.y, *b)))
        .map(|y| Vec2::new(far_x, y))
}

fn detour(from: f32, to: f32, through: f32) -> f32 {
    (from - through).abs() + (to - through).abs()
}

pub fn line_ends(start: f32, ys: &[f32], gap: f32) -> (f32, f32) {
    let mut sorted = ys.to_vec();
    sorted.sort_by(f32::total_cmp);
    let mut high = start;
    for y in sorted.iter().filter(|y| **y > start) {
        if *y - high > gap {
            break;
        }
        high = *y;
    }
    let mut low = start;
    for y in sorted.iter().rev().filter(|y| **y < start) {
        if low - *y > gap {
            break;
        }
        low = *y;
    }
    (low, high)
}

pub fn distance_to_segment(point: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let length2 = ab.length_squared();
    if length2 <= f32::EPSILON {
        return point.distance(a);
    }
    let t = ((point - a).dot(ab) / length2).clamp(0.0, 1.0);
    point.distance(a + ab * t)
}

pub fn has_passed_the_line(x: f32, front_x: Option<f32>) -> bool {
    front_x.is_none_or(|front| x < front)
}

pub fn runner_past_the_line(
    from: Vec2,
    range: f32,
    front_x: Option<f32>,
    runners: &[(Entity, Vec2)],
) -> Option<Entity> {
    nearest_within(
        from,
        range,
        runners
            .iter()
            .copied()
            .filter(|(_, pos)| has_passed_the_line(pos.x, front_x)),
    )
}

pub fn passing_runner(from: Vec2, range: f32, runners: &[(Entity, Vec2)]) -> Option<Entity> {
    nearest_within(from, range, runners.iter().copied())
}

pub fn runner_in_reach(
    from: Vec2,
    range: f32,
    engaged: bool,
    is_archer: bool,
    front_x: Option<f32>,
    runners: &[(Entity, Vec2)],
) -> Option<Entity> {
    let priority = is_archer
        .then(|| runner_past_the_line(from, range, front_x, runners))
        .flatten();
    priority.or_else(|| {
        (!engaged)
            .then(|| passing_runner(from, range, runners))
            .flatten()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::sim::Sim;
    use crate::units::UnitKind;
    use crate::units::ai::rally_x;
    use crate::units::combat::{Health, Target};
    use crate::units::role::Role;

    fn entity(n: u32) -> Entity {
        Entity::from_raw_u32(n).unwrap()
    }

    fn flank() -> Flank {
        Flank {
            clearance: 50.0,
            depth: 128.0,
            bounds: Rect::new(-1000.0, -400.0, 1000.0, 400.0),
        }
    }

    fn column(x: f32, ys: &[f32]) -> Vec<Vec2> {
        ys.iter().map(|y| Vec2::new(x, *y)).collect()
    }

    #[test]
    fn open_field_needs_no_detour() {
        let blockers = column(0.0, &[300.0]);
        let found = flank_waypoint(
            Vec2::new(500.0, 0.0),
            Vec2::new(-500.0, 0.0),
            &blockers,
            flank(),
        );
        assert_eq!(found, None);
    }

    #[test]
    fn runner_goes_around_the_nearest_tip_of_the_line() {
        let blockers = column(0.0, &[-60.0, 0.0, 60.0, 120.0]);
        let found = flank_waypoint(
            Vec2::new(500.0, 20.0),
            Vec2::new(-500.0, 0.0),
            &blockers,
            flank(),
        )
        .unwrap();
        assert_eq!(found, Vec2::new(0.0, -110.0));
    }

    #[test]
    fn detour_clears_every_rank_of_the_formation() {
        let mut blockers = column(0.0, &[-60.0, 0.0, 60.0]);
        blockers.extend(column(-64.0, &[-30.0, 30.0]));
        let found = flank_waypoint(
            Vec2::new(500.0, 50.0),
            Vec2::new(-500.0, 50.0),
            &blockers,
            flank(),
        )
        .unwrap();
        assert_eq!(found, Vec2::new(-64.0, 110.0));
    }

    #[test]
    fn runner_slips_through_a_wide_gap_in_the_line() {
        let blockers = column(0.0, &[-300.0, -240.0, 0.0, 240.0]);
        let found = flank_waypoint(
            Vec2::new(500.0, 10.0),
            Vec2::new(-500.0, 10.0),
            &blockers,
            flank(),
        )
        .unwrap();
        assert_eq!(found, Vec2::new(0.0, 50.0));
    }

    #[test]
    fn runner_takes_the_other_tip_when_one_side_is_the_shore() {
        let blockers = column(0.0, &[300.0, 360.0]);
        let found = flank_waypoint(
            Vec2::new(500.0, 330.0),
            Vec2::new(-500.0, 330.0),
            &blockers,
            flank(),
        )
        .unwrap();
        assert_eq!(found, Vec2::new(0.0, 250.0));
    }

    #[test]
    fn a_wall_from_shore_to_shore_leaves_no_way_around() {
        let ys: Vec<f32> = (-8..=8).map(|i| i as f32 * 50.0).collect();
        let blockers = column(0.0, &ys);
        let found = flank_waypoint(
            Vec2::new(500.0, 0.0),
            Vec2::new(-500.0, 0.0),
            &blockers,
            flank(),
        );
        assert_eq!(found, None);
    }

    #[test]
    fn troops_already_passed_no_longer_block() {
        let blockers = column(0.0, &[0.0]);
        let found = flank_waypoint(
            Vec2::new(-10.0, 50.0),
            Vec2::new(-500.0, 0.0),
            &blockers,
            flank(),
        );
        assert_eq!(found, None);
    }

    #[test]
    fn line_ends_stop_at_gaps_wider_than_a_runner() {
        assert_eq!(
            line_ends(0.0, &[-50.0, 0.0, 40.0, 300.0], 100.0),
            (-50.0, 40.0)
        );
        assert_eq!(line_ends(5.0, &[], 100.0), (5.0, 5.0));
    }

    #[test]
    fn archers_shoot_first_the_runner_that_slipped_past_the_line() {
        let behind = (entity(1), Vec2::new(100.0, 0.0));
        let ahead = (entity(2), Vec2::new(250.0, 0.0));
        let runners = [ahead, behind];
        let from = Vec2::new(150.0, 0.0);
        assert_eq!(
            runner_past_the_line(from, 300.0, Some(200.0), &runners),
            Some(entity(1))
        );
        assert_eq!(
            runner_past_the_line(from, 300.0, Some(50.0), &runners),
            None
        );
        assert_eq!(
            runner_past_the_line(from, 60.0, None, &runners),
            Some(entity(1))
        );
    }

    #[test]
    fn engaged_troops_keep_their_foe_but_archers_still_turn_on_runners_past_the_line() {
        let runner = (entity(1), Vec2::new(100.0, 0.0));
        let from = Vec2::new(150.0, 0.0);
        let front = Some(200.0);
        assert_eq!(
            runner_in_reach(from, 64.0, true, false, front, &[runner]),
            None
        );
        assert_eq!(
            runner_in_reach(from, 64.0, false, false, front, &[runner]),
            Some(entity(1))
        );
        assert_eq!(
            runner_in_reach(from, 300.0, true, true, front, &[runner]),
            Some(entity(1))
        );
        assert_eq!(
            runner_in_reach(from, 30.0, false, false, front, &[runner]),
            None
        );
    }

    #[test]
    fn only_hunters_go_after_the_nearest_runner_in_sight() {
        let near = (entity(1), Vec2::new(100.0, 0.0));
        let far = (entity(2), Vec2::new(300.0, 0.0));
        let runners = [far, near];
        assert_eq!(
            hunted_runner(true, Vec2::ZERO, 400.0, &runners),
            Some(near.0)
        );
        assert_eq!(hunted_runner(false, Vec2::ZERO, 400.0, &runners), None);
        assert_eq!(hunted_runner(true, Vec2::ZERO, 50.0, &runners), None);
    }

    #[test]
    fn distance_to_segment_clamps_to_the_ends() {
        let (a, b) = (Vec2::ZERO, Vec2::new(100.0, 0.0));
        assert_eq!(distance_to_segment(Vec2::new(50.0, 30.0), a, b), 30.0);
        assert_eq!(distance_to_segment(Vec2::new(-40.0, 30.0), a, b), 50.0);
    }

    fn spawn_runner(sim: &mut Sim, tile: IVec2) -> Entity {
        let runner = sim.spawn_enemy(UnitKind::Warrior, tile);
        sim.world_mut()
            .entity_mut(runner)
            .insert((Role::Runner, Health::full(100_000.0)));
        runner
    }

    fn targets_a_troop(sim: &Sim, runner: Entity, troops: &[Entity]) -> bool {
        sim.has::<Target>(runner) && troops.contains(&sim.get::<Target>(runner).0)
    }

    #[test]
    fn runner_goes_around_the_troops_and_reaches_the_castle() {
        let mut sim = Sim::new();
        let castle = sim.spawn_castle();
        let troops: Vec<Entity> = (7..=13)
            .map(|y| sim.spawn_player(UnitKind::Warrior, IVec2::new(22, y)))
            .collect();
        sim.run_secs(2.0);
        let runner = spawn_runner(&mut sim, IVec2::new(33, 10));
        let mut fought = false;
        let hit = sim.run_until(30.0, |sim| {
            fought |= targets_a_troop(sim, runner, &troops);
            sim.get::<Health>(castle).is_wounded()
        });
        assert!(hit, "runner stuck at {}", sim.pos(runner) / TILE);
        assert!(!fought, "the runner stopped to fight the troops");
    }

    #[test]
    fn troops_strike_a_passing_runner_without_leaving_their_post() {
        let mut sim = Sim::new();
        sim.spawn_castle();
        let warrior = sim.spawn_player(UnitKind::Warrior, IVec2::new(22, 10));
        sim.run_secs(3.0);
        let post = sim.pos(warrior);
        assert!((post.x - rally_x()).abs() < TILE);
        let runner = spawn_runner(&mut sim, IVec2::new(33, 10));
        let mut drift: f32 = 0.0;
        let passed = sim.run_until(20.0, |sim| {
            drift = drift.max(sim.pos(warrior).distance(post));
            sim.pos(runner).x < post.x - 4.0 * TILE
        });
        assert!(passed, "runner stuck at {}", sim.pos(runner) / TILE);
        assert!(
            sim.get::<Health>(runner).is_wounded(),
            "nobody hit the runner"
        );
        assert!(drift < 0.5 * TILE, "warrior drifted {drift}");
    }
}
