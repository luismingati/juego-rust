use bevy::ecs::query::QueryData;
use bevy::prelude::*;
use bevy::sprite::Anchor;

use crate::board::Lot;
use crate::board::influence::{UpgradeBoost, boosted};
use crate::board::specializations::{DamageBlock, unblocked};
use crate::board::squads::SquadMember;
use crate::cards::powers::{WarCryBuff, damage_factor};
use crate::core::balance::Balance;
use crate::core::grid::footprint_rect;
use crate::game::GameSet;
use crate::units::appearance::{Appearance, AttackPose};
use crate::units::damage_guard::{
    ArrowGuard, Attackers, DamageGuard, DamageSource, guarded_damage,
};
use crate::units::decree_effects::{DecreeDamage, decree_damage};
use crate::units::exhaustion::UnitWithered;
use crate::units::fx_budget::{DEATH_PRIORITY, ImpactFx, admit_impacts};
use crate::units::shield::{Shield, ShieldBroken, shield_blow};
use crate::units::{Facing, Team, Unit, UnitKind};
use crate::world::map::Footprint;
use crate::world::sprites::Sheet;

pub struct CombatPlugin;

impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Swing>()
            .add_message::<Strike>()
            .add_message::<UnitDied>()
            .add_observer(equip_new_unit)
            .configure_sets(
                FixedUpdate,
                (CombatStep::Resolve, CombatStep::Deliver, CombatStep::Apply)
                    .chain()
                    .in_set(GameSet::Combat),
            )
            .add_systems(
                FixedUpdate,
                (tick_cooldowns, resolve_attacks)
                    .chain()
                    .in_set(CombatStep::Resolve),
            )
            .add_systems(FixedUpdate, deliver_melee.in_set(CombatStep::Deliver))
            .add_systems(FixedUpdate, apply_strikes.in_set(CombatStep::Apply))
            .add_systems(FixedUpdate, despawn_dead.in_set(GameSet::Cleanup));
    }
}

pub struct CombatViewPlugin;

impl Plugin for CombatViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                start_attack_pose,
                finish_attack_pose,
                spawn_death_dust,
                expire_effects,
                sync_health_bars,
                drop_health_bars,
            ),
        );
    }
}

#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CombatStep {
    Resolve,
    Deliver,
    Apply,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttackStyle {
    Melee,
    Sweep,
    Projectile,
    Unarmed,
}

pub fn attack_style(kind: UnitKind) -> AttackStyle {
    match kind {
        UnitKind::Warrior => AttackStyle::Melee,
        UnitKind::Lancer => AttackStyle::Sweep,
        UnitKind::Archer => AttackStyle::Projectile,
        UnitKind::Monk => AttackStyle::Unarmed,
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Health {
    pub current: f32,
    pub max: f32,
}

impl Health {
    pub fn full(max: f32) -> Self {
        Self { current: max, max }
    }

    pub fn fraction(&self) -> f32 {
        if self.max <= 0.0 {
            return 0.0;
        }
        (self.current / self.max).clamp(0.0, 1.0)
    }

    pub fn is_wounded(&self) -> bool {
        self.current < self.max
    }

    pub fn is_dead(&self) -> bool {
        self.current <= 0.0
    }
}

#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct AttackCooldown(pub f32);

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Target(pub Entity);

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct LastAttacker(pub Entity);

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct DamageScale(pub f32);

pub fn damage_scale(scale: Option<&DamageScale>) -> f32 {
    scale.map_or(1.0, |scale| scale.0)
}

#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct Swing {
    pub attacker: Entity,
    pub kind: UnitKind,
    pub target: Entity,
    pub from: Vec2,
    pub to: Vec2,
    pub damage: f32,
}

#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct Strike {
    pub attacker: Entity,
    pub target: Entity,
    pub damage: f32,
}

#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct UnitDied {
    pub entity: Entity,
    pub team: Team,
    pub kind: UnitKind,
    pub position: Vec2,
    pub lot: Option<Lot>,
}

pub fn are_enemies(a: Team, b: Team) -> bool {
    a != b
}

pub fn in_range(from: Vec2, to: Vec2, range: f32) -> bool {
    from.distance_squared(to) <= range * range
}

pub fn tick_cooldown(remaining: f32, dt: f32) -> f32 {
    (remaining - dt).max(0.0)
}

pub fn strike_point(from: Vec2, center: Vec2, footprint: Option<&Footprint>) -> Vec2 {
    match footprint {
        Some(footprint) => {
            let rect = footprint_rect(footprint);
            from.clamp(rect.min, rect.max)
        }
        None => center,
    }
}

