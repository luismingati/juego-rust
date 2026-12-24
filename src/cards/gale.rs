use bevy::ecs::query::QueryData;
use bevy::prelude::*;

use crate::cards::CardId;
use crate::cards::copies::copy_strength;
use crate::cards::power_force::{PowerBalance, power_values};
use crate::cards::powers::casting::suffer_power;
use crate::cards::powers::marks::{Mark, MarkTexts};
use crate::cards::powers::{Cast, PowerUsed, use_powers};
use crate::core::balance::Balance;
use crate::core::formation::formation_offsets;
use crate::core::grid::Grid;
use crate::game::GameSet;
use crate::rounds::{WaveEnemy, entry_position};
use crate::units::battle_cry::FormationSlot;
use crate::units::combat::Target;
use crate::units::control::{Pushed, Stunned, renewed, yields_to_control};
use crate::units::damage::{Defenses, HitLedger};
use crate::units::flight::Fleeing;
use crate::units::siege::{Breach, March};
use crate::units::troops::{HealTarget, Nocked};
use crate::units::{MoveTarget, Path, Team, Unit};
use crate::world::map::walkable_rect;

pub const MARKS: Option<MarkTexts> = Some([
    "Fere quem ele leva",
    "Atordoa por 2 s na entrada",
    "Leva também o Chefe",
]);

const ENTRY_STUN_SECS: f32 = 2.0;

pub struct GalePlugin;

impl Plugin for GalePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            blow_the_wave_back.in_set(GameSet::Orders).after(use_powers),
        );
    }
}

pub fn gale_damage(copies: u32, blow: f32, balance: &PowerBalance) -> Option<f32> {
    Mark::Fifth
        .reached(copies)
        .then(|| power_values(CardId::ArrowRain, blow, copy_strength(copies), balance).amount)
}

fn carries(cast: &Cast, team: Team, enemy: Option<&WaveEnemy>) -> bool {
    yields_to_control(team, enemy) || (team == Team::Enemy && cast.reached(Mark::Twentieth))
}

pub fn blown_positions(entry: Vec2, count: usize, spacing: f32, field: Rect) -> Vec<Vec2> {
    formation_offsets(count, spacing)
        .into_iter()
        .map(|offset| (entry + offset).clamp(field.min, field.max))
        .collect()
}

#[derive(QueryData)]
#[query_data(mutable)]
struct Blown {
    entity: Entity,
    team: &'static Team,
    transform: &'static mut Transform,
    enemy: Option<&'static WaveEnemy>,
    slot: Option<&'static FormationSlot>,
    stunned: Option<&'static Stunned>,
    defenses: Defenses,
}

fn blow_the_wave_back(
    mut commands: Commands,
    mut used: MessageReader<PowerUsed>,
    balance: Res<Balance>,
    grid: Res<Grid>,
    mut units: Query<Blown, (With<Unit>, Without<Fleeing>)>,
    mut ledger: HitLedger,
) {
    for PowerUsed(cast) in used.read() {
        if cast.card != CardId::Gale {
            continue;
        }
        let mut carried: Vec<Entity> = units
            .iter()
            .filter(|unit| !unit.defenses.health.is_dead() && carries(cast, *unit.team, unit.enemy))
            .map(|unit| unit.entity)
            .collect();
        carried.sort();
        if let Some(damage) = gale_damage(cast.copies, cast.blow, &balance.cards.powers) {
            carried.retain(|enemy| {
                units.get_mut(*enemy).is_ok_and(|mut unit| {
                    !suffer_power(
                        &mut commands,
                        *enemy,
                        &mut unit.defenses,
                        damage,
                        &mut ledger,
                    )
                })
            });
        }
        let landings = blown_positions(
            entry_position(&grid),
            carried.len(),
            balance.formation_spacing,
            walkable_rect(),
        );
        for (enemy, landing) in carried.into_iter().zip(landings) {
            if let Ok(mut unit) = units.get_mut(enemy) {
                land(&mut commands, &mut unit, landing);
                if cast.reached(Mark::Tenth) && yields_to_control(*unit.team, unit.enemy) {
                    let stun = renewed(unit.stunned, ENTRY_STUN_SECS);
                    commands.entity(enemy).insert(stun);
                }
            }
        }
    }
}

