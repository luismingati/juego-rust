use bevy::prelude::*;

use crate::core::balance::Balance;
use crate::core::text::percent;
use crate::core::text::signed_percent;
use crate::economy::bounty::RoundGold;
use crate::meta::loadout::RunLoadout;
use crate::meta::omens::{Omen, OmenBalance};
use crate::meta::trial_hud_view::attach_trial_badge;
use crate::rounds::{RunPhase, WaveSchedule};
use crate::ui::hud::HudBadgeSlot;
use crate::ui::hud_note::{HudNote, PinnedNote};
use crate::ui::kit::{MUTED_CREAM, bold_text, set_display, set_text, text};
use crate::units::battle_cry::BattleStage;
use crate::units::exhaustion::Exhaustion;
use crate::units::tempo::{GoldRush, plain_wave_gold, rush_trigger, tide_cadence, tide_phase};

pub struct OmenHudViewPlugin;

impl Plugin for OmenHudViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                attach_omen_badge.after(attach_trial_badge),
                name_the_omen,
                note_the_tempo,
            )
                .chain(),
        );
        if std::env::var("JUEGO_SCREENSHOT").is_ok()
            && std::env::var("JUEGO_DEMO").as_deref() == Ok("omen-hud")
        {
            app.add_systems(Update, pin_the_rule.after(attach_omen_badge));
        }
    }
}

#[derive(Component)]
struct OmenBadge;

#[derive(Component)]
struct OmenName;

#[derive(Component)]
struct OmenNotice;

const NAME_SIZE: f32 = 18.0;
const NOTICE_SIZE: f32 = 14.0;

