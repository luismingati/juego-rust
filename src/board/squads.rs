use bevy::prelude::*;

use crate::board::firstborns::firstborn_squad;
use crate::board::influence::second_life;
use crate::board::legendaries::multiplied_squad;
use crate::board::multipliers::{RunSources, RunState, fielded_boost};
use crate::board::muster::{Muster, TroopStrength, mustered};
use crate::board::stance::stance;
use crate::board::{Board, Lot, Squad, squad_for, squad_origin};
use crate::cards::decrees::recruited;
use crate::core::balance::Balance;
use crate::core::formation::formation_offsets;
use crate::core::text::signed_percent;
use crate::economy::hoard::{Hoard, paid};
use crate::meta::house_rules::ruled_squad;
use crate::meta::loadout::RunLoadout;
use crate::meta::relics::loadout_effects;
use crate::rounds::embargo::{Embargo, TodaysEmbargo};
use crate::rounds::{RunPhase, begin_battle};
use crate::units::{Team, Unit, spawn_player_unit};
use crate::world::map::walkable_rect;

pub struct SquadsPlugin;

impl Plugin for SquadsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(RunPhase::Battle), field_squads.after(begin_battle))
            .add_systems(OnExit(RunPhase::Battle), dismiss_troops);
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SquadMember {
    pub lot: Lot,
}

