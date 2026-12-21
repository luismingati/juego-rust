use bevy::prelude::*;

use crate::units::UnitKind;
use crate::units::role::Role;
use crate::units::side::Side;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Recruit {
    pub kind: UnitKind,
    pub range: f32,
    pub role: Role,
    pub boss: bool,
}

impl Recruit {
    pub fn new(kind: UnitKind, range: f32) -> Self {
        Self {
            kind,
            range,
            role: Role::Common,
            boss: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Field {
    pub central_line: f32,
    pub half_gap: f32,
    pub bounds: Rect,
    pub spacing: f32,
    pub rear_share: f32,
}

pub fn depth_rank(kind: UnitKind) -> u8 {
    match kind {
        UnitKind::Warrior => 0,
        UnitKind::Lancer => 1,
        UnitKind::Archer => 2,
        UnitKind::Monk => 3,
    }
}

pub fn holds_the_rear(kind: UnitKind) -> bool {
    matches!(kind, UnitKind::Archer | UnitKind::Monk)
}

fn rank_of(recruit: &Recruit) -> u8 {
    if recruit.boss && !holds_the_rear(recruit.kind) {
        0
    } else {
        depth_rank(recruit.kind)
    }
}

pub fn column_capacity(field: &Field) -> usize {
    (field.bounds.height() / field.spacing).floor() as usize + 1
}

pub fn center_out_rows(count: usize) -> Vec<f32> {
    let middle = (count as f32 - 1.0) / 2.0;
    let mut rows: Vec<f32> = (0..count).map(|i| i as f32 - middle).collect();
    rows.sort_by(|a, b| a.abs().total_cmp(&b.abs()).then(b.total_cmp(a)));
    rows
}

struct Slot {
    depth: f32,
    row: f32,
}

fn block_slots(recruits: &[Recruit], field: &Field) -> (Vec<(usize, Slot)>, f32) {
    let mut order: Vec<usize> = (0..recruits.len())
        .filter(|&i| recruits[i].role != Role::Runner)
        .collect();
    order.sort_by_key(|&i| (rank_of(&recruits[i]), !recruits[i].boss, i));
    let capacity = column_capacity(field);
    let mut slots = Vec::with_capacity(order.len());
    let mut next_depth = 0.0_f32;
    let mut half_extent = 0.0_f32;
    for group in order.chunk_by(|a, b| rank_of(&recruits[*a]) == rank_of(&recruits[*b])) {
        let first = &recruits[group[0]];
        let mut depth = next_depth;
        if holds_the_rear(first.kind) {
            let reach = group.iter().map(|&i| recruits[i].range).fold(0.0, f32::max);
            depth = depth.max(reach * field.rear_share);
        }
        for column in group.chunks(capacity) {
            let rows = center_out_rows(column.len());
            half_extent = half_extent.max((column.len() as f32 - 1.0) / 2.0 * field.spacing);
            for (&index, row) in column.iter().zip(rows) {
                slots.push((index, Slot { depth, row }));
            }
            depth += field.spacing;
        }
        next_depth = depth;
    }
    (slots, half_extent)
}

fn runner_slots(recruits: &[Recruit], field: &Field, half_extent: f32) -> Vec<(usize, Slot)> {
    let half_height = field.bounds.height() / 2.0;
    let free_rows = ((half_height - half_extent) / field.spacing).floor() as usize;
    recruits
        .iter()
        .enumerate()
        .filter(|(_, recruit)| recruit.role == Role::Runner)
        .enumerate()
        .map(|(nth, (index, _))| {
            let end = if nth % 2 == 0 { 1.0 } else { -1.0 };
            let layer = nth / 2;
            let (offset, depth) = match free_rows {
                0 => (half_height, layer as f32 * field.spacing),
                rows => (
                    half_extent + (1 + layer % rows) as f32 * field.spacing,
                    (layer / rows) as f32 * field.spacing,
                ),
            };
            (
                index,
                Slot {
                    depth,
                    row: end * offset / field.spacing,
                },
            )
        })
        .collect()
}

pub fn formation_slots(recruits: &[Recruit], side: Side, field: &Field) -> Vec<Vec2> {
    let (mut slots, half_extent) = block_slots(recruits, field);
    slots.extend(runner_slots(recruits, field, half_extent));
    let center_y = field.bounds.center().y;
    let mut positions = vec![Vec2::ZERO; recruits.len()];
    for (index, slot) in slots {
        let x = field.central_line + side.view_x(-(field.half_gap + slot.depth));
        let y = center_y + slot.row * field.spacing;
        positions[index] = Vec2::new(x, y).clamp(field.bounds.min, field.bounds.max);
    }
    positions
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPACING: f32 = 50.0;

    fn field() -> Field {
        Field {
            central_line: 500.0,
            half_gap: 100.0,
            bounds: Rect::new(-2000.0, -250.0, 2000.0, 250.0),
            spacing: SPACING,
            rear_share: 0.5,
        }
    }

    fn many(kind: UnitKind, range: f32, count: usize) -> Vec<Recruit> {
        vec![Recruit::new(kind, range); count]
    }

    fn front_of(slots: &[Vec2]) -> f32 {
        slots.iter().map(|p| p.x).fold(f32::MIN, f32::max)
    }

    #[test]
    fn rows_fill_from_the_center_outwards() {
        assert_eq!(center_out_rows(1), vec![0.0]);
        assert_eq!(center_out_rows(3), vec![0.0, 1.0, -1.0]);
        assert_eq!(center_out_rows(4), vec![0.5, -0.5, 1.5, -1.5]);
    }

    #[test]
    fn a_small_column_stands_centered_on_the_front() {
        let slots = formation_slots(&many(UnitKind::Warrior, 64.0, 3), Side::West, &field());
        for slot in &slots {
            assert_eq!(slot.x, 400.0);
        }
        let mean: f32 = slots.iter().map(|p| p.y).sum::<f32>() / 3.0;
        assert!(mean.abs() < 1e-3);
        let mut ys: Vec<f32> = slots.iter().map(|p| p.y).collect();
        ys.sort_by(f32::total_cmp);
        assert_eq!(ys, vec![-SPACING, 0.0, SPACING]);
    }

    #[test]
    fn kinds_stand_in_depth_order_warriors_lancers_archers_monks() {
        let mut recruits = many(UnitKind::Monk, 160.0, 2);
        recruits.extend(many(UnitKind::Archer, 100.0, 2));
        recruits.extend(many(UnitKind::Lancer, 112.0, 2));
        recruits.extend(many(UnitKind::Warrior, 64.0, 2));
        let slots = formation_slots(&recruits, Side::West, &field());
        let x = |kind: UnitKind| {
            recruits
                .iter()
                .zip(&slots)
                .find(|(r, _)| r.kind == kind)
                .map(|(_, p)| p.x)
                .unwrap()
        };
        assert_eq!(x(UnitKind::Warrior), 400.0);
        assert_eq!(x(UnitKind::Lancer), 400.0 - SPACING);
        assert!(x(UnitKind::Archer) < x(UnitKind::Lancer));
        assert!(x(UnitKind::Monk) < x(UnitKind::Archer));
    }

    #[test]
    fn the_rear_stands_back_in_proportion_to_its_range() {
        let short = formation_slots(&many(UnitKind::Archer, 200.0, 1), Side::West, &field());
        let long = formation_slots(&many(UnitKind::Archer, 400.0, 1), Side::West, &field());
        assert_eq!(short[0].x, 400.0 - 100.0);
        assert_eq!(long[0].x, 400.0 - 200.0);
    }

    #[test]
    fn a_full_column_opens_another_right_behind() {
        let capacity = column_capacity(&field());
        assert_eq!(capacity, 11);
        let slots = formation_slots(
            &many(UnitKind::Warrior, 64.0, capacity + 2),
            Side::West,
            &field(),
        );
        let first = slots.iter().filter(|p| p.x == 400.0).count();
        let second: Vec<&Vec2> = slots.iter().filter(|p| p.x == 400.0 - SPACING).collect();
        assert_eq!(first, capacity);
        assert_eq!(second.len(), 2);
        let mean = (second[0].y + second[1].y) / 2.0;
        assert!(mean.abs() < 1e-3);
    }

    #[test]
    fn a_bigger_army_never_moves_the_front_forward() {
        let small = formation_slots(&many(UnitKind::Warrior, 64.0, 4), Side::West, &field());
        let big = formation_slots(&many(UnitKind::Warrior, 64.0, 80), Side::West, &field());
        assert_eq!(front_of(&small), front_of(&big));
        assert!(big.iter().all(|p| p.x <= 400.0));
    }

    #[test]
    fn runners_take_the_top_and_bottom_ends() {
        let mut recruits = many(UnitKind::Warrior, 64.0, 3);
        let runner = Recruit {
            role: Role::Runner,
            ..Recruit::new(UnitKind::Warrior, 64.0)
        };
        recruits.extend([runner, runner]);
        let slots = formation_slots(&recruits, Side::East, &field());
        let block_top = slots[..3].iter().map(|p| p.y).fold(f32::MIN, f32::max);
        let block_bottom = slots[..3].iter().map(|p| p.y).fold(f32::MAX, f32::min);
        let ends = [slots[3].y, slots[4].y];
        assert!(ends.iter().any(|y| *y > block_top));
        assert!(ends.iter().any(|y| *y < block_bottom));
        assert_eq!(slots[3].x, 600.0);
    }

    #[test]
    fn the_boss_stands_at_the_center_of_the_first_column() {
        let mut recruits = many(UnitKind::Warrior, 64.0, 4);
        recruits.push(Recruit {
            boss: true,
            ..Recruit::new(UnitKind::Lancer, 112.0)
        });
        let slots = formation_slots(&recruits, Side::East, &field());
        assert_eq!(slots[4], Vec2::new(600.0, 0.0));
    }

    #[test]
    fn a_boss_of_the_rear_stands_behind_the_escort_at_the_center_of_its_column() {
        let mut recruits = many(UnitKind::Warrior, 64.0, 4);
        recruits.extend(many(UnitKind::Archer, 200.0, 2));
        recruits.push(Recruit {
            boss: true,
            ..Recruit::new(UnitKind::Archer, 200.0)
        });
        let slots = formation_slots(&recruits, Side::East, &field());
        assert_eq!(slots[6], Vec2::new(700.0, 0.0));
        assert!(slots[..4].iter().all(|slot| slot.x == 600.0));
    }

    #[test]
    fn the_enemy_side_is_the_mirror_of_the_player_side() {
        let mut recruits = many(UnitKind::Warrior, 64.0, 3);
        recruits.extend(many(UnitKind::Archer, 300.0, 3));
        let west = formation_slots(&recruits, Side::West, &field());
        let east = formation_slots(&recruits, Side::East, &field());
        for (w, e) in west.iter().zip(&east) {
            assert_eq!(w.x - 500.0, -(e.x - 500.0));
            assert_eq!(w.y, e.y);
        }
        assert_eq!(east[0].x - front_of(&west), 200.0);
    }
}
