use bevy::prelude::*;

use crate::balance::Balance;
use crate::rng::GameRng;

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
            .init_resource::<Balance>()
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
            .configure_sets(
                FixedUpdate,
                GameSet::Orders.run_if(crate::round::accepting_orders),
            )
            .configure_sets(
                FixedUpdate,
                (
                    GameSet::Economy,
                    GameSet::Ai,
                    GameSet::Movement,
                    GameSet::Combat,
                    GameSet::Cleanup,
                )
                    .run_if(crate::round::world_running),
            )
            .add_plugins((
                (
                    crate::map::MapPlugin,
                    crate::economy::EconomyPlugin,
                    crate::buildings::BuildingsPlugin,
                    crate::orders::OrdersPlugin,
                    crate::units::UnitsPlugin,
                    crate::combat::CombatPlugin,
                    crate::ai::AiPlugin,
                    crate::enemy_ai::EnemyAiPlugin,
                ),
                (
                    crate::destruction::DestructionPlugin,
                    crate::troops::TroopsPlugin,
                    crate::unlocks::UnlocksPlugin,
                    crate::card_effects::CardEffectsPlugin,
                    crate::card_offer::CardOfferPlugin,
                    crate::tower::TowerPlugin,
                    crate::repair::RepairPlugin,
                    crate::modifiers::ModifiersPlugin,
                    crate::powers::PowersPlugin,
                    crate::round::RoundPlugin,
                    crate::upkeep::UpkeepPlugin,
                    crate::shelter::ShelterPlugin,
                    crate::bounty::BountyPlugin,
                    crate::run_stats::RunStatsPlugin,
                    crate::restart::RestartPlugin,
                ),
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
            (
                crate::fonts::FontsPlugin,
                crate::sprites::SpritesPlugin,
                crate::map::MapViewPlugin,
                crate::camera::CameraPlugin,
                crate::units::UnitsViewPlugin,
                crate::combat::CombatViewPlugin,
                crate::troops::TroopsViewPlugin,
                crate::economy::EconomyViewPlugin,
                crate::buildings::BuildingsViewPlugin,
                crate::ui_kit::UiKitPlugin,
                crate::idle_pawns::IdlePawnsPlugin,
            ),
            (
                crate::destruction::DestructionViewPlugin,
                crate::command_bar::CommandBarPlugin,
                crate::hud::HudPlugin,
                crate::selection::SelectionPlugin,
                crate::debug::DebugPlugin,
                crate::modifiers::ModifiersViewPlugin,
                crate::powers_view::PowersViewPlugin,
                crate::round_view::RoundViewPlugin,
                crate::summary_view::SummaryViewPlugin,
                crate::shelter::ShelterViewPlugin,
                crate::card_view::CardViewPlugin,
                crate::wave_preview::WavePreviewPlugin,
                crate::end_screen::EndScreenPlugin,
            ),
        ));
    }
}
