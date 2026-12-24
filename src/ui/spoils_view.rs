use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button};

use crate::board::Board;
use crate::board::plan_outline::FUSION_LABEL;
use crate::board::scorched::{ScorchedEarth, scorch_the_strongest};
use crate::buildings::works::{Work, Works};
use crate::cards::card_text::power_text;
use crate::cards::decree_choice::DECREE_OPTIONS;
use crate::cards::effects::PlayerCards;
use crate::cards::faction::{
    FactionCardBalance, FactionCards, ShownCard, chance_label, faction_chance, shown_set,
};
use crate::cards::fusions::{FusionHint, FusionSight};
use crate::cards::run_rules::{RunRules, run_rules};
use crate::cards::{CardCollection, CardId, Rarity};
use crate::core::balance::Balance;
use crate::core::text::percent;
use crate::economy::bounty::RoundGold;
use crate::meta::loadout::RunLoadout;
use crate::rounds::battle_report::{BattleReport, report_lines};
use crate::rounds::calendar::BossHistory;
use crate::rounds::embargo::{EmbargoNotice, Embargoes};
use crate::rounds::enemy_choice::{
    ChooseFaction, EnemyChoice, FactionOption, FactionReward, War, offer_factions, reward_times,
};
use crate::rounds::prizes::day_prize;
use crate::rounds::traits::{PermanentTraits, TraitBalance, WaveTraits};
use crate::rounds::waves::{WaveBalance, WaveKind, WavePreview, wave_preview};
use crate::rounds::{LeaveSpoils, RoundBalance, RoundState, RunPhase, begin_spoils};
use crate::ui::hand_view::{card_glows, fusion_note, glows_shadow, rarity_glow};
use crate::ui::kit::{
    CREAM, Icon, SHADE, Skin, Tint, Tone, bold_text, icon, kit_button, set_text, skin_image, text,
};
use crate::ui::pointer::BlocksWorldPointer;
use crate::ui::spoils_demo::{SpoilsDemoPlugin, stage_offers};
use crate::ui::spoils_drawer::{
    BELOW_BAR, SpoilsDrawerPlugin, leak_line, spawn_drawer, spawn_result_bar,
};
use crate::ui::wave_preview::{
    HIDDEN_ENTRIES, RuleRow, TraitRowStyle, army_rows, embargo_row, empowerment_label,
    faction_label, hidden_traits_label, hides_the_wave, spawn_rule_row, trait_row, unit_icon,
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
                show_spoils
                    .after(begin_spoils)
                    .after(offer_factions)
                    .after(scorch_the_strongest)
                    .after(stage_offers),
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
            format!("+{} de ouro no Espólio", amount.saturating_mul(times))
        }
        FactionReward::RareCard if times > 1 => {
            format!("{times} cartas raras na próxima Mão")
        }
        FactionReward::RareCard => "carta Rara na próxima Mão".to_string(),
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

pub fn fixed_reward_label(kind: WaveKind, reigning: bool, rules: &RunRules) -> Option<String> {
    let prize = day_prize(kind, reigning)?;
    let ark = if prize.ark { " · Arca" } else { "" };
    Some(match rules.decrees_open {
        true => format!("Prêmio: 1 Decreto entre {DECREE_OPTIONS}{ark}"),
        false => format!("Prêmio: carta Rara na próxima Mão{ark}"),
    })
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

pub fn war_label(war: War) -> String {
    match war.extra_traits {
        0 => "Guerra".to_string(),
        traits => format!("Guerra: +{traits} Traço"),
    }
}

struct Offer {
    index: Option<usize>,
    preview: WavePreview,
    rules: Vec<RuleRow>,
    no_traits: Option<&'static str>,
    prize: Option<String>,
    prize_icon: Icon,
    set: Option<OfferedSet>,
    war: Option<String>,
}

struct OfferedSet {
    chance: Option<f32>,
    cards: Vec<ShownCard>,
}

pub fn faction_set_title(chance: Option<f32>) -> String {
    let label = chance.map_or("nenhuma".to_string(), chance_label);
    format!("Carta da Facção: {label}")
}

pub fn set_card_name(shown: ShownCard) -> String {
    let name = shown.id.def().name;
    match (shown.barred, shown.offered) {
        (Some(rule), _) => format!("{name} ({rule}): "),
        (None, true) => format!("{name} (já saiu): "),
        (None, false) => format!("{name}: "),
    }
}

pub fn rarity_ink(rarity: Rarity) -> Color {
    rarity_glow(rarity).map_or(Color::WHITE, |(color, _)| color.with_alpha(1.0))
}

struct NextDay<'a> {
    round: u32,
    hidden: bool,
    reward_times: u32,
    reigning: bool,
    notice: Option<EmbargoNotice>,
    permanent: &'a PermanentTraits,
    waves: &'a WaveBalance,
    rounds: &'a RoundBalance,
    traits: &'a TraitBalance,
    faction_cards: &'a FactionCards,
    faction_odds: &'a FactionCardBalance,
    rules: &'a RunRules,
}

