use bevy::prelude::*;

use crate::cards::powers::aftermath::PowerAftermath;
use crate::cards::powers::casting::suffer_power;
use crate::cards::powers::marks::{Mark, MarkTexts};
use crate::cards::powers::{Cast, CastField, in_area, remaining_after};
use crate::core::balance::Balance;
use crate::game::GameSet;
use crate::rounds::WaveEnemy;
use crate::units::burning::kindle;
use crate::units::chains::ChainId;
use crate::units::combat::despawn_dead;
use crate::units::damage::{Defenses, HitLedger};
use crate::units::decree_effects::{DeathTrigger, DeathTriggerFired, DeathTriggerQueue};
use crate::units::kills::{Blow, EnemyKilled, KillClaim, credit_kills, kill_credit};
use crate::units::{Team, Unit};

pub const MARKS: Option<MarkTexts> = Some([
    "Dura 10 s",
    "Quem morre nele o espalha",
    "Dobro de dano no Chefe",
]);

pub const FIRE_TICK_SECS: f32 = 0.5;
const LONGER_FIRE: f32 = 2.0;
const BOSS_FACTOR: f32 = 2.0;
const SPREAD_SECS: f32 = 3.0;
const SPREAD_RADIUS_SHARE: f32 = 0.5;

pub struct WildfirePlugin;