fn land(commands: &mut Commands, unit: &mut BlownItem, landing: Vec2) {
    unit.transform.translation.x = landing.x;
    unit.transform.translation.y = landing.y;
    let mut landed = commands.entity(unit.entity);
    landed.remove::<(
        Target,
        HealTarget,
        MoveTarget,
        Path,
        March,
        Breach,
        Nocked,
        Pushed,
    )>();
    if let Some(slot) = unit.slot {
        landed.insert(MoveTarget(slot.0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::effects::PlayerCards;
    use crate::cards::powers::drill::{holding, missing_health, sturdy, use_power};
    use crate::cards::powers::marks::power_marks;
    use crate::cards::powers::{PowerCharges, RechargePowers, UsePower};
    use crate::core::sim::Sim;
    use crate::rounds::bosses::Boss;
    use crate::rounds::waves::EnemySpec;
    use crate::units::UnitKind;
    use crate::units::combat::Health;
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

    const FAR_TILE: IVec2 = IVec2::new(4, 8);

    fn foe(sim: &mut Sim) -> Entity {
        let foe = sim.spawn_enemy(UnitKind::Warrior, FAR_TILE);
        sturdy(sim, foe);
        foe
    }

    fn boss(sim: &mut Sim) -> Entity {
        let boss = foe(sim);
        sim.world_mut().entity_mut(boss).insert(WaveEnemy {
            spec: EnemySpec::boss(Boss::Conqueror),
            position: 15,
        });
        boss
    }

    #[track_caller]
    fn assert_lost(sim: &Sim, unit: Entity, expected: f32) {
        let lost = missing_health(sim, unit);
        assert!((lost - expected).abs() < 0.1, "{lost} != {expected}");
    }

    #[test]
    fn with_five_copies_it_hurts_whoever_it_carries_and_the_copies_add_strength() {
        for (copies, expected) in [(4, 0.0), (5, 40.0), (6, 48.0), (10, 80.0)] {
            let mut sim = holding(CardId::Gale, copies);
            let carried = foe(&mut sim);
            let stays = boss(&mut sim);
            let ally = sim.spawn_player(UnitKind::Warrior, IVec2::new(2, 2));
            use_power(&mut sim, 0, None);
            assert_lost(&sim, carried, expected);
            assert_lost(&sim, stays, 0.0);
            assert_lost(&sim, ally, 0.0);
        }
    }

    #[test]
    fn every_use_in_the_same_step_hurts() {
        let mut sim = holding(CardId::Gale, 5);
        let carried = foe(&mut sim);
        for _ in 0..3 {
            sim.world_mut().write_message(UsePower {
                slot: 0,
                target: None,
            });
        }
        sim.step();
        assert_eq!(uses(&sim), 2);
        assert_lost(&sim, carried, 120.0);
        sim.run_secs(0.5);
        assert_lost(&sim, carried, 120.0);
    }

    #[test]
    fn whoever_the_wind_kills_falls_where_it_stood_and_counts_as_one_kill() {
        let mut sim = holding(CardId::Gale, 5);
        let frail = sim.spawn_enemy(UnitKind::Warrior, FAR_TILE);
        sim.edit::<Health>(frail, |health| health.current = 10.0);
        let mut kills = sim
            .world()
            .resource::<Messages<EnemyKilled>>()
            .get_cursor_current();
        for _ in 0..2 {
            sim.world_mut().write_message(UsePower {
                slot: 0,
                target: None,
            });
        }
        let mut credited = Vec::new();
        for _ in 0..3 {
            sim.step();
            let messages = sim.world().resource::<Messages<EnemyKilled>>();
            credited.extend(kills.read(messages).copied());
        }
        assert!(!sim.is_alive(frail));
        assert_eq!(credited.len(), 1);
        assert!(credited[0].position.x < entry_position(sim.grid()).x - 300.0);
    }

    #[test]
    fn with_ten_copies_whoever_lands_at_the_entry_is_stunned_for_two_seconds() {
        for (copies, stunned) in [(9, false), (10, true)] {
            let mut sim = holding(CardId::Gale, copies);
            let carried = foe(&mut sim);
            let stays = boss(&mut sim);
            use_power(&mut sim, 0, None);
            assert!(sim.pos(carried).distance(entry_position(sim.grid())) < 100.0);
            assert_eq!(sim.has::<Stunned>(carried), stunned, "{copies}");
            assert!(!sim.has::<Stunned>(stays));
            sim.run_secs(1.9);
            assert_eq!(sim.has::<Stunned>(carried), stunned, "{copies}");
            sim.run_secs(0.2);
            assert!(!sim.has::<Stunned>(carried));
        }
    }

    #[test]
    fn with_twenty_copies_the_boss_goes_too_hurt_but_never_stunned() {
        for (copies, goes) in [(19, false), (20, true)] {
            let mut sim = holding(CardId::Gale, copies);
            let boss = boss(&mut sim);
            let before = sim.pos(boss);
            use_power(&mut sim, 0, None);
            let entry = entry_position(sim.grid());
            assert_eq!(sim.pos(boss).distance(entry) < 100.0, goes, "{copies}");
            assert_eq!(sim.pos(boss).distance(before) < 16.0, !goes, "{copies}");
            assert_lost(&sim, boss, if goes { 160.0 } else { 0.0 });
            assert!(!sim.has::<Stunned>(boss));
        }
    }

    #[test]
    fn the_three_marks_are_told_in_order() {
        let texts: Vec<&str> = power_marks(CardId::Gale)
            .iter()
            .map(|mark| mark.text)
            .collect();
        assert_eq!(
            texts,
            [
                "Fere quem ele leva",
                "Atordoa por 2 s na entrada",
                "Leva também o Chefe",
            ]
        );
    }
}
