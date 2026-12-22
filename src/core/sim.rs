use bevy::ecs::component::Mutable;
use bevy::ecs::schedule::SingleThreadedExecutor;
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use bevy::time::TimeUpdateStrategy;

use crate::buildings::{BuildingKind, castle_min_tile, spawn_building};
use crate::core::balance::Balance;
use crate::core::grid::{Grid, ring_around, tile_center};
use crate::core::rng::GameRng;
use crate::game::{GameLogicPlugin, Scenario};
use crate::meta::council::{BeginRun, SkipCouncilAtStart};
use crate::meta::omens::{Omen, OmenStart};
use crate::rounds::{PauseState, RunPhase};
use crate::units::{Faction, MoveTarget, Team, UnitKind, spawn_player_unit, spawn_unit};

pub const SIM_SEED: u64 = 42;
pub const STEPS_PER_SEC: f32 = 64.0;

pub struct Sim {
    pub app: App,
}

impl Default for Sim {
    fn default() -> Self {
        Self::new()
    }
}

fn run_schedules_on_one_thread(app: &mut App) {
    let mut schedules = app.world_mut().resource_mut::<Schedules>();
    for (_, schedule) in schedules.iter_mut() {
        schedule.set_executor(SingleThreadedExecutor::new());
    }
}

impl Sim {
    pub fn new() -> Self {
        Self::build(Scenario::Blank, |_| {})
    }

    pub fn new_run() -> Self {
        Self::build(Scenario::NewRun, |_| {})
    }

    pub fn new_run_with(omen: Omen) -> Self {
        Self::build_with(omen, |_| {})
    }

    pub fn build_with(omen: Omen, edit: impl FnOnce(&mut Balance)) -> Self {
        Self::assemble(Scenario::NewRun, edit, true, OmenStart::Given(omen))
    }

    pub fn new_run_offering(omens: &[Omen]) -> Self {
        let start = OmenStart::Offered(omens.to_vec());
        Self::assemble(Scenario::NewRun, |_| {}, true, start)
    }

    pub fn with_balance(edit: impl FnOnce(&mut Balance)) -> Self {
        Self::build(Scenario::Blank, edit)
    }

    pub fn at_council() -> Self {
        Self::assemble(Scenario::NewRun, |_| {}, false, OmenStart::Declined)
    }

    pub fn build(scenario: Scenario, edit: impl FnOnce(&mut Balance)) -> Self {
        Self::assemble(scenario, edit, true, OmenStart::Declined)
    }

    fn assemble(
        scenario: Scenario,
        edit: impl FnOnce(&mut Balance),
        skip_council: bool,
        omen: OmenStart,
    ) -> Self {
        let mut balance = Balance::default();
        edit(&mut balance);
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .insert_resource(TimeUpdateStrategy::FixedTimesteps(1))
            .insert_resource(GameRng::seeded(SIM_SEED))
            .insert_resource(omen)
            .insert_resource(balance);
        if skip_council {
            app.insert_resource(SkipCouncilAtStart);
        }
        app.add_plugins(GameLogicPlugin { scenario });
        run_schedules_on_one_thread(&mut app);
        app.update();
        Self { app }
    }

    pub fn begin_run(&mut self) {
        self.world_mut().write_message(BeginRun);
        self.step();
    }

    pub fn start_rounds(&mut self) {
        self.world_mut()
            .resource_mut::<NextState<RunPhase>>()
            .set(RunPhase::Planning);
        self.step();
    }

    pub fn set_paused(&mut self, paused: bool) {
        let state = if paused {
            PauseState::Paused
        } else {
            PauseState::Running
        };
        self.world_mut()
            .resource_mut::<NextState<PauseState>>()
            .set(state);
        self.step();
    }

    pub fn world(&self) -> &World {
        self.app.world()
    }

    pub fn world_mut(&mut self) -> &mut World {
        self.app.world_mut()
    }

    pub fn step(&mut self) {
        self.app.update();
    }

    pub fn run_secs(&mut self, secs: f32) {
        let steps = (secs * STEPS_PER_SEC).round() as usize;
        for _ in 0..steps {
            self.step();
        }
    }

    pub fn run_until(&mut self, max_secs: f32, mut done: impl FnMut(&mut Sim) -> bool) -> bool {
        let steps = (max_secs * STEPS_PER_SEC).round() as usize;
        for _ in 0..steps {
            if done(self) {
                return true;
            }
            self.step();
        }
        done(self)
    }

