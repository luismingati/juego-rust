use bevy::prelude::*;

use crate::board::{LOT_SIZE, Lot, board_rect, lot_center};
use crate::rounds::RunPhase;
use crate::world::sprites::y_sort_z;

pub struct LotSlotsPlugin;

impl Plugin for LotSlotsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, veil_planning_slots);
    }
}

const HALF_LOT: f32 = LOT_SIZE / 2.0;
const EDGE: f32 = 2.0;
const ICON: f32 = 36.0;
const GAP: f32 = 2.0;
const RIBBON_HEIGHT: f32 = 38.0;
const MARKS_HEIGHT: f32 = 60.0;
const ABOVE_RIBBON: f32 = -HALF_LOT + RIBBON_HEIGHT + GAP;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LotSlot {
    Seal,
    Terrain,
    Plan,
    Marks,
    Level,
}

impl LotSlot {
    pub const ALL: [Self; 5] = [
        Self::Seal,
        Self::Terrain,
        Self::Plan,
        Self::Marks,
        Self::Level,
    ];

    pub fn rect(self) -> Rect {
        let west = -HALF_LOT + EDGE;
        let east = HALF_LOT - EDGE - ICON;
        let north = HALF_LOT - EDGE - ICON;
        let (corner, size) = match self {
            Self::Seal => (Vec2::new(west, north), Vec2::splat(ICON)),
            Self::Terrain => (Vec2::new(east, north), Vec2::splat(ICON)),
            Self::Plan => (Vec2::new(west, ABOVE_RIBBON), Vec2::splat(ICON)),
            Self::Marks => (Vec2::new(east, ABOVE_RIBBON), Vec2::new(ICON, MARKS_HEIGHT)),
            Self::Level => (
                Vec2::new(west, -HALF_LOT),
                Vec2::new(LOT_SIZE - 2.0 * EDGE, RIBBON_HEIGHT),
            ),
        };
        Rect::from_corners(corner, corner + size)
    }

    pub fn center(self) -> Vec2 {
        self.rect().center()
    }

    pub fn shown_in_battle(self) -> bool {
        matches!(self, Self::Terrain | Self::Level)
    }
}

pub fn slot_position(board_size: UVec2, lot: Lot, slot: LotSlot) -> Vec3 {
    let above_the_buildings = y_sort_z(board_rect(board_size).min.y - LOT_SIZE);
    (lot_center(board_size, lot) + slot.center()).extend(above_the_buildings)
}

pub fn slot_visibility(slot: LotSlot, phase: RunPhase) -> Visibility {
    match phase == RunPhase::Battle && !slot.shown_in_battle() {
        true => Visibility::Hidden,
        false => Visibility::Inherited,
    }
}

fn veil_planning_slots(
    phase: Res<State<RunPhase>>,
    fresh: Query<(), Added<LotSlot>>,
    mut slots: Query<(&LotSlot, &mut Visibility)>,
) {
    if !phase.is_changed() && fresh.is_empty() {
        return;
    }
    for (slot, mut visibility) in &mut slots {
        visibility.set_if_neq(slot_visibility(*slot, *phase.get()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::state::app::StatesPlugin;

    #[test]
    fn the_slots_fit_in_the_lot_and_never_overlap() {
        let lot = Rect::from_center_size(Vec2::ZERO, Vec2::splat(LOT_SIZE));
        for (index, slot) in LotSlot::ALL.into_iter().enumerate() {
            let rect = slot.rect();
            assert_eq!(rect.union(lot), lot, "{slot:?}");
            for other in &LotSlot::ALL[index + 1..] {
                assert!(
                    rect.intersect(other.rect()).is_empty(),
                    "{slot:?} {other:?}"
                );
            }
        }
    }

    #[test]
    fn every_slot_sits_in_its_corner() {
        let center = LotSlot::center;
        assert!(center(LotSlot::Seal).x < 0.0 && center(LotSlot::Seal).y > 0.0);
        assert!(center(LotSlot::Terrain).x > 0.0 && center(LotSlot::Terrain).y > 0.0);
        assert!(center(LotSlot::Plan).x < 0.0 && center(LotSlot::Plan).y < 0.0);
        assert!(center(LotSlot::Marks).x > 0.0);
        assert!(LotSlot::Marks.rect().min.y > LotSlot::Level.rect().max.y);
        assert_eq!(center(LotSlot::Level).x, 0.0);
    }

    #[test]
    fn planning_slots_leave_for_the_battle_and_come_back() {
        let mut app = App::new();
        app.add_plugins(StatesPlugin)
            .insert_state(RunPhase::Planning)
            .add_plugins(LotSlotsPlugin);
        let slots = LotSlot::ALL.map(|slot| {
            (
                slot,
                app.world_mut().spawn((slot, Visibility::default())).id(),
            )
        });
        let hidden = |app: &App| -> Vec<LotSlot> {
            slots
                .iter()
                .filter(|(_, entity)| {
                    app.world().get::<Visibility>(*entity) == Some(&Visibility::Hidden)
                })
                .map(|(slot, _)| *slot)
                .collect()
        };
        app.update();
        assert!(hidden(&app).is_empty());
        app.insert_state(RunPhase::Battle);
        app.update();
        app.update();
        assert_eq!(hidden(&app), [LotSlot::Seal, LotSlot::Plan, LotSlot::Marks]);
        app.insert_state(RunPhase::Spoils);
        app.update();
        app.update();
        assert!(hidden(&app).is_empty());
    }
}
