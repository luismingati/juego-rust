use bevy::prelude::*;

use crate::buildings::{Building, BuildingKind};
use crate::cards::CardCollection;
use crate::core::balance::Balance;
use crate::core::grid::{Grid, find_path_weighted, tile_center, world_to_tile};
use crate::economy::{distance_to_rect, footprint_rect, ring_around};
use crate::game::GameSet;
use crate::units::ai::{choose_target, needs_repath, sight_for};
use crate::units::combat::{Health, LastAttacker, Target, in_range};
use crate::units::shelter::Sheltered;
use crate::units::troops::HealTarget;
use crate::units::{MoveTarget, Path, Team, Unit, UnitKind};
use crate::world::map::Footprint;

pub struct EnemyAiPlugin;

impl Plugin for EnemyAiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            (guide_enemies, retreat_fleeing).in_set(GameSet::Ai),
        );
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Fleeing {
    pub to: Vec2,
}

pub fn order_retreat(commands: &mut Commands, enemy: Entity, to: Vec2) {
    commands
        .entity(enemy)
        .remove::<(Target, Breach, March, HealTarget, Path, LastAttacker)>()
        .insert((Fleeing { to }, MoveTarget(to)));
}

fn retreat_fleeing(
    mut commands: Commands,
    balance: Res<Balance>,
    fleeing: Query<(Entity, &Fleeing, &Transform, Has<MoveTarget>, Has<Path>)>,
) {
    for (entity, fleeing, transform, moving, pathing) in &fleeing {
        let arrived = in_range(
            transform.translation.truncate(),
            fleeing.to,
            balance.rounds.flee_vanish_radius,
        );
        if arrived || (!moving && !pathing) {
            commands.entity(entity).despawn();
        }
    }
}

#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Wrecker;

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

pub fn siege_target(
    unit: Option<Entity>,
    tower: Option<Entity>,
    castle: Option<Entity>,
    breach: Option<Breach>,
) -> Option<Entity> {
    if unit.is_some() {
        return unit;
    }
    let goal = tower.or(castle)?;
    match breach {
        Some(breach) if breach.toward == goal => Some(breach.obstacle),
        _ => Some(goal),
    }
}

pub fn nearest_tower(from: Vec2, radius: f32, structures: &[Structure]) -> Option<Entity> {
    structures
        .iter()
        .filter(|s| s.kind == BuildingKind::Tower)
        .map(|s| {
            (
                s.entity,
                distance_to_rect(from, footprint_rect(&s.footprint)),
            )
        })
        .filter(|(_, distance)| *distance <= radius)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(entity, _)| entity)
}

pub fn structure_in_reach(from: Vec2, reach: f32, structures: &[Structure]) -> Option<Entity> {
    structures
        .iter()
        .map(|s| {
            (
                s.entity,
                distance_to_rect(from, footprint_rect(&s.footprint)),
            )
        })
        .filter(|(_, distance)| *distance <= reach)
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

struct Siege<'a> {
    grid: &'a Grid,
    balance: &'a Balance,
    structures: &'a [Structure],
}

impl Siege<'_> {
    fn structure(&self, entity: Entity) -> Option<&Structure> {
        self.structures.iter().find(|s| s.entity == entity)
    }

    fn castle(&self) -> Option<&Structure> {
        self.structures
            .iter()
            .find(|s| s.kind == BuildingKind::Castle)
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
        pos: Vec2,
        structure: &Structure,
        reach: f32,
        move_target: Option<Vec2>,
        march: Option<&March>,
    ) -> Approach {
        if distance_to_rect(pos, footprint_rect(&structure.footprint)) <= reach {
            if move_target.is_some() {
                unit.remove::<(MoveTarget, Path)>();
            }
            return Approach::InReach;
        }
        let fresh = march.is_none_or(|m| m.goal != structure.entity);
        let due = move_target.is_none() && march.is_none_or(|m| m.replan_in <= 0.0);
        if !fresh && !due {
            return Approach::Walking;
        }
        unit.insert(March {
            goal: structure.entity,
            replan_in: self.balance.enemy_replan_secs,
        });
        match approach_tile(self.grid, &structure.footprint, pos) {
            Some(tile) => {
                unit.insert(MoveTarget(tile_center(tile)));
                Approach::Walking
            }
            None => Approach::Blocked,
        }
    }
}

type EnemyBrain<'a> = (
    Entity,
    &'a UnitKind,
    &'a Team,
    &'a Transform,
    Option<&'a Target>,
    Option<&'a LastAttacker>,
    Option<&'a MoveTarget>,
    Option<&'a Breach>,
    Option<&'a mut March>,
    Has<HealTarget>,
    Has<Wrecker>,
);

