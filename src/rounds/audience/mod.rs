use bevy::prelude::*;

use crate::board::Board;
use crate::buildings::Building;
use crate::cards::Kingdom;
use crate::cards::decrees::Decrees;
use crate::cards::effects::PlayerCards;
use crate::cards::hand::{Hand, castle_wounded};
use crate::cards::run_rules::run_rules;
use crate::core::balance::Balance;
use crate::core::rng::GameRng;
use crate::game::GameSet;
use crate::meta::loadout::RunLoadout;
use crate::rounds::audience::deals::strike;
use crate::rounds::audience::offers::{PactOffer, Realm, Realms, Target, accepts, draw_offer};
use crate::rounds::audience::visitors::{Pact, PactBalance, Visitor};
use crate::rounds::calendar::{BossHistory, CalendarRound, calendar};
use crate::rounds::decisions::{PendingDecision, its_turn};
use crate::rounds::enemy_choice::guarantee_rares;
use crate::rounds::run_effects::{RunEffect, RunEffects};
use crate::rounds::second_dawn::SecondDawn;
use crate::rounds::{MorningStep, RoundState, RunPhase};
use crate::units::combat::Health;

pub mod deals;
pub mod demo;
#[cfg(test)]
pub mod drill;
pub mod marks;
pub mod offers;
pub mod pact_list;
pub mod scene;
pub mod seer;
pub mod view;
pub mod visitors;

pub struct AudiencePlugin;

impl Plugin for AudiencePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Audience>()
            .init_resource::<AudienceLog>()
            .init_resource::<ForcedPact>()
            .add_message::<AnswerAudience>()
            .add_message::<Tidings>()
            .add_plugins(seer::SeerPlugin)
            .add_systems(
                OnEnter(RunPhase::Planning),
                (bring_rares, open_audience)
                    .chain()
                    .in_set(MorningStep::Audience),
            )
            .add_systems(
                FixedUpdate,
                its_turn(PendingDecision::Audience)
                    .pipe(answer_audience)
                    .in_set(GameSet::Orders),
            );
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Visit {
    pub visitor: Visitor,
    pub offers: Vec<PactOffer>,
}

#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct Audience {
    pub visit: Option<Visit>,
}

impl Audience {
    pub fn pending(&self) -> bool {
        self.visit.is_some()
    }
}

#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct AudienceLog {
    pub last_due: u32,
    pub waiting: bool,
    pub held: u32,
    pub came: Vec<Visitor>,
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ForcedPact(pub Option<Pact>);

#[derive(Message, Clone, Debug, PartialEq, Eq)]
pub enum AnswerAudience {
    Refuse,
    Accept { option: usize, targets: Vec<Target> },
}

#[derive(Message, Clone, Debug, PartialEq, Eq)]
pub struct Tidings(pub String);

pub fn audience_due(position: u32, pacts: &PactBalance) -> bool {
    position
        .checked_sub(pacts.first_audience)
        .is_some_and(|since| since.is_multiple_of(pacts.audience_interval))
}

pub fn free_day(today: &CalendarRound, bosses: &BossHistory) -> bool {
    let reward_day = bosses.last_fall.is_some_and(|fall| today.round == fall + 1);
    !today.kind.brings_a_boss() && !reward_day
}

impl AudienceLog {
    pub fn opens(
        &mut self,
        today: &CalendarRound,
        bosses: &BossHistory,
        pacts: &PactBalance,
    ) -> bool {
        let position = today.position;
        if audience_due(position, pacts) && position > self.last_due {
            self.last_due = position;
            self.waiting = true;
        }
        let opens = self.waiting && free_day(today, bosses);
        self.waiting &= !opens;
        opens
    }

    fn candidates(&self, realm: &Realm) -> Vec<Visitor> {
        let able: Vec<Visitor> = Visitor::ALL
            .into_iter()
            .filter(|visitor| *visitor != Visitor::Seer)
            .filter(|visitor| visitor.pacts().any(|pact| offers::fits(pact, realm)))
            .collect();
        let left: Vec<Visitor> = able
            .iter()
            .copied()
            .filter(|visitor| !self.came.contains(visitor))
            .collect();
        match left.is_empty() {
            true => able,
            false => left,
        }
    }

