use bevy::prelude::*;

use crate::balance::Balance;
use crate::grid::tile_center;
use crate::map::TILE;
use crate::round::{RunPhase, SPAWN_TILES, WaveSchedule};
use crate::sprites::y_sort_z;
use crate::units::{Faction, UnitAnim, UnitKind, unit_anim_file, unit_frame};
use crate::waves::{
    EnemySpec, PreviewEntry, PreviewHighlight, WaveBalance, WavePreview, enemy_faction,
    wave_preview,
};

pub struct WavePreviewPlugin;

impl Plugin for WavePreviewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_preview_panel).add_systems(
            Update,
            (
                rebuild_preview,
                show_preview_in_preparation,
                bob_entry_arrows,
            )
                .chain(),
        );
    }
}

#[derive(Component)]
struct PreviewPanel;

#[derive(Component)]
struct EntryArrow {
    base: Vec2,
}

const PANEL_COLOR: Color = Color::srgba(0.12, 0.09, 0.07, 0.88);
const TEXT_COLOR: Color = Color::srgb(0.98, 0.94, 0.84);
const MUTED_COLOR: Color = Color::srgb(0.78, 0.72, 0.62);
const ELITE_COLOR: Color = Color::srgba(0.3, 0.27, 0.36, 0.95);
const BOSS_COLOR: Color = Color::srgba(0.55, 0.1, 0.08, 0.95);
const ICON_SIZE: f32 = 40.0;
const PANEL_WIDTH: f32 = 250.0;
const ARROW_PATH: &str = "Archer/Arrow.png";
const ARROW_SCALE: f32 = 1.3;
const ARROW_INSET: f32 = 0.6;
const ARROW_BOB: f32 = 8.0;
const ARROW_BOB_SPEED: f32 = 4.0;
const ICON_CROP: f32 = 0.5;

pub fn faction_name(faction: Faction) -> &'static str {
    match faction {
        Faction::Blue => "Azul",
        Faction::Red => "Vermelha",
        Faction::Yellow => "Amarela",
        Faction::Purple => "Roxa",
        Faction::Black => "Preta",
    }
}

pub fn faction_color(faction: Faction) -> Color {
    match faction {
        Faction::Blue => Color::srgb(0.4, 0.6, 0.98),
        Faction::Red => Color::srgb(0.95, 0.36, 0.3),
        Faction::Yellow => Color::srgb(0.98, 0.84, 0.3),
        Faction::Purple => Color::srgb(0.78, 0.55, 0.98),
        Faction::Black => Color::srgb(0.72, 0.72, 0.78),
    }
}

pub fn kind_name(kind: UnitKind, count: usize) -> &'static str {
    let plural = count != 1;
    match (kind, plural) {
        (UnitKind::Pawn, false) => "Peão",
        (UnitKind::Pawn, true) => "Peões",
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
    if entry.spec.boss {
        format!("Chefe: {name}")
    } else if entry.spec.elite {
        format!("{} {name} de elite", entry.count)
    } else {
        format!("{} {name}", entry.count)
    }
}

pub fn faction_label(faction: Faction) -> String {
    format!("Facção {}", faction_name(faction))
}

pub fn spawn_point_name(index: usize) -> &'static str {
    match index {
        0 => "Leste",
        1 => "Nordeste",
        _ => "Sudeste",
    }
}

pub fn entry_points_label(points: &[usize]) -> String {
    let names: Vec<String> = points
        .iter()
        .map(|point| format!("pelo {}", spawn_point_name(*point)))
        .collect();
    let joined = match names.as_slice() {
        [] => return String::new(),
        [only] => only.clone(),
        [rest @ .., last] => format!("{} e {last}", rest.join(", ")),
    };
    format!("Entra {joined}")
}

pub fn highlight_label(
    highlight: Option<PreviewHighlight>,
    round: u32,
    balance: &WaveBalance,
) -> Option<String> {
    match highlight? {
        PreviewHighlight::Elite => {
            Some("Rodada de elite: inimigos pretos com mais vida e dano".to_string())
        }
        PreviewHighlight::Boss if round >= balance.boss_round => {
            Some("O chefe vem nesta onda!".to_string())
        }
        PreviewHighlight::Boss => Some(format!("O chefe chega na rodada {}!", balance.boss_round)),
    }
}

fn highlight_color(highlight: PreviewHighlight) -> Color {
    match highlight {
        PreviewHighlight::Elite => ELITE_COLOR,
        PreviewHighlight::Boss => BOSS_COLOR,
    }
}

fn text(content: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(content),
        TextFont::from_font_size(size),
        TextColor(color),
    )
}

