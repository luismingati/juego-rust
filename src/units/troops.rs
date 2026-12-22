use bevy::prelude::*;

use crate::board::barracks_doctrines::Gasping;
use crate::board::influence::{UpgradeBoost, boosted};
use crate::board::levels::{TroopRank, rank_healing};
use crate::cards::decrees::{Decrees, eagle_eye_factor};
use crate::core::balance::Balance;
use crate::core::grid::Regions;
use crate::game::GameSet;
use crate::rounds::run_effects::{RunEffect, RunEffects};
use crate::units::ai::{is_front_liner, think};
use crate::units::appearance::{Appearance, AttackPose};
use crate::units::battle_cry::battle_unleashed;
use crate::units::combat::{
    AttackCooldown, AttackStyle, CombatStep, EffectLifetime, Health, Strike, Swing, Target,
    are_enemies, attack_style, in_range, strike_point,
};
use crate::units::control::Stunned;
use crate::units::flight::Fleeing;
use crate::units::fx_budget::{HEAL_PRIORITY, ImpactFx, admit_impacts};
use crate::units::shield::{Shield, mended, takes_healing};
use crate::units::side::Side;
use crate::units::spatial::{Neighbor, SpatialGrid};
use crate::units::{
    Facing, Faction, MoveTarget, Team, Unit, UnitKind, needs_repath, stand_still, step_towards,
    walk_into_range,
};
use crate::world::map::Footprint;
use crate::world::sprites::Sheet;

pub struct TroopsPlugin;

impl Plugin for TroopsPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Healed>()
            .init_resource::<TroopHealing>()
            .add_systems(
                FixedUpdate,
                silence_monks
                    .in_set(GameSet::Economy)
                    .run_if(resource_changed::<RunEffects>),
            )
            .add_systems(
                FixedUpdate,
                guide_monks
                    .run_if(battle_unleashed)
                    .in_set(GameSet::Ai)
                    .after(think),
            )
            .add_systems(
                FixedUpdate,
                (
                    deliver_sweeps,
                    release_arrows,
                    fly_projectiles,
                    fire_arrows,
                    heal_allies,
                )
                    .chain()
                    .in_set(CombatStep::Deliver),
            );
    }
}

pub struct TroopsViewPlugin;

impl Plugin for TroopsViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, show_heals);
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Projectile {
    pub shooter: Entity,
    pub target: Entity,
    pub damage: f32,
    pub speed: f32,
    pub faction: Faction,
    pub heading: Vec2,
}

pub const ARCHER_DRAW_SECS: f32 = 0.3;

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Nocked {
    pub remaining: f32,
}

impl Default for Nocked {
    fn default() -> Self {
        Self {
            remaining: ARCHER_DRAW_SECS,
        }
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Splash {
    pub radius: f32,
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct HealTarget(pub Entity);

#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct Healed {
    pub healer: Entity,
    pub target: Entity,
    pub from: Vec2,
    pub to: Vec2,
}

pub fn in_sweep(origin: Vec2, toward: Vec2, reach: f32, half_width: f32, point: Vec2) -> bool {
    let Some(axis) = (toward - origin).try_normalize() else {
        return point.distance(origin) <= half_width;
    };
    let offset = point - origin;
    let along = offset.dot(axis);
    let across = offset.perp_dot(axis).abs();
    (0.0..=reach).contains(&along) && across <= half_width
}

pub fn sweep_victims(
    origin: Vec2,
    toward: Vec2,
    reach: f32,
    half_width: f32,
    candidates: impl IntoIterator<Item = (Entity, Vec2)>,
) -> Vec<Entity> {
    candidates
        .into_iter()
        .filter(|(_, pos)| in_sweep(origin, toward, reach, half_width, *pos))
        .map(|(entity, _)| entity)
        .collect()
}

const ESCORT_SLACK: f32 = 24.0;

pub fn escort_spot(front_liner: Vec2, team: Team, range: f32) -> Vec2 {
    let ahead = Side::of(team).view_x(1.0);
    Vec2::new(front_liner.x - ahead * range, front_liner.y)
}

pub fn splash_victims(
    center: Vec2,
    radius: f32,
    candidates: impl IntoIterator<Item = (Entity, Vec2)>,
) -> Vec<Entity> {
    candidates
        .into_iter()
        .filter(|(_, pos)| in_range(center, *pos, radius))
        .map(|(entity, _)| entity)
        .collect()
}

pub fn heal_factor(boost: Option<&UpgradeBoost>) -> f32 {
    boost.map_or(1.0, |boost| 1.0 + boost.heal)
}

#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct TroopHealing {
    pub factor: f32,
    pub shield_cap: f32,
    pub exhausted: bool,
    pub fasting: bool,
    pub monks_halted: bool,
}

impl Default for TroopHealing {
    fn default() -> Self {
        Self {
            factor: 1.0,
            shield_cap: 0.0,
            exhausted: false,
            fasting: false,
            monks_halted: false,
        }
    }
}

impl TroopHealing {
    pub fn is_halted(&self) -> bool {
        self.exhausted || self.fasting
    }

