use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button};

use crate::cards::fusions::Fusion;
use crate::core::balance::Balance;
use crate::meta::codex::{CodexEntry, CodexPage, codex_count, codex_entries};
use crate::meta::council_view::{ChroniclesSection, CouncilViewSet, chronicles_body};
use crate::meta::profile::Profile;
use crate::rounds::RunPhase;
use crate::ui::hand_view::card_art;
use crate::ui::kit::{
    INK, Skin, Tint, bold_text, centered_text, set_display, skin_image, skin_image_scaled, text,
};

pub struct CodexViewPlugin;

impl Plugin for CodexViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TappedPage>()
            .add_systems(
                OnEnter(RunPhase::Council),
                (close_page, fill_codex.in_set(CouncilViewSet::Sections)),
            )
            .add_systems(Update, show_effects.run_if(in_state(RunPhase::Council)))
            .add_observer(tap_page);
    }
}

const COLUMNS: usize = 6;
const TILE_SIZE: Vec2 = Vec2::new(200.0, 106.0);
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

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TappedPage(pub Option<Fusion>);

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
struct PageTile(Fusion);

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
struct PageSide {
    fusion: Fusion,
    effect: bool,
}

pub fn toggled_page(open: Option<Fusion>, tapped: Fusion) -> Option<Fusion> {
    (open != Some(tapped)).then_some(tapped)
}

pub fn shown_effect(hovered: Option<Fusion>, tapped: Option<Fusion>) -> Option<Fusion> {
    hovered.or(tapped)
}

pub fn grid_size(tiles: usize) -> Vec2 {
    let span = |count: usize, side: f32| count as f32 * (side + TILE_GAP) - TILE_GAP;
    Vec2::new(
        span(COLUMNS, TILE_SIZE.x),
        span(tiles.div_ceil(COLUMNS), TILE_SIZE.y),
    )
}

fn close_page(mut tapped: ResMut<TappedPage>) {
    *tapped = TappedPage::default();
}

fn tap_page(activate: On<Activate>, tiles: Query<&PageTile>, mut tapped: ResMut<TappedPage>) {
    if let Ok(tile) = tiles.get(activate.event().entity) {
        tapped.0 = toggled_page(tapped.0, tile.0);
    }
}

fn show_effects(
    tapped: Res<TappedPage>,
    tiles: Query<(&PageTile, &Hovered)>,
    mut sides: Query<(&PageSide, &mut Node)>,
) {
    let hovered = tiles
        .iter()
        .find(|(_, hovered)| hovered.get())
        .map(|(tile, _)| tile.0);
    let open = shown_effect(hovered, tapped.0);
    for (side, mut node) in &mut sides {
        set_display(&mut node, side.effect == (open == Some(side.fusion)));
    }
}

pub fn codex_heading(profile: &Profile) -> String {
    format!("Códice · {}", codex_count(profile))
}

fn fill_codex(
    mut commands: Commands,
    balance: Res<Balance>,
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
            width: Val::Px(grid_size(COLUMNS).x),
            flex_wrap: FlexWrap::Wrap,
            justify_content: JustifyContent::Center,
            column_gap: Val::Px(TILE_GAP),
            row_gap: Val::Px(TILE_GAP),
            ..default()
        })
        .with_children(|grid| {
            for entry in codex_entries(&profile, &balance) {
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
        PageTile(page.fusion),
        Button,
        Hovered::default(),
        tile_node(),
        skin_image_scaled(asset_server, Skin::Paper, TILE_CORNER_SCALE),
    ))
    .with_children(|tile| {
        tile.spawn(Node {
            column_gap: Val::Px(6.0),
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|header| {
            spawn_art(header, asset_server, page);
            header
                .spawn(Node {
                    flex_shrink: 1.0,
                    ..default()
                })
                .with_child(text(page.name, 15.0, LEGENDARY_INK));
        });
        for (effect, content, ink) in [
            (false, page.ingredients.as_str(), INGREDIENT_INK),
            (true, page.effect.as_str(), INK),
        ] {
            tile.spawn((
                PageSide {
                    fusion: page.fusion,
                    effect,
                },
                Node {
                    display: match effect {
                        true => Display::None,
                        false => Display::Flex,
                    },
                    ..default()
                },
            ))
            .with_child(text(content, 12.0, ink));
        }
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
    use crate::meta::council_view::PAGE_HEIGHT;

    const FEATS_ROOM: f32 = 60.0;
    const SCREEN_WIDTH: f32 = 1280.0;

    #[test]
    fn the_heading_counts_discoveries_over_the_catalog() {
        let mut profile = Profile::default();
        profile.discover(Fusion::IronFortress);
        assert_eq!(
            codex_heading(&profile),
            format!("Códice · 1/{}", Fusion::ALL.len())
        );
    }

    #[test]
    fn eighteen_pages_fit_beside_the_feats_without_scrolling() {
        let grid = grid_size(18);
        assert_eq!(grid_size(17), grid);
        assert!(grid.x <= SCREEN_WIDTH - 2.0 * TILE_GAP);
        assert!(grid.y + RIBBON_SIZE.y + TILE_GAP + FEATS_ROOM <= PAGE_HEIGHT);
    }

    #[test]
    fn the_effect_shows_under_the_cursor_or_after_a_tap_and_a_second_tap_hides_it() {
        let (rain, legion) = (Fusion::EternalRain, Fusion::MartyrLegion);
        assert_eq!(shown_effect(None, None), None);
        assert_eq!(shown_effect(None, Some(rain)), Some(rain));
        assert_eq!(shown_effect(Some(legion), Some(rain)), Some(legion));
        assert_eq!(toggled_page(None, rain), Some(rain));
        assert_eq!(toggled_page(Some(legion), rain), Some(rain));
        assert_eq!(toggled_page(Some(rain), rain), None);
    }
}
