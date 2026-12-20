use std::collections::HashSet;

use bevy::prelude::*;

use crate::board::influence::UpgradeBoost;
use crate::core::balance::Balance;
use crate::core::grid::{Grid, world_to_tile};
use crate::rounds::WaveEnemy;
use crate::rounds::waves::EnemySpec;
use crate::units::spatial::SpatialGrid;
use crate::units::{Path, Team, Unit, UnitKind};
use crate::world::map::{TILE, walkable_rect};

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct ClashWeightFactor(pub f32);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClashBalance {
    pub warrior_weight: f32,
    pub lancer_weight: f32,
    pub archer_weight: f32,
    pub monk_weight: f32,
    pub elite_weight_multiplier: f32,
    pub boss_weight: f32,
    pub contact_reach: f32,
    pub support_reach: f32,
    pub recede_speed_per_weight: f32,
    pub max_recede_speed: f32,
    pub ally_spacing_rate: f32,
    pub engaged_speed_factor: f32,
}

impl Default for ClashBalance {
    fn default() -> Self {
        Self {
            warrior_weight: 3.0,
            lancer_weight: 2.0,
            archer_weight: 1.0,
            monk_weight: 1.0,
            elite_weight_multiplier: 2.0,
            boss_weight: 20.0,
            contact_reach: 1.25 * TILE,
            support_reach: 1.5 * TILE,
            recede_speed_per_weight: 6.0,
            max_recede_speed: 20.0,
            ally_spacing_rate: 12.0,
            engaged_speed_factor: 0.3,
        }
    }
}

#[derive(Component)]
pub struct NoCollision;

pub fn unit_weight(rules: &ClashBalance, kind: UnitKind, spec: Option<EnemySpec>) -> f32 {
    if spec.is_some_and(|spec| spec.boss) {
        return rules.boss_weight;
    }
    let base = match kind {
        UnitKind::Warrior => rules.warrior_weight,
        UnitKind::Lancer => rules.lancer_weight,
        UnitKind::Archer => rules.archer_weight,
        UnitKind::Monk => rules.monk_weight,
    };
    let own = if spec.is_some_and(|spec| spec.elite) {
        base * rules.elite_weight_multiplier
    } else {
        base
    };
    let lightest = rules.archer_weight.min(rules.monk_weight);
    spec.map_or(own, |spec| spec.role.clash_weight(own, lightest))
}

pub fn boosted_weight(
    rules: &ClashBalance,
    kind: UnitKind,
    spec: Option<EnemySpec>,
    boost: Option<&UpgradeBoost>,
) -> f32 {
    unit_weight(rules, kind, spec) + boost.map_or(0.0, |boost| boost.weight)
}

pub fn recede_speed(own: f32, other: f32, rules: &ClashBalance) -> f32 {
    ((other - own) * rules.recede_speed_per_weight).clamp(0.0, rules.max_recede_speed)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    pub team: Team,
    pub pos: Vec2,
    pub weight: f32,
    pub moving: bool,
}

pub fn contacts(bodies: &[Body], pairs: &[(usize, usize)], reach: f32) -> Vec<(usize, usize)> {
    pairs
        .iter()
        .copied()
        .filter(|&(a, b)| {
            bodies[a].team != bodies[b].team
                && bodies[a].pos.distance_squared(bodies[b].pos) <= reach * reach
        })
        .collect()
}

pub fn neighbors_of(count: usize, pairs: &[(usize, usize)]) -> Vec<Vec<usize>> {
    let mut neighbors = vec![Vec::new(); count];
    for &(a, b) in pairs {
        neighbors[a].push(b);
        neighbors[b].push(a);
    }
    neighbors
}

fn away_from_foes(bodies: &[Body], contacts: &[(usize, usize)]) -> Vec<Vec2> {
    let mut away = vec![Vec2::ZERO; bodies.len()];
    for &(a, b) in contacts {
        let offset = bodies[a].pos - bodies[b].pos;
        away[a] += offset;
        away[b] -= offset;
    }
    away.into_iter().map(|v| v.normalize_or_zero()).collect()
}

