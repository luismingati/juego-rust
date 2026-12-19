use bevy::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Zone {
    pub rally_x: f32,
    pub limit_x: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Reach {
    Breached,
    Inside,
    Beyond,
}

impl Zone {
    pub fn new(rally_x: f32, width: f32) -> Self {
        Self {
            rally_x,
            limit_x: rally_x + width,
        }
    }

    pub fn reach_of(&self, x: f32) -> Reach {
        if x < self.rally_x {
            Reach::Breached
        } else if x <= self.limit_x {
            Reach::Inside
        } else {
            Reach::Beyond
        }
    }

    pub fn advance_to(&self, front_x: f32, meet_gap: f32) -> f32 {
        match self.reach_of(front_x) {
            Reach::Beyond => self.rally_x,
            Reach::Breached | Reach::Inside => front_x - meet_gap,
        }
    }
}

pub fn most_pressing<T: Copy>(zone: Zone, enemies: &[(T, Vec2)]) -> Vec<(T, Vec2)> {
    let reach_of = |pos: &Vec2| zone.reach_of(pos.x);
    let Some(closest) = enemies.iter().map(|(_, pos)| reach_of(pos)).min() else {
        return Vec::new();
    };
    enemies
        .iter()
        .copied()
        .filter(|(_, pos)| reach_of(pos) == closest)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ZONE: Zone = Zone {
        rally_x: 100.0,
        limit_x: 400.0,
    };

    #[test]
    fn the_zone_runs_from_the_rally_line_to_its_limit() {
        let zone = Zone::new(100.0, 300.0);
        assert_eq!(zone, ZONE);
        assert_eq!(zone.reach_of(99.0), Reach::Breached);
        assert_eq!(zone.reach_of(100.0), Reach::Inside);
        assert_eq!(zone.reach_of(400.0), Reach::Inside);
        assert_eq!(zone.reach_of(401.0), Reach::Beyond);
    }

    #[test]
    fn the_line_meets_threats_inside_the_zone_and_waits_for_the_rest() {
        assert_eq!(ZONE.advance_to(350.0, 50.0), 300.0);
        assert_eq!(ZONE.advance_to(900.0, 50.0), 100.0);
        assert_eq!(ZONE.advance_to(-200.0, 50.0), -250.0);
    }

    #[test]
    fn enemies_past_the_zone_come_before_those_inside_and_those_beyond() {
        let breached = (1, Vec2::new(-300.0, 0.0));
        let inside = (2, Vec2::new(250.0, 0.0));
        let beyond = (3, Vec2::new(900.0, 0.0));
        assert_eq!(
            most_pressing(ZONE, &[beyond, inside, breached]),
            vec![breached]
        );
        assert_eq!(most_pressing(ZONE, &[beyond, inside]), vec![inside]);
        assert_eq!(most_pressing(ZONE, &[beyond]), vec![beyond]);
        assert!(most_pressing::<u32>(ZONE, &[]).is_empty());
    }
}
