use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button};

use crate::core::balance::Balance;
use crate::meta::council_view::{
    CouncilSection, CouncilViewSet, SECTION_ART_SIZE, section_body, spawn_section_summary,
};
use crate::meta::loadout::RunLoadout;
use crate::meta::profile::Profile;
use crate::meta::relic_card::{rarity_color, rarity_ink, relic_art};
use crate::meta::relics::{
    RelicBalance, RelicId, SlotMilestone, ToggleRelic, relic_conflict, relic_slots,
};
use crate::rounds::RunPhase;
use crate::ui::kit::{INK, MUTED_INK, centered_text, set_text, slot_image};

pub struct RelicsSectionViewPlugin;

impl Plugin for RelicsSectionViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(press_relic_tile)
            .add_systems(
                OnEnter(RunPhase::Council),
                fill_relics_section.in_set(CouncilViewSet::Sections),
            )
            .add_systems(Update, (fill_relic_shelf, describe_pointed_relic).chain());
    }
}

#[derive(Component, Clone, Copy, Debug, Default)]
struct RelicShelf;

#[derive(Component)]
struct RelicDetail;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
struct RelicTile(RelicId);

const TILE_SIZE: f32 = 46.0;
const TILE_ART: f32 = 32.0;
const SLOT_WIDTH: f32 = 80.0;
const COLLECTION_TILE: f32 = 36.0;
const COLLECTION_ART: f32 = 24.0;
const SLOTS_WIDTH: f32 = 256.0;
const COLLECTION_WIDTH: f32 = 420.0;
const DETAIL_HEIGHT: f32 = 34.0;
const UNFIT_TINT: Color = Color::srgba(0.25, 0.22, 0.2, 0.45);
const LOCKED_TINT: Color = Color::srgba(0.6, 0.6, 0.6, 0.7);
const EQUIPPED_GLOW: Color = Color::srgb(1.0, 0.86, 0.35);
const STAT_INK: Color = Color::srgb(0.45, 0.22, 0.08);

pub fn slots_line(equipped: usize, slots: usize) -> String {
    let word = if slots == 1 { "Espaço" } else { "Espaços" };
    format!("{word} de Relíquia: {equipped}/{slots}")
}

fn fill_relics_section(mut commands: Commands, sections: Query<(Entity, &CouncilSection)>) {
    let Some(body) = section_body(&sections, CouncilSection::Relics) else {
        return;
    };
    commands.entity(body).with_children(|body| {
        body.spawn((
            RelicShelf,
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(8.0),
                width: Val::Percent(100.0),
                ..default()
            },
        ));
    });
}

fn fill_relic_shelf(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    profile: Res<Profile>,
    loadout: Res<RunLoadout>,
    shelves: Query<(Entity, Ref<RelicShelf>)>,
) {
    for (shelf, marker) in &shelves {
        if !marker.is_added() && !loadout.is_changed() && !profile.is_changed() {
            continue;
        }
        commands.entity(shelf).despawn_related::<Children>();
        commands.entity(shelf).with_children(|shelf| {
            if profile.relics.is_empty() {
                spawn_empty_collection(shelf, &asset_server, relic_slots(&profile));
            } else {
                spawn_collection(shelf, &asset_server, &profile, &loadout);
            }
        });
    }
}

