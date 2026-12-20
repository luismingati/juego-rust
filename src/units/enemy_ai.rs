use bevy::prelude::*;

use crate::buildings::{Building, BuildingKind};
use crate::core::balance::Balance;
use crate::core::grid::{
    Grid, distance_to_rect, find_path_weighted, footprint_rect, ring_around, tile_center,
    world_to_tile,
};
use crate::game::GameSet;
use crate::units::ai::{
    choose_target, contact_target, engage, follow_outflank, hold_line_x, is_front_liner,
    needs_repath, shoot_and_back_away, sight_for, steer_to_battle_line, steer_to_slot,
};
use crate::units::backline::{ArcherAim, archer_target, nearest_threat, retreat_point};
use crate::units::combat::{Health, LastAttacker, Target, in_range};
use crate::units::enemy_line::{ENEMY_SIDE, EnemyLines, Fighter, LineGroup, plan_enemy_lines};
use crate::units::formation::Rank;
use crate::units::outflank::spare_move;
use crate::units::role::Role;
use crate::units::runner::{Flank, flank_waypoint};
use crate::units::spatial::{SpatialGrid, rebuild_spatial_grid};
use crate::units::troops::HealTarget;
use crate::units::{MoveTarget, Pace, Path, Team, Unit, UnitKind};
use crate::world::map::{Footprint, walkable_rect};

pub struct EnemyAiPlugin;

impl Plugin for EnemyAiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            guide_enemies
                .in_set(GameSet::Ai)
                .after(rebuild_spatial_grid),
        );
    }
}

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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SiegeGoals {
    pub tower: Option<Entity>,
    pub building: Option<Entity>,
    pub castle: Option<Entity>,
}

impl SiegeGoals {
    pub fn goal(&self, role: Role) -> Option<Entity> {
        match role {
            Role::Common => self.tower.or(self.castle),
            Role::Besieger => self.tower.or(self.building).or(self.castle),
            Role::Runner => self.castle,
        }
    }

    fn structure_first(&self, role: Role) -> bool {
        role == Role::Besieger && self.tower.or(self.building).is_some()
    }
}