pub fn mustered_squad<'a>(
    board: &Board,
    lot: Lot,
    run: impl Into<RunSources<'a>>,
    loadout: &RunLoadout,
    gold: u32,
    balance: &Balance,
) -> Option<Squad> {
    let run = run.into();
    let squad = squad_for(board, lot, &balance.board)?;
    let squad = Squad {
        boost: fielded_boost(board, lot, run, balance),
        ..squad
    };
    let squad = recruited(squad, run.decrees, &balance.decrees);
    let squad = paid(squad, gold, run.decrees, &balance.hoard);
    let squad = ruled_squad(squad, loadout.rule(), &balance.lineages);
    let squad = loadout_effects(loadout, balance).reinforced(squad);
    let squad = multiplied_squad(squad, board, lot, &balance.constructions.legendaries);
    let squad = Squad {
        size: squad.size * board.copies(lot),
        ..squad
    };
    let squad = firstborn_squad(squad, board, lot, loadout, &balance.omens);
    Some(Squad {
        boost: second_life(squad.boost, loadout, &balance.omens),
        ..squad
    })
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FieldedSquad {
    pub lot: Lot,
    pub squad: Squad,
    pub requested: u32,
    pub strength: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Crowd {
    pub requested: u32,
    pub fielded: u32,
}

impl Crowd {
    pub fn of(squads: &[FieldedSquad]) -> Self {
        Self {
            requested: squads.iter().map(|fielded| fielded.requested).sum(),
            fielded: squads.iter().map(|fielded| fielded.squad.size).sum(),
        }
    }

    pub fn notice(self) -> Option<String> {
        (self.requested > self.fielded).then(|| {
            format!(
                "Tropas {} de {} · Força extra {}",
                self.requested,
                self.fielded,
                signed_percent(self.requested as f32 / self.fielded.max(1) as f32 - 1.0)
            )
        })
    }
}

pub fn fielded_squads<'a>(
    board: &Board,
    run: impl Into<RunSources<'a>>,
    loadout: &RunLoadout,
    gold: u32,
    balance: &Balance,
    embargo: Option<Embargo>,
) -> Vec<FieldedSquad> {
    let run = run.into();
    let squads: Vec<(Lot, Squad)> = board
        .constructions()
        .filter_map(|(lot, _)| {
            let stance = stance(board, lot, embargo);
            if stance.is_silent() {
                return None;
            }
            let squad = mustered_squad(board, lot, run, loadout, gold, balance)?;
            let boost = squad.boost.weakened(stance.strength(&balance.embargoes));
            Some((lot, Squad { boost, ..squad }))
        })
        .collect();
    let requested: Vec<u32> = squads.iter().map(|(_, squad)| squad.size).collect();
    squads
        .into_iter()
        .zip(mustered(&requested, balance.limits.max_allied_troops))
        .map(|((lot, squad), Muster { size, strength })| FieldedSquad {
            lot,
            squad: Squad { size, ..squad },
            requested: squad.size,
            strength,
        })
        .collect()
}

pub fn field_squads(
    mut commands: Commands,
    board: Res<Board>,
    balance: Res<Balance>,
    run: RunState,
    loadout: Res<RunLoadout>,
    hoard: Res<Hoard>,
    embargo: TodaysEmbargo,
) {
    let bounds = walkable_rect();
    let squads = fielded_squads(
        &board,
        run.sources(),
        &loadout,
        hoard.gold,
        &balance,
        embargo.get(),
    );
    for fielded in squads {
        let FieldedSquad {
            lot,
            squad,
            strength,
            ..
        } = fielded;
        let origin = squad_origin(board.size(), lot);
        for offset in formation_offsets(squad.size as usize, balance.formation_spacing) {
            let pos = (origin + offset).clamp(bounds.min, bounds.max);
            let troop = spawn_player_unit(&mut commands, squad.kind, pos);
            commands.entity(troop).insert((
                SquadMember { lot },
                squad.boost,
                TroopStrength(strength),
            ));
        }
    }
}

pub fn dismiss_troops(mut commands: Commands, units: Query<(Entity, &Team), With<Unit>>) {
    for (entity, team) in &units {
        if *team == Team::Player {
            commands.entity(entity).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::influence::UpgradeKind;
    use crate::board::levels::TroopRank;
    use crate::board::{Construction, ConstructionKind, board_rect, squad_for};
    use crate::core::sim::Sim;
    use crate::economy::Treasury;
    use crate::game::Scenario;
    use crate::rounds::enemy_choice::ChooseFaction;
    use crate::rounds::{RoundState, StartBattle};
    use crate::units::UnitKind;
    use crate::units::combat::{DamageScale, Health};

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
    fn the_notice_of_the_cap_only_shows_above_it() {
        let crowd = |requested, fielded| Crowd { requested, fielded }.notice();
        assert_eq!(crowd(250, 250), None);
        assert_eq!(
            crowd(500, 250).as_deref(),
            Some("Tropas 500 de 250 · Força extra +100%")
        );
    }

    fn overcrowded(revives: u32) -> Sim {
        let mut sim = Sim::build(Scenario::NewRun, |b| {
            b.board.squad_sizes = [500; 3];
            b.board.upgrades.graveyard_revives = revives;
        });
        sim.step();
        sim
    }

    #[test]
    fn five_hundred_requested_troops_enter_as_250_with_twice_the_force() {
        let stats = |size: u32| {
            let mut sim = Sim::build(Scenario::NewRun, |b| b.board.squad_sizes = [size; 3]);
            sim.step();
            let forge = Lot::new(0, 1);
            sim.world_mut()
                .resource_mut::<Board>()
                .place_upgrade(forge, UpgradeKind::Forge);
            start_battle(&mut sim);
            let fielded = troops(&mut sim);
            let (troop, ..) = fielded[0];
            (
                fielded.len(),
                sim.get::<Health>(troop).max,
                sim.get::<DamageScale>(troop).0,
                sim.get::<TroopRank>(troop).healing,
            )
        };
        let (plain, health, damage, healing) = stats(250);
        assert_eq!(plain, 250);
        assert_eq!(stats(500), (250, 2.0 * health, 2.0 * damage, 2.0 * healing));
    }

    #[test]
    fn the_extra_force_multiplies_the_fixed_regeneration() {
        let regen = |size: u32| {
            let mut sim = Sim::build(Scenario::NewRun, |b| b.board.squad_sizes = [size; 3]);
            sim.step();
            sim.world_mut()
                .resource_mut::<Board>()
                .place_upgrade(Lot::new(0, 0), UpgradeKind::Altar);
            start_battle(&mut sim);
            let (troop, ..) = troops(&mut sim)[0];
            sim.edit::<Health>(troop, |h| h.current = 1.0);
            sim.step();
            sim.get::<Health>(troop).current - 1.0
        };
        let plain = regen(250);
        assert!(plain > 0.0);
        assert!((regen(500) - 2.0 * plain).abs() < 1e-3);
    }

    #[test]
    fn a_troop_that_returns_from_the_graveyard_keeps_the_extra_force() {
        let mut sim = overcrowded(1);
        sim.world_mut()
            .resource_mut::<Board>()
            .place_upgrade(Lot::new(0, 0), UpgradeKind::Graveyard);
        start_battle(&mut sim);
        let (troop, ..) = troops(&mut sim)[0];
        let before = sim.get::<Health>(troop);
        sim.edit::<Health>(troop, |h| h.current = 0.0);
        sim.step();
        sim.step();
        assert_eq!(troops(&mut sim).len(), 250);
        assert_eq!(sim.get::<Health>(troop), before);
        assert_eq!(sim.get::<TroopStrength>(troop), TroopStrength(2.0));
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
