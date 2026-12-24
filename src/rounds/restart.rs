use bevy::ecs::message::Messages;
use bevy::ecs::schedule::ScheduleLabel;
use bevy::prelude::*;

use crate::board::terrain::VeinDust;
use crate::board::{Board, BoardBuilding};
use crate::buildings::Building;
use crate::buildings::works::Works;
use crate::cards::effects::init_player_cards;
use crate::cards::hand::Hand;
use crate::cards::powers::PowerCharges;
use crate::cards::powers::aftermath::PowerAftermath;
use crate::cards::reserve::Reserve;
use crate::cards::run_rules::CardTally;
use crate::core::grid::Grid;
use crate::economy::bounty::RoundGold;
use crate::economy::fill_starting_gold;
use crate::game::Scenario;
use crate::meta::feats::RunFeats;
use crate::meta::omens::OmenChoice;
use crate::meta::victory_news::VictoryNews;
use crate::rounds::ark::Ark;
use crate::rounds::audience::seer::SeerMarks;
use crate::rounds::audience::{Audience, AudienceLog};
use crate::rounds::battle_report::BattleReport;
use crate::rounds::calendar::BossHistory;
use crate::rounds::embargo::Embargoes;
use crate::rounds::enemy_choice::EnemyChoice;
use crate::rounds::run_effects::RunEffects;
use crate::rounds::run_stats::{RunDamage, RunStats};
use crate::rounds::trait_choice::TraitChoice;
use crate::rounds::traits::PermanentTraits;
use crate::rounds::{PauseState, RoundState, RunPhase, WaveSchedule};
use crate::units::Unit;
use crate::units::troops::Projectile;
use crate::world::map::PropKind;

pub struct RestartPlugin;

