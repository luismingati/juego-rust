use bevy::prelude::*;

use crate::board::{BoardPlugin, BoardViewPlugin};
use crate::buildings::{BuildingsPlugin, BuildingsViewPlugin};
use crate::cards::CardsPlugin;
use crate::core::CorePlugin;
use crate::core::rng::GameRng;
use crate::debug::DebugPlugin;
use crate::economy::EconomyPlugin;
use crate::meta::{MetaPlugin, MetaViewPlugin};
use crate::rounds::{RoundsPlugin, RoundsViewPlugin, accepting_orders, world_running};
use crate::ui::UiPlugin;
use crate::units::{UnitsPlugin, UnitsViewPlugin};
use crate::world::{WorldPlugin, WorldViewPlugin};

#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scenario {
    NewRun,
    Blank,
}

#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GameSet {
    Orders,
    Economy,
    Ai,
    Movement,
    Combat,
    Cleanup,
}

pub struct GameLogicPlugin {
    pub scenario: Scenario,
}

impl Plugin for GameLogicPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(self.scenario)
            .configure_sets(
                FixedUpdate,
                (
                    GameSet::Orders,
                    GameSet::Economy,
                    GameSet::Ai,
                    GameSet::Movement,
                    GameSet::Combat,
                    GameSet::Cleanup,
                )
                    .chain(),
            )
            .configure_sets(FixedUpdate, GameSet::Orders.run_if(accepting_orders))
            .configure_sets(
                FixedUpdate,
                (
                    GameSet::Economy,
                    GameSet::Ai,
                    GameSet::Movement,
                    GameSet::Combat,
                    GameSet::Cleanup,
                )
                    .run_if(world_running),
            )
            .add_plugins((
                CorePlugin,
                WorldPlugin,
                RoundsPlugin,
                EconomyPlugin,
                BuildingsPlugin,
                BoardPlugin,
                UnitsPlugin,
                CardsPlugin,
                MetaPlugin,
            ));
        if !app.world().contains_resource::<GameRng>() {
            app.insert_resource(GameRng::from_clock());
        }
    }
}

pub struct GameViewPlugin;

impl Plugin for GameViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            WorldViewPlugin,
            RoundsViewPlugin,
            UnitsViewPlugin,
            BuildingsViewPlugin,
            BoardViewPlugin,
            UiPlugin,
            MetaViewPlugin,
            DebugPlugin,
        ));
    }
}
