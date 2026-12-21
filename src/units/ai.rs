use bevy::prelude::*;

use crate::board::barracks_doctrines::Taunt;
use crate::board::influence::{UpgradeBoost, boosted};
use crate::buildings::{Building, BuildingKind};
use crate::core::balance::Balance;
use crate::core::grid::{Grid, Regions, footprint_rect};
use crate::game::GameSet;
use crate::rounds::WaveEnemy;
use crate::units::battle_cry::{FormationStep, battle_unleashed};
use crate::units::combat::{Health, Target, are_enemies, in_range};
use crate::units::flight::Fleeing;
use crate::units::formation::holds_the_rear;
use crate::units::role::Role;
use crate::units::runner::{Flank, RunnerHunter};
use crate::units::siege::{Breach, Errand, March, Siege, Structure};
use crate::units::spatial::{Neighbor, SpatialGrid, rebuild_spatial_grid};
use crate::units::{MoveTarget, Team, Unit, UnitKind, stand_still, walk_into_range};
use crate::world::map::{Footprint, TILE, walkable_rect};

pub struct AiPlugin;

impl Plugin for AiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Regions>().add_systems(
            FixedUpdate,
            (refresh_regions, think.run_if(battle_unleashed))
                .chain()
                .in_set(GameSet::Ai)
                .after(rebuild_spatial_grid)
                .after(FormationStep),
        );
    }
}

#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RearguardHunter;

const RUNNER_LOOKAHEAD: f32 = 10.0 * TILE;
const QUEUE_CONTACT: f32 = 4.0;
const RUNNER_CHASE_SHARE: f32 = 0.5;

pub fn is_front_liner(kind: UnitKind) -> bool {
    matches!(kind, UnitKind::Warrior | UnitKind::Lancer)
}

pub struct Hunt {
    pub team: Team,
    pub hunter: bool,
    pub castle: Option<Vec2>,
    pub alarm: f32,
}

impl Hunt {
    pub fn is_prey(&self, role: Role, pos: Vec2) -> bool {
        self.team == Team::Enemy
            || role != Role::Runner
            || self.hunter
            || self
                .castle
                .is_some_and(|castle| in_range(pos, castle, self.alarm))
    }
}

pub fn blocks_the_way(me: Vec2, ally: Vec2, foe: Vec2, range: f32) -> bool {
    (ally - me).dot(foe - me) > 0.0 && ally.distance(foe) <= range
}

pub fn pick_target(
    from: Vec2,
    current: Option<(Entity, Vec2)>,
    nearest: Option<(Entity, Vec2)>,
    margin: f32,
) -> Option<Entity> {
    match (current, nearest) {
        (Some((kept, at)), Some((closer, there)))
            if closer != kept && from.distance(there) + margin < from.distance(at) =>
        {
            Some(closer)
        }
        (Some((kept, _)), _) => Some(kept),
        (None, nearest) => nearest.map(|(entity, _)| entity),
    }
}

fn refresh_regions(grid: Res<Grid>, mut regions: ResMut<Regions>) {
    if grid.is_changed() {
        *regions = Regions::of(&grid);
    }
}

type Brain<'a> = (
    Entity,
    &'a UnitKind,
    &'a Team,
    &'a Transform,
    Option<&'a Role>,
    Option<&'a Target>,
    Option<&'a MoveTarget>,
    Option<&'a UpgradeBoost>,
    Has<RunnerHunter>,
    Has<RearguardHunter>,
    Option<&'a Breach>,
    Option<&'a mut March>,
    Option<&'a WaveEnemy>,
);

type Provoker<'a> = (Entity, &'a Transform, &'a UnitKind, &'a Health, &'a Taunt);

struct Provocation {
    sighting: Sighting,
    radius: f32,
}

type Foe<'a> = (
    &'a Transform,
    &'a Team,
    &'a UnitKind,
    Option<&'a Role>,
    &'a Health,
);

struct Battlefield<'a> {
    spatial: &'a SpatialGrid,
    regions: &'a Regions,
    balance: &'a Balance,
    castle: Option<Vec2>,
}

#[derive(Clone, Copy)]
struct Sighting {
    entity: Entity,
    pos: Vec2,
    kind: UnitKind,
    role: Role,
}

impl Sighting {
    fn pair(self) -> (Entity, Vec2) {
        (self.entity, self.pos)
    }
}

