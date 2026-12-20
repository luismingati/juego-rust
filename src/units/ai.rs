use std::collections::{HashMap, HashSet};

use bevy::prelude::*;

use crate::board::influence::{UpgradeBoost, boosted};
use crate::board::{MAX_SIZE, board_rect};
use crate::buildings::{Building, BuildingKind};
use crate::core::balance::Balance;
use crate::game::GameSet;
use crate::rounds::WaveEnemy;
use crate::units::backline::{
    ArcherAim, Battlefield, Guard, archer_target, assign_rescuers, nearest_threat,
    read_battlefield, retreat_point,
};
use crate::units::clash::unit_weight;
use crate::units::combat::{Health, Target, are_enemies, in_range};
use crate::units::formation::{
    FormationBalance, Member, Rank, Slot, clash_center, line_spot, place_line, threat_around,
};
use crate::units::fronts::{
    Foe, RearPost, Recruit, assign_to_threats, band_of, distinct_threats, share_by_weight,
    threat_weight,
};
use crate::units::interception::{Zone, most_pressing};
use crate::units::outflank::{Outflank, spare_move};
use crate::units::role::Role;
use crate::units::runner::{Flank, RunnerHunter, hunted_runner, runner_in_reach};
use crate::units::spatial::{SpatialGrid, rebuild_spatial_grid};
use crate::units::{MoveTarget, Path, Team, Unit, UnitKind};
use crate::world::map::{TILE, walkable_rect};

pub struct AiPlugin;

impl Plugin for AiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RearPost>().add_systems(
            FixedUpdate,
            think.in_set(GameSet::Ai).after(rebuild_spatial_grid),
        );
    }
}

const REPATH_DISTANCE: f32 = 24.0;
const LINE_SLACK: f32 = 24.0;
const RALLY_GAP: f32 = 3.0 * TILE;
const CASTLE_THREAT_RADIUS: f32 = 8.0 * TILE;
const CASTLE_THREAT_BONUS: f32 = 10.0 * TILE;
const SWITCH_MARGIN: f32 = 2.0 * TILE;

pub fn nearest_within(
    from: Vec2,
    radius: f32,
    candidates: impl IntoIterator<Item = (Entity, Vec2)>,
) -> Option<Entity> {
    candidates
        .into_iter()
        .map(|(entity, pos)| (entity, pos.distance_squared(from)))
        .filter(|(_, d2)| *d2 <= radius * radius)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(entity, _)| entity)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sight {
    pub detection: f32,
    pub keep: f32,
}

pub fn choose_target(
    from: Vec2,
    sight: Sight,
    current: Option<(Entity, Vec2)>,
    enemies: &[(Entity, Vec2)],
    retaliation: Option<Entity>,
) -> Option<Entity> {
    if let Some((entity, pos)) = current
        && in_range(from, pos, sight.keep)
    {
        return Some(entity);
    }
    nearest_within(from, sight.detection, enemies.iter().copied()).or(retaliation)
}

pub fn threat_score(from: Vec2, enemy: Vec2, castle: Option<Vec2>) -> f32 {
    let near_castle = castle.is_some_and(|castle| in_range(enemy, castle, CASTLE_THREAT_RADIUS));
    let bonus = if near_castle {
        CASTLE_THREAT_BONUS
    } else {
        0.0
    };
    from.distance(enemy) - bonus
}

pub fn choose_battle_target(
    from: Vec2,
    current: Option<(Entity, Vec2)>,
    enemies: &[(Entity, Vec2)],
    castle: Option<Vec2>,
) -> Option<Entity> {
    let score = |pos: Vec2| threat_score(from, pos, castle);
    let best = enemies
        .iter()
        .map(|(entity, pos)| (*entity, score(*pos)))
        .min_by(|a, b| a.1.total_cmp(&b.1));
    match (current, best) {
        (Some((entity, pos)), Some((_, best_score)))
            if score(pos) <= best_score + SWITCH_MARGIN =>
        {
            Some(entity)
        }
        (_, best) => best.map(|(entity, _)| entity),
    }
}

pub fn is_chased(role: Role, pos: Vec2, castle: Option<Vec2>) -> bool {
    role != Role::Runner || castle.is_some_and(|castle| in_range(pos, castle, CASTLE_THREAT_RADIUS))
}

pub fn needs_repath(current: Option<Vec2>, wanted: Vec2) -> bool {
    current.is_none_or(|current| !in_range(current, wanted, REPATH_DISTANCE))
}

pub fn is_front_liner(kind: UnitKind) -> bool {
    matches!(kind, UnitKind::Warrior | UnitKind::Lancer)
}

pub fn front_line_x(front_liners: impl IntoIterator<Item = Vec2>) -> Option<f32> {
    front_liners.into_iter().map(|pos| pos.x).reduce(f32::max)
}

pub fn hold_line_x(kind: UnitKind, front: Option<f32>, range: f32, fraction: f32) -> Option<f32> {
    if is_front_liner(kind) {
        return None;
    }
    front.map(|x| x - range * fraction)
}

pub fn battle_goal(pos: Vec2, hold_x: Option<f32>, rally_x: f32) -> Option<Vec2> {
    rear_goal(pos, hold_x, rally_x, None)
}

pub fn rear_goal(
    pos: Vec2,
    hold_x: Option<f32>,
    rally_x: f32,
    band: Option<(f32, f32)>,
) -> Option<Vec2> {
    let goal = Vec2::new(
        hold_x.unwrap_or(rally_x),
        band.map_or(pos.y, |(low, high)| pos.y.clamp(low, high)),
    );
    let off = (pos - goal).abs();
    (off.x > LINE_SLACK || off.y > LINE_SLACK).then_some(goal)
}

pub fn rejoin_band(pos: Vec2, hold_x: Option<f32>, band: Option<(f32, f32)>) -> Option<Vec2> {
    band.filter(|_| outside_band(pos, band))
        .and_then(|_| rear_goal(pos, hold_x, rally_x(), band))
}