    pub fn received(&self, amount: f32) -> f32 {
        amount * self.factor
    }

    pub fn from_monks(self) -> Self {
        Self {
            fasting: self.fasting || self.monks_halted,
            ..self
        }
    }

    pub fn of(self, team: Team) -> Self {
        match team {
            Team::Player => self,
            Team::Enemy => Self {
                exhausted: self.exhausted,
                fasting: self.fasting,
                ..Self::default()
            },
        }
    }

    pub fn reaches(&self, health: Health, shield: Shield) -> bool {
        !self.is_halted() && takes_healing(health, shield, self.shield_cap)
    }

    pub fn mend(&self, health: &mut Mut<Health>, shield: &mut Mut<Shield>, amount: f32) {
        if self.is_halted() {
            return;
        }
        let (mended, shielded) = mended(**health, **shield, self.received(amount), self.shield_cap);
        health.set_if_neq(mended);
        shield.set_if_neq(shielded);
    }
}

fn silence_monks(effects: Res<RunEffects>, mut healing: ResMut<TroopHealing>) {
    healing.monks_halted = effects.has(RunEffect::SilentMonks);
}

fn deliver_sweeps(
    balance: Res<Balance>,
    spatial: Res<SpatialGrid>,
    mut swings: MessageReader<Swing>,
    teams: Query<&Team>,
    units: Query<(Entity, &Team, &Transform), (With<Health>, With<Unit>)>,
    buildings: Query<(Entity, &Team, &Transform), (With<Health>, Without<Unit>)>,
    mut strikes: MessageWriter<Strike>,
) {
    let mut hits = Vec::new();
    for swing in swings.read() {
        if attack_style(swing.kind) != AttackStyle::Sweep {
            continue;
        }
        let Ok(team) = teams.get(swing.attacker) else {
            continue;
        };
        let reach = balance.combat(swing.kind).range;
        let nearby_units = spatial
            .candidates(swing.from, reach + balance.lancer_sweep_half_width)
            .into_iter()
            .filter_map(|near| units.get(near.entity).ok());
        let enemies = nearby_units
            .chain(buildings.iter())
            .filter(|(_, other, _)| are_enemies(*team, **other))
            .map(|(entity, _, transform)| (entity, transform.translation.truncate()));
        let mut victims = sweep_victims(
            swing.from,
            swing.to,
            reach,
            balance.lancer_sweep_half_width,
            enemies,
        );
        if !victims.contains(&swing.target) {
            victims.push(swing.target);
        }
        hits.extend(victims.into_iter().map(|victim| Strike {
            attacker: swing.attacker,
            target: victim,
            damage: swing.damage,
        }));
    }
    strikes.write_batch(hits);
}

fn fire_arrows(
    mut commands: Commands,
    balance: Res<Balance>,
    mut swings: MessageReader<Swing>,
    factions: Query<&Faction>,
) {
    for swing in swings.read() {
        if attack_style(swing.kind) != AttackStyle::Projectile {
            continue;
        }
        let faction = factions
            .get(swing.attacker)
            .copied()
            .unwrap_or(Faction::Blue);
        commands.spawn((
            Name::new("Arrow"),
            Projectile {
                shooter: swing.attacker,
                target: swing.target,
                damage: swing.damage,
                speed: balance.arrow_speed,
                faction,
                heading: (swing.to - swing.from).normalize_or(Vec2::X),
            },
            Nocked::default(),
            Transform::from_translation(swing.from.extend(0.0)),
        ));
    }
}

type Marksman<'a> = (
    &'a UnitKind,
    &'a Team,
    &'a Transform,
    &'a Health,
    Option<&'a Target>,
    Option<&'a UpgradeBoost>,
);

