use bevy::asset::AssetId;
use bevy::prelude::*;

pub mod action_panel;
pub mod choice_view;
pub mod construction_panel;
pub mod decree_choice_view;
pub mod decrees_view;
pub mod end_screen;
pub mod hand_reveal;
pub mod hand_view;
pub mod hud;
pub mod kit;
pub mod move_view;
pub mod permanent_traits_view;
pub mod pointer;
pub mod power_discard_view;
pub mod powers_view;
pub mod round_view;
pub mod speed_view;
pub mod spoils_view;
pub mod trait_choice_view;
pub mod wave_preview;
pub mod works_panel;

const GAME_FONT: &[u8] = include_bytes!("../../assets/fonts/PixelifySans.ttf");

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        install_game_font(app);
        app.add_plugins((
            kit::UiKitPlugin,
            pointer::PointerPlugin,
            hud::HudPlugin,
            powers_view::PowersViewPlugin,
            round_view::RoundViewPlugin,
            spoils_view::SpoilsViewPlugin,
            hand_view::HandViewPlugin,
            decrees_view::DecreesViewPlugin,
            wave_preview::WavePreviewPlugin,
            end_screen::EndScreenPlugin,
            (
                action_panel::ActionPanelPlugin,
                construction_panel::ConstructionPanelPlugin,
                move_view::MoveViewPlugin,
                works_panel::WorksPanelPlugin,
            ),
            power_discard_view::PowerDiscardViewPlugin,
            speed_view::SpeedViewPlugin,
            choice_view::ChoiceViewPlugin,
            (
                decree_choice_view::DecreeChoiceViewPlugin,
                trait_choice_view::TraitChoiceViewPlugin,
                permanent_traits_view::PermanentTraitsViewPlugin,
            ),
        ));
    }
}

fn install_game_font(app: &mut App) {
    let mut fonts = app.world_mut().resource_mut::<Assets<Font>>();
    fonts
        .insert(AssetId::default(), Font::from_bytes(GAME_FONT.to_vec()))
        .expect("fonte padrão inválida");
}
