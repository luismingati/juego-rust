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

#[cfg(test)]
mod tests {
    use bevy::ecs::schedule::{InternedScheduleLabel, ScheduleLabel, SystemKey};
    use bevy::platform::collections::HashMap;

    use super::*;
    use crate::core::sim::Sim;
    use crate::rounds::RunPhase;

    fn unordered_pairs(label: InternedScheduleLabel) -> Vec<(String, String, Vec<String>)> {
        let mut sim = Sim::new_run();
        sim.world_mut().schedule_scope(label, |world, schedule| {
            schedule.initialize(world).expect("agenda válida");
            let names: HashMap<SystemKey, String> = schedule
                .systems()
                .expect("agenda pronta")
                .map(|(key, system)| (key, system.name().to_string()))
                .collect();
            let component = |id| {
                let name = world.components().get_name(id);
                name.map_or_else(String::new, |name| name.to_string())
            };
            schedule
                .graph()
                .conflicting_systems()
                .iter()
                .map(|(a, b, on)| {
                    let on = on.iter().map(|id| component(*id)).collect();
                    (names[a].clone(), names[b].clone(), on)
                })
                .collect()
        })
    }

    #[test]
    fn the_systems_of_a_phase_change_always_run_in_the_same_order() {
        for label in [
            OnEnter(RunPhase::Planning).intern(),
            OnEnter(RunPhase::Battle).intern(),
            OnExit(RunPhase::Battle).intern(),
            OnEnter(RunPhase::Spoils).intern(),
        ] {
            assert_eq!(unordered_pairs(label), [], "{label:?}");
        }
    }
}
