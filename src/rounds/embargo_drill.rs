use bevy::prelude::*;

use crate::core::sim::Sim;
use crate::rounds::audience::AnswerAudience;
use crate::rounds::embargo::{Embargo, EmbargoNotice, Embargoes};
use crate::rounds::enemy_choice::ChooseFaction;
use crate::rounds::{LeaveSpoils, RoundState, RunPhase, StartBattle, WaveEnemy};
use crate::units::combat::Health;

pub fn phase(sim: &Sim) -> RunPhase {
    *sim.world().resource::<State<RunPhase>>().get()
}

pub fn send<M: Message>(sim: &mut Sim, message: M) {
    sim.world_mut().write_message(message);
    sim.step();
    sim.step();
}

pub fn planning_on(day: u32) -> Sim {
    let mut sim = Sim::new();
    sim.spawn_castle();
    sim.world_mut().resource_mut::<RoundState>().round = day;
    sim.start_rounds();
    send(&mut sim, AnswerAudience::Refuse);
    sim
}

pub fn notice(sim: &Sim) -> Option<EmbargoNotice> {
    sim.world().resource::<Embargoes>().notice
}

pub fn impose(sim: &mut Sim, embargo: Embargo) {
    let day = sim.world().resource::<RoundState>().round;
    sim.world_mut()
        .insert_resource(Embargoes::announced(embargo, day));
}

pub fn start_battle(sim: &mut Sim) {
    send(sim, StartBattle);
    assert_eq!(phase(sim), RunPhase::Battle);
}

pub fn win_battle(sim: &mut Sim) {
    let won = sim.run_until(120.0, |sim| {
        let enemies: Vec<Entity> = sim
            .world_mut()
            .query_filtered::<Entity, With<WaveEnemy>>()
            .iter(sim.world())
            .collect();
        for enemy in enemies {
            sim.edit::<Health>(enemy, |health| health.current = 0.0);
        }
        phase(sim) == RunPhase::Spoils
    });
    assert!(won);
}

pub fn next_planning(sim: &mut Sim) {
    sim.world_mut().write_message(ChooseFaction { option: 0 });
    sim.world_mut().write_message(LeaveSpoils);
    assert!(sim.run_until(2.0, |sim| phase(sim) == RunPhase::Planning));
    send(sim, AnswerAudience::Refuse);
}

pub fn pass_the_day(sim: &mut Sim) {
    start_battle(sim);
    win_battle(sim);
    next_planning(sim);
}