pub fn outside_band(at: Vec2, band: Option<(f32, f32)>) -> bool {
    band.is_some_and(|(low, high)| at.y < low - LINE_SLACK || at.y > high + LINE_SLACK)
}

pub fn needs_new_goal(current: Option<Vec2>, goal: Vec2) -> bool {
    current.is_none_or(|current| (current.x - goal.x).abs() > REPATH_DISTANCE)
}

pub fn rally_x() -> f32 {
    board_rect(MAX_SIZE).max.x + RALLY_GAP
}

pub fn player_front_line(units: impl IntoIterator<Item = (Team, UnitKind, Vec2)>) -> Option<f32> {
    front_line_x(
        units
            .into_iter()
            .filter(|(team, kind, _)| *team == Team::Player && is_front_liner(*kind))
            .map(|(_, _, pos)| pos),
    )
}

pub fn steer_to_battle_line(
    unit: &mut EntityCommands,
    pos: Vec2,
    hold_x: Option<f32>,
    band: Option<(f32, f32)>,
    move_target: Option<Vec2>,
) {
    match rear_goal(pos, hold_x, rally_x(), band) {
        Some(goal) => {
            if needs_new_goal(move_target, goal)
                || move_target.is_some_and(|at| outside_band(at, band))
            {
                unit.insert(MoveTarget(goal));
            }
        }
        None => {
            if move_target.is_some() {
                unit.remove::<(MoveTarget, Path)>();
            }
        }
    }
}

#[derive(Clone, Copy)]
struct Snapshot {
    entity: Entity,
    pos: Vec2,
    team: Team,
    kind: UnitKind,
    role: Role,
    weight: f32,
}

type Brain<'a> = (
    Entity,
    &'a UnitKind,
    &'a Team,
    &'a Transform,
    Option<&'a Target>,
    Option<&'a MoveTarget>,
    Option<&'a UpgradeBoost>,
    Has<RunnerHunter>,
);

pub fn contact_target(
    from: Vec2,
    current: Option<(Entity, Vec2)>,
    enemies: &[(Entity, Vec2)],
    reach: f32,
) -> Option<Entity> {
    if let Some((entity, pos)) = current
        && in_range(from, pos, reach)
    {
        return Some(entity);
    }
    nearest_within(from, reach, enemies.iter().copied())
}

pub fn primary_threat(
    from: Vec2,
    enemies: &[(Entity, Vec2)],
    castle: Option<Vec2>,
) -> Option<Vec2> {
    enemies
        .iter()
        .map(|(_, pos)| (*pos, threat_score(from, *pos, castle)))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(pos, _)| pos)
}

pub fn rally_point() -> Vec2 {
    Vec2::new(rally_x(), board_rect(MAX_SIZE).center().y)
}

pub fn slot_goal(pos: Vec2, slot: Vec2, slack: f32) -> Option<Vec2> {
    (!in_range(pos, slot, slack)).then_some(slot)
}

struct FrontLine {
    slots: HashMap<Entity, Option<Slot>>,
    group_of: HashMap<Entity, usize>,
    clashing: Vec<bool>,
    rear: RearPost,
}

impl FrontLine {
    fn is_spare(&self, entity: Entity) -> bool {
        self.slots
            .get(&entity)
            .is_some_and(|slot| slot.is_none_or(|s| s.rank == Rank::Reserve))
    }

    fn is_clashing(&self, entity: Entity) -> bool {
        self.group_of
            .get(&entity)
            .is_some_and(|group| self.clashing[*group])
    }
}

struct Stand {
    slots: Vec<(Entity, Option<Slot>)>,
    clashing: bool,
}

fn hold_ground(
    members: &[(Entity, Member)],
    pressing: &[(Entity, Vec2)],
    foes: &[Vec2],
    castle: Option<Vec2>,
    balance: &Balance,
) -> Stand {
    let rules = &balance.formation;
    let rally = rally_point();
    let army = if members.is_empty() {
        rally
    } else {
        members.iter().map(|(_, m)| m.pos).sum::<Vec2>() / members.len() as f32
    };
    let threat = primary_threat(army, pressing, castle)
        .map(|primary| threat_around(primary, foes, rules.threat_group_radius));
    let reach = balance.clash.contact_reach;
    let engaged: Vec<Vec2> = members
        .iter()
        .map(|(_, m)| m.pos)
        .filter(|pos| foes.iter().any(|foe| in_range(*pos, *foe, reach)))
        .collect();
    let clash = clash_center(&engaged);
    let spot = line_spot(rally, threat, clash, rules);
    let field = (walkable_rect().min.y, walkable_rect().max.y);
    let only_members: Vec<Member> = members.iter().map(|(_, m)| *m).collect();
    let advancing = threat.is_some() && clash.is_none();
    let formation = place_line(&only_members, spot, advancing, rules, field);
    Stand {
        slots: members
            .iter()
            .zip(formation.slots)
            .map(|((entity, _), slot)| (*entity, slot))
            .collect(),
        clashing: clash.is_some(),
    }
}

fn front_line_slots(snapshot: &[Snapshot], castle: Option<Vec2>, balance: &Balance) -> FrontLine {
    let rules = &balance.formation;
    let mut members: Vec<(Entity, Member)> = snapshot
        .iter()
        .filter(|s| s.team == Team::Player && is_front_liner(s.kind))
        .map(|s| {
            let member = Member {
                kind: s.kind,
                pos: s.pos,
            };
            (s.entity, member)
        })
        .collect();
    members.sort_by_key(|(entity, _)| *entity);
    let (enemies, _) = enemies_of(snapshot, Team::Player, castle);
    let zone = Zone::new(rally_x(), rules.interception_width);
    let weight_of = |entity: Entity| {
        snapshot
            .iter()
            .find(|s| s.entity == entity)
            .map_or(0.0, |s| s.weight)
    };
    let foes: Vec<Foe> = enemies
        .iter()
        .map(|(entity, pos)| Foe {
            pos: *pos,
            weight: weight_of(*entity),
        })
        .collect();
    let threats = distinct_threats(zone, &foes, rules.lane_gap);
    if threats.len() < 2 || members.len() < 2 {
        let positions: Vec<Vec2> = enemies.iter().map(|(_, pos)| *pos).collect();
        let stand = hold_ground(
            &members,
            &most_pressing(zone, &enemies),
            &positions,
            castle,
            balance,
        );
        return FrontLine {
            group_of: stand.slots.iter().map(|(entity, _)| (*entity, 0)).collect(),
            slots: stand.slots.into_iter().collect(),
            clashing: vec![stand.clashing],
            rear: RearPost {
                front_x: front_line_x(members.iter().map(|(_, m)| m.pos)),
                band: None,
            },
        };
    }
    let sides = Sides {
        enemies: &enemies,
        foes: &foes,
        zone,
    };
    split_front(&members, &sides, &threats, castle, balance)
}

