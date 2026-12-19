use bevy::prelude::*;

use crate::cards::effects::PlayerCards;
use crate::cards::{CardCollection, CardId, EffectValues};
use crate::core::orders::{Order, OrderKind};
use crate::game::GameSet;
use crate::rounds::PreparationStarted;
use crate::units::combat::Health;
use crate::units::shelter::Sheltered;
use crate::units::troops::healed;
use crate::units::{Team, Unit, UnitKind};

pub struct PowersPlugin;

impl Plugin for PowersPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PowerCharges>()
            .init_resource::<HarvestBoost>()
            .add_message::<RechargePowers>()
            .add_message::<DeclinePendingPower>()
            .add_message::<PowerUsed>()
            .add_systems(
                FixedUpdate,
                (
                    recharge_on_preparation,
                    recharge_powers,
                    decline_pending_power,
                    use_powers,
                )
                    .chain()
                    .in_set(GameSet::Orders),
            )
            .add_systems(
                FixedUpdate,
                (tick_war_cry, tick_harvest).in_set(GameSet::Economy),
            )
            .add_systems(FixedUpdate, burn_wildfires.in_set(GameSet::Combat));
    }
}

#[derive(Message, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RechargePowers;

fn recharge_on_preparation(
    mut started: MessageReader<PreparationStarted>,
    mut recharges: MessageWriter<RechargePowers>,
) {
    if started.read().count() > 0 {
        recharges.write(RechargePowers);
    }
}

#[derive(Message, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DeclinePendingPower;

#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct PowerUsed {
    pub card: CardId,
    pub target: Option<Vec2>,
}

#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct PowerCharges {
    spent: Vec<(CardId, u32)>,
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
            power
                .uses_per_round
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
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct HarvestBoost {
    pub remaining: f32,
    pub factor: f32,
}

impl HarvestBoost {
    pub fn is_active(&self) -> bool {
        self.remaining > 0.0
    }

    pub fn scale(&self, amount: u32) -> u32 {
        if self.is_active() {
            (amount as f32 * self.factor).round() as u32
        } else {
            amount
        }
    }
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
    !matches!(card, CardId::WarCry | CardId::Harvest)
}

pub fn area_radius(card: CardId) -> Option<f32> {
    needs_target(card).then(|| card.def().values.secondary)
}

pub fn in_area(center: Vec2, radius: f32, point: Vec2) -> bool {
    center.distance_squared(point) <= radius * radius
}

pub fn receives_war_cry(team: Team, kind: UnitKind) -> bool {
    team == Team::Player && kind != UnitKind::Pawn
}

pub fn remaining_after(remaining: f32, dt: f32) -> f32 {
    (remaining - dt).max(0.0)
}

type PowerTargets<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Team,
        &'static UnitKind,
        &'static Transform,
        &'static mut Health,
    ),
    (With<Unit>, Without<Sheltered>),
>;

fn recharge_powers(
    mut recharges: MessageReader<RechargePowers>,
    mut charges: ResMut<PowerCharges>,
) {
    if recharges.read().count() > 0 {
        charges.recharge();
    }
}

fn decline_pending_power(
    mut declines: MessageReader<DeclinePendingPower>,
    mut cards: ResMut<PlayerCards>,
) {
    if declines.read().count() > 0 {
        cards.pending_power = None;
    }
}

