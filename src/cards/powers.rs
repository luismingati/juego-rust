use bevy::prelude::*;

use crate::board::reference_blow::ReferenceBlow;
use crate::cards::decrees::Decrees;
use crate::cards::effects::PlayerCards;
use crate::cards::gates::CardOrders;
use crate::cards::hand::Hand;
use crate::cards::power_force::{healed_by_power, power_values};
use crate::cards::run_rules::Checkout;
use crate::cards::seals::{Card, Landing};
use crate::cards::{CardCollection, CardId, CardType, EffectValues, catalog, validate_replacement};
use crate::core::balance::{Balance, CardBalance};
use crate::core::rng::GameRng;
use crate::game::GameSet;
use crate::meta::loadout::RunLoadout;
use crate::meta::omens::Omen;
use crate::rounds::embargo::{Embargo, TodaysEmbargo};
use crate::rounds::run_effects::{RunEffect, RunEffects};
use crate::rounds::{PlanningStarted, RunPhase};
use crate::units::burning::{Burning, kindle};
use crate::units::damage::{Defenses, Hit, HitLedger};
use crate::units::exhaustion::Exhaustion;
use crate::units::kills::{Blow, KillClaim, kill_credit, slain};
use crate::units::troops::TroopHealing;
use crate::units::{Team, Unit};

pub struct PowersPlugin;

impl Plugin for PowersPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PowerCharges>()
            .init_resource::<StormClock>()
            .add_message::<UsePower>()
            .add_message::<RechargePowers>()
            .add_message::<PowerUsed>()
            .add_message::<ReplacePower>()
            .add_systems(
                FixedUpdate,
                (
                    recharge_on_planning,
                    recharge_powers,
                    weather_the_storm.run_if(in_state(RunPhase::Battle)),
                    use_powers.run_if(powers_usable),
                )
                    .chain()
                    .in_set(GameSet::Orders),
            )
            .add_systems(
                FixedUpdate,
                replace_powers
                    .in_set(GameSet::Orders)
                    .run_if(in_state(RunPhase::Planning)),
            )
            .add_systems(
                FixedUpdate,
                dock_powers
                    .in_set(GameSet::Economy)
                    .run_if(resource_changed::<RunEffects>),
            )
            .add_systems(FixedUpdate, tick_war_cry.in_set(GameSet::Economy))
            .add_systems(FixedUpdate, burn_wildfires.in_set(GameSet::Combat));
    }
}

#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct UsePower {
    pub slot: usize,
    pub target: Option<Vec2>,
}

#[derive(Message, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RechargePowers;

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReplacePower {
    pub slot_in_hand: usize,
    pub discard: usize,
}

pub fn powers_usable(phase: Res<State<RunPhase>>) -> bool {
    matches!(phase.get(), RunPhase::Battle | RunPhase::Sandbox)
}

fn recharge_on_planning(
    mut started: MessageReader<PlanningStarted>,
    mut recharges: MessageWriter<RechargePowers>,
) {
    if started.read().count() > 0 {
        recharges.write(RechargePowers);
    }
}

#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct PowerUsed {
    pub card: CardId,
    pub target: Option<Vec2>,
}

#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct PowerCharges {
    spent: Vec<(CardId, u32)>,
    pub docked: u32,
}

impl PowerCharges {
    pub fn spent_on(&self, slot: usize, card: CardId) -> u32 {
        match self.spent.get(slot) {
            Some((spent_card, count)) if *spent_card == card => *count,
            _ => 0,
        }
    }

    pub fn remaining(&self, collection: &CardCollection, slot: usize) -> u32 {
        collection.powers().get(slot).map_or(0, |power| {
            collection
                .uses_per_battle(slot)
                .saturating_sub(self.docked)
                .saturating_sub(self.spent_on(slot, power.card))
        })
    }

    pub fn spend(&mut self, collection: &CardCollection, slot: usize) -> Option<CardId> {
        let power = collection.powers().get(slot)?;
        if self.remaining(collection, slot) == 0 {
            return None;
        }
        let spent = self.spent_on(slot, power.card) + 1;
        if self.spent.len() <= slot {
            self.spent.resize(slot + 1, (power.card, 0));
        }
        self.spent[slot] = (power.card, spent);
        Some(power.card)
    }

    pub fn recharge(&mut self) {
        self.spent.clear();
    }

