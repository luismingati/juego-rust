use bevy::ecs::system::SystemState;
use bevy::prelude::*;

use crate::core::rng::GameRng;
use crate::core::sim::Sim;
use crate::rounds::audience::offers::{Realms, Target, draw_offer};
use crate::rounds::audience::visitors::Pact;
use crate::rounds::audience::{AnswerAudience, Audience, Visit};
use crate::rounds::calendar::{BossHistory, calendar};
use crate::rounds::enemy_choice::{EnemyChoice, FactionOption, FactionReward};
use crate::rounds::traits::{WaveTrait, WaveTraits};
use crate::rounds::waves::WaveBalance;
use crate::rounds::{RoundState, WaveSchedule};
use crate::units::Faction;

pub const DAY: u32 = 4;

pub fn plan_day(sim: &mut Sim, round: u32) {
    let mut state = sim.world_mut().resource_mut::<RoundState>();
    while state.round < round {
        state.advance();
    }
    state.round = round;
    sim.start_rounds();
    sim.step();
}

pub fn choose_wave(sim: &mut Sim, round: u32, traits: &[WaveTrait]) {
    let option = FactionOption {
        calendar: calendar(round, &BossHistory::default(), &WaveBalance::default()),
        faction: Faction::Yellow,
        reward: FactionReward::Nothing,
        seed: 7,
        traits: traits
            .iter()
            .copied()
            .fold(WaveTraits::NONE, WaveTraits::with),
        war: None,
    };
    sim.world_mut().resource_mut::<EnemyChoice>().chosen = Some(option);
}

pub fn run_on(round: u32) -> Sim {
    let mut sim = Sim::new_run();
    sim.step();
    choose_wave(&mut sim, round, &[]);
    plan_day(&mut sim, round);
    sim
}

pub fn offer(sim: &mut Sim, pact: Pact) {
    let mut state = SystemState::<Realms>::new(sim.world_mut());
    let realms = state.get(sim.world()).expect("reino");
    let drawn = draw_offer(pact, &realms.realm(), &mut GameRng::seeded(5)).expect("Pacto possível");
    sim.world_mut().resource_mut::<Audience>().visit = Some(Visit {
        visitor: pact.visitor(),
        offers: vec![drawn],
    });
    sim.step();
}

pub fn answer(sim: &mut Sim, answer: AnswerAudience) {
    sim.world_mut().write_message(answer);
    sim.step();
    sim.step();
}

pub fn strike_deal(sim: &mut Sim, pact: Pact, targets: Vec<Target>) {
    offer(sim, pact);
    answer(sim, AnswerAudience::Accept { option: 0, targets });
    assert!(!sim.resource::<Audience>().pending(), "{pact:?} recusado");
}

pub fn wave_traits(sim: &Sim) -> Vec<WaveTrait> {
    let plan = sim.resource::<WaveSchedule>().plan.expect("Onda do dia");
    plan.traits.iter().collect()
}

pub fn wave_points(sim: &Sim) -> f32 {
    sim.resource::<WaveSchedule>()
        .plan
        .expect("Onda do dia")
        .total_points
}