impl NextDay<'_> {
    fn embargo(&self) -> Option<RuleRow> {
        let notice = self.notice.filter(|notice| notice.day == self.round)?;
        Some(embargo_row(notice, self.round - 1))
    }

    fn fixed_rules(&self, drawn: &WaveTraits) -> Vec<RuleRow> {
        let traits = drawn.with_permanent(*self.permanent);
        let rows = traits.iter().map(|own| trait_row(own, self.traits));
        self.embargo().into_iter().chain(rows).collect()
    }

    fn offered_set(&self, option: &FactionOption) -> Option<OfferedSet> {
        let cards = shown_set(option.faction, self.faction_cards, self.rules);
        (!cards.is_empty()).then(|| OfferedSet {
            chance: faction_chance(
                option.faction,
                option.traits.len(),
                option.war.is_some(),
                self.rules,
                self.faction_odds,
            ),
            cards,
        })
    }

    fn offer(&self, index: Option<usize>, option: &FactionOption) -> Offer {
        let preview = wave_preview(&option.plan(self.waves));
        let rules: Vec<RuleRow> = match index {
            Some(_) if self.hidden => Vec::new(),
            None if self.hidden => self.fixed_rules(&WaveTraits::NONE),
            Some(_) => {
                let drawn = preview.traits.drawn();
                drawn.map(|own| trait_row(own, self.traits)).collect()
            }
            None => self.fixed_rules(&preview.traits),
        };
        Offer {
            index,
            no_traits: rules
                .is_empty()
                .then(|| no_traits_label(&preview.traits, self.permanent))
                .flatten(),
            rules,
            preview,
            prize: reward_label(option.reward, self.reward_times, self.rounds).or(
                fixed_reward_label(option.calendar.kind, self.reigning, self.rules),
            ),
            prize_icon: reward_icon(option.reward),
            set: self.offered_set(option),
            war: option.war.map(war_label),
        }
    }
}

fn offers(choice: &EnemyChoice, day: &NextDay) -> Vec<Offer> {
    if choice.awaiting() {
        return choice
            .options
            .iter()
            .enumerate()
            .map(|(index, option)| day.offer(Some(index), option))
            .collect();
    }
    choice
        .chosen_for(day.round)
        .map(|option| day.offer(None, &option))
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
    scorched: Res<'w, ScorchedEarth>,
    choice: Res<'w, EnemyChoice>,
    permanent: Res<'w, PermanentTraits>,
    faction_cards: Res<'w, FactionCards>,
    bosses: Res<'w, BossHistory>,
    embargoes: Res<'w, Embargoes>,
    fusions: FusionSight<'w>,
    cards: Res<'w, PlayerCards>,
}

struct SetLine {
    text: String,
    hint: Option<FusionHint>,
}

fn held_text(card: CardId, collection: &CardCollection, balance: &Balance) -> String {
    let copies = collection.power(card).map_or(0, |held| held.copies());
    power_text(card, copies, balance)
}