pub fn pushing_weights(
    bodies: &[Body],
    contacts: &[(usize, usize)],
    neighbors: &[Vec<usize>],
    reach: f32,
) -> Vec<f32> {
    let away = away_from_foes(bodies, contacts);
    let in_contact = |i: usize| away[i] != Vec2::ZERO;
    let mut weights: Vec<f32> = bodies.iter().map(|b| b.weight).collect();
    for (i, body) in bodies.iter().enumerate() {
        if in_contact(i) {
            continue;
        }
        let backed = neighbors[i]
            .iter()
            .map(|&j| (j, &bodies[j]))
            .filter(|(j, front)| {
                in_contact(*j)
                    && front.team == body.team
                    && (body.pos - front.pos).dot(away[*j]) > 0.0
            })
            .map(|(j, front)| (j, front.pos.distance_squared(body.pos)))
            .filter(|(_, d2)| *d2 <= reach * reach)
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((front, _)) = backed {
            weights[front] += body.weight;
        }
    }
    weights
}

pub fn clash_velocities(
    bodies: &[Body],
    contacts: &[(usize, usize)],
    weights: &[f32],
    rules: &ClashBalance,
) -> Vec<Vec2> {
    let mut velocity = vec![Vec2::ZERO; bodies.len()];
    for &(a, b) in contacts {
        let (light, heavy) = if weights[a] < weights[b] {
            (a, b)
        } else {
            (b, a)
        };
        let speed = recede_speed(weights[light], weights[heavy], rules);
        if speed <= 0.0 {
            continue;
        }
        let shove = (bodies[light].pos - bodies[heavy].pos).normalize_or_zero() * speed;
        velocity[light] += shove;
        velocity[heavy] += shove;
    }
    velocity
        .into_iter()
        .map(|v| v.clamp_length_max(rules.max_recede_speed))
        .collect()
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

fn standing(body: &Body, in_contact: bool) -> u8 {
    match (in_contact, body.moving) {
        (true, _) => 2,
        (false, false) => 1,
        (false, true) => 0,
    }
}

pub fn ally_shares(a: u8, b: u8) -> (f32, f32) {
    match a.cmp(&b) {
        std::cmp::Ordering::Greater => (0.0, 2.0),
        std::cmp::Ordering::Less => (2.0, 0.0),
        std::cmp::Ordering::Equal => (1.0, 1.0),
    }
}

pub fn spacing(
    bodies: &[Body],
    contacts: &[(usize, usize)],
    pairs: &[(usize, usize)],
    min_distance: f32,
    ally_softness: f32,
) -> Vec<Vec2> {
    let mut in_contact = vec![false; bodies.len()];
    for &(a, b) in contacts {
        in_contact[a] = true;
        in_contact[b] = true;
    }
    let mut pushes = vec![Vec2::ZERO; bodies.len()];
    for &(i, j) in pairs {
        let (a, b) = (&bodies[i], &bodies[j]);
        let push = separation_push(a.pos, b.pos, min_distance);
        if push == Vec2::ZERO {
            continue;
        }
        if a.team != b.team {
            let (share_a, share_b) = ally_shares(u8::from(!a.moving), u8::from(!b.moving));
            pushes[i] += push * share_a;
            pushes[j] -= push * share_b;
            continue;
        }
        let (share_a, share_b) =
            ally_shares(standing(a, in_contact[i]), standing(b, in_contact[j]));
        pushes[i] += push * share_a * ally_softness;
        pushes[j] -= push * share_b * ally_softness;
    }
    pushes
}

pub struct BodyMoves {
    pub shifts: Vec<Vec2>,
    pub engaged: Vec<bool>,
}

pub fn pair_reach(rules: &ClashBalance, min_distance: f32) -> f32 {
    rules
        .contact_reach
        .max(rules.support_reach)
        .max(min_distance)
}

pub fn body_moves(
    bodies: &[Body],
    pairs: &[(usize, usize)],
    rules: &ClashBalance,
    min_distance: f32,
    dt: f32,
) -> BodyMoves {
    let touching = contacts(bodies, pairs, rules.contact_reach);
    let neighbors = neighbors_of(bodies.len(), pairs);
    let weights = pushing_weights(bodies, &touching, &neighbors, rules.support_reach);
    let velocities = clash_velocities(bodies, &touching, &weights, rules);
    let softness = (rules.ally_spacing_rate * dt).min(1.0);
    let pushes = spacing(bodies, &touching, pairs, min_distance, softness);
    let mut engaged = vec![false; bodies.len()];
    for &(a, b) in &touching {
        engaged[a] = true;
        engaged[b] = true;
    }
    let shifts = velocities
        .into_iter()
        .zip(pushes)
        .map(|(velocity, push)| velocity * dt + push)
        .collect();
    BodyMoves { shifts, engaged }
}

#[derive(Resource, Default)]
pub struct Engaged(pub HashSet<Entity>);

pub fn stride_factor(engaged: &Engaged, entity: Entity, rules: &ClashBalance) -> f32 {
    if engaged.0.contains(&entity) {
        rules.engaged_speed_factor
    } else {
        1.0
    }
}

type BodyQuery<'a> = (
    Entity,
    &'a mut Transform,
    &'a Team,
    &'a UnitKind,
    Option<&'a WaveEnemy>,
    Option<&'a UpgradeBoost>,
    Option<&'a ClashWeightFactor>,
    Has<Path>,
);