    fn receive(&mut self, visitor: Visitor) {
        if self.came.contains(&visitor) {
            self.came.clear();
        }
        self.came.push(visitor);
    }
}

fn offers_of(visitor: Visitor, realm: &Realm, rng: &mut GameRng) -> Vec<PactOffer> {
    visitor
        .pacts()
        .filter_map(|pact| draw_offer(pact, realm, rng))
        .collect()
}

fn forced_visitor(forced: Option<Pact>, first: bool, realm: &Realm) -> Option<Visitor> {
    let pact = forced.filter(|pact| offers::fits(*pact, realm))?;
    Some(pact.visitor()).filter(|visitor| first || *visitor != Visitor::Seer)
}

pub fn draw_visit(
    log: &AudienceLog,
    realm: &Realm,
    balance: &PactBalance,
    forced: Option<Pact>,
    rng: &mut GameRng,
) -> Option<Visit> {
    let first = log.held == 0;
    let visitor = if let Some(visitor) = forced_visitor(forced, first, realm) {
        visitor
    } else if first && rng.below(balance.seer_chance) == 0 {
        Visitor::Seer
    } else {
        let possible = log.candidates(realm);
        *possible.get(rng.below(possible.len()))?
    };
    let offers = offers_of(visitor, realm, rng);
    (!offers.is_empty()).then_some(Visit { visitor, offers })
}

#[allow(clippy::too_many_arguments)]
fn bring_rares(
    balance: Res<Balance>,
    loadout: Res<RunLoadout>,
    board: Res<Board>,
    cards: Res<PlayerCards>,
    decrees: Res<Decrees>,
    dawn: Res<SecondDawn>,
    buildings: Query<(&Building, &Health)>,
    mut effects: ResMut<RunEffects>,
    mut hand: ResMut<Hand>,
    mut rng: ResMut<GameRng>,
) {
    if !effects.has(RunEffect::RareHand) {
        return;
    }
    let kingdom = Kingdom {
        board: &board,
        collection: &cards.collection,
        decrees: &decrees,
        castle_wounded: castle_wounded(buildings.iter()),
        rules: run_rules(&loadout, &balance),
        dawn: *dawn,
    };
    guarantee_rares(
        &mut hand,
        &kingdom,
        balance.effects.hand_rares,
        &balance.cards.seals,
        &mut rng,
    );
    effects.use_up(RunEffect::RareHand);
}

fn open_audience(
    round: Res<RoundState>,
    bosses: Res<BossHistory>,
    realms: Realms,
    mut rng: ResMut<GameRng>,
    mut log: ResMut<AudienceLog>,
    mut forced: ResMut<ForcedPact>,
    mut audience: ResMut<Audience>,
) {
    let balance: &Balance = &realms.balance;
    let today = calendar(round.today(), &bosses, &balance.waves);
    if !log.opens(&today, &bosses, &balance.pacts) {
        return;
    }
    audience.visit = draw_visit(&log, &realms.realm(), &balance.pacts, forced.0, &mut rng);
    log.held += 1;
    if let Some(visit) = &audience.visit {
        log.receive(visit.visitor);
        if visit
            .offers
            .iter()
            .any(|offer| Some(offer.pact) == forced.0)
        {
            forced.0 = None;
        }
    }
}