struct Sides<'a> {
    enemies: &'a [(Entity, Vec2)],
    foes: &'a [Foe],
    zone: Zone,
}

fn split_front(
    members: &[(Entity, Member)],
    sides: &Sides,
    threats: &[Vec<usize>],
    castle: Option<Vec2>,
    balance: &Balance,
) -> FrontLine {
    let Sides {
        enemies,
        foes,
        zone,
    } = *sides;
    let reach = balance.clash.contact_reach;
    let weights: Vec<f32> = threats.iter().map(|t| threat_weight(foes, t)).collect();
    let shares = share_by_weight(&weights, members.len());
    let centers: Vec<Vec2> = threats
        .iter()
        .map(|t| t.iter().map(|i| foes[*i].pos).sum::<Vec2>() / t.len() as f32)
        .collect();
    let recruits: Vec<Recruit> = members
        .iter()
        .map(|(_, m)| Recruit {
            pos: m.pos,
            locked_to: threats
                .iter()
                .position(|t| t.iter().any(|i| in_range(m.pos, foes[*i].pos, reach))),
        })
        .collect();
    let groups = assign_to_threats(&recruits, &centers, &shares);
    let mut line = FrontLine {
        slots: HashMap::new(),
        group_of: HashMap::new(),
        clashing: Vec::new(),
        rear: RearPost::default(),
    };
    let mut heaviest: Option<(f32, Vec<Slot>, Vec<Vec2>)> = None;
    for (index, threat) in threats.iter().enumerate() {
        let squad: Vec<(Entity, Member)> = members
            .iter()
            .zip(&groups)
            .filter(|(_, group)| **group == index)
            .map(|(member, _)| *member)
            .collect();
        if squad.is_empty() {
            continue;
        }
        let lane: Vec<(Entity, Vec2)> = threat.iter().map(|i| enemies[*i]).collect();
        let positions: Vec<Vec2> = lane.iter().map(|(_, pos)| *pos).collect();
        let pressing = most_pressing(zone, &lane);
        let stand = hold_ground(&squad, &pressing, &positions, castle, balance);
        let group = line.clashing.len();
        line.clashing.push(stand.clashing);
        let squad_weight: f32 = squad
            .iter()
            .map(|(_, m)| unit_weight(&balance.clash, m.kind, None))
            .sum();
        let placed: Vec<Slot> = stand.slots.iter().filter_map(|(_, slot)| *slot).collect();
        let at: Vec<Vec2> = squad.iter().map(|(_, m)| m.pos).collect();
        if heaviest.as_ref().is_none_or(|(w, ..)| squad_weight > *w) {
            heaviest = Some((squad_weight, placed, at));
        }
        for (entity, slot) in stand.slots {
            line.group_of.insert(entity, group);
            line.slots.insert(entity, slot);
        }
    }
    if let Some((_, placed, at)) = heaviest {
        line.rear = RearPost {
            front_x: front_line_x(at),
            band: band_of(placed.iter().map(|s| s.pos.y)),
        };
    }
    line
}

fn opposing_ranks(snapshot: &[Snapshot], team: Team, castle: Option<Vec2>) -> (Foes, Foes) {
    let (chased, _) = enemies_of(snapshot, team, castle);
    let kind_of = |entity: Entity| snapshot.iter().find(|s| s.entity == entity).map(|s| s.kind);
    chased
        .into_iter()
        .partition(|(entity, _)| kind_of(*entity).is_some_and(|kind| !is_front_liner(kind)))
}

