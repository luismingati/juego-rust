use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::Button;

use crate::meta::relics::{RelicBalance, RelicId, RelicRarity};
use crate::ui::kit::{CREAM, MUTED_CREAM, Skin, Tint, bold_text, centered_text, skin_image};

pub const RELIC_CARD_SIZE: Vec2 = Vec2::new(160.0, 214.0);
const RELIC_ART_HEIGHT: f32 = 64.0;
const CHOSEN_GLOW: Color = Color::srgb(1.0, 0.86, 0.35);
const FADED_TINT: Color = Color::srgba(0.55, 0.55, 0.55, 1.0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RelicCardLook {
    Open,
    Chosen,
    Faded,
}

pub fn rarity_tint(rarity: RelicRarity) -> Tint {
    match rarity {
        RelicRarity::Common => Tint::Blue,
        RelicRarity::Rare => Tint::Yellow,
        RelicRarity::Legendary => Tint::Purple,
    }
}

pub fn rarity_color(rarity: RelicRarity) -> Color {
    match rarity {
        RelicRarity::Common => Color::srgb(0.32, 0.55, 0.85),
        RelicRarity::Rare => Color::srgb(0.95, 0.72, 0.18),
        RelicRarity::Legendary => Color::srgb(0.68, 0.36, 0.9),
    }
}

pub fn rarity_ink(rarity: RelicRarity) -> Color {
    match rarity {
        RelicRarity::Common => Color::srgb(0.16, 0.3, 0.55),
        RelicRarity::Rare => Color::srgb(0.6, 0.38, 0.02),
        RelicRarity::Legendary => Color::srgb(0.42, 0.16, 0.6),
    }
}

pub fn rarity_glow(rarity: RelicRarity) -> BoxShadow {
    match rarity {
        RelicRarity::Common => BoxShadow::default(),
        _ => BoxShadow::new(
            rarity_color(rarity),
            Val::ZERO,
            Val::ZERO,
            Val::Px(2.0),
            Val::Px(12.0),
        ),
    }
}

pub fn relic_art(
    asset_server: &AssetServer,
    relic: RelicId,
    height: f32,
    tint: Color,
) -> impl Bundle {
    let art = relic.art();
    let mut image = ImageNode::new(asset_server.load(art.path)).with_color(tint);
    image.rect = art.frame.map(|[x0, y0, x1, y1]| Rect::new(x0, y0, x1, y1));
    (
        image,
        Node {
            height: Val::Px(height),
            max_width: Val::Px(RELIC_CARD_SIZE.x - 40.0),
            ..default()
        },
    )
}

pub fn spawn_relic_card(
    parent: &mut ChildSpawnerCommands,
    asset_server: &AssetServer,
    balance: &RelicBalance,
    relic: RelicId,
    look: RelicCardLook,
    extra: impl Bundle,
) {
    let tint = match look {
        RelicCardLook::Faded => FADED_TINT,
        _ => Color::WHITE,
    };
    let text_color = match look {
        RelicCardLook::Faded => MUTED_CREAM,
        _ => CREAM,
    };
    let shadow = match look {
        RelicCardLook::Chosen => BoxShadow::new(
            CHOSEN_GLOW,
            Val::ZERO,
            Val::ZERO,
            Val::Px(4.0),
            Val::Px(14.0),
        ),
        RelicCardLook::Open => rarity_glow(relic.rarity()),
        RelicCardLook::Faded => BoxShadow::default(),
    };
    let mut paper = skin_image(asset_server, Skin::SpecialPaper);
    paper.color = tint;
    parent
        .spawn((
            Button,
            Hovered::default(),
            Node {
                width: Val::Px(RELIC_CARD_SIZE.x),
                height: Val::Px(RELIC_CARD_SIZE.y),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(4.0),
                padding: UiRect::new(Val::Px(16.0), Val::Px(16.0), Val::Px(0.0), Val::Px(16.0)),
                ..default()
            },
            paper,
            shadow,
            extra,
        ))
        .with_children(|body| {
            let mut ribbon = skin_image(asset_server, Skin::Ribbon(rarity_tint(relic.rarity())));
            ribbon.color = tint;
            body.spawn((
                Node {
                    width: Val::Px(RELIC_CARD_SIZE.x - 6.0),
                    height: Val::Px(40.0),
                    margin: UiRect::top(Val::Px(-16.0)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    padding: UiRect::bottom(Val::Px(7.0)),
                    flex_shrink: 0.0,
                    ..default()
                },
                ribbon,
            ))
            .with_child(bold_text(relic.rarity().label(), 14.0));
            body.spawn(Node {
                width: Val::Percent(100.0),
                height: Val::Px(RELIC_ART_HEIGHT + 4.0),
                flex_shrink: 0.0,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            })
            .with_child(relic_art(asset_server, relic, RELIC_ART_HEIGHT, tint));
            body.spawn(centered_text(relic.name(), 17.0, text_color));
            body.spawn(centered_text(relic.description(balance), 13.0, text_color));
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_rarity_has_its_own_ribbon() {
        let tints = [
            rarity_tint(RelicRarity::Common),
            rarity_tint(RelicRarity::Rare),
            rarity_tint(RelicRarity::Legendary),
        ];
        assert_ne!(tints[0], tints[1]);
        assert_ne!(tints[1], tints[2]);
        assert_ne!(tints[0], tints[2]);
        assert_ne!(
            rarity_color(RelicRarity::Rare),
            rarity_color(RelicRarity::Legendary)
        );
        assert_eq!(rarity_glow(RelicRarity::Common), BoxShadow::default());
        assert_ne!(rarity_glow(RelicRarity::Legendary), BoxShadow::default());
    }
}