    pub fn spawn_player(&mut self, kind: UnitKind, tile: IVec2) -> Entity {
        let pos = tile_center(tile);
        let mut commands = self.world_mut().commands();
        let entity = spawn_player_unit(&mut commands, kind, pos);
        self.world_mut().flush();
        entity
    }

    pub fn spawn_enemy(&mut self, kind: UnitKind, tile: IVec2) -> Entity {
        let pos = tile_center(tile);
        let mut commands = self.world_mut().commands();
        let entity = spawn_unit(&mut commands, kind, Team::Enemy, Faction::Red, pos);
        self.world_mut().flush();
        entity
    }

    pub fn spawn_building(&mut self, kind: BuildingKind, min: IVec2) -> Entity {
        let entity = self
            .world_mut()
            .resource_scope(|world, mut grid: Mut<Grid>| {
                let balance = world.resource::<Balance>().clone();
                let mut commands = world.commands();
                spawn_building(&mut commands, &mut grid, &balance, kind, min)
            });
        self.world_mut().flush();
        entity
    }

    pub fn spawn_castle(&mut self) -> Entity {
        self.spawn_building(BuildingKind::Castle, castle_min_tile())
    }

    pub fn block_area(&mut self, min: IVec2, size: IVec2) -> Entity {
        let blocker = self.world_mut().spawn(Name::new("Blocker")).id();
        self.world_mut()
            .resource_mut::<Grid>()
            .occupy(min, size, blocker);
        blocker
    }

    #[cfg(test)]
    pub fn close_the_court(&mut self) {
        self.world_mut()
            .resource_mut::<crate::rounds::audience::AudienceLog>()
            .last_due = u32::MAX;
    }

    pub fn hold_the_line(&mut self) -> Entity {
        let corner = IVec2::new(1, 18);
        let blocker = self.world_mut().spawn(Name::new("Pen")).id();
        let mut grid = self.world_mut().resource_mut::<Grid>();
        for tile in ring_around(corner, IVec2::ONE) {
            if grid.in_bounds(tile) {
                grid.occupy(tile, IVec2::ONE, blocker);
            }
        }
        self.spawn_player(UnitKind::Monk, corner)
    }

    pub fn walk_to(&mut self, unit: Entity, target: Vec2) {
        self.world_mut().entity_mut(unit).insert(MoveTarget(target));
    }

    pub fn grid(&self) -> &Grid {
        self.world().resource::<Grid>()
    }

    pub fn pos(&self, entity: Entity) -> Vec2 {
        self.world()
            .get::<Transform>(entity)
            .map(|t| t.translation.truncate())
            .expect("entidade sem Transform")
    }

    pub fn has<C: Component>(&self, entity: Entity) -> bool {
        self.world().get::<C>(entity).is_some()
    }

    pub fn get<C: Component + Clone>(&self, entity: Entity) -> C {
        self.world()
            .get::<C>(entity)
            .cloned()
            .expect("componente ausente")
    }

    pub fn edit<C: Component<Mutability = Mutable>>(
        &mut self,
        entity: Entity,
        f: impl FnOnce(&mut C),
    ) {
        let mut component = self
            .world_mut()
            .get_mut::<C>(entity)
            .expect("componente ausente");
        f(&mut component);
    }

    pub fn resource<R: Resource + Clone>(&self) -> R {
        self.world().resource::<R>().clone()
    }

    pub fn is_alive(&self, entity: Entity) -> bool {
        self.world().get_entity(entity).is_ok()
    }

    pub fn count<C: Component>(&mut self) -> usize {
        self.world_mut()
            .query_filtered::<(), With<C>>()
            .iter(self.app.world())
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blank_sim_has_empty_grid_and_no_units() {
        let mut sim = Sim::new();
        assert_eq!(sim.count::<crate::units::Unit>(), 0);
        assert!(sim.grid().is_free(IVec2::new(6, 9)));
    }

    #[test]
    fn new_run_places_castle_on_grid_without_troops() {
        let mut sim = Sim::new_run();
        assert!(!sim.grid().is_free(IVec2::new(6, 10)));
        assert_eq!(sim.count::<crate::units::Unit>(), 0);
    }

    #[test]
    fn same_seed_gives_same_rng_state() {
        let mut a = Sim::new();
        let mut b = Sim::new();
        let x = a.world_mut().resource_mut::<GameRng>().next_u64();
        let y = b.world_mut().resource_mut::<GameRng>().next_u64();
        assert_eq!(x, y);
    }
}