type Mark<'a> = (&'a Team, &'a Transform, &'a Health, Option<&'a Footprint>);

fn release_arrows(
    mut commands: Commands,
    time: Res<Time>,
    balance: Res<Balance>,
    decrees: Res<Decrees>,
    mut arrows: Query<(Entity, &mut Nocked, &mut Projectile, &mut Transform)>,
    shooters: Query<Marksman, Without<Projectile>>,
    marks: Query<Mark, Without<Projectile>>,
) {
    for (entity, mut nocked, mut arrow, mut transform) in &mut arrows {
        let shooter = shooters
            .get(arrow.shooter)
            .ok()
            .filter(|(_, _, _, health, ..)| !health.is_dead());
        let Some((kind, team, at, _, target, boost)) = shooter else {
            commands.entity(entity).despawn();
            continue;
        };
        nocked.remaining -= time.delta_secs();
        if nocked.remaining > 0.0 {
            continue;
        }
        let from = at.translation.truncate();
        let range = boosted(*balance.combat(*kind), boost).range;
        let alive = |mark: Entity| marks.get(mark).is_ok_and(|(_, _, h, _)| !h.is_dead());
        let reachable = |mark: Entity| {
            marks.get(mark).is_ok_and(|(other, t, _, footprint)| {
                let to = strike_point(from, t.translation.truncate(), footprint);
                are_enemies(*team, *other) && in_range(from, to, range)
            })
        };
        if !alive(arrow.target)
            && let Some(next) = target
                .map(|target| target.0)
                .filter(|next| alive(*next) && reachable(*next))
        {
            arrow.target = next;
        }
        if let Ok((_, mark, _, footprint)) = marks.get(arrow.target) {
            let mark = mark.translation.truncate();
            arrow.heading = (mark - from).normalize_or(arrow.heading);
            if (*team, *kind) == (Team::Player, UnitKind::Archer) {
                let distance = from.distance(strike_point(from, mark, footprint));
                arrow.damage *= eagle_eye_factor(distance, range, &decrees, &balance.decrees);
            }
        }
        transform.translation = from.extend(transform.translation.z);
        commands.entity(entity).remove::<Nocked>();
    }
}

type Flying<'a> = (
    Entity,
    &'a mut Projectile,
    &'a mut Transform,
    Option<&'a Splash>,
);

fn fly_projectiles(
    mut commands: Commands,
    time: Res<Time>,
    mut projectiles: Query<Flying, Without<Nocked>>,
    targets: Query<(&Transform, &Health), Without<Projectile>>,
    teams: Query<&Team>,
    spatial: Res<SpatialGrid>,
    bystanders: Query<(Entity, &Team, &Transform, &Health), (With<Unit>, Without<Projectile>)>,
    mut strikes: MessageWriter<Strike>,
) {
    for (entity, mut projectile, mut transform, splash) in &mut projectiles {
        let target = targets
            .get(projectile.target)
            .ok()
            .filter(|(_, health)| !health.is_dead());
        let Some((target_transform, _)) = target else {
            commands.entity(entity).despawn();
            continue;
        };
        let pos = transform.translation.truncate();
        let goal = target_transform.translation.truncate();
        let (next, arrived) = step_towards(pos, goal, projectile.speed * time.delta_secs());
        if let Some(heading) = (next - pos).try_normalize() {
            projectile.heading = heading;
        }
        transform.translation.x = next.x;
        transform.translation.y = next.y;
        if arrived {
            strikes.write(Strike {
                attacker: projectile.shooter,
                target: projectile.target,
                damage: projectile.damage,
            });
            if let (Some(splash), Ok(team)) = (splash, teams.get(projectile.shooter)) {
                let around = spatial
                    .candidates(goal, splash.radius)
                    .into_iter()
                    .filter_map(|near| bystanders.get(near.entity).ok())
                    .filter(|(other, other_team, _, health)| {
                        *other != projectile.target
                            && are_enemies(*team, **other_team)
                            && !health.is_dead()
                    })
                    .map(|(other, _, t, _)| (other, t.translation.truncate()));
                let splashed: Vec<Strike> = splash_victims(goal, splash.radius, around)
                    .into_iter()
                    .map(|victim| Strike {
                        attacker: projectile.shooter,
                        target: victim,
                        damage: projectile.damage,
                    })
                    .collect();
                strikes.write_batch(splashed);
            }
            commands.entity(entity).despawn();
        }
    }
}

