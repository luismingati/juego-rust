use bevy::prelude::*;

use crate::cards::CardId;
use crate::cards::power_force::power_values;
use crate::cards::powers::aftermath::PowerAftermath;
use crate::cards::powers::casting::{PowerTargets, Struck, damage_enemies_in_area, suffer_power};
use crate::cards::powers::marks::{Mark, MarkTexts};
use crate::cards::powers::wildfire::{FIRE_TICK_SECS, FireClock, burn_wildfires};
use crate::cards::powers::{Cast, CastField, remaining_after};
use crate::core::balance::Balance;
use crate::game::GameSet;
use crate::units::Team;
use crate::units::burning::{Burning, kindle};
use crate::units::damage::HitLedger;

pub const MARKS: Option<MarkTexts> = Some([
    "Área 50% maior",
    "Deixa alvos em chamas",
    "Outra chuva cai 1 s depois",
]);

const WIDER_AREA: f32 = 1.5;
const SECOND_RAIN_DELAY_SECS: f32 = 1.0;
const FLAMES_STRENGTH: f32 = 1.0;

pub struct ArrowRainPlugin;

impl Plugin for ArrowRainPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<RainFell>().add_systems(
            FixedUpdate,
            (drop_second_rains, burn_under_arrow_flames)
                .chain()
                .in_set(GameSet::Combat)
                .after(burn_wildfires),
        );
    }
}

pub fn area_growth(copies: u32) -> f32 {
    if Mark::Fifth.reached(copies) {
        WIDER_AREA
    } else {
        1.0
    }
}

#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct RainFell {
    pub center: Vec2,
    pub radius: f32,
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct ArrowFlames {
    pub damage_per_sec: f32,
    clock: FireClock,
}

impl ArrowFlames {
    fn new(damage_per_sec: f32) -> Self {
        Self {
            damage_per_sec,
            clock: FireClock::default(),
        }
    }

