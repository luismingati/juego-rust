use bevy::prelude::*;

use crate::core::balance::Balance;
use crate::core::grid::tile_center;
use crate::meta::loadout::RunLoadout;
use crate::meta::omens::Omen;
use crate::rounds::bosses::Boss;
use crate::rounds::embargo::{EmbargoNotice, Embargoes};
use crate::rounds::traits::{TraitBalance, WaveTrait, WaveTraits};
use crate::rounds::waves::{EnemySpec, PreviewEntry, PreviewHighlight, WavePreview, wave_preview};
use crate::rounds::{ENTRY_TILE, RunPhase, WaveSchedule};
use crate::ui::hud::TOP_BAR_HEIGHT;
use crate::ui::kit::{ALERT_INK, INK, MUTED_INK, Skin, Tint, bold_text, skin_image, text};
use crate::units::appearance::Appearance;
use crate::units::{Faction, UnitKind};
use crate::world::map::TILE;
use crate::world::sprites::y_sort_z;

pub struct WavePreviewPlugin;

impl Plugin for WavePreviewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_preview_panel).add_systems(
            Update,
            (rebuild_preview, show_preview_in_planning, bob_entry_arrows).chain(),
        );
    }
}

#[derive(Component)]
struct PreviewPanel;

#[derive(Component)]
struct EntryArrow {
    base: Vec2,
}

const ICON_SIZE: f32 = 32.0;
const SMALL_ICON_SIZE: f32 = 26.0;
const PANEL_WIDTH: f32 = 310.0;
const PANEL_RIGHT: f32 = 10.0;
pub const PREVIEW_SPAN: f32 = PANEL_RIGHT + PANEL_WIDTH;
const PANEL_TOP: f32 = TOP_BAR_HEIGHT + 4.0;
const ARROW_PATH: &str = "Archer/Arrow.png";
const ARROW_SCALE: f32 = 1.3;
const ARROW_INSET: f32 = 0.6;
const ARROW_BOB: f32 = 8.0;
const ARROW_BOB_SPEED: f32 = 4.0;
const ICON_CROP: f32 = 0.5;
const TRAIT_ICON: f32 = 26.0;
const PANEL_SIDE: f32 = 22.0;
const ENTRY_GAP: f32 = 6.0;
const PERCENT_SLACK: f32 = 0.01;

pub fn faction_color(faction: Faction) -> Color {
    match faction {
        Faction::Blue => Color::srgb(0.18, 0.4, 0.62),
        Faction::Red => Color::srgb(0.66, 0.16, 0.12),
        Faction::Yellow => Color::srgb(0.6, 0.48, 0.05),
        Faction::Purple => Color::srgb(0.45, 0.25, 0.6),
        Faction::Black => Color::srgb(0.2, 0.2, 0.26),
    }
}

pub fn kind_name(kind: UnitKind, count: usize) -> &'static str {
    let plural = count != 1;
    match (kind, plural) {
        (UnitKind::Warrior, false) => "Guerreiro",
        (UnitKind::Warrior, true) => "Guerreiros",
        (UnitKind::Archer, false) => "Arqueiro",
        (UnitKind::Archer, true) => "Arqueiros",
        (UnitKind::Lancer, false) => "Lanceiro",
        (UnitKind::Lancer, true) => "Lanceiros",
        (UnitKind::Monk, false) => "Monge",
        (UnitKind::Monk, true) => "Monges",
    }
}

pub fn entry_label(entry: &PreviewEntry) -> String {
    let name = kind_name(entry.spec.kind, entry.count);
    if let Some(boss) = entry.spec.boss {
        format!("Chefe: {}", boss.name())
    } else if entry.spec.elite {
        format!("{} {name} de elite", entry.count)
    } else {
        format!("{} {name}", entry.count)
    }
}

fn preview_rows(entries: &[PreviewEntry]) -> Vec<(EnemySpec, String)> {
    let escort = || entries.iter().filter(|entry| !entry.spec.is_boss());
    let elites_of = |kind| escort().find(|entry| entry.spec.elite && entry.spec.kind == kind);
    let has_common = |kind| escort().any(|entry| !entry.spec.elite && entry.spec.kind == kind);
    escort()
        .filter(|entry| !entry.spec.elite || !has_common(entry.spec.kind))
        .map(|entry| {
            let label = match elites_of(entry.spec.kind).filter(|_| !entry.spec.elite) {
                Some(elites) => format!("{} + {} de elite", entry_label(entry), elites.count),
                None => entry_label(entry),
            };
            (entry.spec, label)
        })
        .collect()
}