pub fn can_strike(damage: f32, cooldown: f32, from: Vec2, to: Vec2, range: f32) -> bool {
    damage > 0.0 && cooldown <= 0.0 && in_range(from, to, range)
}

fn equip_new_unit(
    add: On<Add<Unit>>,
    mut commands: Commands,
    balance: Res<Balance>,
    units: Query<&UnitKind>,
) {
    let entity = add.event().entity;
    let Ok(kind) = units.get(entity) else {
        return;
    };
    let stats = balance.combat(*kind);
    commands.entity(entity).insert((
        Health::full(stats.max_health),
        AttackCooldown::default(),
        Shield::default(),
    ));
}

fn tick_cooldowns(time: Res<Time>, mut query: Query<&mut AttackCooldown>) {
    let dt = time.delta_secs();
    for mut cooldown in &mut query {
        if cooldown.0 > 0.0 {
            cooldown.0 = tick_cooldown(cooldown.0, dt);
        }
    }
}

fn resolve_attacks(
    balance: Res<Balance>,
    mut attackers: Query<(
        Entity,
        &UnitKind,
        &Team,
        &Target,
        &Transform,
        &mut AttackCooldown,
        &mut Facing,
        Option<&WarCryBuff>,
        Option<&DamageScale>,
        Option<&UpgradeBoost>,
        Option<&DecreeDamage>,
    )>,
    targets: Query<(&Team, &Transform, Option<&Footprint>), With<Health>>,
    mut swings: MessageWriter<Swing>,
) {
    let mut started = Vec::new();
    for (
        entity,
        kind,
        team,
        target,
        transform,
        mut cooldown,
        mut facing,
        buff,
        scale,
        boost,
        bonus,
    ) in &mut attackers
    {
        let Ok((target_team, target_transform, footprint)) = targets.get(target.0) else {
            continue;
        };
        if !are_enemies(*team, *target_team) {
            continue;
        }
        let stats = boosted(*balance.combat(*kind), boost);
        let from = transform.translation.truncate();
        let to = strike_point(from, target_transform.translation.truncate(), footprint);
        if !can_strike(stats.damage, cooldown.0, from, to, stats.range) {
            continue;
        }
        cooldown.0 = stats.attack_interval;
        if (to.x - from.x).abs() > f32::EPSILON {
            facing.left = to.x < from.x;
        }
        started.push(Swing {
            attacker: entity,
            kind: *kind,
            target: target.0,
            from,
            to,
            damage: stats.damage * damage_factor(buff) * damage_scale(scale) * decree_damage(bonus),
        });
    }
    swings.write_batch(started);
}

fn deliver_melee(mut swings: MessageReader<Swing>, mut strikes: MessageWriter<Strike>) {
    let hits: Vec<Strike> = swings
        .read()
        .filter(|swing| attack_style(swing.kind) == AttackStyle::Melee)
        .map(|swing| Strike {
            attacker: swing.attacker,
            target: swing.target,
            damage: swing.damage,
        })
        .collect();
    strikes.write_batch(hits);
}

#[derive(QueryData)]
#[query_data(mutable)]
pub struct Defenses {
    pub health: &'static mut Health,
    shield: Option<&'static mut Shield>,
    guard: Option<&'static DamageGuard>,
    arrow_guard: Option<&'static ArrowGuard>,
    block: Option<&'static DamageBlock>,
}

impl DefensesItem<'_, '_> {
    pub fn suffer(
        &mut self,
        victim: Entity,
        damage: f32,
        source: DamageSource,
        broken: &mut MessageWriter<ShieldBroken>,
    ) {
        let guarded = guarded_damage(damage, source, self.guard, self.arrow_guard);
        let received = unblocked(guarded, self.block);
        self.health.current -= match &mut self.shield {
            Some(shield) => shield_blow(victim, shield, received, broken),
            None => received,
        };
    }
}

pub fn apply_strikes(
    mut commands: Commands,
    mut strikes: MessageReader<Strike>,
    attackers: Attackers,
    mut victims: Query<Defenses>,
    mut broken: MessageWriter<ShieldBroken>,
) {
    for strike in strikes.read() {
        if let Ok(mut victim) = victims.get_mut(strike.target) {
            let source = attackers.source(strike.attacker);
            victim.suffer(strike.target, strike.damage, source, &mut broken);
            commands
                .entity(strike.target)
                .insert(LastAttacker(strike.attacker));
        }
    }
}