fn show_spoils(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    data: SpoilsData,
) {
    let losses: Vec<String> = leak_line(data.round.last_leak)
        .into_iter()
        .chain(data.scorched.0.map(|scorched| scorched.line()))
        .collect();
    let pays_interest = !data.loadout.rule().without_interest();
    let fought = data.scorched.board_in_battle(&data.board);
    let lines = report_lines(&fought, &data.report, data.works.has(Work::Keep));
    let next_round = data.round.round + 1;
    let waves = data
        .loadout
        .crest_rules(&data.balance)
        .waves(&data.balance.waves);
    let rules = run_rules(&data.loadout, &data.balance);
    let day = NextDay {
        round: next_round,
        hidden: hides_the_wave(&data.loadout),
        reward_times: reward_times(&data.loadout, &data.balance.omens),
        reigning: data.bosses.won(),
        notice: data.embargoes.notice,
        permanent: &data.permanent,
        waves: &waves,
        rounds: &data.balance.rounds,
        traits: &data.balance.traits,
        faction_cards: &data.faction_cards,
        faction_odds: &data.balance.cards.faction,
        rules: &rules,
    };
    let offers = offers(&data.choice, &day);
    let awaiting = data.choice.awaiting();
    let describe = |card| SetLine {
        text: held_text(card, &data.cards.collection, &data.balance),
        hint: data.fusions.card_hint(card, &data.board),
    };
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
            spawn_result_bar(screen, &asset_server, &data.gold, &lines, &losses);
            screen.spawn(bold_text(enemy_title(next_round, awaiting), 28.0));
            screen
                .spawn(Node {
                    column_gap: Val::Px(CARD_GAP),
                    margin: UiRect::top(Val::Px(24.0)),
                    ..default()
                })
                .with_children(|cards| {
                    for offer in &offers {
                        spawn_faction_card(
                            cards,
                            &asset_server,
                            &mut layouts,
                            &data.balance,
                            hides_the_wave(&data.loadout),
                            offer,
                            &describe,
                        );
                    }
                });
            if !awaiting {
                spawn_continue(screen, &asset_server);
            }
            spawn_drawer(
                screen,
                &asset_server,
                &data.gold,
                pays_interest,
                &lines,
                &losses,
            );
        });
}

fn spawn_faction_card(
    parent: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    layouts: &mut Assets<TextureAtlasLayout>,
    balance: &Balance,
    hidden: bool,
    offer: &Offer,
    describe: &impl Fn(CardId) -> SetLine,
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
            row_gap: Val::Px(4.0),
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
        if let Some(label) = &offer.war {
            spawn_war_banner(body, label);
        }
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
            let rows = army_rows(&preview.entries);
            for (spec, label) in rows.into_iter().filter(|_| !hidden) {
                let look = balance.looks.appearance(spec, preview.faction);
                let image = unit_icon(asset_server, layouts, &look);
                spawn_army_entry(army, image, label);
            }
        });
        if let Some(label) = empowerment_label(preview.empowerment) {
            body.spawn((text(label, 16.0, REWARD_INK), Pickable::IGNORE));
        }
        if let Some(label) = hidden_traits_label(preview.traits).filter(|_| hidden) {
            body.spawn((text(label, 17.0, REWARD_INK), Pickable::IGNORE));
        }
        for rule in &offer.rules {
            spawn_rule_row(body, asset_server, rule.clone(), CARD_TRAITS);
        }
        if let Some(label) = offer.no_traits {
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
        if let Some(set) = &offer.set {
            spawn_faction_set(body, set, describe);
        }
    });
}

fn spawn_war_banner(body: &mut ChildSpawnerCommands, label: &str) {
    body.spawn((
        Node {
            width: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            padding: UiRect::vertical(Val::Px(3.0)),
            flex_shrink: 0.0,
            ..default()
        },
        BackgroundColor(WAR_RED),
        Pickable::IGNORE,
    ))
    .with_child((text(label, 17.0, CREAM), Pickable::IGNORE));
}

const WAR_RED: Color = Color::srgb(0.62, 0.13, 0.12);

