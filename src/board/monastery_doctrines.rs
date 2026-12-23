use bevy::prelude::*;

use crate::board::barracks_doctrines::Gasping;
use crate::board::doctrines::{Doctrine, Milestone};
use crate::board::influence::revive_fallen_troops;
use crate::board::levels::{TroopRank, rank_healing};
use crate::board::specializations::{AreaHeal, Blessing};
use crate::core::balance::Balance;
use crate::game::GameSet;
use crate::rounds::RunPhase;
use crate::units::combat::{
    AttackCooldown, CombatStep, Health, LastAttacker, are_enemies, despawn_dead, in_range,
    resolve_attacks,
};
use crate::units::damage::{Defenses, HitLedger};
use crate::units::damage_guard::Attackers;
use crate::units::decree_effects::fire_death_triggers;
use crate::units::kills::hastened;
use crate::units::shield::{Shield, queue_retributions};
use crate::units::troops::{Healed, TroopHealing};
use crate::units::{Team, Unit};
use crate::world::map::TILE;
use crate::world::sprites::{Sheet, y_sort_z};

pub struct MonasteryDoctrinesPlugin;

impl Plugin for MonasteryDoctrinesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedUpdate, relax_the_watched.in_set(GameSet::Ai))
            .add_systems(
                FixedUpdate,
                (hasten_the_watched, hasten_the_blessed)
                    .chain()
                    .in_set(CombatStep::Resolve)
                    .after(resolve_attacks),
            )
            .add_systems(
                FixedUpdate,
                purge_around_heals
                    .in_set(GameSet::Combat)
                    .after(CombatStep::Apply)
                    .before(queue_retributions),
            )
            .add_systems(
                FixedUpdate,
                (shine_relics, offer_lives)
                    .chain()
                    .in_set(GameSet::Combat)
                    .after(fire_death_triggers),
            )
            .add_systems(
                FixedUpdate,
                drop_relics
                    .in_set(GameSet::Cleanup)
                    .after(revive_fallen_troops)
                    .before(despawn_dead),
            )
            .add_systems(OnExit(RunPhase::Battle), clear_relics);
    }
}

pub struct MonasteryDoctrinesViewPlugin;

impl Plugin for MonasteryDoctrinesViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, light_relics);
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MonasteryDoctrineBalance {
    pub purge_factor: Milestone<f32>,
    pub vigil_cadence: Milestone<f32>,
    pub vigil_secs: f32,
    pub fervor_factor: Milestone<f32>,
    pub unction_reach: Milestone<f32>,
    pub relic_secs: Milestone<f32>,
    pub relic_heal_per_sec: f32,
    pub relic_radius: f32,
    pub offering_threshold: f32,
    pub offering_patients: Milestone<usize>,
}