type MonkBrain<'a> = (
    Entity,
    &'a UnitKind,
    &'a Team,
    &'a Transform,
    Option<&'a HealTarget>,
    Option<&'a MoveTarget>,
);

fn guide_monks(
    mut commands: Commands,
    balance: Res<Balance>,
    spatial: Res<SpatialGrid>,
    regions: Res<Regions>,
    monks: Query<MonkBrain, Without<Fleeing>>,
    units: Query<(&UnitKind, &Health, &Shield), With<Unit>>,
    gasping: Query<(), With<Gasping>>,
    healing: Res<TroopHealing>,
) {
    let range = balance.combat(UnitKind::Monk).range;
    for (entity, kind, team, transform, heal_target, move_target) in &monks {
        if *kind != UnitKind::Monk {
            continue;
        }
        let pos = transform.translation.truncate();
        let move_target = move_target.map(|m| m.0);
        let ally =
            |n: &Neighbor| n.team == *team && n.entity != entity && regions.connected(pos, n.pos);
        let treatable = |n: &Neighbor| ally(n) && !gasping.contains(n.entity);
        let healing = healing.of(*team).from_monks();
        let wounded = spatial.nearest(pos, |n| {
            treatable(n)
                && units
                    .get(n.entity)
                    .is_ok_and(|(_, health, _)| health.is_wounded() && !health.is_dead())
        });
        let patient = wounded.or_else(|| {
            spatial.nearest(pos, |n| {
                treatable(n)
                    && units
                        .get(n.entity)
                        .is_ok_and(|(_, health, shield)| healing.reaches(*health, *shield))
            })
        });
        let mut monk = commands.entity(entity);
        if let Some(patient) = patient {
            if heal_target.is_none_or(|h| h.0 != patient.entity) {
                monk.insert(HealTarget(patient.entity));
            }
            walk_into_range(&mut monk, pos, patient.pos, range, move_target);
            continue;
        }
        if heal_target.is_some() {
            monk.remove::<HealTarget>();
        }
        let front = spatial.nearest(pos, |n| {
            ally(n)
                && units
                    .get(n.entity)
                    .is_ok_and(|(kind, ..)| is_front_liner(*kind))
        });
        let Some(front) = front else {
            if heal_target.is_some() {
                stand_still(&mut monk, move_target);
            }
            continue;
        };
        let spot = escort_spot(front.pos, *team, range);
        if in_range(pos, spot, ESCORT_SLACK) {
            stand_still(&mut monk, move_target);
        } else if needs_repath(move_target, spot) {
            monk.insert(MoveTarget(spot));
        }
    }
}

