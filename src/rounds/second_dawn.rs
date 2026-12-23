use bevy::prelude::*;

use crate::cards::hand::CardPlayed;
use crate::cards::seals::{Card, effect_copies};
use crate::cards::{CardId, Refusal};
use crate::core::balance::Balance;
use crate::game::GameSet;
use crate::rounds::calendar::{BossHistory, calendar};
use crate::rounds::embargo::{Embargoes, next_marked_day};
use crate::rounds::restart::RunSetup;
use crate::rounds::waves::WaveKind;
use crate::rounds::{MorningStep, RoundBalance, RoundState, RunPhase, WaveSchedule};

pub struct SecondDawnPlugin;

impl Plugin for SecondDawnPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SecondDawn>()
            .add_systems(RunSetup, forget_the_dawn)
            .add_systems(
                OnEnter(RunPhase::Planning),
                look_at_today.in_set(MorningStep::Today),
            )
            .add_systems(
                FixedUpdate,
                postpone_the_enemies
                    .in_set(GameSet::Economy)
                    .run_if(in_state(RunPhase::Planning)),
            );
    }
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SecondDawn {
    pub used: bool,
    pub barred_today: bool,
}

impl SecondDawn {
    pub fn refusal(self) -> Option<Refusal> {
        match self {
            Self { used: true, .. } => Some(Refusal::DawnAlreadyUsed),
            Self {
                barred_today: true, ..
            } => Some(Refusal::DawnBarredToday),
            _ => None,
        }
    }
}

pub fn bars_the_dawn(kind: WaveKind) -> bool {
    matches!(kind, WaveKind::Elite | WaveKind::Boss | WaveKind::Rematch)
}

pub fn dawn_days(card: Card, balance: &RoundBalance) -> u32 {
    balance.second_dawn_days * effect_copies(card.seal)
}

fn forget_the_dawn(mut dawn: ResMut<SecondDawn>) {
    *dawn = SecondDawn::default();
}

pub fn look_at_today(schedule: Res<WaveSchedule>, mut dawn: ResMut<SecondDawn>) {
    dawn.barred_today = schedule
        .plan
        .as_ref()
        .is_some_and(|plan| bars_the_dawn(plan.calendar.kind));
}

