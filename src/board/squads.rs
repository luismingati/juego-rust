use bevy::prelude::*;

use crate::board::legendaries::citadel_squad;
use crate::board::refinements::amplified_construction_boost;
use crate::board::stance::stance;
use crate::board::{Board, Lot, Squad, squad_for, squad_origin};
use crate::cards::decrees::{Decrees, great_work_factor, recruited};
use crate::core::balance::Balance;
use crate::core::formation::formation_offsets;
use crate::economy::hoard::{Hoard, paid};
use crate::meta::lineage::lineage_squad;
use crate::meta::loadout::RunLoadout;
use crate::meta::relics::loadout_effects;
use crate::rounds::RunPhase;
use crate::rounds::embargo::{Embargo, TodaysEmbargo};
use crate::units::decree_effects::troop_room;
use crate::units::{Team, Unit, spawn_player_unit};
use crate::world::map::walkable_rect;

pub struct SquadsPlugin;

impl Plugin for SquadsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(RunPhase::Battle), field_squads)
            .add_systems(OnExit(RunPhase::Battle), dismiss_troops);
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SquadMember {
    pub lot: Lot,
}

pub fn mustered_squad(
    board: &Board,
    lot: Lot,
    decrees: &Decrees,
    loadout: &RunLoadout,
    gold: u32,
    balance: &Balance,
) -> Option<Squad> {
    let squad = squad_for(board, lot, &balance.board)?;
    let works = great_work_factor(decrees, &balance.decrees);
    let squad = Squad {
        boost: amplified_construction_boost(board, lot, &balance.board, works),
        ..squad
    };
    let squad = recruited(squad, decrees, &balance.decrees);
    let squad = paid(squad, gold, decrees, &balance.hoard);
    let squad = lineage_squad(squad, loadout.lineage, &balance.lineages);
    let squad = loadout_effects(loadout, balance).reinforced(squad);
    Some(citadel_squad(
        squad,
        board,
        lot,
        &balance.constructions.legendaries,
    ))
}

pub fn fielded_squads(
    board: &Board,
    decrees: &Decrees,
    loadout: &RunLoadout,
    gold: u32,
    balance: &Balance,
    embargo: Option<Embargo>,
) -> Vec<(Lot, Squad)> {
    let mut fielded = 0;
    let mut squads = Vec::new();
    for (lot, _) in board.constructions() {
        let stance = stance(board, lot, embargo);
        if stance.is_silent() {
            continue;
        }
        let Some(squad) = mustered_squad(board, lot, decrees, loadout, gold, balance) else {
            continue;
        };
        let size = squad.size.min(troop_room(fielded, &balance.limits));
        fielded += size;
        let strength = stance.strength(&balance.embargoes);
        let boost = squad.boost.weakened(strength);
        squads.push((
            lot,
            Squad {
                size,
                boost,
                ..squad
            },
        ));
    }
    squads
}

pub fn field_squads(
    mut commands: Commands,
    board: Res<Board>,
    balance: Res<Balance>,
    decrees: Res<Decrees>,
    loadout: Res<RunLoadout>,
    hoard: Res<Hoard>,
    embargo: TodaysEmbargo,
) {
    let bounds = walkable_rect();
    let squads = fielded_squads(
        &board,
        &decrees,
        &loadout,
        hoard.gold,
        &balance,
        embargo.get(),
    );
    for (lot, squad) in squads {
        let size = squad.size;
        let origin = squad_origin(board.size(), lot);
        for offset in formation_offsets(size as usize, balance.formation_spacing) {
            let pos = (origin + offset).clamp(bounds.min, bounds.max);
            let troop = spawn_player_unit(&mut commands, squad.kind, pos);
            commands
                .entity(troop)
                .insert((SquadMember { lot }, squad.boost));
        }
    }
}

