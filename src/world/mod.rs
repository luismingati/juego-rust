use bevy::prelude::*;

pub mod camera;
pub mod camera_shake;
pub mod map;
pub mod sprites;

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(map::MapPlugin);
    }
}

pub struct WorldViewPlugin;

impl Plugin for WorldViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            sprites::SpritesPlugin,
            map::MapViewPlugin,
            camera::CameraPlugin,
        ));
    }
}
