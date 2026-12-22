use bevy::prelude::*;

use crate::board::doctrines::{Doctrine, Milestone, has_apex};
use crate::board::influence::{UpgradeBoost, boosted_tower};
use crate::board::specializations::{RoleBane, TowerRank};
use crate::board::stance::Stance;
use crate::board::{BoardBuilding, Construction};
use crate::buildings::tower::TowerGun;
use crate::core::balance::Balance;
use crate::game::GameSet;
use crate::rounds::RunPhase;
use crate::units::burning::{Burning, kindle};
use crate::units::combat::{CombatStep, LastAttacker, Strike, despawn_dead, in_range};
use crate::units::damage::{Defenses, HitLedger};
use crate::units::damage_guard::{Attackers, DamageSource};
use crate::units::decree_effects::{DeathTrigger, DeathTriggerQueue, FireBlast};
use crate::units::kills::{EnemyKilled, KillCredit, credit_kills};
use crate::units::shield::queue_retributions;
use crate::units::{Team, Unit};
use crate::world::map::TILE;
use crate::world::sprites::{FrameAnimation, Sheet};

pub struct TowerDoctrinesPlugin;

impl Plugin for TowerDoctrinesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            (ignite_the_ground, burn_who_crosses)
                .chain()
                .in_set(GameSet::Combat)
                .after(CombatStep::Apply)
                .before(queue_retributions),
        )
        .add_systems(
            FixedUpdate,
            light_the_fuses
                .in_set(GameSet::Cleanup)
                .after(credit_kills)
                .before(despawn_dead),
        )
        .add_systems(OnEnter(RunPhase::Battle), cool_the_aim)
        .add_systems(OnExit(RunPhase::Battle), (cool_the_aim, clear_the_ground));
    }
}

pub struct TowerDoctrinesViewPlugin;

impl Plugin for TowerDoctrinesViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, draw_burning_ground);
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TowerDoctrineBalance {
    pub ground_secs: Milestone<f32>,
    pub ground_radius: f32,
    pub ground_share_per_tick: f32,
    pub ground_tick_secs: f32,
    pub fuse_radius: Milestone<f32>,
    pub fuse_share: f32,
    pub volley_every: Milestone<u32>,
    pub volley_targets: usize,
    pub heat_per_shot: Milestone<f32>,
    pub alarm_exposure: Milestone<f32>,
    pub lookout_range: Milestone<f32>,
}

