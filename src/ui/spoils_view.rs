use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button};

use crate::board::Board;
use crate::buildings::works::{Work, Works};
use crate::core::balance::Balance;
use crate::core::text::percent;
use crate::economy::bounty::RoundGold;
use crate::meta::loadout::RunLoadout;
use crate::rounds::battle_report::{BattleReport, report_lines};
use crate::rounds::enemy_choice::{
    ChooseFaction, EnemyChoice, FactionOption, FactionReward, offer_factions, reward_times,
};
use crate::rounds::traits::{PermanentTraits, WaveTraits};
use crate::rounds::waves::{PreviewEntry, WaveBalance, WaveKind, WavePreview, wave_preview};
use crate::rounds::{LeaveSpoils, RoundBalance, RoundState, RunPhase, begin_spoils};
use crate::ui::kit::{
    CREAM, Icon, SHADE, Skin, Tint, Tone, bold_text, icon, kit_button, set_text, skin_image, text,
};
use crate::ui::pointer::BlocksWorldPointer;
use crate::ui::spoils_demo::SpoilsDemoPlugin;
use crate::ui::spoils_drawer::{
    BELOW_BAR, SpoilsDrawerPlugin, leak_line, spawn_drawer, spawn_result_bar,
};
use crate::ui::wave_preview::{
    HIDDEN_ENTRIES, TraitRowStyle, empowerment_label, entry_label, faction_label,
    hidden_traits_label, hides_the_wave, spawn_trait_rows, unit_icon,
};
use crate::units::Faction;

pub struct SpoilsViewPlugin;

impl Plugin for SpoilsViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((SpoilsDrawerPlugin, SpoilsDemoPlugin))
            .add_observer(press_continue)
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

const CARD_SIZE: Vec2 = Vec2::new(396.0, 540.0);
const FIXED_CARD_HEIGHT: f32 = 380.0;
const CARD_GAP: f32 = 22.0;
const ENEMY_ICON: f32 = 40.0;
const HOVER_GLOW: Color = Color::srgb(1.0, 0.86, 0.35);

pub fn countdown_label(secs_left: f32) -> String {
    format!(
        "Espaço também continua · {}s",
        secs_left.max(0.0).ceil() as u32
    )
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

pub fn fixed_reward_label(kind: WaveKind) -> Option<&'static str> {
    kind.has_fixed_faction()
        .then_some("Prêmio: 1 Decreto entre 3")
}

