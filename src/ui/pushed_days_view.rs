use bevy::picking::hover::Hovered;
use bevy::prelude::*;

use crate::cards::CardId;
use crate::cards::hand::Hand;
use crate::cards::reserve::Reserve;
use crate::core::balance::Balance;
use crate::rounds::calendar::{BossHistory, PushedDay, pushed_days};
use crate::rounds::second_dawn::{SecondDawn, dawn_days};
use crate::rounds::waves::WaveKind;
use crate::rounds::{RoundState, RunPhase};
use crate::ui::hand_view::{HAND_HEIGHT, HandButton, HandSelection, focused_card};
use crate::ui::kit::{CREAM, SHADE, set_display, set_text, text};

pub struct PushedDaysViewPlugin;

impl Plugin for PushedDaysViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_pushed_days)
            .add_systems(Update, show_pushed_days);
        if std::env::var("JUEGO_SCREENSHOT").is_ok()
            && std::env::var("JUEGO_DEMO").as_deref() == Ok("second-dawn")
        {
            app.add_systems(Update, run_second_dawn_demo);
        }
    }
}

const PANEL_GAP: f32 = 12.0;
const PANEL_RIGHT: f32 = 20.0;
const LINE_SIZE: f32 = 17.0;

#[derive(Component)]
struct PushedDaysPanel;

#[derive(Component)]
struct PushedDaysText;

fn day_name(kind: WaveKind) -> &'static str {
    match kind {
        WaveKind::Boss | WaveKind::Rematch => "Chefe",
        WaveKind::Elite => "Elite",
        WaveKind::Breather => "Respiro",
        WaveKind::Normal => "Onda",
    }
}

pub fn pushed_label(days: &[PushedDay]) -> String {
    days.iter()
        .map(|day| {
            format!(
                "{}: do dia {} para o {}",
                day_name(day.kind),
                day.from,
                day.to
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn spawn_pushed_days(mut commands: Commands) {
    commands
        .spawn((
            Name::new("PushedDays"),
            PushedDaysPanel,
            Node {
                display: Display::None,
                position_type: PositionType::Absolute,
                right: Val::Px(PANEL_RIGHT),
                bottom: Val::Px(HAND_HEIGHT + PANEL_GAP),
                padding: UiRect::axes(Val::Px(16.0), Val::Px(10.0)),
                border_radius: BorderRadius::all(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(SHADE),
            Pickable::IGNORE,
        ))
        .with_child((PushedDaysText, text("", LINE_SIZE, CREAM), Pickable::IGNORE));
}

fn show_pushed_days(
    phase: Res<State<RunPhase>>,
    balance: Res<Balance>,
    round: Res<RoundState>,
    bosses: Res<BossHistory>,
    dawn: Res<SecondDawn>,
    hand: Res<Hand>,
    reserve: Res<Reserve>,
    selection: Res<HandSelection>,
    buttons: Query<(&HandButton, &Hovered)>,
    mut panel: Single<&mut Node, With<PushedDaysPanel>>,
    mut label: Single<&mut Text, With<PushedDaysText>>,
) {
    let dawning = focused_card(&selection, &buttons, &hand, &reserve).filter(|card| {
        card.id == CardId::SecondDawn
            && *phase.get() == RunPhase::Planning
            && dawn.refusal().is_none()
    });
    set_display(&mut panel, dawning.is_some());
    if let Some(card) = dawning {
        let days = pushed_days(
            round.today(),
            dawn_days(card, &balance.rounds),
            &bosses,
            &balance.waves,
        );
        set_text(&mut label, pushed_label(&days));
    }
}

const DEMO_FRAME: u32 = 30;
const DEMO_ROUND: u32 = 9;
const DEMO_GOLD: u32 = 120;
const DEMO_HAND: [CardId; 3] = [CardId::Archery, CardId::SecondDawn, CardId::Forge];

fn run_second_dawn_demo(
    mut frame: Local<u32>,
    mut round: ResMut<RoundState>,
    mut hand: ResMut<Hand>,
    mut treasury: ResMut<crate::economy::Treasury>,
    mut selection: ResMut<HandSelection>,
    mut reveal: ResMut<crate::ui::hand_reveal::HandReveal>,
) {
    *frame += 1;
    if *frame != DEMO_FRAME {
        return;
    }
    round.round = DEMO_ROUND;
    treasury.gold = DEMO_GOLD;
    *hand = Hand::dealt(DEMO_HAND.to_vec());
    *reveal = crate::ui::hand_reveal::HandReveal::settled(&hand);
    selection.0 = Some(crate::cards::reserve::CardSource::Hand(1));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_names_each_day_and_where_it_goes() {
        let day = |kind, from, to| PushedDay { kind, from, to };
        assert_eq!(
            pushed_label(&[day(WaveKind::Elite, 10, 11), day(WaveKind::Boss, 15, 16)]),
            "Elite: do dia 10 para o 11\nChefe: do dia 15 para o 16"
        );
    }
}
