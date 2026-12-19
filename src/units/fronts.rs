use bevy::prelude::*;

use crate::units::enemy_line::clusters;
use crate::units::interception::{Reach, Zone};

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct RearPost {
    pub front_x: Option<f32>,
    pub band: Option<(f32, f32)>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Foe {
    pub pos: Vec2,
    pub weight: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Recruit {
    pub pos: Vec2,
    pub locked_to: Option<usize>,
}

pub fn distinct_threats(zone: Zone, foes: &[Foe], radius: f32) -> Vec<Vec<usize>> {
    let positions: Vec<Vec2> = foes.iter().map(|f| f.pos).collect();
    let labels = clusters(&positions, radius);
    let count = labels.iter().max().map_or(0, |max| max + 1);
    let mut groups: Vec<Vec<usize>> = vec![Vec::new(); count];
    for (index, label) in labels.into_iter().enumerate() {
        groups[label].push(index);
    }
    let breached = |group: &Vec<usize>| {
        group
            .iter()
            .any(|i| zone.reach_of(foes[*i].pos.x) == Reach::Breached)
    };
    let span = |group: &Vec<usize>| band_of(group.iter().map(|i| foes[*i].pos.y));
    let same_lane = |a: &Vec<usize>, b: &Vec<usize>| match (span(a), span(b)) {
        (Some(a), Some(b)) => a.0 - radius <= b.1 && b.0 - radius <= a.1,
        _ => false,
    };
    merge_lanes(groups, |a, b| breached(a) == breached(b) && same_lane(a, b))
}

fn merge_lanes(
    mut lanes: Vec<Vec<usize>>,
    joins: impl Fn(&Vec<usize>, &Vec<usize>) -> bool,
) -> Vec<Vec<usize>> {
    while let Some((a, b)) = (0..lanes.len())
        .flat_map(|a| (a + 1..lanes.len()).map(move |b| (a, b)))
        .find(|(a, b)| joins(&lanes[*a], &lanes[*b]))
    {
        let merged = lanes.remove(b);
        lanes[a].extend(merged);
    }
    for lane in &mut lanes {
        lane.sort_unstable();
    }
    lanes
}

pub fn threat_weight(foes: &[Foe], group: &[usize]) -> f32 {
    group.iter().map(|i| foes[*i].weight).sum()
}

fn heaviest_first(weights: &[f32]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..weights.len()).collect();
    order.sort_by(|a, b| weights[*b].total_cmp(&weights[*a]).then(a.cmp(b)));
    order
}

pub fn share_by_weight(weights: &[f32], units: usize) -> Vec<usize> {
    let threats = weights.len();
    let mut shares = vec![0; threats];
    if threats == 0 || units == 0 {
        return shares;
    }
    let order = heaviest_first(weights);
    if units < threats {
        for index in order.into_iter().take(units) {
            shares[index] = 1;
        }
        return shares;
    }
    let total: f32 = weights.iter().map(|w| w.max(0.0)).sum();
    let ideal: Vec<f32> = weights
        .iter()
        .map(|w| {
            if total > 0.0 {
                units as f32 * w.max(0.0) / total
            } else {
                units as f32 / threats as f32
            }
        })
        .collect();
    for (share, ideal) in shares.iter_mut().zip(&ideal) {
        *share = ideal.floor() as usize;
    }
    let mut by_remainder: Vec<usize> = (0..threats).collect();
    by_remainder.sort_by(|a, b| {
        let fraction = |i: usize| ideal[i] - ideal[i].floor();
        fraction(*b)
            .total_cmp(&fraction(*a))
            .then(weights[*b].total_cmp(&weights[*a]))
            .then(a.cmp(b))
    });
    let assigned: usize = shares.iter().sum();
    for index in by_remainder.into_iter().cycle().take(units - assigned) {
        shares[index] += 1;
    }
    for empty in 0..threats {
        if shares[empty] == 0 {
            let richest = (0..threats).max_by_key(|i| (shares[*i], weights.len() - i));
            if let Some(richest) = richest.filter(|r| shares[*r] > 1) {
                shares[richest] -= 1;
                shares[empty] = 1;
            }
        }
    }
    shares
}

pub fn assign_to_threats(recruits: &[Recruit], centers: &[Vec2], shares: &[usize]) -> Vec<usize> {
    let mut room: Vec<usize> = shares.to_vec();
    let mut chosen: Vec<Option<usize>> = recruits
        .iter()
        .map(|r| r.locked_to.filter(|group| *group < centers.len()))
        .collect();
    for group in chosen.iter().flatten() {
        room[*group] = room[*group].saturating_sub(1);
    }
    loop {
        let best = recruits
            .iter()
            .enumerate()
            .filter(|(i, _)| chosen[*i].is_none())
            .flat_map(|(i, r)| {
                (0..centers.len())
                    .filter(|g| room[*g] > 0)
                    .map(move |g| (i, g, r.pos.distance_squared(centers[g])))
            })
            .min_by(|a, b| a.2.total_cmp(&b.2));
        let Some((recruit, group, _)) = best else {
            break;
        };
        chosen[recruit] = Some(group);
        room[group] -= 1;
    }
    recruits
        .iter()
        .zip(chosen)
        .map(|(recruit, group)| group.unwrap_or_else(|| nearest(recruit.pos, centers)))
        .collect()
}

fn nearest(pos: Vec2, centers: &[Vec2]) -> usize {
    (0..centers.len())
        .min_by(|a, b| {
            pos.distance_squared(centers[*a])
                .total_cmp(&pos.distance_squared(centers[*b]))
        })
        .unwrap_or(0)
}

pub fn band_of(heights: impl IntoIterator<Item = f32>) -> Option<(f32, f32)> {
    heights.into_iter().fold(None, |band, y| match band {
        None => Some((y, y)),
        Some((low, high)) => Some((low.min(y), high.max(y))),
    })
}

pub fn within_band(y: f32, band: Option<(f32, f32)>, margin: f32) -> bool {
    band.is_none_or(|(low, high)| y >= low - margin && y <= high + margin)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_front_is_shared_in_proportion_to_the_weight_of_each_assault() {
        assert_eq!(share_by_weight(&[12.0, 6.0], 6), vec![4, 2]);
        assert_eq!(share_by_weight(&[3.0, 3.0, 3.0], 9), vec![3, 3, 3]);
        assert_eq!(share_by_weight(&[30.0, 10.0], 8), vec![6, 2]);
        assert_eq!(share_by_weight(&[], 5), Vec::<usize>::new());
        assert_eq!(share_by_weight(&[4.0, 2.0], 0), vec![0, 0]);
    }

    #[test]
    fn rounding_gives_the_leftover_units_to_the_largest_remainders() {
        assert_eq!(share_by_weight(&[10.0, 10.0, 5.0], 6), vec![3, 2, 1]);
        assert_eq!(share_by_weight(&[2.0, 1.0], 5), vec![3, 2]);
        assert_eq!(share_by_weight(&[1.0, 1.0], 5), vec![3, 2]);
        for units in 0..20 {
            let shares = share_by_weight(&[7.0, 3.0, 1.0], units);
            assert_eq!(shares.iter().sum::<usize>(), units);
        }
    }

    #[test]
    fn every_assault_gets_a_unit_when_there_are_enough_troops() {
        assert_eq!(share_by_weight(&[40.0, 1.0], 4), vec![3, 1]);
        assert_eq!(share_by_weight(&[40.0, 1.0, 1.0], 3), vec![1, 1, 1]);
        assert_eq!(share_by_weight(&[1.0, 40.0, 3.0], 2), vec![0, 1, 1]);
        assert_eq!(share_by_weight(&[0.0, 0.0], 2), vec![1, 1]);
    }

    fn foe(x: f32, y: f32, weight: f32) -> Foe {
        Foe {
            pos: Vec2::new(x, y),
            weight,
        }
    }

    const ZONE: Zone = Zone {
        rally_x: 0.0,
        limit_x: 400.0,
    };

    #[test]
    fn assaults_on_different_lanes_are_distinct_threats() {
        let foes = [
            foe(100.0, 0.0, 3.0),
            foe(140.0, 30.0, 3.0),
            foe(300.0, 600.0, 2.0),
            foe(900.0, -600.0, 3.0),
        ];
        let threats = distinct_threats(ZONE, &foes, 100.0);
        assert_eq!(threats, vec![vec![0, 1], vec![2], vec![3]]);
        assert_eq!(threat_weight(&foes, &threats[0]), 6.0);
    }

    #[test]
    fn assaults_one_behind_the_other_on_the_same_lane_are_one_threat() {
        let foes = [
            foe(100.0, 0.0, 3.0),
            foe(900.0, 60.0, 3.0),
            foe(600.0, 150.0, 3.0),
            foe(1300.0, 700.0, 3.0),
        ];
        let threats = distinct_threats(ZONE, &foes, 100.0);
        assert_eq!(threats, vec![vec![0, 1, 2], vec![3]]);
    }

    #[test]
    fn an_invader_past_the_rally_line_is_its_own_threat() {
        let foes = [
            foe(200.0, 0.0, 3.0),
            foe(-500.0, 50.0, 1.0),
            foe(-650.0, 30.0, 1.0),
        ];
        let threats = distinct_threats(ZONE, &foes, 100.0);
        assert_eq!(threats, vec![vec![0], vec![1, 2]]);
    }

    fn recruit(y: f32, locked_to: Option<usize>) -> Recruit {
        Recruit {
            pos: Vec2::new(0.0, y),
            locked_to,
        }
    }

    #[test]
    fn each_troop_joins_the_nearest_assault_that_still_needs_it() {
        let centers = [Vec2::new(300.0, 400.0), Vec2::new(300.0, -400.0)];
        let recruits = [
            recruit(-60.0, None),
            recruit(0.0, None),
            recruit(60.0, None),
            recruit(120.0, None),
        ];
        assert_eq!(
            assign_to_threats(&recruits, &centers, &[3, 1]),
            vec![1, 0, 0, 0]
        );
        assert_eq!(
            assign_to_threats(&recruits, &centers, &[1, 3]),
            vec![1, 1, 1, 0]
        );
    }

    #[test]
    fn troops_in_contact_stay_with_the_assault_they_are_fighting() {
        let centers = [Vec2::new(300.0, 400.0), Vec2::new(300.0, -400.0)];
        let recruits = [
            recruit(300.0, Some(1)),
            recruit(350.0, Some(1)),
            recruit(0.0, None),
        ];
        assert_eq!(
            assign_to_threats(&recruits, &centers, &[2, 1]),
            vec![1, 1, 0]
        );
    }

    #[test]
    fn the_band_spans_the_heights_given() {
        assert_eq!(band_of([]), None);
        let band = band_of([30.0, -10.0, 5.0]);
        assert_eq!(band, Some((-10.0, 30.0)));
        assert!(within_band(-15.0, band, 10.0));
        assert!(!within_band(45.0, band, 10.0));
        assert!(within_band(900.0, None, 0.0));
    }

    use crate::core::balance::Balance;
    use crate::core::sim::Sim;
    use crate::units::UnitKind;
    use crate::units::ai::rally_x;
    use crate::units::clash::unit_weight;
    use crate::units::combat::in_range;
    use crate::world::map::TILE;

    fn sturdy() -> Sim {
        Sim::with_balance(|b| {
            b.warrior_combat.max_health = 1e6;
            b.lancer_combat.max_health = 1e6;
            b.archer_combat.max_health = 1e6;
            b.monk_combat.max_health = 1e6;
        })
    }

    struct Field {
        sim: Sim,
        front: Vec<Entity>,
        rear: Vec<Entity>,
        heavy: Vec<Entity>,
        light: Vec<Entity>,
    }

    fn spawn(sim: &mut Sim, kind: UnitKind, x: i32, y: i32, enemy: bool) -> Entity {
        let tile = IVec2::new(x, y);
        if enemy {
            sim.spawn_enemy(kind, tile)
        } else {
            sim.spawn_player(kind, tile)
        }
    }

    fn two_assaults() -> Field {
        let mut sim = sturdy();
        sim.spawn_castle();
        let front: Vec<Entity> = (7..13)
            .map(|y| spawn(&mut sim, UnitKind::Warrior, 22, y, false))
            .collect();
        let rear = vec![
            spawn(&mut sim, UnitKind::Archer, 19, 6, false),
            spawn(&mut sim, UnitKind::Archer, 19, 7, false),
            spawn(&mut sim, UnitKind::Monk, 18, 6, false),
        ];
        sim.run_secs(5.0);
        let mut heavy: Vec<Entity> = (15..19)
            .map(|y| spawn(&mut sim, UnitKind::Warrior, 27, y, true))
            .collect();
        heavy.extend((15..17).map(|y| spawn(&mut sim, UnitKind::Lancer, 28, y, true)));
        let light = vec![
            spawn(&mut sim, UnitKind::Warrior, 27, 2, true),
            spawn(&mut sim, UnitKind::Warrior, 27, 3, true),
        ];
        Field {
            sim,
            front,
            rear,
            heavy,
            light,
        }
    }

    fn center(sim: &Sim, units: &[Entity]) -> Vec2 {
        units.iter().map(|u| sim.pos(*u)).sum::<Vec2>() / units.len() as f32
    }

    fn facing(sim: &Sim, front: &[Entity], assault: &[Entity], other: &[Entity]) -> Vec<Entity> {
        let (mine, theirs) = (center(sim, assault), center(sim, other));
        front
            .iter()
            .copied()
            .filter(|u| (sim.pos(*u).y - mine.y).abs() < (sim.pos(*u).y - theirs.y).abs())
            .collect()
    }

    fn weight(sim: &Sim, units: &[Entity]) -> f32 {
        let rules = sim.resource::<Balance>().clash;
        units
            .iter()
            .map(|_| unit_weight(&rules, UnitKind::Warrior, None))
            .sum()
    }

    fn touching(sim: &Sim, units: &[Entity], foes: &[Entity]) -> bool {
        let reach = sim.resource::<Balance>().clash.contact_reach;
        units.iter().any(|u| {
            foes.iter()
                .any(|f| in_range(sim.pos(*u), sim.pos(*f), reach))
        })
    }

    fn both_met(field: &mut Field) -> bool {
        let Field {
            sim,
            front,
            heavy,
            light,
            ..
        } = field;
        sim.run_until(25.0, |sim| {
            touching(sim, front, heavy) && touching(sim, front, light)
        })
    }

    #[test]
    fn two_assaults_split_the_front_with_more_weight_before_the_heavier() {
        let mut field = two_assaults();
        assert!(both_met(&mut field));
        let Field {
            sim,
            front,
            heavy,
            light,
            ..
        } = &field;
        let before_heavy = facing(sim, front, heavy, light);
        let before_light = facing(sim, front, light, heavy);
        assert!(!before_light.is_empty());
        assert!(weight(sim, &before_heavy) > weight(sim, &before_light));
        assert!(
            (center(sim, &before_heavy).y - center(sim, &before_light).y).abs() > 4.0 * TILE,
            "grupos em {} e {}",
            center(sim, &before_heavy) / TILE,
            center(sim, &before_light) / TILE
        );
    }

    #[test]
    fn the_rear_stays_with_the_larger_group() {
        let mut field = two_assaults();
        assert!(both_met(&mut field));
        field.sim.run_secs(8.0);
        let Field {
            sim,
            rear,
            heavy,
            light,
            ..
        } = &field;
        let (big, small) = (center(sim, heavy), center(sim, light));
        for unit in rear {
            let y = sim.pos(*unit).y;
            assert!(
                (y - big.y).abs() < (y - small.y).abs(),
                "{:?} em {} entre {} e {}",
                sim.get::<UnitKind>(*unit),
                y / TILE,
                big.y / TILE,
                small.y / TILE
            );
            assert!(sim.pos(*unit).x < rally_x() + 6.0 * TILE);
        }
    }

    fn one_line(sim: &Sim, units: &[Entity]) -> bool {
        let rules = sim.resource::<Balance>().formation;
        let mut ys: Vec<f32> = units.iter().map(|u| sim.pos(*u).y).collect();
        ys.sort_by(f32::total_cmp);
        let xs: Vec<f32> = units.iter().map(|u| sim.pos(*u).x).collect();
        let (low, high) = xs
            .iter()
            .fold((f32::INFINITY, f32::NEG_INFINITY), |(l, h), x| {
                (l.min(*x), h.max(*x))
            });
        high - low < 2.5 * TILE
            && ys
                .windows(2)
                .all(|pair| pair[1] - pair[0] < rules.file_spacing + 0.5 * TILE)
    }

    #[test]
    fn when_one_assault_ends_the_groups_gather_into_a_single_line() {
        let mut field = two_assaults();
        assert!(both_met(&mut field));
        field.sim.run_secs(2.0);
        assert!(!one_line(&field.sim, &field.front));
        for enemy in field.light.clone() {
            field.sim.world_mut().despawn(enemy);
        }
        let Field { sim, front, .. } = &mut field;
        let gathered = sim.run_until(15.0, |sim| one_line(sim, front));
        let at: Vec<Vec2> = front.iter().map(|u| sim.pos(*u) / TILE).collect();
        assert!(gathered, "frente em {at:?}");
    }

    #[test]
    fn an_invader_near_the_castle_draws_back_only_its_share_of_the_front() {
        let mut sim = Sim::with_balance(|b| b.warrior_combat.max_health = 1e6);
        sim.spawn_castle();
        let front: Vec<Entity> = (7..13)
            .map(|y| spawn(&mut sim, UnitKind::Warrior, 22, y, false))
            .collect();
        sim.run_secs(5.0);
        for y in 8..12 {
            spawn(&mut sim, UnitKind::Warrior, 27, y, true);
        }
        let raider = spawn(&mut sim, UnitKind::Monk, 22, 18, true);
        assert!(sim.pos(raider).x < rally_x());
        let mut most_drawn_back = 0;
        let caught = sim.run_until(30.0, |sim| {
            let back = front
                .iter()
                .filter(|u| sim.pos(**u).x < rally_x() - 2.0 * TILE)
                .count();
            most_drawn_back = most_drawn_back.max(back);
            !sim.is_alive(raider)
        });
        assert!(caught);
        assert_eq!(most_drawn_back, 1);
    }
}