fn guide_enemies(
    mut commands: Commands,
    time: Res<Time>,
    balance: Res<Balance>,
    grid: Res<Grid>,
    units: Query<(Entity, &Transform, &Team), (With<Unit>, With<Health>, Without<Sheltered>)>,
    buildings: Query<(Entity, &Building, &Footprint, &Health)>,
    mut brains: Query<EnemyBrain, Without<Fleeing>>,
) {
    let players: Vec<(Entity, Vec2)> = units
        .iter()
        .filter(|(_, _, team)| **team == Team::Player)
        .map(|(entity, transform, _)| (entity, transform.translation.truncate()))
        .collect();
    let structures: Vec<Structure> = buildings
        .iter()
        .filter(|(_, building, _, health)| {
            building.kind == BuildingKind::Castle || !health.is_dead()
        })
        .map(|(entity, building, footprint, health)| Structure {
            entity,
            kind: building.kind,
            footprint: *footprint,
            health: health.current,
        })
        .collect();
    let siege = Siege {
        grid: &grid,
        balance: &balance,
        structures: &structures,
    };
    let dt = time.delta_secs();
    for (
        entity,
        kind,
        team,
        transform,
        target,
        attacker,
        move_target,
        breach,
        mut march,
        healing,
        wrecker,
    ) in &mut brains
    {
        if *team != Team::Enemy {
            continue;
        }
        if let Some(march) = march.as_mut() {
            march.replan_in -= dt;
        }
        let march = march.as_deref();
        let pos = transform.translation.truncate();
        let move_target = move_target.map(|m| m.0);
        let stats = balance.combat(*kind);
        let mut unit = commands.entity(entity);

        if stats.damage <= 0.0 {
            if !healing && let Some(castle) = siege.castle() {
                siege.advance_on(
                    &mut unit,
                    pos,
                    castle,
                    balance.interact_reach,
                    move_target,
                    march,
                );
            }
            continue;
        }

        let breach = breach.copied();
        let valid_breach = breach.filter(|b| {
            siege.structure(b.obstacle).is_some() && siege.structure(b.toward).is_some()
        });
        if breach.is_some() && valid_breach.is_none() {
            unit.remove::<Breach>();
        }

        let sight = sight_for(&balance, &CardCollection::default(), *kind);
        let position_of = |wanted: Entity| players.iter().copied().find(|(e, _)| *e == wanted);
        let current = target.and_then(|t| position_of(t.0));
        let retaliation = attacker.and_then(|a| position_of(a.0)).map(|(e, _)| e);
        let foe = choose_target(pos, sight, current, &players, retaliation);
        let tower = nearest_tower(pos, sight.detection, &structures);
        let castle = siege.castle().map(|c| c.entity);
        let smashed = wrecker
            .then(|| structure_in_reach(pos, stats.range, &structures))
            .flatten();

        if foe.is_none()
            && let Some(building) = smashed
        {
            if target.map(|t| t.0) != Some(building) {
                unit.insert(Target(building));
            }
            if move_target.is_some() {
                unit.remove::<(MoveTarget, Path)>();
            }
            continue;
        }

        let Some(chosen) = siege_target(foe, tower, castle, valid_breach) else {
            if target.is_some() {
                unit.remove::<Target>();
            }
            continue;
        };
        if target.map(|t| t.0) != Some(chosen) {
            unit.insert(Target(chosen));
        }

        let Some(structure) = siege.structure(chosen) else {
            let chosen_pos = position_of(chosen).map_or(pos, |(_, p)| p);
            chase(
                &mut unit,
                pos,
                (chosen, chosen_pos),
                stats.range,
                move_target,
                march,
            );
            continue;
        };
        let approach = siege.advance_on(&mut unit, pos, structure, stats.range, move_target, march);
        if !matches!(approach, Approach::Blocked) {
            continue;
        }
        let goal = tower.or(castle).and_then(|g| siege.structure(g));
        if let Some(found) = goal.and_then(|goal| siege.breach_toward(pos, goal)) {
            unit.insert((found, Target(found.obstacle)));
        }
    }
}

