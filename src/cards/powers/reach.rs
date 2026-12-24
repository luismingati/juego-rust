use bevy::math::Vec2;

use crate::cards::powers::{arrow_rain, divine_heal, explosion};
use crate::cards::{CardId, PowerSlot};

impl PowerSlot {
    pub fn needs_target(&self) -> bool {
        match self.card {
            CardId::WarCry | CardId::Gale => false,
            CardId::DivineHeal => !divine_heal::covers_the_field(self.copies()),
            _ => true,
        }
    }

    pub fn area_radius(&self) -> Option<f32> {
        let growth = match self.card {
            CardId::ArrowRain => arrow_rain::area_growth(self.copies()),
            CardId::Explosion => explosion::area_growth(self.copies()),
            _ => 1.0,
        };
        self.needs_target()
            .then(|| self.card.def().values.secondary * growth)
    }
}

pub fn in_area(center: Vec2, radius: f32, point: Vec2) -> bool {
    center.distance_squared(point) <= radius * radius
}

#[cfg(test)]
mod tests {
    use super::*;

    fn holding(card: CardId, copies: u32) -> PowerSlot {
        let first = PowerSlot::new(card, None);
        (1..copies).fold(first, |power, _| power.reinforced(None))
    }

    #[test]
    fn the_arrow_rain_covers_half_as_much_again_from_the_fifth_copy() {
        for (copies, radius) in [(1, 96.0), (4, 96.0), (5, 144.0), (20, 144.0)] {
            let power = holding(CardId::ArrowRain, copies);
            assert_eq!(power.area_radius(), Some(radius), "{copies}");
        }
    }

    #[test]
    fn the_divine_heal_needs_no_target_from_the_tenth_copy() {
        for (copies, radius) in [(1, Some(128.0)), (9, Some(128.0)), (10, None)] {
            let power = holding(CardId::DivineHeal, copies);
            assert_eq!(power.area_radius(), radius, "{copies}");
            assert_eq!(power.needs_target(), radius.is_some(), "{copies}");
        }
    }
}