fn spawn_preview_panel(mut commands: Commands) {
    commands.spawn((
        Name::new("WavePreview"),
        PreviewPanel,
        Node {
            display: Display::None,
            position_type: PositionType::Absolute,
            top: Val::Px(8.0),
            right: Val::Px(10.0),
            width: Val::Px(PANEL_WIDTH),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(4.0),
            padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
            border_radius: BorderRadius::all(Val::Px(8.0)),
            ..default()
        },
        BackgroundColor(PANEL_COLOR),
        Pickable::IGNORE,
    ));
}

fn unit_icon(
    asset_server: &AssetServer,
    layouts: &mut Assets<TextureAtlasLayout>,
    spec: EnemySpec,
    faction: Faction,
) -> ImageNode {
    let (file, frames) = unit_anim_file(spec.kind, UnitAnim::Idle);
    let frame = unit_frame(spec.kind);
    let path = format!(
        "tiny_swords/Units/{} Units/{file}",
        enemy_faction(spec, faction).folder()
    );
    let crop = (frame as f32 * ICON_CROP) as u32;
    let min = UVec2::splat((frame - crop) / 2);
    let mut layout = TextureAtlasLayout::new_empty(UVec2::new(frame * frames as u32, frame));
    layout.add_texture(URect::from_corners(min, min + UVec2::splat(crop)));
    ImageNode::from_atlas_image(
        asset_server.load(path),
        TextureAtlas {
            layout: layouts.add(layout),
            index: 0,
        },
    )
}

fn fill_panel(
    panel: &mut ChildSpawnerCommands,
    preview: &WavePreview,
    balance: &WaveBalance,
    asset_server: &AssetServer,
    layouts: &mut Assets<TextureAtlasLayout>,
) {
    panel.spawn(text(
        format!("Próxima onda · Rodada {}", preview.round),
        14.0,
        MUTED_COLOR,
    ));
    panel.spawn(text(
        faction_label(preview.faction),
        20.0,
        faction_color(preview.faction),
    ));
    if let (Some(highlight), Some(label)) = (
        preview.highlight,
        highlight_label(preview.highlight, preview.round, balance),
    ) {
        panel
            .spawn((
                Node {
                    padding: UiRect::axes(Val::Px(8.0), Val::Px(4.0)),
                    border_radius: BorderRadius::all(Val::Px(4.0)),
                    ..default()
                },
                BackgroundColor(highlight_color(highlight)),
            ))
            .with_child(text(label, 14.0, TEXT_COLOR));
    }
    for entry in &preview.entries {
        panel
            .spawn(Node {
                align_items: AlignItems::Center,
                column_gap: Val::Px(6.0),
                ..default()
            })
            .with_children(|row| {
                row.spawn((
                    unit_icon(asset_server, layouts, entry.spec, preview.faction),
                    Node {
                        width: Val::Px(ICON_SIZE),
                        height: Val::Px(ICON_SIZE),
                        ..default()
                    },
                ));
                row.spawn(text(entry_label(entry), 16.0, TEXT_COLOR));
            });
    }
    panel.spawn(text(
        entry_points_label(&preview.spawn_points),
        15.0,
        TEXT_COLOR,
    ));
}

fn entry_arrow(
    asset_server: &AssetServer,
    faction: Faction,
    point: usize,
) -> (Name, EntryArrow, Sprite, Transform) {
    let tile = SPAWN_TILES[point % SPAWN_TILES.len()];
    let base = tile_center(tile) + Vec2::new(ARROW_INSET * TILE, 0.0);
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
    balance: Res<Balance>,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    mut shown: Local<Option<WavePreview>>,
    panel: Single<Entity, With<PreviewPanel>>,
    arrows: Query<Entity, With<EntryArrow>>,
) {
    let preview = schedule
        .plan
        .as_ref()
        .map(|plan| wave_preview(plan, &balance.waves));
    if *shown == preview {
        return;
    }
    commands.entity(*panel).despawn_related::<Children>();
    for arrow in &arrows {
        commands.entity(arrow).despawn();
    }
    if let Some(preview) = &preview {
        commands.entity(*panel).with_children(|panel| {
            fill_panel(panel, preview, &balance.waves, &asset_server, &mut layouts);
        });
        for point in &preview.spawn_points {
            commands.spawn(entry_arrow(&asset_server, preview.faction, *point));
        }
    }
    *shown = preview;
}

