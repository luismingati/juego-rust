use bevy::prelude::*;

use crate::core::balance::Balance;
use crate::core::grid::{Grid, world_to_tile};
use crate::units::combat::Target;
use crate::units::spatial::SpatialGrid;
use crate::units::{Path, Unit};
use crate::world::map::walkable_rect;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    pub pos: Vec2,
    pub moving: bool,
    pub heading: Option<Vec2>,
}

pub fn separation_push(a: Vec2, b: Vec2, min_distance: f32) -> Vec2 {
    let offset = a - b;
    let distance = offset.length();
    if distance >= min_distance {
        return Vec2::ZERO;
    }
    let direction = if distance > 1e-3 {
        offset / distance
    } else {
        Vec2::X
    };
    direction * (min_distance - distance) / 2.0
}

pub fn shares(a_moving: bool, b_moving: bool) -> (f32, f32) {
    match (a_moving, b_moving) {
        (true, false) => (2.0, 0.0),
        (false, true) => (0.0, 2.0),
        _ => (1.0, 1.0),
    }
}

pub fn sidestep(push: Vec2, heading: Option<Vec2>) -> Vec2 {
    let Some(heading) = heading.and_then(Vec2::try_normalize) else {
        return push;
    };
    let along = push.dot(heading);
    if along >= 0.0 {
        return push;
    }
    let lateral = push - heading * along;
    let side = lateral.try_normalize().unwrap_or(heading.perp());
    side * push.length()
}

pub fn separation_shifts(
    bodies: &[Body],
    pairs: &[(usize, usize)],
    min_distance: f32,
    softness: f32,
) -> Vec<Vec2> {
    let mut pushes = vec![Vec2::ZERO; bodies.len()];
    for &(i, j) in pairs {
        let (a, b) = (&bodies[i], &bodies[j]);
        let push = separation_push(a.pos, b.pos, min_distance);
        if push == Vec2::ZERO {
            continue;
        }
        let (share_a, share_b) = shares(a.moving, b.moving);
        pushes[i] += push * share_a * softness;
        pushes[j] -= push * share_b * softness;
    }
    pushes
        .into_iter()
        .zip(bodies)
        .map(|(push, body)| sidestep(push, body.heading))
        .collect()
}

pub fn close_pairs(
    spatial: &SpatialGrid,
    found: &[(Entity, Body)],
    reach: f32,
) -> Vec<(usize, usize)> {
    let body_of: Vec<Option<usize>> = spatial
        .entries()
        .iter()
        .map(|n| found.binary_search_by_key(&n.entity, |(e, _)| *e).ok())
        .collect();
    let mut pairs: Vec<(usize, usize)> = found
        .iter()
        .enumerate()
        .flat_map(|(i, (_, body))| {
            spatial
                .candidate_indices(body.pos, reach)
                .filter_map(|index| body_of[index])
                .filter(move |j| *j > i)
                .map(move |j| (i, j))
        })
        .filter(|&(i, j)| found[i].1.pos.distance_squared(found[j].1.pos) < reach * reach)
        .collect();
    pairs.sort_unstable();
    pairs.dedup();
    pairs
}

fn waypoint_of(path: Option<&Path>) -> Option<Vec2> {
    let path = path?;
    path.waypoints.get(path.next).copied()
}

fn heading(pos: Vec2, toward: Option<Vec2>) -> Option<Vec2> {
    toward.and_then(|at| (at - pos).try_normalize())
}

