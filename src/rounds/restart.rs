use bevy::ecs::message::Messages;
use bevy::ecs::schedule::ScheduleLabel;
use bevy::prelude::*;

use crate::buildings::{Building, Population};
use crate::cards::effects::Unlocks;
use crate::cards::effects::init_player_cards;
use crate::cards::offer::CardOffer;
use crate::cards::powers::{HarvestBoost, PowerCharges, Wildfire};
use crate::core::grid::Grid;
use crate::economy::bounty::RoundGold;
use crate::economy::fill_starting_stock;
use crate::economy::upkeep::{
    RoundSummary, RoundTally, SheepRegrowth, SpawnCounter, SummaryClock, UpkeepOutcome,
};
use crate::game::Scenario;
use crate::rounds::run_stats::RunStats;
use crate::rounds::{PauseState, RoundState, RunPhase, WaveSchedule};
use crate::units::Unit;
use crate::units::troops::Projectile;
use crate::world::map::PropKind;

pub struct RestartPlugin;

impl Plugin for RestartPlugin {
    fn build(&self, app: &mut App) {
        app.init_schedule(RunSetup)
            .add_message::<RestartRun>()
            .add_systems(
                Startup,
                set_up_run.run_if(resource_equals(Scenario::NewRun)),
            )
            .add_systems(PreUpdate, restart_run.run_if(on_message::<RestartRun>));
    }
}

#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
pub struct RunSetup;

#[derive(Message, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RestartRun;

type RunEntity = Or<(
    With<Unit>,
    With<Building>,
    With<PropKind>,
    With<Projectile>,
    With<Wildfire>,
)>;

fn set_up_run(world: &mut World) {
    world.run_schedule(RunSetup);
}

fn restart_run(world: &mut World) {
    world.resource_mut::<Messages<RestartRun>>().clear();
    clear_run_entities(world);
    reset_run_resources(world);
    world
        .resource_mut::<NextState<PauseState>>()
        .set(PauseState::Running);
    if *world.resource::<Scenario>() == Scenario::NewRun {
        world.run_schedule(RunSetup);
    } else {
        world
            .resource_mut::<NextState<RunPhase>>()
            .set(RunPhase::Sandbox);
    }
}

fn clear_run_entities(world: &mut World) {
    let doomed: Vec<Entity> = world
        .query_filtered::<Entity, RunEntity>()
        .iter(world)
        .collect();
    for entity in doomed {
        if let Ok(entity) = world.get_entity_mut(entity) {
            entity.despawn();
        }
    }
}

fn reset<R: Resource + Default>(world: &mut World) {
    world.insert_resource(R::default());
}

