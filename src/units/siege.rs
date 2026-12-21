use bevy::prelude::*;

use crate::buildings::BuildingKind;
use crate::core::balance::Balance;
use crate::core::grid::{
    Grid, distance_to_rect, find_path_weighted, footprint_rect, ring_around, tile_center,
    world_to_tile,
};
use crate::units::combat::Target;
use crate::units::role::Role;
use crate::units::runner::{Flank, flank_waypoint};
use crate::units::{MoveTarget, Path, needs_repath};
use crate::world::map::Footprint;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Breach {
    pub obstacle: Entity,
    pub toward: Entity,
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct March {
    pub goal: Entity,
    pub replan_in: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Structure {
    pub entity: Entity,
    pub kind: BuildingKind,
    pub footprint: Footprint,
    pub health: f32,
}

pub fn siege_target(goal: Option<Entity>, breach: Option<Breach>) -> Option<Entity> {
    let goal = goal?;
    match breach {
        Some(breach) if breach.toward == goal => Some(breach.obstacle),
        _ => Some(goal),
    }
}

pub fn siege_goal(
    role: Role,
    from: Vec2,
    sight: f32,
    current: Option<Entity>,
    structures: &[Structure],
) -> Option<Entity> {
    let castle = || castle_of(structures).map(|c| c.entity);
    match role {
        Role::Runner => castle(),
        Role::Besieger => besieged_structure(from, current, structures),
        Role::Common => nearest_tower(from, sight, structures).or_else(castle),
    }
}

fn castle_of(structures: &[Structure]) -> Option<&Structure> {
    structures.iter().find(|s| s.kind == BuildingKind::Castle)
}

fn edge_distance(from: Vec2, structure: &Structure) -> f32 {
    distance_to_rect(from, footprint_rect(&structure.footprint))
}

pub fn nearest_tower(from: Vec2, radius: f32, structures: &[Structure]) -> Option<Entity> {
    structures
        .iter()
        .filter(|s| s.kind == BuildingKind::Tower)
        .map(|s| (s.entity, edge_distance(from, s)))
        .filter(|(_, distance)| *distance <= radius)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(entity, _)| entity)
}

pub fn besieged_structure(
    from: Vec2,
    current: Option<Entity>,
    structures: &[Structure],
) -> Option<Entity> {
    if let Some(kept) = current.filter(|c| structures.iter().any(|s| s.entity == *c)) {
        return Some(kept);
    }
    structures
        .iter()
        .map(|s| (s.entity, edge_distance(from, s)))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(entity, _)| entity)
}

pub fn center_tile(footprint: &Footprint) -> IVec2 {
    footprint.min + footprint.size / 2
}

pub fn approach_tile(grid: &Grid, footprint: &Footprint, from: Vec2) -> Option<IVec2> {
    let start = world_to_tile(from);
    let mut candidates: Vec<IVec2> = ring_around(footprint.min, footprint.size)
        .filter(|tile| grid.is_free(*tile))
        .collect();
    candidates.sort_by(|a, b| {
        let da = tile_center(*a).distance_squared(from);
        let db = tile_center(*b).distance_squared(from);
        da.total_cmp(&db)
    });
    candidates
        .into_iter()
        .find(|tile| grid.find_path(start, *tile).is_some())
}

pub fn cheapest_obstacle(
    grid: &Grid,
    from: IVec2,
    goal: IVec2,
    breach_cost: impl Fn(Entity) -> Option<f32>,
) -> Option<Entity> {
    let destination = grid.occupant(goal);
    let extra_cost = |tile: IVec2| match grid.occupant(tile) {
        None => Some(0.0),
        Some(entity) if Some(entity) == destination => Some(0.0),
        Some(entity) => breach_cost(entity),
    };
    let path = find_path_weighted(grid.size(), extra_cost, from, goal)?;
    path.into_iter()
        .skip(1)
        .filter_map(|tile| grid.occupant(tile))
        .find(|entity| Some(*entity) != destination)
}

enum Approach {
    InReach,
    Walking,
    Blocked,
}

