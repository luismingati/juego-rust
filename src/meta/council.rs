use bevy::ecs::message::Messages;
use bevy::prelude::*;

use crate::cards::effects::DealtCollection;
use crate::game::Scenario;
use crate::rounds::RunPhase;
use crate::rounds::restart::RunSetup;

pub struct CouncilPlugin;

impl Plugin for CouncilPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<BeginRun>()
            .add_message::<ChooseCouncilTab>()
            .init_resource::<CouncilTab>()
            .add_systems(OnEnter(RunPhase::Council), open_first_tab)
            .add_systems(
                Update,
                choose_council_tab.run_if(in_state(RunPhase::Council)),
            )
            .add_systems(
                Startup,
                open_council
                    .after(DealtCollection)
                    .run_if(resource_equals(Scenario::NewRun)),
            )
            .add_systems(PreUpdate, begin_run.run_if(on_message::<BeginRun>));
    }
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SkipCouncilAtStart;

#[derive(Message, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BeginRun;

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CouncilTab {
    #[default]
    Realm,
    Trials,
    Chronicles,
}

impl CouncilTab {
    pub const ALL: [Self; 3] = [Self::Realm, Self::Trials, Self::Chronicles];

    pub fn title(self) -> &'static str {
        match self {
            Self::Realm => "Reino",
            Self::Trials => "Provações",
            Self::Chronicles => "Crônicas",
        }
    }
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChooseCouncilTab(pub CouncilTab);

fn open_first_tab(mut tab: ResMut<CouncilTab>) {
    *tab = CouncilTab::default();
}

fn choose_council_tab(mut choices: MessageReader<ChooseCouncilTab>, mut tab: ResMut<CouncilTab>) {
    for choice in choices.read() {
        if *tab != choice.0 {
            *tab = choice.0;
        }
    }
}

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
    use crate::meta::profile::Profile;
    use crate::rounds::restart::RestartRun;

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
        assert_eq!(
            sim.resource::<Board>().without_terrains(),
            Board::starting()
        );
    }

    #[test]
    fn begin_run_outside_the_council_is_ignored() {
        let mut sim = Sim::new_run();
        sim.step();
        sim.begin_run();
        assert_eq!(phase(&sim), RunPhase::Planning);
        assert_eq!(sim.count::<Building>(), 1);
    }

    fn tab(sim: &Sim) -> CouncilTab {
        sim.resource::<CouncilTab>()
    }

    fn choose_tab(sim: &mut Sim, wanted: CouncilTab) {
        sim.world_mut().write_message(ChooseCouncilTab(wanted));
        sim.step();
    }

    #[test]
    fn the_council_opens_on_the_first_tab() {
        let mut sim = Sim::at_council();
        sim.step();
        assert_eq!(tab(&sim), CouncilTab::Realm);
        assert_eq!(CouncilTab::ALL[0], CouncilTab::Realm);
    }

    #[test]
    fn choosing_a_tab_shows_it() {
        let mut sim = Sim::at_council();
        sim.step();
        choose_tab(&mut sim, CouncilTab::Chronicles);
        assert_eq!(tab(&sim), CouncilTab::Chronicles);
        choose_tab(&mut sim, CouncilTab::Realm);
        assert_eq!(tab(&sim), CouncilTab::Realm);
    }

    #[test]
    fn the_run_begins_from_the_chronicles_tab_too() {
        let mut sim = Sim::at_council();
        sim.step();
        choose_tab(&mut sim, CouncilTab::Chronicles);
        sim.begin_run();
        assert_eq!(phase(&sim), RunPhase::Planning);
    }

    #[test]
    fn coming_back_to_the_council_opens_the_first_tab_again() {
        let mut sim = Sim::at_council();
        sim.step();
        choose_tab(&mut sim, CouncilTab::Chronicles);
        sim.begin_run();
        sim.world_mut().write_message(RestartRun);
        sim.step();
        sim.step();
        assert_eq!(phase(&sim), RunPhase::Council);
        assert_eq!(tab(&sim), CouncilTab::Realm);
    }

    #[test]
    fn choosing_a_tab_leaves_the_profile_untouched() {
        let mut sim = Sim::at_council();
        sim.step();
        let before = sim.resource::<Profile>();
        choose_tab(&mut sim, CouncilTab::Chronicles);
        assert_eq!(sim.resource::<Profile>(), before);
    }
}
