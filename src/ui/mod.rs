use bevy::asset::AssetId;
use bevy::prelude::*;

pub mod card_view;
pub mod command_bar;
pub mod end_screen;
pub mod hud;
pub mod idle_pawns;
pub mod kit;
pub mod powers_view;
pub mod round_view;
pub mod summary_view;
pub mod wave_preview;

const GAME_FONT: &[u8] = include_bytes!("../../assets/fonts/PixelifySans.ttf");

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        install_game_font(app);
        app.add_plugins((
            kit::UiKitPlugin,
            idle_pawns::IdlePawnsPlugin,
            command_bar::CommandBarPlugin,
            hud::HudPlugin,
            powers_view::PowersViewPlugin,
            round_view::RoundViewPlugin,
            summary_view::SummaryViewPlugin,
            card_view::CardViewPlugin,
            wave_preview::WavePreviewPlugin,
            end_screen::EndScreenPlugin,
        ));
    }
}

fn install_game_font(app: &mut App) {
    let mut fonts = app.world_mut().resource_mut::<Assets<Font>>();
    fonts
        .insert(AssetId::default(), Font::from_bytes(GAME_FONT.to_vec()))
        .expect("fonte padrão inválida");
}
