use bevy::prelude::*;

use crate::meta::codex::{CodexEntry, CodexPage, codex_count, codex_entries};
use crate::meta::council_view::{ChroniclesSection, CouncilViewSet, chronicles_body};
use crate::meta::profile::Profile;
use crate::rounds::RunPhase;
use crate::ui::hand_view::card_art;
use crate::ui::kit::{
    INK, Skin, Tint, bold_text, centered_text, skin_image, skin_image_scaled, text,
};

pub struct CodexViewPlugin;

impl Plugin for CodexViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(RunPhase::Council),
            fill_codex.in_set(CouncilViewSet::Sections),
        );
    }
}

const COLUMNS: f32 = 4.0;
const TILE_SIZE: Vec2 = Vec2::new(294.0, 106.0);
const TILE_GAP: f32 = 8.0;
const TILE_CORNER_SCALE: f32 = 0.18;
const ART_SIZE: f32 = 38.0;
const RIBBON_SIZE: Vec2 = Vec2::new(300.0, 46.0);
const HIDDEN_TINT: Color = Color::srgb(0.42, 0.4, 0.38);
const SILHOUETTE: Color = Color::srgba(0.1, 0.08, 0.07, 0.55);
const SILHOUETTE_SIZE: Vec2 = Vec2::new(46.0, 62.0);
const SILHOUETTE_INK: Color = Color::srgb(0.62, 0.58, 0.52);
const LEGENDARY_INK: Color = Color::srgb(0.42, 0.16, 0.6);
const INGREDIENT_INK: Color = Color::srgb(0.45, 0.22, 0.08);

pub fn codex_heading(profile: &Profile) -> String {
    format!("Códice · {}", codex_count(profile))
}

fn fill_codex(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    profile: Res<Profile>,
    sections: Query<(Entity, &ChroniclesSection)>,
) {
    let Some(body) = chronicles_body(&sections, ChroniclesSection::Codex) else {
        return;
    };
    commands.entity(body).with_children(|body| {
        spawn_heading(body, &asset_server, &profile);
        body.spawn(Node {
            width: Val::Px(COLUMNS * TILE_SIZE.x + (COLUMNS - 1.0) * TILE_GAP),
            flex_wrap: FlexWrap::Wrap,
            justify_content: JustifyContent::Center,
            column_gap: Val::Px(TILE_GAP),
            row_gap: Val::Px(TILE_GAP),
            ..default()
        })
        .with_children(|grid| {
            for entry in codex_entries(&profile) {
                match entry {
                    CodexEntry::Discovered(page) => spawn_page(grid, &asset_server, &page),
                    CodexEntry::Hidden => spawn_silhouette(grid, &asset_server),
                }
            }
        });
    });
}

fn spawn_heading(body: &mut ChildSpawnerCommands, asset_server: &AssetServer, profile: &Profile) {
    body.spawn((
        Node {
            width: Val::Px(RIBBON_SIZE.x),
            height: Val::Px(RIBBON_SIZE.y),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            padding: UiRect::bottom(Val::Px(8.0)),
            flex_shrink: 0.0,
            ..default()
        },
        skin_image(asset_server, Skin::Ribbon(Tint::Purple)),
    ))
    .with_child(bold_text(codex_heading(profile), 20.0));
}

fn tile_node() -> Node {
    Node {
        width: Val::Px(TILE_SIZE.x),
        height: Val::Px(TILE_SIZE.y),
        flex_direction: FlexDirection::Column,
        padding: UiRect::new(Val::Px(10.0), Val::Px(10.0), Val::Px(5.0), Val::Px(7.0)),
        row_gap: Val::Px(2.0),
        ..default()
    }
}

fn spawn_page(grid: &mut ChildSpawnerCommands, asset_server: &AssetServer, page: &CodexPage) {
    grid.spawn((
        Name::new(page.name),
        tile_node(),
        skin_image_scaled(asset_server, Skin::Paper, TILE_CORNER_SCALE),
    ))
    .with_children(|tile| {
        tile.spawn(Node {
            column_gap: Val::Px(8.0),
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|header| {
            spawn_art(header, asset_server, page);
            header
                .spawn(Node {
                    flex_direction: FlexDirection::Column,
                    flex_shrink: 1.0,
                    ..default()
                })
                .with_children(|title| {
                    title.spawn(text(page.name, 17.0, LEGENDARY_INK));
                    title.spawn(text(page.ingredients.clone(), 12.0, INGREDIENT_INK));
                });
        });
        tile.spawn(text(page.effect, 12.0, INK));
    });
}

fn spawn_art(header: &mut ChildSpawnerCommands, asset_server: &AssetServer, page: &CodexPage) {
    let art = card_art(page.fusion.card());
    let mut image = ImageNode::new(asset_server.load(art.path));
    image.rect = art.frame.map(|[x0, y0, x1, y1]| Rect::new(x0, y0, x1, y1));
    header
        .spawn(Node {
            width: Val::Px(ART_SIZE),
            height: Val::Px(ART_SIZE),
            flex_shrink: 0.0,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        })
        .with_child((
            image,
            Node {
                max_width: Val::Px(ART_SIZE),
                max_height: Val::Px(ART_SIZE),
                ..default()
            },
        ));
}

fn spawn_silhouette(grid: &mut ChildSpawnerCommands, asset_server: &AssetServer) {
    let mut paper = skin_image_scaled(asset_server, Skin::Paper, TILE_CORNER_SCALE);
    paper.color = HIDDEN_TINT;
    grid.spawn((
        Name::new("Fusão não descoberta"),
        Node {
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..tile_node()
        },
        paper,
    ))
    .with_children(|tile| {
        tile.spawn((
            Node {
                width: Val::Px(SILHOUETTE_SIZE.x),
                height: Val::Px(SILHOUETTE_SIZE.y),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border_radius: BorderRadius::all(Val::Px(6.0)),
                ..default()
            },
            BackgroundColor(SILHOUETTE),
        ))
        .with_child(centered_text("?", 30.0, SILHOUETTE_INK));
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::fusions::Fusion;

    #[test]
    fn the_heading_counts_discoveries_over_the_catalog() {
        let mut profile = Profile::default();
        profile.discover(Fusion::IronFortress);
        assert_eq!(
            codex_heading(&profile),
            format!("Códice · 1/{}", Fusion::ALL.len())
        );
    }
}
