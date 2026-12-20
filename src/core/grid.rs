use std::cmp::Ordering;
use std::collections::BinaryHeap;

use bevy::prelude::*;

use crate::world::map::{Footprint, MAP_HEIGHT, MAP_WIDTH, TILE, tile_to_world};

#[derive(Resource, Clone, Debug)]
pub struct Grid {
    width: i32,
    height: i32,
    occupant: Vec<Option<Entity>>,
}

impl Default for Grid {
    fn default() -> Self {
        Self::new(MAP_WIDTH as i32, MAP_HEIGHT as i32)
    }
}

pub fn world_to_tile(pos: Vec2) -> IVec2 {
    let origin = tile_to_world(0.0, 0.0);
    ((pos - origin) / TILE).round().as_ivec2()
}

pub fn tile_center(tile: IVec2) -> Vec2 {
    tile_to_world(tile.x as f32, tile.y as f32)
}

pub fn footprint_tiles(min: IVec2, size: IVec2) -> impl Iterator<Item = IVec2> {
    (0..size.y).flat_map(move |dy| (0..size.x).map(move |dx| min + IVec2::new(dx, dy)))
}

impl Grid {
    pub fn new(width: i32, height: i32) -> Self {
        Self {
            width,
            height,
            occupant: vec![None; (width * height) as usize],
        }
    }

    pub fn size(&self) -> IVec2 {
        IVec2::new(self.width, self.height)
    }

    pub fn in_bounds(&self, tile: IVec2) -> bool {
        tile.x >= 0 && tile.y >= 0 && tile.x < self.width && tile.y < self.height
    }

    fn index(&self, tile: IVec2) -> usize {
        (tile.y * self.width + tile.x) as usize
    }

    pub fn occupant(&self, tile: IVec2) -> Option<Entity> {
        if !self.in_bounds(tile) {
            return None;
        }
        self.occupant[self.index(tile)]
    }

    pub fn is_free(&self, tile: IVec2) -> bool {
        self.in_bounds(tile) && self.occupant[self.index(tile)].is_none()
    }

    pub fn is_area_free(&self, min: IVec2, size: IVec2) -> bool {
        footprint_tiles(min, size).all(|t| self.is_free(t))
    }

    pub fn occupy(&mut self, min: IVec2, size: IVec2, entity: Entity) {
        for tile in footprint_tiles(min, size) {
            if self.in_bounds(tile) {
                let i = self.index(tile);
                self.occupant[i] = Some(entity);
            }
        }
    }

    pub fn release(&mut self, entity: Entity) {
        for cell in &mut self.occupant {
            if *cell == Some(entity) {
                *cell = None;
            }
        }
    }

    pub fn nearest_free(&self, tile: IVec2) -> Option<IVec2> {
        if self.is_free(tile) {
            return Some(tile);
        }
        let max_radius = self.width.max(self.height);
        for radius in 1..=max_radius {
            let mut best: Option<(i32, IVec2)> = None;
            for dy in -radius..=radius {
                for dx in -radius..=radius {
                    if dx.abs() != radius && dy.abs() != radius {
                        continue;
                    }
                    let candidate = tile + IVec2::new(dx, dy);
                    if !self.is_free(candidate) {
                        continue;
                    }
                    let d = dx * dx + dy * dy;
                    if best.is_none_or(|(bd, _)| d < bd) {
                        best = Some((d, candidate));
                    }
                }
            }
            if let Some((_, found)) = best {
                return Some(found);
            }
        }
        None
    }

    pub fn find_path(&self, from: IVec2, to: IVec2) -> Option<Vec<IVec2>> {
        find_path(self.size(), |t| self.is_free(t), from, to)
    }

