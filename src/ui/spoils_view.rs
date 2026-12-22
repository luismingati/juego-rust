use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button};

use crate::board::Board;
use crate::board::view::level_label;
use crate::buildings::works::{Work, Works};
use crate::buildings::{Building, BuildingKind};
use crate::core::balance::Balance;
use crate::core::rng::GameRng;
use crate::core::text::percent;
use crate::economy::bounty::RoundGold;
use crate::meta::loadout::RunLoadout;
use crate::rounds::battle_report::{BattleReport, Fighter, ReportLine, report_lines};
use crate::rounds::enemy_choice::{
    ChooseFaction, EnemyChoice, FactionOption, FactionReward, offer_factions, reward_times,
};
use crate::rounds::traits::{PermanentTraits, WaveTraits};
use crate::rounds::waves::{WaveBalance, WavePreview, wave_preview};
use crate::rounds::{LeaveSpoils, RoundBalance, RoundState, RunPhase, begin_spoils};
use crate::ui::kit::{
    ALERT_INK, CREAM, INK, Icon, MUTED_INK, Skin, Tint, Tone, bold_text, centered_text, icon,
    kit_button, set_text, skin_image, text,
};
use crate::ui::pointer::BlocksWorldPointer;
use crate::ui::wave_preview::{
    HIDDEN_ENTRIES, empowerment_label, entry_label, faction_label, hidden_traits_label,
    hides_the_wave, spawn_trait_rows, unit_icon,
};
use crate::units::Faction;
use crate::units::combat::Health;

pub struct SpoilsViewPlugin;

impl Plugin for SpoilsViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(press_continue)
            .add_observer(press_faction_card)
            .add_systems(
                OnEnter(RunPhase::Spoils),
                show_spoils.after(begin_spoils).after(offer_factions),
            )
            .add_systems(OnExit(RunPhase::Spoils), hide_spoils)
            .add_systems(
                Update,
                (count_down_spoils, glow_hovered_cards).run_if(in_state(RunPhase::Spoils)),
            );
        if std::env::var("JUEGO_SCREENSHOT").is_ok()
            && matches!(
                std::env::var("JUEGO_DEMO").as_deref(),
                Ok("traits" | "blindfold")
            )
        {
            app.add_systems(Update, run_traits_demo);
        }
    }
}

#[derive(Component)]
struct SpoilsPanel;

#[derive(Component)]
struct ContinueButton;

#[derive(Component)]
struct CountdownLabel;

#[derive(Component, Clone, Copy)]
struct FactionCard(usize);

const RIBBON_SIZE: Vec2 = Vec2::new(360.0, 72.0);
const VALUE_INK: Color = Color::srgb(0.45, 0.22, 0.08);
const LINE_SIZE: f32 = 19.0;
const TITLE_SIZE: f32 = 15.0;
const COLUMN_WIDTH: f32 = 250.0;
const CARD_SIZE: Vec2 = Vec2::new(250.0, 200.0);
const ENEMY_ICON: f32 = 34.0;
const HOVER_GLOW: Color = Color::srgb(1.0, 0.86, 0.35);

pub fn spoils_lines(gold: &RoundGold) -> Vec<(&'static str, String)> {
    let gain = |amount: u32| format!("+{amount}");
    let mut lines = vec![("Renda", gain(gold.income))];
    if gold.market > 0 {
        lines.push(("Mercado", gain(gold.market)));
    }
    lines.push(("Abates", gain(gold.from_kills)));
    lines.push(("Juros", gain(gold.interest)));
    if gold.reward > 0 {
        lines.push(("Prêmio", gain(gold.reward)));
    }
    lines.push(("Total", format!("+{} ouro", gold.total())));
    lines
}

pub fn leak_line(leak: f32) -> Option<String> {
    (leak > 0.0).then(|| format!("Vazamento: o castelo perdeu {}", leak.round() as u32))
}

pub fn countdown_label(secs_left: f32) -> String {
    format!(
        "Espaço também continua · {}s",
        secs_left.max(0.0).ceil() as u32
    )
}

