use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button};

use crate::core::balance::Balance;
use crate::meta::council_view::{
    CouncilSection, CouncilViewSet, SECTION_ART_SIZE, section_body, spawn_section_summary,
};
use crate::meta::loadout::RunLoadout;
use crate::meta::profile::Profile;
use crate::meta::relic_card::relic_art;
use crate::meta::relics::{RelicId, ToggleRelic, relic_slots};
use crate::rounds::RunPhase;
use crate::ui::kit::{INK, MUTED_INK, centered_text, slot_image};

pub struct RelicsSectionViewPlugin;

impl Plugin for RelicsSectionViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(press_relic_tile)
            .add_systems(
                OnEnter(RunPhase::Council),
                fill_relics_section.in_set(CouncilViewSet::Sections),
            )
            .add_systems(Update, fill_relic_shelf);
    }
}

#[derive(Component, Clone, Copy, Debug, Default)]
struct RelicShelf;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
struct RelicTile(RelicId);

const TILE_SIZE: f32 = 46.0;
const TILE_ART: f32 = 32.0;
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
    balance: Res<Balance>,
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
                spawn_collection(shelf, &asset_server, &balance, &profile, &loadout);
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

fn spawn_collection(
    shelf: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    balance: &Balance,
    profile: &Profile,
    loadout: &RunLoadout,
) {
    shelf
        .spawn(Node {
            flex_wrap: FlexWrap::Wrap,
            justify_content: JustifyContent::Center,
            column_gap: Val::Px(6.0),
            row_gap: Val::Px(6.0),
            width: Val::Percent(100.0),
            ..default()
        })
        .with_children(|grid| {
            for relic in &profile.relics {
                spawn_tile(grid, asset_server, *relic, loadout.relics.contains(relic));
            }
        });
    shelf.spawn(centered_text(
        slots_line(loadout.relics.len(), relic_slots(profile)),
        16.0,
        STAT_INK,
    ));
    match loadout.relics.as_slice() {
        [] => {
            shelf.spawn(centered_text("Nenhuma Relíquia equipada", 18.0, INK));
        }
        equipped => {
            for relic in equipped {
                shelf.spawn(centered_text(relic.name(), 19.0, INK));
                shelf.spawn(centered_text(
                    relic.description(&balance.relics),
                    14.0,
                    STAT_INK,
                ));
            }
        }
    }
    shelf.spawn(centered_text(
        "Clique numa Relíquia para equipar ou guardar.",
        13.0,
        MUTED_INK,
    ));
}

fn spawn_tile(
    grid: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    relic: RelicId,
    equipped: bool,
) {
    let tint = if equipped {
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
            width: Val::Px(TILE_SIZE),
            height: Val::Px(TILE_SIZE),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        shadow,
    ))
    .with_child(relic_art(asset_server, relic, TILE_ART, tint));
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

    #[test]
    fn slots_line_counts_equipped_relics() {
        assert_eq!(slots_line(0, 1), "Espaço de Relíquia: 0/1");
        assert_eq!(slots_line(1, 2), "Espaços de Relíquia: 1/2");
    }
}