    pub fn clear_line(&self, from: Vec2, to: Vec2, clearance: f32) -> bool {
        let offset = to - from;
        let length = offset.length();
        let side = offset.perp().normalize_or_zero() * clearance;
        let samples = (length / LINE_SAMPLE).ceil().max(1.0) as usize;
        (0..=samples).all(|i| {
            let point = from + offset * (i as f32 / samples as f32);
            [point, point + side, point - side]
                .into_iter()
                .all(|p| self.is_free(world_to_tile(p)))
        })
    }
}

const LINE_SAMPLE: f32 = TILE / 4.0;

#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct Regions {
    width: i32,
    labels: Vec<Option<u32>>,
}

impl Regions {
    pub fn of(grid: &Grid) -> Self {
        let size = grid.size();
        let mut regions = Self {
            width: size.x,
            labels: vec![None; (size.x * size.y).max(0) as usize],
        };
        let mut next = 0;
        for tile in footprint_tiles(IVec2::ZERO, size) {
            if grid.is_free(tile) && regions.label(tile).is_none() {
                regions.flood(grid, tile, next);
                next += 1;
            }
        }
        regions
    }

    fn flood(&mut self, grid: &Grid, start: IVec2, label: u32) {
        let mut open = vec![start];
        while let Some(tile) = open.pop() {
            if !grid.is_free(tile) || self.label(tile).is_some() {
                continue;
            }
            let index = (tile.y * self.width + tile.x) as usize;
            self.labels[index] = Some(label);
            open.extend([IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y].map(|step| tile + step));
        }
    }

    pub fn label(&self, tile: IVec2) -> Option<u32> {
        if tile.x < 0 || tile.y < 0 || tile.x >= self.width {
            return None;
        }
        self.labels
            .get((tile.y * self.width + tile.x) as usize)
            .copied()
            .flatten()
    }

    pub fn connected(&self, a: Vec2, b: Vec2) -> bool {
        match (self.label(world_to_tile(a)), self.label(world_to_tile(b))) {
            (Some(a), Some(b)) => a == b,
            _ => true,
        }
    }
}

#[derive(Copy, Clone, PartialEq)]
struct Open {
    cost: f32,
    tile: IVec2,
}

impl Eq for Open {}

impl Ord for Open {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .cost
            .total_cmp(&self.cost)
            .then_with(|| self.tile.x.cmp(&other.tile.x))
            .then_with(|| self.tile.y.cmp(&other.tile.y))
    }
}

