use bevy::prelude::*;

use crate::units::UnitKind;
use crate::units::interception::Zone;
use crate::units::side::Side;
use crate::world::map::TILE;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FormationBalance {
    pub file_spacing: f32,
    pub rank_gap: f32,
    pub meet_gap: f32,
    pub max_files: usize,
    pub min_files: usize,
    pub threat_group_radius: f32,
    pub slot_slack: f32,
    pub step_in_reach: f32,
    pub dress_tolerance: f32,
    pub interception_width: f32,
    pub sight: f32,
    pub lane_gap: f32,
}

impl Default for FormationBalance {
    fn default() -> Self {
        Self {
            file_spacing: 0.9 * TILE,
            rank_gap: 0.65 * TILE,
            meet_gap: 0.8 * TILE,
            max_files: 6,
            min_files: 3,
            threat_group_radius: 4.0 * TILE,
            slot_slack: 8.0,
            step_in_reach: 2.0 * TILE,
            dress_tolerance: 0.5 * TILE,
            interception_width: 6.0 * TILE,
            sight: 7.0 * TILE,
            lane_gap: 2.0 * TILE,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rank {
    Front,
    Back,
    Reserve,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slot {
    pub rank: Rank,
    pub pos: Vec2,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Member {
    pub kind: UnitKind,
    pub pos: Vec2,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LineSpot {
    pub x: f32,
    pub center_y: f32,
    pub max_files: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Threat {
    pub front_x: f32,
    pub center_y: f32,
    pub size: usize,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Formation {
    pub slots: Vec<Option<Slot>>,
}

impl Formation {
    pub fn spares(&self) -> Vec<usize> {
        self.slots
            .iter()
            .enumerate()
            .filter(|(_, slot)| slot.is_none_or(|s| s.rank == Rank::Reserve))
            .map(|(i, _)| i)
            .collect()
    }
}

pub fn threat_around(primary: Vec2, enemies: &[Vec2], radius: f32) -> Threat {
    let mut group: Vec<Vec2> = enemies
        .iter()
        .copied()
        .filter(|pos| pos.distance_squared(primary) <= radius * radius)
        .collect();
    if group.is_empty() {
        group.push(primary);
    }
    let front_x = group.iter().map(|pos| pos.x).fold(f32::INFINITY, f32::min);
    let center_y = group.iter().map(|pos| pos.y).sum::<f32>() / group.len() as f32;
    Threat {
        front_x,
        center_y,
        size: group.len(),
    }
}

pub fn clash_center(engaged: &[Vec2]) -> Option<Vec2> {
    if engaged.is_empty() {
        return None;
    }
    let mut xs: Vec<f32> = engaged.iter().map(|pos| pos.x).collect();
    xs.sort_by(f32::total_cmp);
    let center_y = engaged.iter().map(|pos| pos.y).sum::<f32>() / engaged.len() as f32;
    Some(Vec2::new(xs[xs.len() / 2], center_y))
}

pub fn line_spot(
    rally: Vec2,
    threat: Option<Threat>,
    clash: Option<Vec2>,
    rules: &FormationBalance,
) -> LineSpot {
    let zone = Zone::new(rally.x, rules.interception_width);
    let ahead = threat.map_or(rally, |t| {
        Vec2::new(zone.advance_to(t.front_x, rules.meet_gap), t.center_y)
    });
    LineSpot {
        x: clash.map_or(ahead.x, |c| c.x),
        center_y: ahead.y,
        max_files: threat.map_or(rules.max_files, |t| {
            t.size.clamp(rules.min_files, rules.max_files)
        }),
    }
}

pub fn charge_spot(threat: Threat, clash: Option<Vec2>, rules: &FormationBalance) -> LineSpot {
    LineSpot {
        x: clash.map_or(threat.front_x - rules.meet_gap, |c| c.x),
        center_y: threat.center_y,
        max_files: threat.size.clamp(rules.min_files, rules.max_files),
    }
}

pub fn file_count(warriors: usize, lancers: usize, max_files: usize) -> usize {
    let total = warriors + lancers;
    if total == 0 {
        return 0;
    }
    warriors.max(total.div_ceil(2)).clamp(1, max_files.max(1))
}

pub fn file_heights(files: usize, center_y: f32, spacing: f32, field_y: (f32, f32)) -> Vec<f32> {
    let half_width = spacing * files.saturating_sub(1) as f32 / 2.0;
    let (low, high) = (field_y.0 + half_width, field_y.1 - half_width);
    let center = if low <= high {
        center_y.clamp(low, high)
    } else {
        (field_y.0 + field_y.1) / 2.0
    };
    (0..files)
        .map(|i| center - half_width + spacing * i as f32)
        .collect()
}

pub fn match_in_order(units: &[Vec2], slots: &[Vec2]) -> Vec<(usize, usize)> {
    if units.len() > slots.len() {
        return match_in_order(slots, units)
            .into_iter()
            .map(|(slot, unit)| (unit, slot))
            .collect();
    }
    let by_height = |points: &[Vec2]| {
        let mut order: Vec<usize> = (0..points.len()).collect();
        order.sort_by(|a, b| {
            points[*a]
                .y
                .total_cmp(&points[*b].y)
                .then(points[*a].x.total_cmp(&points[*b].x))
        });
        order
    };
    let unit_order = by_height(units);
    let slot_order = by_height(slots);
    let (m, k) = (units.len(), slots.len());
    let cost = |i: usize, j: usize| units[unit_order[i]].distance(slots[slot_order[j]]);
    let mut best = vec![vec![f32::INFINITY; k + 1]; m + 1];
    best[0].iter_mut().for_each(|c| *c = 0.0);
    for i in 1..=m {
        for j in i..=k {
            let skip = best[i][j - 1];
            let take = best[i - 1][j - 1] + cost(i - 1, j - 1);
            best[i][j] = skip.min(take);
        }
    }
    let mut pairs = Vec::with_capacity(m);
    let (mut i, mut j) = (m, k);
    while i > 0 {
        if j > i && best[i][j] == best[i][j - 1] {
            j -= 1;
            continue;
        }
        pairs.push((unit_order[i - 1], slot_order[j - 1]));
        i -= 1;
        j -= 1;
    }
    pairs.reverse();
    pairs
}

struct Ranks<'a> {
    members: &'a [Member],
    slots: Vec<Option<Slot>>,
}

impl Ranks<'_> {
    fn waiting(&self, kind: UnitKind) -> Vec<usize> {
        (0..self.members.len())
            .filter(|i| self.members[*i].kind == kind && self.slots[*i].is_none())
            .collect()
    }

    fn files_behind(&self, rank: Rank, depths: std::ops::Range<usize>, rank_gap: f32) -> Vec<Slot> {
        let heads: Vec<Vec2> = self
            .members
            .iter()
            .zip(&self.slots)
            .filter(|(_, slot)| slot.is_some_and(|s| s.rank == Rank::Front))
            .map(|(member, _)| member.pos)
            .collect();
        depths
            .flat_map(|depth| {
                heads.iter().map(move |head| Slot {
                    rank,
                    pos: *head - Vec2::X * rank_gap * depth as f32,
                })
            })
            .collect()
    }

    fn unplaced(&self) -> usize {
        self.slots.iter().filter(|slot| slot.is_none()).count()
    }

    fn fill(&mut self, kind: UnitKind, open: &mut Vec<Slot>) {
        let waiting = self.waiting(kind);
        let units: Vec<Vec2> = waiting.iter().map(|i| self.members[*i].pos).collect();
        let places: Vec<Vec2> = open.iter().map(|slot| slot.pos).collect();
        let pairs = match_in_order(&units, &places);
        let mut taken = vec![false; open.len()];
        for (unit, slot) in pairs {
            self.slots[waiting[unit]] = Some(open[slot]);
            taken[slot] = true;
        }
        let mut index = 0;
        open.retain(|_| {
            let keep = !taken[index];
            index += 1;
            keep
        });
    }
}

pub fn form_line(
    members: &[Member],
    spot: LineSpot,
    rules: &FormationBalance,
    field_y: (f32, f32),
) -> Formation {
    let count = |kind: UnitKind| members.iter().filter(|m| m.kind == kind).count();
    let files = file_count(
        count(UnitKind::Warrior),
        count(UnitKind::Lancer),
        spot.max_files,
    );
    let mut front: Vec<Slot> = file_heights(files, spot.center_y, rules.file_spacing, field_y)
        .into_iter()
        .map(|y| Slot {
            rank: Rank::Front,
            pos: Vec2::new(spot.x, y),
        })
        .collect();
    let mut ranks = Ranks {
        members,
        slots: vec![None; members.len()],
    };
    ranks.fill(UnitKind::Warrior, &mut front);
    ranks.fill(UnitKind::Lancer, &mut front);
    let mut back = ranks.files_behind(Rank::Back, 1..2, rules.rank_gap);
    ranks.fill(UnitKind::Lancer, &mut back);
    ranks.fill(UnitKind::Warrior, &mut back);
    let reserve_depth = 2 + ranks.unplaced().div_ceil(files.max(1));
    let mut reserve = ranks.files_behind(Rank::Reserve, 2..reserve_depth, rules.rank_gap);
    ranks.fill(UnitKind::Warrior, &mut reserve);
    ranks.fill(UnitKind::Lancer, &mut reserve);
    Formation { slots: ranks.slots }
}

pub fn undressed_front_x(members: &[Member], formation: &Formation, tolerance: f32) -> Option<f32> {
    let front: Vec<(Vec2, Vec2)> = members
        .iter()
        .zip(&formation.slots)
        .filter_map(|(member, slot)| {
            slot.filter(|s| s.rank == Rank::Front)
                .map(|s| (member.pos, s.pos))
        })
        .collect();
    if front
        .iter()
        .all(|(pos, slot)| (pos.y - slot.y).abs() <= tolerance)
    {
        return None;
    }
    let mut xs: Vec<f32> = front.iter().map(|(pos, _)| pos.x).collect();
    xs.sort_by(f32::total_cmp);
    xs.get(xs.len() / 2).copied()
}

pub fn dress_then_advance(
    members: &[Member],
    spot: LineSpot,
    rules: &FormationBalance,
    field_y: (f32, f32),
) -> Formation {
    let formation = form_line(members, spot, rules, field_y);
    match undressed_front_x(members, &formation, rules.dress_tolerance) {
        Some(held) if held < spot.x => {
            form_line(members, LineSpot { x: held, ..spot }, rules, field_y)
        }
        _ => formation,
    }
}

pub fn place_line(
    members: &[Member],
    spot: LineSpot,
    advancing: bool,
    rules: &FormationBalance,
    field_y: (f32, f32),
) -> Formation {
    if advancing {
        dress_then_advance(members, spot, rules, field_y)
    } else {
        form_line(members, spot, rules, field_y)
    }
}

pub fn side_line(
    side: Side,
    members: &[Member],
    spot: LineSpot,
    advancing: bool,
    rules: &FormationBalance,
    field_y: (f32, f32),
) -> Formation {
    let seen: Vec<Member> = members
        .iter()
        .map(|m| Member {
            pos: side.view(m.pos),
            ..*m
        })
        .collect();
    let formation = place_line(&seen, spot, advancing, rules, field_y);
    Formation {
        slots: formation
            .slots
            .into_iter()
            .map(|slot| {
                slot.map(|s| Slot {
                    pos: side.view(s.pos),
                    ..s
                })
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RULES: FormationBalance = FormationBalance {
        file_spacing: 50.0,
        rank_gap: 40.0,
        meet_gap: 50.0,
        max_files: 4,
        min_files: 2,
        threat_group_radius: 200.0,
        slot_slack: 12.0,
        step_in_reach: 100.0,
        dress_tolerance: 20.0,
        interception_width: 600.0,
        sight: 700.0,
        lane_gap: 200.0,
    };
    const FIELD: (f32, f32) = (-1000.0, 1000.0);
    const SPOT: LineSpot = LineSpot {
        x: 500.0,
        center_y: 0.0,
        max_files: 4,
    };

    fn member(kind: UnitKind, x: f32, y: f32) -> Member {
        Member {
            kind,
            pos: Vec2::new(x, y),
        }
    }

    fn slot(formation: &Formation, i: usize) -> Slot {
        formation.slots[i].expect("sem vaga")
    }

    #[test]
    fn warriors_take_the_front_rank_and_lancers_the_one_behind() {
        let members = [
            member(UnitKind::Lancer, 0.0, 50.0),
            member(UnitKind::Warrior, 0.0, 0.0),
            member(UnitKind::Lancer, 0.0, -50.0),
            member(UnitKind::Warrior, 0.0, 100.0),
        ];
        let formation = form_line(&members, SPOT, &RULES, FIELD);
        assert_eq!(slot(&formation, 1).rank, Rank::Front);
        assert_eq!(slot(&formation, 3).rank, Rank::Front);
        assert_eq!(slot(&formation, 0).rank, Rank::Back);
        assert_eq!(slot(&formation, 2).rank, Rank::Back);
        assert_eq!(slot(&formation, 1).pos.x, 500.0);
        assert_eq!(slot(&formation, 0).pos.x, -40.0);
        assert_eq!(slot(&formation, 3).pos, Vec2::new(500.0, 25.0));
        assert_eq!(slot(&formation, 1).pos, Vec2::new(500.0, -25.0));
        assert!(formation.spares().is_empty());
    }

    #[test]
    fn lancers_step_up_to_the_front_without_warriors() {
        let members = [
            member(UnitKind::Lancer, 0.0, 0.0),
            member(UnitKind::Lancer, 0.0, 60.0),
        ];
        let formation = form_line(&members, SPOT, &RULES, FIELD);
        assert_eq!(slot(&formation, 0).rank, Rank::Front);
        let ranks: Vec<Rank> = formation.slots.iter().flatten().map(|s| s.rank).collect();
        assert!(ranks.contains(&Rank::Front));
        let lone = form_line(&members[..1], SPOT, &RULES, FIELD);
        assert_eq!(slot(&lone, 0).pos, Vec2::new(500.0, 0.0));
    }

    #[test]
    fn the_lancer_behind_a_fallen_warrior_closes_the_gap() {
        let members = [
            member(UnitKind::Warrior, 500.0, 50.0),
            member(UnitKind::Warrior, 500.0, -50.0),
            member(UnitKind::Lancer, 460.0, 50.0),
            member(UnitKind::Lancer, 460.0, 0.0),
            member(UnitKind::Lancer, 460.0, -50.0),
        ];
        let formation = form_line(&members, SPOT, &RULES, FIELD);
        assert_eq!(slot(&formation, 3).rank, Rank::Front);
        assert_eq!(slot(&formation, 3).pos, Vec2::new(500.0, 0.0));
        assert_eq!(slot(&formation, 2).rank, Rank::Back);
        assert_eq!(slot(&formation, 4).rank, Rank::Back);
    }

    #[test]
    fn few_units_tighten_toward_the_center_of_the_threat() {
        let wide = file_heights(3, 200.0, 50.0, FIELD);
        assert_eq!(wide, vec![150.0, 200.0, 250.0]);
        let members = [
            member(UnitKind::Warrior, 0.0, 400.0),
            member(UnitKind::Warrior, 0.0, -400.0),
        ];
        let spot = LineSpot {
            center_y: 200.0,
            ..SPOT
        };
        let formation = form_line(&members, spot, &RULES, FIELD);
        assert_eq!(slot(&formation, 0).pos, Vec2::new(500.0, 225.0));
        assert_eq!(slot(&formation, 1).pos, Vec2::new(500.0, 175.0));
    }

    #[test]
    fn the_line_stays_inside_the_field() {
        assert_eq!(
            file_heights(3, 990.0, 50.0, FIELD),
            vec![900.0, 950.0, 1000.0]
        );
        assert_eq!(file_heights(1, -2000.0, 50.0, FIELD), vec![-1000.0]);
    }

    #[test]
    fn units_beyond_both_ranks_wait_in_reserve_as_spares_for_the_flank() {
        let members: Vec<Member> = (0..10)
            .map(|i| member(UnitKind::Warrior, 0.0, i as f32 * 10.0))
            .collect();
        let formation = form_line(&members, SPOT, &RULES, FIELD);
        let spares = formation.spares();
        assert_eq!(spares.len(), 2);
        for spare in spares {
            let reserve = slot(&formation, spare);
            assert_eq!(reserve.rank, Rank::Reserve);
            assert_eq!(reserve.pos.x, -2.0 * RULES.rank_gap);
        }
        let fronts = formation
            .slots
            .iter()
            .flatten()
            .filter(|s| s.rank == Rank::Front)
            .count();
        assert_eq!(fronts, 4);
    }

    #[test]
    fn file_count_follows_warriors_or_half_the_line() {
        assert_eq!(file_count(0, 0, 4), 0);
        assert_eq!(file_count(3, 0, 4), 3);
        assert_eq!(file_count(1, 5, 4), 3);
        assert_eq!(file_count(0, 1, 4), 1);
        assert_eq!(file_count(9, 0, 4), 4);
    }

    #[test]
    fn in_order_matching_keeps_heights_and_picks_the_nearest() {
        let units = [Vec2::new(0.0, 100.0), Vec2::new(0.0, 0.0)];
        let slots = [
            Vec2::new(0.0, -50.0),
            Vec2::new(0.0, 0.0),
            Vec2::new(0.0, 50.0),
            Vec2::new(0.0, 110.0),
        ];
        assert_eq!(match_in_order(&units, &slots), vec![(1, 1), (0, 3)]);
        assert_eq!(match_in_order(&slots, &units), vec![(1, 1), (3, 0)]);
    }

    #[test]
    fn threat_gathers_the_group_around_the_primary_enemy() {
        let enemies = [
            Vec2::new(800.0, 100.0),
            Vec2::new(900.0, 200.0),
            Vec2::new(900.0, -900.0),
        ];
        let threat = threat_around(enemies[0], &enemies, 200.0);
        assert_eq!(threat.front_x, 800.0);
        assert_eq!(threat.center_y, 150.0);
        assert_eq!(threat.size, 2);
        let spot = line_spot(Vec2::new(300.0, 0.0), Some(threat), None, &RULES);
        assert_eq!(
            spot,
            LineSpot {
                x: 750.0,
                center_y: 150.0,
                max_files: 2
            }
        );
        let far = Threat {
            front_x: 1200.0,
            ..threat
        };
        let waiting = line_spot(Vec2::new(300.0, 0.0), Some(far), None, &RULES);
        assert_eq!(waiting.x, 300.0);
        assert_eq!(waiting.center_y, 150.0);
        let idle = line_spot(Vec2::new(300.0, 20.0), None, None, &RULES);
        assert_eq!(
            idle,
            LineSpot {
                x: 300.0,
                center_y: 20.0,
                max_files: 4
            }
        );
    }

    #[test]
    fn the_front_is_no_wider_than_the_threat_and_the_rest_are_spares() {
        let members: Vec<Member> = (0..6)
            .map(|i| member(UnitKind::Warrior, 0.0, i as f32 * 50.0))
            .collect();
        let narrow = LineSpot {
            max_files: 2,
            ..SPOT
        };
        let formation = form_line(&members, narrow, &RULES, FIELD);
        let ranks: Vec<Rank> = formation.slots.iter().flatten().map(|s| s.rank).collect();
        assert_eq!(ranks.iter().filter(|r| **r == Rank::Front).count(), 2);
        assert_eq!(ranks.iter().filter(|r| **r == Rank::Back).count(), 2);
        assert_eq!(formation.spares().len(), 2);
    }

    #[test]
    fn once_in_the_clash_the_line_holds_where_the_fight_is_but_follows_the_threat_height() {
        let engaged = [
            Vec2::new(600.0, 0.0),
            Vec2::new(620.0, 60.0),
            Vec2::new(400.0, 120.0),
        ];
        let clash = clash_center(&engaged);
        assert_eq!(clash, Some(Vec2::new(600.0, 60.0)));
        let threat = Threat {
            front_x: 900.0,
            center_y: 0.0,
            size: 3,
        };
        let spot = line_spot(Vec2::ZERO, Some(threat), clash, &RULES);
        assert_eq!(
            spot,
            LineSpot {
                x: 600.0,
                center_y: 0.0,
                max_files: 3
            }
        );
        assert_eq!(clash_center(&[]), None);
    }

    #[test]
    fn an_undressed_line_slides_sideways_before_advancing() {
        let members = [
            member(UnitKind::Warrior, 100.0, 300.0),
            member(UnitKind::Warrior, 120.0, 350.0),
        ];
        let formation = dress_then_advance(&members, SPOT, &RULES, FIELD);
        let held = slot(&formation, 0).pos;
        assert_eq!(held.x, 120.0);
        assert_eq!(held.y, -25.0);
        let dressed = [
            member(UnitKind::Warrior, 100.0, -20.0),
            member(UnitKind::Warrior, 120.0, 30.0),
        ];
        let formation = dress_then_advance(&dressed, SPOT, &RULES, FIELD);
        assert_eq!(slot(&formation, 0).pos.x, 500.0);
        let behind_the_line = LineSpot { x: 50.0, ..SPOT };
        let formation = dress_then_advance(&members, behind_the_line, &RULES, FIELD);
        assert_eq!(slot(&formation, 0).pos.x, 50.0);
    }

    #[test]
    fn a_charging_line_meets_the_opposing_front_without_a_zone() {
        let threat = Threat {
            front_x: 2000.0,
            center_y: 80.0,
            size: 9,
        };
        let spot = charge_spot(threat, None, &RULES);
        assert_eq!(
            spot,
            LineSpot {
                x: 1950.0,
                center_y: 80.0,
                max_files: 4
            }
        );
        let held = charge_spot(threat, Some(Vec2::new(1700.0, 0.0)), &RULES);
        assert_eq!(held.x, 1700.0);
    }

    #[test]
    fn the_east_side_forms_the_same_line_facing_west() {
        let members = [
            member(UnitKind::Lancer, 0.0, 50.0),
            member(UnitKind::Warrior, 0.0, 0.0),
        ];
        let spot = LineSpot { x: -500.0, ..SPOT };
        let formation = side_line(Side::East, &members, spot, false, &RULES, FIELD);
        assert_eq!(slot(&formation, 1).rank, Rank::Front);
        assert_eq!(slot(&formation, 1).pos, Vec2::new(500.0, 0.0));
        assert_eq!(slot(&formation, 0).rank, Rank::Back);
        assert_eq!(slot(&formation, 0).pos, Vec2::new(RULES.rank_gap, 0.0));
    }
}