fn reset_run_resources(world: &mut World) {
    reset::<Grid>(world);
    reset::<RunStats>(world);
    reset::<RoundState>(world);
    reset::<WaveSchedule>(world);
    reset::<Unlocks>(world);
    reset::<PowerCharges>(world);
    reset::<HarvestBoost>(world);
    reset::<Population>(world);
    reset::<CardOffer>(world);
    reset::<RoundGold>(world);
    reset::<SpawnCounter>(world);
    reset::<RoundTally>(world);
    reset::<UpkeepOutcome>(world);
    reset::<RoundSummary>(world);
    reset::<SummaryClock>(world);
    reset::<SheepRegrowth>(world);
    world
        .run_system_cached(fill_starting_stock)
        .expect("estoque inicial");
    world
        .run_system_cached(init_player_cards)
        .expect("cartas iniciais");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::buildings::BuildingKind;
    use crate::cards::effects::{CardPicked, PlayerCards};
    use crate::cards::{CardCollection, CardId};
    use crate::core::balance::Balance;
    use crate::core::sim::Sim;
    use crate::economy::Stockpile;
    use crate::rounds::StartSiegeNow;
    use crate::units::combat::Health;
    use crate::units::{Team, UnitKind};

    #[derive(Debug, PartialEq)]
    struct Snapshot {
        units: Vec<(Team, UnitKind)>,
        buildings: Vec<(BuildingKind, bool)>,
        props: usize,
        occupied: usize,
        stockpile: Stockpile,
        cards: CardCollection,
        unlocks: Unlocks,
        round: u32,
        phase: RunPhase,
        pause: PauseState,
    }

    fn snapshot(sim: &mut Sim) -> Snapshot {
        let mut units: Vec<(Team, UnitKind)> = sim
            .world_mut()
            .query_filtered::<(&Team, &UnitKind), With<Unit>>()
            .iter(sim.world())
            .map(|(team, kind)| (*team, *kind))
            .collect();
        units.sort_by_key(|(team, kind)| (*team as u8, *kind as u8));
        let buildings = sim
            .world_mut()
            .query::<(&Building, &Health)>()
            .iter(sim.world())
            .map(|(building, health)| (building.kind, health.is_wounded()))
            .collect();
        let props = sim.count::<PropKind>();
        let grid = sim.grid();
        let size = grid.size();
        let occupied = (0..size.x)
            .flat_map(|x| (0..size.y).map(move |y| IVec2::new(x, y)))
            .filter(|tile| !grid.is_free(*tile))
            .count();
        Snapshot {
            units,
            buildings,
            props,
            occupied,
            stockpile: sim.resource::<Stockpile>(),
            cards: sim.world().resource::<PlayerCards>().collection.clone(),
            unlocks: sim.resource::<Unlocks>(),
            round: sim.resource::<RoundState>().round,
            phase: *sim.world().resource::<State<RunPhase>>().get(),
            pause: *sim.world().resource::<State<PauseState>>().get(),
        }
    }

    fn castle(sim: &mut Sim) -> Entity {
        sim.world_mut()
            .query::<(Entity, &Building)>()
            .iter(sim.world())
            .find(|(_, b)| b.kind == BuildingKind::Castle)
            .map(|(e, _)| e)
            .unwrap()
    }

    fn restart(sim: &mut Sim) {
        sim.world_mut().write_message(RestartRun);
        sim.step();
        sim.step();
    }

    fn mess_up_the_run(sim: &mut Sim) {
        sim.world_mut().write_message(CardPicked(CardId::Lancers));
        sim.world_mut().write_message(StartSiegeNow);
        sim.run_secs(3.0);
        sim.spawn_building(BuildingKind::House, IVec2::new(14, 6));
        sim.spawn_enemy(UnitKind::Warrior, IVec2::new(16, 10));
        sim.world_mut().resource_mut::<Stockpile>().gold = 999;
        sim.world_mut().resource_mut::<RoundState>().round = 7;
        sim.world_mut().resource_mut::<RunStats>().enemies_killed = 12;
    }

    #[test]
    fn restart_after_defeat_returns_to_the_initial_state_of_the_run() {
        let mut sim = Sim::new_run();
        sim.step();
        let initial = snapshot(&mut sim);
        assert_eq!(initial.phase, RunPhase::Preparation);
        mess_up_the_run(&mut sim);
        let castle = castle(&mut sim);
        sim.edit::<Health>(castle, |h| h.current = 0.0);
        sim.run_secs(0.1);
        assert_eq!(snapshot(&mut sim).phase, RunPhase::Defeat);

        restart(&mut sim);

        assert_eq!(snapshot(&mut sim), initial);
        assert_eq!(sim.resource::<RunStats>().enemies_killed, 0);
        let balance = sim.resource::<Balance>();
        let left = sim.resource::<RoundState>().preparation_left;
        assert!((left - balance.rounds.first_preparation_secs).abs() < 0.1);
        let plan = sim.resource::<WaveSchedule>().plan.unwrap();
        assert_eq!(plan.round, 1);
    }

    #[test]
    fn restart_from_the_pause_menu_resumes_a_fresh_run() {
        let mut sim = Sim::new_run();
        sim.step();
        let initial = snapshot(&mut sim);
        mess_up_the_run(&mut sim);
        sim.set_paused(true);

        restart(&mut sim);

        assert_eq!(snapshot(&mut sim), initial);
        sim.run_secs(1.0);
        let left = sim.resource::<RoundState>().preparation_left;
        let full = sim.resource::<Balance>().rounds.first_preparation_secs;
        assert!(left < full - 0.5, "the clock should be running again");
    }
}