impl Plugin for WildfirePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedUpdate, burn_wildfires.in_set(GameSet::Combat))
            .add_systems(
                FixedUpdate,
                (spread_from_the_fallen, fade_wildfires, settle_spread_fires)
                    .chain()
                    .in_set(GameSet::Cleanup)
                    .after(credit_kills)
                    .before(despawn_dead),
            );
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flames {
    Contained,
    Spreading,
    Spread(ChainId),
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[require(PowerAftermath)]
pub struct Wildfire {
    pub radius: f32,
    pub damage_per_sec: f32,
    pub remaining: f32,
    pub boss_factor: f32,
    pub flames: Flames,
}

impl Wildfire {
    fn spread(self, chain: ChainId) -> Self {
        Self {
            radius: self.radius * SPREAD_RADIUS_SHARE,
            remaining: SPREAD_SECS,
            flames: Flames::Spread(chain),
            ..self
        }
    }

    fn renewed_by(self, newer: Self) -> Self {
        Self {
            damage_per_sec: self.damage_per_sec.max(newer.damage_per_sec),
            boss_factor: self.boss_factor.max(newer.boss_factor),
            remaining: newer.remaining,
            ..self
        }
    }

    fn is_spread(&self) -> bool {
        matches!(self.flames, Flames::Spread(_))
    }

    fn bite(&self, boss: bool) -> Bite {
        let factor = if boss { self.boss_factor } else { 1.0 };
        Bite {
            damage: self.damage_per_sec * FIRE_TICK_SECS * factor,
            chain: match self.flames {
                Flames::Spread(chain) => Some(chain),
                Flames::Contained | Flames::Spreading => None,
            },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Bite {
    damage: f32,
    chain: Option<ChainId>,
}

pub fn cast(cast: &Cast, field: &mut CastField) {
    let longer = if cast.reached(Mark::Fifth) {
        LONGER_FIRE
    } else {
        1.0
    };
    field.commands.spawn((
        Name::new("Wildfire"),
        Wildfire {
            radius: cast.radius(),
            damage_per_sec: cast.values.amount,
            remaining: cast.values.duration_secs * longer,
            boss_factor: if cast.reached(Mark::Twentieth) {
                BOSS_FACTOR
            } else {
                1.0
            },
            flames: if cast.reached(Mark::Tenth) {
                Flames::Spreading
            } else {
                Flames::Contained
            },
        },
        Transform::from_translation(cast.center().extend(0.0)),
    ));
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FireClock {
    next_tick: f32,
}

impl Default for FireClock {
    fn default() -> Self {
        Self {
            next_tick: FIRE_TICK_SECS / 2.0,
        }
    }
}

impl FireClock {
    pub fn ticks(&mut self, dt: f32) -> bool {
        self.next_tick -= dt;
        let due = self.next_tick <= 0.0;
        if due {
            self.next_tick += FIRE_TICK_SECS;
        }
        due
    }
}

fn bites(around: &[Wildfire], boss: bool) -> Vec<Bite> {
    let (spread, cast): (Vec<&Wildfire>, Vec<&Wildfire>) =
        around.iter().partition(|fire| fire.is_spread());
    let strongest = spread
        .into_iter()
        .map(|fire| fire.bite(boss))
        .max_by(|a, b| a.damage.total_cmp(&b.damage));
    cast.into_iter()
        .map(|fire| fire.bite(boss))
        .chain(strongest)
        .collect()
}

type Burnable<'a> = (
    Entity,
    &'a Team,
    &'a Transform,
    Defenses,
    Option<&'a WaveEnemy>,
);

pub fn burn_wildfires(
    mut commands: Commands,
    mut clock: Local<FireClock>,
    balance: Res<Balance>,
    time: Res<Time>,
    fires: Query<(&Wildfire, &Transform)>,
    mut units: Query<Burnable, With<Unit>>,
    mut ledger: HitLedger,
) {
    if fires.is_empty() {
        *clock = FireClock::default();
        return;
    }
    let due = clock.ticks(time.delta_secs());
    for (enemy, team, transform, mut defenses, wave) in &mut units {
        if *team != Team::Enemy || defenses.health.is_dead() {
            continue;
        }
        let at = transform.translation.truncate();
        let around = fires_at(at, &fires);
        if around.is_empty() {
            continue;
        }
        kindle(&mut commands.entity(enemy), balance.burning.mark());
        if !due {
            continue;
        }
        let boss = wave.is_some_and(|wave| wave.spec.is_boss());
        for bite in bites(&around, boss) {
            if suffer_power(
                &mut commands,
                enemy,
                &mut defenses,
                bite.damage,
                &mut ledger,
            ) {
                let claim = KillClaim::new(kill_credit(Blow::Power)).linked(bite.chain);
                commands.entity(enemy).insert(claim);
                break;
            }
        }
    }
}

fn fires_at(at: Vec2, fires: &Query<(&Wildfire, &Transform)>) -> Vec<Wildfire> {
    fires
        .iter()
        .filter(|(fire, center)| in_area(center.translation.truncate(), fire.radius, at))
        .map(|(fire, _)| *fire)
        .collect()
}

fn spread_from_the_fallen(
    balance: Res<Balance>,
    mut kills: MessageReader<EnemyKilled>,
    fires: Query<(&Wildfire, &Transform)>,
    mut queue: ResMut<DeathTriggerQueue>,
) {
    for kill in kills.read() {
        let source = fires_at(kill.position, &fires)
            .into_iter()
            .filter(|fire| fire.flames == Flames::Spreading)
            .max_by(|a, b| a.damage_per_sec.total_cmp(&b.damage_per_sec));
        if let Some(source) = source {
            let trigger = DeathTrigger::SpreadFire {
                at: kill.position,
                fire: source.spread(kill.chain),
            };
            queue.push_linked(trigger, Some(kill.chain), &balance.limits);
        }
    }
}

fn fade_wildfires(
    mut commands: Commands,
    time: Res<Time>,
    mut fires: Query<(Entity, &mut Wildfire)>,
) {
    for (entity, mut fire) in &mut fires {
        fire.remaining = remaining_after(fire.remaining, time.delta_secs());
        if fire.remaining <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}

fn settle_spread_fires(
    mut commands: Commands,
    mut fired: MessageReader<DeathTriggerFired>,
    mut fires: Query<(&mut Wildfire, &Transform)>,
) {
    let mut fresh: Vec<(Wildfire, Vec2)> = Vec::new();
    for DeathTriggerFired(trigger) in fired.read() {
        let DeathTrigger::SpreadFire { at, fire } = *trigger else {
            continue;
        };
        let same_spot = |old: &Wildfire, center: Vec2| {
            old.is_spread() && old.remaining > 0.0 && in_area(center, old.radius / 2.0, at)
        };
        let burning = fires
            .iter_mut()
            .find(|(old, center)| same_spot(old, center.translation.truncate()));
        if let Some((mut old, _)) = burning {
            *old = old.renewed_by(fire);
        } else if let Some((old, _)) = fresh.iter_mut().find(|(old, at)| same_spot(old, *at)) {
            *old = old.renewed_by(fire);
        } else {
            fresh.push((fire, at));
        }
    }
    for (fire, at) in fresh {
        commands.spawn((
            Name::new("SpreadFire"),
            fire,
            Transform::from_translation(at.extend(0.0)),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::Construction;
    use crate::board::doctrine_drill::{drill, following, sturdy_foe, wave_foe};
    use crate::board::doctrines::Doctrine;
    use crate::board::legendaries::InfernoBrand;
    use crate::cards::CardId;
    use crate::cards::effects::PlayerCards;
    use crate::cards::fusions::Fusion;
    use crate::cards::powers::drill::{holding, missing_health, sturdy, use_power};
    use crate::core::grid::tile_center;
    use crate::core::sim::Sim;
    use crate::economy::Treasury;
    use crate::meta::loadout::RunLoadout;
    use crate::meta::trials::Trial;
    use crate::rounds::bosses::Boss;
    use crate::rounds::waves::EnemySpec;
    use crate::units::burning::Burning;
    use crate::units::chains::KillChains;
    use crate::units::combat::Health;
    use crate::units::damage::Vulnerability;
    use crate::units::decree_effects::DeathTriggerStats;

    const TILE: IVec2 = IVec2::new(12, 8);

    fn ignite(sim: &mut Sim) {
        use_power(sim, 0, Some(tile_center(TILE)));
    }

    fn near(found: f32, expected: f32) -> bool {
        (found - expected).abs() < 0.5
    }

    fn wounds(sim: &mut Sim, foe: Entity, secs: f32) -> Vec<f32> {
        let mut wounds = Vec::new();
        let mut seen = missing_health(sim, foe);
        for _ in 0..(secs * 64.0) as u32 {
            sim.step();
            let now = missing_health(sim, foe);
            if now > seen {
                wounds.push(now - seen);
            }
            seen = now;
        }
        wounds
    }

    #[test]
    fn the_fire_bites_twice_a_second_and_marks_at_once_whoever_is_in_it() {
        let mut sim = holding(CardId::Wildfire, 1);
        let foe = sturdy_foe(&mut sim, TILE);
        ignite(&mut sim);
        sim.step();
        assert!(sim.has::<Burning>(foe));
        assert_eq!(missing_health(&sim, foe), 0.0);
        let bites = wounds(&mut sim, foe, 6.0);
        assert_eq!(bites.len(), 10, "{bites:?}");
        assert!(bites.iter().all(|bite| (bite - 7.5).abs() < 0.05));
    }

    fn burnt_down(copies: u32) -> f32 {
        let mut sim = holding(CardId::Wildfire, copies);
        let foe = sturdy_foe(&mut sim, TILE);
        ignite(&mut sim);
        sim.run_secs(12.0);
        missing_health(&sim, foe)
    }

    #[test]
    fn with_five_copies_the_fire_lasts_twice_as_long() {
        for (copies, total) in [(1, 75.0), (4, 75.0), (5, 150.0)] {
            let lost = burnt_down(copies);
            assert!(near(lost, total), "{copies}: {lost}");
        }
    }

    fn conqueror(sim: &mut Sim) -> Entity {
        let boss = wave_foe(sim, EnemySpec::boss(Boss::Conqueror), TILE);
        sturdy(sim, boss);
        boss
    }

    #[test]
    fn with_twenty_copies_the_boss_burns_twice_as_much() {
        for (copies, on_foe, on_boss) in [(19, 28.5, 28.5), (20, 30.0, 60.0)] {
            let mut sim = holding(CardId::Wildfire, copies);
            let foe = sturdy_foe(&mut sim, TILE);
            let boss = conqueror(&mut sim);
            ignite(&mut sim);
            sim.run_secs(0.45);
            assert!(near(missing_health(&sim, foe), on_foe), "{copies}");
            assert!(near(missing_health(&sim, boss), on_boss), "{copies}");
        }
    }

    #[test]
    fn under_the_weight_of_gold_no_bite_passes_the_gold_not_even_on_the_boss() {
        let mut sim = holding(CardId::Wildfire, 20);
        sim.world_mut().resource_mut::<RunLoadout>().trial = Some(Trial::GoldWeight);
        sim.world_mut().resource_mut::<Treasury>().gold = 50;
        let foe = sturdy_foe(&mut sim, TILE);
        let boss = conqueror(&mut sim);
        ignite(&mut sim);
        sim.run_secs(0.45);
        assert!(near(missing_health(&sim, foe), 30.0));
        assert!(near(missing_health(&sim, boss), 50.0));
    }

    fn at(sim: &mut Sim, foe: Entity, offset: Vec2) -> Entity {
        let place = tile_center(TILE) + offset;
        sim.edit::<Transform>(foe, |transform| {
            transform.translation = place.extend(transform.translation.z);
        });
        foe
    }

    fn sturdy_at(sim: &mut Sim, x: f32) -> Entity {
        let foe = sturdy_foe(sim, TILE);
        at(sim, foe, Vec2::new(x, 0.0))
    }

    fn doomed_at(sim: &mut Sim, x: f32, y: f32) -> Entity {
        let foe = sturdy_foe(sim, TILE);
        sim.edit::<Health>(foe, |health| *health = Health::full(1.0));
        at(sim, foe, Vec2::new(x, y))
    }

    #[test]
    fn with_ten_copies_who_dies_in_the_fire_spreads_it_for_three_seconds() {
        for (copies, lost) in [(9, 0.0), (10, 90.0)] {
            let mut sim = holding(CardId::Wildfire, copies);
            let doomed = doomed_at(&mut sim, 80.0, 0.0);
            let outside = sturdy_at(&mut sim, 120.0);
            ignite(&mut sim);
            sim.run_secs(1.0);
            assert!(!sim.is_alive(doomed));
            assert_eq!(sim.has::<Burning>(outside), lost > 0.0, "{copies}");
            sim.run_secs(5.0);
            let found = missing_health(&sim, outside);
            assert!(near(found, lost), "{copies}: {found}");
        }
    }

    #[test]
    fn who_dies_outside_the_fire_spreads_nothing() {
        let mut sim = holding(CardId::Wildfire, 10);
        let doomed = sturdy_at(&mut sim, 110.0);
        ignite(&mut sim);
        sim.edit::<Health>(doomed, |health| health.current = 0.0);
        sim.run_secs(0.5);
        assert!(!sim.is_alive(doomed));
        assert_eq!(sim.count::<Wildfire>(), 1);
    }

    #[test]
    fn the_spread_fire_does_not_spread_again_but_its_kills_lengthen_the_chain() {
        let mut sim = holding(CardId::Wildfire, 10);
        doomed_at(&mut sim, 80.0, 0.0);
        let second = doomed_at(&mut sim, 120.0, 0.0);
        let third = sturdy_at(&mut sim, 160.0);
        ignite(&mut sim);
        sim.run_secs(5.0);
        assert!(!sim.is_alive(second));
        assert_eq!(missing_health(&sim, third), 0.0);
        assert_eq!(sim.resource::<KillChains>().longest(), 1);
    }

    #[test]
    fn many_spread_fires_burn_the_same_enemy_only_once() {
        let mut sim = holding(CardId::Wildfire, 10);
        doomed_at(&mut sim, 80.0, 15.0);
        doomed_at(&mut sim, 80.0, -15.0);
        let outside = sturdy_at(&mut sim, 115.0);
        ignite(&mut sim);
        sim.run_secs(1.0);
        assert_eq!(sim.count::<Wildfire>(), 3);
        sim.run_secs(5.0);
        let lost = missing_health(&sim, outside);
        assert!(near(lost, 90.0), "{lost}");
    }

    #[test]
    fn who_dies_where_a_spread_fire_burns_only_renews_it() {
        let mut sim = holding(CardId::Wildfire, 10);
        doomed_at(&mut sim, 80.0, 0.0);
        let late = sturdy_at(&mut sim, 85.0);
        let outside = sturdy_at(&mut sim, 120.0);
        ignite(&mut sim);
        sim.run_secs(1.25);
        at(&mut sim, late, Vec2::new(85.0, 0.0));
        sim.edit::<Health>(late, |health| health.current = 0.0);
        sim.run_secs(0.5);
        assert_eq!(sim.count::<Wildfire>(), 2);
        sim.run_secs(5.0);
        let lost = missing_health(&sim, outside);
        assert!(near(lost, 120.0), "{lost}");
    }

    #[test]
    fn the_fires_spread_within_the_cap_of_reactions_per_step() {
        let mut sim = holding(CardId::Wildfire, 10);
        let mut balance = sim.world_mut().resource_mut::<Balance>();
        balance.limits.max_death_triggers_per_step = 2;
        for n in 0..10 {
            doomed_at(&mut sim, 16.0 * n as f32 - 72.0, 0.0);
        }
        ignite(&mut sim);
        sim.run_secs(1.0);
        let stats = sim.resource::<DeathTriggerStats>();
        assert_eq!((stats.fired, stats.peak_per_step), (10, 2));
    }

    fn with_wildfire(doctrine: Doctrine, legendary: Option<Fusion>) -> Sim {
        let mut sim = drill(Construction {
            legendary,
            ..following(doctrine, false)
        });
        for _ in 0..10 {
            let mut cards = sim.world_mut().resource_mut::<PlayerCards>();
            cards.collection.take_power(CardId::Wildfire, 4);
        }
        sim
    }

    #[test]
    fn furnace_inferno_ember_and_fuse_read_the_flames_of_the_fire_and_of_the_spread() {
        for legendary in [None, Some(Fusion::Inferno)] {
            let mut sim = with_wildfire(Doctrine::Furnace, legendary);
            let foe = sturdy_foe(&mut sim, TILE);
            doomed_at(&mut sim, 80.0, 0.0);
            let outside = sturdy_at(&mut sim, 120.0);
            ignite(&mut sim);
            sim.run_secs(1.0);
            for unit in [foe, outside] {
                assert_eq!(sim.get::<Vulnerability>(unit), Vulnerability(1.25));
                assert!(!sim.has::<InfernoBrand>(unit));
            }
        }
        for doctrine in [Doctrine::Ember, Doctrine::Fuse] {
            let mut sim = with_wildfire(doctrine, None);
            doomed_at(&mut sim, 0.0, 0.0);
            ignite(&mut sim);
            sim.run_secs(1.0);
            assert_eq!(sim.resource::<DeathTriggerStats>().fired, 2, "{doctrine:?}");
        }
    }
}