pub fn report_row(line: &ReportLine) -> [String; 3] {
    let name = match line.fighter {
        Fighter::Castle => BuildingKind::Castle.name().to_string(),
        Fighter::Construction(construction) => match level_label(construction.level) {
            Some(level) => format!("{} {level}", construction.kind.name()),
            None => construction.kind.name().to_string(),
        },
    };
    [
        name,
        format!("{}", line.tally.damage.round() as u32),
        line.tally.kills.to_string(),
    ]
}

pub fn enemy_title(next_round: u32, awaiting: bool) -> String {
    if awaiting {
        format!("Escolha o inimigo do dia {next_round}")
    } else {
        format!("Dia {next_round}: inimigo fixo")
    }
}

pub fn reward_label(reward: FactionReward, times: u32, balance: &RoundBalance) -> Option<String> {
    let prize = match reward {
        FactionReward::Gold(amount) => {
            format!("+{} ouro no Espólio", amount.saturating_mul(times))
        }
        FactionReward::RareCard if times > 1 => {
            format!("{times} cartas raras na próxima Mão")
        }
        FactionReward::RareCard => "carta rara na próxima Mão".to_string(),
        FactionReward::CastleRepair => format!(
            "reparo de {}% do castelo",
            percent(balance.reward_repair_fraction * times as f32).min(100)
        ),
        FactionReward::FreeDecree if times > 1 => {
            format!("{times} Decretos aleatórios grátis")
        }
        FactionReward::FreeDecree => "Decreto aleatório grátis".to_string(),
        FactionReward::FreeExpansion if times > 1 => {
            format!("Expandir território {times} vezes, grátis")
        }
        FactionReward::FreeExpansion => "Expandir território grátis".to_string(),
        FactionReward::Nothing => return None,
    };
    Some(format!("Prêmio: {prize}"))
}

pub fn reward_icon(reward: FactionReward) -> Icon {
    match reward {
        FactionReward::Gold(_) | FactionReward::Nothing => Icon::Gold,
        FactionReward::CastleRepair => Icon::Shield,
        FactionReward::FreeExpansion => Icon::Gear,
        FactionReward::RareCard | FactionReward::FreeDecree => Icon::Info,
    }
}

pub fn faction_tint(faction: Faction) -> Tint {
    match faction {
        Faction::Blue => Tint::Blue,
        Faction::Red => Tint::Red,
        Faction::Yellow => Tint::Yellow,
        Faction::Purple => Tint::Purple,
        Faction::Black => Tint::Black,
    }
}

pub fn permanents_only_label(
    traits: &WaveTraits,
    permanent: &PermanentTraits,
) -> Option<&'static str> {
    (traits.is_empty() && !permanent.is_empty()).then_some("Só os permanentes")
}

struct Offer {
    index: Option<usize>,
    preview: WavePreview,
    reward: FactionReward,
}

fn offers(choice: &EnemyChoice, next_round: u32, waves: &WaveBalance) -> Vec<Offer> {
    let offer = |index: Option<usize>, option: &FactionOption| Offer {
        index,
        preview: wave_preview(&option.plan(waves)),
        reward: option.reward,
    };
    if choice.awaiting() {
        return choice
            .options
            .iter()
            .enumerate()
            .map(|(index, option)| offer(Some(index), option))
            .collect();
    }
    choice
        .chosen_for(next_round)
        .map(|option| offer(None, &option))
        .into_iter()
        .collect()
}

#[derive(bevy::ecs::system::SystemParam)]
struct SpoilsData<'w> {
    balance: Res<'w, Balance>,
    loadout: Res<'w, RunLoadout>,
    gold: Res<'w, RoundGold>,
    round: Res<'w, RoundState>,
    board: Res<'w, Board>,
    report: Res<'w, BattleReport>,
    works: Res<'w, Works>,
    choice: Res<'w, EnemyChoice>,
    permanent: Res<'w, PermanentTraits>,
}