pub fn despawn_dead(
    mut commands: Commands,
    dead: Query<(
        Entity,
        &Health,
        &Team,
        &UnitKind,
        &Transform,
        Option<&SquadMember>,
    )>,
    mut deaths: MessageWriter<UnitDied>,
) {
    for (entity, health, team, kind, transform, member) in &dead {
        if !health.is_dead() {
            continue;
        }
        deaths.write(UnitDied {
            entity,
            team: *team,
            kind: *kind,
            position: transform.translation.truncate(),
            lot: member.map(|member| member.lot),
        });
        commands.entity(entity).despawn();
    }
}

const DUST_PATH: &str = "tiny_swords/Particle FX/Dust_01.png";
const DUST_FRAME: u32 = 64;
const DUST_FRAMES: usize = 8;
const DUST_FPS: f32 = 16.0;
const DUST_SCALE: f32 = 1.6;
const DUST_OFFSET: Vec2 = Vec2::new(0.0, 24.0);

const BAR_SIZE: Vec2 = Vec2::new(44.0, 6.0);
const BAR_BORDER: f32 = 1.5;
const BAR_HEIGHT: f32 = 92.0;
const BAR_Z: f32 = 0.05;
const BAR_BACK_COLOR: Color = Color::srgb(0.12, 0.08, 0.08);
const PLAYER_BAR_COLOR: Color = Color::srgb(0.35, 0.85, 0.35);
const ENEMY_BAR_COLOR: Color = Color::srgb(0.9, 0.25, 0.2);
const SHIELD_BAR_COLOR: Color = Color::srgb(0.86, 0.95, 1.0);

#[derive(Component)]
pub struct EffectLifetime(pub Timer);

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct HealthBarPlacement {
    pub height: f32,
    pub scale: f32,
}

impl Default for HealthBarPlacement {
    fn default() -> Self {
        Self {
            height: BAR_HEIGHT,
            scale: 1.0,
        }
    }
}

#[derive(Component)]
struct HealthBar {
    root: Entity,
    fill: Entity,
    shield: Entity,
}

fn start_attack_pose(
    mut commands: Commands,
    mut swings: MessageReader<Swing>,
    appearances: Query<&Appearance>,
) {
    for swing in swings.read() {
        if let Ok(appearance) = appearances.get(swing.attacker) {
            commands.entity(swing.attacker).try_insert(AttackPose::new(
                appearance.look.sheets,
                swing.to - swing.from,
            ));
        }
    }
}

fn finish_attack_pose(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut AttackPose)>,
) {
    for (entity, mut pose) in &mut query {
        if pose.timer.tick(time.delta()).is_finished() {
            commands.entity(entity).remove::<AttackPose>();
        }
    }
}

fn spawn_death_dust(
    mut commands: Commands,
    mut deaths: MessageReader<UnitDied>,
    mut withered: MessageReader<UnitWithered>,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    effects: Query<(Entity, &ImpactFx)>,
) {
    let positions: Vec<Vec2> = deaths
        .read()
        .map(|death| death.position)
        .chain(withered.read().map(|unit| unit.position))
        .collect();
    if positions.is_empty() {
        return;
    }
    let priorities = vec![DEATH_PRIORITY; positions.len()];
    let live = effects.iter().map(|(entity, fx)| (entity, fx.0));
    let sheet = Sheet::load(
        &asset_server,
        &mut layouts,
        DUST_PATH,
        UVec2::splat(DUST_FRAME),
        DUST_FRAMES,
    );
    let lifetime = DUST_FRAMES as f32 / DUST_FPS;
    for index in admit_impacts(&mut commands, live, &priorities) {
        let at = positions[index];
        commands.spawn((
            Name::new("DeathDust"),
            sheet.sprite(0),
            sheet.animation(DUST_FPS),
            Transform::from_translation(
                (at + DUST_OFFSET).extend(crate::world::sprites::y_sort_z(at.y)),
            )
            .with_scale(Vec3::splat(DUST_SCALE)),
            EffectLifetime(Timer::from_seconds(lifetime, TimerMode::Once)),
            ImpactFx(DEATH_PRIORITY),
        ));
    }
}

fn expire_effects(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut EffectLifetime)>,
) {
    for (entity, mut lifetime) in &mut query {
        if lifetime.0.tick(time.delta()).is_finished() {
            commands.entity(entity).despawn();
        }
    }
}

