use bevy::prelude::*;

use crate::ui::kit::{CREAM, shadowed_text};
use crate::units::battle_cry::BattleCry;
use crate::world::camera_shake::CameraShake;

pub struct BattleCryViewPlugin;

impl Plugin for BattleCryViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (shout_battle_cry, fade_battle_cry).chain());
    }
}

#[derive(Component, Clone, Debug)]
struct BattleCryBanner {
    shown_for: f32,
}

const CRY_TEXT: &str = "Ao ataque!";
const CRY_FONT_SIZE: f32 = 72.0;
const CRY_SECS: f32 = 1.0;
const CRY_FADE_IN_SECS: f32 = 0.15;
const CRY_TOP: f32 = 30.0;
const CRY_TRAUMA: f32 = 0.45;
const CRY_GROWTH: f32 = 0.15;

pub fn cry_alpha(shown_for: f32) -> f32 {
    let fade_in = (shown_for / CRY_FADE_IN_SECS).clamp(0.0, 1.0);
    let fade_out = ((CRY_SECS - shown_for) / (CRY_SECS - CRY_FADE_IN_SECS)).clamp(0.0, 1.0);
    fade_in.min(fade_out.sqrt())
}

fn shout_battle_cry(
    mut commands: Commands,
    mut cries: MessageReader<BattleCry>,
    mut shake: ResMut<CameraShake>,
    banners: Query<Entity, With<BattleCryBanner>>,
) {
    if cries.read().count() == 0 {
        return;
    }
    for banner in &banners {
        commands.entity(banner).despawn();
    }
    shake.jolt(CRY_TRAUMA);
    commands
        .spawn((
            Name::new("BattleCry"),
            BattleCryBanner { shown_for: 0.0 },
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                top: Val::Percent(CRY_TOP),
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
            GlobalZIndex(5),
        ))
        .with_child((
            shadowed_text(CRY_TEXT, CRY_FONT_SIZE, CREAM.with_alpha(0.0)),
            UiTransform::default(),
        ));
}

fn fade_battle_cry(
    mut commands: Commands,
    time: Res<Time<Real>>,
    mut banners: Query<(Entity, &mut BattleCryBanner, &Children)>,
    mut texts: Query<(&mut TextColor, &mut UiTransform)>,
) {
    for (entity, mut banner, children) in &mut banners {
        banner.shown_for += time.delta_secs();
        if banner.shown_for >= CRY_SECS {
            commands.entity(entity).despawn();
            continue;
        }
        let alpha = cry_alpha(banner.shown_for);
        let scale = 1.0 + CRY_GROWTH * (banner.shown_for / CRY_SECS);
        for child in children {
            if let Ok((mut color, mut transform)) = texts.get_mut(*child) {
                color.0 = CREAM.with_alpha(alpha);
                transform.scale = Vec2::splat(scale);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cry_flashes_in_and_fades_out_within_a_second() {
        assert_eq!(cry_alpha(0.0), 0.0);
        assert_eq!(cry_alpha(CRY_FADE_IN_SECS), 1.0);
        assert!(cry_alpha(0.6) < 1.0);
        assert_eq!(cry_alpha(CRY_SECS), 0.0);
    }
}
