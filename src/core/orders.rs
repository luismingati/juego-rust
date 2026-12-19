use bevy::prelude::*;

use crate::buildings::BuildingKind;
use crate::core::balance::Balance;
use crate::game::GameSet;
use crate::units::combat::Health;
use crate::units::{MoveTarget, Path, Unit, UnitKind};
use crate::world::map::walkable_rect;

pub struct OrdersPlugin;

impl Plugin for OrdersPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Order>()
            .add_systems(FixedUpdate, apply_orders.in_set(GameSet::Orders));
    }
}

#[derive(Message, Clone, Debug, PartialEq)]
pub struct Order {
    pub units: Vec<Entity>,
    pub kind: OrderKind,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum OrderKind {
    Move(Vec2),
    AttackMove(Vec2),
    Attack(Entity),
    Stop,
    HoldPosition,
    Gather(Entity),
    Build { kind: BuildingKind, tile: IVec2 },
    Construct(Entity),
    CancelFoundation(Entity),
    Train { building: Entity, unit: UnitKind },
    CancelTraining { building: Entity, index: usize },
    SetRallyPoint { building: Entity, point: Vec2 },
    Repair(Entity),
    Demolish(Entity),
    UsePower { slot: usize, target: Option<Vec2> },
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub enum ActiveOrder {
    Move(Vec2),
    AttackMove(Vec2),
    Attack(Entity),
}

impl ActiveOrder {
    pub fn destination(self) -> Option<Vec2> {
        match self {
            ActiveOrder::Move(destination) | ActiveOrder::AttackMove(destination) => {
                Some(destination)
            }
            ActiveOrder::Attack(_) => None,
        }
    }
}

pub fn formation_offsets(count: usize, spacing: f32) -> Vec<Vec2> {
    if count == 0 {
        return Vec::new();
    }
    let columns = (count as f32).sqrt().ceil() as usize;
    let rows = count.div_ceil(columns);
    let center = Vec2::new((columns - 1) as f32, (rows - 1) as f32) / 2.0;
    (0..count)
        .map(|i| {
            let cell = Vec2::new((i % columns) as f32, (i / columns) as f32);
            let offset = (cell - center) * spacing;
            Vec2::new(offset.x, -offset.y)
        })
        .collect()
}

pub fn formation_targets(
    units: &[(Entity, Vec2)],
    target: Vec2,
    spacing: f32,
) -> Vec<(Entity, Vec2)> {
    let mut sorted = units.to_vec();
    sorted.sort_by(|a, b| a.1.x.total_cmp(&b.1.x).then(b.1.y.total_cmp(&a.1.y)));
    let bounds = walkable_rect();
    let offsets = formation_offsets(sorted.len(), spacing);
    sorted
        .into_iter()
        .zip(offsets)
        .map(|((entity, _), offset)| (entity, (target + offset).clamp(bounds.min, bounds.max)))
        .collect()
}

fn apply_orders(
    mut commands: Commands,
    mut orders: MessageReader<Order>,
    balance: Res<Balance>,
    units: Query<&Transform, With<Unit>>,
    victims: Query<&Transform, With<Health>>,
) {
    for order in orders.read() {
        if let OrderKind::Attack(victim) = order.kind {
            let Ok(victim_transform) = victims.get(victim) else {
                continue;
            };
            let victim_pos = victim_transform.translation.truncate();
            for entity in order.units.iter().filter(|e| units.contains(**e)) {
                commands
                    .entity(*entity)
                    .remove::<Path>()
                    .insert((MoveTarget(victim_pos), ActiveOrder::Attack(victim)));
            }
            continue;
        }
        let (target, make_order): (Vec2, fn(Vec2) -> ActiveOrder) = match order.kind {
            OrderKind::Move(target) => (target, ActiveOrder::Move),
            OrderKind::AttackMove(target) => (target, ActiveOrder::AttackMove),
            OrderKind::Stop | OrderKind::HoldPosition => {
                for entity in &order.units {
                    if let Ok(mut entity) = commands.get_entity(*entity) {
                        entity.remove::<(MoveTarget, Path, ActiveOrder)>();
                    }
                }
                continue;
            }
            OrderKind::Attack(_)
            | OrderKind::Gather(_)
            | OrderKind::Build { .. }
            | OrderKind::Construct(_)
            | OrderKind::CancelFoundation(_)
            | OrderKind::Train { .. }
            | OrderKind::CancelTraining { .. }
            | OrderKind::SetRallyPoint { .. }
            | OrderKind::Repair(_)
            | OrderKind::Demolish(_)
            | OrderKind::UsePower { .. } => continue,
        };
        let positioned: Vec<(Entity, Vec2)> = order
            .units
            .iter()
            .filter_map(|e| units.get(*e).ok().map(|t| (*e, t.translation.truncate())))
            .collect();
        for (entity, destination) in
            formation_targets(&positioned, target, balance.formation_spacing)
        {
            commands
                .entity(entity)
                .insert((MoveTarget(destination), make_order(destination)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formation_of_zero_is_empty() {
        assert!(formation_offsets(0, 10.0).is_empty());
    }

    #[test]
    fn formation_of_one_is_on_target() {
        assert_eq!(formation_offsets(1, 10.0), vec![Vec2::ZERO]);
    }

    #[test]
    fn formation_is_centered_and_spread_out() {
        for count in [2, 4, 5, 7, 9] {
            let offsets = formation_offsets(count, 10.0);
            assert_eq!(offsets.len(), count);
            for (i, a) in offsets.iter().enumerate() {
                for b in &offsets[i + 1..] {
                    assert!(a.distance(*b) >= 10.0 - 1e-3);
                }
            }
        }
        let square: Vec2 = formation_offsets(4, 10.0).into_iter().sum();
        assert!(square.length() < 1e-4);
    }
}