impl Plugin for RestartPlugin {
    fn build(&self, app: &mut App) {
        app.init_schedule(RunSetup)
            .add_message::<RestartRun>()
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
    With<BoardBuilding>,
    With<PropKind>,
    With<Projectile>,
    With<PowerAftermath>,
)>;

fn restart_run(world: &mut World) {
    world.resource_mut::<Messages<RestartRun>>().clear();
    clear_run_entities(world);
    reset_run_resources(world);
    world
        .resource_mut::<NextState<PauseState>>()
        .set(PauseState::Running);
    let phase = match *world.resource::<Scenario>() {
        Scenario::NewRun => RunPhase::Council,
        Scenario::Blank => RunPhase::Sandbox,
    };
    world.resource_mut::<NextState<RunPhase>>().set(phase);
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
    reset::<Board>(world);
    reset::<VeinDust>(world);
    reset::<Works>(world);
    reset::<RunStats>(world);
    reset::<RunDamage>(world);
    reset::<RunFeats>(world);
    reset::<VictoryNews>(world);
    reset::<RoundState>(world);
    reset::<BossHistory>(world);
    reset::<WaveSchedule>(world);
    reset::<PowerCharges>(world);
    reset::<Hand>(world);
    reset::<Reserve>(world);
    reset::<CardTally>(world);
    reset::<RoundGold>(world);
    reset::<EnemyChoice>(world);
    reset::<Embargoes>(world);
    reset::<RunEffects>(world);
    reset::<Audience>(world);
    reset::<AudienceLog>(world);
    reset::<SeerMarks>(world);
    reset::<PermanentTraits>(world);
    reset::<TraitChoice>(world);
    reset::<Ark>(world);
    reset::<OmenChoice>(world);
    reset::<BattleReport>(world);
    world
        .run_system_cached(fill_starting_gold)
        .expect("ouro inicial");
    world
        .run_system_cached(init_player_cards)
        .expect("cartas iniciais");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::{Construction, ConstructionKind, Lot};
    use crate::buildings::BuildingKind;
    use crate::cards::decree_choice::DecreeChoice;
    use crate::cards::decrees::Decree;
    use crate::cards::effects::PlayerCards;
    use crate::cards::{CardCollection, CardId};
    use crate::core::sim::Sim;
    use crate::economy::Treasury;
    use crate::rounds::StartBattle;
    use crate::rounds::traits::WaveTrait;
    use crate::units::combat::Health;
    use crate::units::{Team, UnitKind};

    #[derive(Debug, PartialEq)]
    struct Snapshot {
        units: Vec<(Team, UnitKind)>,
        buildings: Vec<(BuildingKind, bool)>,
        board: Board,
        board_buildings: usize,
        props: usize,
        occupied: usize,
        treasury: Treasury,
        cards: CardCollection,
        decree_choice: DecreeChoice,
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
        let board_buildings = sim.count::<BoardBuilding>();
        let grid = sim.grid();
        let size = grid.size();
        let occupied = (0..size.x)
            .flat_map(|x| (0..size.y).map(move |y| IVec2::new(x, y)))
            .filter(|tile| !grid.is_free(*tile))
            .count();
        Snapshot {
            units,
            buildings,
            board: sim.resource::<Board>().without_terrains(),
            board_buildings,
            props,
            occupied,
            treasury: sim.resource::<Treasury>(),
            cards: sim.world().resource::<PlayerCards>().collection.clone(),
            decree_choice: sim.resource::<DecreeChoice>(),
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

    fn restart_and_begin(sim: &mut Sim) {
        restart(sim);
        assert_eq!(snapshot(sim).phase, RunPhase::Council);
        sim.begin_run();
    }

    fn mess_up_the_run(sim: &mut Sim) {
        sim.world_mut()
            .resource_mut::<PlayerCards>()
            .collection
            .take_power(CardId::WarCry, 4);
        sim.world_mut()
            .resource_mut::<Board>()
            .place(Lot::new(0, 0), Construction::new(ConstructionKind::Tower));
        sim.world_mut().write_message(StartBattle);
        sim.run_secs(3.0);
        sim.spawn_building(BuildingKind::Tower, IVec2::new(14, 6));
        sim.spawn_enemy(UnitKind::Warrior, IVec2::new(16, 10));
        sim.world_mut().resource_mut::<Treasury>().gold = 999;
        sim.world_mut().resource_mut::<RoundState>().round = 7;
        sim.world_mut()
            .insert_resource(DecreeChoice::offering(&Decree::ALL[..3]));
        sim.world_mut().insert_resource(TraitChoice::offering([
            WaveTrait::Swift,
            WaveTrait::Profane,
        ]));
        sim.world_mut()
            .resource_mut::<PermanentTraits>()
            .add(WaveTrait::Armored);
        sim.world_mut().resource_mut::<BossHistory>().record_fall(6);
        sim.world_mut().resource_mut::<BossHistory>().survivor = Some(Health::full(700.0));
        sim.world_mut().resource_mut::<RunStats>().enemies_killed = 12;
    }

    #[test]
    fn restart_after_defeat_returns_to_the_initial_state_of_the_run() {
        let mut sim = Sim::new_run();
        sim.step();
        let initial = snapshot(&mut sim);
        assert_eq!(initial.phase, RunPhase::Planning);
        mess_up_the_run(&mut sim);
        let castle = castle(&mut sim);
        sim.edit::<Health>(castle, |h| h.current = 0.0);
        sim.run_secs(0.1);
        assert_eq!(snapshot(&mut sim).phase, RunPhase::Defeat);

        restart_and_begin(&mut sim);

        assert_eq!(snapshot(&mut sim), initial);
        assert_eq!(sim.resource::<RunStats>().enemies_killed, 0);
        assert_eq!(sim.resource::<BossHistory>(), BossHistory::default());
        assert!(sim.resource::<PermanentTraits>().is_empty());
        assert!(!sim.resource::<TraitChoice>().pending());
        let plan = sim.resource::<WaveSchedule>().plan.unwrap();
        assert_eq!(plan.calendar.round, 1);
    }

    #[test]
    fn restart_from_the_pause_menu_resumes_a_fresh_run() {
        let mut sim = Sim::new_run();
        sim.step();
        let initial = snapshot(&mut sim);
        mess_up_the_run(&mut sim);
        sim.set_paused(true);

        restart_and_begin(&mut sim);

        assert_eq!(snapshot(&mut sim), initial);
        sim.world_mut().write_message(StartBattle);
        sim.run_secs(0.5);
        assert_eq!(snapshot(&mut sim).phase, RunPhase::Battle);
    }

    #[test]
    fn restart_returns_to_the_council_with_the_run_cleared() {
        let mut sim = Sim::new_run();
        sim.step();
        mess_up_the_run(&mut sim);

        restart(&mut sim);

        let council = snapshot(&mut sim);
        assert_eq!(council.phase, RunPhase::Council);
        assert!(council.units.is_empty());
        assert!(council.buildings.is_empty());
        assert_eq!(council.occupied, 0);
        assert_eq!(council.round, 1);
    }
}
