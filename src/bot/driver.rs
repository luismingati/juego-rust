use std::sync::atomic::{AtomicUsize, Ordering};

use bevy::prelude::*;

use crate::board::Board;
use crate::board::levels::{ChooseSpecialization, pending_specialization, specialization_options};
use crate::board::refinements::{ChooseRefinement, pending_refinement};
use crate::bot::policy::{Move, Policy, next_move};
use crate::bot::powers::{CryWatch, cry_volley};
use crate::bot::report::{RoundRecord, RunOutcome, RunRecord};
use crate::bot::view::PlanningView;
use crate::buildings::{Building, BuildingKind};
use crate::cards::CardId;
use crate::cards::decree_choice::{ChooseDecree, DECREE_OPTIONS, DecreeChoice};
use crate::cards::decrees::Decrees;
use crate::cards::effects::PlayerCards;
use crate::cards::hand::{Hand, PlayCard, RerollHand};
use crate::cards::powers::{PowerCharges, ReplacePower};
use crate::cards::reserve::{PlayReserved, ReplacePowerWithReserved, Reserve, StashCard};
use crate::core::balance::Balance;
use crate::core::rng::GameRng;
use crate::core::sim::{STEPS_PER_SEC, Sim};
use crate::economy::Treasury;
use crate::economy::interest::interest_limit;
use crate::meta::loadout::RunLoadout;
use crate::rounds::enemy_choice::{ChooseFaction, EnemyChoice};
use crate::rounds::speed::{BattleSpeed, CycleBattleSpeed};
use crate::rounds::waves::wave_preview;
use crate::rounds::{LeaveSpoils, RoundState, RunPhase, StartBattle, WaveEnemy, WaveSchedule};
use crate::units::battle_cry::BattleStage;
use crate::units::combat::Health;

const BOT_RNG_SALT: u64 = 0x9E37_79B9_7F4A_7C15;
const MAX_MOVES_PER_ROUND: usize = 200;
const MAX_CHOICES_PER_ROUND: usize = 50;
const MAX_BATTLE_UPDATES: usize = 40_000;
const MAX_IDLE_UPDATES: usize = 2_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RunConfig {
    pub policy: Policy,
    pub seed: u64,
    pub crest: u32,
}

pub struct BotRun {
    pub sim: Sim,
    rng: GameRng,
    record: RunRecord,
    ended: bool,
}

pub fn play_run(config: RunConfig) -> RunRecord {
    let mut run = BotRun::start(config);
    while !run.finished() {
        run.advance();
    }
    run.finish()
}

pub fn play_runs(policy: Policy, crest: u32, seeds: &[u64], threads: usize) -> Vec<RunRecord> {
    let next = AtomicUsize::new(0);
    let play_queued = || {
        let mut played = Vec::new();
        while let Some((index, seed)) = next_seed(&next, seeds) {
            let config = RunConfig {
                policy,
                seed,
                crest,
            };
            played.push((index, play_run(config)));
        }
        played
    };
    let mut records: Vec<(usize, RunRecord)> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..threads.clamp(1, seeds.len().max(1)))
            .map(|_| scope.spawn(play_queued))
            .collect();
        workers
            .into_iter()
            .flat_map(|worker| worker.join().expect("run do bot falhou"))
            .collect()
    });
    records.sort_by_key(|(index, _)| *index);
    records.into_iter().map(|(_, record)| record).collect()
}

fn next_seed(next: &AtomicUsize, seeds: &[u64]) -> Option<(usize, u64)> {
    let index = next.fetch_add(1, Ordering::Relaxed);
    seeds.get(index).map(|seed| (index, *seed))
}

pub fn phase(sim: &Sim) -> RunPhase {
    *sim.world().resource::<State<RunPhase>>().get()
}

pub fn castle_health(sim: &mut Sim) -> Health {
    sim.world_mut()
        .query::<(&Building, &Health)>()
        .iter(sim.world())
        .find(|(building, _)| building.kind == BuildingKind::Castle)
        .map_or(
            Health {
                current: 0.0,
                max: 0.0,
            },
            |(_, health)| *health,
        )
}

