use bevy::platform::collections::HashMap;
use bevy::prelude::*;

use crate::game::GameSet;
use crate::units::combat::Health;
use crate::units::role::Role;
use crate::units::{Team, Unit};
use crate::world::map::TILE;

pub struct SpatialPlugin;

impl Plugin for SpatialPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SpatialGrid>()
            .add_systems(FixedUpdate, rebuild_spatial_grid.in_set(GameSet::Ai));
    }
}

const CELL_SIZE: f32 = 2.0 * TILE;
pub const MAX_DRIFT: f32 = TILE;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Neighbor {
    pub entity: Entity,
    pub pos: Vec2,
    pub team: Team,
    pub role: Role,
}

#[derive(Resource, Clone, Debug)]
pub struct SpatialGrid {
    cell_size: f32,
    entries: Vec<Neighbor>,
    cells: HashMap<IVec2, Vec<usize>>,
    occupied: Option<IRect>,
}

impl Default for SpatialGrid {
    fn default() -> Self {
        Self::new(CELL_SIZE)
    }
}

impl SpatialGrid {
    pub fn new(cell_size: f32) -> Self {
        Self {
            cell_size,
            entries: Vec::new(),
            cells: HashMap::default(),
            occupied: None,
        }
    }

    pub fn rebuild(&mut self, units: impl IntoIterator<Item = Neighbor>) {
        self.entries.clear();
        self.cells.values_mut().for_each(Vec::clear);
        self.occupied = None;
        for unit in units {
            let index = self.entries.len();
            let cell = self.cell_of(unit.pos);
            self.cells.entry(cell).or_default().push(index);
            self.entries.push(unit);
            self.occupied = Some(
                self.occupied
                    .map_or(IRect::from_corners(cell, cell), |area| {
                        area.union_point(cell)
                    }),
            );
        }
    }