impl PartialOrd for Open {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

const NEIGHBORS: [IVec2; 8] = [
    IVec2::new(1, 0),
    IVec2::new(-1, 0),
    IVec2::new(0, 1),
    IVec2::new(0, -1),
    IVec2::new(1, 1),
    IVec2::new(1, -1),
    IVec2::new(-1, 1),
    IVec2::new(-1, -1),
];

pub fn octile_distance(a: IVec2, b: IVec2) -> f32 {
    let d = (a - b).abs();
    let (min, max) = (d.x.min(d.y) as f32, d.x.max(d.y) as f32);
    max - min + min * std::f32::consts::SQRT_2
}

pub fn find_path(
    size: IVec2,
    passable: impl Fn(IVec2) -> bool,
    from: IVec2,
    to: IVec2,
) -> Option<Vec<IVec2>> {
    find_path_weighted(size, |t| passable(t).then_some(0.0), from, to)
}

pub fn find_path_weighted(
    size: IVec2,
    extra_cost: impl Fn(IVec2) -> Option<f32>,
    from: IVec2,
    to: IVec2,
) -> Option<Vec<IVec2>> {
    let in_bounds = |t: IVec2| t.x >= 0 && t.y >= 0 && t.x < size.x && t.y < size.y;
    if !in_bounds(to) || extra_cost(to).is_none() {
        return None;
    }
    let index = |t: IVec2| (t.y * size.x + t.x) as usize;
    let cells = (size.x * size.y) as usize;
    let mut best = vec![f32::INFINITY; cells];
    let mut came_from: Vec<Option<IVec2>> = vec![None; cells];
    let mut open = BinaryHeap::new();

    let start = if in_bounds(from) { from } else { to };
    best[index(start)] = 0.0;
    open.push(Open {
        cost: octile_distance(start, to),
        tile: start,
    });

    while let Some(Open { tile, .. }) = open.pop() {
        if tile == to {
            let mut path = vec![tile];
            let mut current = tile;
            while let Some(prev) = came_from[index(current)] {
                path.push(prev);
                current = prev;
            }
            path.reverse();
            return Some(path);
        }
        let here = best[index(tile)];
        for step in NEIGHBORS {
            let next = tile + step;
            if !in_bounds(next) {
                continue;
            }
            let Some(extra) = extra_cost(next) else {
                continue;
            };
            let diagonal = step.x != 0 && step.y != 0;
            if diagonal
                && (extra_cost(tile + IVec2::new(step.x, 0)).is_none()
                    || extra_cost(tile + IVec2::new(0, step.y)).is_none())
            {
                continue;
            }
            let step_cost = if diagonal {
                std::f32::consts::SQRT_2
            } else {
                1.0
            };
            let cost = here + step_cost + extra;
            if cost < best[index(next)] {
                best[index(next)] = cost;
                came_from[index(next)] = Some(tile);
                open.push(Open {
                    cost: cost + octile_distance(next, to),
                    tile: next,
                });
            }
        }
    }
    None
}

pub fn footprint_rect(footprint: &Footprint) -> Rect {
    let half = Vec2::splat(TILE / 2.0);
    let max_tile = footprint.min + footprint.size - IVec2::ONE;
    Rect::from_corners(
        tile_center(footprint.min) - half,
        tile_center(max_tile) + half,
    )
}

pub fn distance_to_rect(point: Vec2, rect: Rect) -> f32 {
    point.distance(point.clamp(rect.min, rect.max))
}

pub fn ring_around(min: IVec2, size: IVec2) -> impl Iterator<Item = IVec2> {
    let lo = min - IVec2::ONE;
    let hi = min + size;
    (lo.y..=hi.y).flat_map(move |y| {
        (lo.x..=hi.x)
            .filter(move |x| *x == lo.x || *x == hi.x || y == lo.y || y == hi.y)
            .map(move |x| IVec2::new(x, y))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ring_surrounds_footprint() {
        let ring: Vec<IVec2> = ring_around(IVec2::new(2, 2), IVec2::ONE).collect();
        assert_eq!(ring.len(), 8);
        assert!(!ring.contains(&IVec2::new(2, 2)));
        assert_eq!(
            ring_around(IVec2::ZERO, IVec2::new(5, 3)).count(),
            7 * 5 - 15
        );
    }

    fn grid_with_wall(wall: &[IVec2]) -> Grid {
        let mut grid = Grid::new(10, 10);
        for tile in wall {
            grid.occupy(*tile, IVec2::ONE, Entity::PLACEHOLDER);
        }
        grid
    }

    #[test]
    fn regions_split_the_field_where_walls_close_it() {
        let wall: Vec<IVec2> = (0..10).map(|y| IVec2::new(5, y)).collect();
        let regions = Regions::of(&grid_with_wall(&wall));
        let west = tile_center(IVec2::new(1, 1));
        let east = tile_center(IVec2::new(8, 8));
        assert!(!regions.connected(west, east));
        assert!(regions.connected(west, tile_center(IVec2::new(4, 9))));
        assert!(regions.connected(west, tile_center(IVec2::new(5, 3))));
        assert!(regions.connected(west, tile_center(IVec2::new(-3, 3))));
        let gap: Vec<IVec2> = wall.into_iter().filter(|t| t.y != 9).collect();
        assert!(Regions::of(&grid_with_wall(&gap)).connected(west, east));
    }

    #[test]
    fn clear_line_sees_walls_beside_the_way() {
        let grid = grid_with_wall(&[IVec2::new(5, 4)]);
        let from = tile_center(IVec2::new(1, 3));
        let to = tile_center(IVec2::new(9, 3));
        assert!(grid.clear_line(from, to, 0.0));
        assert!(!grid.clear_line(from, to, 0.6 * TILE));
        assert!(!grid.clear_line(from, tile_center(IVec2::new(9, 5)), 0.0));
    }

    #[test]
    fn straight_path_on_empty_grid() {
        let grid = Grid::new(10, 10);
        let path = grid.find_path(IVec2::new(0, 0), IVec2::new(4, 0)).unwrap();
        assert_eq!(path.len(), 5);
        assert_eq!(path.first(), Some(&IVec2::new(0, 0)));
        assert_eq!(path.last(), Some(&IVec2::new(4, 0)));
    }

    #[test]
    fn diagonal_path_is_short() {
        let grid = Grid::new(10, 10);
        let path = grid.find_path(IVec2::new(0, 0), IVec2::new(3, 3)).unwrap();
        assert_eq!(path.len(), 4);
    }

    #[test]
    fn path_goes_around_wall() {
        let wall: Vec<IVec2> = (0..8).map(|y| IVec2::new(5, y)).collect();
        let grid = grid_with_wall(&wall);
        let path = grid.find_path(IVec2::new(2, 2), IVec2::new(8, 2)).unwrap();
        assert!(path.iter().all(|t| grid.is_free(*t)));
        assert!(path.iter().any(|t| t.y >= 8));
    }

    #[test]
    fn path_does_not_cut_corners() {
        let grid = grid_with_wall(&[IVec2::new(1, 0)]);
        let path = grid.find_path(IVec2::new(0, 0), IVec2::new(1, 1)).unwrap();
        assert_eq!(
            path,
            vec![IVec2::new(0, 0), IVec2::new(0, 1), IVec2::new(1, 1)]
        );
    }

    #[test]
    fn no_path_when_enclosed() {
        let ring: Vec<IVec2> = (-1..=1)
            .flat_map(|dy| (-1..=1).map(move |dx| IVec2::new(5 + dx, 5 + dy)))
            .filter(|t| *t != IVec2::new(5, 5))
            .collect();
        let grid = grid_with_wall(&ring);
        assert!(grid.find_path(IVec2::new(0, 0), IVec2::new(5, 5)).is_none());
    }

    #[test]
    fn weighted_path_prefers_cheaper_breach() {
        let size = IVec2::new(7, 3);
        let cost = |t: IVec2| match (t.x, t.y) {
            (3, 0) => Some(50.0),
            (3, 1) => Some(5.0),
            (3, 2) => Some(50.0),
            _ => Some(0.0),
        };
        let path = find_path_weighted(size, cost, IVec2::new(0, 1), IVec2::new(6, 1)).unwrap();
        assert!(path.contains(&IVec2::new(3, 1)));
    }

    #[test]
    fn nearest_free_finds_closest_open_tile() {
        let grid = grid_with_wall(&[IVec2::new(5, 5)]);
        let found = grid.nearest_free(IVec2::new(5, 5)).unwrap();
        assert_eq!((found - IVec2::new(5, 5)).abs().max_element(), 1);
        assert!(grid.is_free(found));
    }

    #[test]
    fn release_frees_all_tiles_of_entity() {
        let mut grid = Grid::new(10, 10);
        let entity = Entity::from_raw_u32(3).unwrap();
        grid.occupy(IVec2::new(2, 2), IVec2::new(2, 2), entity);
        assert!(!grid.is_area_free(IVec2::new(2, 2), IVec2::new(2, 2)));
        grid.release(entity);
        assert!(grid.is_area_free(IVec2::new(2, 2), IVec2::new(2, 2)));
    }

    #[test]
    fn world_and_tile_round_trip() {
        let tile = IVec2::new(7, 3);
        assert_eq!(world_to_tile(tile_center(tile)), tile);
        assert_eq!(world_to_tile(tile_center(tile) + Vec2::splat(20.0)), tile);
    }
}