pub fn close_pairs(
    spatial: &SpatialGrid,
    found: &[(Entity, Body)],
    reach: f32,
) -> Vec<(usize, usize)> {
    let mut pairs: Vec<(usize, usize)> = found
        .iter()
        .enumerate()
        .flat_map(|(i, (_, body))| {
            spatial
                .candidates(body.pos, reach)
                .into_iter()
                .filter_map(|n| found.binary_search_by_key(&n.entity, |(e, _)| *e).ok())
                .filter(move |&j| j > i)
                .map(move |j| (i, j))
        })
        .collect();
    pairs.sort_unstable();
    pairs.dedup();
    pairs
}

pub fn resolve_bodies(
    time: Res<Time>,
    grid: Res<Grid>,
    spatial: Res<SpatialGrid>,
    balance: Res<Balance>,
    mut engaged: ResMut<Engaged>,
    mut query: Query<BodyQuery, (With<Unit>, Without<NoCollision>)>,
) {
    let mut found: Vec<(Entity, Body)> = query
        .iter()
        .map(
            |(entity, transform, team, kind, wave, boost, factor, moving)| {
                let base = boosted_weight(&balance.clash, *kind, wave.map(|w| w.spec), boost);
                let body = Body {
                    team: *team,
                    pos: transform.translation.truncate(),
                    weight: base * factor.map_or(1.0, |f| f.0),
                    moving,
                };
                (entity, body)
            },
        )
        .collect();
    found.sort_by_key(|(entity, _)| *entity);
    let bodies: Vec<Body> = found.iter().map(|(_, body)| *body).collect();
    let min_distance = balance.unit_radius * 2.0;
    let pairs = close_pairs(&spatial, &found, pair_reach(&balance.clash, min_distance));
    let BodyMoves {
        shifts,
        engaged: touching,
    } = body_moves(
        &bodies,
        &pairs,
        &balance.clash,
        min_distance,
        time.delta_secs(),
    );
    engaged.0 = found
        .iter()
        .zip(touching)
        .filter(|(_, touching)| *touching)
        .map(|((entity, _), _)| *entity)
        .collect();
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

    const RULES: ClashBalance = ClashBalance {
        warrior_weight: 3.0,
        lancer_weight: 2.0,
        archer_weight: 1.0,
        monk_weight: 1.0,
        elite_weight_multiplier: 2.0,
        boss_weight: 20.0,
        contact_reach: 80.0,
        support_reach: 96.0,
        recede_speed_per_weight: 6.0,
        max_recede_speed: 20.0,
        ally_spacing_rate: 12.0,
        engaged_speed_factor: 0.3,
    };

    fn every_pair(count: usize) -> Vec<(usize, usize)> {
        (0..count)
            .flat_map(|i| (i + 1..count).map(move |j| (i, j)))
            .collect()
    }

    fn body(team: Team, x: f32, y: f32, weight: f32) -> Body {
        Body {
            team,
            pos: Vec2::new(x, y),
            weight,
            moving: false,
        }
    }

    #[test]
    fn a_refined_squad_pushes_with_extra_weight() {
        let shields = UpgradeBoost {
            weight: 2.0,
            ..default()
        };
        assert_eq!(
            boosted_weight(&RULES, UnitKind::Warrior, None, Some(&shields)),
            5.0
        );
        assert_eq!(boosted_weight(&RULES, UnitKind::Warrior, None, None), 3.0);
    }

    #[test]
    fn weight_comes_from_kind_with_elites_doubled_and_boss_apart() {
        assert_eq!(unit_weight(&RULES, UnitKind::Warrior, None), 3.0);
        assert_eq!(unit_weight(&RULES, UnitKind::Lancer, None), 2.0);
        assert_eq!(unit_weight(&RULES, UnitKind::Archer, None), 1.0);
        assert_eq!(unit_weight(&RULES, UnitKind::Monk, None), 1.0);
        let elite = Some(EnemySpec::elite(UnitKind::Lancer));
        assert_eq!(unit_weight(&RULES, UnitKind::Lancer, elite), 4.0);
        let boss = Some(EnemySpec::boss(UnitKind::Lancer));
        assert_eq!(unit_weight(&RULES, UnitKind::Lancer, boss), 20.0);
        let runner = Some(EnemySpec {
            role: Role::Runner,
            ..EnemySpec::elite(UnitKind::Warrior)
        });
        assert_eq!(unit_weight(&RULES, UnitKind::Warrior, runner), 1.0);
    }

    #[test]
    fn recede_speed_grows_with_the_gap_up_to_a_cap_and_stops_on_a_tie() {
        assert_eq!(recede_speed(3.0, 3.0, &RULES), 0.0);
        assert_eq!(recede_speed(5.0, 3.0, &RULES), 0.0);
        assert_eq!(recede_speed(3.0, 4.0, &RULES), 6.0);
        assert_eq!(recede_speed(3.0, 5.0, &RULES), 12.0);
        assert_eq!(recede_speed(3.0, 30.0, &RULES), 20.0);
    }

    #[test]
    fn only_opposite_sides_in_reach_are_in_contact() {
        let bodies = [
            body(Team::Player, 0.0, 0.0, 3.0),
            body(Team::Player, 40.0, 0.0, 3.0),
            body(Team::Enemy, 64.0, 0.0, 3.0),
            body(Team::Enemy, 300.0, 0.0, 3.0),
        ];
        assert_eq!(
            contacts(&bodies, &every_pair(bodies.len()), 80.0),
            vec![(0, 2), (1, 2)]
        );
    }

    #[test]
    fn the_ally_right_behind_adds_its_weight_to_the_front() {
        let bodies = [
            body(Team::Player, 0.0, 0.0, 3.0),
            body(Team::Player, -40.0, 0.0, 2.0),
            body(Team::Player, -60.0, 50.0, 1.0),
            body(Team::Player, 40.0, 60.0, 3.0),
            body(Team::Enemy, 64.0, 0.0, 3.0),
        ];
        let pairs = every_pair(bodies.len());
        let touching = contacts(&bodies, &pairs, 80.0);
        let neighbors = neighbors_of(bodies.len(), &pairs);
        let weights = pushing_weights(&bodies, &touching, &neighbors, 96.0);
        assert_eq!(weights[0], 3.0 + 2.0 + 1.0);
        assert_eq!(weights[4], 3.0);
    }

    #[test]
    fn heavier_side_moves_both_fronts_toward_the_lighter_one() {
        let bodies = [
            body(Team::Player, 0.0, 0.0, 3.0),
            body(Team::Enemy, 64.0, 0.0, 2.0),
        ];
        let touching = contacts(&bodies, &every_pair(bodies.len()), 80.0);
        let weights = [3.0, 2.0];
        let velocity = clash_velocities(&bodies, &touching, &weights, &RULES);
        assert_eq!(velocity[0], Vec2::new(6.0, 0.0));
        assert_eq!(velocity[1], Vec2::new(6.0, 0.0));
        let tied = clash_velocities(&bodies, &touching, &[3.0, 3.0], &RULES);
        assert_eq!(tied, vec![Vec2::ZERO, Vec2::ZERO]);
    }

    #[test]
    fn ally_overlap_never_moves_the_one_in_contact() {
        let mut rear = body(Team::Player, -20.0, 0.0, 3.0);
        rear.moving = true;
        let bodies = [
            body(Team::Player, 0.0, 0.0, 3.0),
            rear,
            body(Team::Enemy, 64.0, 0.0, 3.0),
        ];
        let pairs = every_pair(bodies.len());
        let touching = contacts(&bodies, &pairs, 80.0);
        let pushes = spacing(&bodies, &touching, &pairs, 36.0, 0.5);
        assert_eq!(pushes[0], Vec2::ZERO);
        assert!(pushes[1].x < 0.0);
        assert!(pushes[1].x > -16.0);
    }

    #[test]
    fn close_pairs_from_the_grid_are_every_pair_within_reach() {
        let mut found: Vec<(Entity, Body)> = (0..60u32)
            .map(|n| {
                let team = if n % 2 == 0 {
                    Team::Player
                } else {
                    Team::Enemy
                };
                let (x, y) = ((n * 37 % 500) as f32, (n * 53 % 300) as f32);
                (Entity::from_raw_u32(n + 1).unwrap(), body(team, x, y, 1.0))
            })
            .collect();
        found.sort_by_key(|(entity, _)| *entity);
        let mut spatial = SpatialGrid::default();
        spatial.rebuild(found.iter().map(|(entity, b)| Neighbor {
            entity: *entity,
            pos: b.pos,
            team: b.team,
        }));
        let within = |&(i, j): &(usize, usize)| found[i].1.pos.distance(found[j].1.pos) <= 96.0;
        let near: Vec<(usize, usize)> = close_pairs(&spatial, &found, 96.0)
            .into_iter()
            .filter(within)
            .collect();
        let expected: Vec<(usize, usize)> =
            every_pair(found.len()).into_iter().filter(within).collect();
        assert!(!expected.is_empty());
        assert_eq!(near, expected);
    }

    #[test]
    fn overlapping_allies_of_the_same_standing_share_the_correction() {
        assert_eq!(ally_shares(1, 1), (1.0, 1.0));
        assert_eq!(ally_shares(2, 0), (0.0, 2.0));
        assert_eq!(ally_shares(0, 1), (2.0, 0.0));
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

    const ROWS: [i32; 3] = [8, 10, 12];

    #[test]
    fn heavier_side_makes_the_enemy_front_recede() {
        let mut sim = sturdy_sim();
        column(&mut sim, Team::Player, UnitKind::Warrior, 22, &ROWS);
        column(&mut sim, Team::Player, UnitKind::Lancer, 21, &ROWS[..2]);
        let lancers = column(&mut sim, Team::Enemy, UnitKind::Lancer, 25, &ROWS);
        sim.run_secs(3.0);
        let before = mean_x(&sim, &lancers);
        sim.run_secs(5.0);
        let pushed = mean_x(&sim, &lancers) - before;
        assert!(pushed > 0.4 * TILE, "lanceiros recuaram só {pushed}");
    }

    #[test]
    fn tied_lines_hold_still_and_let_damage_decide() {
        let mut sim = sturdy_sim();
        let allies = column(&mut sim, Team::Player, UnitKind::Warrior, 22, &ROWS);
        let enemies = column(&mut sim, Team::Enemy, UnitKind::Warrior, 25, &ROWS);
        sim.run_secs(3.0);
        let before = (mean_x(&sim, &allies), mean_x(&sim, &enemies));
        sim.run_secs(5.0);
        let after = (mean_x(&sim, &allies), mean_x(&sim, &enemies));
        assert!((after.0 - before.0).abs() < 8.0, "{before:?} -> {after:?}");
        assert!((after.1 - before.1).abs() < 8.0, "{before:?} -> {after:?}");
    }

    #[test]
    fn rear_rank_keeps_pressing_behind_its_front() {
        let mut sim = sturdy_sim();
        column(&mut sim, Team::Player, UnitKind::Warrior, 22, &ROWS);
        let rear = column(&mut sim, Team::Player, UnitKind::Warrior, 21, &ROWS);
        let enemies = column(&mut sim, Team::Enemy, UnitKind::Warrior, 25, &ROWS);
        sim.run_secs(3.0);
        let before = (mean_x(&sim, &rear), mean_x(&sim, &enemies));
        sim.run_secs(5.0);
        let rear_advance = mean_x(&sim, &rear) - before.0;
        let enemy_retreat = mean_x(&sim, &enemies) - before.1;
        assert!(enemy_retreat > TILE, "inimigos recuaram só {enemy_retreat}");
        assert!(
            rear_advance > TILE,
            "a fila de trás andou só {rear_advance}"
        );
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

    #[test]
    fn boss_drives_the_allied_front_back() {
        let mut sim = sturdy_sim();
        let allies = column(&mut sim, Team::Player, UnitKind::Warrior, 22, &[9, 10, 11]);
        let boss = sim.spawn_enemy(UnitKind::Lancer, IVec2::new(25, 10));
        sim.world_mut().entity_mut(boss).insert(WaveEnemy {
            spec: EnemySpec::boss(UnitKind::Lancer),
            round: 15,
        });
        let facing_the_boss = allies[1];
        sim.run_secs(3.0);
        let before = sim.pos(facing_the_boss).x;
        sim.run_secs(5.0);
        let pushed = before - sim.pos(facing_the_boss).x;
        assert!(pushed > 0.75 * TILE, "o chefe empurrou só {pushed}");
    }
}
