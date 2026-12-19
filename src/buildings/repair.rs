use std::collections::HashMap;

use bevy::prelude::*;

use crate::buildings::{Building, BuildingKind, Constructing, Foundation};
use crate::cards::effects::PlayerCards;
use crate::cards::modifiers::repair_cost_multiplier;
use crate::core::balance::Balance;
use crate::core::grid::{Grid, tile_center};
use crate::core::orders::{ActiveOrder, Order, OrderKind};
use crate::economy::{
    Gathering, Stockpile, distance_to_rect, footprint_rect, nearest_adjacent_free,
};
use crate::game::GameSet;
use crate::units::combat::Health;
use crate::units::{Facing, MoveTarget, Path, Team, Unit, UnitKind};
use crate::world::map::{Footprint, TILE};

pub struct RepairPlugin;

impl Plugin for RepairPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            (apply_repair_orders, apply_demolish_orders).in_set(GameSet::Orders),
        )
        .add_systems(
            FixedUpdate,
            (run_repairers, advance_repairs)
                .chain()
                .in_set(GameSet::Economy),
        );
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Repairing {
    pub building: Entity,
    pub working: bool,
    attempts: u8,
    closest: f32,
}

impl Repairing {
    pub fn new(building: Entity) -> Self {
        Self {
            building,
            working: false,
            attempts: 0,
            closest: f32::INFINITY,
        }
    }

    fn note_distance(&mut self, distance: f32) {
        if distance < self.closest - PROGRESS_STEP {
            self.closest = distance;
            self.attempts = 0;
        }
    }
}

#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct RepairCredit(pub f32);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RepairTick {
    pub healed: f32,
    pub wood_spent: u32,
    pub credit: f32,
}

const MAX_MOVE_ATTEMPTS: u8 = 3;
const PROGRESS_STEP: f32 = TILE / 2.0;

pub fn can_repair(kind: BuildingKind, foundation: bool, health: &Health) -> bool {
    kind != BuildingKind::Castle && !foundation && health.is_wounded() && !health.is_dead()
}

pub fn can_demolish(kind: BuildingKind, foundation: bool) -> bool {
    kind != BuildingKind::Castle && !foundation
}

pub fn demolish_refund(wood_cost: u32, fraction: f32) -> u32 {
    (wood_cost as f32 * fraction.clamp(0.0, 1.0)).floor() as u32
}

pub fn repair_tick(
    missing: f32,
    wanted: f32,
    credit: f32,
    wood: u32,
    wood_per_health: f32,
) -> RepairTick {
    let goal = wanted.min(missing).max(0.0);
    if wood_per_health <= 0.0 {
        return RepairTick {
            healed: goal,
            wood_spent: 0,
            credit,
        };
    }
    let shortfall = goal - credit;
    let wood_spent = if shortfall > 0.0 {
        ((shortfall * wood_per_health).ceil() as u32).min(wood)
    } else {
        0
    };
    let available = credit + wood_spent as f32 / wood_per_health;
    let healed = goal.min(available);
    RepairTick {
        healed,
        wood_spent,
        credit: available - healed,
    }
}

type RepairTargetQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static Building,
        &'static Team,
        &'static Health,
        Has<Foundation>,
    ),
>;

fn apply_repair_orders(
    mut commands: Commands,
    mut orders: MessageReader<Order>,
    units: Query<(&UnitKind, &Team), With<Unit>>,
    targets: RepairTargetQuery,
) {
    for order in orders.read() {
        let OrderKind::Repair(target) = order.kind else {
            for unit in &order.units {
                if let Ok(mut entity) = commands.get_entity(*unit) {
                    entity.remove::<Repairing>();
                }
            }
            continue;
        };
        let repairable = targets
            .get(target)
            .is_ok_and(|(building, team, health, foundation)| {
                *team == Team::Player && can_repair(building.kind, foundation, health)
            });
        if !repairable {
            continue;
        }
        for unit in &order.units {
            let is_player_pawn = units
                .get(*unit)
                .is_ok_and(|(kind, team)| *kind == UnitKind::Pawn && *team == Team::Player);
            if !is_player_pawn {
                continue;
            }
            commands
                .entity(*unit)
                .remove::<(MoveTarget, Path, ActiveOrder, Gathering, Constructing)>()
                .insert(Repairing::new(target));
        }
    }
}

