use bevy::prelude::*;

use balance::Balance;

pub mod balance;
pub mod grid;
pub mod orders;
pub mod rng;
#[cfg(test)]
pub mod sim;

pub struct CorePlugin;

impl Plugin for CorePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Balance>()
            .add_plugins(orders::OrdersPlugin);
    }
}