pub fn rule_note(omen: Omen, balance: &OmenBalance) -> HudNote {
    HudNote {
        title: format!("Presságio · {}", omen.name()),
        rule: omen.rule(balance),
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tempo {
    Planning { rush_trigger: u32 },
    Forming,
    Fighting { secs: f32, from_kills: u32 },
    Resting,
}

fn whole_secs(secs: f32) -> u32 {
    secs.max(0.0).ceil() as u32
}

pub fn omen_notice(omen: Omen, tempo: Tempo, rush: &GoldRush, balance: &OmenBalance) -> String {
    match (omen, tempo) {
        (Omen::Tide, Tempo::Fighting { secs, .. }) => {
            let phase = tide_phase(secs, balance.tide_secs);
            format!(
                "{} de cadência · {} s",
                signed_percent(tide_cadence(phase, balance)),
                whole_secs(phase.secs_left)
            )
        }
        (Omen::GoldRush, Tempo::Planning { rush_trigger }) => {
            format!("hoje, a cada {rush_trigger} de ouro")
        }
        (Omen::GoldRush, Tempo::Fighting { from_kills, .. }) => {
            let missing = format!("faltam {} de ouro", rush.missing(from_kills));
            match rush.secs_left > 0.0 {
                true => format!(
                    "{missing} · +{}% por {} s",
                    percent(balance.rush_cadence),
                    whole_secs(rush.secs_left)
                ),
                false => missing,
            }
        }
        _ => String::new(),
    }
}

fn attach_omen_badge(mut commands: Commands, slots: Query<Entity, Added<HudBadgeSlot>>) {
    for slot in &slots {
        commands
            .spawn((
                Name::new("OmenBadge"),
                OmenBadge,
                HudNote::default(),
                Node {
                    display: Display::None,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(8.0),
                    margin: UiRect::left(Val::Px(16.0)),
                    ..default()
                },
                ChildOf(slot),
            ))
            .with_children(|badge| {
                badge.spawn((OmenName, bold_text("", NAME_SIZE)));
                badge.spawn((OmenNotice, text("", NOTICE_SIZE, MUTED_CREAM)));
            });
    }
}

fn name_the_omen(
    loadout: Res<RunLoadout>,
    balance: Res<Balance>,
    badge: Single<(&mut Node, &mut HudNote), With<OmenBadge>>,
    mut name: Single<&mut Text, With<OmenName>>,
) {
    let (mut node, mut note) = badge.into_inner();
    set_display(&mut node, loadout.omen.is_some());
    if let Some(omen) = loadout.omen {
        set_text(&mut name, omen.name());
        note.set_if_neq(rule_note(omen, &balance.omens));
    }
}

fn note_the_tempo(
    phase: Res<State<RunPhase>>,
    stage: Res<BattleStage>,
    loadout: Res<RunLoadout>,
    balance: Res<Balance>,
    schedule: Res<WaveSchedule>,
    exhaustion: Res<Exhaustion>,
    gold: Res<RoundGold>,
    rush: Res<GoldRush>,
    mut notice: Single<&mut Text, With<OmenNotice>>,
) {
    let Some(omen) = loadout.omen else {
        return;
    };
    let tempo = match phase.get() {
        RunPhase::Planning => Tempo::Planning {
            rush_trigger: schedule.plan.as_ref().map_or(0, |plan| {
                rush_trigger(
                    plain_wave_gold(plan, &balance.waves),
                    balance.omens.rush_share,
                )
            }),
        },
        RunPhase::Battle if stage.is_forming() => Tempo::Forming,
        RunPhase::Battle => Tempo::Fighting {
            secs: exhaustion.fought_secs,
            from_kills: gold.from_kills,
        },
        _ => Tempo::Resting,
    };
    set_text(&mut notice, omen_notice(omen, tempo, &rush, &balance.omens));
}

fn pin_the_rule(mut commands: Commands, badge: Single<Entity, With<OmenBadge>>) {
    commands.entity(*badge).insert(PinnedNote);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn notice(omen: Omen, tempo: Tempo, rush: GoldRush) -> String {
        omen_notice(omen, tempo, &rush, &OmenBalance::default())
    }

    fn fighting(secs: f32, from_kills: u32) -> Tempo {
        Tempo::Fighting { secs, from_kills }
    }

    #[test]
    fn the_rule_panel_names_the_omen_and_brings_the_whole_rule() {
        let balance = OmenBalance::default();
        assert_eq!(
            rule_note(Omen::NoReturn, &balance),
            HudNote {
                title: "Presságio · Sem volta".to_string(),
                rule: Omen::NoReturn.rule(&balance),
            }
        );
    }

    #[test]
    fn the_tide_shows_its_phase_and_the_secs_to_the_turn() {
        let calm = GoldRush::default();
        let tide = |tempo| notice(Omen::Tide, tempo, calm);
        let balance = OmenBalance::default();
        let phase = |cadence, secs| format!("{} de cadência · {secs} s", signed_percent(cadence));
        assert_eq!(tide(fighting(3.5, 0)), phase(balance.high_tide_cadence, 7));
        assert_eq!(tide(fighting(12.0, 0)), phase(balance.low_tide_cadence, 8));
        for quiet in [
            Tempo::Planning { rush_trigger: 8 },
            Tempo::Forming,
            Tempo::Resting,
        ] {
            assert_eq!(tide(quiet), "");
        }
    }

    #[test]
    fn the_gold_rush_shows_the_value_of_the_day_and_what_is_missing() {
        let day = Tempo::Planning { rush_trigger: 12 };
        let calm = GoldRush::opening(12);
        let hot = GoldRush {
            secs_left: 4.2,
            ..calm
        };
        let rush = |tempo, state| notice(Omen::GoldRush, tempo, state);
        assert_eq!(rush(day, GoldRush::default()), "hoje, a cada 12 de ouro");
        assert_eq!(rush(fighting(5.0, 7), calm), "faltam 5 de ouro");
        assert_eq!(
            rush(fighting(5.0, 15), hot),
            format!(
                "faltam 9 de ouro · {} por 5 s",
                signed_percent(OmenBalance::default().rush_cadence)
            )
        );
        assert_eq!(rush(Tempo::Forming, calm), "");
    }

    #[test]
    fn the_other_omens_leave_the_notice_empty() {
        for omen in Omen::ALL {
            if !matches!(omen, Omen::Tide | Omen::GoldRush) {
                assert_eq!(notice(omen, fighting(5.0, 5), GoldRush::opening(3)), "");
            }
        }
    }
}