pub struct Errand<'a> {
    pub role: Role,
    pub pos: Vec2,
    pub reach: f32,
    pub sight: f32,
    pub target: Option<Entity>,
    pub move_target: Option<Vec2>,
    pub march: Option<&'a March>,
    pub breach: Option<Breach>,
    pub breaching_toward: Option<Entity>,
}

pub struct Siege<'a> {
    pub grid: &'a Grid,
    pub balance: &'a Balance,
    pub structures: &'a [Structure],
}

impl Siege<'_> {
    fn structure(&self, entity: Entity) -> Option<&Structure> {
        self.structures.iter().find(|s| s.entity == entity)
    }

    pub fn castle(&self) -> Option<&Structure> {
        castle_of(self.structures)
    }

    pub fn valid_breach(&self, breach: Option<Breach>) -> Option<Breach> {
        breach
            .filter(|b| self.structure(b.obstacle).is_some() && self.structure(b.toward).is_some())
    }

    fn breach_toward(&self, from: Vec2, goal: &Structure) -> Option<Breach> {
        let obstacle = cheapest_obstacle(
            self.grid,
            world_to_tile(from),
            center_tile(&goal.footprint),
            |entity| {
                self.structure(entity)
                    .map(|s| s.health.max(0.0) * self.balance.breach_cost_per_health)
            },
        )?;
        Some(Breach {
            obstacle,
            toward: goal.entity,
        })
    }

    fn advance_on(
        &self,
        unit: &mut EntityCommands,
        errand: &Errand,
        structure: &Structure,
    ) -> Approach {
        if edge_distance(errand.pos, structure) <= errand.reach {
            if errand.move_target.is_some() {
                unit.remove::<(MoveTarget, Path)>();
            }
            return Approach::InReach;
        }
        let fresh = errand.march.is_none_or(|m| m.goal != structure.entity);
        let due = errand.move_target.is_none() && errand.march.is_none_or(|m| m.replan_in <= 0.0);
        if !fresh && !due {
            return Approach::Walking;
        }
        unit.insert(March {
            goal: structure.entity,
            replan_in: self.balance.enemy_replan_secs,
        });
        match approach_tile(self.grid, &structure.footprint, errand.pos) {
            Some(tile) => {
                unit.insert(MoveTarget(tile_center(tile)));
                Approach::Walking
            }
            None => Approach::Blocked,
        }
    }

    pub fn assault(&self, unit: &mut EntityCommands, errand: Errand) {
        let goal = siege_goal(
            errand.role,
            errand.pos,
            errand.sight,
            errand.breaching_toward.or(errand.target),
            self.structures,
        )
        .and_then(|goal| self.structure(goal));
        let Some(goal) = goal else {
            if errand.target.is_some() {
                unit.remove::<Target>();
            }
            return;
        };
        let Some(chosen) =
            siege_target(Some(goal.entity), errand.breach).and_then(|c| self.structure(c))
        else {
            return;
        };
        if errand.target != Some(chosen.entity) {
            unit.insert(Target(chosen.entity));
        }
        if !matches!(self.advance_on(unit, &errand, chosen), Approach::Blocked) {
            return;
        }
        if let Some(found) = self.breach_toward(errand.pos, goal) {
            unit.insert((found, Target(found.obstacle)));
        }
    }

    pub fn run_for_the_castle(
        &self,
        unit: &mut EntityCommands,
        errand: Errand,
        blockers: &[Vec2],
        flank: Flank,
    ) {
        let detour = self.castle().and_then(|castle| {
            let rect = footprint_rect(&castle.footprint);
            (distance_to_rect(errand.pos, rect) > errand.reach)
                .then(|| flank_waypoint(errand.pos, rect.center(), blockers, flank))
                .flatten()
                .map(|waypoint| (castle.entity, waypoint))
        });
        let Some((castle, waypoint)) = detour else {
            self.assault(unit, errand);
            return;
        };
        if errand.target != Some(castle) {
            unit.insert(Target(castle));
        }
        if needs_repath(errand.move_target, waypoint) {
            unit.insert(MoveTarget(waypoint));
        }
        if errand.march.is_some() {
            unit.remove::<March>();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::sim::Sim;
    use crate::units::UnitKind;
    use crate::units::combat::Health;
    use crate::world::map::TILE;

    fn entity(n: u32) -> Entity {
        Entity::from_raw_u32(n).unwrap()
    }

    #[test]
    fn breach_replaces_only_the_goal_it_opens_the_way_to() {
        let breach = Breach {
            obstacle: entity(9),
            toward: entity(3),
        };
        assert_eq!(siege_target(Some(entity(3)), Some(breach)), Some(entity(9)));
        assert_eq!(siege_target(Some(entity(2)), Some(breach)), Some(entity(2)));
        assert_eq!(siege_target(None, Some(breach)), None);
    }

    fn structure(n: u32, kind: BuildingKind, min: IVec2) -> Structure {
        Structure {
            entity: entity(n),
            kind,
            footprint: Footprint {
                min,
                size: IVec2::ONE,
            },
            health: 100.0,
        }
    }

    #[test]
    fn each_role_picks_its_own_siege_goal() {
        let castle = structure(1, BuildingKind::Castle, IVec2::new(2, 5));
        let tower = structure(2, BuildingKind::Tower, IVec2::new(12, 5));
        let house = structure(3, BuildingKind::House, IVec2::new(9, 5));
        let structures = [castle, tower, house];
        let from = tile_center(IVec2::new(10, 5));
        let sight = 4.0 * TILE;
        let goal = |role| siege_goal(role, from, sight, None, &structures);
        assert_eq!(goal(Role::Runner), Some(entity(1)));
        assert_eq!(goal(Role::Common), Some(entity(2)));
        assert_eq!(goal(Role::Besieger), Some(entity(3)));
        let blind = siege_goal(Role::Common, from, 10.0, None, &structures);
        assert_eq!(blind, Some(entity(1)));
    }

    #[test]
    fn besiegers_keep_their_structure_and_may_pick_the_castle() {
        let castle = structure(1, BuildingKind::Castle, IVec2::new(5, 5));
        let near = structure(2, BuildingKind::House, IVec2::new(7, 5));
        let far = structure(3, BuildingKind::House, IVec2::new(12, 5));
        let structures = [castle, near, far];
        let beside_the_castle = tile_center(IVec2::new(4, 5));
        assert_eq!(
            besieged_structure(beside_the_castle, None, &structures),
            Some(entity(1))
        );
        let from = tile_center(IVec2::new(8, 5));
        assert_eq!(besieged_structure(from, None, &structures), Some(entity(2)));
        assert_eq!(
            besieged_structure(from, Some(entity(3)), &structures),
            Some(entity(3))
        );
        assert_eq!(
            besieged_structure(from, Some(entity(9)), &structures),
            Some(entity(2))
        );
    }

    fn wall(grid: &mut Grid, x: i32, ys: std::ops::Range<i32>, owner: Entity) {
        for y in ys {
            grid.occupy(IVec2::new(x, y), IVec2::ONE, owner);
        }
    }

    #[test]
    fn cheapest_obstacle_picks_weakest_building_in_the_way() {
        let (castle, strong, weak) = (entity(1), entity(2), entity(3));
        let mut grid = Grid::new(10, 7);
        grid.occupy(IVec2::new(8, 3), IVec2::ONE, castle);
        wall(&mut grid, 5, 0..4, strong);
        wall(&mut grid, 5, 4..7, weak);
        let cost = |e: Entity| match e {
            e if e == strong => Some(100.0),
            e if e == weak => Some(10.0),
            _ => None,
        };
        let found = cheapest_obstacle(&grid, IVec2::new(1, 3), IVec2::new(8, 3), cost);
        assert_eq!(found, Some(weak));
    }

    #[test]
    fn cheapest_obstacle_is_none_when_walking_around_is_cheaper() {
        let (castle, house) = (entity(1), entity(2));
        let mut grid = Grid::new(10, 7);
        grid.occupy(IVec2::new(8, 3), IVec2::ONE, castle);
        wall(&mut grid, 5, 0..6, house);
        let found = cheapest_obstacle(&grid, IVec2::new(1, 3), IVec2::new(8, 3), |_| Some(1000.0));
        assert_eq!(found, None);
    }

    #[test]
    fn cheapest_obstacle_never_picks_what_cannot_be_broken() {
        let (castle, rock, house) = (entity(1), entity(2), entity(3));
        let mut grid = Grid::new(10, 7);
        grid.occupy(IVec2::new(8, 3), IVec2::ONE, castle);
        wall(&mut grid, 5, 0..6, rock);
        wall(&mut grid, 5, 6..7, house);
        let cost = |e: Entity| (e == house).then_some(500.0);
        let found = cheapest_obstacle(&grid, IVec2::new(1, 3), IVec2::new(8, 3), cost);
        assert_eq!(found, Some(house));
    }

    #[test]
    fn approach_tile_skips_sides_that_cannot_be_reached() {
        let mut grid = Grid::new(12, 9);
        let footprint = Footprint {
            min: IVec2::new(5, 3),
            size: IVec2::new(2, 2),
        };
        grid.occupy(footprint.min, footprint.size, entity(1));
        for y in 0..9 {
            grid.occupy(IVec2::new(8, y), IVec2::ONE, entity(2));
        }
        let from = tile_center(IVec2::new(10, 4));
        assert_eq!(approach_tile(&grid, &footprint, from), None);
        let from = tile_center(IVec2::new(1, 4));
        let tile = approach_tile(&grid, &footprint, from).unwrap();
        assert_eq!(tile.x, 4);
    }

    #[test]
    fn tower_counts_by_distance_to_its_edge() {
        let tower = Structure {
            entity: entity(5),
            kind: BuildingKind::Tower,
            footprint: Footprint {
                min: IVec2::new(10, 10),
                size: IVec2::new(2, 2),
            },
            health: 100.0,
        };
        let house = Structure {
            kind: BuildingKind::House,
            entity: entity(6),
            ..tower
        };
        let rect = footprint_rect(&tower.footprint);
        let near_edge = Vec2::new(rect.max.x + 90.0, rect.center().y);
        assert_eq!(
            nearest_tower(near_edge, 100.0, &[house, tower]),
            Some(entity(5))
        );
        assert_eq!(nearest_tower(near_edge, 80.0, &[house, tower]), None);
    }

    fn castle_hurt(sim: &Sim, castle: Entity) -> bool {
        sim.get::<Health>(castle).is_wounded()
    }

    fn untouched(sim: &Sim, building: Entity) -> bool {
        !sim.get::<Health>(building).is_wounded()
    }

    #[test]
    fn enemy_marches_to_the_castle_and_damages_it() {
        let mut sim = Sim::new();
        let castle = sim.spawn_castle();
        let enemy = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(24, 10));
        let hit = sim.run_until(20.0, |sim| castle_hurt(sim, castle));
        assert!(hit);
        let footprint = sim.get::<Footprint>(castle);
        let reach = sim.resource::<Balance>().warrior_combat.range;
        assert!(distance_to_rect(sim.pos(enemy), footprint_rect(&footprint)) <= reach);
        let before = sim.get::<Health>(castle).current;
        sim.run_secs(3.0);
        assert!(sim.get::<Health>(castle).current < before);
    }

    #[test]
    fn enemy_walks_around_houses_without_attacking_them() {
        let mut sim = Sim::new();
        let castle = sim.spawn_castle();
        let houses: Vec<Entity> = (2..16)
            .step_by(2)
            .map(|y| sim.spawn_building(BuildingKind::House, IVec2::new(14, y)))
            .collect();
        sim.spawn_enemy(UnitKind::Warrior, IVec2::new(24, 10));
        let hit = sim.run_until(30.0, |sim| castle_hurt(sim, castle));
        assert!(hit);
        assert!(houses.iter().all(|house| untouched(&sim, *house)));
    }

    #[test]
    fn enemy_breaks_one_house_to_reach_a_walled_castle() {
        let mut sim = Sim::with_balance(|b| {
            b.house.size = IVec2::ONE;
            b.house.max_health = 30.0;
        });
        let castle = sim.spawn_castle();
        let footprint = sim.get::<Footprint>(castle);
        let ring: Vec<IVec2> = ring_around(footprint.min, footprint.size).collect();
        let houses: Vec<Entity> = ring
            .iter()
            .map(|tile| sim.spawn_building(BuildingKind::House, *tile))
            .collect();
        sim.spawn_enemy(UnitKind::Warrior, IVec2::new(24, 10));
        let hit = sim.run_until(40.0, |sim| castle_hurt(sim, castle));
        assert!(hit);
        let fallen = houses.iter().filter(|h| !sim.is_alive(**h)).count();
        assert_eq!(fallen, 1);
        let gap = ring
            .iter()
            .find(|tile| sim.grid().is_free(**tile))
            .copied()
            .unwrap();
        assert!(gap.x >= footprint.min.x + footprint.size.x);
    }

    #[test]
    fn enemy_fights_the_troops_before_the_castle() {
        let mut sim = Sim::new();
        let castle = sim.spawn_castle();
        let monk = sim.spawn_player(UnitKind::Monk, IVec2::new(17, 10));
        sim.spawn_enemy(UnitKind::Warrior, IVec2::new(21, 10));
        let killed = sim.run_until(20.0, |sim| !sim.is_alive(monk));
        assert!(killed);
        assert!(untouched(&sim, castle));
        let hit = sim.run_until(20.0, |sim| castle_hurt(sim, castle));
        assert!(hit);
    }

    #[test]
    fn enemy_attacks_a_tower_in_sight_before_the_castle() {
        let mut sim = Sim::new();
        let castle = sim.spawn_castle();
        let tower = sim.spawn_building(BuildingKind::Tower, IVec2::new(17, 13));
        let house = sim.spawn_building(BuildingKind::House, IVec2::new(17, 7));
        sim.spawn_enemy(UnitKind::Warrior, IVec2::new(21, 10));
        let hit = sim.run_until(15.0, |sim| !untouched(sim, tower));
        assert!(hit);
        assert!(untouched(&sim, castle));
        assert!(untouched(&sim, house));
    }

    #[test]
    fn enemy_goes_after_a_troop_far_beyond_its_sight() {
        let mut sim = Sim::with_balance(|b| b.detection_radius = TILE);
        let monk = sim.spawn_player(UnitKind::Monk, IVec2::new(5, 10));
        sim.spawn_enemy(UnitKind::Warrior, IVec2::new(30, 4));
        let hurt = sim.run_until(20.0, |sim| sim.get::<Health>(monk).is_wounded());
        assert!(hurt);
    }

    fn spawn_boss(sim: &mut Sim, tile: IVec2) -> Entity {
        let balance = sim.resource::<Balance>();
        let mut commands = sim.world_mut().commands();
        let spawned = crate::rounds::spawn_wave_enemies(
            &mut commands,
            &Grid::default(),
            &balance,
            crate::units::Faction::Black,
            crate::rounds::traits::WaveTraits::NONE,
            15,
            &[crate::rounds::waves::EnemySpec::boss(
                crate::rounds::bosses::Boss::Conqueror,
            )],
        );
        sim.world_mut().flush();
        let boss = spawned.enemies[0].0;
        sim.edit::<Transform>(boss, |t| {
            t.translation = tile_center(tile).extend(0.0);
        });
        boss
    }

    #[test]
    fn boss_smashes_the_nearest_building_even_with_a_free_path() {
        let mut sim = Sim::new();
        let castle = sim.spawn_castle();
        let houses: Vec<Entity> = (2..16)
            .step_by(2)
            .map(|y| sim.spawn_building(BuildingKind::House, IVec2::new(14, y)))
            .collect();
        let boss = spawn_boss(&mut sim, IVec2::new(24, 10));
        assert_eq!(sim.get::<Role>(boss), Role::Besieger);
        let smashed = sim.run_until(60.0, |sim| houses.iter().any(|h| !sim.is_alive(*h)));
        assert!(smashed, "the boss walked past every house");
        assert!(untouched(&sim, castle));
    }

    #[test]
    fn boss_walks_past_the_troops_that_strike_it() {
        let mut sim = Sim::with_balance(|b| b.warrior_combat.max_health = 1e6);
        let castle = sim.spawn_castle();
        let warrior = sim.spawn_player(UnitKind::Warrior, IVec2::new(20, 10));
        let boss = spawn_boss(&mut sim, IVec2::new(26, 10));
        let hit = sim.run_until(60.0, |sim| castle_hurt(sim, castle));
        assert!(hit, "the boss never reached the castle");
        assert!(sim.get::<Health>(boss).is_wounded());
        assert!(!sim.get::<Health>(warrior).is_wounded());
    }

    fn spawn_besieger(sim: &mut Sim, kind: UnitKind, tile: IVec2) -> Entity {
        let besieger = sim.spawn_enemy(kind, tile);
        sim.world_mut().entity_mut(besieger).insert(Role::Besieger);
        besieger
    }

    #[test]
    fn besieger_attacks_the_nearest_building_instead_of_a_nearby_troop() {
        let mut sim = Sim::with_balance(|b| {
            b.tower_attack.damage = 0.0;
            b.warrior_combat.max_health = 10_000.0;
        });
        let castle = sim.spawn_castle();
        let tower = sim.spawn_building(BuildingKind::Tower, IVec2::new(17, 13));
        let troop = sim.spawn_player(UnitKind::Monk, IVec2::new(20, 10));
        spawn_besieger(&mut sim, UnitKind::Warrior, IVec2::new(21, 10));
        let hit = sim.run_until(15.0, |sim| !untouched(sim, tower));
        assert!(hit, "the besieger never hit the tower");
        assert!(!sim.get::<Health>(troop).is_wounded());
        assert!(untouched(&sim, castle));
    }

    #[test]
    fn common_enemy_attacks_the_troop_before_the_tower() {
        let mut sim = Sim::with_balance(|b| b.tower_attack.damage = 0.0);
        let tower = sim.spawn_building(BuildingKind::Tower, IVec2::new(17, 13));
        let troop = sim.spawn_player(UnitKind::Monk, IVec2::new(20, 10));
        sim.spawn_enemy(UnitKind::Warrior, IVec2::new(21, 10));
        let hit = sim.run_until(15.0, |sim| sim.get::<Health>(troop).is_wounded());
        assert!(hit);
        assert!(untouched(&sim, tower));
    }

    #[test]
    fn blocked_besieger_breaks_a_building_to_reach_its_tower() {
        let mut sim = Sim::with_balance(|b| {
            b.house.size = IVec2::ONE;
            b.house.max_health = 30.0;
            b.tower_attack.damage = 0.0;
        });
        let tower = sim.spawn_building(BuildingKind::Tower, IVec2::new(14, 9));
        let footprint = sim.get::<Footprint>(tower);
        let houses: Vec<Entity> = ring_around(footprint.min, footprint.size)
            .collect::<Vec<_>>()
            .into_iter()
            .map(|tile| sim.spawn_building(BuildingKind::House, tile))
            .collect();
        let besieger = spawn_besieger(&mut sim, UnitKind::Warrior, IVec2::new(19, 10));
        sim.world_mut().entity_mut(besieger).insert(Target(tower));
        let hit = sim.run_until(40.0, |sim| !untouched(sim, tower));
        assert!(hit, "the besieger never opened a way to the tower");
        let fallen = houses.iter().filter(|h| !sim.is_alive(**h)).count();
        assert!(fallen >= 1);
        assert!(fallen < houses.len());
    }

    #[test]
    fn allies_never_attack_buildings() {
        let mut sim = Sim::new();
        let house = sim.spawn_building(BuildingKind::House, IVec2::new(10, 10));
        let warrior = sim.spawn_player(UnitKind::Warrior, IVec2::new(9, 10));
        sim.world_mut().entity_mut(warrior).insert(Target(house));
        sim.run_secs(3.0);
        assert!(untouched(&sim, house));
    }
}
