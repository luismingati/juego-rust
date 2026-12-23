use bevy::picking::hover::Hovered;
use bevy::prelude::*;

use crate::ui::hud::TOP_BAR_HEIGHT;
use crate::ui::kit::{ALERT_INK, INK, Skin, set_display, skin_image, text};

pub struct HudNotePlugin;

impl Plugin for HudNotePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (write_notes, show_hovered_notes).chain());
    }
}

#[derive(Component, Clone, Debug, Default, PartialEq, Eq)]
#[require(Hovered)]
pub struct HudNote {
    pub title: String,
    pub rule: String,
}

#[derive(Component)]
pub struct PinnedNote;

#[derive(Component)]
struct NotePaper;

const NOTE_WIDTH: f32 = 300.0;
const NOTE_TOP: f32 = TOP_BAR_HEIGHT - 8.0;

fn write_notes(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    notes: Query<(Entity, &HudNote, Option<&Children>), Changed<HudNote>>,
    papers: Query<(), With<NotePaper>>,
) {
    for (badge, note, children) in &notes {
        for child in children.into_iter().flatten() {
            if papers.contains(*child) {
                commands.entity(*child).despawn();
            }
        }
        commands.entity(badge).with_children(|badge| {
            badge
                .spawn((
                    NotePaper,
                    Node {
                        display: Display::None,
                        position_type: PositionType::Absolute,
                        top: Val::Px(NOTE_TOP),
                        left: Val::Px(0.0),
                        width: Val::Px(NOTE_WIDTH),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(2.0),
                        padding: UiRect::axes(Val::Px(20.0), Val::Px(16.0)),
                        ..default()
                    },
                    skin_image(&asset_server, Skin::Paper),
                    GlobalZIndex(9),
                    Pickable::IGNORE,
                ))
                .with_children(|paper| {
                    paper.spawn((text(&note.title, 15.0, ALERT_INK), Pickable::IGNORE));
                    paper.spawn((text(&note.rule, 14.0, INK), Pickable::IGNORE));
                });
        });
    }
}

fn show_hovered_notes(
    badges: Query<(&Hovered, &Children, Has<PinnedNote>), With<HudNote>>,
    mut papers: Query<&mut Node, With<NotePaper>>,
) {
    for (hovered, children, pinned) in &badges {
        for child in children.iter() {
            if let Ok(mut paper) = papers.get_mut(child) {
                set_display(&mut paper, hovered.get() || pinned);
            }
        }
    }
}
