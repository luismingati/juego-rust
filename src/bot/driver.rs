use std::sync::atomic::{AtomicUsize, Ordering};

use bevy::ecs::message::Messages;
use bevy::ecs::system::SystemState;
use bevy::prelude::*;

use crate::board::doctrines::{ChooseDoctrine, pending_doctrine};
use crate::board::levels::{ChooseSpecialization, pending_specialization, specialization_options};
use crate::board::plans::formed_kinds;
use crate::board::raising::{RaiseConstruction, raise_terms};
use crate::board::reference_blow::ReferenceBlow;
use crate::board::refinements::{ChooseRefinement, closed_refinement, pending_refinement};
use crate::board::{Board, expansions};
use crate::bot::forced::Forced;
use crate::bot::policy::{Move, Policy, answer_omen, choose_doctrine, choose_pact, next_move};
use crate::bot::powers::{CryWatch, LivingTroop, cry_volley, heal_shot, heal_slot};
use crate::bot::report::{
    BossBattle, DoctrinePick, EmbargoBattle, FactionWave, MILESTONE_LEVELS, MarkReached,
    PactAnswer, Purchase, RoundRecord, RunEnding, RunRecord,
};
use crate::bot::view::PlanningView;
use crate::buildings::works::{BuyWork, Work, Works};
use crate::buildings::{Building, BuildingKind};
use crate::cards::decree_choice::{ChooseDecree, DecreeChoice};
use crate::cards::decrees::Decrees;
use crate::cards::effects::PlayerCards;
use crate::cards::faction::FactionCards;
use crate::cards::hand::{Hand, PlayCard, RerollHand};
use crate::cards::powers::marks::power_marks;
use crate::cards::powers::{PowerCharges, ReplacePower};
use crate::cards::reserve::{
    CardSource, PlayReserved, ReplacePowerWithReserved, Reserve, StashCard,
};
use crate::cards::royal_copy::CopyDecree;
use crate::cards::royal_design::RaisePlan;
use crate::cards::run_rules::{CardTally, day_rules};
use crate::cards::seals::Card;
use crate::core::balance::Balance;
use crate::core::rng::GameRng;
use crate::core::sim::{STEPS_PER_SEC, Sim};
use crate::economy::Treasury;
use crate::economy::interest::interest_limit;
use crate::meta::loadout::RunLoadout;
use crate::meta::omens::{Omen, OmenChoice};
use crate::rounds::ark::{Ark, ConfirmArk};
use crate::rounds::audience::offers::{Realms, draw_targets};
use crate::rounds::audience::visitors::Pact;
use crate::rounds::audience::{AnswerAudience, Audience};
use crate::rounds::calendar::BossHistory;
use crate::rounds::decisions::{PendingDecision, pending_decision};
use crate::rounds::embargo::{Embargo, Embargoes};
use crate::rounds::enemy_choice::{ChooseFaction, EnemyChoice};
use crate::rounds::reign::KeepReigning;
use crate::rounds::run_effects::RunEffects;
use crate::rounds::second_dawn::SecondDawn;
use crate::rounds::speed::{BattleSpeed, CycleBattleSpeed};
use crate::rounds::trait_choice::{ChooseTrait, TRAIT_OPTIONS};
use crate::rounds::waves::{WaveKind, wave_preview};
use crate::rounds::{
    BattleEnded, BattleOutcome, LeaveSpoils, RoundState, RunPhase, StartBattle, WaveEnemy,
    WaveSchedule,
};
use crate::units::battle_cry::BattleStage;
use crate::units::combat::Health;
use crate::units::exhaustion::ExhaustionBegan;
use crate::units::{Team, Unit};

const BOT_RNG_SALT: u64 = 0x9E37_79B9_7F4A_7C15;
pub const SAFETY_ROUND: u32 = 100;
const MAX_MOVES_PER_ROUND: usize = 200;
const MAX_CHOICES_PER_ROUND: usize = 50;
const MAX_BATTLE_UPDATES: usize = 40_000;
const MAX_IDLE_UPDATES: usize = 2_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RunConfig {
    pub policy: Policy,
    pub seed: u64,
    pub crest: u32,
    pub forced: Forced,
}

pub struct BotRun {
    pub sim: Sim,
    rng: GameRng,
    forced_pact: Option<Pact>,
    record: RunRecord,
    safety_round: u32,
    ended: bool,
}

pub fn play_run(config: RunConfig) -> RunRecord {
    let mut run = BotRun::start(config);
    while !run.finished() {
        run.advance();
    }
    run.finish()
}