fn spawn_faction_set(
    body: &mut ChildSpawnerCommands,
    set: &OfferedSet,
    describe: &impl Fn(CardId) -> SetLine,
) {
    let line = || Node {
        width: Val::Percent(100.0),
        ..default()
    };
    body.spawn((
        text(faction_set_title(set.chance), 17.0, REWARD_INK),
        line(),
        Pickable::IGNORE,
    ));
    for shown in &set.cards {
        let def = shown.id.def();
        let SetLine { text: rule, hint } = describe(shown.id);
        let faded = shown.offered || shown.barred.is_some();
        let alpha = if faded { OFFERED_ALPHA } else { 1.0 };
        body.spawn((
            text(
                set_card_name(*shown),
                SET_SIZE,
                rarity_ink(def.rarity).with_alpha(alpha),
            ),
            line(),
            glows_shadow(card_glows(None, hint == Some(FusionHint::Glow), 1.0)),
            Pickable::IGNORE,
        ))
        .with_children(|row| {
            row.spawn((
                TextSpan::new(rule),
                TextFont::from_font_size(SET_SIZE),
                TextColor(CREAM.with_alpha(alpha)),
            ));
            if let Some(note) = fusion_note(hint) {
                row.spawn((
                    TextSpan::new(format!(" · {note}")),
                    TextFont::from_font_size(SET_SIZE),
                    TextColor(FUSION_LABEL),
                ));
            }
        });
    }
}

const SET_SIZE: f32 = 14.0;
const OFFERED_ALPHA: f32 = 0.45;
const REWARD_TEXT_WIDTH: f32 = CARD_SIZE.x - 90.0;
const REWARD_INK: Color = Color::srgb(1.0, 0.86, 0.35);
const CARD_TRAITS: TraitRowStyle = TraitRowStyle {
    name_ink: REWARD_INK,
    rule_ink: CREAM,
    name_size: 17.0,
    rule_size: 15.0,
};