fn heal_allies(
    balance: Res<Balance>,
    mut monks: Query<
        (
            Entity,
            &Team,
            &Transform,
            &HealTarget,
            &mut AttackCooldown,
            &mut Facing,
            Option<&UpgradeBoost>,
            Option<&TroopRank>,
        ),
        Without<Stunned>,
    >,
    mut patients: Query<
        (&Team, &Transform, &mut Health, &mut Shield),
        (With<Unit>, Without<Gasping>),
    >,
    healing: Res<TroopHealing>,
    mut heals: MessageWriter<Healed>,
) {
    for (entity, team, transform, target, mut cooldown, mut facing, boost, rank) in &mut monks {
        let stats = boosted(*balance.combat(UnitKind::Monk), boost);
        if cooldown.0 > 0.0 || target.0 == entity {
            continue;
        }
        let Ok((patient_team, patient_transform, mut health, mut shield)) =
            patients.get_mut(target.0)
        else {
            continue;
        };
        let healing = healing.of(*team).from_monks();
        let from = transform.translation.truncate();
        let to = patient_transform.translation.truncate();
        if patient_team != team
            || !healing.reaches(*health, *shield)
            || !in_range(from, to, stats.range)
        {
            continue;
        }
        healing.mend(
            &mut health,
            &mut shield,
            balance.monk_heal * heal_factor(boost) * rank_healing(rank),
        );
        cooldown.0 = stats.attack_interval;
        if (to.x - from.x).abs() > f32::EPSILON {
            facing.left = to.x < from.x;
        }
        heals.write(Healed {
            healer: entity,
            target: target.0,
            from,
            to,
        });
    }
}

const HEAL_EFFECT_FILE: &str = "Monk/Heal_Effect.png";
const HEAL_EFFECT_FRAME: u32 = 192;
const HEAL_EFFECT_FRAMES: usize = 11;
const HEAL_EFFECT_FPS: f32 = 14.0;
const HEAL_EFFECT_OFFSET: Vec3 = Vec3::new(0.0, 36.0, 0.02);

pub fn faction_file(faction: Faction, file: &str) -> String {
    format!("tiny_swords/Units/{} Units/{file}", faction.folder())
}