pub fn army_rows(entries: &[PreviewEntry]) -> Vec<(EnemySpec, String)> {
    let bosses = entries.iter().filter(|entry| entry.spec.is_boss());
    bosses
        .map(|entry| (entry.spec, entry_label(entry)))
        .chain(preview_rows(entries))
        .collect()
}

pub fn faction_label(faction: Faction) -> String {
    format!("Facção {}", faction.name())
}

pub fn highlight_label(highlight: Option<PreviewHighlight>, round: u32) -> Option<String> {
    match highlight? {
        PreviewHighlight::Elite => {
            Some("Dia de elite: inimigos pretos com mais vida e dano".to_string())
        }
        PreviewHighlight::Boss { boss, arrives } if round >= arrives => {
            Some(format!("{} vem nesta onda!", boss.name()))
        }
        PreviewHighlight::BossReturns { boss, percent } => {
            Some(format!("{} volta com {percent}% da vida!", boss.name()))
        }
        PreviewHighlight::Boss { boss, arrives } => {
            Some(format!("{} chega no dia {arrives}!", boss.name()))
        }
    }
}

pub const HIDDEN_ENTRIES: &str = "Composição escondida";

pub fn hides_the_wave(loadout: &RunLoadout) -> bool {
    loadout.has_omen(Omen::Blindfold)
}

pub fn hidden_highlight_label(highlight: Option<PreviewHighlight>, round: u32) -> Option<String> {
    match highlight? {
        PreviewHighlight::Elite => highlight_label(highlight, round),
        PreviewHighlight::Boss { arrives, .. } if round >= arrives => {
            Some("Um Chefe vem nesta onda!".to_string())
        }
        PreviewHighlight::BossReturns { percent, .. } => {
            Some(format!("O Chefe volta com {percent}% da vida!"))
        }
        PreviewHighlight::Boss { arrives, .. } => Some(format!("Um Chefe chega no dia {arrives}!")),
    }
}

pub fn hidden_traits_label(traits: WaveTraits) -> Option<String> {
    match traits.drawn().count() {
        0 => None,
        1 => Some("1 Traço escondido".to_string()),
        count => Some(format!("{count} Traços escondidos")),
    }
}

pub fn announced_boss(highlight: Option<PreviewHighlight>) -> Option<Boss> {
    match highlight? {
        PreviewHighlight::Boss { boss, .. } | PreviewHighlight::BossReturns { boss, .. } => {
            Some(boss)
        }
        PreviewHighlight::Elite => None,
    }
}

pub fn empowerment_label(empowerment: f32) -> Option<String> {
    let extra = ((empowerment - 1.0) * 100.0 - PERCENT_SLACK).ceil();
    (extra > 0.0).then(|| format!("Força extra: +{extra:.0}% de vida e dano"))
}

pub fn trait_label(wave_trait: WaveTrait) -> String {
    format!("Onda {}", wave_trait.name())
}

#[derive(Clone, Copy)]
pub struct TraitRowStyle {
    pub name_ink: Color,
    pub rule_ink: Color,
    pub name_size: f32,
    pub rule_size: f32,
}

const PREVIEW_TRAITS: TraitRowStyle = TraitRowStyle {
    name_ink: ALERT_INK,
    rule_ink: MUTED_INK,
    name_size: 15.0,
    rule_size: 12.0,
};