fn show_spoils(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    data: SpoilsData,
) {
    let lines = spoils_lines(&data.gold);
    let leak = leak_line(data.round.last_leak);
    let rows: Vec<[String; 3]> =
        report_lines(&data.board, &data.report, data.works.has(Work::Keep))
            .iter()
            .map(report_row)
            .collect();
    let next_round = data.round.round + 1;
    let waves = data
        .loadout
        .crest_rules(&data.balance)
        .waves(&data.balance.waves);
    let offers = offers(&data.choice, next_round, &waves);
    let awaiting = data.choice.awaiting();
    commands
        .spawn((
            Name::new("SpoilsPanel"),
            SpoilsPanel,
            BlocksWorldPointer,
            Hovered::default(),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                top: Val::Px(0.0),
                bottom: Val::Px(0.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
            GlobalZIndex(5),
        ))
        .with_children(|screen| {
            screen
                .spawn((
                    Node {
                        width: Val::Px(RIBBON_SIZE.x),
                        height: Val::Px(RIBBON_SIZE.y),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        padding: UiRect::bottom(Val::Px(10.0)),
                        margin: UiRect::bottom(Val::Px(-12.0)),
                        ..default()
                    },
                    skin_image(&asset_server, Skin::Ribbon(Tint::Yellow)),
                    GlobalZIndex(6),
                ))
                .with_child(bold_text("Espólio", 32.0));
            screen
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(10.0),
                        padding: UiRect::new(
                            Val::Px(44.0),
                            Val::Px(44.0),
                            Val::Px(34.0),
                            Val::Px(28.0),
                        ),
                        ..default()
                    },
                    skin_image(&asset_server, Skin::Paper),
                ))
                .with_children(|panel| {
                    panel
                        .spawn(Node {
                            column_gap: Val::Px(40.0),
                            align_items: AlignItems::FlexStart,
                            ..default()
                        })
                        .with_children(|columns| {
                            spawn_gold_column(columns, &lines, leak.as_deref());
                            spawn_report_column(columns, &rows);
                        });
                    panel.spawn(text(
                        enemy_title(next_round, awaiting),
                        TITLE_SIZE,
                        ALERT_INK,
                    ));
                    panel
                        .spawn(Node {
                            column_gap: Val::Px(24.0),
                            margin: UiRect::top(Val::Px(12.0)),
                            ..default()
                        })
                        .with_children(|cards| {
                            for offer in &offers {
                                spawn_faction_card(
                                    cards,
                                    &asset_server,
                                    &mut layouts,
                                    &data.balance,
                                    &data.permanent,
                                    &data.loadout,
                                    offer,
                                );
                            }
                        });
                    if !awaiting {
                        spawn_continue(panel, &asset_server);
                    }
                });
        });
}