fn sync_health_bars(
    mut commands: Commands,
    units: Query<
        (
            Entity,
            &Health,
            Option<&Shield>,
            &Team,
            Option<&HealthBar>,
            Option<&HealthBarPlacement>,
        ),
        (
            Or<(With<Unit>, With<HealthBarPlacement>)>,
            Or<(Changed<Health>, Changed<Shield>, Added<HealthBarPlacement>)>,
        ),
    >,
    mut fills: Query<(&mut Sprite, &mut Transform)>,
) {
    for (entity, health, shield, team, bar, placement) in &units {
        let shield = shield.copied().unwrap_or_default();
        let fill = bar_fill(health, &shield);
        match (bar_change(health, &shield, bar.is_some()), bar) {
            (BarChange::Refill, Some(bar)) => {
                if let Ok((mut sprite, _)) = fills.get_mut(bar.fill) {
                    sprite.custom_size = Some(fill_size(fill.health));
                }
                if let Ok((mut sprite, mut transform)) = fills.get_mut(bar.shield) {
                    sprite.custom_size = Some(fill_size(fill.shield));
                    transform.translation.x = shield_start(fill.health);
                }
            }
            (BarChange::Show, _) => {
                let placement = placement.copied().unwrap_or_default();
                let bar = spawn_health_bar(&mut commands, entity, *team, fill, placement);
                commands.entity(entity).insert(bar);
            }
            (BarChange::Hide, Some(bar)) => {
                commands.entity(bar.root).despawn();
                commands.entity(entity).remove::<HealthBar>();
            }
            _ => {}
        }
    }
}

