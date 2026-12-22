use bevy::prelude::*;

use crate::cards::{CardCollection, PityCounter};
use crate::core::balance::Balance;
use crate::units::combat::Health;

pub struct CardEffectsPlugin;

impl Plugin for CardEffectsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, init_player_cards.in_set(DealtCollection));
    }
}

#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DealtCollection;

#[derive(Resource, Clone, Debug)]
pub struct PlayerCards {
    pub collection: CardCollection,
    pub pity: PityCounter,
}

pub fn init_player_cards(mut commands: Commands, balance: Res<Balance>) {
    commands.insert_resource(PlayerCards {
        collection: CardCollection::default(),
        pity: PityCounter::new(&balance.cards),
    });
}

pub fn heal_fraction(health: Health, fraction: f32) -> Health {
    Health {
        current: (health.current + health.max * fraction).min(health.max),
        max: health.max,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heal_fraction_caps_at_max() {
        let health = Health {
            current: 90.0,
            max: 100.0,
        };
        assert_eq!(heal_fraction(health, 0.3).current, 100.0);
        let low = Health {
            current: 10.0,
            max: 100.0,
        };
        assert_eq!(heal_fraction(low, 0.3).current, 40.0);
    }
}