pub fn play_runs(
    policy: Policy,
    crest: u32,
    forced: Forced,
    seeds: &[u64],
    threads: usize,
) -> Vec<RunRecord> {
    let next = AtomicUsize::new(0);
    let play_queued = || {
        let mut played = Vec::new();
        while let Some((index, seed)) = next_seed(&next, seeds) {
            let config = RunConfig {
                policy,
                seed,
                crest,
                forced,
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
    let round = world.resource::<RoundState>().round;
    let effects = world.resource::<RunEffects>();
    let cap = interest_limit(round, decrees, board, loadout, effects, balance);
    PlanningView {
        round,
        gold: world.resource::<Treasury>().gold,
        hand: hand.slots.clone(),
        reserve: world.resource::<Reserve>().spaces().to_vec(),
        reroll_price: hand.reroll_price(balance, loadout, effects),
        raising: raise_terms(loadout, balance),
        board: board.clone(),
        decrees: decrees.clone(),
        powers: world.resource::<PlayerCards>().collection.clone(),
        castle,
        wave: world
            .resource::<WaveSchedule>()
            .plan
            .as_ref()
            .map(wave_preview),
        interest_goal: balance.rounds.interest_step.saturating_mul(cap),
        works: world.resource::<Works>().clone(),
        rules: day_rules(loadout, *world.resource::<CardTally>(), decrees, balance),
        embargo: world.resource::<Embargoes>().on(round),
        reigning: world.resource::<BossHistory>().won(),
        dawn: *world.resource::<SecondDawn>(),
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

fn living_troops(sim: &mut Sim) -> Vec<LivingTroop> {
    sim.world_mut()
        .query_filtered::<(&Team, &Transform, &Health), With<Unit>>()
        .iter(sim.world())
        .filter(|(team, _, health)| **team == Team::Player && !health.is_dead())
        .map(|(_, transform, health)| LivingTroop {
            position: transform.translation.truncate(),
            wounded: health.is_wounded(),
        })
        .collect()
}

impl BotRun {
    pub fn start(config: RunConfig) -> Self {
        Self::start_with(config, |_| {})
    }

    fn start_with(config: RunConfig, edit: impl FnOnce(&mut Balance)) -> Self {
        let mut sim = Sim::at_council();
        sim.step();
        sim.world_mut()
            .insert_resource(GameRng::seeded(config.seed));
        sim.world_mut().resource_mut::<RunLoadout>().crest = config.crest;
        config.forced.set_up(sim.world_mut());
        edit(&mut sim.world_mut().resource_mut::<Balance>());
        sim.begin_run();
        Self {
            sim,
            rng: GameRng::seeded(config.seed ^ BOT_RNG_SALT),
            forced_pact: config.forced.pact,
            record: RunRecord {
                policy: config.policy,
                seed: config.seed,
                crest: config.crest,
                ending: RunEnding::Stalled,
                victory: None,
                final_round: 1,
                rounds: Vec::new(),
                offered: Vec::new(),
                played: Vec::new(),
                purchases: Vec::new(),
                arks: Vec::new(),
                doctrines: Vec::new(),
                audiences: Vec::new(),
                milestones: Default::default(),
                plans: Default::default(),
                expansions: 0,
                power_copies: Vec::new(),
                marks: Vec::new(),
            },
            safety_round: SAFETY_ROUND,
            ended: false,
        }
    }

    pub fn finished(&self) -> bool {
        self.ended || matches!(phase(&self.sim), RunPhase::Retired | RunPhase::Defeat)
    }

    fn round(&self) -> u32 {
        self.sim.world().resource::<RoundState>().round
    }

    pub fn advance(&mut self) {
        let before = phase(&self.sim);
        if before == RunPhase::Planning && self.round() > self.safety_round {
            self.record.ending = RunEnding::Capped;
            self.ended = true;
            return;
        }
        match before {
            RunPhase::Planning => self.plan(),
            RunPhase::Battle => self.fight(),
            RunPhase::Spoils => self.collect_spoils(),
            RunPhase::Victory => {
                self.sim.world_mut().write_message(KeepReigning);
            }
            RunPhase::Retired | RunPhase::Defeat => return,
            RunPhase::Council | RunPhase::Sandbox => {}
        }
        if !self.leave(before) {
            self.ended = true;
        }
    }

    pub fn finish(mut self) -> RunRecord {
        if phase(&self.sim) == RunPhase::Defeat {
            self.record.ending = RunEnding::Fallen;
        }
        self.record.victory = self.sim.world().resource::<BossHistory>().first_fall;
        if let Some(last) = self.record.rounds.last() {
            self.record.final_round = last.round;
        }
        let collection = &self.sim.world().resource::<PlayerCards>().collection;
        self.record.power_copies = collection
            .powers()
            .iter()
            .map(|power| (power.card, power.copies()))
            .collect();
        self.record
    }

    fn leave(&mut self, before: RunPhase) -> bool {
        let limit = MAX_IDLE_UPDATES as f32 / STEPS_PER_SEC;
        self.sim.run_until(limit, |sim| phase(sim) != before)
    }

    fn send<M: Message>(&mut self, message: M) {
        let before = self.constructions_past_milestones();
        self.sim.world_mut().write_message(message);
        self.sim.step();
        self.sim.step();
        let after = self.constructions_past_milestones();
        for (reached, (after, before)) in self
            .record
            .milestones
            .iter_mut()
            .zip(after.into_iter().zip(before))
        {
            *reached += after.saturating_sub(before);
        }
    }

    fn constructions_past_milestones(&self) -> [u32; MILESTONE_LEVELS.len()] {
        let board = self.sim.world().resource::<Board>();
        MILESTONE_LEVELS.map(|level| {
            board
                .constructions()
                .filter(|(_, construction)| construction.level >= level)
                .count() as u32
        })
    }

    fn hand(&self) -> Hand {
        self.sim.resource::<Hand>()
    }

    fn plan(&mut self) {
        self.settle_choices();
        let dealt: Vec<Card> = self.hand().cards().collect();
        self.record.offered.extend(dealt);
        for _ in 0..MAX_MOVES_PER_ROUND {
            self.settle_choices();
            let view = observe(&mut self.sim);
            let balance = self.sim.world().resource::<Balance>().clone();
            match next_move(self.record.policy, &view, &balance, &mut self.rng) {
                Move::Battle => break,
                Move::Reroll => self.reroll(),
                Move::Raise { lot } => {
                    self.purchase(Purchase::Level, RaiseConstruction { lot });
                }
                Move::Buy(work) => self.purchase(Purchase::Work(work), BuyWork(work)),
                Move::Seal(order) => self.purchase(Purchase::Work(Work::SealHouse), order),
                Move::Play { source, lot } => match source {
                    CardSource::Hand(slot_in_hand) => {
                        self.play(source, PlayCard { slot_in_hand, lot });
                    }
                    CardSource::Reserve(space) => {
                        self.play(source, PlayReserved { space, lot });
                    }
                },
                Move::ReplacePower { source, discard } => match source {
                    CardSource::Hand(slot_in_hand) => self.play(
                        source,
                        ReplacePower {
                            slot_in_hand,
                            discard,
                        },
                    ),
                    CardSource::Reserve(space) => {
                        self.play(source, ReplacePowerWithReserved { space, discard });
                    }
                },
                Move::CopyDecree { source, decree } => {
                    self.play(source, CopyDecree { source, decree });
                }
                Move::RaisePlan { source, plan } => {
                    self.play(source, RaisePlan { source, plan });
                }
                Move::Stash { slot, space } => self.send(StashCard {
                    slot_in_hand: slot,
                    space,
                }),
            }
        }
        self.settle_choices();
        let record = RoundRecord {
            round: self.round(),
            castle: castle_health(&mut self.sim),
            gold_saved: self.gold(),
            blow: 0.0,
            boss: self.expected_boss(),
            faction: self.expected_faction(),
            embargo: self.todays_embargo().map(|embargo| EmbargoBattle {
                embargo,
                won: false,
            }),
            exhausted: false,
        };
        self.record.rounds.push(record);
        self.note_the_board();
        self.note_the_marks();
        self.sim.world_mut().write_message(StartBattle);
    }

    fn note_the_board(&mut self) {
        let world = self.sim.world();
        if world.resource::<BossHistory>().first_fall.is_some() {
            return;
        }
        let board = world.resource::<Board>();
        self.record.plans.extend(formed_kinds(board));
        self.record.expansions = expansions(board.size());
    }

    fn note_the_marks(&mut self) {
        let round = self.round();
        let collection = &self.sim.world().resource::<PlayerCards>().collection;
        for power in collection.powers() {
            let reached = power_marks(power.card)
                .into_iter()
                .map(|power_mark| power_mark.mark)
                .filter(|mark| mark.reached(power.copies()));
            for mark in reached {
                let known = |known: &MarkReached| (known.card, known.mark) == (power.card, mark);
                if !self.record.marks.iter().any(known) {
                    self.record.marks.push(MarkReached {
                        card: power.card,
                        mark,
                        round,
                    });
                }
            }
        }
    }

    fn note_the_blow(&mut self) {
        let mut blow = SystemState::<ReferenceBlow>::new(self.sim.world_mut());
        let blow = blow
            .get(self.sim.world())
            .expect("golpe de referência")
            .damage();
        if let Some(record) = self.record.rounds.last_mut() {
            record.blow = blow;
        }
    }

    fn gold(&self) -> u32 {
        self.sim.world().resource::<Treasury>().gold
    }

    fn todays_embargo(&self) -> Option<Embargo> {
        let embargoes = self.sim.world().resource::<Embargoes>();
        embargoes.on(self.round())
    }

    fn open_ark(&mut self) {
        let gifts = self.sim.world().resource::<Ark>().gifts().len() as u32;
        self.send(ConfirmArk);
        if gifts > 0 {
            self.record.arks.push(gifts);
        }
    }

    fn expected_boss(&self) -> Option<BossBattle> {
        let plan = self.sim.world().resource::<WaveSchedule>().plan.as_ref()?;
        let calendar = plan.calendar;
        let boss = calendar.boss.filter(|_| calendar.kind.brings_a_boss())?;
        Some(BossBattle {
            boss,
            rematch: calendar.kind == WaveKind::Rematch,
            fell: false,
        })
    }

    fn expected_faction(&self) -> Option<FactionWave> {
        let choice = self.sim.world().resource::<EnemyChoice>();
        let option = choice.chosen_for(self.round())?;
        Some(FactionWave {
            faction: option.faction,
            traits: option.traits.len(),
            won: false,
            card: false,
        })
    }

    fn purchase<M: Message>(&mut self, purchase: Purchase, message: M) {
        let gold = self.gold();
        self.send(message);
        if self.gold() < gold {
            self.record.purchases.push(purchase);
        }
    }

    fn card_at(&self, source: CardSource) -> Option<Card> {
        let world = self.sim.world();
        source.card(world.resource::<Hand>(), world.resource::<Reserve>())
    }

    fn play<M: Message>(&mut self, source: CardSource, message: M) {
        let Some(card) = self.card_at(source) else {
            return;
        };
        self.send(message);
        if self.card_at(source).is_none() {
            self.record.played.push(card);
        }
    }

    fn reroll(&mut self) {
        let kept = self.hand().legendary();
        self.purchase(Purchase::Reroll, RerollHand);
        let dealt: Vec<Card> = self
            .hand()
            .cards()
            .filter(|card| Some(*card) != kept)
            .collect();
        self.record.offered.extend(dealt);
    }

    fn settle_choices(&mut self) {
        for _ in 0..MAX_CHOICES_PER_ROUND {
            let Some(decision) = pending_decision(self.sim.world()) else {
                return;
            };
            self.settle(decision);
        }
    }

    fn settle(&mut self, decision: PendingDecision) {
        match decision {
            PendingDecision::Omen => {
                let options = self.sim.world().resource::<OmenChoice>().options.len();
                let answer = answer_omen(self.record.policy, options, &mut self.rng);
                self.send(answer);
            }
            PendingDecision::Audience => self.attend(),
            PendingDecision::Trait => {
                let option = self.rng.below(TRAIT_OPTIONS);
                self.send(ChooseTrait { option });
            }
            PendingDecision::Decree => {
                let options = self.sim.world().resource::<DecreeChoice>().options.len();
                let option = self.rng.below(options);
                self.send(ChooseDecree { option });
            }
            PendingDecision::Ark => self.open_ark(),
            PendingDecision::Refinement => {
                let pending = pending_refinement(self.sim.world().resource::<Board>());
                if let Some((lot, _, offered)) = pending {
                    let rule = self.sim.world().resource::<RunLoadout>().rule();
                    let open: Vec<_> = offered
                        .into_iter()
                        .filter(|refinement| closed_refinement(*refinement, rule).is_none())
                        .collect();
                    let refinement = open[self.rng.below(open.len())];
                    self.send(ChooseRefinement { lot, refinement });
                }
            }
            PendingDecision::Specialization => {
                let pending = pending_specialization(self.sim.world().resource::<Board>());
                let choice = pending.and_then(|(lot, construction)| {
                    Some((lot, specialization_options(construction.kind)?))
                });
                if let Some((lot, options)) = choice {
                    let specialization = options[self.rng.below(options.len())];
                    self.send(ChooseSpecialization {
                        lot,
                        specialization,
                    });
                }
            }
            PendingDecision::Doctrine => {
                let pending = pending_doctrine(self.sim.world().resource::<Board>());
                if let Some((lot, _, offered)) = pending {
                    let doctrine = choose_doctrine(self.record.policy, offered, &mut self.rng);
                    self.send(ChooseDoctrine { lot, doctrine });
                    self.record
                        .doctrines
                        .push(DoctrinePick { doctrine, offered });
                }
            }
        }
    }

    fn attend(&mut self) {
        let offers = self
            .sim
            .resource::<Audience>()
            .visit
            .map_or(Vec::new(), |visit| visit.offers);
        let obliged = offers
            .iter()
            .position(|offer| Some(offer.pact) == self.forced_pact);
        let choice = match obliged {
            Some(option) => {
                self.forced_pact = None;
                Some(option)
            }
            None => choose_pact(self.record.policy, offers.len(), &mut self.rng),
        };
        self.record.audiences.push(PactAnswer {
            offered: offers.iter().map(|offer| offer.pact).collect(),
            struck: choice.map(|option| offers[option].pact),
        });
        let answer = match choice {
            None => AnswerAudience::Refuse,
            Some(option) => {
                let mut realms = SystemState::<Realms>::new(self.sim.world_mut());
                let realms = realms.get(self.sim.world()).expect("reino da Audiência");
                AnswerAudience::Accept {
                    option,
                    targets: draw_targets(&offers[option], &realms.realm(), &mut self.rng),
                }
            }
        };
        self.send(answer);
    }

    fn fight(&mut self) {
        let mut watch = CryWatch::default();
        let stormy = self
            .sim
            .world()
            .resource::<RunLoadout>()
            .has_omen(Omen::Storm);
        let mut exhaustion = self
            .sim
            .world()
            .resource::<Messages<ExhaustionBegan>>()
            .get_cursor_current();
        let mut ended = self
            .sim
            .world()
            .resource::<Messages<BattleEnded>>()
            .get_cursor_current();
        let mut exhausted = false;
        let mut wave_defeated = false;
        for _ in 0..MAX_BATTLE_UPDATES {
            if phase(&self.sim) != RunPhase::Battle {
                self.conclude(exhausted, wave_defeated);
                return;
            }
            if self.sim.resource::<BattleSpeed>() != BattleSpeed::Quadruple {
                self.sim.world_mut().write_message(CycleBattleSpeed);
            }
            self.command_powers(&mut watch, stormy);
            self.sim.step();
            let began = self.sim.world().resource::<Messages<ExhaustionBegan>>();
            exhausted |= exhaustion.read(began).count() > 0;
            let endings = self.sim.world().resource::<Messages<BattleEnded>>();
            wave_defeated |= ended
                .read(endings)
                .any(|ended| ended.outcome == BattleOutcome::WaveDefeated);
        }
        self.conclude(exhausted, wave_defeated);
        self.ended = true;
    }

    fn conclude(&mut self, exhausted: bool, wave_defeated: bool) {
        let bosses = self.sim.resource::<BossHistory>();
        let card = self.sim.resource::<FactionCards>().earned.is_some();
        let Some(record) = self.record.rounds.last_mut() else {
            return;
        };
        if let Some(wave) = &mut record.faction {
            wave.won = wave_defeated;
            wave.card = card;
        }
        record.exhausted = exhausted;
        if let Some(battle) = &mut record.boss {
            battle.fell = bosses.just_fell(record.round);
        }
        let boss_fell = record.boss.map(|battle| battle.fell);
        if let Some(battle) = &mut record.embargo {
            battle.won = boss_fell.unwrap_or(wave_defeated);
        }
    }

    fn command_powers(&mut self, watch: &mut CryWatch, stormy: bool) {
        let stage = self.sim.resource::<BattleStage>();
        let sounded = watch.sounded(stage);
        if sounded {
            self.note_the_blow();
        }
        if stage.is_forming() || self.todays_embargo() == Some(Embargo::Silence) {
            return;
        }
        if sounded || stormy {
            self.fire_volley();
        }
        self.heal_the_wounded();
    }

    fn heal_the_wounded(&mut self) {
        let world = self.sim.world();
        let collection = &world.resource::<PlayerCards>().collection;
        let Some(slot) = heal_slot(collection, world.resource::<PowerCharges>()) else {
            return;
        };
        let power = collection.powers()[slot];
        if let Some(shot) = heal_shot(slot, &power, &living_troops(&mut self.sim)) {
            self.sim.world_mut().write_message(shot);
        }
    }

    fn fire_volley(&mut self) {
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
    use crate::cards::CardId;
    use crate::cards::powers::marks::Mark;
    use std::sync::LazyLock;

    use super::*;
    use crate::board::levels::Specialization;
    use crate::board::plans::PlanKind;
    use crate::board::{Construction, ConstructionKind, Lot};
    use crate::cards::card_price;
    use crate::cards::decrees::Decree;
    use crate::cards::seals::Landing;
    use crate::meta::trials::Trial;
    use crate::rounds::trait_choice::TraitChoice;
    use crate::rounds::traits::{PermanentTraits, WaveTrait};
    use crate::world::map::TILE;

    fn config(policy: Policy, seed: u64) -> RunConfig {
        RunConfig {
            policy,
            seed,
            crest: 0,
            forced: Forced::default(),
        }
    }

    fn advance_to(run: &mut BotRun, target: RunPhase) {
        for _ in 0..10 {
            if phase(&run.sim) == target {
                run.settle_choices();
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
        assert_eq!(view.board.without_terrains(), Board::starting());
        assert!(!view.castle.is_wounded());
        assert_eq!(view.wave.map(|wave| wave.round), Some(1));
        assert_eq!(view.interest_goal, 60);
    }

    #[test]
    fn a_run_with_frequent_seals_offers_and_plays_them() {
        let mut run = BotRun::start_with(config(Policy::Greedy, 5), |balance| {
            balance.cards.seals.chance = 1.0;
        });
        run.safety_round = 4;
        let record = played_out(run);
        let sealed = |cards: &[Card]| cards.iter().any(|card| card.seal.is_some());
        assert!(sealed(&record.offered) && sealed(&record.played));
        assert!(
            record
                .played
                .iter()
                .all(|card| record.offered.contains(card))
        );
    }

    #[test]
    fn the_same_seed_and_policy_give_the_same_run() {
        let run = config(Policy::Random, 11);
        assert_eq!(play_run(run), play_run(run));
    }

    fn greedy_run_of_seed_five() -> &'static RunRecord {
        static RUN: LazyLock<RunRecord> = LazyLock::new(|| play_run(config(Policy::Greedy, 5)));
        &RUN
    }

    #[test]
    fn a_run_with_a_fixed_seed_goes_on_until_the_castle_falls() {
        let record = greedy_run_of_seed_five();
        assert_eq!(record.ending, RunEnding::Fallen);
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
    fn some_run_receives_a_faction_card_and_plays_on_until_the_end() {
        let runs = play_runs(Policy::Greedy, 0, Forced::default(), &[1, 2, 3, 4], 4);
        assert!(runs.iter().all(|run| run.ending != RunEnding::Stalled));
        let offered = runs.iter().flat_map(|run| &run.offered);
        assert!(offered.clone().any(|card| card.id.def().faction.is_some()));
        let paid = |run: &RunRecord| {
            let waves = run.rounds.iter().filter_map(|round| round.faction);
            waves.clone().all(|wave| wave.won || !wave.card)
                && waves
                    .filter(|wave| wave.traits >= 2)
                    .all(|wave| wave.card == wave.won)
        };
        assert!(runs.iter().all(paid));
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
            crest: 2,
            ..config(Policy::Greedy, 3)
        });
        assert_eq!(run.sim.resource::<RunLoadout>().crest, 2);
        let base = BotRun::start(config(Policy::Greedy, 3));
        let mut run = run;
        let mut base = base;
        assert!(castle_health(&mut run.sim).max < castle_health(&mut base.sim).max);
    }

    #[test]
    fn a_forced_omen_rules_the_run_from_its_first_hand_to_the_end() {
        for omen in Omen::ALL {
            let config = RunConfig {
                forced: Forced {
                    omen: Some(omen),
                    ..Forced::default()
                },
                ..config(Policy::Greedy, 9)
            };
            let run = BotRun::start(config);
            assert!(run.sim.resource::<RunLoadout>().has_omen(omen));
            assert!(pending_decision(run.sim.world()).is_none());
            let record = played_out(run);
            assert_ne!(record.ending, RunEnding::Stalled, "{omen:?}");
            assert_eq!(record, play_run(config), "{omen:?}");
        }
    }

    #[test]
    fn a_forced_trial_rules_the_run_without_asking_for_a_victory() {
        for trial in Trial::ALL {
            let forced = Forced {
                trial: Some(trial),
                ..Forced::default()
            };
            let config = RunConfig {
                forced,
                ..config(Policy::Greedy, 3)
            };
            let run = BotRun::start(config);
            assert_eq!(phase(&run.sim), RunPhase::Planning);
            assert_eq!(run.sim.resource::<RunLoadout>().trial, Some(trial));
        }
        let common = BotRun::start(config(Policy::Greedy, 3));
        assert_eq!(common.sim.resource::<RunLoadout>().trial, None);
    }

    #[test]
    fn the_card_trials_never_leave_the_bot_stuck() {
        for trial in [Trial::Inflation, Trial::SingleHand] {
            for policy in [Policy::Random, Policy::Greedy, Policy::Saver] {
                let mut run = BotRun::start(RunConfig {
                    forced: Forced {
                        trial: Some(trial),
                        ..Forced::default()
                    },
                    ..config(policy, 5)
                });
                run.safety_round = 3;
                while !run.finished() {
                    run.advance();
                }
                assert_ne!(run.finish().ending, RunEnding::Stalled, "{trial:?}");
            }
        }
    }

    #[test]
    fn a_forced_pact_is_struck_even_by_who_always_refuses() {
        let forced = Forced {
            pact: Some(Pact::SwornTroops),
            ..Forced::default()
        };
        let config = RunConfig {
            forced,
            ..config(Policy::Greedy, 3)
        };
        let mut run = BotRun::start(config);
        while !run.finished() && run.record.audiences.is_empty() {
            run.advance();
        }
        assert_eq!(run.record.audiences[0].struck, Some(Pact::SwornTroops));
        let sworn = run
            .sim
            .resource::<Board>()
            .constructions()
            .any(|(_, construction)| construction.sworn_troops == 2);
        assert!(sworn);
        let until_the_first_boss = || {
            let mut run = BotRun::start(config);
            run.safety_round = 15;
            played_out(run)
        };
        assert_eq!(until_the_first_boss(), until_the_first_boss());
    }

    #[test]
    fn a_pact_that_never_fits_lets_the_run_end_without_it() {
        let config = RunConfig {
            forced: Forced {
                pact: Some(Pact::RareShipment),
                ..Forced::default()
            },
            ..config(Policy::Greedy, 3)
        };
        let record = played_out(BotRun::start_with(config, |balance| {
            balance.pacts.shipment_price = u32::MAX;
        }));
        assert_eq!(record.ending, RunEnding::Fallen);
        assert!(!record.struck(Pact::RareShipment));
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

    fn wound(run: &mut BotRun, count: usize) {
        let world = run.sim.world_mut();
        world
            .query_filtered::<(&Team, &mut Health), With<Unit>>()
            .iter_mut(world)
            .filter(|(team, _)| **team == Team::Player)
            .take(count)
            .for_each(|(_, mut health)| health.current = health.max * 0.5);
    }

    fn wounded_troops(run: &mut BotRun) -> usize {
        let troops = living_troops(&mut run.sim);
        troops.iter().filter(|troop| troop.wounded).count()
    }

    #[test]
    fn the_heal_is_saved_at_the_cry_and_used_when_half_the_troops_are_wounded() {
        let mut run = planning_with_gold(0);
        let slots = run.sim.resource::<Balance>().cards.max_power_slots;
        let mut cards = run.sim.world_mut().resource_mut::<PlayerCards>();
        cards.collection.take_power(CardId::DivineHeal, slots);
        cards.collection.take_power(CardId::ArrowRain, slots);
        run.advance();
        assert_eq!(phase(&run.sim), RunPhase::Battle);
        let mut watch = CryWatch::default();
        let mut command = |run: &mut BotRun| {
            run.command_powers(&mut watch, false);
            run.sim.step();
            let collection = run.sim.resource::<PlayerCards>().collection;
            let charges = run.sim.resource::<PowerCharges>();
            [0, 1].map(|slot| charges.remaining(&collection, slot))
        };
        let cried = (0..MAX_IDLE_UPDATES).any(|_| command(&mut run) == [1, 0]);
        assert!(cried, "a Chuva de flechas sai no Grito e a Cura fica");
        assert_eq!(wounded_troops(&mut run), 0);
        let troops = living_troops(&mut run.sim).len();
        assert!(troops >= 3);
        wound(&mut run, troops.div_ceil(2) - 1);
        assert_eq!(command(&mut run), [1, 0]);
        wound(&mut run, troops.div_ceil(2));
        assert_eq!(command(&mut run), [0, 0]);
    }

    #[test]
    fn the_record_keeps_the_copies_of_each_power_held_at_the_end() {
        let mut run = planning_with_gold(0);
        let slots = run.sim.resource::<Balance>().cards.max_power_slots;
        let mut cards = run.sim.world_mut().resource_mut::<PlayerCards>();
        for card in [CardId::DivineHeal, CardId::WarCry, CardId::DivineHeal] {
            cards.collection.take_power(card, slots);
        }
        assert_eq!(
            run.finish().power_copies,
            [(CardId::DivineHeal, 2), (CardId::WarCry, 1)]
        );
    }

    #[test]
    fn a_forced_power_is_held_from_the_first_planning_with_its_marks() {
        let mut config = config(Policy::Greedy, 7);
        assert_eq!(config.forced.force("explosao:10"), Ok(()));
        let mut run = BotRun::start(config);
        advance_to(&mut run, RunPhase::Planning);
        let held = run.sim.resource::<PlayerCards>().collection;
        let slot = held.power_slot_of(CardId::Explosion).unwrap();
        assert_eq!((held.powers().len(), held.powers()[slot].copies()), (1, 10));
        run.advance();
        let marks = run.finish().marks;
        let reached = |mark| MarkReached {
            card: CardId::Explosion,
            mark,
            round: 1,
        };
        assert!(marks.contains(&reached(Mark::Fifth)) && marks.contains(&reached(Mark::Tenth)));
    }

    #[test]
    fn the_record_keeps_the_strongest_blow_measured_at_the_cry() {
        let mut run = BotRun::start(config(Policy::Greedy, 7));
        run.safety_round = 1;
        let record = played_out(run);
        assert!(record.rounds[0].blow >= 12.0, "{}", record.rounds[0].blow);
    }

    #[test]
    fn a_card_the_gold_cannot_pay_goes_to_the_reserve_and_is_played_when_it_can() {
        let mut run = BotRun::start(config(Policy::Greedy, 8));
        advance_to(&mut run, RunPhase::Planning);
        run.sim.world_mut().resource_mut::<Treasury>().gold = 0;
        *run.sim.world_mut().resource_mut::<Hand>() = Hand::dealt(vec![CardId::Tower]);
        run.advance();
        assert_eq!(phase(&run.sim), RunPhase::Battle);
        assert_eq!(
            run.sim.resource::<Reserve>().card(0),
            Some(CardId::Tower.into())
        );
        assert_eq!(observe(&mut run.sim).reserve, [Some(CardId::Tower.into())]);
        assert!(!run.record.played.contains(&CardId::Tower.into()));
        advance_to(&mut run, RunPhase::Planning);
        let price = card_price(
            CardId::Tower,
            Landing::Fresh,
            &run.sim.resource::<Balance>().cards,
        );
        run.sim.world_mut().resource_mut::<Treasury>().gold = price;
        *run.sim.world_mut().resource_mut::<Hand>() = Hand::default();
        run.advance();
        assert_eq!(run.sim.resource::<Reserve>().card(0), None);
        assert!(run.record.played.contains(&CardId::Tower.into()));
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
    fn the_bot_answers_the_doctrine_choice_and_records_it() {
        for policy in Policy::ALL {
            let mut run = BotRun::start(config(policy, 4));
            advance_to(&mut run, RunPhase::Planning);
            let lot = {
                let mut board = run.sim.world_mut().resource_mut::<Board>();
                let lot = board
                    .lots()
                    .find(|lot| board.construction(*lot).is_none())
                    .unwrap();
                let archery = Construction {
                    level: 4,
                    ..Construction::specialized(
                        ConstructionKind::Archery,
                        Specialization::FireArrows,
                    )
                };
                assert!(board.place(lot, archery));
                lot
            };
            run.sim.world_mut().resource_mut::<Treasury>().gold = 10_000;
            run.purchase(Purchase::Level, RaiseConstruction { lot });
            assert_eq!(run.record.milestones, [1, 0], "{policy:?}");
            run.settle_choices();
            let pick = run.record.doctrines[0];
            assert_eq!(run.record.doctrines.len(), 1);
            assert!(pick.offered.contains(&pick.doctrine));
            if policy != Policy::Random {
                assert_eq!(pick.doctrine, pick.offered[0]);
            }
            let board = run.sim.world().resource::<Board>();
            assert_eq!(
                board.construction(lot).unwrap().doctrine,
                Some(pick.doctrine)
            );
            assert!(pending_decision(run.sim.world()).is_none());
        }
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
    fn the_record_notes_plans_and_expansions_only_until_the_first_boss_falls() {
        let mut run = BotRun::start(config(Policy::Greedy, 6));
        advance_to(&mut run, RunPhase::Planning);
        let row = |run: &mut BotRun, y| {
            let mut board = run.sim.world_mut().resource_mut::<Board>();
            board.expand();
            for x in 0..3 {
                board.place(Lot::new(x, y), Construction::new(ConstructionKind::Tower));
            }
        };
        row(&mut run, 0);
        run.note_the_board();
        assert_eq!(run.record.plans, [PlanKind::Row].into());
        assert_eq!(run.record.expansions, 1);
        run.sim
            .world_mut()
            .resource_mut::<BossHistory>()
            .record_fall(6);
        row(&mut run, 1);
        run.note_the_board();
        assert_eq!(run.record.expansions, 1);
    }

    #[test]
    fn runs_in_parallel_match_runs_played_one_by_one() {
        let seeds = [21, 22];
        let together = play_runs(Policy::Saver, 0, Forced::default(), &seeds, 2);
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
            .filter(|record| record.ending == RunEnding::Stalled)
            .map(|record| record.seed)
            .collect();
        assert!(stalled.is_empty(), "travadas: {stalled:?}");
    }

    fn planning_with_gold(gold: u32) -> BotRun {
        let mut run = BotRun::start(config(Policy::Greedy, 4));
        advance_to(&mut run, RunPhase::Planning);
        run.sim.world_mut().resource_mut::<Treasury>().gold = gold;
        *run.sim.world_mut().resource_mut::<Hand>() = Hand::default();
        run
    }

    #[test]
    fn the_bot_adds_one_of_the_offered_traits_and_then_the_decree() {
        let mut run = planning_with_gold(0);
        let traits = [WaveTrait::Swift, WaveTrait::Vengeful];
        let decrees = [Decree::Fury, Decree::Usury, Decree::Martyrs];
        run.sim
            .world_mut()
            .insert_resource(TraitChoice::offering(traits));
        run.sim
            .world_mut()
            .insert_resource(DecreeChoice::offering(decrees));
        run.advance();
        assert_eq!(phase(&run.sim), RunPhase::Battle);
        let permanent: Vec<WaveTrait> = run.sim.resource::<PermanentTraits>().iter().collect();
        assert_eq!(permanent.len(), 1);
        assert!(traits.contains(&permanent[0]));
        assert_eq!(run.sim.resource::<Decrees>().active().count(), 1);
    }

    #[test]
    fn the_bot_buys_works_and_uses_the_second_space_of_the_reserve() {
        let mut run = planning_with_gold(150);
        run.sim
            .world_mut()
            .insert_resource(Works::owning(&[(Work::Keep, 3)]));
        let world = run.sim.world_mut();
        *world.resource_mut::<Hand>() = Hand::dealt(vec![CardId::Tower, CardId::Monastery]);
        let mut balance = world.resource_mut::<Balance>();
        balance.cards.prices.tower = 1_000;
        balance.cards.prices.monastery = 900;
        run.advance();
        assert_eq!(run.record.purchases, [Purchase::Work(Work::SecondReserve)]);
        assert_eq!(
            run.sim.resource::<Reserve>().spaces(),
            [Some(CardId::Tower.into()), Some(CardId::Monastery.into())]
        );
    }

    #[test]
    fn the_bot_keeps_reigning_after_the_victory() {
        let mut run = planning_with_gold(0);
        run.sim
            .world_mut()
            .resource_mut::<BossHistory>()
            .record_fall(1);
        run.sim
            .world_mut()
            .resource_mut::<NextState<RunPhase>>()
            .set(RunPhase::Victory);
        run.sim.step();
        assert_eq!(phase(&run.sim), RunPhase::Victory);
        assert!(!run.finished());
        run.advance();
        assert_eq!(phase(&run.sim), RunPhase::Spoils);
        advance_to(&mut run, RunPhase::Planning);
        assert_eq!(run.round(), 2);
        assert_eq!(run.finish().victory, Some(1));
    }

    #[test]
    fn a_rich_reign_buys_the_four_second_grade_works_without_stalling() {
        for policy in Policy::ALL {
            let mut run = BotRun::start(config(policy, 5));
            advance_to(&mut run, RunPhase::Planning);
            let world = run.sim.world_mut();
            world.resource_mut::<BossHistory>().record_fall(1);
            world.resource_mut::<Treasury>().gold = 60_000;
            world.insert_resource(Works::owning(&[
                (Work::Walls, 1),
                (Work::Keep, 1),
                (Work::SecondReserve, 1),
                (Work::WiderCourt, 1),
            ]));
            world.insert_resource(Reserve::holding(&[
                Some(CardId::CastleRepair),
                Some(CardId::CastleRepair),
            ]));
            run.plan();
            let chanceries = run.sim.resource::<Works>().count(Work::Chancery);
            assert!(chanceries <= 1, "{policy:?}");
            if policy != Policy::Random {
                for work in [
                    Work::Battlements,
                    Work::Armory,
                    Work::SealHouse,
                    Work::Chancery,
                ] {
                    assert!(run.sim.resource::<Works>().has(work), "{policy:?} {work:?}");
                }
            }
            assert!(run.record.purchases.len() > 1, "{policy:?}");
        }
    }

    #[test]
    fn a_run_past_the_safety_round_is_capped() {
        let mut run = BotRun::start(config(Policy::Greedy, 5));
        run.safety_round = 1;
        let record = played_out(run);
        assert_eq!(record.ending, RunEnding::Capped);
        assert_eq!(record.final_round, 1);
        assert_eq!(record.rounds.len(), 1);
    }

    #[test]
    fn the_record_tells_which_battles_reached_exhaustion() {
        let exhausted_with = |start_secs| {
            let mut run = BotRun::start_with(config(Policy::Greedy, 5), |balance| {
                balance.exhaustion.start_secs = start_secs;
            });
            run.safety_round = 1;
            played_out(run).rounds[0].exhausted
        };
        assert!(exhausted_with(0.0));
        assert!(!exhausted_with(10_000.0));
    }

    #[test]
    fn the_record_tells_which_boss_was_fought_and_whether_it_fell() {
        let mut run = BotRun::start_with(config(Policy::Greedy, 5), |balance| {
            balance.waves.boss_round = 1;
        });
        advance_to(&mut run, RunPhase::Planning);
        let announced = run.sim.resource::<BossHistory>().current.unwrap();
        run.advance();
        run.sim.step();
        run.sim.step();
        let boss = run
            .sim
            .world_mut()
            .query::<(Entity, &WaveEnemy)>()
            .iter(run.sim.world())
            .find(|(_, enemy)| enemy.spec.is_boss())
            .map(|(entity, _)| entity)
            .unwrap();
        run.sim.edit::<Health>(boss, |health| health.current = 0.0);
        run.advance();
        assert_eq!(phase(&run.sim), RunPhase::Victory);
        assert_eq!(
            run.record.rounds[0].boss,
            Some(BossBattle {
                boss: announced,
                rematch: false,
                fell: true,
            })
        );
    }

    #[test]
    fn the_bot_opens_the_ark_and_its_levels_are_not_purchases() {
        let mut run = BotRun::start(config(Policy::Random, 3));
        advance_to(&mut run, RunPhase::Planning);
        let world = run.sim.world_mut();
        world.resource_mut::<Balance>().ark.sizes = vec![(5, 1.0)];
        let mut board = Board::starting();
        for x in 0..2 {
            let market = Construction::at_level(ConstructionKind::Market, 4);
            board.place(Lot::new(x, 0), market);
        }
        let standing = board.constructions().count() as u32;
        *world.resource_mut::<Board>() = board;
        *world.resource_mut::<Ark>() = Ark::Sealed;
        run.sim.step();
        run.settle_choices();
        assert_eq!(run.record.arks, [standing]);
        assert!(run.record.purchases.is_empty());
        assert_eq!(run.record.milestones, [2, 0]);
        assert_eq!(run.sim.resource::<Ark>(), Ark::Absent);
    }

    #[test]
    fn a_run_past_the_first_elite_records_its_embargo() {
        let run = greedy_run_of_seed_five();
        let first = run.rounds.iter().find(|record| record.embargo.is_some());
        let postponed = u32::from(run.played.iter().any(|card| card.id == CardId::SecondDawn));
        assert_eq!(first.map(|record| record.round), Some(5 + postponed));
        let victory = run.victory.unwrap_or(u32::MAX);
        let prizes = run.rounds.iter().filter(|record| match record.boss {
            Some(battle) => battle.fell && record.round > victory,
            None => record.embargo.is_some_and(|battle| battle.won),
        });
        assert_eq!(run.arks.len(), prizes.count());
    }
}