pub fn separate_units(
    time: Res<Time>,
    grid: Res<Grid>,
    spatial: Res<SpatialGrid>,
    balance: Res<Balance>,
    mut query: Query<(Entity, &mut Transform, Option<&Path>, Option<&Target>), With<Unit>>,
) {
    let mut found: Vec<(Entity, Body, Option<Entity>)> = query
        .iter()
        .map(|(entity, transform, path, target)| {
            let pos = transform.translation.truncate();
            let waypoint = waypoint_of(path);
            let body = Body {
                pos,
                moving: path.is_some(),
                heading: heading(pos, waypoint),
            };
            (entity, body, target.map(|t| t.0))
        })
        .collect();
    found.sort_by_key(|(entity, ..)| *entity);
    let position_of = |entity: Entity| {
        found
            .binary_search_by_key(&entity, |(e, ..)| *e)
            .ok()
            .map(|i| found[i].1.pos)
    };
    let bodies: Vec<Body> = found
        .iter()
        .map(|(_, body, target)| match body.heading {
            Some(_) => *body,
            None => Body {
                heading: heading(body.pos, target.and_then(position_of)),
                ..*body
            },
        })
        .collect();
    let found: Vec<(Entity, Body)> = found
        .into_iter()
        .zip(&bodies)
        .map(|((entity, ..), body)| (entity, *body))
        .collect();
    let min_distance = balance.unit_radius * 2.0;
    let pairs = close_pairs(&spatial, &found, min_distance);
    let softness = (balance.separation_rate * time.delta_secs()).min(1.0);
    let shifts = separation_shifts(&bodies, &pairs, min_distance, softness);
    let bounds = walkable_rect();
    for ((entity, body), shift) in found.into_iter().zip(shifts) {
        if shift == Vec2::ZERO {
            continue;
        }
        let Ok((_, mut transform, ..)) = query.get_mut(entity) else {
            continue;
        };
        let to = (body.pos + shift).clamp(bounds.min, bounds.max);
        if world_to_tile(to) != world_to_tile(body.pos) && !grid.is_free(world_to_tile(to)) {
            continue;
        }
        transform.translation.x = to.x;
        transform.translation.y = to.y;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::sim::Sim;
    use crate::units::role::Role;
    use crate::units::spatial::Neighbor;
    use crate::units::{Team, UnitKind};
    use crate::world::map::TILE;

    fn standing(x: f32, y: f32) -> Body {
        Body {
            pos: Vec2::new(x, y),
            moving: false,
            heading: None,
        }
    }

    fn walking(x: f32, y: f32, heading: Vec2) -> Body {
        Body {
            pos: Vec2::new(x, y),
            moving: true,
            heading: Some(heading),
        }
    }

    #[test]
    fn separation_pushes_overlapping_units_apart() {
        let push = separation_push(Vec2::ZERO, Vec2::new(10.0, 0.0), 30.0);
        assert_eq!(push, Vec2::new(-10.0, 0.0));
        assert_eq!(
            separation_push(Vec2::ZERO, Vec2::new(40.0, 0.0), 30.0),
            Vec2::ZERO
        );
    }

    #[test]
    fn the_one_walking_in_makes_room_for_the_one_standing() {
        assert_eq!(shares(true, false), (2.0, 0.0));
        assert_eq!(shares(false, true), (0.0, 2.0));
        assert_eq!(shares(false, false), (1.0, 1.0));
        assert_eq!(shares(true, true), (1.0, 1.0));
    }

    #[test]
    fn a_walker_blocked_from_ahead_slides_to_the_side_not_back() {
        let back = Vec2::new(-10.0, 2.0);
        let slid = sidestep(back, Some(Vec2::X));
        assert_eq!(slid.x, 0.0);
        assert!(slid.y > 0.0);
        assert!((slid.length() - back.length()).abs() < 1e-4);
        let straight_back = sidestep(Vec2::new(-10.0, 0.0), Some(Vec2::X));
        assert_eq!(straight_back.x, 0.0);
        assert!((straight_back.y.abs() - 10.0).abs() < 1e-4);
        let ahead = Vec2::new(5.0, 3.0);
        assert_eq!(sidestep(ahead, Some(Vec2::X)), ahead);
        assert_eq!(sidestep(back, None), back);
    }

    #[test]
    fn standing_fighters_are_never_pushed_by_those_arriving() {
        let bodies = [
            standing(0.0, 0.0),
            walking(-20.0, 1.0, Vec2::X),
            standing(30.0, 0.0),
        ];
        let pairs = [(0, 1), (0, 2), (1, 2)];
        let shifts = separation_shifts(&bodies, &pairs, 36.0, 0.5);
        assert!(shifts[0].x < 0.0, "{shifts:?}");
        assert!(shifts[2].x > 0.0);
        assert!((shifts[0].x + shifts[2].x).abs() < 1e-4);
        assert!(shifts[1].x.abs() < 1e-4);
        assert!(shifts[1].y > 0.0);
    }

    #[test]
    fn close_pairs_from_the_grid_are_every_pair_within_reach() {
        let mut found: Vec<(Entity, Body)> = (0..60u32)
            .map(|n| {
                let (x, y) = ((n * 37 % 500) as f32, (n * 53 % 300) as f32);
                (Entity::from_raw_u32(n + 1).unwrap(), standing(x, y))
            })
            .collect();
        found.sort_by_key(|(entity, _)| *entity);
        let mut spatial = SpatialGrid::default();
        spatial.rebuild(found.iter().map(|(entity, b)| Neighbor {
            entity: *entity,
            pos: b.pos,
            team: Team::Player,
            role: Role::Common,
        }));
        let near = close_pairs(&spatial, &found, 96.0);
        let expected: Vec<(usize, usize)> = (0..found.len())
            .flat_map(|i| (i + 1..found.len()).map(move |j| (i, j)))
            .filter(|&(i, j)| found[i].1.pos.distance(found[j].1.pos) < 96.0)
            .collect();
        assert!(!expected.is_empty());
        assert_eq!(near, expected);
    }

    fn sturdy_sim() -> Sim {
        Sim::with_balance(|b| {
            b.warrior_combat.max_health = 1e6;
            b.lancer_combat.max_health = 1e6;
        })
    }

    fn mean_x(sim: &Sim, units: &[Entity]) -> f32 {
        units.iter().map(|u| sim.pos(*u).x).sum::<f32>() / units.len() as f32
    }

    fn column(sim: &mut Sim, team: Team, kind: UnitKind, x: i32, ys: &[i32]) -> Vec<Entity> {
        ys.iter()
            .map(|y| match team {
                Team::Player => sim.spawn_player(kind, IVec2::new(x, *y)),
                Team::Enemy => sim.spawn_enemy(kind, IVec2::new(x, *y)),
            })
            .collect()
    }

    #[test]
    fn lines_in_contact_hold_still_without_pushing() {
        let mut sim = sturdy_sim();
        let rows = [8, 10, 12];
        let allies = column(&mut sim, Team::Player, UnitKind::Warrior, 22, &rows);
        column(&mut sim, Team::Player, UnitKind::Warrior, 21, &rows);
        let enemies = column(&mut sim, Team::Enemy, UnitKind::Warrior, 25, &rows);
        sim.run_secs(3.0);
        let before = (mean_x(&sim, &allies), mean_x(&sim, &enemies));
        sim.run_secs(5.0);
        let after = (mean_x(&sim, &allies), mean_x(&sim, &enemies));
        assert!((after.0 - before.0).abs() < 8.0, "{before:?} -> {after:?}");
        assert!((after.1 - before.1).abs() < 8.0, "{before:?} -> {after:?}");
    }

    #[test]
    fn crowded_clash_does_not_shake() {
        let mut sim = sturdy_sim();
        let mut units = Vec::new();
        for i in 0..8 {
            let kind = if i % 2 == 0 {
                UnitKind::Warrior
            } else {
                UnitKind::Lancer
            };
            units.push(sim.spawn_player(kind, IVec2::new(23 + i % 2, 10 + i % 3)));
        }
        for i in 0..8 {
            let tile = IVec2::new(28 + i % 2, 9 + (i / 2) % 2);
            units.push(sim.spawn_enemy(UnitKind::Warrior, tile));
        }
        sim.run_secs(4.0);
        let mut last: Vec<Vec2> = units.iter().map(|u| sim.pos(*u)).collect();
        let mut walked = vec![0.0; units.len()];
        sim.run_until(4.0, |sim| {
            for (i, unit) in units.iter().enumerate() {
                let pos = sim.pos(*unit);
                walked[i] += pos.distance(last[i]);
                last[i] = pos;
            }
            false
        });
        let worst = walked.iter().copied().fold(0.0, f32::max);
        assert!(worst < 2.0 * TILE, "vai-e-vem de {worst} px: {walked:?}");
    }
}
