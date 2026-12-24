use bevy::prelude::*;

use crate::cards::CardId;
use crate::cards::powers::marks::MarkTexts;
use crate::cards::powers::{PowerUsed, use_powers};
use crate::core::balance::Balance;
use crate::core::formation::formation_offsets;
use crate::core::grid::Grid;
use crate::game::GameSet;
use crate::rounds::{WaveEnemy, entry_position};
use crate::units::battle_cry::FormationSlot;
use crate::units::combat::{Health, Target};
use crate::units::control::Pushed;
use crate::units::flight::Fleeing;
use crate::units::siege::{Breach, March};
use crate::units::troops::{HealTarget, Nocked};
use crate::units::{MoveTarget, Path, Team, Unit};
use crate::world::map::walkable_rect;

pub const MARKS: Option<MarkTexts> = None;

pub struct GalePlugin;

impl Plugin for GalePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            blow_the_wave_back.in_set(GameSet::Orders).after(use_powers),
        );
    }
}

pub fn blown_positions(entry: Vec2, count: usize, spacing: f32, field: Rect) -> Vec<Vec2> {
    formation_offsets(count, spacing)
        .into_iter()
        .map(|offset| (entry + offset).clamp(field.min, field.max))
        .collect()
}

type Blown<'a> = (
    Entity,
    &'a Team,
    &'a Health,
    &'a mut Transform,
    Option<&'a WaveEnemy>,
    Option<&'a FormationSlot>,
);

fn blow_the_wave_back(
    mut commands: Commands,
    mut used: MessageReader<PowerUsed>,
    balance: Res<Balance>,
    grid: Res<Grid>,
    mut units: Query<Blown, (With<Unit>, Without<Fleeing>)>,
) {
    if !used.read().any(|PowerUsed(cast)| cast.card == CardId::Gale) {
        return;
    }
    let mut carried: Vec<Entity> = units
        .iter()
        .filter(|(_, team, health, _, enemy, _)| {
            let boss = enemy.is_some_and(|enemy| enemy.spec.is_boss());
            **team == Team::Enemy && !health.is_dead() && !boss
        })
        .map(|(entity, ..)| entity)
        .collect();
    carried.sort();
    let landings = blown_positions(
        entry_position(&grid),
        carried.len(),
        balance.formation_spacing,
        walkable_rect(),
    );
    for (entity, landing) in carried.into_iter().zip(landings) {
        let Ok((_, _, _, mut transform, _, slot)) = units.get_mut(entity) else {
            continue;
        };
        transform.translation.x = landing.x;
        transform.translation.y = landing.y;
        let mut unit = commands.entity(entity);
        unit.remove::<(
            Target,
            HealTarget,
            MoveTarget,
            Path,
            March,
            Breach,
            Nocked,
            Pushed,
        )>();
        if let Some(slot) = slot {
            unit.insert(MoveTarget(slot.0));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::effects::PlayerCards;
    use crate::cards::powers::{PowerCharges, RechargePowers, UsePower};
    use crate::core::sim::Sim;
    use crate::rounds::bosses::Boss;
    use crate::rounds::waves::EnemySpec;
    use crate::units::UnitKind;
    use crate::units::kills::EnemyKilled;
    use crate::units::role::Role;

    fn stormy_sim() -> Sim {
        let mut sim = Sim::with_balance(|b| b.detection_radius = 0.0);
        let slots = sim.resource::<Balance>().cards.max_power_slots;
        sim.world_mut()
            .resource_mut::<PlayerCards>()
            .collection
            .take_power(CardId::Gale, slots);
        sim
    }

    fn blow(sim: &mut Sim) {
        sim.world_mut().write_message(UsePower {
            slot: 0,
            target: None,
        });
        sim.step();
    }

    fn uses(sim: &Sim) -> u32 {
        let cards = sim.resource::<PlayerCards>();
        sim.resource::<PowerCharges>()
            .remaining(&cards.collection, 0)
    }

    #[test]
    fn landings_spread_out_and_stay_inside_the_field() {
        let field = Rect::new(0.0, 0.0, 2000.0, 2000.0);
        let landings = blown_positions(Vec2::splat(1000.0), 30, 40.0, field);
        assert_eq!(landings.len(), 30);
        for (index, landing) in landings.iter().enumerate() {
            assert!(field.contains(*landing));
            assert!(landings[..index].iter().all(|other| other != landing));
        }
    }

    #[test]
    fn a_runner_at_the_castle_goes_back_to_the_entry_unhurt() {
        let mut sim = stormy_sim();
        let runner = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(4, 8));
        let wounded = Health {
            current: 30.0,
            max: 90.0,
        };
        let prey = sim.spawn_player(UnitKind::Warrior, IVec2::new(2, 2));
        sim.world_mut().entity_mut(runner).insert((
            Role::Runner,
            wounded,
            Target(prey),
            Nocked::default(),
        ));
        blow(&mut sim);
        let entry = entry_position(sim.grid());
        assert!(sim.pos(runner).distance(entry) < 100.0);
        assert_eq!(sim.get::<Health>(runner), wounded);
        assert_eq!(sim.get::<Role>(runner), Role::Runner);
        assert!(!sim.has::<Pushed>(runner));
        assert!(sim.world().resource::<Messages<EnemyKilled>>().is_empty());
    }

    #[test]
    fn the_boss_and_the_allies_stay_where_they_are() {
        let mut sim = stormy_sim();
        let boss = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(6, 8));
        sim.world_mut().entity_mut(boss).insert(WaveEnemy {
            spec: EnemySpec::boss(Boss::Guardian),
            position: 15,
        });
        let ally = sim.spawn_player(UnitKind::Warrior, IVec2::new(4, 4));
        let before = [sim.pos(boss), sim.pos(ally)];
        blow(&mut sim);
        for (unit, spot) in [boss, ally].into_iter().zip(before) {
            assert!(sim.pos(unit).distance(spot) < 16.0);
        }
    }

    #[test]
    fn it_blows_once_until_the_powers_recharge() {
        let mut sim = stormy_sim();
        assert_eq!(uses(&sim), 1);
        blow(&mut sim);
        assert_eq!(uses(&sim), 0);
        let late = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(4, 8));
        blow(&mut sim);
        assert!(sim.pos(late).x < entry_position(sim.grid()).x - 300.0);
        sim.world_mut().write_message(RechargePowers);
        sim.step();
        assert_eq!(uses(&sim), 1);
    }
}