pub fn observe(sim: &mut Sim) -> PlanningView {
    let castle = castle_health(sim);
    let world = sim.world();
    let balance = world.resource::<Balance>();
    let loadout = world.resource::<RunLoadout>();
    let board = world.resource::<Board>();
    let decrees = world.resource::<Decrees>();
    let hand = world.resource::<Hand>();
    let waves = loadout.crest_rules(balance).waves(&balance.waves);
    let round = world.resource::<RoundState>().round;
    let cap = interest_limit(round, decrees, board, loadout, balance);
    PlanningView {
        round,
        gold: world.resource::<Treasury>().gold,
        hand: hand.slots.clone(),
        reserve: world.resource::<Reserve>().spaces().to_vec(),
        reroll_price: hand.reroll_price(balance, loadout),
        board: board.clone(),
        decrees: decrees.clone(),
        powers: world.resource::<PlayerCards>().collection.clone(),
        castle,
        wave: world
            .resource::<WaveSchedule>()
            .plan
            .as_ref()
            .map(|plan| wave_preview(plan, &waves)),
        interest_goal: balance.rounds.interest_step.saturating_mul(cap),
    }
}

fn enemy_positions(sim: &mut Sim) -> Vec<Vec2> {
    sim.world_mut()
        .query_filtered::<(&Transform, &Health), With<WaveEnemy>>()
        .iter(sim.world())
        .filter(|(_, health)| !health.is_dead())
        .map(|(transform, _)| transform.translation.truncate())
        .collect()
}

impl BotRun {
    pub fn start(config: RunConfig) -> Self {
        Self::start_with(config, |_| {})
    }

    fn start_with(config: RunConfig, edit: impl FnOnce(&mut Balance)) -> Self {
        let mut sim = Sim::at_council_on_one_thread();
        sim.step();
        sim.world_mut()
            .insert_resource(GameRng::seeded(config.seed));
        sim.world_mut().resource_mut::<RunLoadout>().crest = config.crest;
        edit(&mut sim.world_mut().resource_mut::<Balance>());
        sim.begin_run();
        Self {
            sim,
            rng: GameRng::seeded(config.seed ^ BOT_RNG_SALT),
            record: RunRecord {
                policy: config.policy,
                seed: config.seed,
                crest: config.crest,
                outcome: RunOutcome::Stalled,
                final_round: 1,
                rounds: Vec::new(),
                offered: Vec::new(),
                played: Vec::new(),
            },
            ended: false,
        }
    }

    pub fn finished(&self) -> bool {
        self.ended
            || matches!(
                phase(&self.sim),
                RunPhase::Victory | RunPhase::Retired | RunPhase::Defeat
            )
    }

    pub fn advance(&mut self) {
        let before = phase(&self.sim);
        match before {
            RunPhase::Planning => self.plan(),
            RunPhase::Battle => self.fight(),
            RunPhase::Spoils => self.collect_spoils(),
            RunPhase::Victory | RunPhase::Retired | RunPhase::Defeat => return,
            RunPhase::Council | RunPhase::Sandbox => {}
        }
        if !self.leave(before) {
            self.ended = true;
        }
    }

    pub fn finish(mut self) -> RunRecord {
        self.record.final_round = self.sim.world().resource::<RoundState>().round;
        self.record.outcome = match phase(&self.sim) {
            RunPhase::Victory | RunPhase::Retired => RunOutcome::Victory,
            RunPhase::Defeat => RunOutcome::Defeat,
            _ => RunOutcome::Stalled,
        };
        self.record
    }

    fn leave(&mut self, before: RunPhase) -> bool {
        let limit = MAX_IDLE_UPDATES as f32 / STEPS_PER_SEC;
        self.sim.run_until(limit, |sim| phase(sim) != before)
    }

    fn send<M: Message>(&mut self, message: M) {
        self.sim.world_mut().write_message(message);
        self.sim.step();
        self.sim.step();
    }

    fn hand(&self) -> Hand {
        self.sim.resource::<Hand>()
    }