fn apply_demolish_orders(
    mut commands: Commands,
    mut orders: MessageReader<Order>,
    balance: Res<Balance>,
    mut grid: ResMut<Grid>,
    mut stockpile: ResMut<Stockpile>,
    targets: Query<(&Building, &Team, Has<Foundation>)>,
) {
    for order in orders.read() {
        let OrderKind::Demolish(target) = order.kind else {
            continue;
        };
        let Ok((building, team, foundation)) = targets.get(target) else {
            continue;
        };
        if *team != Team::Player || !can_demolish(building.kind, foundation) {
            continue;
        }
        stockpile.wood += demolish_refund(
            balance.building(building.kind).wood_cost,
            balance.demolish_refund_fraction,
        );
        grid.release(target);
        commands.entity(target).despawn();
    }
}

type RepairerQuery<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Transform,
        &'static mut Repairing,
        &'static mut Facing,
        Has<MoveTarget>,
        Has<Path>,
        Has<Constructing>,
        Has<Gathering>,
    ),
    With<Unit>,
>;

fn run_repairers(
    mut commands: Commands,
    balance: Res<Balance>,
    grid: Res<Grid>,
    mut repairers: RepairerQuery,
    targets: Query<(&Building, &Footprint, &Health, Has<Foundation>)>,
) {
    for (entity, transform, mut job, mut facing, has_target, has_path, constructing, gathering) in
        &mut repairers
    {
        if constructing || gathering {
            commands.entity(entity).remove::<Repairing>();
            continue;
        }
        let target = targets
            .get(job.building)
            .ok()
            .filter(|(building, _, health, foundation)| {
                can_repair(building.kind, *foundation, health)
            });
        let Some((_, footprint, ..)) = target else {
            commands
                .entity(entity)
                .remove::<(Repairing, MoveTarget, Path)>();
            continue;
        };
        let pos = transform.translation.truncate();
        let area = footprint_rect(footprint);
        let distance = distance_to_rect(pos, area);
        if distance <= balance.interact_reach {
            if has_target || has_path {
                commands.entity(entity).remove::<(MoveTarget, Path)>();
            }
            job.working = true;
            facing.left = area.center().x < pos.x;
            continue;
        }
        job.working = false;
        if has_target || has_path {
            continue;
        }
        job.note_distance(distance);
        if job.attempts >= MAX_MOVE_ATTEMPTS {
            commands.entity(entity).remove::<Repairing>();
            continue;
        }
        let goal = nearest_adjacent_free(&grid, footprint, pos)
            .map(tile_center)
            .unwrap_or(area.center());
        commands.entity(entity).insert(MoveTarget(goal));
        job.attempts += 1;
    }
}