fn answer_audience(
    In(its_turn): In<bool>,
    mut commands: Commands,
    mut answers: MessageReader<AnswerAudience>,
    realms: Realms,
    mut audience: ResMut<Audience>,
) {
    let answer = answers.read().filter(|_| its_turn).last().cloned();
    let Some((answer, visit)) = answer.zip(audience.visit.clone()) else {
        return;
    };
    let deal = match answer {
        AnswerAudience::Refuse => None,
        AnswerAudience::Accept { option, targets } => {
            let Some(offer) = visit.offers.get(option) else {
                return;
            };
            if !accepts(offer, &targets, &realms.realm()) {
                return;
            }
            Some((offer.clone(), targets))
        }
    };
    audience.visit = None;
    if let Some((offer, targets)) = deal {
        commands.queue(move |world: &mut World| strike(world, &offer, &targets));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::influence::UpgradeKind;
    use crate::board::{Construction, ConstructionKind, Lot};
    use crate::bot::driver::castle_health;
    use crate::cards::faction::FactionCards;
    use crate::cards::hand::PlayCard;
    use crate::cards::hand::RerollHand;
    use crate::cards::seals::{Card, Seal};
    use crate::cards::{CardId, Rarity, card_def};
    use crate::core::sim::Sim;
    use crate::economy::Treasury;
    use crate::meta::house_rules::RuleVariant;
    use crate::meta::lineage::Lineage;
    use crate::meta::trials::Trial;
    use crate::rounds::audience::drill::{DAY, answer, offer, plan_day, run_on, strike_deal};
    use crate::rounds::audience::offers::tests::Court;
    use crate::rounds::audience::seer::{Promise, SeerMarks};
    use crate::rounds::calendar::CalendarDay;
    use crate::rounds::waves::WaveBalance;
    use crate::rounds::{StartBattle, WaveSchedule};
    use crate::units::Faction;

    fn gold(sim: &Sim) -> u32 {
        sim.resource::<Treasury>().gold
    }

    fn set_gold(sim: &mut Sim, gold: u32) {
        sim.world_mut().resource_mut::<Treasury>().gold = gold;
    }

    fn open_days(
        days: std::ops::RangeInclusive<u32>,
        bosses: impl Fn(u32) -> BossHistory,
    ) -> Vec<u32> {
        let mut log = AudienceLog::default();
        days.filter(|round| {
            let bosses = bosses(*round);
            let today = calendar(*round, &bosses, &WaveBalance::default());
            log.opens(&today, &bosses, &PactBalance::default())
        })
        .collect()
    }

    fn falls(fallen: &[u32]) -> impl Fn(u32) -> BossHistory + '_ {
        move |round| {
            let mut bosses = BossHistory::default();
            for fall in fallen.iter().filter(|fall| **fall < round) {
                bosses.record_fall(CalendarDay::from(*fall));
            }
            bosses
        }
    }

    fn surviving(first_boss: u32, fall: u32) -> impl Fn(u32) -> BossHistory {
        move |round| {
            let survivor = (first_boss < round && round <= fall).then_some(Health {
                current: 50.0,
                max: 100.0,
            });
            BossHistory {
                survivor,
                ..falls(&[fall])(round)
            }
        }
    }

    #[test]
    fn the_audiences_come_on_the_third_day_and_every_five_after_it() {
        let pacts = PactBalance::default();
        let due: Vec<u32> = (1..=33)
            .filter(|round| audience_due(*round, &pacts))
            .collect();
        assert_eq!(due, [3, 8, 13, 18, 23, 28, 33]);
        assert_eq!(open_days(1..=24, falls(&[15, 20])), [3, 8, 13, 18, 23]);
    }

    #[test]
    fn a_boss_that_falls_on_seventeen_pushes_the_audience_past_its_reward() {
        assert_eq!(open_days(14..=24, surviving(15, 17)), [19, 23]);
        assert_eq!(open_days(14..=24, surviving(15, 18)), [20, 23]);
        assert_eq!(open_days(14..=24, surviving(15, 19)), [21, 23]);
    }

    #[test]
    fn two_audiences_due_during_the_wait_become_one() {
        assert_eq!(open_days(14..=30, surviving(15, 24)), [26, 28]);
    }

    fn open_rounds(postponements: &[(u32, u32)], last: u32) -> Vec<u32> {
        let mut state = RoundState::default();
        let mut log = AudienceLog::default();
        let mut bosses = BossHistory::default();
        let mut opened = Vec::new();
        while state.round <= last {
            let today = calendar(state.today(), &bosses, &WaveBalance::default());
            if log.opens(&today, &bosses, &PactBalance::default()) {
                opened.push(state.round);
            }
            let round = state.round;
            for (_, days) in postponements.iter().filter(|(on, _)| *on == round) {
                state.postpone(*days);
            }
            if today.kind.brings_a_boss() {
                bosses.record_fall(state.today());
            }
            state.advance();
        }
        opened
    }

    #[test]
    fn a_delay_only_pushes_the_audiences_that_have_not_opened() {
        assert_eq!(open_rounds(&[], 24), [3, 8, 13, 18, 23]);
        assert_eq!(open_rounds(&[(3, 1)], 24), [3, 9, 14, 19, 24]);
        assert_eq!(open_rounds(&[(12, 1)], 24), [3, 8, 14, 19, 24]);
        assert_eq!(open_rounds(&[(9, 2)], 25), [3, 8, 15, 20, 25]);
    }

    fn generous(loadout: RunLoadout) -> Court {
        let mut board = Board::starting();
        board.place_upgrade(Lot::new(0, 0), UpgradeKind::Forge);
        Court {
            loadout,
            board,
            gold: 2000,
            castle: Health {
                current: 40.0,
                max: 100.0,
            },
            ..Court::default()
        }
    }

    fn facing(trial: Trial) -> RunLoadout {
        RunLoadout {
            trial: Some(trial),
            ..RunLoadout::default()
        }
    }

    #[test]
    fn a_house_or_trial_rule_never_brings_a_pact_it_forbids() {
        let coin = RunLoadout {
            lineage: Lineage::Coin,
            variant: RuleVariant::Alternative,
            ..RunLoadout::default()
        };
        let cases = [
            (coin, vec![Pact::Loan, Pact::InterestDeed]),
            (
                facing(Trial::Lawless),
                vec![Pact::WildDecree, Pact::ProfaneAegis, Pact::LastingOmen],
            ),
            (facing(Trial::GlassRealm), vec![Pact::Convalescence]),
        ];
        for (loadout, forbidden) in cases {
            let court = generous(loadout);
            let mut seen = Vec::new();
            for seed in 0..100 {
                let mut rng = GameRng::seeded(seed);
                let mut log = AudienceLog::default();
                for _ in 0..20 {
                    let visit =
                        draw_visit(&log, &court.realm(), &court.balance.pacts, None, &mut rng)
                            .expect("sempre há quem visite");
                    log.held += 1;
                    log.receive(visit.visitor);
                    seen.extend(visit.offers.iter().map(|offer| offer.pact));
                }
            }
            assert!(seen.iter().all(|pact| !forbidden.contains(pact)));
            assert!(seen.contains(&Pact::SwornTroops));
            assert!(seen.contains(&Pact::TwinReflection));
        }
    }

    #[test]
    fn a_visitor_without_pacts_is_not_counted_as_seen() {
        let coin = RunLoadout {
            lineage: Lineage::Coin,
            variant: RuleVariant::Alternative,
            ..RunLoadout::default()
        };
        let court = generous(coin);
        let came = visitors(&court, 5, 40);
        assert!(!came.contains(&Visitor::Usurer));
        let log = AudienceLog {
            held: 1,
            came: Visitor::ALL
                .into_iter()
                .filter(|visitor| *visitor != Visitor::Usurer)
                .collect(),
            ..AudienceLog::default()
        };
        assert!(!log.candidates(&court.realm()).contains(&Visitor::Usurer));
        assert_eq!(
            log.candidates(&generous(RunLoadout::default()).realm()),
            [Visitor::Usurer]
        );
    }

    fn visitors(court: &Court, seed: u64, audiences: usize) -> Vec<Visitor> {
        let mut rng = GameRng::seeded(seed);
        let mut log = AudienceLog::default();
        let mut came = Vec::new();
        for _ in 0..audiences {
            let visit = draw_visit(&log, &court.realm(), &court.balance.pacts, None, &mut rng);
            log.held += 1;
            if let Some(visit) = visit {
                log.receive(visit.visitor);
                came.push(visit.visitor);
            }
        }
        came
    }

    #[test]
    fn a_visitor_never_returns_before_every_possible_one_has_come() {
        let court = Court {
            castle: Health {
                current: 50.0,
                max: 100.0,
            },
            ..Court::default()
        };
        let possible = Visitor::ALL
            .into_iter()
            .filter(|visitor| {
                *visitor != Visitor::Seer
                    && visitor
                        .pacts()
                        .any(|pact| offers::fits(pact, &court.realm()))
            })
            .count();
        for seed in 0..100 {
            let came = visitors(&court, seed, 30);
            let others: Vec<Visitor> = came
                .iter()
                .copied()
                .filter(|visitor| *visitor != Visitor::Seer)
                .collect();
            for (index, visitor) in others[..possible].iter().enumerate() {
                assert!(!others[..index].contains(visitor), "{came:?}");
            }
        }
    }

    #[test]
    fn a_forced_pact_brings_its_visitor_and_the_seer_only_to_the_first_audience() {
        let court = Court::default();
        let visitor = |pact, held, seed| {
            let log = AudienceLog {
                held,
                ..AudienceLog::default()
            };
            let mut rng = GameRng::seeded(seed);
            let pacts = &court.balance.pacts;
            draw_visit(&log, &court.realm(), pacts, Some(pact), &mut rng).map(|visit| visit.visitor)
        };
        for seed in 0..30 {
            assert_eq!(visitor(Pact::Loan, 0, seed), Some(Visitor::Usurer));
            assert_eq!(visitor(Pact::Loan, 2, seed), Some(Visitor::Usurer));
            assert_eq!(visitor(Pact::MarkedSquad, 0, seed), Some(Visitor::Seer));
            assert_ne!(visitor(Pact::MarkedSquad, 1, seed), Some(Visitor::Seer));
        }
    }

    #[test]
    fn the_seer_only_comes_to_the_first_audience_in_a_third_of_the_runs() {
        let court = Court::default();
        let runs = 3_000;
        let mut first = 0;
        for seed in 0..runs {
            let came = visitors(&court, seed, 14);
            first += u32::from(came[0] == Visitor::Seer);
            assert!(!came[1..].contains(&Visitor::Seer));
        }
        let share = first as f32 / runs as f32;
        assert!((0.3..0.37).contains(&share), "{share}");
    }

    #[test]
    fn the_audience_opens_on_the_third_day_and_not_on_the_fourth() {
        assert!(!run_on(DAY).resource::<Audience>().pending());
        let sim = run_on(3);
        let visit = sim.resource::<Audience>().visit.expect("visitante");
        assert!((1..=2).contains(&visit.offers.len()));
        assert_eq!(sim.resource::<AudienceLog>().came, [visit.visitor]);
    }

    #[test]
    fn the_audience_holds_the_planning_and_refusing_it_changes_nothing() {
        let mut sim = run_on(3);
        set_gold(&mut sim, 500);
        let hand = sim.resource::<Hand>();
        let plan = sim.resource::<WaveSchedule>();
        let castle = castle_health(&mut sim);
        sim.world_mut().write_message(RerollHand);
        sim.world_mut().write_message(StartBattle);
        sim.step();
        sim.step();
        assert_eq!(sim.resource::<Hand>(), hand);
        assert_eq!(
            *sim.world().resource::<State<RunPhase>>().get(),
            RunPhase::Planning
        );
        answer(&mut sim, AnswerAudience::Refuse);
        assert!(!sim.resource::<Audience>().pending());
        assert_eq!(gold(&sim), 500);
        assert_eq!(sim.resource::<Hand>(), hand);
        assert_eq!(sim.resource::<WaveSchedule>(), plan);
        assert_eq!(castle_health(&mut sim), castle);
        assert!(sim.resource::<RunEffects>().active().is_empty());
        sim.world_mut().write_message(RerollHand);
        sim.step();
        sim.step();
        assert_ne!(sim.resource::<Hand>(), hand);
    }

    #[test]
    fn the_quick_sale_pays_eighty_and_charges_twice_for_the_rerolls_of_three_days() {
        let mut sim = run_on(DAY);
        let before = gold(&sim);
        strike_deal(&mut sim, Pact::QuickSale, Vec::new());
        assert_eq!(gold(&sim), before + 80);
        let factor = |sim: &Sim| {
            let balance = sim.resource::<Balance>();
            sim.resource::<RunEffects>().reroll_price_factor(&balance)
        };
        let mut factors = vec![factor(&sim)];
        for round in [5, 6, 7] {
            plan_day(&mut sim, round);
            factors.push(factor(&sim));
        }
        assert_eq!(factors, [2, 2, 2, 1]);
    }

    fn rares(sim: &Sim) -> usize {
        sim.resource::<Hand>()
            .cards()
            .filter(|card| card_def(card.id).rarity == Rarity::Rare)
            .count()
    }

    #[test]
    fn the_rare_shipment_costs_its_price_and_fills_only_the_next_hand() {
        let mut sim = run_on(DAY);
        sim.world_mut()
            .resource_mut::<Board>()
            .place(Lot::new(0, 0), Construction::new(ConstructionKind::Archery));
        set_gold(&mut sim, 100);
        let hand = sim.resource::<Hand>();
        strike_deal(&mut sim, Pact::RareShipment, Vec::new());
        let price = sim.resource::<Balance>().pacts.shipment_price;
        assert_eq!(gold(&sim), 100 - price);
        assert_eq!(sim.resource::<Hand>(), hand);
        plan_day(&mut sim, 6);
        assert!(rares(&sim) >= 2, "{:?}", sim.resource::<Hand>());
        assert!(!sim.resource::<RunEffects>().has(RunEffect::RareHand));
    }

    #[test]
    fn the_rares_of_the_shipment_spare_the_faction_card() {
        let mut sim = run_on(DAY);
        set_gold(&mut sim, 100);
        strike_deal(&mut sim, Pact::RareShipment, Vec::new());
        sim.world_mut().resource_mut::<FactionCards>().earned = Some(Faction::Red);
        plan_day(&mut sim, 6);
        let cards: Vec<Card> = sim.resource::<Hand>().cards().collect();
        let red = |card: &Card| card.id.def().faction == Some(Faction::Red);
        assert!(cards.iter().any(red), "{cards:?}");
        assert!(rares(&sim) >= 2, "{cards:?}");
    }

    fn play_the_dawn(sim: &mut Sim, card: Card) {
        set_gold(sim, 1_000);
        *sim.world_mut().resource_mut::<Hand>() = Hand::dealt(vec![card]);
        sim.world_mut().write_message(PlayCard {
            slot_in_hand: 0,
            lot: None,
        });
        sim.step();
        sim.step();
        assert_eq!(sim.resource::<Hand>().cards().count(), 0);
    }

    fn first_open(sim: &mut Sim, mut days: std::ops::RangeInclusive<u32>) -> Option<u32> {
        days.find(|round| {
            plan_day(sim, *round);
            sim.resource::<Audience>().pending()
        })
    }

    #[test]
    fn the_second_dawn_pushes_the_audience_one_day_and_its_twin_two() {
        let dawn = Card::from(CardId::SecondDawn);
        let twin = Card::sealed(CardId::SecondDawn, Seal::Twin);
        for (card, day) in [(dawn, 14), (twin, 15)] {
            let mut sim = run_on(12);
            play_the_dawn(&mut sim, card);
            assert_eq!(first_open(&mut sim, 13..=16), Some(day));
        }
    }

    #[test]
    fn the_second_dawn_pushes_the_mark_but_not_the_days_of_a_pact() {
        let mut sim = run_on(DAY);
        let lot = Lot::new(0, 0);
        sim.world_mut()
            .resource_mut::<Board>()
            .place(lot, Construction::new(ConstructionKind::Archery));
        sim.world_mut()
            .resource_mut::<SeerMarks>()
            .mark(&[lot], Promise::Level);
        strike_deal(&mut sim, Pact::QuickSale, Vec::new());
        play_the_dawn(&mut sim, CardId::SecondDawn.into());
        let dear = |sim: &Sim| sim.resource::<RunEffects>().has(RunEffect::DearReroll);
        let level = |sim: &Sim| {
            let archery = sim.resource::<Board>().construction(lot);
            archery.map(|archery| archery.level)
        };
        plan_day(&mut sim, 6);
        assert!(dear(&sim));
        plan_day(&mut sim, 7);
        assert!(!dear(&sim));
        plan_day(&mut sim, 10);
        assert_eq!(level(&sim), Some(1));
        plan_day(&mut sim, 11);
        assert_eq!(level(&sim), Some(2));
        assert_eq!(sim.resource::<RoundState>().today().position, 10);
    }

    #[test]
    fn an_unknown_option_leaves_the_audience_open() {
        let mut sim = run_on(DAY);
        offer(&mut sim, Pact::QuickSale);
        answer(
            &mut sim,
            AnswerAudience::Accept {
                option: 4,
                targets: Vec::new(),
            },
        );
        assert!(sim.resource::<Audience>().pending());
    }
}
