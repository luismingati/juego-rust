use bevy::prelude::*;

use crate::meta::crests::crest_name;
use crate::meta::loadout::RunLoadout;
use crate::ui::hud::HudBadgeSlot;
use crate::ui::kit::{Icon, bold_text, icon, set_display, set_text};

pub struct CrestHudViewPlugin;

impl Plugin for CrestHudViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (attach_crest_badge, refresh_crest_badge).chain());
    }
}

#[derive(Component)]
struct CrestBadge;

#[derive(Component)]
struct CrestBadgeLabel;

const BADGE_ICON_SIZE: f32 = 28.0;
const BADGE_FONT_SIZE: f32 = 20.0;

pub fn attach_crest_badge(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    slots: Query<Entity, Added<HudBadgeSlot>>,
) {
    for slot in &slots {
        commands.entity(slot).with_children(|slot| {
            slot.spawn((
                CrestBadge,
                Node {
                    display: Display::None,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(6.0),
                    ..default()
                },
            ))
            .with_children(|badge| {
                badge.spawn(icon(&asset_server, Icon::Shield, BADGE_ICON_SIZE));
                badge.spawn((CrestBadgeLabel, bold_text("", BADGE_FONT_SIZE)));
            });
        });
    }
}

fn refresh_crest_badge(
    loadout: Res<RunLoadout>,
    mut badges: Query<&mut Node, With<CrestBadge>>,
    mut labels: Query<&mut Text, With<CrestBadgeLabel>>,
) {
    for mut node in &mut badges {
        set_display(&mut node, loadout.crest > 0);
    }
    for mut label in &mut labels {
        set_text(&mut label, crest_name(loadout.crest));
    }
}