pub fn reward_icon(reward: FactionReward) -> Icon {
    match reward {
        FactionReward::Gold(_) => Icon::Gold,
        FactionReward::CastleRepair => Icon::Shield,
        FactionReward::FreeExpansion => Icon::Gear,
        FactionReward::RareCard | FactionReward::FreeDecree | FactionReward::Nothing => Icon::Info,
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

pub fn no_traits_label(traits: &WaveTraits, permanent: &PermanentTraits) -> Option<&'static str> {
    match (traits.is_empty(), permanent.is_empty()) {
        (false, _) => None,
        (true, true) => Some("Sem Traço"),
        (true, false) => Some("Sem Traço\nSó os permanentes"),
    }
}

struct Offer {
    index: Option<usize>,
    preview: WavePreview,
    prize: Option<String>,
    prize_icon: Icon,
}

fn offers(
    choice: &EnemyChoice,
    next_round: u32,
    waves: &WaveBalance,
    rounds: &RoundBalance,
    times: u32,
) -> Vec<Offer> {
    let offer = |index: Option<usize>, option: &FactionOption| Offer {
        index,
        preview: wave_preview(&option.plan(waves)),
        prize: reward_label(option.reward, times, rounds)
            .or(fixed_reward_label(option.calendar.kind).map(str::to_string)),
        prize_icon: reward_icon(option.reward),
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
    let leak = leak_line(data.round.last_leak);
    let lines = report_lines(&data.board, &data.report, data.works.has(Work::Keep));
    let next_round = data.round.round + 1;
    let waves = data
        .loadout
        .crest_rules(&data.balance)
        .waves(&data.balance.waves);
    let offers = offers(
        &data.choice,
        next_round,
        &waves,
        &data.balance.rounds,
        reward_times(&data.loadout, &data.balance.omens),
    );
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
                align_items: AlignItems::Center,
                padding: UiRect::top(Val::Px(BELOW_BAR)),
                ..default()
            },
            BackgroundColor(SHADE),
            GlobalZIndex(5),
        ))
        .with_children(|screen| {
            spawn_result_bar(screen, &asset_server, &data.gold, &lines, leak.as_deref());
            screen.spawn(bold_text(enemy_title(next_round, awaiting), 28.0));
            screen
                .spawn(Node {
                    column_gap: Val::Px(CARD_GAP),
                    margin: UiRect::top(Val::Px(30.0)),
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
                spawn_continue(screen, &asset_server);
            }
            spawn_drawer(screen, &asset_server, &data.gold, &lines, leak.as_deref());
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
    let height = if offer.index.is_some() {
        CARD_SIZE.y
    } else {
        FIXED_CARD_HEIGHT
    };
    let mut card = parent.spawn((
        Node {
            width: Val::Px(CARD_SIZE.x),
            min_height: Val::Px(height),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: Val::Px(6.0),
            padding: UiRect::new(Val::Px(26.0), Val::Px(26.0), Val::Px(0.0), Val::Px(22.0)),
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
                height: Val::Px(56.0),
                margin: UiRect::top(Val::Px(-18.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                padding: UiRect::bottom(Val::Px(8.0)),
                flex_shrink: 0.0,
                ..default()
            },
            skin_image(asset_server, Skin::Ribbon(faction_tint(preview.faction))),
            Pickable::IGNORE,
        ))
        .with_child(bold_text(faction_label(preview.faction), 22.0));
        if hidden {
            body.spawn((text(HIDDEN_ENTRIES, 17.0, CREAM), Pickable::IGNORE));
        }
        body.spawn((
            Node {
                width: Val::Percent(100.0),
                flex_wrap: FlexWrap::Wrap,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|army| {
            for entry in preview.entries.iter().filter(|_| !hidden) {
                spawn_army_entry(army, asset_server, layouts, balance, preview.faction, entry);
            }
        });
        if let Some(label) = empowerment_label(preview.empowerment) {
            body.spawn((text(label, 16.0, REWARD_INK), Pickable::IGNORE));
        }
        if hidden {
            if let Some(label) = hidden_traits_label(preview.traits) {
                body.spawn((text(label, 17.0, REWARD_INK), Pickable::IGNORE));
            }
        } else {
            spawn_trait_rows(
                body,
                asset_server,
                preview.traits,
                &balance.traits,
                CARD_TRAITS,
            );
        }
        if let Some(label) = no_traits_label(&preview.traits, permanent) {
            body.spawn((
                text(label, 17.0, REWARD_INK),
                Node {
                    width: match hidden {
                        true => Val::Auto,
                        false => Val::Percent(100.0),
                    },
                    margin: UiRect::top(Val::Px(4.0)),
                    ..default()
                },
                Pickable::IGNORE,
            ));
        }
        if let Some(prize) = &offer.prize {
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
                footer.spawn((icon(asset_server, offer.prize_icon, 28.0), Pickable::IGNORE));
                footer.spawn((
                    text(prize.clone(), 17.0, REWARD_INK),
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

const REWARD_TEXT_WIDTH: f32 = CARD_SIZE.x - 90.0;
const REWARD_INK: Color = Color::srgb(1.0, 0.86, 0.35);
const CARD_TRAITS: TraitRowStyle = TraitRowStyle {
    name_ink: REWARD_INK,
    rule_ink: CREAM,
    name_size: 17.0,
    rule_size: 15.0,
};

fn spawn_army_entry(
    army: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    layouts: &mut Assets<TextureAtlasLayout>,
    balance: &Balance,
    faction: Faction,
    entry: &PreviewEntry,
) {
    army.spawn((
        Node {
            width: Val::Percent(50.0),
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
                &balance.looks.appearance(entry.spec, faction),
            ),
            Node {
                width: Val::Px(ENEMY_ICON),
                height: Val::Px(ENEMY_ICON),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ));
        row.spawn((text(entry_label(entry), 17.0, CREAM), Pickable::IGNORE));
    });
}

fn spawn_continue(parent: &mut ChildSpawnerCommands, asset_server: &AssetServer) {
    parent
        .spawn((
            ContinueButton,
            kit_button(asset_server, Tone::Blue),
            Node {
                min_width: Val::Px(200.0),
                height: Val::Px(58.0),
                margin: UiRect::vertical(Val::Px(12.0)),
                padding: UiRect::new(Val::Px(24.0), Val::Px(24.0), Val::Px(0.0), Val::Px(6.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
        ))
        .with_child(text("Continuar", 22.0, CREAM));
    parent.spawn((CountdownLabel, bold_text("", 15.0)));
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rounds::traits::WaveTrait;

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
        assert_eq!(
            no_traits_label(&WaveTraits::NONE, &permanent),
            Some("Sem Traço")
        );
        permanent.add(WaveTrait::Profane);
        assert_eq!(
            no_traits_label(&WaveTraits::NONE, &permanent),
            Some("Sem Traço\nSó os permanentes")
        );
        assert_eq!(no_traits_label(&swift, &permanent), None);
    }

    #[test]
    fn a_fixed_enemy_pays_a_decree() {
        assert_eq!(
            fixed_reward_label(WaveKind::Elite),
            Some("Prêmio: 1 Decreto entre 3")
        );
        assert_eq!(fixed_reward_label(WaveKind::Normal), None);
    }

    #[test]
    fn countdown_rounds_up_the_seconds_left() {
        assert_eq!(countdown_label(4.2), "Espaço também continua · 5s");
        assert_eq!(countdown_label(-1.0), "Espaço também continua · 0s");
    }
}