impl Default for MonasteryDoctrineBalance {
    fn default() -> Self {
        Self {
            purge_factor: Milestone::new(1.0, 2.0),
            vigil_cadence: Milestone::new(0.1, 0.25),
            vigil_secs: 3.0,
            fervor_factor: Milestone::new(1.0, 2.0),
            unction_reach: Milestone::new(2.0, f32::INFINITY),
            relic_secs: Milestone::new(5.0, 10.0),
            relic_heal_per_sec: 6.0,
            relic_radius: 2.0 * TILE,
            offering_threshold: 0.25,
            offering_patients: Milestone::new(1, 2),
        }
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Purge(pub f32);

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Vigil {
    pub cadence: f32,
    pub secs: f32,
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Watched {
    pub cadence: f32,
    pub remaining: f32,
}

impl Vigil {
    pub fn over(&self, current: Option<&Watched>) -> Watched {
        let running = current.map_or(0.0, |watched| watched.cadence);
        Watched {
            cadence: self.cadence.max(running),
            remaining: self.secs,
        }
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Fervor(pub f32);

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct RelicBearer {
    pub secs: f32,
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct FallenRelic {
    pub remaining: f32,
    pub heal_per_sec: f32,
    pub radius: f32,
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Offering {
    pub threshold: f32,
    pub patients: usize,
}

pub fn equip_monastery_doctrine(
    monk: &mut EntityCommands,
    doctrine: Doctrine,
    apex: bool,
    balance: &Balance,
) {
    let blessing = Blessing::given(&balance.constructions.specializations);
    let balance = &balance.board.doctrines.monastery;
    match doctrine {
        Doctrine::Purge => {
            monk.insert(Purge(balance.purge_factor.at(apex)));
        }
        Doctrine::Vigil => {
            monk.insert(Vigil {
                cadence: balance.vigil_cadence.at(apex),
                secs: balance.vigil_secs,
            });
        }
        Doctrine::Fervor => {
            monk.insert(Fervor(blessing.bonus * balance.fervor_factor.at(apex)));
        }
        Doctrine::Unction => {
            monk.insert(Blessing {
                radius: blessing.radius * balance.unction_reach.at(apex),
                ..blessing
            });
        }
        Doctrine::FallenRelic => {
            monk.insert(RelicBearer {
                secs: balance.relic_secs.at(apex),
            });
        }
        Doctrine::Offering => {
            monk.insert(Offering {
                threshold: balance.offering_threshold,
                patients: balance.offering_patients.at(apex),
            });
        }
        _ => {}
    }
}

fn relax_the_watched(
    mut commands: Commands,
    time: Res<Time>,
    mut troops: Query<(Entity, &mut Watched)>,
) {
    for (troop, mut watched) in &mut troops {
        watched.remaining -= time.delta_secs();
        if watched.remaining <= 0.0 {
            commands.entity(troop).remove::<Watched>();
        }
    }
}

fn hasten_the_watched(time: Res<Time>, mut troops: Query<(&Watched, &mut AttackCooldown)>) {
    for (watched, mut cooldown) in &mut troops {
        if cooldown.0 > 0.0 {
            cooldown.0 = hastened(cooldown.0, watched.cadence, time.delta_secs());
        }
    }
}

pub fn fervor_cadence(pos: Vec2, team: Team, blessers: &[(Team, Vec2, f32, Fervor)]) -> f32 {
    blessers
        .iter()
        .filter(|(other, at, radius, _)| *other == team && in_range(pos, *at, *radius))
        .map(|(_, _, _, fervor)| fervor.0)
        .fold(0.0, f32::max)
}

fn hasten_the_blessed(
    time: Res<Time>,
    monks: Query<(&Team, &Transform, &Blessing, &Fervor)>,
    mut troops: Query<(&Team, &Transform, &mut AttackCooldown), With<Unit>>,
) {
    let blessers: Vec<(Team, Vec2, f32, Fervor)> = monks
        .iter()
        .map(|(team, at, blessing, fervor)| {
            (*team, at.translation.truncate(), blessing.radius, *fervor)
        })
        .collect();
    if blessers.is_empty() {
        return;
    }
    for (team, transform, mut cooldown) in &mut troops {
        let cadence = fervor_cadence(transform.translation.truncate(), *team, &blessers);
        if cooldown.0 > 0.0 && cadence > 0.0 {
            cooldown.0 = hastened(cooldown.0, cadence, time.delta_secs());
        }
    }
}

type Purger<'a> = (&'a Team, &'a AreaHeal, &'a Purge, Option<&'a TroopRank>);

fn purge_around_heals(
    mut commands: Commands,
    balance: Res<Balance>,
    healing: Res<TroopHealing>,
    mut heals: MessageReader<Healed>,
    healers: Query<Purger>,
    attackers: Attackers,
    mut foes: Query<(Entity, &Team, &Transform, Defenses), With<Unit>>,
    mut ledger: HitLedger,
) {
    for heal in heals.read() {
        let Ok((team, area, purge, rank)) = healers.get(heal.healer) else {
            continue;
        };
        let healed = balance.monk_heal * area.fraction * rank_healing(rank);
        let damage = healing.of(*team).received(healed) * purge.0;
        for (foe, other, transform, mut defenses) in &mut foes {
            let inside = in_range(heal.to, transform.translation.truncate(), area.radius);
            if !inside || !are_enemies(*team, *other) || defenses.health.is_dead() {
                continue;
            }
            defenses.suffer(foe, attackers.strike(heal.healer, damage), &mut ledger);
            commands.entity(foe).insert(LastAttacker(heal.healer));
        }
    }
}

type Mourned<'a> = (
    &'a Health,
    &'a Transform,
    &'a RelicBearer,
    Option<&'a TroopRank>,
);

fn drop_relics(mut commands: Commands, balance: Res<Balance>, monks: Query<Mourned>) {
    let doctrines = &balance.board.doctrines.monastery;
    for (health, transform, bearer, rank) in &monks {
        if health.is_dead() {
            commands.spawn((
                Name::new("FallenRelic"),
                FallenRelic {
                    remaining: bearer.secs,
                    heal_per_sec: doctrines.relic_heal_per_sec * rank_healing(rank),
                    radius: doctrines.relic_radius,
                },
                Transform::from_translation(transform.translation.truncate().extend(0.0)),
            ));
        }
    }
}

fn shine_relics(
    mut commands: Commands,
    time: Res<Time>,
    healing: Res<TroopHealing>,
    mut relics: Query<(Entity, &Transform, &mut FallenRelic)>,
    mut troops: Query<(&Team, &Transform, &mut Health, &mut Shield), With<Unit>>,
) {
    let dt = time.delta_secs();
    let healing = healing.from_monks();
    for (entity, at, mut relic) in &mut relics {
        let center = at.translation.truncate();
        let amount = relic.heal_per_sec * dt.min(relic.remaining);
        for (team, transform, mut health, mut shield) in &mut troops {
            let near = in_range(center, transform.translation.truncate(), relic.radius);
            if *team == Team::Player && near && healing.reaches(*health, *shield) {
                healing.mend(&mut health, &mut shield, amount);
            }
        }
        relic.remaining -= dt;
        if relic.remaining <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}

fn clear_relics(mut commands: Commands, relics: Query<Entity, With<FallenRelic>>) {
    for relic in &relics {
        commands.entity(relic).despawn();
    }
}

pub fn most_wounded(
    count: usize,
    allies: impl IntoIterator<Item = (Entity, Health)>,
) -> Vec<Entity> {
    let mut wounded: Vec<(Entity, Health)> = allies
        .into_iter()
        .filter(|(_, health)| health.is_wounded() && !health.is_dead())
        .collect();
    wounded.sort_by(|a, b| {
        a.1.fraction()
            .total_cmp(&b.1.fraction())
            .then(a.0.cmp(&b.0))
    });
    wounded.truncate(count);
    wounded.into_iter().map(|(entity, _)| entity).collect()
}

type Allies<'a> = (Entity, &'a Team, &'a mut Health, &'a mut Shield);

fn offer_lives(
    healing: Res<TroopHealing>,
    monks: Query<(Entity, &Offering)>,
    mut troops: Query<Allies, (With<Unit>, Without<Gasping>)>,
) {
    if healing.from_monks().is_halted() {
        return;
    }
    for (monk, offering) in &monks {
        let spent = troops.get(monk).is_ok_and(|(_, _, health, _)| {
            !health.is_dead() && health.fraction() < offering.threshold
        });
        if !spent {
            continue;
        }
        let allies = troops
            .iter()
            .filter(|(ally, team, ..)| *ally != monk && **team == Team::Player)
            .map(|(ally, _, health, _)| (ally, *health));
        let patients = most_wounded(offering.patients, allies);
        if patients.is_empty() {
            continue;
        }
        for patient in patients {
            if let Ok((_, _, mut health, mut shield)) = troops.get_mut(patient) {
                let missing = health.max - health.current;
                healing.mend(&mut health, &mut shield, missing);
            }
        }
        if let Ok((_, _, mut health, _)) = troops.get_mut(monk) {
            health.current = 0.0;
        }
    }
}

const GLOW_PATH: &str = "tiny_swords/Units/Blue Units/Monk/Heal_Effect.png";
const GLOW_FRAME: u32 = 192;
const GLOW_FRAMES: usize = 11;
const GLOW_FPS: f32 = 9.0;
const GLOW_CONTENT: f32 = 128.0;
const GLOW_COLOR: Color = Color::srgba(1.0, 0.9, 0.55, 0.6);
const RELIC_PATH: &str = "tiny_swords/Terrain/Resources/Gold/Gold Resource/Gold_Resource.png";
const RELIC_SIZE: f32 = 176.0;

fn light_relics(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    relics: Query<(Entity, &FallenRelic, &Transform), Added<FallenRelic>>,
) {
    for (entity, relic, transform) in &relics {
        let sheet = Sheet::load(
            &asset_server,
            &mut layouts,
            GLOW_PATH,
            UVec2::splat(GLOW_FRAME),
            GLOW_FRAMES,
        );
        let mut glow = sheet.sprite(0);
        glow.color = GLOW_COLOR;
        let z = y_sort_z(transform.translation.y);
        commands
            .entity(entity)
            .insert(Visibility::default())
            .with_children(|parent| {
                parent.spawn((
                    glow,
                    sheet.animation(GLOW_FPS),
                    Transform::from_xyz(0.0, 0.0, z)
                        .with_scale(Vec3::splat(2.0 * relic.radius / GLOW_CONTENT)),
                ));
                parent.spawn((
                    Sprite {
                        image: asset_server.load(RELIC_PATH),
                        custom_size: Some(Vec2::splat(RELIC_SIZE)),
                        ..default()
                    },
                    Transform::from_xyz(0.0, 0.0, z + 0.01),
                ));
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::doctrine_drill::{
        LOT, drill, drill_battle, drill_with, following, idle_foe, left_with, lost, recruit,
        sturdy_foe, tire, undecided,
    };
    use crate::cards::decrees::{Decree, Decrees};
    use crate::core::sim::Sim;
    use crate::rounds::traits::{WaveTrait, WaveTraits};
    use crate::rounds::waves::EnemySpec;
    use crate::units::UnitKind;
    use crate::units::combat::UnitDied;
    use crate::units::kills::{EnemyKilled, KillCredit};
    use bevy::ecs::message::Messages;

    const MONK: IVec2 = IVec2::new(10, 10);
    const PATIENT: IVec2 = IVec2::new(11, 10);

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < a.abs().max(1.0) * 1e-2
    }

    fn patient(sim: &mut Sim, kind: UnitKind, tile: IVec2, current: f32) -> Entity {
        let troop = sim.spawn_player(kind, tile);
        sim.edit::<Health>(troop, |health| {
            *health = Health {
                current,
                max: 1000.0,
            };
        });
        troop
    }

    fn area_amount(sim: &Sim) -> f32 {
        let balance = sim.resource::<Balance>();
        let specializations = &balance.constructions.specializations;
        balance.monk_heal * specializations.area_heal_fraction
    }

    fn healed_once(sim: &mut Sim, patient: Entity) {
        let before = sim.get::<Health>(patient).current;
        assert!(sim.run_until(3.0, |sim| sim.get::<Health>(patient).current > before));
    }

    #[test]
    fn the_purge_wounds_the_enemies_inside_the_area_heal() {
        for (apex, factor) in [(false, 1.0), (true, 2.0)] {
            let mut sim = drill(following(Doctrine::Purge, apex));
            let monk = recruit(&mut sim, UnitKind::Monk, MONK);
            let ally = patient(&mut sim, UnitKind::Archer, PATIENT, 500.0);
            let foe = sturdy_foe(&mut sim, IVec2::new(12, 10));
            let far = sturdy_foe(&mut sim, IVec2::new(16, 10));
            sim.world_mut()
                .entity_mut(ally)
                .insert(crate::units::combat::DamageScale(0.0));
            healed_once(&mut sim, ally);
            let healing = sim.get::<TroopRank>(monk).healing;
            let expected = area_amount(&sim) * healing * factor;
            assert!(close(lost(&sim, foe), expected), "{}", lost(&sim, foe));
            assert_eq!(lost(&sim, far), 0.0);
        }
    }

    #[test]
    fn who_falls_to_the_purge_is_a_kill_of_the_monastery() {
        let mut sim = drill(following(Doctrine::Purge, false));
        recruit(&mut sim, UnitKind::Monk, MONK);
        patient(&mut sim, UnitKind::Monk, PATIENT, 500.0);
        let foe = sturdy_foe(&mut sim, IVec2::new(12, 10));
        left_with(&mut sim, foe, 1.0);
        let mut credits = Vec::new();
        let mut cursor = sim.world().resource::<Messages<EnemyKilled>>().get_cursor();
        sim.run_until(3.0, |sim| {
            let messages = sim.world().resource::<Messages<EnemyKilled>>();
            credits.extend(cursor.read(messages).map(|kill| kill.credit));
            !credits.is_empty()
        });
        assert_eq!(credits, vec![KillCredit::Squad(LOT)]);
    }

    #[test]
    fn the_vigil_hastens_the_healed_and_a_new_heal_only_renews_it() {
        for (apex, cadence) in [(false, 0.1), (true, 0.25)] {
            let mut sim = drill(following(Doctrine::Vigil, apex));
            recruit(&mut sim, UnitKind::Monk, MONK);
            let ally = patient(&mut sim, UnitKind::Warrior, PATIENT, 100.0);
            let near = patient(&mut sim, UnitKind::Warrior, IVec2::new(11, 11), 200.0);
            healed_once(&mut sim, ally);
            for troop in [ally, near] {
                assert!(close(sim.get::<Watched>(troop).cadence, cadence));
            }
            sim.run_secs(2.5);
            let watched = sim.get::<Watched>(ally);
            assert!(close(watched.cadence, cadence) && watched.remaining <= 3.0);
        }
        let mut sim = drill(following(Doctrine::Vigil, false));
        let troop = sim.spawn_player(UnitKind::Warrior, PATIENT);
        sim.world_mut().entity_mut(troop).insert((
            Watched {
                cadence: 1.0,
                remaining: 0.5,
            },
            AttackCooldown(1.0),
        ));
        sim.run_secs(0.25);
        assert!((sim.get::<AttackCooldown>(troop).0 - 0.5).abs() < 0.05);
        sim.run_secs(0.5);
        assert!(!sim.has::<Watched>(troop));
    }

    fn blessed_cooldown(construction: crate::board::Construction, tile: IVec2) -> f32 {
        let mut sim = drill(construction);
        recruit(&mut sim, UnitKind::Monk, MONK);
        let troop = sim.spawn_player(UnitKind::Warrior, tile);
        sim.step();
        sim.world_mut()
            .entity_mut(troop)
            .insert(AttackCooldown(2.0));
        sim.run_secs(1.0);
        2.0 - sim.get::<AttackCooldown>(troop).0
    }

    #[test]
    fn the_fervor_makes_the_blessing_hasten_too() {
        let base = following(Doctrine::Fervor, false);
        assert!(close(blessed_cooldown(undecided(base), PATIENT), 1.0));
        assert!(close(blessed_cooldown(base, PATIENT), 1.3));
        let apex = following(Doctrine::Fervor, true);
        assert!(close(blessed_cooldown(apex, PATIENT), 1.6));
        assert!(close(blessed_cooldown(apex, IVec2::new(16, 10)), 1.0));
    }

    fn blessed(apex: Option<bool>, tile: IVec2) -> bool {
        let base = following(Doctrine::Unction, apex.unwrap_or(false));
        let mut sim = drill(match apex {
            Some(_) => base,
            None => undecided(base),
        });
        recruit(&mut sim, UnitKind::Monk, MONK);
        let troop = sim.spawn_player(UnitKind::Warrior, tile);
        sim.world_mut()
            .entity_mut(troop)
            .insert((TroopRank::default(), crate::units::combat::DamageScale(1.0)));
        sim.step();
        sim.step();
        sim.get::<crate::units::combat::DamageScale>(troop).0 > 1.01
    }

    #[test]
    fn the_unction_doubles_the_reach_and_then_covers_every_troop() {
        let (within, beyond) = (IVec2::new(15, 10), IVec2::new(22, 10));
        assert!(!blessed(None, within));
        assert!(blessed(Some(false), within));
        assert!(!blessed(Some(false), beyond));
        assert!(blessed(Some(true), beyond));
    }

    #[test]
    fn a_fallen_monk_leaves_a_relic_that_heals_around_for_a_while() {
        for (apex, secs) in [(false, 5.0), (true, 10.0)] {
            let mut sim = drill_with(following(Doctrine::FallenRelic, apex), |balance| {
                balance.constructions.specializations.reliquary_heal = 0.0;
            });
            let monk = recruit(&mut sim, UnitKind::Monk, MONK);
            sim.step();
            let near = patient(&mut sim, UnitKind::Warrior, PATIENT, 100.0);
            let far = patient(&mut sim, UnitKind::Warrior, IVec2::new(16, 10), 100.0);
            left_with(&mut sim, monk, 0.0);
            sim.step();
            let start = sim.get::<Health>(near).current;
            assert_eq!(sim.count::<FallenRelic>(), 1);
            sim.run_secs(secs - 0.2);
            assert_eq!(sim.count::<FallenRelic>(), 1);
            sim.run_secs(0.5);
            assert_eq!(sim.count::<FallenRelic>(), 0);
            let relic = sim.resource::<Balance>().board.doctrines.monastery;
            let level = following(Doctrine::FallenRelic, apex).level;
            let rank =
                crate::board::levels::troop_rank(level, &sim.resource::<Balance>().constructions);
            let healed = sim.get::<Health>(near).current - start;
            assert!(
                close(healed, relic.relic_heal_per_sec * rank.healing * secs),
                "{healed}"
            );
            assert_eq!(sim.get::<Health>(far).current, 100.0);
        }
    }

    #[test]
    fn the_offering_heals_the_most_wounded_and_counts_as_a_death() {
        for (apex, healed) in [(false, 1), (true, 2)] {
            let mut sim = drill(following(Doctrine::Offering, apex));
            let monk = recruit(&mut sim, UnitKind::Monk, MONK);
            sim.step();
            let allies = [100.0, 300.0, 600.0]
                .into_iter()
                .zip(0..)
                .map(|(current, row)| {
                    let tile = IVec2::new(20, 4 + 2 * row);
                    patient(&mut sim, UnitKind::Warrior, tile, current)
                })
                .collect::<Vec<_>>();
            let full = sim.get::<Health>(monk).max;
            left_with(&mut sim, monk, full * 0.24);
            let mut cursor = sim.world().resource::<Messages<UnitDied>>().get_cursor();
            sim.step();
            let deaths = sim.world().resource::<Messages<UnitDied>>();
            let died = cursor.read(deaths).any(|death| death.entity == monk);
            assert!(died && !sim.is_alive(monk));
            let whole = allies
                .iter()
                .filter(|ally| !sim.get::<Health>(**ally).is_wounded())
                .count();
            assert_eq!(whole, healed);
            assert!(!sim.get::<Health>(allies[0]).is_wounded());
        }
    }

    #[test]
    fn a_monk_without_anyone_to_save_keeps_living() {
        let mut sim = drill(following(Doctrine::Offering, false));
        let monk = recruit(&mut sim, UnitKind::Monk, MONK);
        sim.step();
        left_with(&mut sim, monk, 1.0);
        sim.run_secs(0.5);
        assert!(sim.is_alive(monk));
    }

    #[test]
    fn the_offering_sets_off_the_martyrs() {
        let mut sim = drill(following(Doctrine::Offering, false));
        sim.world_mut()
            .insert_resource(Decrees::with(&[Decree::Martyrs]));
        let monk = recruit(&mut sim, UnitKind::Monk, MONK);
        sim.step();
        let saved = patient(&mut sim, UnitKind::Warrior, PATIENT, 10.0);
        let near = patient(&mut sim, UnitKind::Warrior, IVec2::new(10, 11), 500.0);
        left_with(&mut sim, monk, 1.0);
        sim.run_secs(0.3);
        assert!(!sim.get::<Health>(saved).is_wounded());
        assert!(sim.get::<Health>(near).current > 500.0);
    }

    fn relic_healing(edit: impl FnOnce(&mut Sim)) -> f32 {
        let mut sim = drill(following(Doctrine::FallenRelic, false));
        sim.world_mut().spawn((
            FallenRelic {
                remaining: 5.0,
                heal_per_sec: 100.0,
                radius: 100.0,
            },
            Transform::from_translation(crate::core::grid::tile_center(PATIENT).extend(0.0)),
        ));
        let troop = patient(&mut sim, UnitKind::Warrior, PATIENT, 500.0);
        edit(&mut sim);
        sim.step();
        let start = sim.get::<Health>(troop).current;
        sim.run_secs(0.5);
        sim.get::<Health>(troop).current - start
    }

    #[test]
    fn the_healing_of_the_relic_follows_the_rules_of_healing() {
        let whole = relic_healing(|_| {});
        let profaned = relic_healing(|sim| {
            let foe = idle_foe(sim, UnitKind::Warrior, IVec2::new(28, 2));
            sim.world_mut()
                .entity_mut(foe)
                .insert(WaveTraits::one(WaveTrait::Profane));
        });
        assert!(close(whole, 50.0) && close(profaned, 25.0), "{profaned}");
        let halted = relic_healing(|sim| {
            sim.world_mut().resource_mut::<TroopHealing>().exhausted = true;
        });
        assert_eq!(halted, 0.0);
    }

    #[test]
    fn exhaustion_stops_the_offering_and_the_relics() {
        let wave = [EnemySpec::regular(UnitKind::Monk); 2];
        let mut sim = drill_battle(following(Doctrine::Offering, false), &wave);
        tire(&mut sim);
        sim.step();
        let monks: Vec<Entity> = sim
            .world_mut()
            .query_filtered::<Entity, With<Offering>>()
            .iter(sim.world())
            .collect();
        let wounded = patient(&mut sim, UnitKind::Warrior, PATIENT, 500.0);
        left_with(&mut sim, monks[0], 5.0);
        sim.step();
        assert!(sim.is_alive(monks[0]));
        assert!(sim.get::<Health>(wounded).current <= 500.0);
    }
}