    pub fn nearest(
        &self,
        center: Vec2,
        mut accept: impl FnMut(&Neighbor) -> bool,
    ) -> Option<Neighbor> {
        let area = self.occupied?;
        let origin = self.cell_of(center);
        let last_ring = (origin - area.min)
            .abs()
            .max((area.max - origin).abs())
            .max_element();
        let mut best: Option<(f32, usize)> = None;
        for ring in 0..=last_ring {
            let closest_possible = (ring - 1).max(0) as f32 * self.cell_size;
            if best.is_some_and(|(d2, _)| d2 < closest_possible * closest_possible) {
                break;
            }
            for index in ring_cells(origin, ring)
                .filter_map(|cell| self.cells.get(&cell))
                .flatten()
                .copied()
            {
                let entry = &self.entries[index];
                let d2 = entry.pos.distance_squared(center);
                let better = best.is_none_or(|(best_d2, best_index)| {
                    d2 < best_d2 || (d2 == best_d2 && index < best_index)
                });
                if better && accept(entry) {
                    best = Some((d2, index));
                }
            }
        }
        best.map(|(_, index)| self.entries[index])
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn within(&self, center: Vec2, radius: f32) -> Vec<Neighbor> {
        let inside =
            |index: &usize| self.entries[*index].pos.distance_squared(center) <= radius * radius;
        let mut found: Vec<usize> = self
            .cells_around(center, radius)
            .filter_map(|cell| self.cells.get(&cell))
            .flatten()
            .copied()
            .filter(inside)
            .collect();
        found.sort_unstable();
        found.into_iter().map(|index| self.entries[index]).collect()
    }

    pub fn candidates(&self, center: Vec2, radius: f32) -> Vec<Neighbor> {
        self.within(center, radius + MAX_DRIFT)
    }

    fn cell_of(&self, pos: Vec2) -> IVec2 {
        (pos / self.cell_size).floor().as_ivec2()
    }

    fn cells_around(&self, center: Vec2, radius: f32) -> impl Iterator<Item = IVec2> {
        let reached = self.occupied.map(|occupied| {
            let min = self.cell_of(center - Vec2::splat(radius));
            let max = self.cell_of(center + Vec2::splat(radius));
            (min.max(occupied.min), max.min(occupied.max))
        });
        reached.into_iter().flat_map(|(min, max)| {
            (min.y..=max.y).flat_map(move |y| (min.x..=max.x).map(move |x| IVec2::new(x, y)))
        })
    }
}

fn ring_cells(origin: IVec2, ring: i32) -> impl Iterator<Item = IVec2> {
    (-ring..=ring).flat_map(move |dy| {
        let edge_row = dy.abs() == ring;
        let step = if edge_row { 1 } else { (2 * ring).max(1) };
        (-ring..=ring)
            .step_by(step as usize)
            .map(move |dx| origin + IVec2::new(dx, dy))
    })
}

pub fn rebuild_spatial_grid(
    mut grid: ResMut<SpatialGrid>,
    units: Query<(Entity, &Transform, &Team, Option<&Role>), (With<Unit>, With<Health>)>,
) {
    grid.rebuild(
        units
            .iter()
            .map(|(entity, transform, team, role)| Neighbor {
                entity,
                pos: transform.translation.truncate(),
                team: *team,
                role: role.copied().unwrap_or_default(),
            }),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::grid::tile_center;
    use crate::core::sim::Sim;
    use crate::units::UnitKind;

    fn entity(n: u32) -> Entity {
        Entity::from_raw_u32(n).unwrap()
    }

    fn unit(n: u32, x: f32, y: f32) -> Neighbor {
        Neighbor {
            entity: entity(n),
            pos: Vec2::new(x, y),
            team: Team::Enemy,
            role: Role::Common,
        }
    }

    fn grid_of(units: &[Neighbor]) -> SpatialGrid {
        let mut grid = SpatialGrid::new(100.0);
        grid.rebuild(units.iter().copied());
        grid
    }

    fn entities(found: &[Neighbor]) -> Vec<u32> {
        found.iter().map(|n| n.entity.index_u32()).collect()
    }

    #[test]
    fn finds_neighbors_inside_the_radius_and_nothing_beyond() {
        let grid = grid_of(&[
            unit(1, 10.0, 0.0),
            unit(2, 0.0, 40.0),
            unit(3, 60.0, 0.0),
            unit(4, 500.0, 500.0),
        ]);
        assert_eq!(entities(&grid.within(Vec2::ZERO, 50.0)), vec![1, 2]);
        assert!(grid.within(Vec2::new(-300.0, -300.0), 50.0).is_empty());
    }

    #[test]
    fn reaches_into_neighbor_cells() {
        let grid = grid_of(&[
            unit(1, 95.0, 95.0),
            unit(2, 105.0, 95.0),
            unit(3, 95.0, 105.0),
            unit(4, 105.0, 105.0),
            unit(5, -5.0, 50.0),
        ]);
        let found = grid.within(Vec2::new(100.0, 100.0), 10.0);
        assert_eq!(entities(&found), vec![1, 2, 3, 4]);
        assert_eq!(entities(&grid.within(Vec2::new(2.0, 50.0), 10.0)), vec![5]);
    }

    #[test]
    fn a_unit_exactly_on_the_border_counts_as_inside() {
        let grid = grid_of(&[unit(1, 30.0, 40.0), unit(2, 30.0, 40.1)]);
        assert_eq!(entities(&grid.within(Vec2::ZERO, 50.0)), vec![1]);
    }

    #[test]
    fn neighbors_come_in_the_order_they_were_indexed() {
        let grid = grid_of(&[
            unit(7, 150.0, 0.0),
            unit(3, -150.0, 0.0),
            unit(9, 0.0, 150.0),
            unit(1, 0.0, 0.0),
        ]);
        assert_eq!(entities(&grid.within(Vec2::ZERO, 200.0)), vec![7, 3, 9, 1]);
    }

    #[test]
    fn an_infinite_radius_finds_everyone() {
        let grid = grid_of(&[unit(1, 1e5, 0.0), unit(2, -1e5, 3e4)]);
        assert_eq!(
            entities(&grid.within(Vec2::ZERO, f32::INFINITY)),
            vec![1, 2]
        );
    }

    #[test]
    fn a_reach_far_beyond_the_field_only_walks_the_occupied_cells() {
        let grid = grid_of(&[unit(1, -500.0, 0.0), unit(2, 900.0, 300.0)]);
        assert_eq!(grid.cells_around(Vec2::ZERO, 1e9).count(), 15 * 4);
        assert_eq!(entities(&grid.within(Vec2::ZERO, 1e9)), vec![1, 2]);
        assert_eq!(grid_of(&[]).cells_around(Vec2::ZERO, 1e9).count(), 0);
    }

    #[test]
    fn rebuilding_forgets_units_that_left() {
        let mut grid = grid_of(&[unit(1, 0.0, 0.0), unit(2, 10.0, 0.0)]);
        grid.rebuild([unit(2, 300.0, 0.0)]);
        assert_eq!(grid.len(), 1);
        assert!(grid.within(Vec2::ZERO, 50.0).is_empty());
        assert_eq!(entities(&grid.within(Vec2::new(300.0, 0.0), 1.0)), vec![2]);
    }

    #[test]
    fn candidates_allow_for_units_that_moved_since_the_rebuild() {
        let grid = grid_of(&[unit(1, 50.0 + MAX_DRIFT, 0.0)]);
        assert!(grid.within(Vec2::ZERO, 50.0).is_empty());
        assert_eq!(entities(&grid.candidates(Vec2::ZERO, 50.0)), vec![1]);
    }

    #[test]
    fn ring_cells_walk_the_border_of_a_square_once() {
        assert_eq!(
            ring_cells(IVec2::ZERO, 0).collect::<Vec<_>>(),
            vec![IVec2::ZERO]
        );
        let ring: Vec<IVec2> = ring_cells(IVec2::new(5, 5), 2).collect();
        assert_eq!(ring.len(), 16);
        assert!(
            ring.iter()
                .all(|c| (*c - IVec2::new(5, 5)).abs().max_element() == 2)
        );
    }

    #[test]
    fn nearest_finds_the_closest_accepted_unit_across_the_field() {
        let grid = grid_of(&[
            unit(1, 950.0, 0.0),
            unit(2, -400.0, 300.0),
            unit(3, 30.0, 0.0),
            unit(4, 2000.0, 0.0),
        ]);
        let found = |accept: fn(&Neighbor) -> bool| {
            grid.nearest(Vec2::ZERO, accept)
                .map(|n| n.entity.index_u32())
        };
        assert_eq!(found(|_| true), Some(3));
        assert_eq!(found(|n| n.entity.index_u32() != 3), Some(2));
        assert_eq!(found(|n| n.pos.x > 100.0), Some(1));
        assert_eq!(found(|_| false), None);
        assert!(
            SpatialGrid::new(100.0)
                .nearest(Vec2::ZERO, |_| true)
                .is_none()
        );
    }

    #[test]
    fn nearest_matches_a_full_scan_and_breaks_ties_by_order() {
        let units: Vec<Neighbor> = (0..60)
            .map(|i| {
                let angle = i as f32 * 0.7;
                let radius = 40.0 + (i * 37 % 23) as f32 * 45.0;
                unit(i, angle.cos() * radius, angle.sin() * radius)
            })
            .collect();
        let grid = grid_of(&units);
        for center in [
            Vec2::ZERO,
            Vec2::new(500.0, -300.0),
            Vec2::new(-3000.0, 50.0),
        ] {
            let scanned = units
                .iter()
                .min_by(|a, b| {
                    a.pos
                        .distance_squared(center)
                        .total_cmp(&b.pos.distance_squared(center))
                })
                .map(|n| n.entity);
            assert_eq!(grid.nearest(center, |_| true).map(|n| n.entity), scanned);
        }
        let twins = grid_of(&[unit(8, 50.0, 0.0), unit(4, -50.0, 0.0)]);
        assert_eq!(
            twins
                .nearest(Vec2::ZERO, |_| true)
                .map(|n| n.entity.index_u32()),
            Some(8)
        );
    }

    #[test]
    fn the_grid_indexes_every_unit_on_the_field_each_step() {
        let mut sim = Sim::new();
        let ally = sim.spawn_player(UnitKind::Archer, IVec2::new(3, 3));
        let foe = sim.spawn_enemy(UnitKind::Archer, IVec2::new(30, 3));
        sim.step();
        let grid = sim.resource::<SpatialGrid>();
        assert_eq!(grid.len(), 2);
        let near_ally = grid.within(tile_center(IVec2::new(3, 3)), TILE);
        assert_eq!(near_ally.len(), 1);
        assert_eq!(near_ally[0].entity, ally);
        assert_eq!(near_ally[0].team, Team::Player);
        let near_foe = grid.within(tile_center(IVec2::new(30, 3)), TILE);
        assert_eq!(near_foe[0].entity, foe);
    }
}