fn spawn_empty_collection(
    shelf: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    slots: usize,
) {
    let art = (
        slot_image(asset_server),
        Node {
            width: Val::Px(SECTION_ART_SIZE),
            height: Val::Px(SECTION_ART_SIZE),
            ..default()
        },
    );
    spawn_section_summary(
        shelf,
        art,
        "Nenhuma Relíquia",
        &slots_line(0, slots),
        "Relíquias são conquistadas no Tributo, ao fim de cada run.",
    );
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotView {
    Equipped(RelicId),
    Free,
    Locked(&'static str),
}

pub fn slot_views(profile: &Profile, equipped: &[RelicId]) -> Vec<SlotView> {
    let mut worn = equipped.iter().copied();
    SlotMilestone::ALL
        .into_iter()
        .map(|milestone| match milestone.reached(profile) {
            false => SlotView::Locked(milestone.condition()),
            true => worn.next().map_or(SlotView::Free, SlotView::Equipped),
        })
        .collect()
}

pub fn owned_in_catalog_order(profile: &Profile) -> Vec<RelicId> {
    RelicId::ALL
        .into_iter()
        .filter(|relic| profile.owns(*relic))
        .collect()
}

fn spawn_collection(
    shelf: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    profile: &Profile,
    loadout: &RunLoadout,
) {
    shelf
        .spawn(Node {
            align_items: AlignItems::Center,
            column_gap: Val::Px(14.0),
            ..default()
        })
        .with_children(|row| {
            row.spawn(shelf_column(SLOTS_WIDTH)).with_children(|slots| {
                slots.spawn(centered_text(
                    slots_line(loadout.relics.len(), relic_slots(profile)),
                    15.0,
                    STAT_INK,
                ));
                slots
                    .spawn(Node {
                        column_gap: Val::Px(6.0),
                        ..default()
                    })
                    .with_children(|row| {
                        for slot in slot_views(profile, &loadout.relics) {
                            spawn_slot(row, asset_server, slot);
                        }
                    });
            });
            row.spawn(shelf_column(COLLECTION_WIDTH))
                .with_children(|collection| {
                    collection
                        .spawn(Node {
                            flex_wrap: FlexWrap::Wrap,
                            justify_content: JustifyContent::Center,
                            column_gap: Val::Px(5.0),
                            row_gap: Val::Px(5.0),
                            ..default()
                        })
                        .with_children(|grid| {
                            for relic in owned_in_catalog_order(profile) {
                                let equipped = loadout.relics.contains(&relic);
                                let fits = relic_conflict(relic, loadout).is_none();
                                spawn_tile(grid, asset_server, relic, equipped, fits);
                            }
                        });
                    collection
                        .spawn(Node {
                            height: Val::Px(DETAIL_HEIGHT),
                            ..default()
                        })
                        .with_child((RelicDetail, centered_text("", 13.0, STAT_INK)));
                });
        });
}

fn shelf_column(width: f32) -> Node {
    Node {
        width: Val::Px(width),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: Val::Px(5.0),
        ..default()
    }
}

pub fn relic_detail(
    pointed: Option<RelicId>,
    owned: &[RelicId],
    loadout: &RunLoadout,
    balance: &RelicBalance,
) -> String {
    let unfit = |relic: &RelicId| relic_conflict(*relic, loadout).is_some();
    let shown = pointed
        .or_else(|| owned.iter().copied().find(unfit))
        .or_else(|| loadout.relics.last().copied());
    let Some(relic) = shown else {
        return "Clique numa Relíquia para equipar ou guardar.".to_string();
    };
    match relic_conflict(relic, loadout) {
        Some(reason) => format!("{} fica de fora: {reason}.", relic.name()),
        None => format!("{}: {}", relic.name(), relic.description(balance)),
    }
}

fn describe_pointed_relic(
    balance: Res<Balance>,
    profile: Res<Profile>,
    loadout: Res<RunLoadout>,
    tiles: Query<(&RelicTile, &Hovered)>,
    mut details: Query<&mut Text, With<RelicDetail>>,
) {
    let pointed = tiles
        .iter()
        .find(|(_, hovered)| hovered.get())
        .map(|(tile, _)| tile.0);
    let owned = owned_in_catalog_order(&profile);
    for mut detail in &mut details {
        let wanted = relic_detail(pointed, &owned, &loadout, &balance.relics);
        set_text(&mut detail, wanted);
    }
}

fn spawn_slot(row: &mut ChildSpawnerCommands, asset_server: &AssetServer, slot: SlotView) {
    let caption = match slot {
        SlotView::Equipped(relic) => relic.name(),
        SlotView::Free => "Livre",
        SlotView::Locked(condition) => condition,
    };
    let caption_ink = match slot {
        SlotView::Equipped(relic) => rarity_ink(relic.rarity()),
        SlotView::Free => INK,
        SlotView::Locked(_) => MUTED_INK,
    };
    let mut frame = slot_image(asset_server);
    if let SlotView::Locked(_) = slot {
        frame.color = LOCKED_TINT;
    }
    row.spawn(Node {
        width: Val::Px(SLOT_WIDTH),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: Val::Px(2.0),
        ..default()
    })
    .with_children(|column| {
        column
            .spawn((
                frame,
                Node {
                    width: Val::Px(TILE_SIZE),
                    height: Val::Px(TILE_SIZE),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
            ))
            .with_children(|frame| match slot {
                SlotView::Equipped(relic) => {
                    frame.spawn(relic_art(asset_server, relic, TILE_ART, Color::WHITE));
                }
                SlotView::Locked(_) => {
                    frame.spawn(centered_text("?", 20.0, MUTED_INK));
                }
                SlotView::Free => {}
            });
        column.spawn(centered_text(caption, 11.0, caption_ink));
    });
}

fn spawn_tile(
    grid: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    relic: RelicId,
    equipped: bool,
    fits: bool,
) {
    let tint = if !fits {
        UNFIT_TINT
    } else if equipped {
        Color::WHITE
    } else {
        Color::srgba(1.0, 1.0, 1.0, 0.55)
    };
    let shadow = if equipped {
        BoxShadow::new(
            EQUIPPED_GLOW,
            Val::ZERO,
            Val::ZERO,
            Val::Px(3.0),
            Val::Px(10.0),
        )
    } else {
        BoxShadow::default()
    };
    grid.spawn((
        Button,
        Hovered::default(),
        RelicTile(relic),
        slot_image(asset_server),
        Node {
            width: Val::Px(COLLECTION_TILE),
            height: Val::Px(COLLECTION_TILE),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: UiRect::all(Val::Px(2.0)),
            border_radius: BorderRadius::all(Val::Px(6.0)),
            ..default()
        },
        BorderColor::all(rarity_color(relic.rarity())),
        shadow,
    ))
    .with_child(relic_art(asset_server, relic, COLLECTION_ART, tint));
}

fn press_relic_tile(
    activate: On<Activate>,
    tiles: Query<&RelicTile>,
    mut toggle: MessageWriter<ToggleRelic>,
) {
    if let Ok(RelicTile(relic)) = tiles.get(activate.event().entity) {
        toggle.write(ToggleRelic(*relic));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::meta::trials::Trial;

    #[test]
    fn slots_line_counts_equipped_relics() {
        assert_eq!(slots_line(0, 1), "Espaço de Relíquia: 0/1");
        assert_eq!(slots_line(1, 2), "Espaços de Relíquia: 1/2");
    }

    #[test]
    fn slots_show_equipped_free_and_locked_with_their_condition() {
        let winner = Profile {
            victories: 1,
            relics: vec![RelicId::Mill, RelicId::WarHorn],
            ..Profile::default()
        };
        assert_eq!(
            slot_views(&winner, &[RelicId::WarHorn]),
            [
                SlotView::Equipped(RelicId::WarHorn),
                SlotView::Free,
                SlotView::Locked("Vença no Brasão III"),
            ]
        );
        assert_eq!(
            slot_views(&Profile::default(), &[]),
            [
                SlotView::Free,
                SlotView::Locked("Vença uma run"),
                SlotView::Locked("Vença no Brasão III"),
            ]
        );
    }

    #[test]
    fn the_detail_answers_the_pointer_then_what_does_not_fit_then_what_is_equipped() {
        let balance = RelicBalance::default();
        let owned = [RelicId::Mill, RelicId::RoyalSeal];
        let mut loadout = RunLoadout::default();
        let detail =
            |pointed, loadout: &RunLoadout| relic_detail(pointed, &owned, loadout, &balance);
        assert!(detail(None, &loadout).starts_with("Clique"));
        loadout.relics = vec![RelicId::Mill];
        assert!(detail(None, &loadout).starts_with("Moinho: "));
        assert!(detail(Some(RelicId::RoyalSeal), &loadout).starts_with("Selo Real: "));
        loadout.trial = Some(Trial::Lawless);
        assert_eq!(
            detail(None, &loadout),
            "Selo Real fica de fora: esta Provação não tem Decretos."
        );
        assert!(detail(Some(RelicId::Mill), &loadout).starts_with("Moinho: "));
    }

    #[test]
    fn collection_follows_the_catalog_order() {
        let profile = Profile {
            relics: vec![RelicId::WarHorn, RelicId::Mill, RelicId::RoyalSeal],
            ..Profile::default()
        };
        assert_eq!(
            owned_in_catalog_order(&profile),
            [RelicId::Mill, RelicId::RoyalSeal, RelicId::WarHorn]
        );
    }
}