pub fn role_target(
    role: Role,
    unit: Option<Entity>,
    goals: SiegeGoals,
    breach: Option<Breach>,
) -> Option<Entity> {
    let unit = unit.filter(|_| !goals.structure_first(role));
    siege_target(unit, goals.goal(role), None, breach)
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

pub fn besieged_building(
    from: Vec2,
    radius: f32,
    current: Option<Entity>,
    structures: &[Structure],
) -> Option<Entity> {
    let buildings = || structures.iter().filter(|s| s.kind != BuildingKind::Castle);
    if let Some(kept) = current.filter(|c| buildings().any(|s| s.entity == *c)) {
        return Some(kept);
    }
    buildings()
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

struct Errand<'a> {
    pos: Vec2,
    reach: f32,
    target: Option<Entity>,
    move_target: Option<Vec2>,
    march: Option<&'a March>,
    breach: Option<Breach>,
}

impl Siege<'_> {
    fn run_for_the_castle(
        &self,
        unit: &mut EntityCommands,
        errand: Errand,
        blockers: &[Vec2],
        flank: Flank,
    ) {
        let Some(castle) = self.castle() else {
            if errand.target.is_some() {
                unit.remove::<Target>();
            }
            return;
        };
        let Some(chosen) = siege_target(None, None, Some(castle.entity), errand.breach)
            .and_then(|chosen| self.structure(chosen))
        else {
            return;
        };
        if errand.target != Some(chosen.entity) {
            unit.insert(Target(chosen.entity));
        }
        let rect = footprint_rect(&chosen.footprint);
        let in_reach = distance_to_rect(errand.pos, rect) <= errand.reach;
        let detour = (!in_reach)
            .then(|| flank_waypoint(errand.pos, rect.center(), blockers, flank))
            .flatten();
        if let Some(waypoint) = detour {
            if needs_repath(errand.move_target, waypoint) {
                unit.insert(MoveTarget(waypoint));
            }
            if errand.march.is_some() {
                unit.remove::<March>();
            }
            return;
        }
        let approach = self.advance_on(
            unit,
            errand.pos,
            chosen,
            errand.reach,
            errand.move_target,
            errand.march,
        );
        if !matches!(approach, Approach::Blocked) {
            return;
        }
        if let Some(found) = self.breach_toward(errand.pos, castle) {
            unit.insert((found, Target(found.obstacle)));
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
    Option<&'a Role>,
    Option<&'a Pace>,
);

#[derive(Clone, Copy)]
struct Soldier {
    entity: Entity,
    kind: UnitKind,
    pos: Vec2,
    target: Option<Entity>,
    move_target: Option<Vec2>,
    healing: bool,
}

struct LineWork<'a> {
    lines: &'a EnemyLines,
    players: &'a [(Entity, Vec2)],
    backline: &'a [(Entity, Vec2)],
    wall: &'a [(Entity, Vec2)],
    balance: &'a Balance,
    flank: Flank,
}

impl LineWork<'_> {
    fn fight(&self, unit: &mut EntityCommands, me: Soldier) -> bool {
        let Some(group) = self.lines.group(me.entity) else {
            return false;
        };
        match me.kind {
            UnitKind::Monk => self.tend(unit, me, group),
            UnitKind::Archer => self.shoot(unit, me, group),
            UnitKind::Warrior | UnitKind::Lancer => self.hold_front(unit, me, group),
        }
    }

    fn hold_spot(&self, kind: UnitKind, group: &LineGroup) -> Option<f32> {
        let range = self.balance.combat(kind).range;
        hold_line_x(
            kind,
            group.front_x,
            range,
            self.balance.backline_range_fraction,
        )
        .map(|x| ENEMY_SIDE.view_x(x))
    }

    fn threatened(&self, pos: Vec2) -> Option<Vec2> {
        nearest_threat(pos, self.balance.backline.threat_radius, self.players)
    }

    fn tend(&self, unit: &mut EntityCommands, me: Soldier, group: &LineGroup) -> bool {
        let Some(hold) = self.hold_spot(me.kind, group) else {
            return false;
        };
        if !me.healing && self.threatened(me.pos).is_none() {
            steer_to_battle_line(unit, me.pos, Some(hold), None, me.move_target);
        }
        true
    }

    fn shoot(&self, unit: &mut EntityCommands, me: Soldier, group: &LineGroup) -> bool {
        let side = ENEMY_SIDE;
        let range = self.balance.combat(me.kind).range;
        let aim = ArcherAim {
            from: side.view(me.pos),
            range,
            front_x: group.front_x,
        };
        let shot = archer_target(aim, &[], &group.field);
        let rules = &self.balance.backline;
        let bounds = side.view_rect(walkable_rect());
        let retreat = self.threatened(me.pos).map(|threat| {
            side.view(retreat_point(
                side.view(me.pos),
                side.view(threat),
                rules.retreat_step,
                bounds,
            ))
        });
        let current = me.target.map(Target);
        if shot.is_some() || retreat.is_some() {
            let tolerance = rules.retreat_step / 2.0;
            shoot_and_back_away(
                unit,
                current.as_ref(),
                shot,
                retreat,
                me.move_target,
                tolerance,
            );
            return true;
        }
        let Some(hold) = self.hold_spot(me.kind, group) else {
            return false;
        };
        steer_to_battle_line(unit, me.pos, Some(hold), None, me.move_target);
        true
    }

    fn hold_front(&self, unit: &mut EntityCommands, me: Soldier, group: &LineGroup) -> bool {
        let range = self.balance.combat(me.kind).range;
        let slot = self.lines.slots.get(&me.entity).copied();
        let rescue = self.lines.rescues.get(&me.entity).copied();
        let spare = slot.is_none_or(|s| s.rank == Rank::Reserve);
        if spare
            && rescue.is_none()
            && let Some(order) =
                spare_move(me.pos, group.clashing, self.backline, self.wall, self.flank)
        {
            follow_outflank(unit, me.pos, order, range, me.move_target);
            return true;
        }
        let position_of = |wanted: Entity| self.players.iter().copied().find(|(e, _)| *e == wanted);
        let current = me.target.and_then(position_of);
        let reach = self.balance.clash.contact_reach;
        let foe = contact_target(me.pos, current, self.players, reach)
            .or(rescue)
            .and_then(position_of);
        if let Some(foe) = foe {
            engage(unit, me.pos, foe, range, me.move_target);
            return true;
        }
        let sight = sight_for(self.balance, me.kind);
        let chosen =
            choose_target(me.pos, sight, current, self.players, None).and_then(position_of);
        let rules = &self.balance.formation;
        let stepping_in = |rank: Rank| {
            rank == Rank::Front
                && chosen.is_some_and(|(_, at)| in_range(me.pos, at, rules.step_in_reach))
        };
        match (slot, chosen) {
            (Some(slot), _) if !stepping_in(slot.rank) => {
                match chosen {
                    Some((chosen, _)) if me.target != Some(chosen) => {
                        unit.insert(Target(chosen));
                    }
                    None if me.target.is_some() => {
                        unit.remove::<Target>();
                    }
                    _ => {}
                }
                steer_to_slot(unit, me.pos, slot.pos, me.move_target, rules);
                true
            }
            (_, Some(chosen)) => {
                engage(unit, me.pos, chosen, range, me.move_target);
                true
            }
            _ => false,
        }
    }
}