pub fn think(
    mut commands: Commands,
    balance: Res<Balance>,
    spatial: Res<SpatialGrid>,
    mut rear: ResMut<RearPost>,
    everyone: Query<
        (
            Entity,
            &Transform,
            &Team,
            &UnitKind,
            Option<&Role>,
            Option<&WaveEnemy>,
        ),
        (With<Unit>, With<Health>),
    >,
    brains: Query<Brain>,
    buildings: Query<(&Building, &Transform)>,
) {
    let castle = buildings
        .iter()
        .find(|(building, _)| building.kind == BuildingKind::Castle)
        .map(|(_, transform)| transform.translation.truncate());
    let snapshot: Vec<Snapshot> = everyone
        .iter()
        .map(|(entity, transform, team, kind, role, wave)| Snapshot {
            entity,
            pos: transform.translation.truncate(),
            team: *team,
            kind: *kind,
            role: role.copied().unwrap_or_default(),
            weight: unit_weight(&balance.clash, *kind, wave.map(|w| w.spec)),
        })
        .collect();
    let positions: HashMap<Entity, Vec2> = snapshot.iter().map(|s| (s.entity, s.pos)).collect();
    let position_of = |entity: Entity| positions.get(&entity).map(|pos| (entity, *pos));
    let front = player_front_line(snapshot.iter().map(|s| (s.team, s.kind, s.pos)));
    let line = front_line_slots(&snapshot, castle, &balance);
    *rear = line.rear;
    let (backline, wall) = opposing_ranks(&snapshot, Team::Player, castle);
    let flank = Flank::new(balance.unit_radius, walkable_rect());
    let field = backline_field(&snapshot, castle, &balance);
    let targets: HashMap<Entity, Entity> = brains
        .iter()
        .filter_map(|(entity, _, _, _, target, ..)| target.map(|t| (entity, t.0)))
        .collect();
    let rescues = rescue_orders(&snapshot, &targets, &field, castle, &balance);
    let (enemies, runners) = enemies_of(&snapshot, Team::Player, castle);
    let chased: HashSet<Entity> = enemies.iter().map(|(entity, _)| *entity).collect();
    let chased_near = |pos: Vec2, radius: f32| -> Foes {
        spatial
            .within(pos, radius)
            .into_iter()
            .filter(|near| chased.contains(&near.entity))
            .map(|near| (near.entity, near.pos))
            .collect()
    };
    for (entity, kind, team, transform, target, move_target, boost, hunter) in &brains {
        if *team != Team::Player {
            continue;
        }
        let pos = transform.translation.truncate();
        let stats = boosted(*balance.combat(*kind), boost);
        if stats.damage <= 0.0 {
            continue;
        }
        let move_target = move_target.map(|m| m.0);
        let mut unit = commands.entity(entity);
        let current = target
            .and_then(|t| position_of(t.0))
            .filter(|(e, _)| chased.contains(e));
        let engaged = current.is_some_and(|(_, p)| in_range(pos, p, stats.range));
        let found = |chosen: Entity| (chosen, position_of(chosen).map_or(pos, |(_, p)| p));
        let sight = balance.detection_for(*kind);
        if let Some(runner) = hunted_runner(hunter, pos, sight, &runners) {
            engage(&mut unit, pos, found(runner), stats.range, move_target);
            continue;
        }
        let is_archer = *kind == UnitKind::Archer;
        if is_archer {
            let aim = ArcherAim {
                from: pos,
                range: stats.range,
                front_x: front,
            };
            let shot = archer_target(aim, &runners, &field);
            let rules = &balance.backline;
            let hold = hold_line_x(
                *kind,
                line.rear.front_x,
                stats.range,
                balance.backline_range_fraction,
            );
            let retreat = nearest_threat(
                pos,
                rules.threat_radius,
                &chased_near(pos, rules.threat_radius),
            )
            .map(|threat| retreat_point(pos, threat, rules.retreat_step, walkable_rect()))
            .or_else(|| rejoin_band(pos, hold, line.rear.band));
            if shot.is_some() || retreat.is_some() {
                let tolerance = rules.retreat_step / 2.0;
                shoot_and_back_away(&mut unit, target, shot, retreat, move_target, tolerance);
                continue;
            }
        }
        if let Some(runner) = runner_in_reach(pos, stats.range, engaged, is_archer, front, &runners)
        {
            strike_in_place(&mut unit, target, runner, move_target);
            continue;
        }
        if line.is_spare(entity)
            && !rescues.contains_key(&entity)
            && let Some(order) = spare_move(pos, line.is_clashing(entity), &backline, &wall, flank)
        {
            follow_outflank(&mut unit, pos, order, stats.range, move_target);
            continue;
        }
        if is_front_liner(*kind)
            && let Some(foe) = contact_target(
                pos,
                current,
                &chased_near(pos, balance.clash.contact_reach),
                balance.clash.contact_reach,
            )
        {
            engage(&mut unit, pos, found(foe), stats.range, move_target);
            continue;
        }
        if let Some(threat) = rescues.get(&entity) {
            engage(&mut unit, pos, found(*threat), stats.range, move_target);
            continue;
        }
        let chosen = choose_battle_target(pos, current, &enemies, castle);
        let stepping_in = |slot: &Slot| {
            slot.rank == Rank::Front
                && chosen
                    .and_then(position_of)
                    .is_some_and(|(_, at)| in_range(pos, at, balance.formation.step_in_reach))
        };
        if let Some(Some(slot)) = line.slots.get(&entity)
            && !stepping_in(slot)
        {
            match chosen {
                Some(chosen) => {
                    unit.insert(Target(chosen));
                }
                None if target.is_some() => {
                    unit.remove::<Target>();
                }
                None => {}
            }
            steer_to_slot(&mut unit, pos, slot.pos, move_target, &balance.formation);
            continue;
        }
        match chosen {
            Some(chosen) => {
                engage(&mut unit, pos, found(chosen), stats.range, move_target);
            }
            None => {
                if target.is_some() {
                    unit.remove::<Target>();
                }
                let hold = hold_line_x(
                    *kind,
                    line.rear.front_x,
                    stats.range,
                    balance.backline_range_fraction,
                );
                steer_to_battle_line(&mut unit, pos, hold, line.rear.band, move_target);
            }
        }
    }
}

fn backline_field(snapshot: &[Snapshot], castle: Option<Vec2>, balance: &Balance) -> Battlefield {
    let (enemies, _) = enemies_of(snapshot, Team::Player, castle);
    let positions = |front: bool| -> Vec<Vec2> {
        snapshot
            .iter()
            .filter(|s| s.team == Team::Player && is_front_liner(s.kind) == front)
            .map(|s| s.pos)
            .collect()
    };
    read_battlefield(
        &positions(false),
        &positions(true),
        &enemies,
        balance.backline.threat_radius,
        balance.clash.contact_reach,
    )
}

fn rescue_orders(
    snapshot: &[Snapshot],
    targets: &HashMap<Entity, Entity>,
    field: &Battlefield,
    castle: Option<Vec2>,
    balance: &Balance,
) -> HashMap<Entity, Entity> {
    let (enemies, _) = enemies_of(snapshot, Team::Player, castle);
    let reach = balance.clash.contact_reach;
    let guards: Vec<Guard> = snapshot
        .iter()
        .filter(|s| s.team == Team::Player && is_front_liner(s.kind))
        .map(|s| Guard {
            entity: s.entity,
            pos: s.pos,
            target: targets.get(&s.entity).copied(),
            free: !enemies.iter().any(|(_, foe)| in_range(s.pos, *foe, reach)),
        })
        .collect();
    assign_rescuers(&field.threats, &guards, reach)
        .into_iter()
        .collect()
}