pub fn chase_range(range: f32, prey: Role) -> f32 {
    match prey {
        Role::Runner => range * RUNNER_CHASE_SHARE,
        Role::Common | Role::Besieger => range,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Preference {
    Runners,
    Rearguard,
}

impl Preference {
    fn of(runner_hunter: bool, rearguard_hunter: bool) -> Option<Self> {
        if runner_hunter {
            Some(Self::Runners)
        } else {
            rearguard_hunter.then_some(Self::Rearguard)
        }
    }

    fn favors(self, foe: Sighting) -> bool {
        match self {
            Self::Runners => foe.role == Role::Runner,
            Self::Rearguard => holds_the_rear(foe.kind),
        }
    }
}

struct Fighter {
    entity: Entity,
    pos: Vec2,
    team: Team,
    preference: Option<Preference>,
    target: Option<Entity>,
}

impl Battlefield<'_> {
    fn hunt(&self, me: &Fighter) -> Hunt {
        Hunt {
            team: me.team,
            hunter: me.preference == Some(Preference::Runners),
            castle: self.castle,
            alarm: self.balance.runner_alarm_radius,
        }
    }

    fn sees(&self, me: &Fighter, team: Team, role: Role, pos: Vec2) -> bool {
        are_enemies(me.team, team)
            && self.hunt(me).is_prey(role, pos)
            && self.regions.connected(me.pos, pos)
    }

    fn current(&self, me: &Fighter, foes: &Query<Foe, With<Unit>>) -> Option<Sighting> {
        let entity = me.target?;
        let (transform, team, kind, role, health) = foes.get(entity).ok()?;
        let sighting = Sighting {
            entity,
            pos: transform.translation.truncate(),
            kind: *kind,
            role: role.copied().unwrap_or_default(),
        };
        (!health.is_dead() && self.sees(me, *team, sighting.role, sighting.pos)).then_some(sighting)
    }

    fn nearest(
        &self,
        me: &Fighter,
        preference: Option<Preference>,
        foes: &Query<Foe, With<Unit>>,
    ) -> Option<Sighting> {
        let sighted = |n: &Neighbor| {
            let (_, _, kind, _, _) = foes.get(n.entity).ok()?;
            Some(Sighting {
                entity: n.entity,
                pos: n.pos,
                kind: *kind,
                role: n.role,
            })
        };
        let favored = |n: &Neighbor| {
            preference.is_none_or(|preference| sighted(n).is_some_and(|foe| preference.favors(foe)))
        };
        self.spatial
            .nearest(me.pos, |n| {
                self.sees(me, n.team, n.role, n.pos) && favored(n)
            })
            .and_then(|n| sighted(&n))
    }

    fn choose(&self, me: &Fighter, foes: &Query<Foe, With<Unit>>) -> Option<Sighting> {
        let current = self.current(me, foes);
        let favorite = me.preference.and_then(|preference| {
            let found = self.nearest(me, Some(preference), foes)?;
            Some((current.filter(|foe| preference.favors(*foe)), Some(found)))
        });
        let (current, nearest) =
            favorite.unwrap_or_else(|| (current, self.nearest(me, None, foes)));
        let chosen = pick_target(
            me.pos,
            current.map(Sighting::pair),
            nearest.map(Sighting::pair),
            self.balance.retarget_margin,
        )?;
        [current, nearest]
            .into_iter()
            .flatten()
            .find(|s| s.entity == chosen)
    }

    fn provoker(&self, me: &Fighter, provocations: &[Provocation]) -> Option<Sighting> {
        let heard = || {
            provocations
                .iter()
                .filter(|p| in_range(me.pos, p.sighting.pos, p.radius))
                .map(|p| p.sighting)
                .filter(|foe| self.regions.connected(me.pos, foe.pos))
        };
        let distance = |foe: &Sighting| me.pos.distance_squared(foe.pos);
        let nearest = heard().min_by(|a, b| {
            distance(a)
                .total_cmp(&distance(b))
                .then(a.entity.cmp(&b.entity))
        })?;
        let current = heard().find(|foe| me.target == Some(foe.entity));
        let chosen = pick_target(
            me.pos,
            current.map(Sighting::pair),
            Some(nearest.pair()),
            self.balance.retarget_margin,
        )?;
        heard().find(|foe| foe.entity == chosen)
    }

    fn waits_behind(&self, me: &Fighter, at: Vec2, range: f32) -> bool {
        let gap = me.pos.distance(at);
        if gap <= range || gap > range + self.balance.queue_depth {
            return false;
        }
        let touch = self.balance.unit_radius * 2.0 + QUEUE_CONTACT;
        self.spatial.within(me.pos, touch).iter().any(|n| {
            n.team == me.team && n.entity != me.entity && blocks_the_way(me.pos, n.pos, at, range)
        })
    }

    fn blockers(&self, pos: Vec2) -> Vec<Vec2> {
        self.spatial
            .within(pos, RUNNER_LOOKAHEAD)
            .into_iter()
            .filter(|n| n.team == Team::Player)
            .map(|n| n.pos)
            .collect()
    }
}

fn structures_of(buildings: &Query<(Entity, &Building, &Footprint, &Health)>) -> Vec<Structure> {
    buildings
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
        .collect()
}

struct Engagement {
    foe: Sighting,
    range: f32,
    move_target: Option<Vec2>,
    marching: bool,
    waiting: bool,
}

fn engage(unit: &mut EntityCommands, me: &Fighter, order: Engagement) {
    let foe = order.foe;
    if me.target != Some(foe.entity) {
        unit.insert(Target(foe.entity));
    }
    if order.marching {
        unit.remove::<March>();
    }
    if order.waiting {
        stand_still(unit, order.move_target);
    } else {
        let range = chase_range(order.range, foe.role);
        walk_into_range(unit, me.pos, foe.pos, range, order.move_target);
    }
}

fn stand_down(unit: &mut EntityCommands, me: &Fighter, move_target: Option<Vec2>) {
    if me.target.is_some() {
        unit.remove::<Target>();
    }
    stand_still(unit, move_target);
}

pub fn provokable(team: Team, role: Role, boss: bool) -> bool {
    team == Team::Enemy && role != Role::Runner && !boss
}

fn provocations(provokers: &Query<Provoker>) -> Vec<Provocation> {
    provokers
        .iter()
        .filter(|(_, _, _, health, _)| !health.is_dead())
        .map(|(entity, transform, kind, _, taunt)| Provocation {
            sighting: Sighting {
                entity,
                pos: transform.translation.truncate(),
                kind: *kind,
                role: Role::Common,
            },
            radius: taunt.radius,
        })
        .collect()
}

pub fn think(
    mut commands: Commands,
    time: Res<Time>,
    balance: Res<Balance>,
    grid: Res<Grid>,
    spatial: Res<SpatialGrid>,
    regions: Res<Regions>,
    mut brains: Query<Brain, Without<Fleeing>>,
    foes: Query<Foe, With<Unit>>,
    buildings: Query<(Entity, &Building, &Footprint, &Health)>,
    provokers: Query<Provoker>,
) {
    let provocations = provocations(&provokers);
    let structures = structures_of(&buildings);
    let siege = Siege {
        grid: &grid,
        balance: &balance,
        structures: &structures,
    };
    let field = Battlefield {
        spatial: &spatial,
        regions: &regions,
        balance: &balance,
        castle: siege
            .castle()
            .map(|castle| footprint_rect(&castle.footprint).center()),
    };
    let flank = Flank::new(balance.unit_radius, walkable_rect());
    let dt = time.delta_secs();
    for (
        entity,
        kind,
        team,
        transform,
        role,
        target,
        move_target,
        boost,
        runner_hunter,
        rearguard_hunter,
        breach,
        mut march,
        enemy,
    ) in &mut brains
    {
        if let Some(march) = march.as_mut() {
            march.replan_in -= dt;
        }
        let stats = boosted(*balance.combat(*kind), boost);
        if *kind == UnitKind::Monk || stats.damage <= 0.0 {
            continue;
        }
        let me = Fighter {
            entity,
            pos: transform.translation.truncate(),
            team: *team,
            preference: Preference::of(runner_hunter, rearguard_hunter),
            target: target.map(|t| t.0),
        };
        let move_target = move_target.map(|m| m.0);
        let role = role.copied().unwrap_or_default();
        let mut unit = commands.entity(entity);
        let besieging = *team == Team::Enemy && role != Role::Common;
        let boss = enemy.is_some_and(|enemy| enemy.spec.is_boss());
        let provoker = provokable(*team, role, boss)
            .then(|| field.provoker(&me, &provocations))
            .flatten();
        let chosen = provoker.or_else(|| (!besieging).then(|| field.choose(&me, &foes)).flatten());
        if let Some(foe) = chosen {
            let order = Engagement {
                foe,
                range: stats.range,
                move_target,
                marching: march.is_some(),
                waiting: field.waits_behind(&me, foe.pos, stats.range),
            };
            engage(&mut unit, &me, order);
            continue;
        }
        if *team == Team::Player {
            stand_down(&mut unit, &me, move_target);
            continue;
        }
        let raw = breach.copied();
        let valid = siege.valid_breach(raw);
        if raw.is_some() && valid.is_none() {
            unit.remove::<Breach>();
        }
        let errand = Errand {
            role,
            pos: me.pos,
            reach: stats.range,
            sight: balance.detection_for(*kind),
            target: me.target,
            move_target,
            march: march.as_deref(),
            breach: valid,
            breaching_toward: raw.map(|b| b.toward),
        };
        if role == Role::Runner {
            siege.run_for_the_castle(&mut unit, errand, &field.blockers(me.pos), flank);
        } else {
            siege.assault(&mut unit, errand);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::sim::Sim;
    use crate::rounds::{RunPhase, StartBattle};

    fn entity(n: u32) -> Entity {
        Entity::from_raw_u32(n).unwrap()
    }

    #[test]
    fn the_target_changes_only_when_another_is_clearly_closer() {
        let from = Vec2::ZERO;
        let current = (entity(1), Vec2::new(200.0, 0.0));
        let slightly_closer = (entity(2), Vec2::new(150.0, 0.0));
        let much_closer = (entity(3), Vec2::new(-40.0, 0.0));
        assert_eq!(
            pick_target(from, Some(current), Some(slightly_closer), 96.0),
            Some(entity(1))
        );
        assert_eq!(
            pick_target(from, Some(current), Some(much_closer), 96.0),
            Some(entity(3))
        );
        assert_eq!(
            pick_target(from, None, Some(slightly_closer), 96.0),
            Some(entity(2))
        );
        assert_eq!(
            pick_target(from, Some(current), None, 96.0),
            Some(entity(1))
        );
        assert_eq!(pick_target(from, None, None, 96.0), None);
    }

    #[test]
    fn only_an_ally_already_in_reach_of_the_foe_makes_us_wait() {
        let me = Vec2::ZERO;
        let foe = Vec2::new(400.0, 0.0);
        let fighting = Vec2::new(40.0, 0.0);
        assert!(!blocks_the_way(me, fighting, foe, 352.0));
        assert!(blocks_the_way(me, fighting, foe, 360.0));
        assert!(!blocks_the_way(me, Vec2::new(-40.0, 0.0), foe, 500.0));
    }

    #[test]
    fn runners_are_chased_up_close_so_they_cannot_slip_away() {
        assert_eq!(chase_range(100.0, Role::Common), 100.0);
        assert_eq!(chase_range(100.0, Role::Besieger), 100.0);
        assert!(chase_range(100.0, Role::Runner) < 100.0);
    }

    #[test]
    fn troops_leave_runners_to_the_towers_until_they_reach_the_castle() {
        let hunt = |team, hunter| Hunt {
            team,
            hunter,
            castle: Some(Vec2::ZERO),
            alarm: 8.0 * TILE,
        };
        let afield = Vec2::new(20.0 * TILE, 0.0);
        let at_the_gates = Vec2::new(3.0 * TILE, 0.0);
        let troop = hunt(Team::Player, false);
        assert!(!troop.is_prey(Role::Runner, afield));
        assert!(troop.is_prey(Role::Runner, at_the_gates));
        assert!(troop.is_prey(Role::Common, afield));
        assert!(troop.is_prey(Role::Besieger, afield));
        assert!(hunt(Team::Player, true).is_prey(Role::Runner, afield));
        assert!(hunt(Team::Enemy, false).is_prey(Role::Common, afield));
    }

    fn full_health(sim: &Sim, unit: Entity) -> bool {
        !sim.get::<Health>(unit).is_wounded()
    }

    #[test]
    fn troop_marches_to_the_nearest_enemy_anywhere_and_kills_it() {
        let mut sim = Sim::with_balance(|b| b.detection_radius = TILE);
        let warrior = sim.spawn_player(UnitKind::Warrior, IVec2::new(5, 17));
        let enemy = sim.spawn_enemy(UnitKind::Monk, IVec2::new(32, 2));
        let killed = sim.run_until(40.0, |sim| !sim.is_alive(enemy));
        assert!(killed);
        assert!(sim.is_alive(warrior));
        assert!(full_health(&sim, warrior));
    }

    #[test]
    fn troops_without_enemies_stay_where_they_are() {
        let mut sim = Sim::new();
        let warrior = sim.spawn_player(UnitKind::Warrior, IVec2::new(8, 4));
        let start = sim.pos(warrior);
        sim.run_secs(5.0);
        assert!(sim.pos(warrior).distance(start) < 1.0);
    }

    #[test]
    fn an_enemy_ignores_a_troop_it_cannot_reach() {
        let mut sim = Sim::new();
        let pen = IVec2::new(1, 18);
        sim.hold_the_line();
        let warrior = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(10, 10));
        let start = sim.pos(warrior);
        sim.run_secs(3.0);
        assert!(sim.pos(warrior).distance(start) < 1.0);
        assert!(sim.grid().find_path(IVec2::new(10, 10), pen).is_none());
    }

    #[test]
    fn archers_stop_at_their_range_and_shoot() {
        let mut sim = Sim::new();
        let archer = sim.spawn_player(UnitKind::Archer, IVec2::new(4, 10));
        let enemy = sim.spawn_enemy(UnitKind::Monk, IVec2::new(30, 10));
        sim.edit::<Health>(enemy, |h| *h = Health::full(1e6));
        let hit = sim.run_until(20.0, |sim| !full_health(sim, enemy));
        assert!(hit);
        let range = sim.resource::<Balance>().archer_combat.range;
        let gap = sim.pos(enemy).distance(sim.pos(archer));
        assert!(gap <= range + 1.0, "{gap}");
        assert!(gap > range - 0.5 * TILE, "{gap}");
    }

    #[test]
    fn a_reached_archer_holds_its_ground_and_keeps_shooting() {
        let mut sim = Sim::with_balance(|b| b.archer_combat.max_health = 1e6);
        let archer = sim.spawn_player(UnitKind::Archer, IVec2::new(10, 10));
        let brute = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(15, 10));
        sim.edit::<Health>(brute, |h| *h = Health::full(1e6));
        let start = sim.pos(archer);
        let mut drift: f32 = 0.0;
        let reached = sim.run_until(15.0, |sim| {
            drift = drift.max(sim.pos(archer).distance(start));
            sim.get::<Health>(archer).is_wounded()
        });
        assert!(reached);
        let shots = sim.get::<Health>(brute).current;
        sim.run_until(5.0, |sim| {
            drift = drift.max(sim.pos(archer).distance(start));
            false
        });
        assert!(drift < 0.5 * TILE, "the archer moved {drift}");
        assert!(sim.get::<Health>(brute).current < shots);
    }

    fn tile_x(sim: &Sim, unit: Entity) -> f32 {
        sim.pos(unit).x / TILE
    }

    #[test]
    fn lancers_reach_and_kill_the_archers_behind_a_front_without_going_back_and_forth() {
        let mut sim = Sim::with_balance(|b| b.lancer_combat.max_health = 400.0);
        let lancers: Vec<Entity> = (7..=11)
            .map(|y| sim.spawn_player(UnitKind::Lancer, IVec2::new(14, y)))
            .collect();
        for y in [8, 10, 12] {
            sim.spawn_enemy(UnitKind::Warrior, IVec2::new(26, y));
        }
        let archers: Vec<Entity> = [9, 11]
            .into_iter()
            .map(|y| sim.spawn_enemy(UnitKind::Archer, IVec2::new(31, y)))
            .collect();
        let mut furthest: Vec<f32> = lancers.iter().map(|l| tile_x(&sim, *l)).collect();
        let mut worst_retreat: f32 = 0.0;
        let killed = sim.run_until(40.0, |sim| {
            for (i, lancer) in lancers.iter().enumerate() {
                if !sim.is_alive(*lancer) {
                    continue;
                }
                let x = tile_x(sim, *lancer);
                furthest[i] = furthest[i].max(x);
                worst_retreat = worst_retreat.max(furthest[i] - x);
            }
            archers.iter().all(|a| !sim.is_alive(*a))
        });
        assert!(killed, "the enemy archers survived");
        assert!(
            worst_retreat < 1.0,
            "a lancer went back {worst_retreat} tiles"
        );
    }

    #[test]
    fn a_common_battle_ends_with_one_side_standing() {
        let mut sim = Sim::new_run();
        sim.step();
        sim.world_mut().write_message(StartBattle);
        sim.step();
        sim.step();
        let phase = |sim: &Sim| *sim.world().resource::<State<RunPhase>>().get();
        assert_eq!(phase(&sim), RunPhase::Battle);
        let over = sim.run_until(120.0, |sim| phase(sim) != RunPhase::Battle);
        assert!(over, "the battle never ended");
    }
}