fn keep_pace(unit: &mut EntityCommands, wanted: Option<f32>, current: Option<&Pace>) {
    match wanted {
        Some(pace) if current.is_none_or(|c| c.0 != pace) => {
            unit.insert(Pace(pace));
        }
        None if current.is_some() => {
            unit.remove::<Pace>();
        }
        _ => {}
    }
}

type Roster<'a> = (
    Entity,
    &'a Transform,
    &'a Team,
    &'a UnitKind,
    Option<&'a Role>,
    Option<&'a Target>,
);

fn fighter((entity, transform, _, kind, _, target): &Roster) -> Fighter {
    Fighter {
        entity: *entity,
        kind: **kind,
        pos: transform.translation.truncate(),
        target: target.map(|t| t.0),
    }
}

fn besieging(
    roster: &Roster,
    balance: &Balance,
    structures: &[Structure],
    castle: Option<Entity>,
) -> bool {
    let (_, transform, _, kind, role, target) = roster;
    if role.copied() != Some(Role::Besieger) {
        return false;
    }
    let pos = transform.translation.truncate();
    let radius = sight_for(balance, **kind).detection;
    let goals = SiegeGoals {
        tower: nearest_tower(pos, radius, structures),
        building: besieged_building(pos, radius, target.map(|t| t.0), structures),
        castle,
    };
    goals.structure_first(Role::Besieger)
}

