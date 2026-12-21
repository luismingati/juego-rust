use bevy::prelude::*;

use crate::rounds::RunPhase;
use crate::ui::kit::{CREAM, shadowed_text};
use crate::units::exhaustion::ExhaustionBegan;

pub struct ExhaustionViewPlugin;

impl Plugin for ExhaustionViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (announce_exhaustion, fade_exhaustion).chain());
    }
}

#[derive(Component, Clone, Copy, Debug, Default)]
struct ExhaustionBanner {
    shown_for: f32,
}

const TITLE: &str = "Exaustão!";
const EXPLANATION: &str = "A cura parou e todos perdem vida";
const TITLE_SIZE: f32 = 64.0;
const EXPLANATION_SIZE: f32 = 28.0;
const TITLE_COLOR: Color = Color::srgb(1.0, 0.55, 0.4);
const SHADOW_ALPHA: f32 = 0.55;
const BANNER_TOP: f32 = 24.0;
const BANNER_SECS: f32 = 4.0;
const FADE_IN_SECS: f32 = 0.25;
const FADE_OUT_SECS: f32 = 0.8;

pub fn banner_alpha(shown_for: f32) -> f32 {
    let fade_in = shown_for / FADE_IN_SECS;
    let fade_out = (BANNER_SECS - shown_for) / FADE_OUT_SECS;
    fade_in.min(fade_out).clamp(0.0, 1.0)
}

fn announce_exhaustion(mut commands: Commands, mut began: MessageReader<ExhaustionBegan>) {
    if began.read().count() == 0 {
        return;
    }
    commands.spawn((
        Name::new("ExhaustionBanner"),
        ExhaustionBanner::default(),
        DespawnOnExit(RunPhase::Battle),
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            top: Val::Percent(BANNER_TOP),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            ..default()
        },
        Pickable::IGNORE,
        GlobalZIndex(5),
        children![
            shadowed_text(TITLE, TITLE_SIZE, TITLE_COLOR.with_alpha(0.0)),
            shadowed_text(EXPLANATION, EXPLANATION_SIZE, CREAM.with_alpha(0.0)),
        ],
    ));
}

fn fade_exhaustion(
    mut commands: Commands,
    time: Res<Time<Real>>,
    mut banners: Query<(Entity, &mut ExhaustionBanner, &Children)>,
    mut texts: Query<(&mut TextColor, &mut TextShadow)>,
) {
    for (entity, mut banner, children) in &mut banners {
        banner.shown_for += time.delta_secs();
        if banner.shown_for >= BANNER_SECS {
            commands.entity(entity).despawn();
            continue;
        }
        let alpha = banner_alpha(banner.shown_for);
        for child in children {
            if let Ok((mut color, mut shadow)) = texts.get_mut(*child) {
                color.0.set_alpha(alpha);
                shadow.color.set_alpha(alpha * SHADOW_ALPHA);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_banner_stays_readable_between_the_fades() {
        assert_eq!(banner_alpha(0.0), 0.0);
        assert_eq!(banner_alpha(1.0), 1.0);
        assert_eq!(banner_alpha(3.0), 1.0);
        assert!(banner_alpha(3.8) < 1.0);
        assert_eq!(banner_alpha(BANNER_SECS), 0.0);
    }
}