pub fn spawn_trait_rows(
    parent: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    traits: WaveTraits,
    balance: &TraitBalance,
    style: TraitRowStyle,
) {
    for wave_trait in traits.drawn() {
        spawn_rule_row(parent, asset_server, trait_row(wave_trait, balance), style);
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleRow {
    pub icon_path: &'static str,
    pub title: String,
    pub rule: String,
}

pub fn trait_row(wave_trait: WaveTrait, balance: &TraitBalance) -> RuleRow {
    RuleRow {
        icon_path: wave_trait.icon_path(),
        title: trait_label(wave_trait),
        rule: wave_trait.rule(balance),
    }
}

pub fn embargo_row(notice: EmbargoNotice, round: u32) -> RuleRow {
    RuleRow {
        icon_path: notice.embargo.icon_path(),
        title: notice.title(round),
        rule: notice.embargo.rule().to_string(),
    }
}

pub fn spawn_rule_row(
    parent: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    content: RuleRow,
    style: TraitRowStyle,
) {
    parent
        .spawn((
            Node {
                width: Val::Percent(100.0),
                align_items: AlignItems::Center,
                column_gap: Val::Px(6.0),
                margin: UiRect::top(Val::Px(4.0)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|row| {
            row.spawn((
                ImageNode::new(asset_server.load(content.icon_path)),
                Node {
                    width: Val::Px(TRAIT_ICON),
                    height: Val::Px(TRAIT_ICON),
                    flex_shrink: 0.0,
                    ..default()
                },
                Pickable::IGNORE,
            ));
            row.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    flex_shrink: 1.0,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|lines| {
                lines.spawn((
                    text(content.title, style.name_size, style.name_ink),
                    Pickable::IGNORE,
                ));
                lines.spawn((
                    text(content.rule, style.rule_size, style.rule_ink),
                    Pickable::IGNORE,
                ));
            });
        });
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct EntryStyle {
    icon: f32,
    label: f32,
    min_width: Val,
}

const WIDE_ENTRIES: EntryStyle = EntryStyle {
    icon: ICON_SIZE,
    label: 15.0,
    min_width: Val::Percent(100.0),
};

const PAIRED_ENTRIES: EntryStyle = EntryStyle {
    icon: SMALL_ICON_SIZE,
    label: 13.0,
    min_width: Val::Px((PANEL_WIDTH - 2.0 * PANEL_SIDE - ENTRY_GAP) / 2.0),
};

fn entry_style(preview: &WavePreview) -> EntryStyle {
    match announced_boss(preview.highlight) {
        Some(_) => PAIRED_ENTRIES,
        None => WIDE_ENTRIES,
    }
}

fn spawn_permanent_icons(
    parent: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    traits: WaveTraits,
) {
    if traits.only_permanent().next().is_none() {
        return;
    }
    parent
        .spawn(Node {
            align_items: AlignItems::Center,
            column_gap: Val::Px(6.0),
            margin: UiRect::top(Val::Px(4.0)),
            ..default()
        })
        .with_children(|row| {
            row.spawn(text("Permanentes", 15.0, ALERT_INK));
            for wave_trait in traits.only_permanent() {
                row.spawn((
                    ImageNode::new(asset_server.load(wave_trait.icon_path())),
                    Node {
                        width: Val::Px(TRAIT_ICON),
                        height: Val::Px(TRAIT_ICON),
                        ..default()
                    },
                ));
            }
        });
}

fn highlight_tint(highlight: PreviewHighlight) -> Tint {
    match highlight {
        PreviewHighlight::Elite => Tint::Black,
        PreviewHighlight::Boss { .. } | PreviewHighlight::BossReturns { .. } => Tint::Red,
    }
}

fn spawn_preview_panel(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn((
        Name::new("WavePreview"),
        PreviewPanel,
        Node {
            display: Display::None,
            position_type: PositionType::Absolute,
            top: Val::Px(PANEL_TOP),
            right: Val::Px(PANEL_RIGHT),
            width: Val::Px(PANEL_WIDTH),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(2.0),
            padding: UiRect::new(
                Val::Px(PANEL_SIDE),
                Val::Px(PANEL_SIDE),
                Val::Px(12.0),
                Val::Px(16.0),
            ),
            ..default()
        },
        skin_image(&asset_server, Skin::Paper),
        Pickable::IGNORE,
    ));
}

pub fn unit_icon(
    asset_server: &AssetServer,
    layouts: &mut Assets<TextureAtlasLayout>,
    appearance: &Appearance,
) -> ImageNode {
    let sheets = appearance.look.sheets;
    let frame = sheets.frame;
    let crop = (frame as f32 * ICON_CROP) as u32;
    let min = UVec2::splat((frame - crop) / 2);
    let mut layout =
        TextureAtlasLayout::new_empty(UVec2::new(frame * sheets.idle.frames as u32, frame));
    layout.add_texture(URect::from_corners(min, min + UVec2::splat(crop)));
    ImageNode::from_atlas_image(
        asset_server.load(sheets.idle.path_for(appearance.colors)),
        TextureAtlas {
            layout: layouts.add(layout),
            index: 0,
        },
    )
    .with_color(appearance.look.tint)
}

fn fill_panel(
    panel: &mut ChildSpawnerCommands,
    preview: &WavePreview,
    hidden: bool,
    notice: Option<EmbargoNotice>,
    balance: &Balance,
    asset_server: &AssetServer,
    layouts: &mut Assets<TextureAtlasLayout>,
) {
    panel.spawn(text(
        format!("PRÓXIMA ONDA · DIA {}", preview.round),
        13.0,
        ALERT_INK,
    ));
    panel.spawn(text(
        faction_label(preview.faction),
        20.0,
        faction_color(preview.faction),
    ));
    let announce = match hidden {
        true => hidden_highlight_label,
        false => highlight_label,
    };
    if let (Some(highlight), Some(label)) = (
        preview.highlight,
        announce(preview.highlight, preview.round),
    ) {
        panel
            .spawn((
                Node {
                    min_height: Val::Px(40.0),
                    margin: UiRect::horizontal(Val::Px(-14.0)),
                    padding: UiRect::new(Val::Px(30.0), Val::Px(30.0), Val::Px(4.0), Val::Px(10.0)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                skin_image(asset_server, Skin::Ribbon(highlight_tint(highlight))),
            ))
            .with_child(bold_text(label, 13.0));
    }
    if hidden {
        panel.spawn(text(HIDDEN_ENTRIES, 15.0, INK));
    } else {
        spawn_composition(panel, preview, balance, asset_server, layouts);
    }
    if let Some(label) = empowerment_label(preview.empowerment) {
        panel.spawn(text(label, 14.0, ALERT_INK));
    }
    if hidden {
        if let Some(label) = hidden_traits_label(preview.traits) {
            panel.spawn(text(label, 15.0, ALERT_INK));
        }
    } else {
        spawn_trait_rows(
            panel,
            asset_server,
            preview.traits,
            &balance.traits,
            PREVIEW_TRAITS,
        );
    }
    if let Some(notice) = notice {
        let row = embargo_row(notice, preview.round);
        spawn_rule_row(panel, asset_server, row, PREVIEW_TRAITS);
    }
    spawn_permanent_icons(panel, asset_server, preview.traits);
}

fn spawn_composition(
    panel: &mut ChildSpawnerCommands,
    preview: &WavePreview,
    balance: &Balance,
    asset_server: &AssetServer,
    layouts: &mut Assets<TextureAtlasLayout>,
) {
    if let Some(boss) = announced_boss(preview.highlight) {
        spawn_boss_rule(panel, boss, balance, asset_server, layouts);
    }
    spawn_entries(panel, preview, balance, asset_server, layouts);
}

fn spawn_entries(
    panel: &mut ChildSpawnerCommands,
    preview: &WavePreview,
    balance: &Balance,
    asset_server: &AssetServer,
    layouts: &mut Assets<TextureAtlasLayout>,
) {
    let style = entry_style(preview);
    panel
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            column_gap: Val::Px(ENTRY_GAP),
            row_gap: Val::Px(2.0),
            ..default()
        })
        .with_children(|entries| {
            for (spec, label) in preview_rows(&preview.entries) {
                entries
                    .spawn(Node {
                        min_width: style.min_width,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(6.0),
                        ..default()
                    })
                    .with_children(|row| {
                        row.spawn((
                            unit_icon(
                                asset_server,
                                layouts,
                                &balance.looks.appearance(spec, preview.faction),
                            ),
                            Node {
                                width: Val::Px(style.icon),
                                height: Val::Px(style.icon),
                                flex_shrink: 0.0,
                                ..default()
                            },
                        ));
                        row.spawn(text(label, style.label, INK));
                    });
            }
        });
}

fn spawn_boss_rule(
    panel: &mut ChildSpawnerCommands,
    boss: Boss,
    balance: &Balance,
    asset_server: &AssetServer,
    layouts: &mut Assets<TextureAtlasLayout>,
) {
    let appearance = balance
        .looks
        .appearance(EnemySpec::boss(boss), Faction::Black);
    panel
        .spawn(Node {
            align_items: AlignItems::Center,
            column_gap: Val::Px(6.0),
            ..default()
        })
        .with_children(|row| {
            row.spawn((
                unit_icon(asset_server, layouts, &appearance),
                Node {
                    width: Val::Px(ICON_SIZE),
                    height: Val::Px(ICON_SIZE),
                    flex_shrink: 0.0,
                    ..default()
                },
            ));
            row.spawn(Node {
                flex_direction: FlexDirection::Column,
                flex_shrink: 1.0,
                ..default()
            })
            .with_children(|lines| {
                lines.spawn(text(boss.rule(&balance.waves.bosses), 12.0, MUTED_INK));
            });
        });
}

fn entry_arrow(
    asset_server: &AssetServer,
    faction: Faction,
) -> (Name, EntryArrow, Sprite, Transform) {
    let base = tile_center(ENTRY_TILE) + Vec2::new(ARROW_INSET * TILE, 0.0);
    let path = format!("tiny_swords/Units/{} Units/{ARROW_PATH}", faction.folder());
    (
        Name::new("EntryArrow"),
        EntryArrow { base },
        Sprite {
            image: asset_server.load(path),
            flip_x: true,
            ..default()
        },
        Transform::from_translation(base.extend(y_sort_z(base.y)))
            .with_scale(Vec3::splat(ARROW_SCALE)),
    )
}

#[allow(clippy::too_many_arguments)]
fn rebuild_preview(
    mut commands: Commands,
    schedule: Res<WaveSchedule>,
    embargoes: Res<Embargoes>,
    balance: Res<Balance>,
    loadout: Res<RunLoadout>,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    mut shown: Local<Option<(WavePreview, Option<EmbargoNotice>, bool)>>,
    panel: Single<Entity, With<PreviewPanel>>,
    arrows: Query<Entity, With<EntryArrow>>,
) {
    let hidden = hides_the_wave(&loadout);
    let preview = schedule
        .plan
        .as_ref()
        .map(|plan| (wave_preview(plan), embargoes.notice, hidden));
    if *shown == preview {
        return;
    }
    commands.entity(*panel).despawn_related::<Children>();
    for arrow in &arrows {
        commands.entity(arrow).despawn();
    }
    if let Some((preview, notice, hidden)) = &preview {
        commands.entity(*panel).with_children(|panel| {
            fill_panel(
                panel,
                preview,
                *hidden,
                *notice,
                &balance,
                &asset_server,
                &mut layouts,
            );
        });
        commands.spawn(entry_arrow(&asset_server, preview.faction));
    }
    *shown = preview;
}

fn show_preview_in_planning(
    phase: Res<State<RunPhase>>,
    mut panel: Single<&mut Node, With<PreviewPanel>>,
    mut arrows: Query<&mut Visibility, With<EntryArrow>>,
) {
    let visible = *phase.get() == RunPhase::Planning;
    let display = if visible {
        Display::Flex
    } else {
        Display::None
    };
    if panel.display != display {
        panel.display = display;
    }
    let visibility = if visible {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    for mut arrow in &mut arrows {
        arrow.set_if_neq(visibility);
    }
}

fn bob_entry_arrows(time: Res<Time>, mut arrows: Query<(&EntryArrow, &mut Transform)>) {
    let offset = (time.elapsed_secs() * ARROW_BOB_SPEED).sin() * ARROW_BOB;
    for (arrow, mut transform) in &mut arrows {
        transform.translation.x = arrow.base.x + offset;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::rng::GameRng;
    use crate::core::sim::Sim;
    use crate::rounds::audience::drill::{DAY, run_on, strike_deal};
    use crate::rounds::audience::visitors::Pact;
    use crate::rounds::calendar::{BossHistory, calendar};
    use crate::rounds::waves::{WaveBalance, enemy_faction};
    use crate::rounds::{RoundState, StartBattle, WaveEnemy};
    use std::collections::HashMap;

    fn entry(spec: EnemySpec, count: usize) -> PreviewEntry {
        PreviewEntry { spec, count }
    }

    #[test]
    fn entries_read_naturally() {
        let warrior = UnitKind::Warrior;
        assert_eq!(
            entry_label(&entry(EnemySpec::regular(warrior), 6)),
            "6 Guerreiros"
        );
        assert_eq!(
            entry_label(&entry(EnemySpec::regular(UnitKind::Archer), 1)),
            "1 Arqueiro"
        );
        assert_eq!(
            entry_label(&entry(EnemySpec::elite(warrior), 2)),
            "2 Guerreiros de elite"
        );
        assert_eq!(
            entry_label(&entry(EnemySpec::boss(Boss::Conqueror), 1)),
            "Chefe: O Conquistador"
        );
    }

    #[test]
    fn the_elites_share_the_row_of_their_kind() {
        let entries = [
            entry(EnemySpec::boss(Boss::Prophet), 1),
            entry(EnemySpec::elite(UnitKind::Warrior), 14),
            entry(EnemySpec::elite(UnitKind::Monk), 2),
            entry(EnemySpec::regular(UnitKind::Warrior), 41),
            entry(EnemySpec::regular(UnitKind::Archer), 1),
        ];
        let army = army_rows(&entries);
        assert_eq!(army[0].1, "Chefe: O Profeta");
        assert_eq!(army[1..], preview_rows(&entries));
        let labels: Vec<String> = preview_rows(&entries)
            .into_iter()
            .map(|(_, label)| label)
            .collect();
        assert_eq!(
            labels,
            [
                "2 Monges de elite",
                "41 Guerreiros + 14 de elite",
                "1 Arqueiro"
            ]
        );
    }

    #[test]
    fn a_wave_past_the_cap_announces_the_extra_strength() {
        assert_eq!(empowerment_label(1.0), None);
        assert_eq!(
            empowerment_label(1.5).as_deref(),
            Some("Força extra: +50% de vida e dano")
        );
        assert_eq!(
            empowerment_label(1.002).as_deref(),
            Some("Força extra: +1% de vida e dano")
        );
    }

    #[test]
    fn blindfolded_the_notice_keeps_the_day_and_hides_the_name() {
        let boss = Boss::Guardian;
        let notices = [
            PreviewHighlight::Boss { boss, arrives: 20 },
            PreviewHighlight::Boss { boss, arrives: 18 },
            PreviewHighlight::BossReturns { boss, percent: 38 },
            PreviewHighlight::Elite,
        ]
        .map(|highlight| hidden_highlight_label(Some(highlight), 18).unwrap());
        assert_eq!(
            notices,
            [
                "Um Chefe chega no dia 20!",
                "Um Chefe vem nesta onda!",
                "O Chefe volta com 38% da vida!",
                "Dia de elite: inimigos pretos com mais vida e dano"
            ]
        );
        assert_eq!(hidden_highlight_label(None, 18), None);
    }

    #[test]
    fn blindfolded_only_the_number_of_drawn_traits_shows() {
        let one = WaveTraits::one(WaveTrait::Swift);
        let two = one.with(WaveTrait::Profane);
        assert_eq!(hidden_traits_label(WaveTraits::NONE), None);
        assert_eq!(hidden_traits_label(one).unwrap(), "1 Traço escondido");
        assert_eq!(hidden_traits_label(two).unwrap(), "2 Traços escondidos");
    }

    #[test]
    fn blindfolded_a_pact_that_changes_the_wave_moves_the_hidden_number() {
        let mut sim = run_on(DAY);
        sim.world_mut().resource_mut::<RunLoadout>().omen = Some(Omen::Blindfold);
        let hidden = |sim: &Sim| {
            let plan = sim.resource::<WaveSchedule>().plan.expect("Onda do dia");
            hidden_traits_label(wave_preview(&plan).traits)
        };
        assert_eq!(hidden(&sim), None);
        strike_deal(&mut sim, Pact::Challenge, Vec::new());
        assert_eq!(hidden(&sim).as_deref(), Some("2 Traços escondidos"));
    }

    #[test]
    fn traits_are_announced_as_a_kind_of_wave() {
        assert_eq!(trait_label(WaveTrait::Armored), "Onda Blindada");
        assert_eq!(trait_label(WaveTrait::Miserly), "Onda Miserável");
    }

    #[test]
    fn the_preview_carries_the_traits_of_the_plan() {
        let balance = WaveBalance::default();
        let traits = WaveTraits::one(WaveTrait::Swift).with(WaveTrait::Profane);
        let plan = crate::rounds::waves::plan_wave(
            calendar(3, &BossHistory::default(), &balance),
            &balance,
            &mut GameRng::seeded(1),
        );
        assert!(wave_preview(&plan).traits.is_empty());
        let preview = wave_preview(&plan.with_traits(traits));
        assert_eq!(preview.traits, traits);
    }

    #[test]
    fn factions_have_portuguese_names() {
        assert_eq!(faction_label(Faction::Red), "Facção Vermelha");
        assert_eq!(faction_label(Faction::Yellow), "Facção Amarela");
        assert_eq!(faction_label(Faction::Purple), "Facção Roxa");
        assert_eq!(faction_label(Faction::Black), "Facção Preta");
    }

    #[test]
    fn highlight_announces_elite_and_boss() {
        assert_eq!(highlight_label(None, 3), None);
        assert_eq!(
            highlight_label(Some(PreviewHighlight::Elite), 5).unwrap(),
            "Dia de elite: inimigos pretos com mais vida e dano"
        );
        assert_eq!(
            highlight_label(
                Some(PreviewHighlight::Boss {
                    boss: Boss::Guardian,
                    arrives: 20
                }),
                18
            )
            .unwrap(),
            "O Guardião chega no dia 20!"
        );
        assert_eq!(
            highlight_label(
                Some(PreviewHighlight::Boss {
                    boss: Boss::Conqueror,
                    arrives: 15
                }),
                15
            )
            .unwrap(),
            "O Conquistador vem nesta onda!"
        );
        assert_eq!(
            highlight_label(
                Some(PreviewHighlight::BossReturns {
                    boss: Boss::Guardian,
                    percent: 38
                }),
                16
            )
            .unwrap(),
            "O Guardião volta com 38% da vida!"
        );
    }

    type Tally = HashMap<(UnitKind, bool, Option<Boss>), usize>;

    fn preview_tally(preview: &WavePreview) -> Tally {
        preview
            .entries
            .iter()
            .map(|e| ((e.spec.kind, e.spec.elite, e.spec.boss), e.count))
            .collect()
    }

    fn battle_matches_preview(round: u32) {
        let mut sim = Sim::new();
        sim.spawn_castle();
        sim.world_mut().resource_mut::<RoundState>().round = round;
        sim.start_rounds();
        let balance = sim.resource::<Balance>();
        let plan = sim.resource::<WaveSchedule>().plan.unwrap();
        let preview = wave_preview(&plan);
        sim.run_secs(1.0);
        assert_eq!(
            sim.resource::<WaveSchedule>().plan.unwrap(),
            plan,
            "plan changed during planning"
        );
        sim.hold_the_line();
        sim.world_mut().write_message(StartBattle);
        let mut seen: HashMap<Entity, (UnitKind, bool, Option<Boss>, Faction)> = HashMap::new();
        sim.run_until(60.0, |sim| {
            let fresh: Vec<_> = sim
                .world_mut()
                .query::<(Entity, &WaveEnemy, &Faction, &Appearance)>()
                .iter(sim.world())
                .map(|(e, w, f, a)| (e, *w, *f, *a))
                .collect();
            for (entity, enemy, faction, worn) in fresh {
                let shown = balance.looks.appearance(enemy.spec, preview.faction);
                assert_eq!(worn, shown);
                seen.entry(entity).or_insert((
                    enemy.spec.kind,
                    enemy.spec.elite,
                    enemy.spec.boss,
                    faction,
                ));
            }
            sim.resource::<WaveSchedule>().pending_units() == 0
        });
        sim.step();
        let mut tally = Tally::new();
        for (kind, elite, boss, faction) in seen.values() {
            *tally.entry((*kind, *elite, *boss)).or_default() += 1;
            let spec = EnemySpec {
                kind: *kind,
                elite: *elite,
                boss: *boss,
                role: Default::default(),
            };
            assert_eq!(*faction, enemy_faction(spec, preview.faction));
        }
        assert_eq!(tally, preview_tally(&preview), "round {round}");
    }

    #[test]
    fn battle_wave_is_exactly_the_preview() {
        for round in [1, 7, 10, 12, 15] {
            battle_matches_preview(round);
        }
    }
}