fn spawn_army_entry(army: &mut ChildSpawnerCommands, image: ImageNode, label: String) {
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
            image,
            Node {
                width: Val::Px(ENEMY_ICON),
                height: Val::Px(ENEMY_ICON),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ));
        row.spawn((text(label, 17.0, CREAM), Pickable::IGNORE));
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
    use crate::core::rng::GameRng;
    use crate::rounds::bosses::Boss;
    use crate::rounds::calendar::calendar;
    use crate::rounds::embargo::Embargo;
    use crate::rounds::enemy_choice::fixed_option;
    use crate::rounds::traits::WaveTrait;
    use crate::units::combat::Health;

    #[test]
    fn the_war_banner_says_whether_the_trait_came() {
        assert_eq!(war_label(War { extra_traits: 1 }), "Guerra: +1 Traço");
        assert_eq!(war_label(War { extra_traits: 0 }), "Guerra");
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
            Some("Prêmio: +24 de ouro no Espólio")
        );
        assert_eq!(
            label(FactionReward::RareCard).as_deref(),
            Some("Prêmio: carta Rara na próxima Mão")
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
                "Prêmio: +48 de ouro no Espólio",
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
    fn a_card_that_already_came_says_so() {
        let name = |offered, barred| {
            set_card_name(ShownCard {
                id: CardId::Militia,
                offered,
                barred,
            })
        };
        assert_eq!(name(false, None), "Milícia: ");
        assert_eq!(name(true, None), "Milícia (já saiu): ");
        assert_eq!(name(true, Some("Sem lei")), "Milícia (Sem lei): ");
        assert_eq!(faction_set_title(Some(0.5)), "Carta da Facção: 1 em 2");
        assert_eq!(faction_set_title(None), "Carta da Facção: nenhuma");
    }

    fn next_day<'a>(
        round: u32,
        balance: &'a Balance,
        permanent: &'a PermanentTraits,
        faction_cards: &'a FactionCards,
    ) -> NextDay<'a> {
        NextDay {
            round,
            hidden: false,
            reward_times: 1,
            reigning: false,
            notice: None,
            permanent,
            waves: &balance.waves,
            rounds: &balance.rounds,
            traits: &balance.traits,
            faction_cards,
            faction_odds: &balance.cards.faction,
            rules: &RunRules::STANDARD,
        }
    }

    #[test]
    fn only_a_faction_with_cards_shows_its_set() {
        let option = |faction| FactionOption {
            calendar: calendar(7, &BossHistory::default(), &WaveBalance::default()),
            faction,
            reward: FactionReward::Nothing,
            seed: 1,
            traits: WaveTraits::NONE,
            war: None,
        };
        let choice = EnemyChoice {
            options: [Faction::Red, Faction::Black].map(option).to_vec(),
            ..EnemyChoice::default()
        };
        let (balance, cards) = (Balance::default(), FactionCards::default());
        let shown = offers(
            &choice,
            &next_day(7, &balance, &PermanentTraits::NONE, &cards),
        );
        assert!(shown[0].set.is_some() && shown[1].set.is_none());
    }

    #[test]
    fn a_fixed_enemy_pays_a_decree() {
        assert_eq!(
            fixed_reward_label(WaveKind::Boss, false, &RunRules::STANDARD).as_deref(),
            Some("Prêmio: 1 Decreto entre 3")
        );
        assert_eq!(
            fixed_reward_label(WaveKind::Normal, true, &RunRules::STANDARD),
            None
        );
        let lawless = RunRules {
            decrees_open: false,
            ..RunRules::STANDARD
        };
        assert_eq!(
            fixed_reward_label(WaveKind::Elite, false, &lawless).as_deref(),
            Some("Prêmio: carta Rara na próxima Mão · Arca")
        );
    }

    fn fixed_card(
        round: u32,
        bosses: &BossHistory,
        permanent: &PermanentTraits,
        notice: Option<EmbargoNotice>,
    ) -> (Vec<String>, String) {
        let balance = Balance::default();
        let option = fixed_option(
            calendar(round, bosses, &balance.waves),
            &balance.waves,
            &mut GameRng::seeded(4),
        );
        let cards = FactionCards::default();
        let day = NextDay {
            reigning: bosses.won(),
            notice,
            ..next_day(round, &balance, permanent, &cards)
        };
        let offer = day.offer(None, &option);
        let titles = offer.rules.into_iter().map(|rule| rule.title).collect();
        (titles, offer.prize.expect("prêmio"))
    }

    const DECREE: &str = "Prêmio: 1 Decreto entre 3";
    const DECREE_AND_ARK: &str = "Prêmio: 1 Decreto entre 3 · Arca";

    #[test]
    fn the_elite_card_shows_the_embargo_in_the_place_of_the_trait() {
        let silence = EmbargoNotice {
            embargo: Embargo::Silence,
            day: 5,
        };
        let card = |notice| {
            let bosses = BossHistory::default();
            fixed_card(5, &bosses, &PermanentTraits::NONE, notice)
        };
        let title = "Embargo no dia 5: Silêncio".to_string();
        assert_eq!(card(Some(silence)), (vec![title], DECREE_AND_ARK.into()));
        let other_day = EmbargoNotice { day: 10, ..silence };
        assert_eq!(card(Some(other_day)).0, Vec::<String>::new());
    }

    #[test]
    fn the_boss_of_the_reign_shows_the_embargo_beside_the_permanent_traits() {
        let mut permanent = PermanentTraits::NONE;
        permanent.add(WaveTrait::Swift);
        permanent.add(WaveTrait::Profane);
        let mut bosses = BossHistory::default();
        bosses.record_fall(15);
        bosses.current = Some(Boss::Guardian);
        let notice = EmbargoNotice {
            embargo: Embargo::OneOfEach,
            day: 20,
        };
        let (rules, prize) = fixed_card(20, &bosses, &permanent, Some(notice));
        assert_eq!(rules.len(), 3);
        assert_eq!(rules[0], "Embargo no dia 20: Um de cada");
        assert_eq!(prize, DECREE_AND_ARK);
        bosses.survivor = Some(Health::full(500.0));
        let (rules, prize) = fixed_card(21, &bosses, &permanent, None);
        assert_eq!(rules.len(), 2);
        assert_eq!(prize, DECREE_AND_ARK);
    }

    #[test]
    fn the_first_boss_promises_only_the_decree() {
        let bosses = BossHistory {
            current: Some(Boss::Guardian),
            ..BossHistory::default()
        };
        let (rules, prize) = fixed_card(15, &bosses, &PermanentTraits::NONE, None);
        assert!(rules.is_empty());
        assert_eq!(prize, DECREE);
    }

    #[test]
    fn countdown_rounds_up_the_seconds_left() {
        assert_eq!(countdown_label(4.2), "Espaço também continua · 5s");
        assert_eq!(countdown_label(-1.0), "Espaço também continua · 0s");
    }
}
