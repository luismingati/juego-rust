use bevy::prelude::*;
use bevy::ui::UiSystems;

use crate::ui::hand_reveal::CardPose;
use crate::ui::hand_view::glows_shadow;

pub struct BeamPlugin;

impl Plugin for BeamPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostUpdate, paint_beams.before(UiSystems::Prepare));
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[require(Node, BackgroundColor, BoxShadow, Pickable = Pickable::IGNORE)]
pub struct Beam {
    pub color: Color,
    pub strength: f32,
}

impl Beam {
    pub fn of(pose: CardPose, color: Color) -> Self {
        Self {
            color,
            strength: pose.beam,
        }
    }
}

const ALPHA: f32 = 0.6;
const BLUR: f32 = 40.0;
const INSET: f32 = 34.0;
const RISE: f32 = 520.0;

pub fn beam_color(beam: Beam) -> Color {
    beam.color.with_alpha(ALPHA * beam.strength.clamp(0.0, 1.0))
}

fn beam_node(beam: Beam) -> Node {
    Node {
        display: if beam.strength > 0.0 {
            Display::Flex
        } else {
            Display::None
        },
        position_type: PositionType::Absolute,
        left: Val::Px(INSET),
        right: Val::Px(INSET),
        top: Val::Px(-RISE),
        bottom: Val::Px(0.0),
        border_radius: BorderRadius::all(Val::Px(INSET)),
        ..default()
    }
}

#[allow(clippy::type_complexity)]
fn paint_beams(
    mut beams: Query<(&Beam, &mut Node, &mut BackgroundColor, &mut BoxShadow), Changed<Beam>>,
) {
    for (beam, mut node, mut color, mut shadow) in &mut beams {
        node.set_if_neq(beam_node(*beam));
        color.0 = beam_color(*beam);
        *shadow = glows_shadow(vec![(beam_color(*beam), BLUR)]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_beam_keeps_its_color_and_hides_when_it_fades() {
        let gold = Color::srgb(1.0, 0.8, 0.2);
        let beam = |strength| Beam {
            color: gold,
            strength,
        };
        assert_eq!(beam_color(beam(1.0)), gold.with_alpha(ALPHA));
        assert_eq!(beam_color(beam(3.0)), gold.with_alpha(ALPHA));
        assert_eq!(beam_node(beam(0.4)).display, Display::Flex);
        assert_eq!(beam_node(beam(0.0)).display, Display::None);
    }
}