fn use_powers(
    mut commands: Commands,
    mut orders: MessageReader<Order>,
    cards: Res<PlayerCards>,
    mut charges: ResMut<PowerCharges>,
    mut harvest: ResMut<HarvestBoost>,
    mut units: PowerTargets,
    mut used: MessageWriter<PowerUsed>,
) {
    for order in orders.read() {
        let OrderKind::UsePower { slot, target } = order.kind else {
            continue;
        };
        let Some(power) = cards.collection.powers().get(slot) else {
            continue;
        };
        if needs_target(power.card) && target.is_none() {
            continue;
        }
        let Some(card) = charges.spend(&cards.collection, slot) else {
            continue;
        };
        let values = card.def().values;
        let center = target.unwrap_or_default();
        match card {
            CardId::ArrowRain | CardId::Explosion => {
                damage_enemies_in_area(&mut units, center, values.secondary, values.amount);
            }
            CardId::DivineHeal => heal_allies_in_area(&mut units, center, values),
            CardId::WarCry => rally_troops(&mut commands, &units, values),
            CardId::Harvest => {
                *harvest = HarvestBoost {
                    remaining: values.duration_secs,
                    factor: values.amount,
                };
            }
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

fn damage_enemies_in_area(units: &mut PowerTargets, center: Vec2, radius: f32, damage: f32) {
    for (_, team, _, transform, mut health) in units.iter_mut() {
        if *team == Team::Enemy && in_area(center, radius, transform.translation.truncate()) {
            health.current -= damage;
        }
    }
}

fn heal_allies_in_area(units: &mut PowerTargets, center: Vec2, values: EffectValues) {
    for (_, team, _, transform, mut health) in units.iter_mut() {
        let inside = in_area(center, values.secondary, transform.translation.truncate());
        if *team == Team::Player && inside && health.is_wounded() {
            *health = healed(*health, values.amount);
        }
    }
}

fn rally_troops(commands: &mut Commands, units: &PowerTargets, values: EffectValues) {
    for (entity, team, kind, ..) in units.iter() {
        if receives_war_cry(*team, *kind) {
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

fn tick_harvest(time: Res<Time>, mut harvest: ResMut<HarvestBoost>) {
    if harvest.is_active() {
        harvest.remaining = remaining_after(harvest.remaining, time.delta_secs());
    }
}

fn burn_wildfires(
    mut commands: Commands,
    time: Res<Time>,
    mut fires: Query<(Entity, &mut Wildfire, &Transform)>,
    mut units: PowerTargets,
) {
    let dt = time.delta_secs();
    for (entity, mut fire, transform) in &mut fires {
        let burn = fire.damage_per_sec * dt.min(fire.remaining);
        damage_enemies_in_area(
            &mut units,
            transform.translation.truncate(),
            fire.radius,
            burn,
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
    use crate::cards::effects::{CardPicked, PowerReplaced};
    use crate::core::balance::Balance;
    use crate::core::grid::tile_center;
    use crate::core::sim::Sim;
    use crate::economy::{ResourceKind, Stockpile};
    use crate::world::map::PropKind;

    const ENEMY_TILE: IVec2 = IVec2::new(12, 8);
    const FAR_TILE: IVec2 = IVec2::new(3, 3);

    fn peaceful(balance: &mut Balance) {
        for kind in [
            UnitKind::Pawn,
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
        sim.world_mut().write_message(CardPicked(card));
        sim.step();
    }

    fn use_power(sim: &mut Sim, slot: usize, target: Option<Vec2>) {
        sim.order(&[], OrderKind::UsePower { slot, target });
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
            collection.apply_pick(*card, &balance.cards);
        }
        collection
    }

    #[test]
    fn only_war_cry_and_harvest_fire_without_target() {
        assert!(!needs_target(CardId::WarCry));
        assert!(!needs_target(CardId::Harvest));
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
    fn war_cry_skips_pawns_and_enemies() {
        assert!(receives_war_cry(Team::Player, UnitKind::Warrior));
        assert!(receives_war_cry(Team::Player, UnitKind::Monk));
        assert!(!receives_war_cry(Team::Player, UnitKind::Pawn));
        assert!(!receives_war_cry(Team::Enemy, UnitKind::Warrior));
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
    fn harvest_scales_only_while_active() {
        let idle = HarvestBoost::default();
        assert_eq!(idle.scale(5), 5);
        let active = HarvestBoost {
            remaining: 3.0,
            factor: 2.0,
        };
        assert_eq!(active.scale(5), 10);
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
        let pawn = sim.spawn_player(UnitKind::Pawn, FAR_TILE + IVec2::X);
        let enemy = sim.spawn_enemy(UnitKind::Warrior, ENEMY_TILE);
        use_power(&mut sim, 0, None);
        sim.step();
        assert!(sim.has::<WarCryBuff>(warrior));
        assert!(!sim.has::<WarCryBuff>(pawn));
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
            sim.move_units(&[warrior], tile_center(FAR_TILE + IVec2::new(8, 0)));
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
    fn harvest_doubles_delivered_resources() {
        let gathered = |boosted: bool| {
            let mut sim = Sim::with_balance(|b| {
                b.pawn.speed = 4000.0;
                b.starting_stock = Stockpile::default();
                b.carry_capacity = 5;
                b.gather_mut(ResourceKind::Gold).work_secs = 2.0;
            });
            sim.spawn_castle();
            pick(&mut sim, CardId::Harvest);
            let gold = sim.spawn_prop(PropKind::Gold, IVec2::new(7, 6));
            let pawn = sim.spawn_player(UnitKind::Pawn, IVec2::new(6, 7));
            if boosted {
                use_power(&mut sim, 0, None);
            }
            sim.gather(&[pawn], gold);
            sim.run_secs(15.0);
            sim.resource::<Stockpile>().gold
        };
        let normal = gathered(false);
        assert!(normal > 0);
        assert_eq!(gathered(true), normal * 2);
    }

    #[test]
    fn harvest_ends_after_its_duration() {
        let mut sim = sim_with_powers(&[CardId::Harvest]);
        use_power(&mut sim, 0, None);
        assert!(sim.resource::<HarvestBoost>().is_active());
        sim.run_secs(20.5);
        assert!(!sim.resource::<HarvestBoost>().is_active());
    }

    #[test]
    fn uses_run_out_and_recharge_next_preparation() {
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

    #[test]
    fn fifth_power_requires_discard_or_decline() {
        let mut sim = sim_with_powers(&[
            CardId::ArrowRain,
            CardId::WarCry,
            CardId::Harvest,
            CardId::DivineHeal,
        ]);
        use_power(&mut sim, 1, None);
        pick(&mut sim, CardId::Wildfire);
        assert_eq!(
            sim.resource::<PlayerCards>().pending_power,
            Some(CardId::Wildfire)
        );
        assert_eq!(sim.resource::<PlayerCards>().collection.powers().len(), 4);
        sim.world_mut().write_message(PowerReplaced { slot: 1 });
        sim.step();
        let cards = sim.resource::<PlayerCards>();
        assert_eq!(cards.pending_power, None);
        assert_eq!(cards.collection.powers()[1].card, CardId::Wildfire);
        assert_eq!(remaining(&sim, 1), 1);

        pick(&mut sim, CardId::Explosion);
        sim.world_mut().write_message(DeclinePendingPower);
        sim.step();
        let cards = sim.resource::<PlayerCards>();
        assert_eq!(cards.pending_power, None);
        assert!(cards.collection.power_slot_of(CardId::Explosion).is_none());
    }

    #[test]
    fn powers_recharge_when_preparation_starts() {
        let mut sim = Sim::new_run();
        sim.world_mut().write_message(CardPicked(CardId::Explosion));
        sim.step();
        sim.order(
            &[],
            OrderKind::UsePower {
                slot: 0,
                target: Some(Vec2::ZERO),
            },
        );
        sim.step();
        let spent = sim.resource::<PowerCharges>();
        sim.world_mut()
            .write_message(PreparationStarted { round: 2 });
        sim.step();
        sim.step();
        assert_ne!(
            format!("{spent:?}"),
            format!("{:?}", sim.resource::<PowerCharges>())
        );
    }
}
