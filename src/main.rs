mod camera;
mod debug;
mod map;
mod selection;
mod sprites;
mod units;

use bevy::prelude::*;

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
            sprites::SpritesPlugin,
            map::MapPlugin,
            camera::CameraPlugin,
            units::UnitsPlugin,
            selection::SelectionPlugin,
            debug::DebugPlugin,
        ))
        .run();
}