fn guide_enemies(
    mut commands: Commands,
    time: Res<Time>,
    balance: Res<Balance>,
    grid: Res<Grid>,
    spatial: Res<SpatialGrid>,
    units: Query<Roster, (With<Unit>, With<Health>)>,
    buildings: Query<(Entity, &Building, &Footprint, &Health)>,
    mut brains: Query<EnemyBrain>,
) {
    let players: Vec<(Entity, Vec2)> = units
        .iter()
        .filter(|(_, _, team, ..)| **team == Team::Player)
        .map(|(entity, transform, ..)| (entity, transform.translation.truncate()))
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
    let blockers: Vec<Vec2> = players.iter().map(|(_, pos)| *pos).collect();
    let flank = Flank::new(balance.unit_radius, walkable_rect());
    let castle = siege.castle().map(|c| c.entity);
    let troops: Vec<Fighter> = units
        .iter()
        .filter(|(_, _, team, ..)| **team == Team::Player)
        .map(|roster| fighter(&roster))
        .collect();
    let in_line: Vec<Fighter> = units
        .iter()
        .filter(|roster| {
            *roster.2 == Team::Enemy
                && roster.4.copied() != Some(Role::Runner)
                && !besieging(roster, &balance, &structures, castle)
        })
        .map(|roster| fighter(&roster))
        .collect();
    let field = (walkable_rect().min.y, walkable_rect().max.y);
    let lines = plan_enemy_lines(&in_line, &troops, &balance, field);
    let ranks = |front: bool| -> Vec<(Entity, Vec2)> {
        troops
            .iter()
            .filter(|t| is_front_liner(t.kind) == front)
            .map(|t| (t.entity, t.pos))
            .collect()
    };
    let (backline, wall) = (ranks(false), ranks(true));
    let work = LineWork {
        lines: &lines,
        players: &players,
        backline: &backline,
        wall: &wall,
        balance: &balance,
        flank,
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
        role,
        pace,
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
        keep_pace(&mut unit, lines.pace.get(&entity).copied(), pace);
        let me = Soldier {
            entity,
            kind: *kind,
            pos,
            target: target.map(|t| t.0),
            move_target,
            healing,
        };
        if work.fight(&mut unit, me) {
            continue;
        }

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

        let role = role.copied().unwrap_or_default();
        if role == Role::Runner {
            let errand = Errand {
                pos,
                reach: stats.range,
                target: target.map(|t| t.0),
                move_target,
                march,
                breach: valid_breach,
            };
            siege.run_for_the_castle(&mut unit, errand, &blockers, flank);
            continue;
        }

        let sight = sight_for(&balance, *kind);
        let position_of = |wanted: Entity| players.iter().copied().find(|(e, _)| *e == wanted);
        let current = target.and_then(|t| position_of(t.0));
        let retaliation = attacker.and_then(|a| position_of(a.0)).map(|(e, _)| e);
        let nearby_players: Vec<(Entity, Vec2)> = spatial
            .within(pos, sight.detection)
            .into_iter()
            .filter(|near| near.team == Team::Player)
            .map(|near| (near.entity, near.pos))
            .collect();
        let foe = choose_target(pos, sight, current, &nearby_players, retaliation);
        let goals = SiegeGoals {
            tower: nearest_tower(pos, sight.detection, &structures),
            building: (role == Role::Besieger)
                .then(|| besieged_building(pos, sight.detection, target.map(|t| t.0), &structures))
                .flatten(),
            castle: siege.castle().map(|c| c.entity),
        };

        let Some(chosen) = role_target(role, foe, goals, valid_breach) else {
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
        let goal = goals.goal(role).and_then(|g| siege.structure(g));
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

    fn goals(tower: Option<u32>, building: Option<u32>, castle: Option<u32>) -> SiegeGoals {
        SiegeGoals {
            tower: tower.map(entity),
            building: building.map(entity),
            castle: castle.map(entity),
        }
    }

    #[test]
    fn common_enemies_keep_units_then_towers_then_castle() {
        let unit = Some(entity(1));
        let all = goals(Some(2), Some(4), Some(3));
        assert_eq!(role_target(Role::Common, unit, all, None), unit);
        assert_eq!(role_target(Role::Common, None, all, None), Some(entity(2)));
        let no_tower = goals(None, Some(4), Some(3));
        assert_eq!(
            role_target(Role::Common, None, no_tower, None),
            Some(entity(3))
        );
    }

    #[test]
    fn besiegers_put_towers_and_buildings_before_units() {
        let unit = Some(entity(1));
        let besieger = Role::Besieger;
        assert_eq!(
            role_target(besieger, unit, goals(Some(2), Some(4), Some(3)), None),
            Some(entity(2))
        );
        assert_eq!(
            role_target(besieger, unit, goals(None, Some(4), Some(3)), None),
            Some(entity(4))
        );
        assert_eq!(
            role_target(besieger, unit, goals(None, None, Some(3)), None),
            unit
        );
        assert_eq!(
            role_target(besieger, None, goals(None, None, Some(3)), None),
            Some(entity(3))
        );
    }

    #[test]
    fn besiegers_breach_toward_the_building_they_want() {
        let breach = Breach {
            obstacle: entity(9),
            toward: entity(4),
        };
        let wanted = goals(None, Some(4), Some(3));
        assert_eq!(
            role_target(Role::Besieger, None, wanted, Some(breach)),
            Some(entity(9))
        );
        assert_eq!(wanted.goal(Role::Besieger), Some(entity(4)));
        assert_eq!(wanted.goal(Role::Common), Some(entity(3)));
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
    fn besieged_building_keeps_its_choice_and_ignores_the_castle() {
        let castle = structure(1, BuildingKind::Castle, IVec2::new(5, 5));
        let near = structure(2, BuildingKind::House, IVec2::new(7, 5));
        let far = structure(3, BuildingKind::House, IVec2::new(9, 5));
        let structures = [castle, near, far];
        let from = tile_center(IVec2::new(6, 5));
        let radius = 4.0 * crate::world::map::TILE;
        assert_eq!(
            besieged_building(from, radius, None, &structures),
            Some(entity(2))
        );
        assert_eq!(
            besieged_building(from, radius, Some(entity(3)), &structures),
            Some(entity(3))
        );
        assert_eq!(
            besieged_building(from, radius, Some(entity(1)), &structures),
            Some(entity(2))
        );
        assert_eq!(besieged_building(from, 10.0, None, &[castle]), None);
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
    fn enemy_prefers_a_unit_in_range_over_the_castle() {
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
        let mut commands = sim.world_mut().commands();
        let spawned = crate::rounds::spawn_wave_enemies(
            &mut commands,
            &Grid::default(),
            &balance,
            crate::units::Faction::Black,
            15,
            &[crate::rounds::waves::EnemySpec::boss(UnitKind::Lancer)],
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
        assert_eq!(sim.get::<Role>(boss), Role::Besieger);
        let smashed = sim.run_until(60.0, |sim| houses.iter().any(|h| !sim.is_alive(*h)));
        assert!(smashed, "the boss walked past every house");
        let hit = sim.run_until(60.0, |sim| castle_hurt(sim, castle));
        assert!(hit);
    }

    fn spawn_besieger(sim: &mut Sim, kind: UnitKind, tile: IVec2) -> Entity {
        let besieger = sim.spawn_enemy(kind, tile);
        sim.world_mut().entity_mut(besieger).insert(Role::Besieger);
        besieger
    }

    #[test]
    fn besieger_attacks_a_nearby_tower_before_a_nearby_troop() {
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
        spawn_besieger(&mut sim, UnitKind::Warrior, IVec2::new(19, 10));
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