    fn plan(&mut self) {
        let dealt: Vec<CardId> = self.hand().cards().collect();
        self.record.offered.extend(dealt);
        for _ in 0..MAX_MOVES_PER_ROUND {
            self.settle_choices();
            let view = observe(&mut self.sim);
            let cards = self.sim.world().resource::<Balance>().cards;
            match next_move(self.record.policy, &view, &cards, &mut self.rng) {
                Move::Battle => break,
                Move::Reroll => self.reroll(),
                Move::Play { slot, lot } => self.play(
                    slot,
                    PlayCard {
                        slot_in_hand: slot,
                        lot,
                    },
                ),
                Move::ReplacePower { slot, discard } => self.play(
                    slot,
                    ReplacePower {
                        slot_in_hand: slot,
                        discard,
                    },
                ),
                Move::Stash { slot, space } => self.send(StashCard {
                    slot_in_hand: slot,
                    space,
                }),
                Move::PlayReserved { space, lot } => {
                    self.play_reserved(space, PlayReserved { space, lot })
                }
                Move::ReplacePowerWithReserved { space, discard } => {
                    self.play_reserved(space, ReplacePowerWithReserved { space, discard })
                }
            }
        }
        self.settle_choices();
        let record = RoundRecord {
            round: self.sim.world().resource::<RoundState>().round,
            castle: castle_health(&mut self.sim),
            gold_saved: self.sim.world().resource::<Treasury>().gold,
        };
        self.record.rounds.push(record);
        self.sim.world_mut().write_message(StartBattle);
    }

    fn play<M: Message>(&mut self, slot: usize, message: M) {
        let Some(card) = self.hand().card(slot) else {
            return;
        };
        self.send(message);
        if self.hand().card(slot).is_none() {
            self.record.played.push(card);
        }
    }

    fn play_reserved<M: Message>(&mut self, space: usize, message: M) {
        let Some(card) = self.sim.resource::<Reserve>().card(space) else {
            return;
        };
        self.send(message);
        if self.sim.resource::<Reserve>().card(space).is_none() {
            self.record.played.push(card);
        }
    }

    fn reroll(&mut self) {
        let kept = self.hand().legendary();
        self.send(RerollHand);
        let dealt: Vec<CardId> = self
            .hand()
            .cards()
            .filter(|card| Some(*card) != kept)
            .collect();
        self.record.offered.extend(dealt);
    }

    fn settle_choices(&mut self) {
        for _ in 0..MAX_CHOICES_PER_ROUND {
            let board = self.sim.resource::<Board>();
            if self.sim.resource::<DecreeChoice>().pending() {
                let option = self.rng.below(DECREE_OPTIONS);
                self.send(ChooseDecree { option });
            } else if let Some((lot, _, offered)) = pending_refinement(&board) {
                let refinement = offered[self.rng.below(offered.len())];
                self.send(ChooseRefinement { lot, refinement });
            } else if let Some((lot, construction)) = pending_specialization(&board) {
                let Some(options) = specialization_options(construction.kind) else {
                    return;
                };
                let specialization = options[self.rng.below(options.len())];
                self.send(ChooseSpecialization {
                    lot,
                    specialization,
                });
            } else {
                return;
            }
        }
    }

    fn fight(&mut self) {
        let mut watch = CryWatch::default();
        for _ in 0..MAX_BATTLE_UPDATES {
            if phase(&self.sim) != RunPhase::Battle {
                return;
            }
            if self.sim.resource::<BattleSpeed>() != BattleSpeed::Quadruple {
                self.sim.world_mut().write_message(CycleBattleSpeed);
            }
            if watch.sounded(self.sim.resource::<BattleStage>()) {
                self.use_powers();
            }
            self.sim.step();
        }
        self.ended = true;
    }

    fn use_powers(&mut self) {
        let enemies = enemy_positions(&mut self.sim);
        let world = self.sim.world();
        let volley = cry_volley(
            &world.resource::<PlayerCards>().collection,
            world.resource::<PowerCharges>(),
            &enemies,
        );
        for shot in volley {
            self.sim.world_mut().write_message(shot);
        }
    }

