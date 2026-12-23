use bevy::prelude::*;

use balance::Balance;

pub mod balance;
pub mod formation;
pub mod grid;
pub mod rng;
pub mod share;
#[cfg(any(test, feature = "sim"))]
pub mod sim;
pub mod text;

pub struct CorePlugin;

impl Plugin for CorePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Balance>();
    }
}
