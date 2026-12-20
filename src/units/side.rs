use bevy::prelude::*;

use crate::units::Team;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    West,
    East,
}

impl Side {
    pub fn of(team: Team) -> Self {
        match team {
            Team::Player => Side::West,
            Team::Enemy => Side::East,
        }
    }

    pub fn view_x(self, x: f32) -> f32 {
        match self {
            Side::West => x,
            Side::East => -x,
        }
    }

    pub fn view(self, pos: Vec2) -> Vec2 {
        Vec2::new(self.view_x(pos.x), pos.y)
    }

    pub fn view_rect(self, rect: Rect) -> Rect {
        Rect::from_corners(self.view(rect.min), self.view(rect.max))
    }

    pub fn view_all<T: Copy>(self, units: &[(T, Vec2)]) -> Vec<(T, Vec2)> {
        units
            .iter()
            .map(|(id, pos)| (*id, self.view(*pos)))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_side_sees_the_other_ahead_of_it() {
        let (castle, spawn) = (Vec2::new(-900.0, 0.0), Vec2::new(900.0, 0.0));
        let player = Side::of(Team::Player);
        let enemy = Side::of(Team::Enemy);
        assert!(player.view(spawn).x > player.view(castle).x);
        assert!(enemy.view(castle).x > enemy.view(spawn).x);
    }

    #[test]
    fn viewing_twice_gives_back_the_world() {
        let pos = Vec2::new(123.0, -45.0);
        for side in [Side::West, Side::East] {
            assert_eq!(side.view(side.view(pos)), pos);
        }
        let rect = Rect::new(-10.0, -5.0, 30.0, 5.0);
        assert_eq!(
            Side::East.view_rect(rect),
            Rect::new(-30.0, -5.0, 10.0, 5.0)
        );
    }
}
