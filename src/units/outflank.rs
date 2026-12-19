use bevy::prelude::*;

use crate::units::runner::{Flank, flank_waypoint};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Outflank {
    Around { waypoint: Vec2, prey: Entity },
    Strike { prey: Entity, at: Vec2 },
}

fn nearest(from: Vec2, candidates: &[(Entity, Vec2)]) -> Option<(Entity, Vec2)> {
    candidates.iter().copied().min_by(|a, b| {
        a.1.distance_squared(from)
            .total_cmp(&b.1.distance_squared(from))
    })
}

pub fn flank_prey(
    from: Vec2,
    backline: &[(Entity, Vec2)],
    wall: &[(Entity, Vec2)],
) -> Option<(Entity, Vec2)> {
    nearest(from, backline).or_else(|| nearest(from, wall))
}

pub fn outflank(from: Vec2, prey: (Entity, Vec2), wall: &[Vec2], flank: Flank) -> Outflank {
    match flank_waypoint(from, prey.1, wall, flank) {
        Some(waypoint) => Outflank::Around {
            waypoint,
            prey: prey.0,
        },
        None => Outflank::Strike {
            prey: prey.0,
            at: prey.1,
        },
    }
}

pub fn spare_move(
    from: Vec2,
    clashing: bool,
    backline: &[(Entity, Vec2)],
    wall: &[(Entity, Vec2)],
    flank: Flank,
) -> Option<Outflank> {
    if !clashing {
        return None;
    }
    let prey = flank_prey(from, backline, wall)?;
    let blockers: Vec<Vec2> = wall.iter().map(|(_, pos)| *pos).collect();
    Some(outflank(from, prey, &blockers, flank))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entity(n: u32) -> Entity {
        Entity::from_raw_u32(n).unwrap()
    }

    fn flank() -> Flank {
        Flank::new(18.0, Rect::new(-2000.0, -1000.0, 2000.0, 1000.0))
    }

    fn wall() -> Vec<(Entity, Vec2)> {
        (0..4)
            .map(|i| (entity(10 + i), Vec2::new(0.0, -90.0 + 60.0 * i as f32)))
            .collect()
    }

    #[test]
    fn spares_wait_until_the_lines_clash() {
        let archer = [(entity(1), Vec2::new(250.0, 0.0))];
        assert_eq!(
            spare_move(Vec2::new(-150.0, 0.0), false, &archer, &wall(), flank()),
            None
        );
    }

    #[test]
    fn spares_go_around_the_tip_of_the_wall_toward_the_backline() {
        let archer = [(entity(1), Vec2::new(250.0, 40.0))];
        let from = Vec2::new(-150.0, 60.0);
        let Some(Outflank::Around { waypoint, prey }) =
            spare_move(from, true, &archer, &wall(), flank())
        else {
            panic!("a sobra deveria contornar");
        };
        assert_eq!(prey, entity(1));
        assert!(waypoint.y > 90.0, "ponta em {waypoint}");
        assert!(waypoint.x >= 0.0);
    }

    #[test]
    fn once_past_the_wall_the_spare_strikes_its_prey() {
        let archer = [(entity(1), Vec2::new(250.0, 40.0))];
        let from = Vec2::new(60.0, 160.0);
        assert_eq!(
            spare_move(from, true, &archer, &wall(), flank()),
            Some(Outflank::Strike {
                prey: entity(1),
                at: Vec2::new(250.0, 40.0)
            })
        );
    }

    #[test]
    fn without_a_backline_spares_fall_on_the_nearest_end_of_the_wall() {
        let from = Vec2::new(-150.0, 200.0);
        assert_eq!(flank_prey(from, &[], &wall()), Some(wall()[3]));
    }
}
