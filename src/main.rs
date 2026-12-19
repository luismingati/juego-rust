use bevy::prelude::*;

use juego::game::{GameLogicPlugin, GameViewPlugin, Scenario};
use juego::meta::profile_file::ProfileFilePlugin;

fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(ImagePlugin::default_nearest())
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Juego".into(),
                        resolution: (1280, 720).into(),
                        ..default()
                    }),
                    ..default()
                }),
        )
        .add_plugins((
            GameLogicPlugin {
                scenario: Scenario::NewRun,
            },
            GameViewPlugin,
            ProfileFilePlugin,
        ))
        .run();
}
