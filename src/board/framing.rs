use bevy::prelude::*;

use crate::board::{Board, board_rect};
use crate::cards::hand::Hand;
use crate::cards::reserve::Reserve;
use crate::rounds::RunPhase;
use crate::ui::hand_view::{RowCorners, row_corners};
use crate::ui::powers_view::PLANNING_PANEL_SPAN;
use crate::world::camera::{FrameCamera, MainCamera};

pub struct FramingPlugin;

impl Plugin for FramingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Framing>()
            .add_systems(Update, frame_board.in_set(FrameCamera));
    }
}

const FREE_LEFT: f32 = 190.0;
const FREE_TOP: f32 = 138.0;
const FREE_MARGIN: f32 = 6.0;
const WIDEST_SCALE: f32 = 2.6;
const GLIDE_RATE: f32 = 12.0;
const SETTLED_DISTANCE: f32 = 0.5;
const SETTLED_SCALE: f32 = 0.002;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraView {
    pub center: Vec2,
    pub scale: f32,
}

impl CameraView {
    fn is_near(self, other: Self) -> bool {
        self.center.distance(other.center) <= SETTLED_DISTANCE
            && (self.scale - other.scale).abs() <= SETTLED_SCALE
    }

    fn on_screen(self, world: Rect, screen: Vec2) -> Rect {
        let place = |x, y| {
            let offset = (Vec2::new(x, y) - self.center) / self.scale;
            screen / 2.0 + Vec2::new(offset.x, -offset.y)
        };
        Rect::from_corners(
            place(world.min.x, world.min.y),
            place(world.max.x, world.max.y),
        )
    }
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct Framing {
    resting: Option<CameraView>,
    placed: Option<CameraView>,
    released: Option<UVec2>,
}

impl Framing {
    pub fn step(
        &mut self,
        view: CameraView,
        size: UVec2,
        target: Option<impl FnOnce(CameraView) -> CameraView>,
        ease: f32,
    ) -> Option<CameraView> {
        let moved_by_hand = self.placed.is_some_and(|placed| !placed.is_near(view));
        if moved_by_hand {
            *self = Self {
                released: target.is_some().then_some(size),
                ..default()
            };
            return None;
        }
        let Some(target) = target else {
            let resting = self.resting?;
            let next = glide(view, resting, ease);
            self.placed = Some(next);
            if next == resting {
                *self = Self::default();
            }
            return Some(next);
        };
        if self.released == Some(size) {
            return None;
        }
        let resting = *self.resting.get_or_insert(view);
        let next = glide(view, target(resting), ease);
        self.placed = Some(next);
        Some(next)
    }
}

pub fn glide(from: CameraView, to: CameraView, ease: f32) -> CameraView {
    let next = CameraView {
        center: from.center.lerp(to.center, ease),
        scale: from.scale.lerp(to.scale, ease),
    };
    if next.is_near(to) { to } else { next }
}

pub fn free_areas(row: RowCorners, screen: Vec2) -> [Rect; 3] {
    let area = |right: f32, bottom: f32| {
        Rect::new(
            FREE_LEFT,
            FREE_TOP,
            right - FREE_MARGIN,
            bottom - FREE_MARGIN,
        )
    };
    let powers_left = screen.x - PLANNING_PANEL_SPAN;
    [
        area(row.reserve.x.min(powers_left), screen.y),
        area(row.cards.x.min(powers_left), row.reserve.y),
        area(powers_left, row.cards.y.min(row.reserve.y)),
    ]
}

pub fn framed_view(board: Rect, areas: &[Rect], screen: Vec2, resting: CameraView) -> CameraView {
    let shown = resting.on_screen(board, screen);
    let fits = |area: &Rect| area.contains(shown.min) && area.contains(shown.max);
    if areas.iter().any(fits) {
        return resting;
    }
    let needed = |area: &Rect| (board.size() / area.size().max(Vec2::ONE)).max_element();
    let Some(area) = areas.iter().min_by(|a, b| needed(a).total_cmp(&needed(b))) else {
        return resting;
    };
    let scale = needed(area).max(resting.scale).min(WIDEST_SCALE);
    let offset = area.center() - screen / 2.0;
    CameraView {
        center: board.center() - Vec2::new(offset.x, -offset.y) * scale,
        scale,
    }
}

fn frame_board(
    time: Res<Time<Real>>,
    phase: Res<State<RunPhase>>,
    board: Res<Board>,
    hand: Res<Hand>,
    reserve: Res<Reserve>,
    mut framing: ResMut<Framing>,
    camera: Single<(&Camera, &mut Transform, &mut Projection), With<MainCamera>>,
) {
    let (camera, mut transform, mut projection) = camera.into_inner();
    let (Some(screen), Projection::Orthographic(ortho)) =
        (camera.logical_viewport_size(), projection.as_ref())
    else {
        return;
    };
    let view = CameraView {
        center: transform.translation.truncate(),
        scale: ortho.scale,
    };
    let shown = board.next_size().unwrap_or(board.size());
    let row = row_corners(hand.slots.len(), reserve.spaces().len(), screen);
    let target = (*phase.get() == RunPhase::Planning).then_some(|resting| {
        framed_view(board_rect(shown), &free_areas(row, screen), screen, resting)
    });
    let ease = 1.0 - (-GLIDE_RATE * time.delta_secs()).exp();
    let Some(next) = framing.step(view, board.size(), target, ease) else {
        return;
    };
    if next == view {
        return;
    }
    transform.translation = next.center.extend(transform.translation.z);
    if let Projection::Orthographic(ortho) = projection.as_mut() {
        ortho.scale = next.scale;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::{MAX_SIZE, STARTING_SIZE};

    const SCREEN: Vec2 = Vec2::new(1280.0, 720.0);
    const RESTING: CameraView = CameraView {
        center: Vec2::new(-32.0, 32.0),
        scale: 1.5,
    };
    const AFAR: CameraView = CameraView {
        center: Vec2::new(100.0, 0.0),
        scale: 2.0,
    };

    fn areas(cards: usize, spaces: usize) -> [Rect; 3] {
        free_areas(row_corners(cards, spaces, SCREEN), SCREEN)
    }

    #[test]
    fn the_largest_board_stays_clear_of_the_hand_the_reserve_and_the_castle_bar() {
        for (cards, spaces) in [(3, 1), (3, 2), (4, 1), (4, 2), (5, 2), (6, 2), (7, 2)] {
            let areas = areas(cards, spaces);
            let view = framed_view(board_rect(MAX_SIZE), &areas, SCREEN, RESTING);
            let shown = view.on_screen(board_rect(MAX_SIZE), SCREEN);
            let clear = areas.iter().any(|area| {
                let area = area.inflate(0.5);
                area.contains(shown.min) && area.contains(shown.max)
            });
            assert!(clear, "{cards} cartas, {spaces} espaços: {shown:?}");
            assert!(view.scale < WIDEST_SCALE);
        }
    }

    #[test]
    fn the_starting_board_keeps_the_usual_view() {
        let board = board_rect(STARTING_SIZE);
        assert_eq!(framed_view(board, &areas(3, 1), SCREEN, RESTING), RESTING);
    }

    #[test]
    fn the_camera_returns_to_rest_after_planning() {
        let mut framing = Framing::default();
        let to_afar = Some(|_: CameraView| AFAR);
        let none = None::<fn(CameraView) -> CameraView>;
        assert_eq!(framing.step(RESTING, MAX_SIZE, to_afar, 1.0), Some(AFAR));
        assert_eq!(framing.step(AFAR, MAX_SIZE, none, 1.0), Some(RESTING));
        assert_eq!(framing.step(RESTING, MAX_SIZE, none, 1.0), None);
    }

    #[test]
    fn moving_the_camera_by_hand_wins_until_the_board_grows() {
        let mut framing = Framing::default();
        let to_afar = Some(|_: CameraView| AFAR);
        let none = None::<fn(CameraView) -> CameraView>;
        framing.step(RESTING, STARTING_SIZE, to_afar, 1.0);
        let chosen = CameraView { scale: 1.0, ..AFAR };
        assert_eq!(framing.step(chosen, STARTING_SIZE, to_afar, 1.0), None);
        assert_eq!(framing.step(chosen, STARTING_SIZE, to_afar, 1.0), None);
        assert_eq!(framing.step(chosen, STARTING_SIZE, none, 1.0), None);
        assert_eq!(framing.step(chosen, STARTING_SIZE, to_afar, 1.0), None);
        assert_eq!(framing.step(chosen, MAX_SIZE, to_afar, 1.0), Some(AFAR));
    }
}
