use bevy::picking::hover::Hovered;
use bevy::prelude::*;

use crate::core::balance::Balance;
use crate::core::text::percent;
use crate::economy::bounty::RoundGold;
use crate::meta::loadout::RunLoadout;
use crate::meta::omens::{Omen, OmenBalance, signed_percent};
use crate::rounds::{RunPhase, WaveSchedule};
use crate::ui::hud::{HudBadgeSlot, TOP_BAR_HEIGHT};
use crate::ui::kit::{
    ALERT_INK, INK, MUTED_CREAM, Skin, bold_text, set_display, set_text, skin_image, text,
};
use crate::units::battle_cry::BattleStage;
use crate::units::exhaustion::Exhaustion;
use crate::units::tempo::{GoldRush, plain_wave_gold, rush_trigger, tide_cadence, tide_phase};

pub struct OmenHudViewPlugin;

impl Plugin for OmenHudViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                attach_omen_badge,
                name_the_omen,
                note_the_tempo,
                show_omen_rule,
            )
                .chain(),
        );
        if std::env::var("JUEGO_SCREENSHOT").is_ok()
            && std::env::var("JUEGO_DEMO").as_deref() == Ok("omen-hud")
        {
            app.add_systems(Update, open_the_rule.after(show_omen_rule));
        }
    }
}

#[derive(Component)]
struct OmenBadge;

#[derive(Component)]
struct OmenName;

#[derive(Component)]
struct OmenNotice;

#[derive(Component)]
struct OmenRule;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
enum RuleLine {
    Title,
    Rule,
}

const NAME_SIZE: f32 = 18.0;
const NOTICE_SIZE: f32 = 14.0;
const RULE_WIDTH: f32 = 300.0;
const RULE_TOP: f32 = TOP_BAR_HEIGHT - 12.0;

pub fn rule_lines(omen: Omen, balance: &OmenBalance) -> [String; 2] {
    [
        format!("{} · Presságio da run", omen.name()),
        omen.rule(balance),
    ]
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

fn attach_omen_badge(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    slots: Query<Entity, Added<HudBadgeSlot>>,
) {
    for slot in &slots {
        commands
            .spawn((
                Name::new("OmenBadge"),
                OmenBadge,
                Hovered::default(),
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
                badge
                    .spawn((
                        OmenRule,
                        Node {
                            display: Display::None,
                            position_type: PositionType::Absolute,
                            top: Val::Px(RULE_TOP),
                            left: Val::Px(0.0),
                            width: Val::Px(RULE_WIDTH),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(2.0),
                            padding: UiRect::axes(Val::Px(20.0), Val::Px(16.0)),
                            ..default()
                        },
                        skin_image(&asset_server, Skin::Paper),
                        GlobalZIndex(9),
                        Pickable::IGNORE,
                    ))
                    .with_children(|lines| {
                        lines.spawn((RuleLine::Title, text("", 15.0, ALERT_INK), Pickable::IGNORE));
                        lines.spawn((RuleLine::Rule, text("", 14.0, INK), Pickable::IGNORE));
                    });
            });
    }
}

fn name_the_omen(
    loadout: Res<RunLoadout>,
    balance: Res<Balance>,
    mut badge: Single<&mut Node, With<OmenBadge>>,
    mut name: Single<&mut Text, (With<OmenName>, Without<RuleLine>)>,
    mut lines: Query<(&RuleLine, &mut Text), Without<OmenName>>,
) {
    set_display(&mut badge, loadout.omen.is_some());
    let Some(omen) = loadout.omen else {
        return;
    };
    set_text(&mut name, omen.name());
    let [title, rule] = rule_lines(omen, &balance.omens);
    for (line, mut content) in &mut lines {
        let wanted = match line {
            RuleLine::Title => &title,
            RuleLine::Rule => &rule,
        };
        set_text(&mut content, wanted.as_str());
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

fn show_omen_rule(
    badge: Single<&Hovered, (With<OmenBadge>, Changed<Hovered>)>,
    mut rule: Single<&mut Node, With<OmenRule>>,
) {
    set_display(&mut rule, badge.get());
}

fn open_the_rule(mut rule: Single<&mut Node, With<OmenRule>>) {
    set_display(&mut rule, true);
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
            rule_lines(Omen::NoReturn, &balance),
            [
                "Sem volta · Presságio da run".to_string(),
                Omen::NoReturn.rule(&balance)
            ]
        );
    }

    #[test]
    fn the_tide_shows_its_phase_and_the_secs_to_the_turn() {
        let calm = GoldRush::default();
        let tide = |tempo| notice(Omen::Tide, tempo, calm);
        assert_eq!(tide(fighting(3.5, 0)), "+50% de cadência · 7 s");
        assert_eq!(tide(fighting(12.0, 0)), "−25% de cadência · 8 s");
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
            "faltam 9 de ouro · +100% por 5 s"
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
