use bevy::asset::AssetId;
use bevy::prelude::*;

pub struct FontsPlugin;

const GAME_FONT: &[u8] = include_bytes!("../assets/fonts/PixelifySans.ttf");

impl Plugin for FontsPlugin {
    fn build(&self, app: &mut App) {
        let mut fonts = app.world_mut().resource_mut::<Assets<Font>>();
        fonts
            .insert(AssetId::default(), Font::from_bytes(GAME_FONT.to_vec()))
            .expect("fonte padrão inválida");
    }
}
