use bevy::prelude::*;

use crate::cards::{CardCollection, PityCounter};
use crate::core::balance::Balance;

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