pub fn shoot_and_back_away(
    unit: &mut EntityCommands,
    current: Option<&Target>,
    shot: Option<Entity>,
    retreat: Option<Vec2>,
    move_target: Option<Vec2>,
    tolerance: f32,
) {
    if let Some(shot) = shot
        && current.map(|t| t.0) != Some(shot)
    {
        unit.insert(Target(shot));
    }
    match retreat {
        Some(goal) => {
            if move_target.is_none_or(|current| !in_range(current, goal, tolerance)) {
                unit.insert(MoveTarget(goal));
            }
        }
        None => {
            if move_target.is_some() {
                unit.remove::<(MoveTarget, Path)>();
            }
        }
    }
}

pub fn steer_to_slot(
    unit: &mut EntityCommands,
    pos: Vec2,
    slot: Vec2,
    move_target: Option<Vec2>,
    rules: &FormationBalance,
) {
    match slot_goal(pos, slot, rules.slot_slack) {
        Some(goal) => {
            if move_target.is_none_or(|current| !in_range(current, goal, rules.slot_slack)) {
                unit.insert(MoveTarget(goal));
            }
        }
        None => {
            if move_target.is_some() {
                unit.remove::<(MoveTarget, Path)>();
            }
        }
    }
}

pub fn sight_for(balance: &Balance, kind: UnitKind) -> Sight {
    let detection = balance.detection_for(kind);
    Sight {
        detection,
        keep: detection * balance.target_keep_factor,
    }
}

type Foes = Vec<(Entity, Vec2)>;

fn enemies_of(snapshot: &[Snapshot], team: Team, castle: Option<Vec2>) -> (Foes, Foes) {
    let (mut chased, mut runners) = (Vec::new(), Vec::new());
    for s in snapshot.iter().filter(|s| are_enemies(team, s.team)) {
        let list = if is_chased(s.role, s.pos, castle) {
            &mut chased
        } else {
            &mut runners
        };
        list.push((s.entity, s.pos));
    }
    (chased, runners)
}

fn strike_in_place(
    unit: &mut EntityCommands,
    current: Option<&Target>,
    runner: Entity,
    move_target: Option<Vec2>,
) {
    if current.map(|t| t.0) != Some(runner) {
        unit.insert(Target(runner));
    }
    if move_target.is_some() {
        unit.remove::<(MoveTarget, Path)>();
    }
}

pub fn follow_outflank(
    unit: &mut EntityCommands,
    pos: Vec2,
    order: Outflank,
    range: f32,
    move_target: Option<Vec2>,
) {
    match order {
        Outflank::Around { waypoint, prey } => {
            unit.insert(Target(prey));
            if needs_repath(move_target, waypoint) {
                unit.insert(MoveTarget(waypoint));
            }
        }
        Outflank::Strike { prey, at } => engage(unit, pos, (prey, at), range, move_target),
    }
}