fn drop_health_bars(
    mut commands: Commands,
    mut removed: RemovedComponents<Health>,
    bars: Query<&HealthBar>,
) {
    for entity in removed.read() {
        if let Ok(bar) = bars.get(entity) {
            commands.entity(bar.root).despawn();
            commands.entity(entity).remove::<HealthBar>();
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BarChange {
    Show,
    Refill,
    Hide,
    Keep,
}

pub fn bar_change(health: &Health, shield: &Shield, has_bar: bool) -> BarChange {
    match (health.is_wounded() || shield.amount > 0.0, has_bar) {
        (true, true) => BarChange::Refill,
        (true, false) => BarChange::Show,
        (false, true) => BarChange::Hide,
        (false, false) => BarChange::Keep,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BarFill {
    pub health: f32,
    pub shield: f32,
}

pub fn bar_fill(health: &Health, shield: &Shield) -> BarFill {
    let whole = health.max.max(health.current + shield.amount);
    if whole <= 0.0 {
        return BarFill::default();
    }
    let part = |amount: f32| (amount / whole).clamp(0.0, 1.0);
    BarFill {
        health: part(health.current),
        shield: part(shield.amount),
    }
}

fn fill_size(fraction: f32) -> Vec2 {
    Vec2::new(BAR_SIZE.x * fraction, BAR_SIZE.y)
}

fn shield_start(health_fraction: f32) -> f32 {
    BAR_SIZE.x * (health_fraction - 0.5)
}

fn spawn_health_bar(
    commands: &mut Commands,
    unit: Entity,
    team: Team,
    fill: BarFill,
    placement: HealthBarPlacement,
) -> HealthBar {
    let color = match team {
        Team::Player => PLAYER_BAR_COLOR,
        Team::Enemy => ENEMY_BAR_COLOR,
    };
    let back_size = BAR_SIZE + Vec2::splat(BAR_BORDER * 2.0);
    let root = commands
        .spawn((
            Name::new("HealthBar"),
            Sprite::from_color(BAR_BACK_COLOR, back_size),
            Transform::from_xyz(0.0, placement.height, BAR_Z).with_scale(Vec3::new(
                placement.scale,
                1.0,
                1.0,
            )),
            ChildOf(unit),
        ))
        .id();
    let health = commands
        .spawn((
            Sprite::from_color(color, fill_size(fill.health)),
            Anchor::CENTER_LEFT,
            Transform::from_xyz(-BAR_SIZE.x / 2.0, 0.0, BAR_Z),
            ChildOf(root),
        ))
        .id();
    let shield = commands
        .spawn((
            Sprite::from_color(SHIELD_BAR_COLOR, fill_size(fill.shield)),
            Anchor::CENTER_LEFT,
            Transform::from_xyz(shield_start(fill.health), 0.0, BAR_Z),
            ChildOf(root),
        ))
        .id();
    HealthBar {
        root,
        fill: health,
        shield,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::sim::Sim;

    #[test]
    fn cooldown_never_goes_negative() {
        assert_eq!(tick_cooldown(0.5, 0.2), 0.3);
        assert_eq!(tick_cooldown(0.1, 0.5), 0.0);
    }

    #[test]
    fn strike_needs_damage_ready_cooldown_and_range() {
        let a = Vec2::ZERO;
        let b = Vec2::new(50.0, 0.0);
        assert!(can_strike(10.0, 0.0, a, b, 60.0));
        assert!(!can_strike(0.0, 0.0, a, b, 60.0));
        assert!(!can_strike(10.0, 0.2, a, b, 60.0));
        assert!(!can_strike(10.0, 0.0, a, b, 40.0));
    }

    #[test]
    fn strikes_on_buildings_aim_at_the_nearest_edge() {
        let footprint = Footprint {
            min: IVec2::new(4, 4),
            size: IVec2::new(2, 2),
        };
        let rect = footprint_rect(&footprint);
        let from = Vec2::new(rect.max.x + 30.0, rect.center().y);
        let point = strike_point(from, rect.center(), Some(&footprint));
        assert_eq!(point, Vec2::new(rect.max.x, rect.center().y));
        assert_eq!(strike_point(from, rect.center(), None), rect.center());
    }

    #[test]
    fn health_fraction_is_clamped() {
        let mut health = Health::full(100.0);
        assert!(!health.is_wounded());
        health.current = -20.0;
        assert_eq!(health.fraction(), 0.0);
        assert!(health.is_dead());
    }

    #[test]
    fn only_wounded_or_shielded_units_carry_a_health_bar() {
        let full = Health::full(100.0);
        let mut hurt = full;
        hurt.current = 60.0;
        let bare = Shield::default();
        let shielded = Shield {
            amount: 20.0,
            ..Shield::default()
        };
        assert_eq!(bar_change(&full, &bare, false), BarChange::Keep);
        assert_eq!(bar_change(&hurt, &bare, false), BarChange::Show);
        assert_eq!(bar_change(&hurt, &bare, true), BarChange::Refill);
        assert_eq!(bar_change(&full, &bare, true), BarChange::Hide);
        assert_eq!(bar_change(&full, &shielded, false), BarChange::Show);
        assert_eq!(bar_change(&full, &shielded, true), BarChange::Refill);
    }

    #[test]
    fn the_shield_is_a_stretch_at_the_tip_of_the_health_bar() {
        let shielded = Shield {
            amount: 20.0,
            ..Shield::default()
        };
        let hurt = Health {
            current: 60.0,
            max: 100.0,
        };
        let fill = |health, shield| BarFill { health, shield };
        assert_eq!(bar_fill(&hurt, &Shield::default()), fill(0.6, 0.0));
        assert_eq!(bar_fill(&hurt, &shielded), fill(0.6, 0.2));
        let full = bar_fill(&Health::full(100.0), &shielded);
        assert!((full.health - 100.0 / 120.0).abs() < 1e-6);
        assert!((full.shield - 20.0 / 120.0).abs() < 1e-6);
    }

    #[test]
    fn new_units_get_health_from_balance() {
        let mut sim = Sim::with_balance(|b| b.warrior_combat.max_health = 77.0);
        let warrior = sim.spawn_player(UnitKind::Warrior, IVec2::new(4, 4));
        assert_eq!(sim.get::<Health>(warrior), Health::full(77.0));
    }

    #[test]
    fn unit_with_zero_health_dies_and_disappears() {
        let mut sim = Sim::new();
        let enemy = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(4, 4));
        sim.edit::<Health>(enemy, |h| h.current = 0.0);
        sim.step();
        assert!(!sim.is_alive(enemy));
        assert_eq!(sim.count::<Unit>(), 0);
    }

    #[test]
    fn no_friendly_fire() {
        let mut sim = Sim::new();
        let a = sim.spawn_player(UnitKind::Warrior, IVec2::new(4, 4));
        let b = sim.spawn_player(UnitKind::Warrior, IVec2::new(5, 4));
        sim.world_mut().entity_mut(a).insert(Target(b));
        sim.world_mut().entity_mut(b).insert(Target(a));
        sim.run_secs(3.0);
        assert!(!sim.get::<Health>(a).is_wounded());
        assert!(!sim.get::<Health>(b).is_wounded());
    }

    #[test]
    fn weaker_warrior_dies_in_a_duel() {
        let mut sim = Sim::new();
        let ally = sim.spawn_player(UnitKind::Warrior, IVec2::new(4, 4));
        let enemy = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(7, 4));
        sim.edit::<Health>(enemy, |h| h.current = 30.0);
        let over = sim.run_until(15.0, |sim| !sim.is_alive(enemy));
        assert!(over);
        assert!(sim.is_alive(ally));
        assert!(sim.get::<Health>(ally).is_wounded());
    }
}
