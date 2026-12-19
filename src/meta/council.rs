use bevy::ecs::message::Messages;
use bevy::prelude::*;

use crate::game::Scenario;
use crate::rounds::RunPhase;
use crate::rounds::restart::RunSetup;

pub struct CouncilPlugin;

impl Plugin for CouncilPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<BeginRun>()
            .add_systems(
                Startup,
                open_council.run_if(resource_equals(Scenario::NewRun)),
            )
            .add_systems(PreUpdate, begin_run.run_if(on_message::<BeginRun>));
    }
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SkipCouncilAtStart;

#[derive(Message, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BeginRun;

fn open_council(world: &mut World) {
    if world.contains_resource::<SkipCouncilAtStart>() {
        world.run_schedule(RunSetup);
    } else {
        world
            .resource_mut::<NextState<RunPhase>>()
            .set(RunPhase::Council);
    }
}

fn begin_run(world: &mut World) {
    world.resource_mut::<Messages<BeginRun>>().clear();
    if *world.resource::<State<RunPhase>>().get() == RunPhase::Council {
        world.run_schedule(RunSetup);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::Board;
    use crate::buildings::Building;
    use crate::core::sim::Sim;

    fn phase(sim: &Sim) -> RunPhase {
        *sim.world().resource::<State<RunPhase>>().get()
    }

    #[test]
    fn new_run_opens_in_the_council_with_an_empty_world() {
        let mut sim = Sim::at_council();
        sim.step();
        assert_eq!(phase(&sim), RunPhase::Council);
        assert_eq!(sim.count::<Building>(), 0);
    }

    #[test]
    fn begin_run_sets_up_the_run_and_enters_planning() {
        let mut sim = Sim::at_council();
        sim.step();
        sim.begin_run();
        assert_eq!(phase(&sim), RunPhase::Planning);
        assert_eq!(sim.count::<Building>(), 1);
        assert_eq!(sim.resource::<Board>(), Board::starting());
    }

    #[test]
    fn begin_run_outside_the_council_is_ignored() {
        let mut sim = Sim::new_run();
        sim.step();
        sim.begin_run();
        assert_eq!(phase(&sim), RunPhase::Planning);
        assert_eq!(sim.count::<Building>(), 1);
    }
}