fn show_heals(
    mut commands: Commands,
    mut heals: MessageReader<Healed>,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    healers: Query<(&Faction, &Appearance)>,
    effects: Query<(Entity, &ImpactFx)>,
) {
    let mut glowing = Vec::new();
    for heal in heals.read() {
        if let Ok((faction, appearance)) = healers.get(heal.healer) {
            commands
                .entity(heal.healer)
                .try_insert(AttackPose::new(appearance.look.sheets, heal.to - heal.from));
            glowing.push((heal.target, *faction));
        }
    }
    if glowing.is_empty() {
        return;
    }
    let priorities = vec![HEAL_PRIORITY; glowing.len()];
    let live = effects.iter().map(|(entity, fx)| (entity, fx.0));
    for index in admit_impacts(&mut commands, live, &priorities) {
        let (target, faction) = glowing[index];
        let Ok(mut target) = commands.get_entity(target) else {
            continue;
        };
        let sheet = Sheet::load(
            &asset_server,
            &mut layouts,
            &faction_file(faction, HEAL_EFFECT_FILE),
            UVec2::splat(HEAL_EFFECT_FRAME),
            HEAL_EFFECT_FRAMES,
        );
        let lifetime = HEAL_EFFECT_FRAMES as f32 / HEAL_EFFECT_FPS;
        target.with_child((
            Name::new("HealEffect"),
            sheet.sprite(0),
            sheet.animation(HEAL_EFFECT_FPS),
            Transform::from_translation(HEAL_EFFECT_OFFSET),
            EffectLifetime(Timer::from_seconds(lifetime, TimerMode::Once)),
            ImpactFx(HEAL_PRIORITY),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::grid::tile_center;
    use crate::core::sim::Sim;
    use crate::world::map::TILE;

    fn entity(n: u32) -> Entity {
        Entity::from_raw_u32(n).unwrap()
    }

    #[test]
    fn sweep_covers_a_strip_ahead_up_to_reach() {
        let origin = Vec2::ZERO;
        let toward = Vec2::new(10.0, 0.0);
        assert!(in_sweep(origin, toward, 100.0, 20.0, Vec2::new(50.0, 0.0)));
        assert!(in_sweep(origin, toward, 100.0, 20.0, Vec2::new(95.0, 15.0)));
        assert!(!in_sweep(
            origin,
            toward,
            100.0,
            20.0,
            Vec2::new(50.0, 30.0)
        ));
        assert!(!in_sweep(
            origin,
            toward,
            100.0,
            20.0,
            Vec2::new(130.0, 0.0)
        ));
        assert!(!in_sweep(
            origin,
            toward,
            100.0,
            20.0,
            Vec2::new(-30.0, 0.0)
        ));
    }

    #[test]
    fn sweep_follows_diagonal_direction() {
        let toward = Vec2::new(1.0, 1.0);
        assert!(in_sweep(
            Vec2::ZERO,
            toward,
            100.0,
            10.0,
            Vec2::new(60.0, 60.0)
        ));
        assert!(!in_sweep(
            Vec2::ZERO,
            toward,
            100.0,
            10.0,
            Vec2::new(60.0, 0.0)
        ));
    }

    #[test]
    fn sweep_victims_lists_everyone_in_the_strip() {
        let candidates = [
            (entity(1), Vec2::new(40.0, 0.0)),
            (entity(2), Vec2::new(90.0, -5.0)),
            (entity(3), Vec2::new(40.0, 60.0)),
        ];
        assert_eq!(
            sweep_victims(Vec2::ZERO, Vec2::X, 100.0, 20.0, candidates),
            vec![entity(1), entity(2)]
        );
    }

    #[test]
    fn monks_escort_the_front_from_their_own_side() {
        let front = Vec2::new(500.0, 40.0);
        assert_eq!(
            escort_spot(front, Team::Player, 100.0),
            Vec2::new(400.0, 40.0)
        );
        assert_eq!(
            escort_spot(front, Team::Enemy, 100.0),
            Vec2::new(600.0, 40.0)
        );
    }

    fn wound(sim: &mut Sim, unit: Entity, current: f32) {
        sim.edit::<Health>(unit, |h| h.current = current);
    }

    fn current(sim: &Sim, unit: Entity) -> f32 {
        sim.get::<Health>(unit).current
    }

    fn full(sim: &Sim, unit: Entity) -> bool {
        !sim.get::<Health>(unit).is_wounded()
    }

    #[test]
    fn lancer_sweep_hits_every_enemy_in_line_within_reach() {
        let mut sim = Sim::with_balance(|b| {
            b.lancer_combat.range = 2.0 * TILE;
            b.lancer_combat.attack_interval = 10.0;
            b.warrior_combat.damage = 0.0;
        });
        let lancer = sim.spawn_player(UnitKind::Lancer, IVec2::new(5, 10));
        let origin = sim.pos(lancer);
        let spawn_at = |sim: &mut Sim, offset: Vec2| {
            let enemy = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(0, 0));
            sim.world_mut()
                .entity_mut(enemy)
                .insert(Transform::from_translation((origin + offset).extend(0.0)));
            enemy
        };
        let first = spawn_at(&mut sim, Vec2::new(50.0, 0.0));
        let second = spawn_at(&mut sim, Vec2::new(105.0, 4.0));
        let aside = spawn_at(&mut sim, Vec2::new(50.0, 70.0));
        let beyond = spawn_at(&mut sim, Vec2::new(200.0, 0.0));
        let struck = sim.run_until(2.0, |sim| !full(sim, first));
        assert!(struck);
        sim.step();
        assert!(!full(&sim, second));
        assert!(full(&sim, aside));
        assert!(full(&sim, beyond));
        assert_eq!(current(&sim, first), current(&sim, second));
    }

    #[test]
    fn archer_detects_and_shoots_from_its_long_range() {
        let mut sim = Sim::with_balance(|b| {
            b.detection_radius = 3.0 * TILE;
            b.archer_combat.range = 6.0 * TILE;
        });
        let archer = sim.spawn_player(UnitKind::Archer, IVec2::new(4, 10));
        let enemy = sim.spawn_enemy(UnitKind::Monk, IVec2::new(9, 10));
        let hit = sim.run_until(4.0, |sim| !full(sim, enemy));
        assert!(hit);
        assert!(sim.pos(archer).distance(tile_center(IVec2::new(4, 10))) < 1.0);
    }

    fn arrow_in_flight(sim: &mut Sim) -> bool {
        sim.world_mut()
            .query_filtered::<(), (With<Projectile>, Without<Nocked>)>()
            .iter(sim.world_mut())
            .next()
            .is_some()
    }

    fn drawing_archer() -> (Sim, Entity, Entity) {
        let mut sim = Sim::with_balance(|b| {
            b.archer_combat.attack_interval = 100.0;
            b.archer.speed = 0.0;
        });
        let archer = sim.spawn_player(UnitKind::Archer, IVec2::new(4, 10));
        let enemy = sim.spawn_enemy(UnitKind::Monk, IVec2::new(8, 10));
        assert!(sim.run_until(2.0, |sim| sim.count::<Projectile>() > 0));
        (sim, archer, enemy)
    }

    #[test]
    fn the_arrow_only_leaves_the_bow_after_the_draw() {
        let (mut sim, _, enemy) = drawing_archer();
        sim.run_secs(ARCHER_DRAW_SECS * 0.8);
        assert!(!arrow_in_flight(&mut sim));
        assert!(full(&sim, enemy));
        assert!(sim.run_until(ARCHER_DRAW_SECS * 0.4, arrow_in_flight));
        assert!(sim.run_until(2.0, |sim| !full(sim, enemy)));
    }

    #[test]
    fn an_archer_killed_while_drawing_never_shoots() {
        let (mut sim, archer, enemy) = drawing_archer();
        wound(&mut sim, archer, 0.0);
        sim.run_secs(0.1);
        assert_eq!(sim.count::<Projectile>(), 0);
        sim.run_secs(2.0);
        assert!(full(&sim, enemy));
    }

    #[test]
    fn an_archer_aims_at_its_next_target_when_the_first_dies_during_the_draw() {
        let (mut sim, _, first) = drawing_archer();
        let next = sim.spawn_enemy(UnitKind::Monk, IVec2::new(8, 11));
        wound(&mut sim, first, 0.0);
        assert!(sim.run_until(3.0, |sim| !full(sim, next)));
    }

    #[test]
    fn arrow_hits_moving_target_and_vanishes_if_target_dies() {
        let mut sim = Sim::with_balance(|b| b.archer_combat.attack_interval = 100.0);
        sim.spawn_player(UnitKind::Archer, IVec2::new(4, 10));
        let runner = sim.spawn_enemy(UnitKind::Monk, IVec2::new(9, 10));
        let fired = sim.run_until(2.0, |sim| sim.count::<Projectile>() > 0);
        assert!(fired);
        sim.walk_to(runner, tile_center(IVec2::new(9, 2)));
        let hit = sim.run_until(3.0, |sim| !full(sim, runner));
        assert!(hit);
        assert_eq!(sim.count::<Projectile>(), 0);
        assert!(sim.pos(runner).distance(tile_center(IVec2::new(9, 10))) > 20.0);

        let mut sim = Sim::with_balance(|b| b.archer_combat.attack_interval = 100.0);
        sim.spawn_player(UnitKind::Archer, IVec2::new(4, 10));
        let doomed = sim.spawn_enemy(UnitKind::Monk, IVec2::new(9, 10));
        let fired = sim.run_until(2.0, arrow_in_flight);
        assert!(fired);
        wound(&mut sim, doomed, 0.0);
        sim.run_secs(0.1);
        assert!(!sim.is_alive(doomed));
        assert_eq!(sim.count::<Projectile>(), 0);
    }

    #[test]
    fn monk_heals_nearest_wounded_ally_and_not_buildings() {
        let mut sim = Sim::with_balance(|b| b.monk_heal = 5.0);
        let monk = sim.spawn_player(UnitKind::Monk, IVec2::new(6, 10));
        let near = sim.spawn_player(UnitKind::Warrior, IVec2::new(7, 10));
        let far = sim.spawn_player(UnitKind::Warrior, IVec2::new(6, 13));
        let building = sim
            .world_mut()
            .spawn((
                Team::Player,
                Transform::from_translation(tile_center(IVec2::new(5, 10)).extend(0.0)),
                Health {
                    current: 10.0,
                    max: 100.0,
                },
            ))
            .id();
        wound(&mut sim, near, 50.0);
        wound(&mut sim, far, 50.0);
        wound(&mut sim, monk, 30.0);
        sim.run_secs(0.2);
        assert!(current(&sim, near) > 50.0);
        assert_eq!(current(&sim, far), 50.0);
        assert_eq!(current(&sim, monk), 30.0);

        let healed_all = sim.run_until(60.0, |sim| full(sim, near) && full(sim, far));
        assert!(healed_all);
        assert_eq!(sim.get::<Health>(building).current, 10.0);
        assert_eq!(current(&sim, monk), 30.0);
    }

    #[test]
    fn enemy_monk_heals_enemies_only() {
        let mut sim = Sim::with_balance(|b| b.warrior_combat.damage = 0.0);
        let monk = sim.spawn_enemy(UnitKind::Monk, IVec2::new(6, 10));
        let enemy = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(7, 10));
        let ally = sim.spawn_player(UnitKind::Warrior, IVec2::new(3, 10));
        wound(&mut sim, enemy, 40.0);
        wound(&mut sim, ally, 10.0);
        let healed = sim.run_until(1.0, |sim| current(sim, enemy) > 40.0);
        assert!(healed);
        assert_eq!(current(&sim, ally), 10.0);
        assert!(sim.has::<HealTarget>(monk));
    }

    #[test]
    fn monk_heals_a_wounded_ally_then_keeps_behind_the_front() {
        let mut sim = Sim::new();
        let monk = sim.spawn_player(UnitKind::Monk, IVec2::new(4, 10));
        let ally = sim.spawn_player(UnitKind::Warrior, IVec2::new(8, 10));
        wound(&mut sim, ally, 30.0);
        let healed = sim.run_until(30.0, |sim| full(sim, ally));
        assert!(healed);
        sim.run_secs(15.0);
        assert!(!sim.has::<HealTarget>(monk));
        let behind = sim.pos(ally).x - sim.pos(monk).x;
        assert!(behind > 0.0, "monk {behind} behind the warrior");
        assert!(behind < 3.0 * TILE);
    }

    #[test]
    fn monk_never_attacks() {
        let mut sim = Sim::new();
        sim.spawn_player(UnitKind::Monk, IVec2::new(4, 10));
        let enemy = sim.spawn_enemy(UnitKind::Monk, IVec2::new(5, 10));
        sim.run_secs(3.0);
        assert!(full(&sim, enemy));
    }

    #[test]
    fn monk_walks_to_heal_a_wounded_ally_beyond_its_sight() {
        let mut sim = Sim::new();
        sim.spawn_player(UnitKind::Monk, IVec2::new(4, 10));
        let ally = sim.spawn_player(UnitKind::Warrior, IVec2::new(4, 10));
        let sight = sim.resource::<Balance>().detection_for(UnitKind::Monk);
        sim.edit::<Transform>(ally, |t| t.translation.x += sight + 4.0 * TILE);
        sim.world_mut().entity_mut(ally).remove::<MoveTarget>();
        wound(&mut sim, ally, 30.0);
        let healed = sim.run_until(20.0, |sim| current(sim, ally) > 30.0);
        assert!(healed);
    }

    #[test]
    fn a_reached_monk_keeps_healing_and_does_not_flee() {
        let mut sim = Sim::with_balance(|b| b.monk_combat.max_health = 1e6);
        let archer = sim.spawn_player(UnitKind::Archer, IVec2::new(10, 10));
        let monk = sim.spawn_player(UnitKind::Monk, IVec2::new(12, 10));
        let brute = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(17, 10));
        sim.edit::<Health>(brute, |h| *h = Health::full(1e6));
        wound(&mut sim, archer, 20.0);
        let start = sim.pos(monk);
        let mut drift: f32 = 0.0;
        let reached = sim.run_until(15.0, |sim| {
            drift = drift.max(sim.pos(monk).distance(start));
            sim.get::<Health>(monk).is_wounded()
        });
        assert!(reached, "the enemy never reached the monk");
        sim.run_until(3.0, |sim| {
            drift = drift.max(sim.pos(monk).distance(start));
            false
        });
        assert!(current(&sim, archer) > 20.0);
        assert!(drift < 0.5 * TILE, "the monk moved {drift}");
    }
}