fn dismiss_troops(mut commands: Commands, units: Query<(Entity, &Team), With<Unit>>) {
    for (entity, team) in &units {
        if *team == Team::Player {
            commands.entity(entity).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::{Construction, ConstructionKind, board_rect, squad_for};
    use crate::core::sim::Sim;
    use crate::economy::Treasury;
    use crate::game::Scenario;
    use crate::rounds::enemy_choice::ChooseFaction;
    use crate::rounds::{RoundState, StartBattle};
    use crate::units::UnitKind;
    use crate::units::combat::Health;

    fn phase(sim: &Sim) -> RunPhase {
        *sim.world().resource::<State<RunPhase>>().get()
    }

    fn troops(sim: &mut Sim) -> Vec<(Entity, UnitKind, SquadMember)> {
        sim.world_mut()
            .query::<(Entity, &UnitKind, &Team, &SquadMember)>()
            .iter(sim.world())
            .filter(|(_, _, team, _)| **team == Team::Player)
            .map(|(entity, kind, _, member)| (entity, *kind, *member))
            .collect()
    }

    fn enemies(sim: &mut Sim) -> Vec<Entity> {
        sim.world_mut()
            .query_filtered::<(Entity, &Team), With<Unit>>()
            .iter(sim.world())
            .filter(|(_, team)| **team == Team::Enemy)
            .map(|(entity, _)| entity)
            .collect()
    }

    fn start_battle(sim: &mut Sim) {
        sim.world_mut().write_message(StartBattle);
        sim.step();
        sim.step();
        assert_eq!(phase(sim), RunPhase::Battle);
    }

    #[test]
    fn barracks_fields_its_squad_when_the_battle_starts_and_it_leaves_at_the_end() {
        let mut sim = Sim::new_run();
        sim.step();
        assert!(troops(&mut sim).is_empty());
        start_battle(&mut sim);
        let board = sim.resource::<Board>();
        let lot = board.center();
        let balance = sim.resource::<Balance>();
        let squad = squad_for(&board, lot, &balance.board).unwrap();
        let fielded = troops(&mut sim);
        assert_eq!(fielded.len(), squad.size as usize);
        let edge = board_rect(board.size()).max.x;
        for (entity, kind, member) in &fielded {
            assert_eq!(*kind, UnitKind::Warrior);
            assert_eq!(member.lot, lot);
            assert!(sim.pos(*entity).x > edge);
        }
        sim.run_until(30.0, |sim| {
            for enemy in enemies(sim) {
                sim.edit::<Health>(enemy, |h| h.current = 0.0);
            }
            phase(sim) != RunPhase::Battle
        });
        sim.step();
        assert_eq!(phase(&sim), RunPhase::Spoils);
        let allies = sim
            .world_mut()
            .query_filtered::<&Team, With<Unit>>()
            .iter(sim.world())
            .filter(|team| **team == Team::Player)
            .count();
        assert_eq!(allies, 0);
    }

    #[test]
    fn squad_marches_out_beats_a_weak_wave_and_the_round_pays_out() {
        let mut sim = Sim::build(Scenario::NewRun, |b| b.waves.first_round_budget = 4.0);
        sim.step();
        let gold = sim.resource::<Treasury>().gold;
        start_battle(&mut sim);
        let start_x = troops(&mut sim)
            .iter()
            .map(|(entity, ..)| sim.pos(*entity).x)
            .fold(f32::MIN, f32::max);
        let mut farthest = start_x;
        let won = sim.run_until(60.0, |sim| {
            for (entity, ..) in troops(sim) {
                farthest = farthest.max(sim.pos(entity).x);
            }
            phase(sim) == RunPhase::Spoils
        });
        assert!(won);
        assert!(farthest > start_x + 4.0 * crate::world::map::TILE);
        assert_eq!(sim.resource::<RoundState>().last_leak, 0.0);
        let castle = sim
            .world_mut()
            .query::<(&crate::buildings::Building, &Health)>()
            .iter(sim.world())
            .map(|(_, health)| *health)
            .next()
            .unwrap();
        assert!(!castle.is_wounded());
        sim.world_mut().write_message(ChooseFaction { option: 0 });
        sim.run_until(1.0, |sim| phase(sim) == RunPhase::Planning);
        assert_eq!(sim.resource::<RoundState>().round, 2);
        let earned = sim.resource::<Treasury>().gold - gold;
        let balance = sim.resource::<Balance>();
        assert!(earned > balance.rounds.round_income, "earned {earned}");
    }

    #[test]
    fn every_troop_building_on_the_board_fields_a_squad() {
        let mut sim = Sim::new_run();
        sim.step();
        let kinds = [
            ConstructionKind::Lancery,
            ConstructionKind::Archery,
            ConstructionKind::Monastery,
            ConstructionKind::Tower,
        ];
        for (x, kind) in kinds.into_iter().enumerate() {
            sim.world_mut().resource_mut::<Board>().place(
                Lot::new(x as u32 % 3, 2 - x as u32 / 3),
                Construction::new(kind),
            );
        }
        sim.step();
        start_battle(&mut sim);
        let mut fielded: Vec<UnitKind> = troops(&mut sim).iter().map(|(_, k, _)| *k).collect();
        fielded.sort_by_key(|k| *k as u8);
        fielded.dedup();
        assert_eq!(
            fielded,
            vec![
                UnitKind::Warrior,
                UnitKind::Lancer,
                UnitKind::Archer,
                UnitKind::Monk
            ]
        );
    }
}