fn show_preview_in_preparation(
    phase: Res<State<RunPhase>>,
    mut panel: Single<&mut Node, With<PreviewPanel>>,
    mut arrows: Query<&mut Visibility, With<EntryArrow>>,
) {
    let visible = *phase.get() == RunPhase::Preparation;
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
    use crate::round::{RoundState, StartSiegeNow, WaveEnemy, nearest_spawn_point};
    use crate::sim::Sim;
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
            entry_label(&entry(EnemySpec::boss(UnitKind::Lancer), 1)),
            "Chefe: Lanceiro"
        );
    }

    #[test]
    fn factions_have_portuguese_names() {
        assert_eq!(faction_label(Faction::Red), "Facção Vermelha");
        assert_eq!(faction_label(Faction::Yellow), "Facção Amarela");
        assert_eq!(faction_label(Faction::Purple), "Facção Roxa");
        assert_eq!(faction_label(Faction::Black), "Facção Preta");
    }

    #[test]
    fn entry_points_list_every_active_side() {
        assert_eq!(entry_points_label(&[0]), "Entra pelo Leste");
        assert_eq!(
            entry_points_label(&[0, 1]),
            "Entra pelo Leste e pelo Nordeste"
        );
        assert_eq!(
            entry_points_label(&[0, 1, 2]),
            "Entra pelo Leste, pelo Nordeste e pelo Sudeste"
        );
        assert_eq!(entry_points_label(&[]), "");
    }

    #[test]
    fn spawn_point_names_match_their_place_on_the_map() {
        assert!(SPAWN_TILES[1].y > SPAWN_TILES[0].y);
        assert!(SPAWN_TILES[2].y < SPAWN_TILES[0].y);
    }

    #[test]
    fn highlight_announces_elite_and_boss() {
        let b = WaveBalance::default();
        assert_eq!(highlight_label(None, 3, &b), None);
        assert!(
            highlight_label(Some(PreviewHighlight::Elite), 5, &b)
                .unwrap()
                .contains("elite")
        );
        assert_eq!(
            highlight_label(Some(PreviewHighlight::Boss), 13, &b).unwrap(),
            "O chefe chega na rodada 15!"
        );
        assert_eq!(
            highlight_label(Some(PreviewHighlight::Boss), 15, &b).unwrap(),
            "O chefe vem nesta onda!"
        );
    }

    type Tally = HashMap<(UnitKind, bool, bool), usize>;

    fn preview_tally(preview: &WavePreview) -> Tally {
        preview
            .entries
            .iter()
            .map(|e| ((e.spec.kind, e.spec.elite, e.spec.boss), e.count))
            .collect()
    }

    fn siege_matches_preview(round: u32) {
        let mut sim = Sim::with_balance(|b| b.waves.group_interval_secs = 0.5);
        sim.spawn_castle();
        sim.world_mut().resource_mut::<RoundState>().round = round;
        sim.start_rounds();
        let balance = sim.resource::<Balance>();
        let plan = sim.resource::<WaveSchedule>().plan.unwrap();
        let preview = wave_preview(&plan, &balance.waves);
        sim.run_secs(1.0);
        assert_eq!(
            sim.resource::<WaveSchedule>().plan.unwrap(),
            plan,
            "plan changed during preparation"
        );
        sim.world_mut().write_message(StartSiegeNow);
        let mut seen: HashMap<Entity, (UnitKind, bool, bool, Faction, usize)> = HashMap::new();
        sim.run_until(60.0, |sim| {
            let fresh: Vec<_> = sim
                .world_mut()
                .query::<(Entity, &WaveEnemy, &Faction, &Transform)>()
                .iter(sim.world())
                .map(|(e, w, f, t)| (e, *w, *f, t.translation.truncate()))
                .collect();
            for (entity, enemy, faction, pos) in fresh {
                seen.entry(entity).or_insert((
                    enemy.spec.kind,
                    enemy.spec.elite,
                    enemy.spec.boss,
                    faction,
                    nearest_spawn_point(pos),
                ));
            }
            sim.resource::<WaveSchedule>().pending_units() == 0
        });
        sim.step();
        let mut tally = Tally::new();
        let mut points: Vec<usize> = Vec::new();
        for (kind, elite, boss, faction, point) in seen.values() {
            *tally.entry((*kind, *elite, *boss)).or_default() += 1;
            let spec = EnemySpec {
                kind: *kind,
                elite: *elite,
                boss: *boss,
            };
            assert_eq!(*faction, enemy_faction(spec, preview.faction));
            points.push(*point);
        }
        points.sort_unstable();
        points.dedup();
        assert_eq!(tally, preview_tally(&preview), "round {round}");
        assert_eq!(points, preview.spawn_points, "round {round}");
    }

    #[test]
    fn siege_wave_is_exactly_the_preview() {
        for round in [1, 7, 10, 12] {
            siege_matches_preview(round);
        }
    }
}