    fn collect_spoils(&mut self) {
        self.sim.step();
        let options = self.sim.world().resource::<EnemyChoice>().options.len();
        if options == 0 {
            self.sim.world_mut().write_message(LeaveSpoils);
        } else {
            let option = self.rng.below(options);
            self.sim.world_mut().write_message(ChooseFaction { option });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::CardId;
    use crate::cards::decrees::Decree;
    use crate::world::map::TILE;

    fn config(policy: Policy, seed: u64) -> RunConfig {
        RunConfig {
            policy,
            seed,
            crest: 0,
        }
    }

    fn advance_to(run: &mut BotRun, target: RunPhase) {
        for _ in 0..10 {
            if phase(&run.sim) == target {
                return;
            }
            run.advance();
        }
        panic!("a run não chegou em {target:?}");
    }

    #[test]
    fn the_view_shows_the_planning_of_the_first_round() {
        let mut run = BotRun::start(config(Policy::Greedy, 7));
        advance_to(&mut run, RunPhase::Planning);
        let view = observe(&mut run.sim);
        let balance = run.sim.resource::<Balance>();
        assert_eq!(view.round, 1);
        assert_eq!(view.gold, balance.starting_gold);
        assert_eq!(view.hand.iter().flatten().count(), 3);
        assert_eq!(view.board, Board::starting());
        assert!(!view.castle.is_wounded());
        assert_eq!(view.wave.map(|wave| wave.round), Some(1));
        assert_eq!(view.interest_goal, 60);
    }

    #[test]
    fn the_same_seed_and_policy_give_the_same_run() {
        let run = config(Policy::Random, 11);
        assert_eq!(play_run(run), play_run(run));
    }

    #[test]
    fn a_run_with_a_fixed_seed_ends_in_victory_or_defeat() {
        let record = play_run(config(Policy::Greedy, 5));
        assert!(matches!(
            record.outcome,
            RunOutcome::Victory | RunOutcome::Defeat
        ));
        let rounds: Vec<u32> = record.rounds.iter().map(|round| round.round).collect();
        assert_eq!(rounds, (1..=record.final_round).collect::<Vec<u32>>());
        assert!(!record.played.is_empty());
        assert!(record.offered.len() >= 3 * record.rounds.len());
        assert!(
            record
                .played
                .iter()
                .all(|card| record.offered.contains(card))
        );
    }

    #[test]
    fn different_seeds_give_different_runs() {
        let first_hand = |seed| {
            let mut run = BotRun::start(config(Policy::Greedy, seed));
            advance_to(&mut run, RunPhase::Planning);
            (1..=5)
                .map(|_| {
                    run.sim.world_mut().write_message(RerollHand);
                    run.sim.step();
                    run.sim.step();
                    observe(&mut run.sim).hand
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(first_hand(1), first_hand(1));
        assert_ne!(first_hand(1), first_hand(2));
    }

    #[test]
    fn the_crest_of_the_config_rules_the_run() {
        let run = BotRun::start(RunConfig {
            policy: Policy::Greedy,
            seed: 3,
            crest: 2,
        });
        assert_eq!(run.sim.resource::<RunLoadout>().crest, 2);
        let base = BotRun::start(config(Policy::Greedy, 3));
        let mut run = run;
        let mut base = base;
        assert!(castle_health(&mut run.sim).max < castle_health(&mut base.sim).max);
    }

    #[test]
    fn every_power_use_is_spent_at_the_battle_cry() {
        let mut run = BotRun::start(config(Policy::Greedy, 4));
        advance_to(&mut run, RunPhase::Planning);
        run.sim.world_mut().resource_mut::<Treasury>().gold = 0;
        let slots = run.sim.resource::<Balance>().cards.max_power_slots;
        run.sim
            .world_mut()
            .resource_mut::<PlayerCards>()
            .collection
            .take_power(CardId::ArrowRain, slots);
        run.advance();
        assert_eq!(phase(&run.sim), RunPhase::Battle);
        let collection = run.sim.resource::<PlayerCards>().collection;
        assert!(run.sim.resource::<PowerCharges>().remaining(&collection, 0) > 0);
        run.advance();
        assert_eq!(
            run.sim.resource::<PowerCharges>().remaining(&collection, 0),
            0
        );
    }

    #[test]
    fn a_card_the_gold_cannot_pay_goes_to_the_reserve_and_is_played_when_it_can() {
        let mut run = BotRun::start(config(Policy::Greedy, 8));
        advance_to(&mut run, RunPhase::Planning);
        run.sim.world_mut().resource_mut::<Treasury>().gold = 0;
        *run.sim.world_mut().resource_mut::<Hand>() = Hand::dealt(vec![CardId::Tower]);
        run.advance();
        assert_eq!(phase(&run.sim), RunPhase::Battle);
        assert_eq!(run.sim.resource::<Reserve>().card(0), Some(CardId::Tower));
        assert_eq!(observe(&mut run.sim).reserve, [Some(CardId::Tower)]);
        assert!(!run.record.played.contains(&CardId::Tower));
        advance_to(&mut run, RunPhase::Planning);
        run.sim.world_mut().resource_mut::<Treasury>().gold = 1_000;
        *run.sim.world_mut().resource_mut::<Hand>() = Hand::default();
        run.advance();
        assert_eq!(run.sim.resource::<Reserve>().card(0), None);
        assert!(run.record.played.contains(&CardId::Tower));
    }

    #[test]
    fn the_bot_picks_one_of_the_offered_decrees_before_the_battle() {
        let mut run = BotRun::start(config(Policy::Greedy, 4));
        advance_to(&mut run, RunPhase::Planning);
        run.sim.world_mut().resource_mut::<Treasury>().gold = 0;
        let options = [Decree::Fury, Decree::Usury, Decree::Martyrs];
        run.sim
            .world_mut()
            .insert_resource(DecreeChoice::offering(options));
        run.advance();
        assert_eq!(phase(&run.sim), RunPhase::Battle);
        assert!(!run.sim.resource::<DecreeChoice>().pending());
        let active: Vec<(Decree, u32)> = run.sim.resource::<Decrees>().active().collect();
        assert_eq!(active.len(), 1);
        assert!(options.contains(&active[0].0));
        assert_eq!(active[0].1, 1);
    }

    #[test]
    fn the_battle_speed_stays_at_four_times_across_rounds() {
        let mut run = BotRun::start(config(Policy::Greedy, 6));
        for _ in 0..2 {
            advance_to(&mut run, RunPhase::Battle);
            run.advance();
            assert_eq!(run.sim.resource::<BattleSpeed>(), BattleSpeed::Quadruple);
            if run.finished() {
                return;
            }
        }
    }

    #[test]
    fn runs_in_parallel_match_runs_played_one_by_one() {
        let seeds = [21, 22];
        let together = play_runs(Policy::Saver, 0, &seeds, 2);
        let alone: Vec<RunRecord> = seeds
            .iter()
            .map(|seed| play_run(config(Policy::Saver, *seed)))
            .collect();
        assert_eq!(together, alone);
    }

    fn numbers_before_the_v7_balancing(balance: &mut Balance) {
        balance.runner_alarm_radius = 8.0 * TILE;
        balance.traits.regenerating_per_sec = 0.03;
        balance.waves.first_round_budget = 10.0;
        balance.waves.early_growth = 1.30;
    }

    fn played_out(mut run: BotRun) -> RunRecord {
        while !run.finished() {
            run.advance();
        }
        run.finish()
    }

    #[test]
    fn the_seeds_that_used_to_stall_now_finish() {
        let mut runs: Vec<BotRun> = [304, 339, 403]
            .map(|seed| config(Policy::Random, seed))
            .map(|config| BotRun::start_with(config, numbers_before_the_v7_balancing))
            .into();
        runs.push(BotRun::start(config(Policy::Saver, 713)));
        let stalled: Vec<u64> = runs
            .into_iter()
            .map(played_out)
            .filter(|record| record.outcome == RunOutcome::Stalled)
            .map(|record| record.seed)
            .collect();
        assert!(stalled.is_empty(), "travadas: {stalled:?}");
    }
}