impl Default for TowerDoctrineBalance {
    fn default() -> Self {
        Self {
            ground_secs: Milestone::new(3.0, 6.0),
            ground_radius: TILE,
            ground_share_per_tick: 0.15,
            ground_tick_secs: 0.5,
            fuse_radius: Milestone::new(1.25 * TILE, 2.5 * TILE),
            fuse_share: 1.0,
            volley_every: Milestone::new(10, 5),
            volley_targets: 3,
            heat_per_shot: Milestone::new(0.05, 0.1),
            alarm_exposure: Milestone::new(0.25, 0.5),
            lookout_range: Milestone::new(0.5, 1.0),
        }
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct ScorchedEarth {
    pub secs: f32,
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct BurningGround {
    pub tower: Entity,
    pub damage: f32,
    pub remaining: f32,
    pub radius: f32,
    pub next_tick: f32,
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Fuse {
    pub radius: f32,
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Salvo {
    pub every: u32,
    pub targets: usize,
    pub fired: u32,
}

impl Salvo {
    pub fn next_targets(&mut self) -> usize {
        if self.fired >= self.every {
            self.fired = 0;
            return self.targets;
        }
        self.fired += 1;
        1
    }
}

#[derive(Component, Clone, Debug, Default, PartialEq)]
pub struct HeatedAim {
    pub per_shot: f32,
    stacks: Vec<(Entity, u32)>,
}

#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StormEye;

impl HeatedAim {
    pub fn new(per_shot: f32) -> Self {
        Self {
            per_shot,
            stacks: Vec::new(),
        }
    }

    pub fn aim(&mut self, targets: &[Entity], storm: bool) -> Vec<f32> {
        let stacks: Vec<(Entity, u32)> = targets
            .iter()
            .map(|target| {
                let shots = match storm {
                    true => self.most_shots(),
                    false => self.shots_at(*target),
                };
                (*target, shots)
            })
            .collect();
        let factors = stacks
            .iter()
            .map(|(_, shots)| 1.0 + self.per_shot * *shots as f32)
            .collect();
        self.stacks = stacks
            .into_iter()
            .map(|(target, shots)| (target, shots + 1))
            .collect();
        factors
    }

    fn shots_at(&self, target: Entity) -> u32 {
        self.stacks
            .iter()
            .find(|(known, _)| *known == target)
            .map_or(0, |(_, shots)| *shots)
    }

    fn most_shots(&self) -> u32 {
        let shots = self.stacks.iter().map(|(_, shots)| *shots);
        shots.max().unwrap_or(0)
    }

    pub fn built_up(&self) -> f32 {
        self.per_shot * self.most_shots() as f32
    }

    pub fn cool(&mut self) {
        self.stacks.clear();
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Alarm(pub f32);

pub fn equip_tower_doctrine(
    tower: &mut EntityCommands,
    doctrine: Doctrine,
    apex: bool,
    balance: &Balance,
) {
    let doctrines = &balance.board.doctrines.tower;
    match doctrine {
        Doctrine::BurningGround => {
            tower.insert(ScorchedEarth {
                secs: doctrines.ground_secs.at(apex),
            });
        }
        Doctrine::Fuse => {
            tower.insert(Fuse {
                radius: doctrines.fuse_radius.at(apex),
            });
        }
        Doctrine::Volley => {
            tower.insert(Salvo {
                every: doctrines.volley_every.at(apex),
                targets: doctrines.volley_targets,
                fired: 0,
            });
        }
        Doctrine::HeatedAim => {
            tower.insert(HeatedAim::new(doctrines.heat_per_shot.at(apex)));
        }
        Doctrine::Alarm => {
            tower.insert(Alarm(doctrines.alarm_exposure.at(apex)));
        }
        Doctrine::Lookout => {
            let factor = balance
                .constructions
                .specializations
                .watchtower_besieger_damage;
            tower.insert(RoleBane {
                runners: factor,
                besiegers: factor,
            });
        }
        _ => {}
    }
}

pub fn lookout_boost(construction: Construction, balance: &TowerDoctrineBalance) -> UpgradeBoost {
    let watching = construction.doctrine == Some(Doctrine::Lookout);
    UpgradeBoost {
        range: if watching {
            balance.lookout_range.at(has_apex(construction))
        } else {
            0.0
        },
        ..UpgradeBoost::default()
    }
}

fn cool_the_aim(mut towers: Query<&mut HeatedAim>) {
    for mut aim in &mut towers {
        aim.cool();
    }
}

fn clear_the_ground(mut commands: Commands, grounds: Query<Entity, With<BurningGround>>) {
    for ground in &grounds {
        commands.entity(ground).despawn();
    }
}

fn ignite_the_ground(
    mut commands: Commands,
    balance: Res<Balance>,
    mut strikes: MessageReader<Strike>,
    towers: Query<&ScorchedEarth>,
    targets: Query<&Transform, (With<Unit>, Without<BurningGround>)>,
    mut grounds: Query<(&Transform, &mut BurningGround), Without<Unit>>,
) {
    let doctrines = &balance.board.doctrines.tower;
    let mut fresh: Vec<(Vec2, BurningGround)> = Vec::new();
    for strike in strikes.read() {
        let (Ok(scorch), Ok(target)) = (towers.get(strike.attacker), targets.get(strike.target))
        else {
            continue;
        };
        let at = target.translation.truncate();
        let damage = strike.damage * doctrines.ground_share_per_tick;
        let same_spot = |ground: &BurningGround, pos: Vec2| {
            ground.tower == strike.attacker && in_range(pos, at, ground.radius / 2.0)
        };
        let old = grounds
            .iter_mut()
            .find(|(transform, ground)| same_spot(ground, transform.translation.truncate()));
        if let Some((_, mut ground)) = old {
            ground.damage = ground.damage.max(damage);
            ground.remaining = scorch.secs;
            continue;
        }
        if let Some((_, ground)) = fresh.iter_mut().find(|(pos, g)| same_spot(g, *pos)) {
            ground.damage = ground.damage.max(damage);
            continue;
        }
        fresh.push((
            at,
            BurningGround {
                tower: strike.attacker,
                damage,
                remaining: scorch.secs,
                radius: doctrines.ground_radius,
                next_tick: doctrines.ground_tick_secs,
            },
        ));
    }
    for (at, ground) in fresh {
        commands.spawn((
            Name::new("BurningGround"),
            ground,
            Transform::from_translation(at.extend(0.0)),
        ));
    }
}

fn burn_who_crosses(
    mut commands: Commands,
    time: Res<Time>,
    balance: Res<Balance>,
    mut grounds: Query<(Entity, &Transform, &mut BurningGround), Without<Unit>>,
    attackers: Attackers,
    mut foes: Query<(Entity, &Team, &Transform, Defenses), With<Unit>>,
    mut ledger: HitLedger,
) {
    let tick = balance.board.doctrines.tower.ground_tick_secs;
    for (entity, at, mut ground) in &mut grounds {
        ground.remaining -= time.delta_secs();
        ground.next_tick -= time.delta_secs();
        if ground.next_tick <= 0.0 {
            ground.next_tick += tick;
            let center = at.translation.truncate();
            for (foe, team, transform, mut defenses) in &mut foes {
                let crossing = in_range(center, transform.translation.truncate(), ground.radius);
                if *team != Team::Enemy || !crossing || defenses.health.is_dead() {
                    continue;
                }
                let hit = attackers.strike(ground.tower, ground.damage);
                defenses.suffer(foe, hit, &mut ledger);
                let mut burnt = commands.entity(foe);
                burnt.insert(LastAttacker(ground.tower));
                kindle(&mut burnt, balance.burning.mark());
            }
        }
        if ground.remaining <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}

type FusedTower<'a> = (
    &'a BoardBuilding,
    &'a Fuse,
    Option<&'a UpgradeBoost>,
    Option<&'a TowerRank>,
    &'a Stance,
);

fn light_the_fuses(
    balance: Res<Balance>,
    mut kills: MessageReader<EnemyKilled>,
    burning: Query<(), With<Burning>>,
    towers: Query<FusedTower>,
    mut queue: ResMut<DeathTriggerQueue>,
) {
    let share = balance.board.doctrines.tower.fuse_share;
    for kill in kills.read().filter(|kill| burning.contains(kill.enemy)) {
        for (building, fuse, boost, rank, stance) in &towers {
            if stance.is_silent() {
                continue;
            }
            let strength = stance.strength(&balance.embargoes);
            let shot = boosted_tower(balance.tower_attack, boost).damage * strength;
            let blast = FireBlast {
                damage: shot * rank.map_or(1.0, |rank| rank.0) * share,
                radius: fuse.radius,
                credit: KillCredit::Tower(building.lot),
                source: DamageSource::Tower,
            };
            let trigger = DeathTrigger::FireBlast {
                at: kill.position,
                blast,
            };
            queue.push_linked(trigger, Some(kill.chain), &balance.limits);
        }
    }
}

pub fn alarm_at(pos: Vec2, alarms: impl IntoIterator<Item = (Vec2, f32, f32)>) -> f32 {
    alarms
        .into_iter()
        .filter(|(center, range, _)| in_range(*center, pos, *range))
        .map(|(_, _, bonus)| bonus)
        .sum()
}

pub type RingingTower<'a> = (
    &'a TowerGun,
    &'a Alarm,
    Option<&'a UpgradeBoost>,
    &'a Stance,
);

pub fn ringing_alarms(towers: &Query<RingingTower>, balance: &Balance) -> Vec<(Vec2, f32, f32)> {
    towers
        .iter()
        .filter(|(.., stance)| !stance.is_silent())
        .map(|(gun, alarm, boost, _)| {
            let range = boosted_tower(balance.tower_attack, boost).range;
            (gun.center, range, alarm.0)
        })
        .collect()
}

const FIRE_PATHS: [&str; 3] = [
    "tiny_swords/Particle FX/Fire_01.png",
    "tiny_swords/Particle FX/Fire_02.png",
    "tiny_swords/Particle FX/Fire_03.png",
];
const FIRE_FRAME: u32 = 64;
const FIRE_FRAMES: [usize; 3] = [8, 10, 12];
const FIRE_BRIGHT_FRAMES: [usize; 3] = [4, 6, 6];
const FIRE_FPS: f32 = 12.0;
const FIRE_Z: f32 = 2.5;
const SCORCH_Z: f32 = 2.4;
const SCORCH_COLOR: Color = Color::srgba(0.95, 0.35, 0.08, 0.4);
const SCORCH_SQUASH: Vec3 = Vec3::new(1.0, 0.72, 1.0);
const FIRE_SCALE: f32 = 1.6;
const FIRE_LIFT: f32 = 28.0;
const FIRE_SPOTS: [Vec2; 6] = [
    Vec2::new(0.0, 0.05),
    Vec2::new(-0.6, 0.15),
    Vec2::new(0.6, 0.2),
    Vec2::new(-0.3, -0.5),
    Vec2::new(0.35, -0.45),
    Vec2::new(0.05, 0.6),
];

fn draw_burning_ground(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    grounds: Query<(Entity, &BurningGround), Added<BurningGround>>,
) {
    for (entity, ground) in &grounds {
        commands
            .entity(entity)
            .insert(Visibility::default())
            .with_children(|parent| {
                parent.spawn((
                    Mesh2d(meshes.add(Circle::new(ground.radius))),
                    MeshMaterial2d(materials.add(SCORCH_COLOR)),
                    Transform::from_xyz(0.0, 0.0, SCORCH_Z).with_scale(SCORCH_SQUASH),
                ));
                for (index, spot) in FIRE_SPOTS.into_iter().enumerate() {
                    let look = index % FIRE_PATHS.len();
                    let sheet = Sheet::load(
                        &asset_server,
                        &mut layouts,
                        FIRE_PATHS[look],
                        UVec2::splat(FIRE_FRAME),
                        FIRE_FRAMES[look],
                    );
                    parent.spawn((
                        sheet.sprite(index % FIRE_BRIGHT_FRAMES[look]),
                        FrameAnimation::new(FIRE_BRIGHT_FRAMES[look], FIRE_FPS),
                        Transform::from_translation(
                            (spot * ground.radius + Vec2::Y * FIRE_LIFT).extend(FIRE_Z),
                        )
                        .with_scale(Vec3::splat(FIRE_SCALE)),
                    ));
                }
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::doctrine_drill::{
        LOT, drill, first_loss, following, idle_foe, left_with, lost, near_the_tower, sturdy,
        sturdy_foe, undecided, wave_foe,
    };
    use crate::board::{Board, Lot};
    use crate::core::sim::Sim;
    use crate::rounds::waves::EnemySpec;
    use crate::units::UnitKind;
    use crate::units::combat::{AttackCooldown, Health};
    use crate::units::damage::Vulnerability;
    use crate::units::damage_guard::ArrowGuard;
    use crate::units::decree_effects::DeathTriggerStats;
    use crate::units::role::Role;
    use crate::units::troops::Projectile;
    use bevy::ecs::message::Messages;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < a.abs().max(1.0) * 1e-3
    }

    fn tower_of(sim: &mut Sim) -> Entity {
        sim.world_mut()
            .query_filtered::<Entity, (With<BoardBuilding>, With<TowerGun>)>()
            .iter(sim.world())
            .next()
            .expect("the tower of the board")
    }

    fn hold_fire(sim: &mut Sim) -> Entity {
        let tower = tower_of(sim);
        sim.world_mut()
            .entity_mut(tower)
            .insert(AttackCooldown(1_000.0));
        sim.world_mut()
            .entity_mut(tower)
            .remove::<crate::board::specializations::RapidFire>();
        tower
    }

    fn role_foe(sim: &mut Sim, role: Role, tile: IVec2) -> Entity {
        let foe = sturdy_foe(sim, tile);
        sim.world_mut().entity_mut(foe).insert(role);
        foe
    }

    fn ground_loss(apex: bool, guarded: bool) -> (f32, f32) {
        let mut sim = drill(following(Doctrine::BurningGround, apex));
        let spot = near_the_tower(&sim);
        let tower = hold_fire(&mut sim);
        let foe = sturdy_foe(&mut sim, spot);
        if guarded {
            sim.world_mut().entity_mut(foe).insert(ArrowGuard(0.5));
        }
        let at = sim.pos(foe).extend(0.0);
        sim.world_mut().spawn((
            BurningGround {
                tower,
                damage: 10.0,
                remaining: sim_secs(apex),
                radius: TILE,
                next_tick: 0.5,
            },
            Transform::from_translation(at),
        ));
        sim.run_secs(8.0);
        (lost(&sim, foe), sim.count::<BurningGround>() as f32)
    }

    fn sim_secs(apex: bool) -> f32 {
        TowerDoctrineBalance::default().ground_secs.at(apex) + 0.1
    }

    #[test]
    fn the_ground_burns_in_ticks_for_its_time_and_goes_out() {
        assert_eq!(ground_loss(false, false), (60.0, 0.0));
        assert_eq!(ground_loss(true, false), (120.0, 0.0));
        assert_eq!(ground_loss(false, true), (30.0, 0.0));
    }

    #[test]
    fn the_shot_of_the_tower_sets_the_ground_on_fire_and_marks_who_crosses() {
        let mut sim = drill(following(Doctrine::BurningGround, false));
        let spot = near_the_tower(&sim);
        let target = sturdy_foe(&mut sim, spot);
        assert!(sim.run_until(5.0, |sim| sim.count::<BurningGround>() > 0));
        sim.run_secs(1.2);
        assert_eq!(sim.count::<BurningGround>(), 1);
        let tower = tower_of(&mut sim);
        hold_fire(&mut sim);
        sim.run_until(3.0, |sim| sim.count::<Projectile>() == 0);
        left_with(&mut sim, target, 0.0);
        sim.step();
        let late = sturdy_foe(&mut sim, spot);
        sim.run_secs(0.7);
        assert!(lost(&sim, late) > 0.0 && sim.has::<Burning>(late));
        assert_eq!(sim.get::<LastAttacker>(late).0, tower);
    }

    #[test]
    fn who_dies_in_flames_blows_up_twice_as_far_at_the_apex() {
        for (apex, reaches) in [(false, false), (true, true)] {
            let mut sim = drill(following(Doctrine::Fuse, apex));
            let spot = near_the_tower(&sim);
            let tower = hold_fire(&mut sim);
            let doomed = idle_foe(&mut sim, UnitKind::Warrior, spot);
            let near = sturdy_foe(&mut sim, spot + IVec2::X);
            let far = sturdy_foe(&mut sim, spot + 2 * IVec2::X);
            sim.world_mut()
                .entity_mut(doomed)
                .insert(Burning { remaining: 4.0 });
            left_with(&mut sim, doomed, 0.0);
            sim.run_secs(0.2);
            let shot = sim.resource::<Balance>().tower_attack.damage;
            let expected = shot * sim.get::<TowerRank>(tower).0;
            assert!(close(lost(&sim, near), expected), "{}", lost(&sim, near));
            assert_eq!(lost(&sim, far) > 0.0, reaches);
        }
    }

    #[test]
    fn the_fuse_needs_flames_credits_the_tower_and_respects_the_armored() {
        let mut sim = drill(following(Doctrine::Fuse, false));
        let spot = near_the_tower(&sim);
        let tower = hold_fire(&mut sim);
        let cold = idle_foe(&mut sim, UnitKind::Warrior, spot);
        let armored = sturdy_foe(&mut sim, spot + IVec2::X);
        sim.world_mut().entity_mut(armored).insert(ArrowGuard(0.5));
        let frail = idle_foe(&mut sim, UnitKind::Warrior, spot + IVec2::Y);
        left_with(&mut sim, frail, 1.0);
        left_with(&mut sim, cold, 0.0);
        sim.run_secs(0.2);
        assert_eq!(sim.resource::<DeathTriggerStats>().fired, 0);
        let doomed = idle_foe(&mut sim, UnitKind::Warrior, spot);
        sim.world_mut()
            .entity_mut(doomed)
            .insert(Burning { remaining: 4.0 });
        left_with(&mut sim, doomed, 0.0);
        let mut credits = Vec::new();
        let mut cursor = sim.world().resource::<Messages<EnemyKilled>>().get_cursor();
        for _ in 0..10 {
            sim.step();
            let messages = sim.world().resource::<Messages<EnemyKilled>>();
            credits.extend(cursor.read(messages).map(|kill| (kill.enemy, kill.credit)));
        }
        assert!(credits.contains(&(frail, KillCredit::Tower(LOT))));
        let shot = sim.resource::<Balance>().tower_attack.damage * sim.get::<TowerRank>(tower).0;
        assert!(close(lost(&sim, armored), shot / 2.0));
    }

    #[test]
    fn a_crowd_in_flames_never_passes_the_cap_of_reactions_per_step() {
        let mut sim = drill(following(Doctrine::Fuse, true));
        let spot = near_the_tower(&sim);
        hold_fire(&mut sim);
        for index in 0..30 {
            let foe = idle_foe(
                &mut sim,
                UnitKind::Warrior,
                spot + IVec2::new(index % 6, index / 6 - 2),
            );
            sim.world_mut()
                .entity_mut(foe)
                .insert(Burning { remaining: 60.0 });
            left_with(&mut sim, foe, if index == 0 { 0.0 } else { 1.0 });
        }
        sim.run_secs(2.0);
        let stats = sim.resource::<DeathTriggerStats>();
        let limits = sim.resource::<Balance>().limits;
        assert!(stats.fired > 10);
        assert!(stats.peak_per_step <= limits.max_death_triggers_per_step);
    }

    #[test]
    fn after_the_count_the_volley_takes_three_targets() {
        let mut volley = Salvo {
            every: 5,
            targets: 3,
            fired: 0,
        };
        let shots: Vec<usize> = (0..12).map(|_| volley.next_targets()).collect();
        assert_eq!(shots, [1, 1, 1, 1, 1, 3, 1, 1, 1, 1, 1, 3]);
        for (apex, single) in [(false, 10), (true, 5)] {
            let mut sim = drill(following(Doctrine::Volley, apex));
            let spot = near_the_tower(&sim);
            for row in 0..4 {
                sturdy_foe(&mut sim, spot + IVec2::Y * row);
            }
            let mut seen = std::collections::HashSet::new();
            let mut arrows = Vec::new();
            sim.run_until(12.0, |sim| {
                let fresh: Vec<Entity> = sim
                    .world_mut()
                    .query_filtered::<Entity, With<Projectile>>()
                    .iter(sim.world())
                    .filter(|arrow| seen.insert(*arrow))
                    .collect();
                if !fresh.is_empty() {
                    arrows.push(fresh.len());
                }
                arrows.len() > single
            });
            assert!(arrows[..single].iter().all(|count| *count == 1));
            assert_eq!(arrows[single], 3);
        }
    }

    #[test]
    fn the_aim_heats_on_the_same_target_and_cools_on_a_new_one() {
        let [first, second] = [1, 2].map(|n| Entity::from_raw_u32(n).unwrap());
        let mut aim = HeatedAim::new(0.05);
        assert_eq!(aim.built_up(), 0.0);
        let factors: Vec<f32> = (0..3).map(|_| aim.aim(&[first], false)[0]).collect();
        assert!(close(factors[0], 1.0) && close(factors[1], 1.05) && close(factors[2], 1.1));
        assert!(close(aim.built_up(), 0.15));
        assert!(close(aim.aim(&[second], false)[0], 1.0));
        assert!(close(aim.aim(&[first], false)[0], 1.0));
        aim.cool();
        assert_eq!(aim.built_up(), 0.0);
        let mut barrage = HeatedAim::new(0.1);
        barrage.aim(&[first, second], false);
        assert!(
            barrage
                .aim(&[first, second], false)
                .iter()
                .all(|f| close(*f, 1.1))
        );
    }

    #[test]
    fn in_the_eye_of_the_storm_the_heat_survives_the_change_of_target() {
        let [first, second] = [1, 2].map(|n| Entity::from_raw_u32(n).unwrap());
        let mut aim = HeatedAim::new(0.1);
        aim.aim(&[first], true);
        aim.aim(&[first], true);
        assert!(close(aim.aim(&[second], true)[0], 1.2));
        assert!(close(aim.aim(&[first], true)[0], 1.3));
        aim.cool();
        assert!(close(aim.aim(&[first], true)[0], 1.0));
    }

    #[test]
    fn each_shot_at_the_same_foe_hurts_more_than_the_last() {
        for (apex, heat) in [(false, 0.05), (true, 0.1)] {
            let mut sim = drill(following(Doctrine::HeatedAim, apex));
            let spot = near_the_tower(&sim);
            let foe = sturdy_foe(&mut sim, spot);
            let mut losses = vec![0.0];
            sim.run_until(8.0, |sim| {
                let now = lost(sim, foe);
                if now > *losses.last().unwrap() {
                    losses.push(now);
                }
                losses.len() > 4
            });
            let hits: Vec<f32> = losses.windows(2).map(|pair| pair[1] - pair[0]).collect();
            for (index, hit) in hits.iter().enumerate() {
                let expected = hits[0] * (1.0 + heat * index as f32);
                assert!((hit - expected).abs() < 0.1, "{hits:?}");
            }
        }
    }

    #[test]
    fn the_alarm_exposes_runners_and_besiegers_in_range_to_every_source() {
        for (apex, factor) in [(false, 1.25), (true, 1.5)] {
            let mut sim = drill(following(Doctrine::Alarm, apex));
            let spot = near_the_tower(&sim);
            hold_fire(&mut sim);
            let runner = role_foe(&mut sim, Role::Runner, spot);
            let besieger = role_foe(&mut sim, Role::Besieger, spot + IVec2::Y);
            let common = sturdy_foe(&mut sim, spot + 2 * IVec2::Y);
            let away = role_foe(&mut sim, Role::Besieger, spot + 12 * IVec2::X);
            sim.step();
            sim.step();
            assert_eq!(sim.get::<Vulnerability>(runner), Vulnerability(factor));
            assert_eq!(sim.get::<Vulnerability>(besieger), Vulnerability(factor));
            assert!(!sim.has::<Vulnerability>(common) && !sim.has::<Vulnerability>(away));
        }
    }

    #[test]
    fn the_alarm_and_the_furnace_multiply_on_the_same_foe() {
        let mut sim = drill(following(Doctrine::Alarm, false));
        sim.world_mut()
            .resource_mut::<Board>()
            .place(Lot::new(0, 0), following(Doctrine::Furnace, false));
        let spot = near_the_tower(&sim);
        hold_fire(&mut sim);
        let runner = role_foe(&mut sim, Role::Runner, spot);
        sim.world_mut()
            .entity_mut(runner)
            .insert(Burning { remaining: 0.5 });
        sim.step();
        sim.step();
        assert!(close(sim.get::<Vulnerability>(runner).0, 1.25 * 1.25));
        sim.run_secs(0.7);
        assert!(close(sim.get::<Vulnerability>(runner).0, 1.25));
    }

    #[test]
    fn the_lookout_sees_farther_and_doubles_the_damage_on_runners() {
        let range = |construction| {
            let mut sim = drill(construction);
            let tower = tower_of(&mut sim);
            let boost = sim.has::<UpgradeBoost>(tower).then(|| sim.get(tower));
            boosted_tower(sim.resource::<Balance>().tower_attack, boost.as_ref()).range
        };
        let base = following(Doctrine::Lookout, false);
        let plain = range(undecided(base));
        assert!(close(range(base), plain * 1.5));
        assert!(close(
            range(following(Doctrine::Lookout, true)),
            plain * 2.0
        ));
        let hit = |construction, role| {
            let mut sim = drill(construction);
            let spot = near_the_tower(&sim);
            let foe = role_foe(&mut sim, role, spot);
            first_loss(&mut sim, foe)
        };
        let common = hit(base, Role::Common);
        assert!(close(hit(undecided(base), Role::Runner), common));
        assert!(close(hit(base, Role::Runner), common * 2.0));
        assert!(close(hit(base, Role::Besieger), common * 2.0));
    }

    #[test]
    fn the_keep_never_gets_a_doctrine() {
        let mut sim = drill(following(Doctrine::HeatedAim, false));
        sim.spawn_castle();
        sim.step();
        let owners: Vec<Entity> = sim
            .world_mut()
            .query_filtered::<Entity, With<HeatedAim>>()
            .iter(sim.world())
            .collect();
        assert_eq!(owners, vec![tower_of(&mut sim)]);
        let foe = wave_foe(
            &mut sim,
            EnemySpec::regular(UnitKind::Warrior),
            IVec2::new(28, 2),
        );
        sturdy(&mut sim, foe);
        assert!(!sim.get::<Health>(foe).is_dead());
    }
}