fn chase(
    unit: &mut EntityCommands,
    pos: Vec2,
    (target, target_pos): (Entity, Vec2),
    range: f32,
    move_target: Option<Vec2>,
    march: Option<&March>,
) {
    if march.is_none_or(|m| m.goal != target) {
        unit.insert(March {
            goal: target,
            replan_in: 0.0,
        });
    }
    if in_range(pos, target_pos, range) {
        if move_target.is_some() {
            unit.remove::<(MoveTarget, Path)>();
        }
        return;
    }
    if needs_repath(move_target, target_pos) {
        unit.insert(MoveTarget(target_pos));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::buildings::Foundation;
    use crate::core::sim::Sim;

    fn entity(n: u32) -> Entity {
        Entity::from_raw_u32(n).unwrap()
    }

    #[test]
    fn units_come_first_then_towers_then_castle() {
        let (unit, tower, castle) = (Some(entity(1)), Some(entity(2)), Some(entity(3)));
        assert_eq!(siege_target(unit, tower, castle, None), unit);
        assert_eq!(siege_target(None, tower, castle, None), tower);
        assert_eq!(siege_target(None, None, castle, None), castle);
        assert_eq!(siege_target(None, None, None, None), None);
    }

    #[test]
    fn breach_replaces_only_the_goal_it_opens_the_way_to() {
        let castle = Some(entity(3));
        let breach = Breach {
            obstacle: entity(9),
            toward: entity(3),
        };
        assert_eq!(
            siege_target(None, None, castle, Some(breach)),
            Some(entity(9))
        );
        assert_eq!(
            siege_target(None, Some(entity(2)), castle, Some(breach)),
            Some(entity(2))
        );
        assert_eq!(
            siege_target(Some(entity(1)), None, castle, Some(breach)),
            Some(entity(1))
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
    fn enemy_breaks_through_a_foundation_too() {
        let mut sim = Sim::with_balance(|b| b.house.size = IVec2::ONE);
        let castle = sim.spawn_castle();
        let footprint = sim.get::<Footprint>(castle);
        let ring: Vec<IVec2> = ring_around(footprint.min, footprint.size).collect();
        let east = ring
            .iter()
            .copied()
            .find(|t| t.x == footprint.min.x + footprint.size.x && t.y == footprint.min.y + 1)
            .unwrap();
        for tile in ring.iter().filter(|t| **t != east) {
            sim.spawn_building(BuildingKind::House, *tile);
        }
        let foundation = sim.spawn_building(BuildingKind::House, east);
        sim.world_mut()
            .entity_mut(foundation)
            .insert((Foundation::default(), Health::full(40.0)));
        sim.spawn_enemy(UnitKind::Warrior, IVec2::new(24, 10));
        let hit = sim.run_until(40.0, |sim| castle_hurt(sim, castle));
        assert!(hit);
        assert!(!sim.is_alive(foundation));
    }

    #[test]
    fn enemy_prefers_a_unit_in_range_over_the_castle() {
        let mut sim = Sim::with_balance(|b| b.pawn_flee_radius = 0.0);
        let castle = sim.spawn_castle();
        let pawn = sim.spawn_player(UnitKind::Pawn, IVec2::new(17, 10));
        sim.spawn_enemy(UnitKind::Warrior, IVec2::new(21, 10));
        let killed = sim.run_until(20.0, |sim| !sim.is_alive(pawn));
        assert!(killed);
        assert!(untouched(&sim, castle));
        let hit = sim.run_until(20.0, |sim| castle_hurt(sim, castle));
        assert!(hit);
    }

    #[test]
    fn enemy_attacks_a_tower_in_range_before_the_castle() {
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
    fn enemy_retaliates_against_attacker_outside_its_radius() {
        let mut sim = Sim::with_balance(|b| {
            b.detection_radius = 100.0;
            b.archer_combat.range = 400.0;
        });
        let archer = sim.spawn_player(UnitKind::Archer, IVec2::new(10, 10));
        sim.spawn_enemy(UnitKind::Warrior, IVec2::new(15, 10));
        let hurt = sim.run_until(10.0, |sim| sim.get::<Health>(archer).is_wounded());
        assert!(hurt);
    }

    fn spawn_boss(sim: &mut Sim, tile: IVec2) -> Entity {
        let balance = sim.resource::<Balance>();
        let group = crate::rounds::waves::WaveGroup {
            spawn_point: 0,
            units: vec![crate::rounds::waves::EnemySpec::boss(UnitKind::Lancer)],
        };
        let mut commands = sim.world_mut().commands();
        let spawned = crate::rounds::spawn_wave_group(
            &mut commands,
            &Grid::default(),
            &balance,
            crate::units::Faction::Black,
            15,
            &group,
        );
        sim.world_mut().flush();
        let boss = spawned.enemies[0].0;
        sim.edit::<Transform>(boss, |t| {
            t.translation = tile_center(tile).extend(0.0);
        });
        boss
    }

    #[test]
    fn boss_smashes_buildings_on_its_way_even_with_a_free_path() {
        let mut sim = Sim::new();
        let castle = sim.spawn_castle();
        let houses: Vec<Entity> = (2..16)
            .step_by(2)
            .map(|y| sim.spawn_building(BuildingKind::House, IVec2::new(14, y)))
            .collect();
        let boss = spawn_boss(&mut sim, IVec2::new(24, 10));
        assert!(sim.has::<Wrecker>(boss));
        let smashed = sim.run_until(60.0, |sim| houses.iter().any(|h| !sim.is_alive(*h)));
        assert!(smashed, "the boss walked past every house");
        let hit = sim.run_until(60.0, |sim| castle_hurt(sim, castle));
        assert!(hit);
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
