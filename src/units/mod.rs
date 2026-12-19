use std::collections::HashMap;

use bevy::prelude::*;
use bevy::sprite::Anchor;

use crate::board::influence::{UpgradeBoost, upgrade_speed_factor};
use crate::cards::powers::{WarCryBuff, speed_factor};
use crate::core::balance::Balance;
use crate::core::grid::{Grid, tile_center, world_to_tile};
use crate::game::GameSet;
use crate::world::map::walkable_rect;
use crate::world::sprites::{FrameAnimation, Sheet, YSort};

pub mod ai;
pub mod battle_fx;
pub mod combat;
pub mod decree_effects;
pub mod enemy_ai;
pub mod role;
pub mod runner;
pub mod troops;

pub struct UnitsPlugin;

impl Plugin for UnitsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            (plan_paths, follow_paths, separate_units)
                .chain()
                .in_set(GameSet::Movement),
        );
        app.add_plugins((
            combat::CombatPlugin,
            ai::AiPlugin,
            enemy_ai::EnemyAiPlugin,
            troops::TroopsPlugin,
            decree_effects::DecreeEffectsPlugin,
        ));
    }
}

pub struct UnitsViewPlugin;

impl Plugin for UnitsViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<UnitSprites>().add_systems(
            Update,
            (attach_unit_sprites, sync_unit_animation, sync_facing).chain(),
        );
        app.add_plugins((
            combat::CombatViewPlugin,
            battle_fx::BattleFxPlugin,
            troops::TroopsViewPlugin,
            decree_effects::DecreeEffectsViewPlugin,
        ));
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UnitKind {
    Warrior,
    Lancer,
    Archer,
    Monk,
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Team {
    Player,
    Enemy,
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Faction {
    Blue,
    Red,
    Yellow,
    Purple,
    Black,
}

impl Faction {
    pub fn folder(self) -> &'static str {
        match self {
            Faction::Blue => "Blue",
            Faction::Red => "Red",
            Faction::Yellow => "Yellow",
            Faction::Purple => "Purple",
            Faction::Black => "Black",
        }
    }
}

#[derive(Component, Clone, Copy, Debug, Default)]
pub struct Unit;

#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Facing {
    pub left: bool,
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct MoveTarget(pub Vec2);

#[derive(Component, Clone, Debug, Default)]
pub struct Path {
    pub waypoints: Vec<Vec2>,
    pub next: usize,
    pub best_remaining: f32,
    pub stalled_for: f32,
}

impl Path {
    pub fn new(waypoints: Vec<Vec2>) -> Self {
        Self {
            waypoints,
            next: 0,
            best_remaining: f32::INFINITY,
            stalled_for: 0.0,
        }
    }

    pub fn destination(&self) -> Option<Vec2> {
        self.waypoints.last().copied()
    }

    fn start_leg(&mut self, next: usize) {
        self.next = next;
        self.best_remaining = f32::INFINITY;
        self.stalled_for = 0.0;
    }
}

const STALL_PROGRESS: f32 = 1.0;
const STALL_LIMIT_SECS: f32 = 0.6;

pub fn is_stalled(path: &mut Path, remaining: f32, dt: f32) -> bool {
    if remaining < path.best_remaining - STALL_PROGRESS {
        path.best_remaining = remaining;
        path.stalled_for = 0.0;
        return false;
    }
    path.stalled_for += dt;
    path.stalled_for >= STALL_LIMIT_SECS
}

pub fn spawn_unit(
    commands: &mut Commands,
    kind: UnitKind,
    team: Team,
    faction: Faction,
    pos: Vec2,
) -> Entity {
    commands
        .spawn((
            Name::new(format!("{kind:?}")),
            Unit,
            kind,
            team,
            faction,
            Facing::default(),
            Transform::from_translation(pos.extend(0.0)),
        ))
        .id()
}

pub fn spawn_player_unit(commands: &mut Commands, kind: UnitKind, pos: Vec2) -> Entity {
    spawn_unit(commands, kind, Team::Player, Faction::Blue, pos)
}

pub fn step_towards(from: Vec2, to: Vec2, max_distance: f32) -> (Vec2, bool) {
    let offset = to - from;
    let distance = offset.length();
    if distance <= max_distance {
        (to, true)
    } else {
        (from + offset / distance * max_distance, false)
    }
}

const WAYPOINT_SLACK: f32 = 16.0;

pub fn passed_waypoint(pos: Vec2, waypoint: Vec2, intermediate: bool) -> bool {
    intermediate && pos.distance_squared(waypoint) <= WAYPOINT_SLACK * WAYPOINT_SLACK
}

pub fn plan_waypoints(grid: &Grid, from: Vec2, target: Vec2) -> Option<Vec<Vec2>> {
    let start = world_to_tile(from);
    let wanted = world_to_tile(target);
    let goal = grid.nearest_free(wanted)?;
    let tiles = grid.find_path(start, goal)?;
    let mut waypoints: Vec<Vec2> = tiles.into_iter().skip(1).map(tile_center).collect();
    let exact = if goal == wanted {
        target
    } else {
        tile_center(goal)
    };
    match waypoints.last_mut() {
        Some(last) => *last = exact,
        None => waypoints.push(exact),
    }
    Some(waypoints)
}

fn plan_paths(
    mut commands: Commands,
    grid: Res<Grid>,
    query: Query<(Entity, &Transform, &MoveTarget), Changed<MoveTarget>>,
) {
    for (entity, transform, target) in &query {
        match plan_waypoints(&grid, transform.translation.truncate(), target.0) {
            Some(waypoints) => {
                commands.entity(entity).insert(Path::new(waypoints));
            }
            None => {
                commands.entity(entity).remove::<(MoveTarget, Path)>();
            }
        }
    }
}

fn follow_paths(
    mut commands: Commands,
    time: Res<Time>,
    balance: Res<Balance>,
    mut query: Query<(
        Entity,
        &UnitKind,
        &mut Path,
        &mut Transform,
        &mut Facing,
        Option<&WarCryBuff>,
        Option<&UpgradeBoost>,
    )>,
) {
    for (entity, kind, mut path, mut transform, mut facing, buff, boost) in &mut query {
        let speed = balance.unit(*kind).speed * speed_factor(buff) * upgrade_speed_factor(boost);
        let mut budget = speed * time.delta_secs();
        let mut pos = transform.translation.truncate();
        let start = pos;
        let leg = path.next;
        while budget > 0.0 {
            let Some(waypoint) = path.waypoints.get(path.next).copied() else {
                break;
            };
            if passed_waypoint(pos, waypoint, path.next + 1 < path.waypoints.len()) {
                path.next += 1;
                continue;
            }
            let (next, arrived) = step_towards(pos, waypoint, budget);
            budget -= pos.distance(next);
            pos = next;
            if !arrived {
                break;
            }
            path.next += 1;
        }
        let dx = pos.x - start.x;
        if dx.abs() > f32::EPSILON {
            facing.left = dx < 0.0;
        }
        transform.translation.x = pos.x;
        transform.translation.y = pos.y;
        if path.next != leg {
            let next = path.next;
            path.start_leg(next);
        }
        let Some(waypoint) = path.waypoints.get(path.next).copied() else {
            commands.entity(entity).remove::<(MoveTarget, Path)>();
            continue;
        };
        if !is_stalled(&mut path, pos.distance(waypoint), time.delta_secs()) {
            continue;
        }
        if path.next + 1 < path.waypoints.len() {
            let next = path.next + 1;
            path.start_leg(next);
        } else {
            commands.entity(entity).remove::<(MoveTarget, Path)>();
        }
    }
}

pub fn separation_push(a: Vec2, b: Vec2, min_distance: f32) -> Vec2 {
    let offset = a - b;
    let distance = offset.length();
    if distance >= min_distance {
        return Vec2::ZERO;
    }
    let direction = if distance > 1e-3 {
        offset / distance
    } else {
        Vec2::X
    };
    direction * (min_distance - distance) / 2.0
}

#[derive(Component)]
pub struct NoCollision;

fn separate_units(
    grid: Res<Grid>,
    balance: Res<Balance>,
    mut query: Query<(Entity, &mut Transform), (With<Unit>, Without<NoCollision>)>,
) {
    let min_distance = balance.unit_radius * 2.0;
    let positions: Vec<(Entity, Vec2)> = query
        .iter()
        .map(|(e, t)| (e, t.translation.truncate()))
        .collect();
    let mut pushes: HashMap<Entity, Vec2> = HashMap::new();
    for (i, (ea, pa)) in positions.iter().enumerate() {
        for (eb, pb) in &positions[i + 1..] {
            let push = separation_push(*pa, *pb, min_distance);
            if push != Vec2::ZERO {
                *pushes.entry(*ea).or_default() += push;
                *pushes.entry(*eb).or_default() -= push;
            }
        }
    }
    let bounds = walkable_rect();
    for (entity, push) in pushes {
        let Ok((_, mut transform)) = query.get_mut(entity) else {
            continue;
        };
        let from = transform.translation.truncate();
        let to = (from + push).clamp(bounds.min, bounds.max);
        let from_tile = world_to_tile(from);
        let to_tile = world_to_tile(to);
        if to_tile != from_tile && !grid.is_free(to_tile) {
            continue;
        }
        transform.translation.x = to.x;
        transform.translation.y = to.y;
    }
}

const UNIT_FRAME: u32 = 192;
const LANCER_FRAME: u32 = 320;
const UNIT_ANCHOR: Anchor = Anchor(Vec2::new(0.0, -0.167));
const LANCER_ANCHOR: Anchor = Anchor(Vec2::new(0.0, -0.09));
const MONK_ANCHOR: Anchor = Anchor(Vec2::new(0.0, -0.15));

pub fn unit_frame(kind: UnitKind) -> u32 {
    match kind {
        UnitKind::Lancer => LANCER_FRAME,
        _ => UNIT_FRAME,
    }
}

pub fn unit_anchor(kind: UnitKind) -> Anchor {
    match kind {
        UnitKind::Lancer => LANCER_ANCHOR,
        UnitKind::Monk => MONK_ANCHOR,
        _ => UNIT_ANCHOR,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AimDir {
    Up,
    UpRight,
    #[default]
    Right,
    DownRight,
    Down,
}

pub fn aim_dir(offset: Vec2) -> AimDir {
    if offset == Vec2::ZERO {
        return AimDir::Right;
    }
    let degrees = offset.y.atan2(offset.x.abs()).to_degrees();
    match degrees {
        d if d > 67.5 => AimDir::Up,
        d if d > 22.5 => AimDir::UpRight,
        d if d >= -22.5 => AimDir::Right,
        d if d >= -67.5 => AimDir::DownRight,
        _ => AimDir::Down,
    }
}

pub fn attack_anim(kind: UnitKind, offset: Vec2) -> UnitAnim {
    match kind {
        UnitKind::Lancer => UnitAnim::Attack(aim_dir(offset)),
        _ => UnitAnim::Attack(AimDir::Right),
    }
}
const ANIMATION_FPS: f32 = 10.0;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UnitAnim {
    Idle,
    Run,
    Attack(AimDir),
    Guard,
}

#[derive(Component, Clone, Debug)]
pub struct AttackPose {
    pub timer: Timer,
    pub anim: UnitAnim,
}

impl AttackPose {
    pub fn new(kind: UnitKind, offset: Vec2) -> Self {
        let anim = attack_anim(kind, offset);
        Self {
            timer: Timer::from_seconds(unit_anim_duration(kind, anim), TimerMode::Once),
            anim,
        }
    }
}

pub fn unit_anim_duration(kind: UnitKind, anim: UnitAnim) -> f32 {
    unit_anim_file(kind, anim).1 as f32 / ANIMATION_FPS
}

pub fn unit_anim_file(kind: UnitKind, anim: UnitAnim) -> (&'static str, usize) {
    match (kind, anim) {
        (UnitKind::Warrior, UnitAnim::Idle) => ("Warrior/Warrior_Idle.png", 8),
        (UnitKind::Warrior, UnitAnim::Run) => ("Warrior/Warrior_Run.png", 6),
        (UnitKind::Warrior, UnitAnim::Attack(_)) => ("Warrior/Warrior_Attack1.png", 4),
        (UnitKind::Warrior, UnitAnim::Guard) => ("Warrior/Warrior_Guard.png", 6),
        (UnitKind::Lancer, UnitAnim::Idle) => ("Lancer/Lancer_Idle.png", 12),
        (UnitKind::Lancer, UnitAnim::Attack(AimDir::Up)) => ("Lancer/Lancer_Up_Attack.png", 3),
        (UnitKind::Lancer, UnitAnim::Attack(AimDir::UpRight)) => {
            ("Lancer/Lancer_UpRight_Attack.png", 3)
        }
        (UnitKind::Lancer, UnitAnim::Attack(AimDir::Right)) => {
            ("Lancer/Lancer_Right_Attack.png", 3)
        }
        (UnitKind::Lancer, UnitAnim::Attack(AimDir::DownRight)) => {
            ("Lancer/Lancer_DownRight_Attack.png", 3)
        }
        (UnitKind::Lancer, UnitAnim::Attack(AimDir::Down)) => ("Lancer/Lancer_Down_Attack.png", 3),
        (UnitKind::Lancer, _) => ("Lancer/Lancer_Run.png", 6),
        (UnitKind::Archer, UnitAnim::Idle) => ("Archer/Archer_Idle.png", 6),
        (UnitKind::Archer, UnitAnim::Attack(_)) => ("Archer/Archer_Shoot.png", 8),
        (UnitKind::Archer, _) => ("Archer/Archer_Run.png", 4),
        (UnitKind::Monk, UnitAnim::Idle) => ("Monk/Idle.png", 6),
        (UnitKind::Monk, UnitAnim::Attack(_)) => ("Monk/Heal.png", 11),
        (UnitKind::Monk, _) => ("Monk/Run.png", 4),
    }
}

#[derive(Resource, Default)]
pub struct UnitSprites {
    sheets: HashMap<(Faction, UnitKind, UnitAnim), Sheet>,
}

impl UnitSprites {
    pub fn get(
        &mut self,
        asset_server: &AssetServer,
        layouts: &mut Assets<TextureAtlasLayout>,
        faction: Faction,
        kind: UnitKind,
        anim: UnitAnim,
    ) -> Sheet {
        self.sheets
            .entry((faction, kind, anim))
            .or_insert_with(|| {
                let (file, frames) = unit_anim_file(kind, anim);
                Sheet::load(
                    asset_server,
                    layouts,
                    &format!("tiny_swords/Units/{} Units/{file}", faction.folder()),
                    UVec2::splat(unit_frame(kind)),
                    frames,
                )
            })
            .clone()
    }
}

fn attach_unit_sprites(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    mut sprites: ResMut<UnitSprites>,
    query: Query<(Entity, &UnitKind, &Faction), Added<Unit>>,
) {
    for (entity, kind, faction) in &query {
        let sheet = sprites.get(&asset_server, &mut layouts, *faction, *kind, UnitAnim::Idle);
        commands.entity(entity).insert((
            UnitAnim::Idle,
            sheet.sprite(entity.index_u32() as usize),
            sheet.animation(ANIMATION_FPS),
            unit_anchor(*kind),
            YSort,
        ));
    }
}

fn sync_unit_animation(
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    mut sprites: ResMut<UnitSprites>,
    mut query: Query<
        (
            &UnitKind,
            &Faction,
            &mut UnitAnim,
            &mut Sprite,
            &mut FrameAnimation,
            Has<Path>,
            Option<&AttackPose>,
        ),
        With<Unit>,
    >,
) {
    for (kind, faction, mut current, mut sprite, mut animation, moving, pose) in &mut query {
        let wanted = idle_or_run(moving, pose);
        if *current == wanted {
            continue;
        }
        *current = wanted;
        let sheet = sprites.get(&asset_server, &mut layouts, *faction, *kind, wanted);
        let flip_x = sprite.flip_x;
        *sprite = sheet.sprite(0);
        sprite.flip_x = flip_x;
        *animation = sheet.animation(ANIMATION_FPS);
    }
}

pub fn idle_or_run(moving: bool, pose: Option<&AttackPose>) -> UnitAnim {
    match pose {
        Some(pose) => pose.anim,
        None if moving => UnitAnim::Run,
        None => UnitAnim::Idle,
    }
}

fn sync_facing(mut query: Query<(&Facing, &mut Sprite), Changed<Facing>>) {
    for (facing, mut sprite) in &mut query {
        sprite.flip_x = facing.left;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::sim::Sim;

    #[test]
    fn attack_pose_wins_over_moving_or_standing() {
        let pose = AttackPose::new(UnitKind::Warrior, Vec2::X);
        assert_eq!(idle_or_run(true, Some(&pose)), pose.anim);
        assert_eq!(idle_or_run(true, None), UnitAnim::Run);
        assert_eq!(idle_or_run(false, None), UnitAnim::Idle);
    }

    #[test]
    fn aim_picks_nearest_of_five_directions_mirrored_on_x() {
        assert_eq!(aim_dir(Vec2::new(10.0, 0.0)), AimDir::Right);
        assert_eq!(aim_dir(Vec2::new(-10.0, 1.0)), AimDir::Right);
        assert_eq!(aim_dir(Vec2::new(0.0, 10.0)), AimDir::Up);
        assert_eq!(aim_dir(Vec2::new(0.0, -10.0)), AimDir::Down);
        assert_eq!(aim_dir(Vec2::new(10.0, 9.0)), AimDir::UpRight);
        assert_eq!(aim_dir(Vec2::new(-10.0, -9.0)), AimDir::DownRight);
        assert_eq!(aim_dir(Vec2::new(10.0, 30.0)), AimDir::Up);
    }

    #[test]
    fn only_the_lancer_aims_its_attack_animation() {
        let up = Vec2::new(0.0, 10.0);
        assert_eq!(
            attack_anim(UnitKind::Lancer, up),
            UnitAnim::Attack(AimDir::Up)
        );
        assert_eq!(
            attack_anim(UnitKind::Warrior, up),
            UnitAnim::Attack(AimDir::Right)
        );
    }

    #[test]
    fn step_moves_by_max_distance() {
        let (pos, arrived) = step_towards(Vec2::ZERO, Vec2::new(10.0, 0.0), 3.0);
        assert_eq!(pos, Vec2::new(3.0, 0.0));
        assert!(!arrived);
    }

    #[test]
    fn step_snaps_to_target_when_close() {
        let target = Vec2::new(1.0, 1.0);
        let (pos, arrived) = step_towards(Vec2::ZERO, target, 5.0);
        assert_eq!(pos, target);
        assert!(arrived);
    }

    #[test]
    fn intermediate_waypoints_count_as_passed_when_close() {
        let waypoint = Vec2::new(100.0, 0.0);
        assert!(passed_waypoint(Vec2::new(90.0, 5.0), waypoint, true));
        assert!(!passed_waypoint(Vec2::new(90.0, 5.0), waypoint, false));
        assert!(!passed_waypoint(Vec2::new(60.0, 0.0), waypoint, true));
    }

    #[test]
    fn separation_pushes_overlapping_units_apart() {
        let push = separation_push(Vec2::ZERO, Vec2::new(10.0, 0.0), 30.0);
        assert_eq!(push, Vec2::new(-10.0, 0.0));
        assert_eq!(
            separation_push(Vec2::ZERO, Vec2::new(40.0, 0.0), 30.0),
            Vec2::ZERO
        );
    }

    #[test]
    fn move_target_takes_warrior_to_destination() {
        let mut sim = Sim::new();
        let warrior = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(2, 2));
        let target = tile_center(IVec2::new(8, 5));
        sim.walk_to(warrior, target);
        sim.run_secs(6.0);
        assert!(sim.pos(warrior).distance(target) < 1.0);
        assert!(!sim.has::<MoveTarget>(warrior));
    }

    #[test]
    fn warrior_walks_around_obstacle() {
        let mut sim = Sim::new();
        sim.block_area(IVec2::new(5, 0), IVec2::new(1, 9));
        let warrior = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(2, 3));
        let target = tile_center(IVec2::new(8, 3));
        sim.walk_to(warrior, target);
        for _ in 0..(12 * 64) {
            sim.step();
            let tile = world_to_tile(sim.pos(warrior));
            assert!(sim.grid().is_free(tile), "entrou no obstáculo em {tile}");
        }
        assert!(sim.pos(warrior).distance(target) < 1.0);
    }

    #[test]
    fn units_sent_to_same_point_do_not_overlap() {
        let mut sim = Sim::new();
        let units: Vec<Entity> = (0..4)
            .map(|i| sim.spawn_enemy(UnitKind::Warrior, IVec2::new(2 + i, 2)))
            .collect();
        let target = tile_center(IVec2::new(10, 8));
        for unit in &units {
            sim.walk_to(*unit, target);
        }
        sim.run_secs(10.0);
        let min = sim.world().resource::<Balance>().unit_radius * 2.0;
        for (i, a) in units.iter().enumerate() {
            for b in &units[i + 1..] {
                assert!(sim.pos(*a).distance(sim.pos(*b)) > min * 0.8);
            }
        }
    }
}