fn postpone_the_enemies(
    balance: Res<Balance>,
    bosses: Res<BossHistory>,
    mut played: MessageReader<CardPlayed>,
    mut dawn: ResMut<SecondDawn>,
    mut round: ResMut<RoundState>,
    mut schedule: ResMut<WaveSchedule>,
    mut embargoes: ResMut<Embargoes>,
) {
    for play in played.read() {
        if play.card.id != CardId::SecondDawn {
            continue;
        }
        dawn.used = true;
        round.postpone(dawn_days(play.card, &balance.rounds));
        if let Some(plan) = &mut schedule.plan {
            plan.calendar.boss_due = calendar(round.today(), &bosses, &balance.waves).boss_due;
        }
        if let Some(marked) = next_marked_day(round.today(), &bosses, &balance.waves) {
            embargoes.reschedule(marked.day);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::faction::days::{day_after, end_battle, phase, planning_day};
    use crate::cards::hand::{Hand, PlayCard};
    use crate::core::sim::Sim;
    use crate::economy::Treasury;
    use crate::rounds::embargo::EmbargoNotice;
    use crate::rounds::restart::RestartRun;
    use crate::rounds::waves::WavePlan;

    #[test]
    fn the_dawn_waits_for_an_ordinary_day_and_comes_once() {
        let refusal = |used, barred_today| SecondDawn { used, barred_today }.refusal();
        assert_eq!(refusal(false, false), None);
        assert_eq!(refusal(false, true), Some(Refusal::DawnBarredToday));
        assert_eq!(refusal(true, true), Some(Refusal::DawnAlreadyUsed));
        use WaveKind::{Boss, Breather, Elite, Normal, Rematch};
        assert!([Elite, Boss, Rematch].into_iter().all(bars_the_dawn));
        assert!(![Normal, Breather].into_iter().any(bars_the_dawn));
    }

    fn notice_of(sim: &Sim) -> EmbargoNotice {
        sim.resource::<Embargoes>()
            .notice
            .expect("Embargo anunciado")
    }

    fn play_the_dawn(sim: &mut Sim) -> bool {
        sim.world_mut().resource_mut::<Treasury>().gold = 1000;
        *sim.world_mut().resource_mut::<Hand>() = Hand::dealt(vec![CardId::SecondDawn]);
        sim.world_mut().write_message(PlayCard {
            slot_in_hand: 0,
            lot: None,
        });
        sim.step();
        sim.step();
        sim.resource::<Hand>().cards().count() == 0
    }

    fn plan(sim: &Sim) -> WavePlan {
        sim.resource::<WaveSchedule>().plan.unwrap()
    }

    fn kind_of_day(sim: &mut Sim, round: u32) -> WaveKind {
        while sim.resource::<RoundState>().round < round {
            day_after(sim);
        }
        plan(sim).calendar.kind
    }

    #[test]
    fn dawning_on_the_ninth_day_pushes_the_elite_and_the_boss() {
        let mut sim = planning_day(9);
        let today = plan(&sim);
        let embargo = notice_of(&sim);
        assert_eq!(embargo.day, 10);
        assert!(play_the_dawn(&mut sim));
        assert_eq!(notice_of(&sim), EmbargoNotice { day: 11, ..embargo });
        assert_eq!(
            plan(&sim),
            WavePlan {
                calendar: plan(&sim).calendar,
                ..today.clone()
            }
        );
        assert_eq!(plan(&sim).calendar.boss_due, 16);
        day_after(&mut sim);
        let tomorrow = plan(&sim);
        assert_eq!(tomorrow.calendar.round, 10);
        assert_eq!(tomorrow.calendar.position, today.calendar.position);
        assert_eq!(tomorrow.calendar.kind, WaveKind::Normal);
        assert_eq!(kind_of_day(&mut sim, 11), WaveKind::Elite);
        assert_eq!(
            sim.resource::<Embargoes>().on(11),
            Some(notice_of(&sim).embargo)
        );
        assert_eq!(kind_of_day(&mut sim, 15), WaveKind::Breather);
        assert_eq!(kind_of_day(&mut sim, 16), WaveKind::Boss);
        end_battle(&mut sim);
        assert_eq!(phase(&sim), RunPhase::Victory);
        assert_eq!(sim.resource::<BossHistory>().first_fall, Some(16));
    }

    #[test]
    fn the_dawn_is_refused_on_the_elite_day_and_the_second_time() {
        let mut sim = planning_day(9);
        day_after(&mut sim);
        assert_eq!(plan(&sim).calendar.kind, WaveKind::Elite);
        assert!(!play_the_dawn(&mut sim));
        day_after(&mut sim);
        assert!(play_the_dawn(&mut sim));
        day_after(&mut sim);
        assert!(!play_the_dawn(&mut sim));
        assert_eq!(sim.resource::<RoundState>().delay, 1);
    }

    #[test]
    fn the_reign_is_pushed_too_and_a_new_run_starts_on_time() {
        let mut sim = planning_day(17);
        sim.world_mut()
            .resource_mut::<BossHistory>()
            .record_fall(15);
        assert!(play_the_dawn(&mut sim));
        assert_eq!(plan(&sim).calendar.boss_due, 21);
        assert_eq!(kind_of_day(&mut sim, 21), WaveKind::Boss);
        sim.world_mut().write_message(RestartRun);
        sim.step();
        sim.step();
        sim.begin_run();
        assert_eq!(sim.resource::<SecondDawn>(), SecondDawn::default());
        assert_eq!(sim.resource::<RoundState>(), RoundState::default());
    }
}
