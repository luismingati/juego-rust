use bevy::asset::AssetId;
use bevy::prelude::*;

pub mod action_panel;
pub mod beam;
pub mod choice_view;
pub mod decree_choice_view;
pub mod decrees_view;
pub mod end_screen;
pub mod hand_reveal;
pub mod hand_view;
pub mod hud;
pub mod hud_note;
pub mod kit;
pub mod marks_view;
pub mod move_view;
pub mod play_choice_view;
pub mod pointer;
pub mod powers_view;
pub mod pushed_days_view;
pub mod round_view;
pub mod speed_view;
mod spoils_demo;
pub mod spoils_drawer;
pub mod spoils_view;
pub mod wave_preview;

const GAME_FONT: &[u8] = include_bytes!("../../assets/fonts/PixelifySans.ttf");

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        install_game_font(app);
        app.add_plugins((
            kit::UiKitPlugin,
            pointer::PointerPlugin,
            (hud::HudPlugin, hud_note::HudNotePlugin),
            (powers_view::PowersViewPlugin, marks_view::MarksViewPlugin),
            round_view::RoundViewPlugin,
            spoils_view::SpoilsViewPlugin,
            hand_view::HandViewPlugin,
            decrees_view::DecreesViewPlugin,
            wave_preview::WavePreviewPlugin,
            end_screen::EndScreenPlugin,
            (
                action_panel::ActionPanelPlugin,
                move_view::MoveViewPlugin,
                beam::BeamPlugin,
            ),
            play_choice_view::PlayChoiceViewPlugin,
            (
                speed_view::SpeedViewPlugin,
                pushed_days_view::PushedDaysViewPlugin,
            ),
            choice_view::ChoiceViewPlugin,
            decree_choice_view::DecreeChoiceViewPlugin,
        ));
    }
}

fn install_game_font(app: &mut App) {
    let mut fonts = app.world_mut().resource_mut::<Assets<Font>>();
    fonts
        .insert(AssetId::default(), Font::from_bytes(GAME_FONT.to_vec()))
        .expect("fonte padrão inválida");
}