fn spawn_gold_column(
    parent: &mut ChildSpawnerCommands,
    lines: &[(&'static str, String)],
    leak: Option<&str>,
) {
    parent
        .spawn(Node {
            width: Val::Px(COLUMN_WIDTH),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(4.0),
            ..default()
        })
        .with_children(|column| {
            column.spawn(text("OURO DO DIA", TITLE_SIZE, ALERT_INK));
            for (label, value) in lines {
                column
                    .spawn(Node {
                        justify_content: JustifyContent::SpaceBetween,
                        ..default()
                    })
                    .with_children(|row| {
                        let ink = if *label == "Total" { INK } else { MUTED_INK };
                        row.spawn(text(*label, LINE_SIZE, ink));
                        row.spawn(text(value.clone(), LINE_SIZE, VALUE_INK));
                    });
            }
            if let Some(leak) = leak {
                column.spawn(text(leak, 15.0, ALERT_INK));
            }
        });
}

fn spawn_report_column(parent: &mut ChildSpawnerCommands, rows: &[[String; 3]]) {
    parent
        .spawn(Node {
            width: Val::Px(COLUMN_WIDTH + 40.0),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(4.0),
            ..default()
        })
        .with_children(|column| {
            column.spawn(text("RELATÓRIO DA BATALHA", TITLE_SIZE, ALERT_INK));
            spawn_report_row(
                column,
                &["Construção".into(), "Dano".into(), "Abates".into()],
                MUTED_INK,
            );
            if rows.is_empty() {
                column.spawn(text("Nenhuma construção lutou", 16.0, MUTED_INK));
            }
            for row in rows {
                spawn_report_row(column, row, INK);
            }
        });
}

fn spawn_report_row(parent: &mut ChildSpawnerCommands, cells: &[String; 3], ink: Color) {
    parent
        .spawn(Node {
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|row| {
            let widths = [150.0, 70.0, 70.0];
            for (cell, width) in cells.iter().zip(widths) {
                row.spawn((
                    Node {
                        width: Val::Px(width),
                        ..default()
                    },
                    children![text(cell.clone(), 17.0, ink)],
                ));
            }
        });
}

fn spawn_faction_card(
    parent: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    layouts: &mut Assets<TextureAtlasLayout>,
    balance: &Balance,
    permanent: &PermanentTraits,
    loadout: &RunLoadout,
    offer: &Offer,
) {
    let mut card = parent.spawn((
        Node {
            width: Val::Px(CARD_SIZE.x),
            min_height: Val::Px(CARD_SIZE.y),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: Val::Px(2.0),
            padding: UiRect::new(Val::Px(18.0), Val::Px(18.0), Val::Px(0.0), Val::Px(18.0)),
            ..default()
        },
        skin_image(asset_server, Skin::SpecialPaper),
        BoxShadow::default(),
    ));
    if let Some(index) = offer.index {
        card.insert((Button, Hovered::default(), FactionCard(index)));
    }
    let preview = &offer.preview;
    let hidden = hides_the_wave(loadout);
    card.with_children(|body| {
        body.spawn((
            Node {
                width: Val::Px(CARD_SIZE.x - 6.0),
                height: Val::Px(44.0),
                margin: UiRect::top(Val::Px(-16.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                padding: UiRect::bottom(Val::Px(8.0)),
                flex_shrink: 0.0,
                ..default()
            },
            skin_image(asset_server, Skin::Ribbon(faction_tint(preview.faction))),
            Pickable::IGNORE,
        ))
        .with_child(bold_text(faction_label(preview.faction), 17.0));
        if hidden {
            body.spawn((text(HIDDEN_ENTRIES, 15.0, CREAM), Pickable::IGNORE));
        }
        for entry in preview.entries.iter().filter(|_| !hidden) {
            body.spawn((
                Node {
                    width: Val::Percent(100.0),
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(6.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|row| {
                row.spawn((
                    unit_icon(
                        asset_server,
                        layouts,
                        &balance.looks.appearance(entry.spec, preview.faction),
                    ),
                    Node {
                        width: Val::Px(ENEMY_ICON),
                        height: Val::Px(ENEMY_ICON),
                        flex_shrink: 0.0,
                        ..default()
                    },
                    Pickable::IGNORE,
                ));
                row.spawn((text(entry_label(entry), 15.0, CREAM), Pickable::IGNORE));
            });
        }
        if let Some(label) = empowerment_label(preview.empowerment) {
            body.spawn((text(label, 13.0, REWARD_INK), Pickable::IGNORE));
        }
        if hidden {
            if let Some(label) = hidden_traits_label(preview.traits) {
                body.spawn((text(label, 15.0, REWARD_INK), Pickable::IGNORE));
            }
        } else {
            spawn_trait_rows(
                body,
                asset_server,
                preview.traits,
                &balance.traits,
                REWARD_INK,
                CREAM,
            );
        }
        if let Some(label) = permanents_only_label(&preview.traits, permanent) {
            body.spawn((
                text(label, 15.0, REWARD_INK),
                Node {
                    width: Val::Percent(100.0),
                    margin: UiRect::top(Val::Px(4.0)),
                    ..default()
                },
                Pickable::IGNORE,
            ));
        }
        if let Some(reward) = reward_label(
            offer.reward,
            reward_times(loadout, &balance.omens),
            &balance.rounds,
        ) {
            body.spawn((
                Node {
                    margin: UiRect::top(Val::Auto),
                    padding: UiRect::top(Val::Px(6.0)),
                    column_gap: Val::Px(4.0),
                    align_items: AlignItems::Center,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|footer| {
                footer.spawn((
                    icon(asset_server, reward_icon(offer.reward), 22.0),
                    Pickable::IGNORE,
                ));
                footer.spawn((
                    text(reward, 13.0, REWARD_INK),
                    Node {
                        max_width: Val::Px(REWARD_TEXT_WIDTH),
                        ..default()
                    },
                    Pickable::IGNORE,
                ));
            });
        }
    });
}

const REWARD_TEXT_WIDTH: f32 = CARD_SIZE.x - 66.0;
const REWARD_INK: Color = Color::srgb(1.0, 0.86, 0.35);

fn spawn_continue(parent: &mut ChildSpawnerCommands, asset_server: &AssetServer) {
    parent
        .spawn((
            ContinueButton,
            kit_button(asset_server, Tone::Blue),
            Node {
                min_width: Val::Px(200.0),
                height: Val::Px(58.0),
                padding: UiRect::new(Val::Px(24.0), Val::Px(24.0), Val::Px(0.0), Val::Px(6.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
        ))
        .with_child(text("Continuar", 22.0, CREAM));
    parent.spawn((CountdownLabel, centered_text("", 14.0, INK)));
}

fn hide_spoils(mut commands: Commands, panels: Query<Entity, With<SpoilsPanel>>) {
    for panel in &panels {
        commands.entity(panel).despawn();
    }
}

fn count_down_spoils(round: Res<RoundState>, mut labels: Query<&mut Text, With<CountdownLabel>>) {
    for mut label in &mut labels {
        set_text(&mut label, countdown_label(round.spoils_left));
    }
}

fn glow_hovered_cards(mut cards: Query<(&Hovered, &mut BoxShadow), With<FactionCard>>) {
    for (hovered, mut shadow) in &mut cards {
        let wanted = if hovered.get() {
            BoxShadow::new(
                HOVER_GLOW,
                Val::ZERO,
                Val::ZERO,
                Val::Px(4.0),
                Val::Px(14.0),
            )
        } else {
            BoxShadow::default()
        };
        if *shadow != wanted {
            *shadow = wanted;
        }
    }
}

fn press_continue(
    activate: On<Activate>,
    buttons: Query<(), With<ContinueButton>>,
    mut leave: MessageWriter<LeaveSpoils>,
) {
    if buttons.contains(activate.event().entity) {
        leave.write(LeaveSpoils);
    }
}

fn press_faction_card(
    activate: On<Activate>,
    cards: Query<&FactionCard>,
    mut choose: MessageWriter<ChooseFaction>,
) {
    if let Ok(card) = cards.get(activate.event().entity) {
        choose.write(ChooseFaction { option: card.0 });
    }
}

const DEMO_FRAME: u32 = 30;
const DEMO_ROUND_WON: u32 = 10;
const DEMO_SEED: u64 = 1;
const DEMO_CASTLE_HEALTH: f32 = 0.6;

fn run_traits_demo(
    mut frame: Local<u32>,
    mut round: ResMut<RoundState>,
    mut rng: ResMut<GameRng>,
    mut buildings: Query<(&Building, &mut Health)>,
    mut next: ResMut<NextState<RunPhase>>,
) {
    *frame += 1;
    if *frame != DEMO_FRAME {
        return;
    }
    round.round = DEMO_ROUND_WON;
    *rng = GameRng::seeded(DEMO_SEED);
    for (building, mut health) in &mut buildings {
        if building.kind == BuildingKind::Castle {
            health.current = health.max * DEMO_CASTLE_HEALTH;
        }
    }
    next.set(RunPhase::Spoils);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::{Construction, ConstructionKind, Lot};
    use crate::rounds::battle_report::{ReportSource, Tally};
    use crate::rounds::traits::WaveTrait;

    #[test]
    fn spoils_show_gold_by_source_and_total() {
        let gold = RoundGold {
            income: 40,
            market: 0,
            from_kills: 12,
            interest: 3,
            reward: 0,
            ..default()
        };
        assert_eq!(
            spoils_lines(&gold),
            vec![
                ("Renda", "+40".to_string()),
                ("Abates", "+12".to_string()),
                ("Juros", "+3".to_string()),
                ("Total", "+55 ouro".to_string()),
            ]
        );
    }

    #[test]
    fn market_and_reward_lines_show_only_when_they_paid() {
        let gold = RoundGold {
            income: 40,
            market: 30,
            from_kills: 12,
            interest: 5,
            reward: 24,
            ..default()
        };
        let labels: Vec<&str> = spoils_lines(&gold).iter().map(|(l, _)| *l).collect();
        assert_eq!(
            labels,
            vec!["Renda", "Mercado", "Abates", "Juros", "Prêmio", "Total"]
        );
        assert_eq!(spoils_lines(&gold)[5].1, "+111 ouro");
    }

    #[test]
    fn report_row_names_the_level_and_rounds_the_damage() {
        let line = ReportLine {
            source: Lot::new(0, 0).into(),
            fighter: Fighter::Construction(Construction::at_level(ConstructionKind::Archery, 2)),
            tally: Tally {
                damage: 123.6,
                kills: 4,
            },
        };
        assert_eq!(
            report_row(&line),
            [
                "Arquearia II".to_string(),
                "124".to_string(),
                "4".to_string()
            ]
        );
        let castle = ReportLine {
            source: ReportSource::Castle,
            fighter: Fighter::Castle,
            ..line
        };
        assert_eq!(report_row(&castle)[0], "Castelo");
    }

    #[test]
    fn enemy_title_names_the_next_day() {
        assert_eq!(enemy_title(4, true), "Escolha o inimigo do dia 4");
        assert_eq!(enemy_title(5, false), "Dia 5: inimigo fixo");
    }

    #[test]
    fn reward_labels_say_what_each_option_pays() {
        let balance = RoundBalance {
            reward_repair_fraction: 0.4,
            ..RoundBalance::default()
        };
        let label = |reward| reward_label(reward, 1, &balance);
        assert_eq!(
            label(FactionReward::Gold(24)).as_deref(),
            Some("Prêmio: +24 ouro no Espólio")
        );
        assert_eq!(
            label(FactionReward::RareCard).as_deref(),
            Some("Prêmio: carta rara na próxima Mão")
        );
        assert_eq!(
            label(FactionReward::CastleRepair).as_deref(),
            Some("Prêmio: reparo de 40% do castelo")
        );
        assert_eq!(
            label(FactionReward::FreeDecree).as_deref(),
            Some("Prêmio: Decreto aleatório grátis")
        );
        assert_eq!(
            label(FactionReward::FreeExpansion).as_deref(),
            Some("Prêmio: Expandir território grátis")
        );
        assert_eq!(label(FactionReward::Nothing), None);
    }

    #[test]
    fn a_doubled_reward_is_shown_already_doubled() {
        let balance = RoundBalance {
            reward_repair_fraction: 0.4,
            ..RoundBalance::default()
        };
        let labels = [
            FactionReward::Gold(24),
            FactionReward::RareCard,
            FactionReward::CastleRepair,
            FactionReward::FreeDecree,
            FactionReward::FreeExpansion,
        ]
        .map(|reward| reward_label(reward, 2, &balance).unwrap());
        assert_eq!(
            labels,
            [
                "Prêmio: +48 ouro no Espólio",
                "Prêmio: 2 cartas raras na próxima Mão",
                "Prêmio: reparo de 80% do castelo",
                "Prêmio: 2 Decretos aleatórios grátis",
                "Prêmio: Expandir território 2 vezes, grátis"
            ]
        );
    }

    #[test]
    fn the_option_without_traits_says_when_the_permanents_still_apply() {
        let swift = WaveTraits::one(WaveTrait::Swift);
        let mut permanent = PermanentTraits::NONE;
        assert_eq!(permanents_only_label(&WaveTraits::NONE, &permanent), None);
        permanent.add(WaveTrait::Profane);
        assert_eq!(
            permanents_only_label(&WaveTraits::NONE, &permanent),
            Some("Só os permanentes")
        );
        assert_eq!(permanents_only_label(&swift, &permanent), None);
    }

    #[test]
    fn leak_line_only_when_the_castle_was_hit() {
        assert_eq!(leak_line(0.0), None);
        assert_eq!(
            leak_line(149.6).as_deref(),
            Some("Vazamento: o castelo perdeu 150")
        );
    }

    #[test]
    fn countdown_rounds_up_the_seconds_left() {
        assert_eq!(countdown_label(4.2), "Espaço também continua · 5s");
        assert_eq!(countdown_label(-1.0), "Espaço também continua · 0s");
    }
}