    pub fn restore(&mut self, uses: u32) {
        for (_, spent) in &mut self.spent {
            *spent = spent.saturating_sub(uses);
        }
    }
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StormClock {
    gusts: u32,
}

impl StormClock {
    pub fn advance(&mut self, fought_secs: f32, every_secs: f32) -> u32 {
        let gusts = (fought_secs / every_secs).floor() as u32;
        let arrived = gusts.saturating_sub(self.gusts);
        self.gusts = gusts;
        arrived
    }
}

pub fn secs_to_next_use(fought_secs: f32, every_secs: f32) -> f32 {
    every_secs - fought_secs % every_secs
}

pub fn random_powers(count: u32, rng: &mut GameRng) -> Vec<CardId> {
    let mut powers: Vec<CardId> = catalog()
        .iter()
        .filter(|card| card.card_type() == CardType::Power && card.faction.is_none())
        .map(|card| card.id)
        .collect();
    (0..powers.len().min(count as usize))
        .map(|_| powers.swap_remove(rng.below(powers.len())))
        .collect()
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct WarCryBuff {
    pub remaining: f32,
    pub damage_factor: f32,
    pub speed_factor: f32,
}

impl WarCryBuff {
    pub fn from_values(values: EffectValues) -> Self {
        Self {
            remaining: values.duration_secs,
            damage_factor: 1.0 + values.amount,
            speed_factor: 1.0 + values.secondary,
        }
    }

    pub fn lasting(values: EffectValues) -> Self {
        Self {
            remaining: f32::INFINITY,
            ..Self::from_values(values)
        }
    }

    pub fn wears_off(self) -> bool {
        self.remaining.is_finite()
    }
}

pub fn damage_factor(buff: Option<&WarCryBuff>) -> f32 {
    buff.map_or(1.0, |buff| buff.damage_factor)
}

pub fn speed_factor(buff: Option<&WarCryBuff>) -> f32 {
    buff.map_or(1.0, |buff| buff.speed_factor)
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Wildfire {
    pub radius: f32,
    pub damage_per_sec: f32,
    pub remaining: f32,
}

pub fn needs_target(card: CardId) -> bool {
    !matches!(card, CardId::WarCry | CardId::Gale)
}

pub fn area_radius(card: CardId) -> Option<f32> {
    needs_target(card).then(|| card.def().values.secondary)
}

pub fn in_area(center: Vec2, radius: f32, point: Vec2) -> bool {
    center.distance_squared(point) <= radius * radius
}

pub fn receives_war_cry(team: Team) -> bool {
    team == Team::Player
}

pub fn remaining_after(remaining: f32, dt: f32) -> f32 {
    (remaining - dt).max(0.0)
}

type PowerTargets<'w, 's> =
    Query<'w, 's, (Entity, &'static Team, &'static Transform, Defenses), With<Unit>>;

fn dock_powers(effects: Res<RunEffects>, mut charges: ResMut<PowerCharges>) {
    charges.docked = effects.count(RunEffect::FewerPowerUses);
}

fn recharge_powers(
    mut recharges: MessageReader<RechargePowers>,
    mut charges: ResMut<PowerCharges>,
) {
    if recharges.read().count() > 0 {
        charges.recharge();
    }
}

fn weather_the_storm(
    balance: Res<Balance>,
    loadout: Res<RunLoadout>,
    exhaustion: Res<Exhaustion>,
    mut clock: ResMut<StormClock>,
    mut charges: ResMut<PowerCharges>,
) {
    let gusts = clock.advance(exhaustion.fought_secs, balance.omens.storm_recharge_secs);
    if gusts > 0 && loadout.has_omen(Omen::Storm) {
        charges.restore(gusts);
    }
}

pub fn use_powers(
    mut commands: Commands,
    mut requests: MessageReader<UsePower>,
    cards: Res<PlayerCards>,
    mut charges: ResMut<PowerCharges>,
    healing: Res<TroopHealing>,
    embargo: TodaysEmbargo,
    balance: Res<Balance>,
    blow: ReferenceBlow,
    mut units: PowerTargets,
    mut ledger: HitLedger,
    mut used: MessageWriter<PowerUsed>,
) {
    if embargo.is(Embargo::Silence) {
        requests.clear();
        return;
    }
    for &UsePower { slot, target } in requests.read() {
        let Some(power) = cards.collection.powers().get(slot) else {
            continue;
        };
        if needs_target(power.card) && target.is_none() {
            continue;
        }
        let Some(card) = charges.spend(&cards.collection, slot) else {
            continue;
        };
        let scaling = &balance.cards.powers;
        let strength = power.strength();
        let values = power_values(card, blow.damage(), strength, scaling);
        let center = target.unwrap_or_default();
        match card {
            CardId::ArrowRain | CardId::Explosion => {
                damage_enemies_in_area(
                    &mut commands,
                    &mut units,
                    &mut ledger,
                    center,
                    values.secondary,
                    values.amount,
                    None,
                );
            }
            CardId::DivineHeal => {
                let healed = |max_health| healed_by_power(max_health, strength, scaling);
                heal_allies_in_area(&mut units, center, values.secondary, healed, &healing);
            }
            CardId::WarCry => rally_troops(&mut commands, &units, values),
            CardId::Gale => {}
            CardId::Wildfire => {
                commands.spawn((
                    Name::new("Wildfire"),
                    Wildfire {
                        radius: values.secondary,
                        damage_per_sec: values.amount,
                        remaining: values.duration_secs,
                    },
                    Transform::from_translation(center.extend(0.0)),
                ));
            }
            _ => continue,
        }
        used.write(PowerUsed { card, target });
    }
}

fn replace_powers(
    balance: Res<Balance>,
    mut requests: CardOrders<ReplacePower>,
    mut hand: ResMut<Hand>,
    mut cards: ResMut<PlayerCards>,
    decrees: Res<Decrees>,
    mut checkout: Checkout,
) {
    for &ReplacePower {
        slot_in_hand,
        discard,
    } in requests.read()
    {
        let Some(card) = hand.card(slot_in_hand) else {
            continue;
        };
        if !replace_power(
            card,
            discard,
            &mut cards,
            &decrees,
            &mut checkout,
            &balance.cards,
        ) {
            continue;
        }
        hand.slots[slot_in_hand] = None;
    }
}

pub(crate) fn replace_power(
    card: Card,
    discard: usize,
    cards: &mut PlayerCards,
    decrees: &Decrees,
    checkout: &mut Checkout,
    balance: &CardBalance,
) -> bool {
    let allowed = validate_replacement(
        card,
        discard,
        checkout.treasury.gold,
        &cards.collection,
        checkout.rules(decrees),
        balance,
    );
    if allowed.is_err() {
        return false;
    }
    cards.collection.replace_power(discard, card);
    checkout.buy(card, Landing::Fresh, None, decrees);
    true
}

fn damage_enemies_in_area(
    commands: &mut Commands,
    units: &mut PowerTargets,
    ledger: &mut HitLedger,
    center: Vec2,
    radius: f32,
    damage: f32,
    flames: Option<Burning>,
) {
    for (entity, team, transform, mut defenses) in units.iter_mut() {
        if *team == Team::Enemy && in_area(center, radius, transform.translation.truncate()) {
            if let Some(burning) = flames {
                kindle(&mut commands.entity(entity), burning);
            }
            let before = *defenses.health;
            defenses.suffer(entity, Hit::power(damage), ledger);
            if slain(before, *defenses.health) {
                commands
                    .entity(entity)
                    .insert(KillClaim::new(kill_credit(Blow::Power)));
            }
        }
    }
}

fn heal_allies_in_area(
    units: &mut PowerTargets,
    center: Vec2,
    radius: f32,
    healed: impl Fn(f32) -> f32,
    healing: &TroopHealing,
) {
    for (_, team, transform, mut defenses) in units.iter_mut() {
        let inside = in_area(center, radius, transform.translation.truncate());
        let Some(shield) = defenses.shield.as_mut() else {
            continue;
        };
        if *team == Team::Player && inside && healing.reaches(*defenses.health, **shield) {
            let amount = healed(defenses.health.max);
            healing.mend(&mut defenses.health, shield, amount);
        }
    }
}

fn rally_troops(commands: &mut Commands, units: &PowerTargets, values: EffectValues) {
    for (entity, team, ..) in units.iter() {
        if receives_war_cry(*team) {
            commands
                .entity(entity)
                .insert(WarCryBuff::from_values(values));
        }
    }
}

fn tick_war_cry(
    mut commands: Commands,
    time: Res<Time>,
    mut buffed: Query<(Entity, &mut WarCryBuff)>,
) {
    let dt = time.delta_secs();
    for (entity, mut buff) in &mut buffed {
        buff.remaining = remaining_after(buff.remaining, dt);
        if buff.remaining <= 0.0 {
            commands.entity(entity).remove::<WarCryBuff>();
        }
    }
}

fn burn_wildfires(
    mut commands: Commands,
    balance: Res<Balance>,
    time: Res<Time>,
    mut fires: Query<(Entity, &mut Wildfire, &Transform)>,
    mut units: PowerTargets,
    mut ledger: HitLedger,
) {
    let dt = time.delta_secs();
    for (entity, mut fire, transform) in &mut fires {
        let burn = fire.damage_per_sec * dt.min(fire.remaining);
        damage_enemies_in_area(
            &mut commands,
            &mut units,
            &mut ledger,
            transform.translation.truncate(),
            fire.radius,
            burn,
            Some(balance.burning.mark()),
        );
        fire.remaining = remaining_after(fire.remaining, dt);
        if fire.remaining <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_random_power_never_comes_from_a_faction() {
        let every = random_powers(u32::MAX, &mut GameRng::seeded(1));
        assert!(!every.is_empty());
        assert!(every.iter().all(|card| card.def().faction.is_none()));
    }
    use crate::cards::card_price;
    use crate::cards::hand::PlayCard;
    use crate::core::grid::tile_center;
    use crate::core::sim::Sim;
    use crate::economy::Treasury;
    use crate::rounds::run_effects::Term;
    use crate::units::UnitKind;
    use crate::units::combat::Health;

    const ENEMY_TILE: IVec2 = IVec2::new(12, 8);
    const FAR_TILE: IVec2 = IVec2::new(3, 3);

    fn storm_battle() -> Sim {
        let mut sim = Sim::build_with(Omen::Storm, |balance| {
            peaceful(balance);
            balance.formation_max_secs = 0.0;
            balance.cards.max_power_slots = 4;
        });
        sim.step();
        sim.world_mut()
            .resource_mut::<PlayerCards>()
            .collection
            .take_power(CardId::WarCry, 4);
        sim.world_mut().write_message(crate::rounds::StartBattle);
        let fighting = |sim: &mut Sim| sim.resource::<Exhaustion>().fought_secs > 0.0;
        assert!(sim.run_until(10.0, fighting));
        sim
    }

    fn war_cry_uses(sim: &Sim) -> (usize, u32, u32) {
        let collection = sim.resource::<PlayerCards>().collection;
        let slot = collection
            .powers()
            .iter()
            .position(|power| power.card == CardId::WarCry)
            .expect("Grito de guerra");
        let remaining = sim.resource::<PowerCharges>().remaining(&collection, slot);
        (slot, remaining, collection.uses_per_battle(slot))
    }

    #[test]
    fn a_storm_run_starts_with_one_power_ready() {
        let mut sim = Sim::new_run_with(Omen::Storm);
        sim.step();
        let powers = sim.resource::<PlayerCards>().collection;
        assert_eq!(powers.powers().len(), 1);
        let charges = sim.resource::<PowerCharges>();
        assert_eq!(charges.remaining(&powers, 0), powers.uses_per_battle(0));
        let mut calm = Sim::new_run();
        calm.step();
        let none = calm.resource::<PlayerCards>().collection;
        assert!(none.powers().is_empty());
    }

    #[test]
    fn a_spent_use_comes_back_at_thirty_seconds_and_never_past_the_top() {
        let mut sim = storm_battle();
        let (slot, full, per_round) = war_cry_uses(&sim);
        assert_eq!(full, per_round);
        sim.world_mut()
            .write_message(UsePower { slot, target: None });
        sim.step();
        assert_eq!(war_cry_uses(&sim).1, per_round - 1);
        sim.world_mut().resource_mut::<Exhaustion>().fought_secs = 29.0;
        sim.run_secs(0.5);
        assert_eq!(war_cry_uses(&sim).1, per_round - 1);
        sim.run_secs(1.0);
        assert_eq!(war_cry_uses(&sim).1, per_round);
        sim.world_mut().resource_mut::<Exhaustion>().fought_secs = 59.9;
        sim.run_secs(0.5);
        assert_eq!(war_cry_uses(&sim).1, per_round);
    }

    #[test]
    fn with_a_use_docked_the_storm_stops_at_the_reduced_top() {
        let mut sim = storm_battle();
        let round = sim.resource::<crate::rounds::RoundState>().round;
        sim.world_mut()
            .resource_mut::<RunEffects>()
            .grant(RunEffect::FewerPowerUses, Term::Battle(round));
        sim.world_mut()
            .resource_mut::<PlayerCards>()
            .collection
            .set_bonus_uses(1);
        sim.world_mut()
            .resource_mut::<PlayerCards>()
            .collection
            .take_power(CardId::WarCry, 4);
        sim.step();
        let (slot, top, per_round) = war_cry_uses(&sim);
        assert_eq!(top, per_round - 1);
        sim.world_mut()
            .write_message(UsePower { slot, target: None });
        sim.step();
        assert_eq!(war_cry_uses(&sim).1, top - 1);
        for gust in [29.9, 59.9] {
            sim.world_mut().resource_mut::<Exhaustion>().fought_secs = gust;
            sim.run_secs(0.5);
            assert_eq!(war_cry_uses(&sim).1, top);
        }
    }

    #[test]
    fn without_the_storm_no_use_comes_back() {
        let mut sim = storm_battle();
        sim.world_mut().resource_mut::<RunLoadout>().omen = None;
        let (slot, _, per_round) = war_cry_uses(&sim);
        sim.world_mut()
            .write_message(UsePower { slot, target: None });
        sim.world_mut().resource_mut::<Exhaustion>().fought_secs = 29.9;
        sim.run_secs(0.5);
        assert_eq!(war_cry_uses(&sim).1, per_round - 1);
    }

    #[test]
    fn the_clock_counts_each_gust_once_and_starts_over_in_a_new_battle() {
        let mut clock = StormClock::default();
        assert_eq!(clock.advance(29.9, 30.0), 0);
        assert_eq!(clock.advance(30.0, 30.0), 1);
        assert_eq!(clock.advance(31.0, 30.0), 0);
        assert_eq!(clock.advance(95.0, 30.0), 2);
        assert_eq!(clock.advance(0.0, 30.0), 0);
        assert_eq!(clock.advance(30.0, 30.0), 1);
        assert_eq!(secs_to_next_use(18.0, 30.0), 12.0);
    }

    fn peaceful(balance: &mut Balance) {
        for kind in [
            UnitKind::Warrior,
            UnitKind::Lancer,
            UnitKind::Archer,
            UnitKind::Monk,
        ] {
            balance.combat_mut(kind).damage = 0.0;
        }
    }

    fn sim_with_powers(cards: &[CardId]) -> Sim {
        let mut sim = Sim::with_balance(peaceful);
        for card in cards {
            pick(&mut sim, *card);
        }
        sim
    }

    fn pick(sim: &mut Sim, card: CardId) {
        let slots = sim.resource::<Balance>().cards.max_power_slots;
        sim.world_mut()
            .resource_mut::<PlayerCards>()
            .collection
            .take_power(card, slots);
        sim.step();
    }

    fn use_power(sim: &mut Sim, slot: usize, target: Option<Vec2>) {
        sim.world_mut().write_message(UsePower { slot, target });
        sim.step();
    }

    fn remaining(sim: &Sim, slot: usize) -> u32 {
        let cards = sim.resource::<PlayerCards>();
        sim.resource::<PowerCharges>()
            .remaining(&cards.collection, slot)
    }

    fn missing_health(sim: &Sim, unit: Entity) -> f32 {
        let health = sim.get::<Health>(unit);
        health.max - health.current
    }

    fn collection_with(cards: &[CardId]) -> CardCollection {
        let balance = Balance::default();
        let mut collection = CardCollection::default();
        for card in cards {
            collection.take_power(*card, balance.cards.max_power_slots);
        }
        collection
    }

    #[test]
    fn only_war_cry_fires_without_target() {
        assert!(!needs_target(CardId::WarCry));
        for card in [
            CardId::ArrowRain,
            CardId::DivineHeal,
            CardId::Wildfire,
            CardId::Explosion,
        ] {
            assert!(needs_target(card));
            assert!(area_radius(card).unwrap() > 0.0);
        }
        assert_eq!(area_radius(CardId::WarCry), None);
    }

    #[test]
    fn area_includes_its_border() {
        assert!(in_area(Vec2::ZERO, 10.0, Vec2::new(10.0, 0.0)));
        assert!(!in_area(Vec2::ZERO, 10.0, Vec2::new(10.0, 0.1)));
    }

    #[test]
    fn war_cry_skips_enemies() {
        assert!(receives_war_cry(Team::Player));
        assert!(!receives_war_cry(Team::Enemy));
    }

    #[test]
    fn buff_factors_default_to_one() {
        assert_eq!(damage_factor(None), 1.0);
        assert_eq!(speed_factor(None), 1.0);
        let buff = WarCryBuff::from_values(CardId::WarCry.def().values);
        assert!((damage_factor(Some(&buff)) - 1.3).abs() < 1e-6);
        assert!((speed_factor(Some(&buff)) - 1.3).abs() < 1e-6);
        assert_eq!(buff.remaining, 10.0);
    }

    #[test]
    fn a_lasting_war_cry_has_the_same_factors_and_never_wears_off() {
        let values = CardId::WarCry.def().values;
        let cast = WarCryBuff::from_values(values);
        let lasting = WarCryBuff::lasting(values);
        assert_eq!(lasting.damage_factor, cast.damage_factor);
        assert_eq!(lasting.speed_factor, cast.speed_factor);
        assert!(cast.wears_off());
        assert!(!lasting.wears_off());
        assert!(remaining_after(lasting.remaining, 1_000.0) > 0.0);
    }

    #[test]
    fn charges_spend_until_empty_and_recharge() {
        let collection = collection_with(&[CardId::ArrowRain]);
        let mut charges = PowerCharges::default();
        assert_eq!(charges.remaining(&collection, 0), 1);
        assert_eq!(charges.spend(&collection, 0), Some(CardId::ArrowRain));
        assert_eq!(charges.remaining(&collection, 0), 0);
        assert_eq!(charges.spend(&collection, 0), None);
        charges.recharge();
        assert_eq!(charges.remaining(&collection, 0), 1);
    }

    #[test]
    fn charges_of_missing_slot_are_zero() {
        let collection = collection_with(&[CardId::ArrowRain]);
        let mut charges = PowerCharges::default();
        assert_eq!(charges.remaining(&collection, 2), 0);
        assert_eq!(charges.spend(&collection, 2), None);
    }

    #[test]
    fn replaced_power_starts_with_full_charges() {
        let mut collection = collection_with(&[CardId::ArrowRain]);
        let mut charges = PowerCharges::default();
        charges.spend(&collection, 0);
        collection.replace_power(0, CardId::Explosion);
        assert_eq!(charges.remaining(&collection, 0), 1);
    }

    #[test]
    fn arrow_rain_damages_enemies_in_area_only() {
        let mut sim = sim_with_powers(&[CardId::ArrowRain]);
        let inside = sim.spawn_enemy(UnitKind::Warrior, ENEMY_TILE);
        let outside = sim.spawn_enemy(UnitKind::Warrior, ENEMY_TILE + IVec2::new(4, 0));
        let ally = sim.spawn_player(UnitKind::Warrior, ENEMY_TILE + IVec2::new(0, 1));
        use_power(&mut sim, 0, Some(tile_center(ENEMY_TILE)));
        let damage = CardId::ArrowRain.def().values.amount;
        assert!((missing_health(&sim, inside) - damage).abs() < 1e-3);
        assert_eq!(missing_health(&sim, outside), 0.0);
        assert_eq!(missing_health(&sim, ally), 0.0);
    }

    #[test]
    fn explosion_kills_enemy_in_small_area() {
        let mut sim = sim_with_powers(&[CardId::Explosion]);
        let enemy = sim.spawn_enemy(UnitKind::Warrior, ENEMY_TILE);
        use_power(&mut sim, 0, Some(tile_center(ENEMY_TILE)));
        sim.step();
        assert!(!sim.is_alive(enemy));
    }

    #[test]
    fn targeted_power_without_target_is_refused() {
        let mut sim = sim_with_powers(&[CardId::Explosion]);
        use_power(&mut sim, 0, None);
        assert_eq!(remaining(&sim, 0), 1);
    }

    #[test]
    fn divine_heal_heals_allies_in_area() {
        let mut sim = sim_with_powers(&[CardId::DivineHeal]);
        let ally = sim.spawn_player(UnitKind::Warrior, ENEMY_TILE);
        let far = sim.spawn_player(UnitKind::Warrior, FAR_TILE);
        let enemy = sim.spawn_enemy(UnitKind::Warrior, ENEMY_TILE + IVec2::new(1, 0));
        for unit in [ally, far, enemy] {
            sim.edit::<Health>(unit, |h| h.current = 10.0);
        }
        use_power(&mut sim, 0, Some(tile_center(ENEMY_TILE)));
        let heal = CardId::DivineHeal.def().values.amount;
        assert!((sim.get::<Health>(ally).current - (10.0 + heal)).abs() < 1e-3);
        assert_eq!(sim.get::<Health>(far).current, 10.0);
        assert_eq!(sim.get::<Health>(enemy).current, 10.0);
    }

    #[test]
    fn wildfire_burns_enemies_over_time_then_fades() {
        let mut sim = sim_with_powers(&[CardId::Wildfire]);
        let enemy = sim.spawn_enemy(UnitKind::Warrior, ENEMY_TILE);
        sim.edit::<Health>(enemy, |h| {
            h.max = 1000.0;
            h.current = 1000.0;
        });
        use_power(&mut sim, 0, Some(tile_center(ENEMY_TILE)));
        sim.run_secs(1.0);
        let after_one = missing_health(&sim, enemy);
        assert!(after_one > 0.0);
        sim.run_secs(10.0);
        let values = CardId::Wildfire.def().values;
        let total = values.amount * values.duration_secs;
        assert!((missing_health(&sim, enemy) - total).abs() < 1.0);
        assert!(after_one < total);
        assert_eq!(sim.count::<Wildfire>(), 0);
    }

    #[test]
    fn war_cry_buffs_troops_and_wears_off() {
        let mut sim = sim_with_powers(&[CardId::WarCry]);
        let warrior = sim.spawn_player(UnitKind::Warrior, FAR_TILE);
        let monk = sim.spawn_player(UnitKind::Monk, FAR_TILE + IVec2::X);
        let enemy = sim.spawn_enemy(UnitKind::Warrior, ENEMY_TILE);
        use_power(&mut sim, 0, None);
        sim.step();
        assert!(sim.has::<WarCryBuff>(warrior));
        assert!(sim.has::<WarCryBuff>(monk));
        assert!(!sim.has::<WarCryBuff>(enemy));
        sim.run_secs(10.5);
        assert!(!sim.has::<WarCryBuff>(warrior));
    }

    #[test]
    fn war_cry_makes_troops_faster() {
        let travel = |buffed: bool| {
            let mut sim = sim_with_powers(&[CardId::WarCry]);
            let warrior = sim.spawn_player(UnitKind::Warrior, FAR_TILE);
            if buffed {
                use_power(&mut sim, 0, None);
            }
            sim.step();
            let start = sim.pos(warrior);
            sim.walk_to(warrior, tile_center(FAR_TILE + IVec2::new(8, 0)));
            sim.run_secs(1.0);
            sim.pos(warrior).distance(start)
        };
        let normal = travel(false);
        let fast = travel(true);
        assert!(fast > normal * 1.2);
    }

    #[test]
    fn war_cry_makes_troops_hit_harder() {
        let first_hit = |buffed: bool| {
            let mut sim = Sim::new();
            pick(&mut sim, CardId::WarCry);
            let warrior = sim.spawn_player(UnitKind::Warrior, ENEMY_TILE);
            let enemy = sim.spawn_enemy(UnitKind::Warrior, ENEMY_TILE + IVec2::X);
            sim.edit::<Health>(enemy, |h| {
                h.max = 10_000.0;
                h.current = 10_000.0;
            });
            sim.edit::<Health>(warrior, |h| {
                h.max = 10_000.0;
                h.current = 10_000.0;
            });
            if buffed {
                use_power(&mut sim, 0, None);
            }
            sim.run_until(5.0, |sim| sim.get::<Health>(enemy).is_wounded());
            missing_health(&sim, enemy)
        };
        let normal = first_hit(false);
        let strong = first_hit(true);
        assert!(normal > 0.0);
        assert!((strong / normal - 1.3).abs() < 1e-3);
    }

    #[test]
    fn uses_run_out_and_recharge_next_planning() {
        let mut sim = sim_with_powers(&[CardId::ArrowRain]);
        let enemy = sim.spawn_enemy(UnitKind::Warrior, ENEMY_TILE);
        sim.edit::<Health>(enemy, |h| {
            h.max = 1000.0;
            h.current = 1000.0;
        });
        let target = Some(tile_center(ENEMY_TILE));
        use_power(&mut sim, 0, target);
        assert_eq!(remaining(&sim, 0), 0);
        let after_first = missing_health(&sim, enemy);
        use_power(&mut sim, 0, target);
        assert_eq!(missing_health(&sim, enemy), after_first);
        sim.world_mut().write_message(RechargePowers);
        sim.step();
        assert_eq!(remaining(&sim, 0), 1);
        use_power(&mut sim, 0, target);
        assert!(missing_health(&sim, enemy) > after_first);
    }

    #[test]
    fn picking_same_power_adds_uses() {
        let mut sim = sim_with_powers(&[CardId::Explosion, CardId::Explosion]);
        assert_eq!(remaining(&sim, 0), 2);
        use_power(&mut sim, 0, Some(Vec2::ZERO));
        assert_eq!(remaining(&sim, 0), 1);
        pick(&mut sim, CardId::Explosion);
        assert_eq!(remaining(&sim, 0), 2);
    }

    fn holding(power: impl Into<Card>, copies: u32) -> Sim {
        let mut sim = Sim::with_balance(peaceful);
        let power = power.into();
        for _ in 0..copies {
            let mut cards = sim.world_mut().resource_mut::<PlayerCards>();
            cards.collection.take_power(power, 4);
        }
        sim.step();
        sim
    }

    fn sturdy(sim: &mut Sim, unit: Entity) {
        sim.edit::<Health>(unit, |health| *health = Health::full(100_000.0));
    }

    fn dealt_with(power: CardId, copies: u32) -> f32 {
        let mut sim = holding(power, copies);
        let enemy = sim.spawn_enemy(UnitKind::Warrior, ENEMY_TILE);
        sturdy(&mut sim, enemy);
        use_power(&mut sim, 0, Some(tile_center(ENEMY_TILE)));
        sim.run_secs(6.0);
        missing_health(&sim, enemy)
    }

    #[test]
    fn copies_past_the_fifth_strengthen_the_damage_of_the_powers() {
        for (power, base) in [
            (CardId::ArrowRain, 40.0),
            (CardId::Wildfire, 75.0),
            (CardId::Explosion, 150.0),
        ] {
            for (copies, strength) in [(1, 1.0), (5, 1.0), (6, 1.2), (20, 4.0)] {
                let dealt = dealt_with(power, copies);
                assert!(
                    (dealt - base * strength).abs() < 1.0,
                    "{power:?} com {copies}: {dealt}"
                );
            }
        }
    }

    #[test]
    fn copies_past_the_fifth_strengthen_the_divine_heal() {
        for (copies, healed) in [(5, 50_000.0), (6, 60_000.0), (10, 100_000.0)] {
            let mut sim = holding(CardId::DivineHeal, copies);
            let ally = sim.spawn_player(UnitKind::Warrior, ENEMY_TILE);
            sturdy(&mut sim, ally);
            sim.edit::<Health>(ally, |health| health.current = 0.5);
            use_power(&mut sim, 0, Some(tile_center(ENEMY_TILE)));
            let gained = sim.get::<Health>(ally).current - 0.5;
            assert!((gained - healed).abs() < 1.0, "{copies}: {gained}");
        }
    }

    #[test]
    fn copies_past_the_fifth_strengthen_the_damage_of_the_war_cry_but_not_its_speed() {
        for (copies, damage) in [(5, 1.3), (6, 1.36), (20, 2.2)] {
            let mut sim = holding(CardId::WarCry, copies);
            let ally = sim.spawn_player(UnitKind::Warrior, FAR_TILE);
            use_power(&mut sim, 0, None);
            let buff = sim.get::<WarCryBuff>(ally);
            assert!((buff.damage_factor - damage).abs() < 1e-5, "{copies}");
            assert!((buff.speed_factor - 1.3).abs() < 1e-5, "{copies}");
        }
    }

    #[test]
    fn the_sixth_copy_gives_no_use_and_a_twin_reaches_the_top_with_three() {
        let twin = Card::sealed(CardId::WarCry, crate::cards::seals::Seal::Twin);
        assert_eq!(remaining(&holding(CardId::WarCry, 5), 0), 5);
        assert_eq!(remaining(&holding(CardId::WarCry, 6), 0), 5);
        assert_eq!(remaining(&holding(twin, 2), 0), 4);
        assert_eq!(remaining(&holding(twin, 3), 0), 5);
    }

    #[test]
    fn a_discarded_power_loses_its_copies() {
        let mut collection = collection_with(&[CardId::ArrowRain; 7]);
        collection.replace_power(0, CardId::Explosion);
        collection.replace_power(0, CardId::ArrowRain);
        let back = collection.powers()[0];
        assert_eq!((back.copies(), back.strength()), (1, 1.0));
    }

    #[test]
    fn past_the_top_of_five_a_docked_use_is_still_lost_and_the_storm_stops_there() {
        let mut sim = storm_battle();
        let round = sim.resource::<crate::rounds::RoundState>().round;
        for _ in 0..7 {
            let mut cards = sim.world_mut().resource_mut::<PlayerCards>();
            cards.collection.take_power(CardId::WarCry, 4);
        }
        assert_eq!(war_cry_uses(&sim).1, 5);
        sim.world_mut()
            .resource_mut::<RunEffects>()
            .grant(RunEffect::FewerPowerUses, Term::Battle(round));
        sim.step();
        let (slot, top, _) = war_cry_uses(&sim);
        assert_eq!(top, 4);
        use_power(&mut sim, slot, None);
        assert_eq!(war_cry_uses(&sim).1, 3);
        for gust in [29.9, 59.9] {
            sim.world_mut().resource_mut::<Exhaustion>().fought_secs = gust;
            sim.run_secs(0.5);
            assert_eq!(war_cry_uses(&sim).1, 4);
        }
    }

    fn phase(sim: &Sim) -> RunPhase {
        *sim.world().resource::<State<RunPhase>>().get()
    }

    fn planning_with_gold(gold: u32) -> Sim {
        let mut sim = Sim::new_run();
        sim.step();
        sim.world_mut().resource_mut::<Treasury>().gold = gold;
        sim
    }

    fn play_hand(sim: &mut Sim, cards: &[CardId]) {
        *sim.world_mut().resource_mut::<Hand>() = Hand::dealt(cards.to_vec());
        for slot_in_hand in 0..cards.len() {
            send(
                sim,
                PlayCard {
                    slot_in_hand,
                    lot: None,
                },
            );
        }
    }

    fn send<M: Message>(sim: &mut Sim, message: M) {
        sim.world_mut().write_message(message);
        sim.step();
        sim.step();
    }

    fn held_copies(sim: &Sim) -> Vec<(CardId, u32)> {
        sim.resource::<PlayerCards>()
            .collection
            .powers()
            .iter()
            .map(|power| (power.card, power.copies()))
            .collect()
    }

    #[test]
    fn repeated_powers_add_copies_and_a_fifth_power_replaces_a_discarded_one() {
        let mut sim = planning_with_gold(10_000);
        play_hand(
            &mut sim,
            &[CardId::ArrowRain, CardId::ArrowRain, CardId::WarCry],
        );
        play_hand(&mut sim, &[CardId::Wildfire, CardId::DivineHeal]);
        assert_eq!(
            held_copies(&sim),
            vec![
                (CardId::ArrowRain, 2),
                (CardId::WarCry, 1),
                (CardId::Wildfire, 1),
                (CardId::DivineHeal, 1),
            ]
        );
        *sim.world_mut().resource_mut::<Hand>() = Hand::dealt(vec![CardId::Explosion]);
        let gold = sim.resource::<Treasury>().gold;
        send(
            &mut sim,
            PlayCard {
                slot_in_hand: 0,
                lot: None,
            },
        );
        assert_eq!(sim.resource::<Treasury>().gold, gold);
        assert_eq!(
            sim.resource::<Hand>().card(0),
            Some(CardId::Explosion.into())
        );
        send(
            &mut sim,
            ReplacePower {
                slot_in_hand: 0,
                discard: 1,
            },
        );
        let price = card_price(
            CardId::Explosion,
            Landing::Fresh,
            &sim.resource::<Balance>().cards,
        );
        assert_eq!(sim.resource::<Treasury>().gold, gold - price);
        assert_eq!(sim.resource::<Hand>().card(0), None);
        assert_eq!(
            held_copies(&sim),
            vec![
                (CardId::ArrowRain, 2),
                (CardId::Explosion, 1),
                (CardId::Wildfire, 1),
                (CardId::DivineHeal, 1),
            ]
        );
    }

    #[test]
    fn replacing_without_a_full_bar_or_gold_is_refused() {
        let mut sim = planning_with_gold(10_000);
        play_hand(&mut sim, &[CardId::ArrowRain]);
        *sim.world_mut().resource_mut::<Hand>() = Hand::dealt(vec![CardId::Explosion]);
        send(
            &mut sim,
            ReplacePower {
                slot_in_hand: 0,
                discard: 0,
            },
        );
        assert_eq!(held_copies(&sim), vec![(CardId::ArrowRain, 1)]);
        assert_eq!(
            sim.resource::<Hand>().card(0),
            Some(CardId::Explosion.into())
        );
    }

    #[test]
    fn uses_are_spent_only_in_battle_and_recharge_every_round() {
        let mut sim = planning_with_gold(10_000);
        play_hand(&mut sim, &[CardId::ArrowRain]);
        let target = Some(Vec2::new(2000.0, 600.0));
        send(&mut sim, UsePower { slot: 0, target });
        assert_eq!(remaining(&sim, 0), 1);
        send(&mut sim, crate::rounds::StartBattle);
        assert_eq!(phase(&sim), RunPhase::Battle);
        send(&mut sim, UsePower { slot: 0, target });
        assert_eq!(remaining(&sim, 0), 0);
        send(&mut sim, UsePower { slot: 0, target });
        assert_eq!(remaining(&sim, 0), 0);
        sim.run_until(120.0, |sim| phase(sim) == RunPhase::Spoils);
        send(
            &mut sim,
            crate::rounds::enemy_choice::ChooseFaction { option: 0 },
        );
        sim.run_until(30.0, |sim| phase(sim) == RunPhase::Planning);
        assert_eq!(phase(&sim), RunPhase::Planning);
        assert_eq!(remaining(&sim, 0), 1);
    }

    fn shield_from_divine_heal(decrees: &[crate::cards::decrees::Decree]) -> f32 {
        let mut sim = sim_with_powers(&[CardId::DivineHeal]);
        sim.world_mut()
            .insert_resource(crate::cards::decrees::Decrees::with(decrees));
        let ally = sim.spawn_player(UnitKind::Warrior, ENEMY_TILE);
        sim.edit::<Health>(ally, |h| *h = Health::full(1000.0));
        sim.step();
        use_power(&mut sim, 0, Some(tile_center(ENEMY_TILE)));
        sim.get::<crate::units::shield::Shield>(ally).amount
    }

    #[test]
    fn with_the_aegis_divine_heal_shields_the_full_troops_in_the_area() {
        assert_eq!(shield_from_divine_heal(&[]), 0.0);
        assert_eq!(
            shield_from_divine_heal(&[crate::cards::decrees::Decree::Aegis]),
            500.0
        );
    }

    #[test]
    fn the_wildfire_leaves_enemies_and_the_boss_in_flames_but_not_the_explosion() {
        use crate::rounds::WaveEnemy;
        use crate::rounds::bosses::Boss;
        use crate::rounds::waves::EnemySpec;
        for (power, ablaze) in [(CardId::Wildfire, true), (CardId::Explosion, false)] {
            let mut sim = sim_with_powers(&[power]);
            let enemy = sim.spawn_enemy(UnitKind::Warrior, ENEMY_TILE);
            sim.edit::<Health>(enemy, |health| *health = Health::full(10_000.0));
            let spec = EnemySpec::boss(Boss::Conqueror);
            sim.world_mut()
                .entity_mut(enemy)
                .insert(WaveEnemy { spec, position: 1 });
            let ally = sim.spawn_player(UnitKind::Warrior, ENEMY_TILE + IVec2::Y);
            sim.world_mut().write_message(UsePower {
                slot: 0,
                target: Some(tile_center(ENEMY_TILE)),
            });
            sim.run_secs(0.2);
            assert_eq!(sim.has::<Burning>(enemy), ablaze, "{power:?}");
            assert!(!sim.has::<Burning>(ally));
        }
    }

    #[test]
    fn silence_refuses_every_power_that_day_and_the_next_battle_has_all_the_uses() {
        use crate::rounds::embargo_drill::{
            impose, next_planning, planning_on, start_battle, win_battle,
        };
        let mut sim = planning_on(3);
        for card in [CardId::Wildfire, CardId::WarCry] {
            pick(&mut sim, card);
        }
        let full: Vec<u32> = (0..2).map(|slot| remaining(&sim, slot)).collect();
        impose(&mut sim, Embargo::Silence);
        sim.hold_the_line();
        start_battle(&mut sim);
        let cast_both = |sim: &mut Sim| {
            assert_eq!(phase(sim), RunPhase::Battle);
            use_power(sim, 0, Some(tile_center(ENEMY_TILE)));
            use_power(sim, 1, None);
        };
        cast_both(&mut sim);
        let left: Vec<u32> = (0..2).map(|slot| remaining(&sim, slot)).collect();
        assert_eq!(left, full);
        assert_eq!(sim.count::<Wildfire>() + sim.count::<WarCryBuff>(), 0);

        win_battle(&mut sim);
        next_planning(&mut sim);
        sim.hold_the_line();
        start_battle(&mut sim);
        cast_both(&mut sim);
        for (slot, uses) in full.iter().enumerate() {
            assert_eq!(remaining(&sim, slot), uses - 1);
        }
        assert_eq!(sim.count::<Wildfire>(), 1);
        assert!(sim.count::<WarCryBuff>() > 0);
    }
}