pub fn engage(
    unit: &mut EntityCommands,
    pos: Vec2,
    (target, target_pos): (Entity, Vec2),
    range: f32,
    move_target: Option<Vec2>,
) {
    unit.insert(Target(target));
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
    use crate::core::grid::tile_center;
    use crate::core::sim::Sim;
    use crate::units::combat::Swing;

    fn entity(n: u32) -> Entity {
        Entity::from_raw_u32(n).unwrap()
    }

    const SIGHT: Sight = Sight {
        detection: 100.0,
        keep: 150.0,
    };

    #[test]
    fn nearest_within_picks_closest_in_radius() {
        let candidates = [
            (entity(1), Vec2::new(80.0, 0.0)),
            (entity(2), Vec2::new(30.0, 0.0)),
            (entity(3), Vec2::new(500.0, 0.0)),
        ];
        assert_eq!(
            nearest_within(Vec2::ZERO, 100.0, candidates),
            Some(entity(2))
        );
        assert_eq!(nearest_within(Vec2::ZERO, 10.0, candidates), None);
    }

    #[test]
    fn keeps_current_target_while_within_keep_radius() {
        let enemies = [(entity(2), Vec2::new(10.0, 0.0))];
        let current = Some((entity(1), Vec2::new(120.0, 0.0)));
        assert_eq!(
            choose_target(Vec2::ZERO, SIGHT, current, &enemies, None),
            Some(entity(1))
        );
    }

    #[test]
    fn drops_current_target_beyond_keep_radius() {
        let enemies = [(entity(2), Vec2::new(90.0, 0.0))];
        let current = Some((entity(1), Vec2::new(200.0, 0.0)));
        assert_eq!(
            choose_target(Vec2::ZERO, SIGHT, current, &enemies, None),
            Some(entity(2))
        );
    }

    #[test]
    fn retaliates_only_when_nobody_is_in_detection_radius() {
        let near = [(entity(2), Vec2::new(50.0, 0.0))];
        assert_eq!(
            choose_target(Vec2::ZERO, SIGHT, None, &near, Some(entity(9))),
            Some(entity(2))
        );
        assert_eq!(
            choose_target(Vec2::ZERO, SIGHT, None, &[], Some(entity(9))),
            Some(entity(9))
        );
        assert_eq!(choose_target(Vec2::ZERO, SIGHT, None, &[], None), None);
    }

    #[test]
    fn troops_chase_runners_only_once_they_threaten_the_castle() {
        let castle = Some(Vec2::ZERO);
        let afield = Vec2::new(20.0 * TILE, 0.0);
        let at_the_gates = Vec2::new(3.0 * TILE, 0.0);
        assert!(!is_chased(Role::Runner, afield, castle));
        assert!(is_chased(Role::Runner, at_the_gates, castle));
        assert!(is_chased(Role::Common, afield, castle));
        assert!(is_chased(Role::Besieger, afield, None));
        assert!(!is_chased(Role::Runner, at_the_gates, None));
    }

    #[test]
    fn repath_only_when_target_moved_enough() {
        assert!(needs_repath(None, Vec2::ZERO));
        assert!(!needs_repath(Some(Vec2::new(5.0, 0.0)), Vec2::ZERO));
        assert!(needs_repath(Some(Vec2::new(100.0, 0.0)), Vec2::ZERO));
    }

    #[test]
    fn front_line_is_the_most_advanced_front_liner() {
        assert_eq!(front_line_x([]), None);
        let units = [
            (Team::Player, UnitKind::Warrior, Vec2::new(100.0, 0.0)),
            (Team::Player, UnitKind::Lancer, Vec2::new(250.0, 40.0)),
            (Team::Player, UnitKind::Archer, Vec2::new(900.0, 0.0)),
            (Team::Enemy, UnitKind::Warrior, Vec2::new(800.0, 0.0)),
        ];
        assert_eq!(player_front_line(units), Some(250.0));
    }

    #[test]
    fn archers_and_monks_hold_behind_the_front_by_a_share_of_their_range() {
        assert_eq!(hold_line_x(UnitKind::Warrior, Some(500.0), 64.0, 0.5), None);
        assert_eq!(
            hold_line_x(UnitKind::Archer, Some(500.0), 200.0, 0.5),
            Some(400.0)
        );
        assert_eq!(
            hold_line_x(UnitKind::Monk, Some(500.0), 100.0, 0.6),
            Some(440.0)
        );
        assert_eq!(hold_line_x(UnitKind::Archer, None, 200.0, 0.5), None);
    }

    #[test]
    fn front_liners_regroup_at_the_rally_line_from_either_side() {
        let rally = 800.0;
        assert_eq!(
            battle_goal(Vec2::new(0.0, 30.0), None, rally),
            Some(Vec2::new(800.0, 30.0))
        );
        assert_eq!(
            battle_goal(Vec2::new(1400.0, 30.0), None, rally),
            Some(Vec2::new(800.0, 30.0))
        );
        assert_eq!(battle_goal(Vec2::new(795.0, 30.0), None, rally), None);
    }

    #[test]
    fn backliners_step_to_their_line_from_either_side() {
        let hold = Some(300.0);
        assert_eq!(
            battle_goal(Vec2::new(0.0, 5.0), hold, 800.0),
            Some(Vec2::new(300.0, 5.0))
        );
        assert_eq!(
            battle_goal(Vec2::new(500.0, 5.0), hold, 800.0),
            Some(Vec2::new(300.0, 5.0))
        );
        assert_eq!(battle_goal(Vec2::new(310.0, 5.0), hold, 800.0), None);
        assert_eq!(
            battle_goal(Vec2::new(0.0, 5.0), Some(2000.0), 800.0),
            Some(Vec2::new(2000.0, 5.0))
        );
    }

    #[test]
    fn new_goal_only_when_the_line_moved_enough() {
        let goal = Vec2::new(300.0, 0.0);
        assert!(needs_new_goal(None, goal));
        assert!(!needs_new_goal(Some(Vec2::new(310.0, 90.0)), goal));
        assert!(needs_new_goal(Some(Vec2::new(200.0, 0.0)), goal));
    }

    fn full_health(sim: &Sim, unit: Entity) -> bool {
        let health = sim.get::<Health>(unit);
        health.current >= health.max
    }

    #[test]
    fn troop_marches_east_and_kills_the_enemy_it_meets() {
        let mut sim = Sim::new();
        let warrior = sim.spawn_player(UnitKind::Warrior, IVec2::new(5, 10));
        let enemy = sim.spawn_enemy(UnitKind::Monk, IVec2::new(24, 10));
        let killed = sim.run_until(30.0, |sim| !sim.is_alive(enemy));
        assert!(killed);
        assert!(sim.is_alive(warrior));
        assert!(full_health(&sim, warrior));
    }

    #[test]
    fn archer_keeps_behind_the_warrior_without_enemies() {
        let mut sim = Sim::new();
        let warrior = sim.spawn_player(UnitKind::Warrior, IVec2::new(8, 10));
        let archer = sim.spawn_player(UnitKind::Archer, IVec2::new(4, 10));
        sim.run_secs(20.0);
        let balance = sim.resource::<Balance>();
        let gap = balance.archer_combat.range * balance.backline_range_fraction;
        let front = sim.pos(warrior).x;
        assert!((front - rally_x()).abs() <= LINE_SLACK + 1.0);
        let behind = front - sim.pos(archer).x;
        assert!(
            (behind - gap).abs() <= LINE_SLACK + 8.0,
            "archer {behind} behind"
        );
    }

    #[test]
    fn lone_archer_leads_the_advance() {
        let mut sim = Sim::new();
        sim.spawn_player(UnitKind::Archer, IVec2::new(4, 10));
        let enemy = sim.spawn_enemy(UnitKind::Monk, IVec2::new(30, 10));
        let killed = sim.run_until(30.0, |sim| !sim.is_alive(enemy));
        assert!(killed);
    }

    #[test]
    fn outside_the_clash_the_target_ignores_distance_limits() {
        let far = (entity(1), Vec2::new(3000.0, 0.0));
        assert_eq!(
            choose_battle_target(Vec2::ZERO, None, &[far], None),
            Some(entity(1))
        );
    }

    #[test]
    fn enemies_near_the_castle_take_priority() {
        let castle = Vec2::ZERO;
        let raider = (entity(1), Vec2::new(4.0 * TILE, 0.0));
        let brawler = (entity(2), Vec2::new(14.0 * TILE, 0.0));
        let from = Vec2::new(12.0 * TILE, 0.0);
        assert_eq!(
            choose_battle_target(from, None, &[raider, brawler], Some(castle)),
            Some(entity(1))
        );
    }

    #[test]
    fn keeps_current_target_unless_another_is_clearly_better() {
        let current = (entity(1), Vec2::new(400.0, 0.0));
        let slightly_closer = (entity(2), Vec2::new(350.0, 0.0));
        let much_closer = (entity(3), Vec2::new(-50.0, 0.0));
        assert_eq!(
            choose_battle_target(Vec2::ZERO, Some(current), &[current, slightly_closer], None),
            Some(entity(1))
        );
        assert_eq!(
            choose_battle_target(
                Vec2::ZERO,
                Some(current),
                &[current, slightly_closer, much_closer],
                None
            ),
            Some(entity(3))
        );
    }

    #[test]
    fn idle_troops_wait_in_front_of_the_board_not_at_the_edge() {
        let mut sim = Sim::new();
        let warrior = sim.spawn_player(UnitKind::Warrior, IVec2::new(8, 4));
        sim.run_secs(15.0);
        assert!((sim.pos(warrior).x - rally_x()).abs() <= LINE_SLACK + 1.0);
    }

    #[test]
    fn the_line_marches_to_an_enemy_on_the_far_side_of_the_zone() {
        let mut sim = Sim::new();
        let warrior = sim.spawn_player(UnitKind::Warrior, IVec2::new(20, 17));
        let enemy = sim.spawn_enemy(UnitKind::Monk, IVec2::new(28, 2));
        let killed = sim.run_until(40.0, |sim| !sim.is_alive(enemy));
        assert!(killed);
        assert!(sim.is_alive(warrior));
    }

    #[test]
    fn backliners_follow_front_liners_fighting_beyond_the_rally_line() {
        let mut sim = Sim::with_balance(|b| b.detection_radius = TILE);
        sim.spawn_player(UnitKind::Warrior, IVec2::new(16, 10));
        let monk = sim.spawn_player(UnitKind::Monk, IVec2::new(12, 11));
        let brute = sim.spawn_enemy(UnitKind::Monk, IVec2::new(28, 10));
        sim.edit::<Health>(brute, |h| *h = Health::full(100_000.0));
        let followed = sim.run_until(20.0, |sim| sim.pos(monk).x > rally_x() + 1.5 * TILE);
        assert!(followed, "monk stayed at {}", sim.pos(monk).x / TILE);
    }

    #[test]
    fn the_whole_army_regroups_at_the_rally_line_after_a_horde() {
        let mut sim = Sim::new();
        let warrior = sim.spawn_player(UnitKind::Warrior, IVec2::new(30, 10));
        let archer = sim.spawn_player(UnitKind::Archer, IVec2::new(26, 10));
        sim.run_secs(20.0);
        assert!((sim.pos(warrior).x - rally_x()).abs() <= LINE_SLACK + 1.0);
        assert!(sim.pos(archer).x < sim.pos(warrior).x);
        assert!(rally_x() - sim.pos(archer).x < 6.0 * TILE);
    }

    #[test]
    fn in_contact_the_target_never_switches() {
        let current = (entity(1), Vec2::new(70.0, 0.0));
        let closer = (entity(2), Vec2::new(30.0, 0.0));
        let near_castle = (entity(3), Vec2::new(-500.0, 0.0));
        let enemies = [current, closer, near_castle];
        assert_eq!(
            contact_target(Vec2::ZERO, Some(current), &enemies, 80.0),
            Some(entity(1))
        );
        let gone = (entity(1), Vec2::new(300.0, 0.0));
        assert_eq!(
            contact_target(Vec2::ZERO, Some(gone), &enemies, 80.0),
            Some(entity(2))
        );
        assert_eq!(contact_target(Vec2::ZERO, None, &[near_castle], 80.0), None);
    }

    fn front_kinds() -> [(UnitKind, IVec2); 6] {
        [
            (UnitKind::Warrior, IVec2::new(10, 4)),
            (UnitKind::Lancer, IVec2::new(9, 12)),
            (UnitKind::Warrior, IVec2::new(12, 15)),
            (UnitKind::Lancer, IVec2::new(11, 6)),
            (UnitKind::Warrior, IVec2::new(8, 9)),
            (UnitKind::Lancer, IVec2::new(7, 16)),
        ]
    }

    fn spawn_front(sim: &mut Sim) -> (Vec<Entity>, Vec<Entity>) {
        spawn_front_at(sim, 0)
    }

    fn spawn_front_at(sim: &mut Sim, shift: i32) -> (Vec<Entity>, Vec<Entity>) {
        let mut warriors = Vec::new();
        let mut lancers = Vec::new();
        for (kind, tile) in front_kinds() {
            let unit = sim.spawn_player(kind, tile + IVec2::X * shift);
            match kind {
                UnitKind::Warrior => warriors.push(unit),
                _ => lancers.push(unit),
            }
        }
        (warriors, lancers)
    }

    fn mean_y(sim: &Sim, units: &[Entity]) -> f32 {
        units.iter().map(|u| sim.pos(*u).y).sum::<f32>() / units.len() as f32
    }

    fn sorted_heights(sim: &Sim, units: &[Entity]) -> Vec<f32> {
        let mut ys: Vec<f32> = units.iter().map(|u| sim.pos(*u).y).collect();
        ys.sort_by(f32::total_cmp);
        ys
    }

    fn assert_wall_at_the_rally_line(sim: &Sim, warriors: &[Entity], lancers: &[Entity]) {
        let rules = sim.resource::<Balance>().formation;
        let slack = rules.slot_slack + 4.0;
        for warrior in warriors {
            assert!((sim.pos(*warrior).x - rally_x()).abs() <= slack);
        }
        for lancer in lancers {
            let behind = rally_x() - sim.pos(*lancer).x;
            assert!((behind - rules.rank_gap).abs() <= 2.0 * slack, "{behind}");
        }
        let heights = sorted_heights(sim, warriors);
        for pair in heights.windows(2) {
            assert!((pair[1] - pair[0] - rules.file_spacing).abs() <= slack);
        }
        assert!((mean_y(sim, warriors) - rally_point().y).abs() <= slack);
    }

    #[test]
    fn the_front_line_forms_a_vertical_wall_at_the_rally_line() {
        let mut sim = Sim::new();
        let (warriors, lancers) = spawn_front(&mut sim);
        sim.run_secs(15.0);
        assert_wall_at_the_rally_line(&sim, &warriors, &lancers);
    }

    #[test]
    fn without_enemies_the_front_walks_back_to_the_rally_line_in_formation() {
        let mut sim = Sim::new();
        let (warriors, lancers) = spawn_front_at(&mut sim, 18);
        sim.run_secs(15.0);
        assert_wall_at_the_rally_line(&sim, &warriors, &lancers);
    }

    fn zone_limit(sim: &Sim) -> f32 {
        rally_x() + sim.resource::<Balance>().formation.interception_width
    }

    #[test]
    fn an_enemy_waiting_beyond_the_zone_does_not_draw_the_line() {
        let mut sim = Sim::new();
        let (warriors, lancers) = spawn_front(&mut sim);
        let enemy = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(33, 10));
        assert!(sim.pos(enemy).x > zone_limit(&sim) + 2.0 * TILE);
        sim.run_secs(15.0);
        assert!(sim.is_alive(enemy));
        assert_wall_at_the_rally_line(&sim, &warriors, &lancers);
    }

    #[test]
    fn an_enemy_inside_the_zone_is_met_by_the_line() {
        let mut sim = Sim::new();
        let (warriors, _) = spawn_front(&mut sim);
        sim.run_secs(10.0);
        let enemy = sim.spawn_enemy(UnitKind::Monk, IVec2::new(28, 10));
        sim.edit::<Health>(enemy, |h| *h = Health::full(1e6));
        assert!(sim.pos(enemy).x < zone_limit(&sim));
        let reach = sim.resource::<Balance>().clash.contact_reach;
        let met = sim.run_until(10.0, |sim| {
            warriors
                .iter()
                .any(|w| in_range(sim.pos(*w), sim.pos(enemy), reach))
        });
        assert!(met);
        let furthest = warriors
            .iter()
            .map(|w| sim.pos(*w).x)
            .fold(f32::NEG_INFINITY, f32::max);
        assert!(furthest > rally_x() + 3.0 * TILE);
        assert!(furthest < zone_limit(&sim));
    }

    #[test]
    fn an_enemy_past_the_zone_pulls_the_nearest_front_back_to_the_castle() {
        let mut sim = Sim::new();
        let castle = sim.spawn_castle();
        let (warriors, _) = spawn_front(&mut sim);
        sim.run_secs(10.0);
        let raider = sim.spawn_enemy(UnitKind::Monk, IVec2::new(22, 18));
        assert!(sim.pos(raider).x < rally_x());
        let castle_pos = sim.pos(castle);
        let mut closest_to_the_castle = f32::INFINITY;
        let caught = sim.run_until(30.0, |sim| {
            for warrior in &warriors {
                closest_to_the_castle =
                    closest_to_the_castle.min(sim.pos(*warrior).distance(castle_pos));
            }
            !sim.is_alive(raider)
        });
        assert!(caught);
        assert!(
            closest_to_the_castle < rally_x() - castle_pos.x - 6.0 * TILE,
            "{}",
            closest_to_the_castle / TILE
        );
    }

    #[test]
    fn the_line_follows_the_height_of_an_approaching_enemy() {
        for row in [17, 2] {
            let mut sim = Sim::new();
            let (warriors, _) = spawn_front(&mut sim);
            sim.run_secs(10.0);
            let enemy = sim.spawn_enemy(UnitKind::Monk, IVec2::new(35, row));
            sim.edit::<Health>(enemy, |h| *h = Health::full(1e6));
            sim.walk_to(enemy, tile_center(IVec2::new(28, row)));
            let followed = sim.run_until(6.0, |sim| {
                (mean_y(sim, &warriors) - sim.pos(enemy).y).abs() < 0.5 * TILE
                    && sim.pos(enemy).x - sim.pos(warriors[0]).x > 3.0 * TILE
            });
            assert!(
                followed,
                "linha em {} e inimigo em {}",
                mean_y(&sim, &warriors) / TILE,
                sim.pos(enemy).y / TILE
            );
        }
    }

    #[test]
    fn a_fallen_front_warrior_is_replaced_by_the_lancer_behind_it() {
        let mut sim = Sim::new();
        let (warriors, lancers) = spawn_front(&mut sim);
        sim.run_secs(15.0);
        let mut by_height = warriors.clone();
        by_height.sort_by(|a, b| sim.pos(*a).y.total_cmp(&sim.pos(*b).y));
        let fallen = by_height[1];
        let gap = sim.pos(fallen);
        let behind = *lancers
            .iter()
            .min_by(|a, b| {
                let da = (sim.pos(**a).y - gap.y).abs();
                let db = (sim.pos(**b).y - gap.y).abs();
                da.total_cmp(&db)
            })
            .unwrap();
        sim.world_mut().despawn(fallen);
        sim.run_secs(5.0);
        let filled = sim.pos(behind);
        assert!(filled.distance(gap) < 0.5 * TILE, "{filled} longe de {gap}");
        for warrior in [by_height[0], by_height[2]] {
            assert!((sim.pos(warrior).x - rally_x()).abs() < 0.5 * TILE);
        }
    }

    #[test]
    fn lancers_in_the_second_rank_strike_over_the_front() {
        let mut sim = Sim::with_balance(|b| {
            b.warrior_combat.max_health = 1e6;
            b.lancer_combat.max_health = 1e6;
        });
        let (warriors, lancers) = spawn_front(&mut sim);
        sim.run_secs(15.0);
        for row in [9, 10, 11] {
            sim.spawn_enemy(UnitKind::Warrior, IVec2::new(29, row));
        }
        let balance = sim.resource::<Balance>();
        let (rank_gap, reach) = (balance.formation.rank_gap, balance.clash.contact_reach);
        let mut cursor = sim.world().resource::<Messages<Swing>>().get_cursor();
        let struck_over = sim.run_until(15.0, |sim| {
            let front = warriors
                .iter()
                .map(|w| sim.pos(*w).x)
                .fold(f32::NEG_INFINITY, f32::max);
            let swings: Vec<Swing> = cursor
                .read(sim.world().resource::<Messages<Swing>>())
                .copied()
                .collect();
            let touching_the_front =
                |at: Vec2| warriors.iter().any(|w| in_range(sim.pos(*w), at, reach));
            swings.iter().any(|swing| {
                lancers.contains(&swing.attacker)
                    && swing.from.x < front - rank_gap / 2.0
                    && touching_the_front(swing.to)
            })
        });
        assert!(struck_over);
    }
}