    fn burn(&mut self, dt: f32) -> Option<f32> {
        self.clock
            .ticks(dt)
            .then_some(self.damage_per_sec * FIRE_TICK_SECS)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Rain {
    center: Vec2,
    radius: f32,
    damage: f32,
    flames_per_sec: Option<f32>,
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
#[require(PowerAftermath)]
struct SecondRain {
    rain: Rain,
    remaining: f32,
}

pub fn cast(cast: &Cast, field: &mut CastField) {
    let scaling = &field.balance.cards.powers;
    let rain = Rain {
        center: cast.center(),
        radius: cast.radius(),
        damage: cast.values.amount,
        flames_per_sec: cast
            .reached(Mark::Tenth)
            .then(|| power_values(CardId::Wildfire, cast.blow, FLAMES_STRENGTH, scaling).amount),
    };
    let struck = field.damage_enemies(rain.center, rain.radius, rain.damage);
    settle(&mut field.commands, &field.balance, &rain, &struck);
    if cast.reached(Mark::Twentieth) {
        field.commands.spawn((
            Name::new("SecondRain"),
            SecondRain {
                rain,
                remaining: SECOND_RAIN_DELAY_SECS,
            },
        ));
    }
}

fn settle(commands: &mut Commands, balance: &Balance, rain: &Rain, struck: &[Struck]) {
    if let Some(damage) = rain.flames_per_sec {
        for hit in struck {
            let mut enemy = commands.entity(hit.enemy);
            kindle(&mut enemy, balance.burning.mark());
            enemy
                .entry::<ArrowFlames>()
                .and_modify(move |mut flames| flames.damage_per_sec = damage)
                .or_insert(ArrowFlames::new(damage));
        }
    }
    commands.write_message(RainFell {
        center: rain.center,
        radius: rain.radius,
    });
}

fn drop_second_rains(
    mut commands: Commands,
    balance: Res<Balance>,
    time: Res<Time>,
    mut pending: Query<(Entity, &mut SecondRain)>,
    mut units: PowerTargets,
    mut ledger: HitLedger,
) {
    for (entity, mut second) in &mut pending {
        second.remaining = remaining_after(second.remaining, time.delta_secs());
        if second.remaining > 0.0 {
            continue;
        }
        let rain = second.rain;
        let struck = damage_enemies_in_area(
            &mut commands,
            &mut units,
            &mut ledger,
            rain.center,
            rain.radius,
            rain.damage,
        );
        settle(&mut commands, &balance, &rain, &struck);
        commands.entity(entity).despawn();
    }
}

fn burn_under_arrow_flames(
    mut commands: Commands,
    time: Res<Time>,
    mut marked: Query<(Entity, &mut ArrowFlames, Has<Burning>)>,
    mut units: PowerTargets,
    mut ledger: HitLedger,
) {
    for (enemy, mut flames, burning) in &mut marked {
        if !burning {
            commands.entity(enemy).remove::<ArrowFlames>();
            continue;
        }
        let Some(burn) = flames.burn(time.delta_secs()) else {
            continue;
        };
        let Ok((_, team, _, mut defenses)) = units.get_mut(enemy) else {
            continue;
        };
        if *team == Team::Enemy {
            suffer_power(&mut commands, enemy, &mut defenses, burn, &mut ledger);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::Construction;
    use crate::board::doctrine_drill::{drill, following, sturdy_foe};
    use crate::board::doctrines::Doctrine;
    use crate::board::legendaries::InfernoBrand;
    use crate::cards::CardId;
    use crate::cards::effects::PlayerCards;
    use crate::cards::fusions::Fusion;
    use crate::cards::powers::aftermath::PowerAftermath;
    use crate::cards::powers::drill::{holding, missing_health, sturdy, use_power};
    use crate::cards::powers::wildfire::Flames;
    use crate::cards::powers::{PowerCharges, Wildfire};
    use crate::cards::seals::{Card, Seal};
    use crate::core::grid::tile_center;
    use crate::core::sim::Sim;
    use crate::rounds::embargo_drill::{planning_on, start_battle, win_battle};
    use crate::units::UnitKind;
    use crate::units::burning::Burning;
    use crate::units::damage::Vulnerability;

    const TILE: IVec2 = IVec2::new(12, 8);
    const TWIN: Card = Card::sealed(CardId::ArrowRain, Seal::Twin);

    fn foe(sim: &mut Sim, tile: IVec2) -> Entity {
        let foe = sim.spawn_enemy(UnitKind::Warrior, tile);
        sturdy(sim, foe);
        foe
    }

    fn rain(sim: &mut Sim) {
        use_power(sim, 0, Some(tile_center(TILE)));
    }

    fn rained_on(power: impl Into<Card>, copies: u32, tile: IVec2, secs: f32) -> f32 {
        let mut sim = holding(power, copies);
        let foe = foe(&mut sim, tile);
        rain(&mut sim);
        sim.run_secs(secs);
        missing_health(&sim, foe)
    }

    fn near(found: f32, expected: f32) -> bool {
        (found - expected).abs() < 1.0
    }

    #[test]
    fn with_five_copies_the_rain_reaches_farther() {
        let edge = TILE + IVec2::new(2, 0);
        let away = tile_center(edge).distance(tile_center(TILE));
        assert!(away > 96.0 && away < 144.0, "{away}");
        assert_eq!(rained_on(CardId::ArrowRain, 4, edge, 0.0), 0.0);
        assert!(near(rained_on(CardId::ArrowRain, 5, edge, 0.0), 40.0));
        let beyond = TILE + IVec2::new(3, 0);
        assert_eq!(rained_on(CardId::ArrowRain, 5, beyond, 0.0), 0.0);
    }

    #[test]
    fn with_ten_copies_whoever_is_hit_burns_like_in_a_wildfire_of_one_copy() {
        for (copies, burns, total) in [(9, false, 72.0), (10, true, 80.0 + 60.0)] {
            let mut sim = holding(CardId::ArrowRain, copies);
            let foe = foe(&mut sim, TILE);
            rain(&mut sim);
            assert_eq!(sim.has::<Burning>(foe), burns, "{copies}");
            sim.run_secs(8.0);
            assert!(!sim.has::<Burning>(foe));
            let lost = missing_health(&sim, foe);
            assert!(near(lost, total), "{copies}: {lost}");
        }
    }

    #[test]
    fn the_flames_bite_twice_a_second_so_the_fire_shows_between_the_blows() {
        let mut sim = holding(CardId::ArrowRain, 10);
        let foe = foe(&mut sim, TILE);
        rain(&mut sim);
        let mut wounds = Vec::new();
        let mut seen = missing_health(&sim, foe);
        for _ in 0..64 {
            sim.step();
            let now = missing_health(&sim, foe);
            if now > seen {
                wounds.push(now - seen);
            }
            seen = now;
        }
        assert_eq!(wounds.len(), 2, "{wounds:?}");
        assert!(wounds.iter().all(|wound| (wound - 7.5).abs() < 0.05));
    }

    #[test]
    fn new_flames_renew_the_time_and_add_no_damage() {
        let mut sim = holding(CardId::ArrowRain, 10);
        let foe = foe(&mut sim, TILE);
        rain(&mut sim);
        sim.run_secs(2.0);
        rain(&mut sim);
        sim.run_secs(8.0);
        let lost = missing_health(&sim, foe);
        assert!(near(lost, 2.0 * 80.0 + 6.0 * 15.0), "{lost}");
    }

    #[test]
    fn with_twenty_copies_the_same_rain_falls_again_a_second_later_for_free() {
        let hit_later = |copies| {
            let mut sim = holding(CardId::ArrowRain, copies);
            rain(&mut sim);
            sim.run_secs(0.9);
            let edge = foe(&mut sim, TILE + IVec2::new(2, 0));
            assert_eq!(missing_health(&sim, edge), 0.0);
            sim.run_secs(0.15);
            let cards = sim.resource::<PlayerCards>().collection;
            let left = sim.resource::<PowerCharges>().remaining(&cards, 0);
            assert_eq!(left, 4);
            let lost = missing_health(&sim, edge);
            sim.run_secs(3.0);
            (lost, sim.has::<Burning>(edge))
        };
        let (lost, _) = hit_later(19);
        assert_eq!(lost, 0.0);
        let (lost, burning) = hit_later(20);
        assert!((lost - 160.0).abs() < 2.5, "{lost}");
        assert!(burning);
    }

    #[test]
    fn a_twin_reaches_each_mark_with_half_of_the_purchases() {
        let edge = TILE + IVec2::new(2, 0);
        assert_eq!(rained_on(TWIN, 2, edge, 0.0), 0.0);
        assert!(rained_on(TWIN, 3, edge, 0.0) > 0.0);
        for (copies, burns) in [(4, false), (5, true)] {
            let mut sim = holding(TWIN, copies);
            let foe = foe(&mut sim, TILE);
            rain(&mut sim);
            assert_eq!(sim.has::<Burning>(foe), burns, "{copies}");
        }
        assert!(rained_on(TWIN, 9, TILE, 1.5) < 160.0 + 30.0);
        assert!(rained_on(TWIN, 10, TILE, 1.5) > 320.0);
    }

    #[test]
    fn what_is_pending_when_the_battle_ends_never_falls() {
        let mut sim = planning_on(3);
        for _ in 0..20 {
            let mut cards = sim.world_mut().resource_mut::<PlayerCards>();
            cards.collection.take_power(CardId::ArrowRain, 4);
        }
        sim.hold_the_line();
        start_battle(&mut sim);
        rain(&mut sim);
        sim.world_mut().spawn((
            Wildfire {
                radius: 10.0,
                damage_per_sec: 1.0,
                remaining: 1_000.0,
                boss_factor: 1.0,
                flames: Flames::Contained,
            },
            Transform::default(),
        ));
        assert_eq!(sim.count::<PowerAftermath>(), 2);
        win_battle(&mut sim);
        assert_eq!(sim.count::<PowerAftermath>(), 0);
    }

    fn with_flaming_rain(construction: Construction) -> (Sim, Entity) {
        let mut sim = drill(construction);
        for _ in 0..10 {
            let mut cards = sim.world_mut().resource_mut::<PlayerCards>();
            cards.collection.take_power(CardId::ArrowRain, 4);
        }
        let foe = sturdy_foe(&mut sim, TILE);
        rain(&mut sim);
        sim.step();
        sim.step();
        (sim, foe)
    }

    #[test]
    fn the_furnace_and_the_inferno_read_these_flames_but_the_rain_brands_no_one() {
        let furnace = following(Doctrine::Furnace, false);
        let inferno = Construction {
            legendary: Some(Fusion::Inferno),
            ..furnace
        };
        for construction in [furnace, inferno] {
            let (sim, foe) = with_flaming_rain(construction);
            assert_eq!(sim.get::<Vulnerability>(foe), Vulnerability(1.25));
            assert!(!sim.has::<InfernoBrand>(foe));
        }
    }

    #[test]
    fn who_falls_to_the_rain_leaves_an_ember_behind() {
        let mut sim = drill(following(Doctrine::Ember, false));
        for _ in 0..10 {
            let mut cards = sim.world_mut().resource_mut::<PlayerCards>();
            cards.collection.take_power(CardId::ArrowRain, 4);
        }
        let falling = sim.spawn_enemy(UnitKind::Archer, TILE + IVec2::new(2, 0));
        let beside = sturdy_foe(&mut sim, TILE + IVec2::new(3, 0));
        rain(&mut sim);
        sim.run_secs(0.2);
        assert!(!sim.is_alive(falling));
        assert!(sim.has::<Burning>(beside));
    }
}