fn advance_repairs(
    mut commands: Commands,
    time: Res<Time>,
    balance: Res<Balance>,
    cards: Res<PlayerCards>,
    mut stockpile: ResMut<Stockpile>,
    repairers: Query<(Entity, &Repairing)>,
    mut buildings: Query<(&mut Health, Option<&mut RepairCredit>), With<Building>>,
) {
    let mut crews: HashMap<Entity, Vec<Entity>> = HashMap::new();
    for (pawn, job) in repairers.iter().filter(|(_, job)| job.working) {
        crews.entry(job.building).or_default().push(pawn);
    }
    let dt = time.delta_secs();
    for (building, crew) in crews {
        let Ok((mut health, credit)) = buildings.get_mut(building) else {
            continue;
        };
        let banked = credit.as_ref().map_or(0.0, |c| c.0);
        let tick = repair_tick(
            health.max - health.current,
            balance.repair_health_per_sec * crew.len() as f32 * dt,
            banked,
            stockpile.wood,
            balance.repair_wood_per_health * repair_cost_multiplier(&cards.collection),
        );
        stockpile.wood -= tick.wood_spent;
        health.current = (health.current + tick.healed).min(health.max);
        match credit {
            Some(mut credit) => credit.0 = tick.credit,
            None => {
                commands.entity(building).insert(RepairCredit(tick.credit));
            }
        }
        if tick.healed <= 0.0 && health.is_wounded() {
            for pawn in crew {
                commands.entity(pawn).remove::<Repairing>();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::sim::Sim;

    const SPOT: IVec2 = IVec2::new(12, 6);

    fn repair_sim(wood: u32) -> Sim {
        Sim::with_balance(|b| {
            b.starting_stock = Stockpile {
                wood,
                gold: 0,
                meat: 0,
            };
            b.repair_wood_per_health = 0.25;
            b.repair_health_per_sec = 12.0;
        })
    }

    fn wood(sim: &Sim) -> u32 {
        sim.resource::<Stockpile>().wood
    }

    fn damage(sim: &mut Sim, building: Entity, amount: f32) {
        sim.edit::<Health>(building, |h| h.current -= amount);
    }

    fn pawn_beside(sim: &mut Sim) -> Entity {
        sim.spawn_player(UnitKind::Pawn, SPOT + IVec2::new(0, -1))
    }

    #[test]
    fn repair_tick_buys_wood_in_whole_units() {
        let tick = repair_tick(100.0, 1.0, 0.0, 10, 0.25);
        assert_eq!(tick.wood_spent, 1);
        assert_eq!(tick.healed, 1.0);
        assert_eq!(tick.credit, 3.0);
        let next = repair_tick(99.0, 1.0, tick.credit, 9, 0.25);
        assert_eq!(next.wood_spent, 0);
        assert_eq!(next.credit, 2.0);
    }

    #[test]
    fn repair_tick_never_heals_past_missing_health() {
        let tick = repair_tick(2.0, 10.0, 0.0, 10, 0.25);
        assert_eq!(tick.healed, 2.0);
        assert_eq!(tick.wood_spent, 1);
    }

    #[test]
    fn repair_tick_stops_without_wood() {
        let tick = repair_tick(50.0, 5.0, 0.0, 0, 0.25);
        assert_eq!(tick.healed, 0.0);
        assert_eq!(tick.wood_spent, 0);
    }

    #[test]
    fn repair_tick_is_free_when_cost_is_zero() {
        let tick = repair_tick(50.0, 5.0, 0.0, 0, 0.0);
        assert_eq!(tick.healed, 5.0);
        assert_eq!(tick.wood_spent, 0);
    }

    #[test]
    fn demolish_refund_is_half_rounded_down() {
        assert_eq!(demolish_refund(40, 0.5), 20);
        assert_eq!(demolish_refund(75, 0.5), 37);
        assert_eq!(demolish_refund(40, 2.0), 40);
    }

    #[test]
    fn castle_and_foundations_cannot_be_repaired_or_demolished() {
        let hurt = Health {
            current: 10.0,
            max: 100.0,
        };
        assert!(!can_repair(BuildingKind::Castle, false, &hurt));
        assert!(!can_repair(BuildingKind::House, true, &hurt));
        assert!(!can_repair(
            BuildingKind::House,
            false,
            &Health::full(100.0)
        ));
        assert!(can_repair(BuildingKind::Tower, false, &hurt));
        assert!(!can_demolish(BuildingKind::Castle, false));
        assert!(!can_demolish(BuildingKind::House, true));
        assert!(can_demolish(BuildingKind::Barracks, false));
    }

    #[test]
    fn repair_restores_health_and_spends_proportional_wood() {
        let mut sim = repair_sim(100);
        let house = sim.spawn_building(BuildingKind::House, SPOT);
        let max = sim.get::<Health>(house).max;
        damage(&mut sim, house, 100.0);
        let pawn = pawn_beside(&mut sim);
        sim.order(&[pawn], OrderKind::Repair(house));
        assert!(sim.run_until(30.0, |sim| sim.get::<Health>(house).current >= max));
        assert_eq!(wood(&sim), 100 - 25);
        sim.run_secs(0.5);
        assert!(!sim.has::<Repairing>(pawn));
        assert_eq!(wood(&sim), 75);
    }

    #[test]
    fn more_pawns_repair_faster() {
        let time_with = |pawns: usize| {
            let mut sim = repair_sim(100);
            let house = sim.spawn_building(BuildingKind::House, SPOT);
            damage(&mut sim, house, 120.0);
            let crew: Vec<Entity> = (0..pawns)
                .map(|i| sim.spawn_player(UnitKind::Pawn, SPOT + IVec2::new(i as i32, -1)))
                .collect();
            sim.order(&crew, OrderKind::Repair(house));
            let mut steps = 0;
            while sim.get::<Health>(house).is_wounded() && steps < 64 * 30 {
                sim.step();
                steps += 1;
            }
            steps
        };
        assert!(time_with(2) < time_with(1));
    }

    #[test]
    fn repair_stops_when_wood_runs_out() {
        let mut sim = repair_sim(5);
        let house = sim.spawn_building(BuildingKind::House, SPOT);
        let max = sim.get::<Health>(house).max;
        damage(&mut sim, house, 100.0);
        let pawn = pawn_beside(&mut sim);
        sim.order(&[pawn], OrderKind::Repair(house));
        sim.step();
        assert!(sim.has::<Repairing>(pawn));
        assert!(sim.run_until(10.0, |sim| !sim.has::<Repairing>(pawn)));
        assert_eq!(wood(&sim), 0);
        assert_eq!(sim.get::<Health>(house).current, max - 100.0 + 20.0);
    }

    #[test]
    fn repair_order_on_castle_is_refused() {
        let mut sim = repair_sim(100);
        let castle = sim.spawn_castle();
        damage(&mut sim, castle, 300.0);
        let hurt = sim.get::<Health>(castle).current;
        let min = crate::buildings::castle_min_tile();
        let pawn = sim.spawn_player(UnitKind::Pawn, min + IVec2::new(0, -1));
        sim.order(&[pawn], OrderKind::Repair(castle));
        sim.step();
        assert!(!sim.has::<Repairing>(pawn));
        sim.run_secs(3.0);
        assert_eq!(sim.get::<Health>(castle).current, hurt);
        assert_eq!(wood(&sim), 100);
    }

    #[test]
    fn repair_order_on_intact_building_is_refused() {
        let mut sim = repair_sim(100);
        let house = sim.spawn_building(BuildingKind::House, SPOT);
        let pawn = pawn_beside(&mut sim);
        sim.order(&[pawn], OrderKind::Repair(house));
        sim.step();
        assert!(!sim.has::<Repairing>(pawn));
    }

    #[test]
    fn new_order_cancels_repair() {
        let mut sim = repair_sim(100);
        let house = sim.spawn_building(BuildingKind::House, SPOT);
        damage(&mut sim, house, 100.0);
        let pawn = pawn_beside(&mut sim);
        sim.order(&[pawn], OrderKind::Repair(house));
        sim.step();
        assert!(sim.has::<Repairing>(pawn));
        sim.move_units(&[pawn], tile_center(IVec2::new(20, 12)));
        sim.step();
        assert!(!sim.has::<Repairing>(pawn));
    }

    #[test]
    fn demolish_refunds_half_the_wood_and_frees_the_grid() {
        let mut sim = repair_sim(0);
        let house = sim.spawn_building(BuildingKind::House, SPOT);
        let size = Balance::default().house.size;
        sim.order(&[], OrderKind::Demolish(house));
        sim.step();
        assert!(!sim.is_alive(house));
        assert_eq!(wood(&sim), Balance::default().house.wood_cost / 2);
        for tile in crate::core::grid::footprint_tiles(SPOT, size) {
            assert!(sim.grid().is_free(tile));
        }
    }

    #[test]
    fn castle_cannot_be_demolished() {
        let mut sim = repair_sim(0);
        let castle = sim.spawn_castle();
        sim.order(&[], OrderKind::Demolish(castle));
        sim.run_secs(0.5);
        assert!(sim.is_alive(castle));
        assert_eq!(wood(&sim), 0);
        assert!(!sim.grid().is_free(crate::buildings::castle_min_tile()));
    }
}
