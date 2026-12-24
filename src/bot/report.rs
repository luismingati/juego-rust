use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use crate::board::doctrines::{APEX_LEVEL, DOCTRINE_LEVEL, Doctrine};
use crate::board::plans::PlanKind;
use crate::board::{MAX_SIZE, expansions};
use crate::bot::forced::Forced;
use crate::bot::policy::Policy;
use crate::buildings::works::Work;
use crate::cards::faction::faction_set;
use crate::cards::fusions::Fusion;
use crate::cards::powers::marks::Mark;
use crate::cards::seals::{Card, Seal};
use crate::cards::{CardId, CardType, catalog};
use crate::rounds::audience::visitors::Pact;
use crate::rounds::bosses::Boss;
use crate::rounds::embargo::Embargo;
use crate::ui::wave_preview::faction_label;
use crate::units::Faction;
use crate::units::combat::Health;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RunEnding {
    Fallen,
    Capped,
    Stalled,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BossBattle {
    pub boss: Boss,
    pub rematch: bool,
    pub fell: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FactionWave {
    pub faction: Faction,
    pub traits: usize,
    pub won: bool,
    pub card: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EmbargoBattle {
    pub embargo: Embargo,
    pub won: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purchase {
    Level,
    Work(Work),
    Reroll,
}

impl Purchase {
    fn all() -> impl Iterator<Item = Self> {
        [Self::Level]
            .into_iter()
            .chain(Work::ALL.into_iter().map(Self::Work))
            .chain([Self::Reroll])
    }

    fn name(self) -> &'static str {
        match self {
            Self::Level => "Nível",
            Self::Work(work) => work.name(),
            Self::Reroll => "Troca de Mão",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoundRecord {
    pub round: u32,
    pub castle: Health,
    pub gold_saved: u32,
    pub blow: f32,
    pub boss: Option<BossBattle>,
    pub faction: Option<FactionWave>,
    pub embargo: Option<EmbargoBattle>,
    pub exhausted: bool,
}

pub const MILESTONE_LEVELS: [u8; 2] = [DOCTRINE_LEVEL, APEX_LEVEL];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DoctrinePick {
    pub doctrine: Doctrine,
    pub offered: [Doctrine; 2],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MarkReached {
    pub card: CardId,
    pub mark: Mark,
    pub round: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PactAnswer {
    pub offered: Vec<Pact>,
    pub struck: Option<Pact>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RunRecord {
    pub policy: Policy,
    pub seed: u64,
    pub crest: u32,
    pub ending: RunEnding,
    pub victory: Option<u32>,
    pub final_round: u32,
    pub rounds: Vec<RoundRecord>,
    pub offered: Vec<Card>,
    pub played: Vec<Card>,
    pub purchases: Vec<Purchase>,
    pub arks: Vec<u32>,
    pub doctrines: Vec<DoctrinePick>,
    pub audiences: Vec<PactAnswer>,
    pub milestones: [u32; MILESTONE_LEVELS.len()],
    pub plans: BTreeSet<PlanKind>,
    pub expansions: u32,
    pub power_copies: Vec<(CardId, u32)>,
    pub marks: Vec<MarkReached>,
}

impl RunRecord {
    fn reign_rounds(&self) -> impl Iterator<Item = &RoundRecord> {
        let victory = self.victory.unwrap_or(u32::MAX);
        self.rounds
            .iter()
            .filter(move |record| record.round > victory)
    }

    pub fn struck(&self, pact: Pact) -> bool {
        self.audiences
            .iter()
            .any(|answer| answer.struck == Some(pact))
    }

    fn fell_to(&self) -> Option<Boss> {
        let last = self
            .rounds
            .last()
            .filter(|_| self.ending == RunEnding::Fallen)?;
        last.boss.map(|battle| battle.boss)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoundAverage {
    pub round: u32,
    pub runs: u32,
    pub castle_health: f32,
    pub castle_fraction: f32,
    pub gold_saved: f32,
    pub median_blow: f32,
    pub largest_blow: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CardRate {
    pub card: CardId,
    pub offered: u32,
    pub played: u32,
}

impl CardRate {
    pub fn rate(&self) -> f32 {
        ratio(self.played, self.offered)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spread {
    pub count: u32,
    pub mean: f32,
    pub median: f32,
    pub largest: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BossTally {
    pub boss: Boss,
    pub arrivals: u32,
    pub battles: u32,
    pub falls: u32,
    pub runs_ended_before_victory: u32,
    pub runs_ended_in_reign: u32,
}

impl BossTally {
    pub fn runs_ended(&self) -> u32 {
        self.runs_ended_before_victory + self.runs_ended_in_reign
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ArrivalTally {
    pub arrivals: u32,
    pub runs_ended: u32,
}

impl ArrivalTally {
    fn rate(self) -> f32 {
        ratio(self.runs_ended, self.arrivals)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArrivalBand {
    pub first_round: u32,
    pub bosses: [ArrivalTally; Boss::ALL.len()],
}

impl ArrivalBand {
    fn arrivals(&self) -> u32 {
        self.bosses.iter().map(|tally| tally.arrivals).sum()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ExhaustionTally {
    pub battles: u32,
    pub exhausted: u32,
    pub runs: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BattleTally {
    pub battles: u32,
    pub won: u32,
}

impl BattleTally {
    fn of(battles: impl Iterator<Item = EmbargoBattle>) -> Self {
        battles.fold(Self::default(), |tally, battle| Self {
            battles: tally.battles + 1,
            won: tally.won + u32::from(battle.won),
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EmbargoTally {
    pub embargo: Embargo,
    pub elites: BattleTally,
    pub bosses: BattleTally,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ArkTally {
    pub opened: u32,
    pub levels: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PurchaseTally {
    pub purchase: Purchase,
    pub total: u32,
    pub runs: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DoctrineTally {
    pub doctrine: Doctrine,
    pub offered: u32,
    pub picked: u32,
    pub runs: u32,
    pub victories: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SealTally {
    pub seal: Seal,
    pub offered: u32,
    pub played: u32,
    pub runs: u32,
    pub victories: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PactTally {
    pub pact: Pact,
    pub offered: u32,
    pub struck: u32,
    pub runs: u32,
    pub victories: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MilestoneTally {
    pub level: u8,
    pub constructions: u32,
    pub runs: u32,
    pub victories: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FusionTally {
    pub fusion: Fusion,
    pub arrived: u32,
    pub played: u32,
    pub victories: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FactionCardTally {
    pub card: CardId,
    pub offered: u32,
    pub played: u32,
    pub runs: u32,
    pub victories: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FactionWaveTally {
    pub faction: Faction,
    pub traits: usize,
    pub won: u32,
    pub cards: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlanTally {
    pub plan: PlanKind,
    pub runs: u32,
    pub victories: u32,
    pub runs_without: u32,
    pub victories_without: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExpansionTally {
    pub expansions: u32,
    pub runs: u32,
    pub victories: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PowerTally {
    pub card: CardId,
    pub copies: Spread,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MarkTally {
    pub card: CardId,
    pub mark: Mark,
    pub runs: u32,
    pub victories: u32,
    pub runs_before_the_fall: u32,
    pub victories_before_the_fall: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PolicyReport {
    pub policy: Policy,
    pub runs: u32,
    pub victories: u32,
    pub stalled: Vec<u64>,
    pub capped: Vec<u64>,
    pub defeats_by_round: BTreeMap<u32, u32>,
    pub reign_ends_by_round: BTreeMap<u32, u32>,
    pub final_round: Spread,
    pub reign_final_round: Spread,
    pub past_distant_round: u32,
    pub reign_gold: Spread,
    pub bosses: Vec<BossTally>,
    pub arrival_bands: Vec<ArrivalBand>,
    pub exhaustion: ExhaustionTally,
    pub purchases: Vec<PurchaseTally>,
    pub embargoes: Vec<EmbargoTally>,
    pub arks: ArkTally,
    pub rounds: Vec<RoundAverage>,
    pub cards: Vec<CardRate>,
    pub seals: Vec<SealTally>,
    pub doctrines: Vec<DoctrineTally>,
    pub pacts: Vec<PactTally>,
    pub fusions: Vec<FusionTally>,
    pub milestones: Vec<MilestoneTally>,
    pub faction_cards: Vec<FactionCardTally>,
    pub faction_waves: Vec<FactionWaveTally>,
    pub plans: Vec<PlanTally>,
    pub expansions: Vec<ExpansionTally>,
    pub powers: Vec<PowerTally>,
    pub marks: Vec<MarkTally>,
}

impl PolicyReport {
    pub fn win_rate(&self) -> f32 {
        ratio(self.victories, self.runs)
    }

    pub fn mean_card_rate(&self) -> f32 {
        if self.cards.is_empty() {
            return 0.0;
        }
        self.cards.iter().map(CardRate::rate).sum::<f32>() / self.cards.len() as f32
    }
}

fn ratio(part: u32, whole: u32) -> f32 {
    if whole == 0 {
        return 0.0;
    }
    part as f32 / whole as f32
}

fn spread(mut values: Vec<u32>) -> Spread {
    values.sort_unstable();
    let Some(largest) = values.last().copied() else {
        return Spread::default();
    };
    let middle = values.len() / 2;
    let median = if values.len().is_multiple_of(2) {
        (values[middle - 1] + values[middle]) as f32 / 2.0
    } else {
        values[middle] as f32
    };
    let sum: u64 = values.iter().map(|value| u64::from(*value)).sum();
    Spread {
        count: values.len() as u32,
        mean: sum as f32 / values.len() as f32,
        median,
        largest,
    }
}

const DISTANT_ROUND: u32 = 50;
const FEW_RUNS: u32 = 30;
const ARRIVAL_BAND_ROUNDS: u32 = 5;

pub fn aggregate(policy: Policy, runs: &[RunRecord]) -> PolicyReport {
    let reigns: Vec<&RunRecord> = runs.iter().filter(|run| run.victory.is_some()).collect();
    let fallen_early = runs.iter().filter(|run| run.victory.is_none());
    PolicyReport {
        policy,
        runs: runs.len() as u32,
        victories: reigns.len() as u32,
        stalled: seeds_ending(runs, RunEnding::Stalled),
        capped: seeds_ending(runs, RunEnding::Capped),
        defeats_by_round: falls_by_round(fallen_early),
        reign_ends_by_round: falls_by_round(reigns.iter().copied()),
        final_round: spread(runs.iter().map(|run| run.final_round).collect()),
        reign_final_round: spread(reigns.iter().map(|run| run.final_round).collect()),
        past_distant_round: reigns
            .iter()
            .filter(|run| run.final_round > DISTANT_ROUND)
            .count() as u32,
        reign_gold: spread(
            reigns
                .iter()
                .flat_map(|run| run.reign_rounds())
                .map(|record| record.gold_saved)
                .collect(),
        ),
        bosses: Boss::ALL.map(|boss| boss_tally(boss, runs)).to_vec(),
        arrival_bands: arrival_bands(runs),
        exhaustion: exhaustion_tally(runs),
        purchases: Purchase::all()
            .map(|purchase| purchase_tally(purchase, runs))
            .collect(),
        embargoes: Embargo::ALL
            .into_iter()
            .map(|embargo| embargo_tally(embargo, runs))
            .collect(),
        arks: ark_tally(runs),
        rounds: round_averages(runs),
        cards: card_rates(runs),
        seals: Seal::ALL.map(|seal| seal_tally(seal, runs)).to_vec(),
        doctrines: doctrine_tallies(runs),
        pacts: Pact::ALL.map(|pact| pact_tally(pact, runs)).to_vec(),
        fusions: Fusion::ALL
            .map(|fusion| fusion_tally(fusion, runs))
            .to_vec(),
        milestones: milestone_tallies(runs),
        faction_cards: Faction::ALL
            .into_iter()
            .flat_map(faction_set)
            .map(|card| faction_card_tally(card, runs))
            .collect(),
        faction_waves: faction_wave_tallies(runs),
        plans: PlanKind::ALL.map(|plan| plan_tally(plan, runs)).to_vec(),
        expansions: expansion_tallies(runs),
        powers: power_tallies(runs),
        marks: mark_tallies(runs),
    }
}

fn seeds_ending(runs: &[RunRecord], ending: RunEnding) -> Vec<u64> {
    runs.iter()
        .filter(|run| run.ending == ending)
        .map(|run| run.seed)
        .collect()
}

fn falls_by_round<'a>(runs: impl Iterator<Item = &'a RunRecord>) -> BTreeMap<u32, u32> {
    let mut falls = BTreeMap::new();
    for run in runs.filter(|run| run.ending == RunEnding::Fallen) {
        *falls.entry(run.final_round).or_insert(0) += 1;
    }
    falls
}

fn boss_tally(boss: Boss, runs: &[RunRecord]) -> BossTally {
    let battles: Vec<BossBattle> = runs
        .iter()
        .flat_map(|run| &run.rounds)
        .filter_map(|record| record.boss)
        .filter(|battle| battle.boss == boss)
        .collect();
    let ended = |won: bool| {
        runs.iter()
            .filter(|run| run.victory.is_some() == won && run.fell_to() == Some(boss))
            .count() as u32
    };
    BossTally {
        boss,
        arrivals: battles.iter().filter(|battle| !battle.rematch).count() as u32,
        battles: battles.len() as u32,
        falls: battles.iter().filter(|battle| battle.fell).count() as u32,
        runs_ended_before_victory: ended(false),
        runs_ended_in_reign: ended(true),
    }
}

fn arrival_bands(runs: &[RunRecord]) -> Vec<ArrivalBand> {
    let mut bands: BTreeMap<u32, ArrivalBand> = BTreeMap::new();
    for run in runs {
        let arrivals = run.rounds.iter().filter_map(|record| {
            let battle = record.boss.filter(|battle| !battle.rematch)?;
            Some((record.round, battle.boss))
        });
        let last_arrival = arrivals.clone().next_back();
        for arrival in arrivals {
            let (round, boss) = arrival;
            let first_round = round - round % ARRIVAL_BAND_ROUNDS;
            let band = bands.entry(first_round).or_insert_with(|| ArrivalBand {
                first_round,
                bosses: Default::default(),
            });
            let tally = &mut band.bosses[boss as usize];
            tally.arrivals += 1;
            if Some(arrival) == last_arrival && run.fell_to() == Some(boss) {
                tally.runs_ended += 1;
            }
        }
    }
    bands.into_values().collect()
}

fn fair_rates(bands: &[ArrivalBand]) -> [f32; Boss::ALL.len()] {
    let shared: Vec<&ArrivalBand> = bands
        .iter()
        .filter(|band| band.bosses.iter().all(|tally| tally.arrivals > 0))
        .collect();
    let weight: u32 = shared.iter().map(|band| band.arrivals()).sum();
    std::array::from_fn(|boss| {
        shared
            .iter()
            .map(|band| band.bosses[boss].rate() * ratio(band.arrivals(), weight))
            .sum()
    })
}

fn exhaustion_tally(runs: &[RunRecord]) -> ExhaustionTally {
    let exhausted = |run: &RunRecord| run.rounds.iter().filter(|round| round.exhausted).count();
    ExhaustionTally {
        battles: runs.iter().map(|run| run.rounds.len()).sum::<usize>() as u32,
        exhausted: runs.iter().map(exhausted).sum::<usize>() as u32,
        runs: runs.iter().filter(|run| exhausted(run) > 0).count() as u32,
    }
}

fn purchase_tally(purchase: Purchase, runs: &[RunRecord]) -> PurchaseTally {
    let bought = |run: &RunRecord| {
        run.purchases
            .iter()
            .filter(|other| **other == purchase)
            .count()
    };
    PurchaseTally {
        purchase,
        total: runs.iter().map(bought).sum::<usize>() as u32,
        runs: runs.iter().filter(|run| bought(run) > 0).count() as u32,
    }
}

fn embargo_tally(embargo: Embargo, runs: &[RunRecord]) -> EmbargoTally {
    let against = |boss: bool| {
        BattleTally::of(
            runs.iter()
                .flat_map(|run| &run.rounds)
                .filter(|record| record.boss.is_some() == boss)
                .filter_map(|record| record.embargo)
                .filter(|battle| battle.embargo == embargo),
        )
    };
    EmbargoTally {
        embargo,
        elites: against(false),
        bosses: against(true),
    }
}

fn ark_tally(runs: &[RunRecord]) -> ArkTally {
    let arks = || runs.iter().flat_map(|run| &run.arks);
    ArkTally {
        opened: arks().count() as u32,
        levels: arks().sum(),
    }
}

fn victories_among<'a>(runs: impl Iterator<Item = &'a RunRecord>) -> (u32, u32) {
    runs.fold((0, 0), |(count, won), run| {
        (count + 1, won + u32::from(run.victory.is_some()))
    })
}

fn seal_tally(seal: Seal, runs: &[RunRecord]) -> SealTally {
    let sealed =
        |cards: &[Card]| cards.iter().filter(|card| card.seal == Some(seal)).count() as u32;
    let (played_runs, victories) =
        victories_among(runs.iter().filter(|run| sealed(&run.played) > 0));
    SealTally {
        seal,
        offered: runs.iter().map(|run| sealed(&run.offered)).sum(),
        played: runs.iter().map(|run| sealed(&run.played)).sum(),
        runs: played_runs,
        victories,
    }
}

fn doctrine_tallies(runs: &[RunRecord]) -> Vec<DoctrineTally> {
    let mut tallies: BTreeMap<Doctrine, DoctrineTally> = BTreeMap::new();
    let mut tally_of = |doctrine: Doctrine, picked: bool| {
        let tally = tallies.entry(doctrine).or_insert(DoctrineTally {
            doctrine,
            offered: 0,
            picked: 0,
            runs: 0,
            victories: 0,
        });
        tally.offered += 1;
        tally.picked += u32::from(picked);
    };
    for pick in runs.iter().flat_map(|run| &run.doctrines) {
        for doctrine in pick.offered {
            tally_of(doctrine, doctrine == pick.doctrine);
        }
    }
    tallies
        .into_values()
        .map(|tally| {
            let (runs, victories) = victories_among(runs.iter().filter(|run| {
                run.doctrines
                    .iter()
                    .any(|pick| pick.doctrine == tally.doctrine)
            }));
            DoctrineTally {
                runs,
                victories,
                ..tally
            }
        })
        .collect()
}

fn pact_tally(pact: Pact, runs: &[RunRecord]) -> PactTally {
    let answers = || runs.iter().flat_map(|run| &run.audiences);
    let (struck_in, victories) = victories_among(runs.iter().filter(|run| run.struck(pact)));
    PactTally {
        pact,
        offered: answers()
            .filter(|answer| answer.offered.contains(&pact))
            .count() as u32,
        struck: answers()
            .filter(|answer| answer.struck == Some(pact))
            .count() as u32,
        runs: struck_in,
        victories,
    }
}

fn fusion_tally(fusion: Fusion, runs: &[RunRecord]) -> FusionTally {
    let card = Card::from(fusion.card());
    let (played, victories) = victories_among(runs.iter().filter(|run| run.played.contains(&card)));
    FusionTally {
        fusion,
        arrived: runs
            .iter()
            .filter(|run| run.offered.contains(&card))
            .count() as u32,
        played,
        victories,
    }
}

fn faction_card_tally(card: CardId, runs: &[RunRecord]) -> FactionCardTally {
    let times = |cards: &[Card]| cards.iter().filter(|other| other.id == card).count() as u32;
    let (buyers, victories) = victories_among(runs.iter().filter(|run| times(&run.played) > 0));
    FactionCardTally {
        card,
        offered: runs.iter().map(|run| times(&run.offered)).sum(),
        played: runs.iter().map(|run| times(&run.played)).sum(),
        runs: buyers,
        victories,
    }
}

const TRAIT_COUNTS: usize = 3;

fn faction_wave_tallies(runs: &[RunRecord]) -> Vec<FactionWaveTally> {
    let won: Vec<FactionWave> = runs
        .iter()
        .flat_map(|run| &run.rounds)
        .filter_map(|round| round.faction.filter(|wave| wave.won))
        .collect();
    Faction::ALL
        .into_iter()
        .filter(|faction| !faction_set(*faction).is_empty())
        .flat_map(|faction| (0..TRAIT_COUNTS).map(move |traits| (faction, traits)))
        .map(|(faction, traits)| {
            let same = won
                .iter()
                .filter(|wave| wave.faction == faction && wave.traits == traits);
            FactionWaveTally {
                faction,
                traits,
                won: same.clone().count() as u32,
                cards: same.filter(|wave| wave.card).count() as u32,
            }
        })
        .collect()
}

fn milestone_tallies(runs: &[RunRecord]) -> Vec<MilestoneTally> {
    MILESTONE_LEVELS
        .into_iter()
        .enumerate()
        .map(|(index, level)| {
            let (reached, victories) =
                victories_among(runs.iter().filter(|run| run.milestones[index] > 0));
            MilestoneTally {
                level,
                constructions: runs.iter().map(|run| run.milestones[index]).sum(),
                runs: reached,
                victories,
            }
        })
        .collect()
}

fn plan_tally(plan: PlanKind, runs: &[RunRecord]) -> PlanTally {
    let among = |formed: bool| {
        victories_among(
            runs.iter()
                .filter(move |run| run.plans.contains(&plan) == formed),
        )
    };
    let (with, victories) = among(true);
    let (runs_without, victories_without) = among(false);
    PlanTally {
        plan,
        runs: with,
        victories,
        runs_without,
        victories_without,
    }
}

fn expansion_tallies(runs: &[RunRecord]) -> Vec<ExpansionTally> {
    (0..=expansions(MAX_SIZE))
        .map(|expansions| {
            let (runs, victories) =
                victories_among(runs.iter().filter(|run| run.expansions == expansions));
            ExpansionTally {
                expansions,
                runs,
                victories,
            }
        })
        .collect()
}

fn power_cards() -> impl Iterator<Item = CardId> {
    catalog()
        .iter()
        .filter(|def| def.card_type() == CardType::Power)
        .map(|def| def.id)
}

fn mark_tallies(runs: &[RunRecord]) -> Vec<MarkTally> {
    power_cards()
        .flat_map(|card| Mark::ALL.map(|mark| (card, mark)))
        .map(|(card, mark)| {
            let reached = runs.iter().filter_map(|run| {
                let found = run
                    .marks
                    .iter()
                    .find(|reached| (reached.card, reached.mark) == (card, mark))?;
                Some((run.victory, found.round))
            });
            let mut tally = MarkTally {
                card,
                mark,
                runs: 0,
                victories: 0,
                runs_before_the_fall: 0,
                victories_before_the_fall: 0,
            };
            for (victory, round) in reached {
                let won = u32::from(victory.is_some());
                let early = u32::from(victory.is_none_or(|fall| round <= fall));
                tally.runs += 1;
                tally.victories += won;
                tally.runs_before_the_fall += early;
                tally.victories_before_the_fall += won * early;
            }
            tally
        })
        .collect()
}

fn power_tallies(runs: &[RunRecord]) -> Vec<PowerTally> {
    power_cards()
        .map(|power| PowerTally {
            card: power,
            copies: spread(
                runs.iter()
                    .flat_map(|run| &run.power_copies)
                    .filter(|(card, _)| *card == power)
                    .map(|(_, copies)| *copies)
                    .collect(),
            ),
        })
        .collect()
}

fn median(mut values: Vec<f32>) -> f32 {
    values.sort_unstable_by(f32::total_cmp);
    let middle = values.len() / 2;
    match values.len() {
        0 => 0.0,
        count if count.is_multiple_of(2) => (values[middle - 1] + values[middle]) / 2.0,
        _ => values[middle],
    }
}

fn round_averages(runs: &[RunRecord]) -> Vec<RoundAverage> {
    let mut by_round: BTreeMap<u32, Vec<RoundRecord>> = BTreeMap::new();
    for record in runs.iter().flat_map(|run| &run.rounds) {
        by_round.entry(record.round).or_default().push(*record);
    }
    by_round
        .into_iter()
        .map(|(round, records)| {
            let mean = |value: fn(&RoundRecord) -> f32| {
                records.iter().map(value).sum::<f32>() / records.len() as f32
            };
            RoundAverage {
                round,
                runs: records.len() as u32,
                castle_health: mean(|record| record.castle.current),
                castle_fraction: mean(|record| record.castle.fraction()),
                gold_saved: mean(|record| record.gold_saved as f32),
                median_blow: median(records.iter().map(|record| record.blow).collect()),
                largest_blow: records.iter().map(|record| record.blow).fold(0.0, f32::max),
            }
        })
        .collect()
}

fn card_rates(runs: &[RunRecord]) -> Vec<CardRate> {
    let mut rates: BTreeMap<CardId, CardRate> = BTreeMap::new();
    for run in runs {
        for card in &run.offered {
            rate_of(&mut rates, card.id).offered += 1;
        }
        for card in &run.played {
            rate_of(&mut rates, card.id).played += 1;
        }
    }
    rates.into_values().collect()
}

fn rate_of(rates: &mut BTreeMap<CardId, CardRate>, card: CardId) -> &mut CardRate {
    rates.entry(card).or_insert(CardRate {
        card,
        offered: 0,
        played: 0,
    })
}

const BAR_WIDTH: u32 = 40;

fn bar(count: u32, largest: u32) -> String {
    let filled = (count * BAR_WIDTH).div_ceil(largest.max(1));
    "#".repeat(filled as usize)
}

pub fn render(title: &str, reports: &[PolicyReport]) -> String {
    let mut text = format!("{title}\n");
    for report in reports {
        render_policy(&mut text, report);
    }
    text
}

fn runs_that_struck(pact: Option<Pact>, report: &PolicyReport) -> Option<u32> {
    let pact = pact?;
    let tally = report.pacts.iter().find(|tally| tally.pact == pact)?;
    Some(tally.runs)
}

pub fn render_comparison(
    forced: Forced,
    with: &[PolicyReport],
    without: &[PolicyReport],
) -> String {
    let forced_name = forced.describe().unwrap_or_default();
    let mut text = format!("\nForçado: {forced_name}, comparado com as mesmas seeds sem forçar\n");
    for (with, without) in with.iter().zip(without) {
        let _ = writeln!(
            text,
            "  {:<10} com {}/{} ({:.1}%), sem {}/{} ({:.1}%), diferença {:+.1} pontos; rodada final média {:.1} contra {:.1}",
            with.policy.name(),
            with.victories,
            with.runs,
            with.win_rate() * 100.0,
            without.victories,
            without.runs,
            without.win_rate() * 100.0,
            (with.win_rate() - without.win_rate()) * 100.0,
            with.final_round.mean,
            without.final_round.mean,
        );
        if let Some(runs) = runs_that_struck(forced.pact, with) {
            let _ = writeln!(
                text,
                "             o Pacto aconteceu em {runs} de {} runs",
                with.runs
            );
            if let Some(trial) = forced.trial.filter(|_| runs == 0) {
                let _ = writeln!(
                    text,
                    "             AVISO: o Pacto não combina com a Provação {}",
                    trial.name()
                );
            }
        }
    }
    text
}

fn render_spread(text: &mut String, label: &str, spread: Spread) {
    let _ = writeln!(
        text,
        "{label}: média {:.1}, mediana {:.1}, maior {}",
        spread.mean, spread.median, spread.largest
    );
}

fn render_histogram(text: &mut String, label: &str, falls: &BTreeMap<u32, u32>) {
    let _ = writeln!(text, "\n{label} (rodada, runs):");
    let largest = falls.values().copied().max().unwrap_or(0);
    for (round, count) in falls {
        let _ = writeln!(text, "  {round:>2} {count:>5} {}", bar(*count, largest));
    }
}

fn render_bosses(text: &mut String, report: &PolicyReport) {
    let _ = writeln!(
        text,
        "\nChefes (chegadas, Batalhas com revanches, vezes derrotado, runs derrubadas sem Vitória, no Reinado, total por chegada):"
    );
    for tally in &report.bosses {
        let _ = writeln!(
            text,
            "  {:<24} {:>5} {:>5} {:>5} {:>5} {:>5} {:>5.1}%",
            tally.boss.name(),
            tally.arrivals,
            tally.battles,
            tally.falls,
            tally.runs_ended_before_victory,
            tally.runs_ended_in_reign,
            ratio(tally.runs_ended(), tally.arrivals) * 100.0
        );
    }
}

fn name_without_article(boss: Boss) -> &'static str {
    let name = boss.name();
    name.split_once(' ').map_or(name, |(_, bare)| bare)
}

fn render_arrival_bands(text: &mut String, report: &PolicyReport) {
    let bosses = Boss::ALL.map(name_without_article).join(", ");
    let _ = writeln!(
        text,
        "\nQuedas por chegada em cada faixa de rodadas ({bosses}):"
    );
    for band in &report.arrival_bands {
        let _ = write!(
            text,
            "  {:>3} a {:<3}",
            band.first_round,
            band.first_round + ARRIVAL_BAND_ROUNDS - 1
        );
        for tally in band.bosses {
            let share = format!("{}/{}", tally.runs_ended, tally.arrivals);
            let _ = write!(text, " {share:>8} {:>5.1}%", tally.rate() * 100.0);
        }
        let _ = writeln!(text);
    }
    let _ = write!(text, "  mesma faixa");
    for rate in fair_rates(&report.arrival_bands) {
        let _ = write!(text, " {:>14.2}%", rate * 100.0);
    }
    let _ = writeln!(text);
}

fn render_purchases(text: &mut String, report: &PolicyReport) {
    let _ = writeln!(text, "\nCompras (total, runs que compraram, % das runs):");
    for tally in &report.purchases {
        let _ = writeln!(
            text,
            "  {:<24} {:>6} {:>5} {:>5.1}%",
            tally.purchase.name(),
            tally.total,
            tally.runs,
            ratio(tally.runs, report.runs) * 100.0
        );
    }
}

fn render_embargoes(text: &mut String, report: &PolicyReport) {
    let _ = writeln!(
        text,
        "\nEmbargos (Batalhas de elite, vencidas, % vencida, Batalhas de Chefe do Reinado, vezes derrotado, % derrotado):"
    );
    for tally in &report.embargoes {
        let _ = writeln!(
            text,
            "  {:<24} {:>5} {:>5} {:>5.1}% {:>5} {:>5} {:>5.1}%",
            tally.embargo.name(),
            tally.elites.battles,
            tally.elites.won,
            ratio(tally.elites.won, tally.elites.battles) * 100.0,
            tally.bosses.battles,
            tally.bosses.won,
            ratio(tally.bosses.won, tally.bosses.battles) * 100.0
        );
    }
}

fn render_arks(text: &mut String, report: &PolicyReport) {
    let ArkTally { opened, levels } = report.arks;
    let _ = writeln!(
        text,
        "\nArcas abertas: {opened} ({:.2} por run), níveis dados: {levels} ({:.2} por run)",
        ratio(opened, report.runs),
        ratio(levels, report.runs)
    );
}

fn render_milestones(text: &mut String, report: &PolicyReport) {
    let _ = writeln!(
        text,
        "\nConstruções que chegaram ao nível (total, média por run, runs, % das runs, vitórias dessas runs):"
    );
    for tally in &report.milestones {
        let _ = writeln!(
            text,
            "  nível {:<18} {:>6} {:>6.2} {:>5} {:>5.1}% {:>5.1}%",
            tally.level,
            tally.constructions,
            ratio(tally.constructions, report.runs),
            tally.runs,
            ratio(tally.runs, report.runs) * 100.0,
            ratio(tally.victories, tally.runs) * 100.0
        );
    }
}

fn render_plans(text: &mut String, report: &PolicyReport) {
    let _ = writeln!(
        text,
        "\nPlantas formadas até o primeiro Chefe cair (runs, % das runs, vitórias dessas runs, vitórias das outras):"
    );
    for tally in &report.plans {
        let _ = writeln!(
            text,
            "  {:<24} {:>5} {:>5.1}% {:>5.1}% {:>5.1}%",
            tally.plan.name(),
            tally.runs,
            ratio(tally.runs, report.runs) * 100.0,
            ratio(tally.victories, tally.runs) * 100.0,
            ratio(tally.victories_without, tally.runs_without) * 100.0
        );
    }
}

fn render_expansions(text: &mut String, report: &PolicyReport) {
    let _ = writeln!(
        text,
        "\nExpansões até o primeiro Chefe cair (quantidade, runs, vitórias dessas runs):"
    );
    for tally in &report.expansions {
        let _ = writeln!(
            text,
            "  {:>2} {:>5} {:>5.1}%",
            tally.expansions,
            tally.runs,
            ratio(tally.victories, tally.runs) * 100.0
        );
    }
}

fn render_doctrines(text: &mut String, report: &PolicyReport) {
    let _ = writeln!(
        text,
        "\nDoutrinas (escolhida/oferecida, taxa de escolha, runs que escolheram, vitórias dessas runs):"
    );
    for tally in &report.doctrines {
        let _ = writeln!(
            text,
            "  {:<24} {:>12} {:>5.1}% {:>5} {:>5.1}%",
            tally.doctrine.name(),
            format!("{}/{}", tally.picked, tally.offered),
            ratio(tally.picked, tally.offered) * 100.0,
            tally.runs,
            ratio(tally.victories, tally.runs) * 100.0
        );
    }
}

fn render_seals(text: &mut String, report: &PolicyReport) {
    let _ = writeln!(
        text,
        "\nSelos (jogada/oferecida, taxa de escolha, runs que jogaram, vitórias dessas runs):"
    );
    for tally in &report.seals {
        let _ = writeln!(
            text,
            "  {:<24} {:>12} {:>5.1}% {:>5} {:>5.1}%",
            tally.seal.name(),
            format!("{}/{}", tally.played, tally.offered),
            ratio(tally.played, tally.offered) * 100.0,
            tally.runs,
            ratio(tally.victories, tally.runs) * 100.0
        );
    }
}

fn render_pacts(text: &mut String, report: &PolicyReport) {
    let _ = writeln!(
        text,
        "\nPactos (aceito/oferecido, taxa de escolha, runs que aceitaram, vitórias dessas runs):"
    );
    for tally in &report.pacts {
        let _ = writeln!(
            text,
            "  {:<32} {:>12} {:>5.1}% {:>5} {:>5.1}%",
            tally.pact.full_name(),
            format!("{}/{}", tally.struck, tally.offered),
            ratio(tally.struck, tally.offered) * 100.0,
            tally.runs,
            ratio(tally.victories, tally.runs) * 100.0
        );
    }
}

fn render_fusions(text: &mut String, report: &PolicyReport) {
    let _ = writeln!(
        text,
        "\nFusões (runs em que chegou à Mão, runs em que foi jogada, % das runs, vitórias das que jogaram):"
    );
    for tally in &report.fusions {
        let _ = writeln!(
            text,
            "  {:<24} {:>5} {:>5} {:>5.1}% {:>5.1}%",
            tally.fusion.name(),
            tally.arrived,
            tally.played,
            ratio(tally.played, report.runs) * 100.0,
            ratio(tally.victories, tally.played) * 100.0
        );
    }
}

fn render_faction_cards(text: &mut String, report: &PolicyReport) {
    let _ = writeln!(
        text,
        "\nCartas de Facção (comprada/oferecida, taxa de compra, runs que compraram, vitórias dessas runs):"
    );
    for tally in &report.faction_cards {
        let _ = writeln!(
            text,
            "  {:<24} {:>12} {:>5.1}% {:>5} {:>5.1}%",
            tally.card.def().name,
            format!("{}/{}", tally.played, tally.offered),
            ratio(tally.played, tally.offered) * 100.0,
            tally.runs,
            ratio(tally.victories, tally.runs) * 100.0
        );
    }
    let _ = writeln!(
        text,
        "\nOndas de Facção vencidas, por número de Traços (trouxeram carta/vencidas, taxa):"
    );
    for tally in &report.faction_waves {
        let _ = writeln!(
            text,
            "  {:<16} {:<9} {:>12} {:>5.1}%",
            faction_label(tally.faction),
            format!(
                "{} Traço{}",
                tally.traits,
                if tally.traits == 1 { "" } else { "s" }
            ),
            format!("{}/{}", tally.cards, tally.won),
            ratio(tally.cards, tally.won) * 100.0
        );
    }
}

fn render_powers(text: &mut String, report: &PolicyReport) {
    let _ = writeln!(
        text,
        "\nCópias por Poder no fim da run (runs que terminaram com ele, % das runs, média dessas runs, maior):"
    );
    for tally in &report.powers {
        let _ = writeln!(
            text,
            "  {:<24} {:>5} {:>5.1}% {:>6.2} {:>4}",
            tally.card.def().name,
            tally.copies.count,
            ratio(tally.copies.count, report.runs) * 100.0,
            tally.copies.mean,
            tally.copies.largest
        );
    }
}

fn render_marks(text: &mut String, report: &PolicyReport) {
    let _ = writeln!(
        text,
        "\nMarcos dos Poderes (cópias, runs que chegaram, vitórias dessas runs, runs que chegaram até o primeiro Chefe cair, vitórias dessas; menos de {FEW_RUNS} runs não sustentam conclusão):"
    );
    for tally in &report.marks {
        let warning = if tally.runs_before_the_fall < FEW_RUNS {
            "  poucas runs"
        } else {
            ""
        };
        let _ = writeln!(
            text,
            "  {:<24} {:>2} {:>5} {:>5.1}% {:>5} {:>5.1}%{warning}",
            tally.card.def().name,
            tally.mark.copies(),
            tally.runs,
            ratio(tally.victories, tally.runs) * 100.0,
            tally.runs_before_the_fall,
            ratio(tally.victories_before_the_fall, tally.runs_before_the_fall) * 100.0,
        );
    }
}

fn render_policy(text: &mut String, report: &PolicyReport) {
    let _ = writeln!(text, "\n== {} ==", report.policy.name());
    let _ = writeln!(
        text,
        "Vitórias: {}/{} ({:.1}%)",
        report.victories,
        report.runs,
        report.win_rate() * 100.0
    );
    let _ = writeln!(
        text,
        "Travadas: {} (seeds {:?})",
        report.stalled.len(),
        report.stalled
    );
    let _ = writeln!(
        text,
        "Teto de segurança: {} (seeds {:?})",
        report.capped.len(),
        report.capped
    );
    render_spread(text, "Rodada final, todas as runs", report.final_round);
    render_spread(
        text,
        "Rodada final, só as que venceram",
        report.reign_final_round,
    );
    let _ = writeln!(
        text,
        "Passaram da rodada {DISTANT_ROUND}: {} ({:.1}% das que venceram)",
        report.past_distant_round,
        ratio(report.past_distant_round, report.victories) * 100.0
    );
    render_spread(text, "Ouro parado por rodada no Reinado", report.reign_gold);
    let _ = writeln!(
        text,
        "Batalhas que chegaram à Exaustão: {}/{} ({:.2}%), em {} runs",
        report.exhaustion.exhausted,
        report.exhaustion.battles,
        ratio(report.exhaustion.exhausted, report.exhaustion.battles) * 100.0,
        report.exhaustion.runs
    );
    render_histogram(
        text,
        "Rodada de derrota sem Vitória",
        &report.defeats_by_round,
    );
    render_histogram(
        text,
        "Rodada de queda no Reinado",
        &report.reign_ends_by_round,
    );
    render_bosses(text, report);
    render_arrival_bands(text, report);
    render_purchases(text, report);
    render_embargoes(text, report);
    render_arks(text, report);
    render_milestones(text, report);
    render_doctrines(text, report);
    render_pacts(text, report);
    render_fusions(text, report);
    render_faction_cards(text, report);
    render_seals(text, report);
    render_plans(text, report);
    render_expansions(text, report);
    render_powers(text, report);
    render_marks(text, report);
    let _ = writeln!(
        text,
        "\nVida do castelo e ouro guardado ao Batalhar e golpe mais forte no Grito (rodada, runs, vida, vida %, ouro, golpe mediano, maior):"
    );
    for average in &report.rounds {
        let _ = writeln!(
            text,
            "  {:>2} {:>5} {:>8.1} {:>5.1}% {:>8.1} {:>10.0} {:>12.0}",
            average.round,
            average.runs,
            average.castle_health,
            average.castle_fraction * 100.0,
            average.gold_saved,
            average.median_blow,
            average.largest_blow
        );
    }
    let _ = writeln!(
        text,
        "\nTaxa de escolha por carta (jogada/oferecida), média {:.1}%:",
        report.mean_card_rate() * 100.0
    );
    for rate in &report.cards {
        let _ = writeln!(
            text,
            "  {:<24} {:>12} {:>5.1}%",
            rate.card.def().name,
            format!("{}/{}", rate.played, rate.offered),
            rate.rate() * 100.0
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::meta::trials::Trial;
    use std::slice::from_ref;

    fn round(round: u32, castle: f32, gold_saved: u32) -> RoundRecord {
        RoundRecord {
            round,
            castle: Health {
                current: castle,
                max: 200.0,
            },
            gold_saved,
            blow: 0.0,
            boss: None,
            faction: None,
            embargo: None,
            exhausted: false,
        }
    }

    fn run(ending: RunEnding, rounds: Vec<RoundRecord>) -> RunRecord {
        RunRecord {
            policy: Policy::Greedy,
            seed: 1,
            crest: 0,
            ending,
            victory: None,
            final_round: rounds.last().map_or(1, |last| last.round),
            rounds,
            offered: Vec::new(),
            played: Vec::new(),
            purchases: Vec::new(),
            arks: Vec::new(),
            doctrines: Vec::new(),
            audiences: Vec::new(),
            milestones: Default::default(),
            plans: BTreeSet::new(),
            expansions: 0,
            power_copies: Vec::new(),
            marks: Vec::new(),
        }
    }

    #[test]
    fn the_copies_of_a_power_are_averaged_over_the_runs_that_ended_with_it() {
        let mut runs = vec![run(RunEnding::Fallen, vec![round(1, 0.0, 0)]); 4];
        runs[0].power_copies = vec![(CardId::DivineHeal, 7), (CardId::WarCry, 1)];
        runs[1].power_copies = vec![(CardId::DivineHeal, 2)];
        let report = aggregate(Policy::Greedy, &runs);
        let copies = |card| {
            let tally = report.powers.iter().find(|tally| tally.card == card);
            let copies = tally.unwrap().copies;
            (copies.count, copies.mean, copies.largest)
        };
        assert_eq!(copies(CardId::DivineHeal), (2, 4.5, 7));
        assert_eq!(copies(CardId::WarCry), (1, 1.0, 1));
        assert_eq!(copies(CardId::Explosion), (0, 0.0, 0));
        let text = render("teste", &[report]);
        let line = text
            .lines()
            .skip_while(|line| !line.starts_with("Cópias por Poder"))
            .find(|line| line.contains("Cura divina"))
            .unwrap();
        let columns: Vec<&str> = line.split_whitespace().skip(2).collect();
        assert_eq!(columns, ["2", "50.0%", "4.50", "7"]);
    }

    #[test]
    fn a_mark_counts_the_wins_apart_when_it_came_before_the_first_boss_fell() {
        let mut runs = vec![run(RunEnding::Fallen, vec![round(1, 0.0, 0)]); 4];
        let reached = |mark, round| MarkReached {
            card: CardId::Explosion,
            mark,
            round,
        };
        runs[0].victory = Some(15);
        runs[0].marks = vec![reached(Mark::Fifth, 15), reached(Mark::Tenth, 16)];
        runs[1].marks = vec![reached(Mark::Fifth, 3)];
        let report = aggregate(Policy::Greedy, &runs);
        let tally = |card, mark| {
            let found = report
                .marks
                .iter()
                .find(|tally| (tally.card, tally.mark) == (card, mark))
                .unwrap();
            [
                found.runs,
                found.victories,
                found.runs_before_the_fall,
                found.victories_before_the_fall,
            ]
        };
        assert_eq!(tally(CardId::Explosion, Mark::Fifth), [2, 1, 2, 1]);
        assert_eq!(tally(CardId::Explosion, Mark::Tenth), [1, 1, 0, 0]);
        assert_eq!(tally(CardId::Gale, Mark::Fifth), [0; 4]);
        let text = render("teste", &[report]);
        let line = text
            .lines()
            .skip_while(|line| !line.starts_with("Marcos dos Poderes"))
            .find(|line| line.contains("Explosão"))
            .unwrap();
        let columns: Vec<&str> = line.split_whitespace().collect();
        assert_eq!(
            columns,
            [
                "Explosão",
                "5",
                "2",
                "50.0%",
                "2",
                "50.0%",
                "poucas",
                "runs"
            ]
        );
    }

    #[test]
    fn the_blow_of_a_round_is_the_median_of_the_runs_and_the_largest() {
        let blows = [10.0, 30.0, 900.0];
        let runs: Vec<RunRecord> = blows
            .map(|blow| {
                let fought = RoundRecord {
                    blow,
                    ..round(1, 100.0, 0)
                };
                run(RunEnding::Fallen, vec![fought])
            })
            .to_vec();
        let average = aggregate(Policy::Greedy, &runs).rounds[0];
        assert_eq!((average.median_blow, average.largest_blow), (30.0, 900.0));
    }

    fn plain(cards: &[CardId]) -> Vec<Card> {
        cards.iter().map(|card| Card::from(*card)).collect()
    }

    #[test]
    fn every_seal_has_a_line_with_its_picks_and_wins() {
        let golden = Card::sealed(CardId::Tower, Seal::Golden);
        let mut runs = sample();
        runs[0].offered.extend([golden, golden]);
        runs[0].played.push(golden);
        runs[1].offered.push(golden);
        runs[1].played.push(golden);
        let report = aggregate(Policy::Greedy, &runs);
        assert_eq!(report.seals.len(), Seal::ALL.len());
        let tally = report.seals.iter().find(|tally| tally.seal == Seal::Golden);
        assert_eq!(
            tally,
            Some(&SealTally {
                seal: Seal::Golden,
                offered: 3,
                played: 2,
                runs: 2,
                victories: 1,
            })
        );
        let text = render("teste", &[report]);
        for seal in Seal::ALL {
            assert!(text.contains(seal.name()));
        }
    }

    #[test]
    fn the_comparison_shows_both_rates_and_the_difference_in_points() {
        let forced = aggregate(Policy::Greedy, &sample()[1..]);
        let common = aggregate(Policy::Greedy, &sample());
        let lawless = Forced {
            trial: Some(Trial::ALL[1]),
            ..Forced::default()
        };
        let text = render_comparison(lawless, from_ref(&forced), from_ref(&common));
        assert!(text.contains("Forçado: Provação Sem lei"));
        let difference = (forced.win_rate() - common.win_rate()) * 100.0;
        assert!(difference < 0.0);
        assert!(
            text.contains(&format!("diferença {difference:+.1} pontos")),
            "{text}"
        );
    }

    fn sample() -> Vec<RunRecord> {
        let mut winner = run(
            RunEnding::Fallen,
            vec![round(1, 200.0, 10), round(2, 100.0, 30)],
        );
        winner.victory = Some(1);
        winner.offered = plain(&[CardId::Barracks, CardId::Tower, CardId::Barracks]);
        winner.played = plain(&[CardId::Barracks]);
        let mut loser = run(RunEnding::Fallen, vec![round(1, 100.0, 20)]);
        loser.offered = plain(&[CardId::Barracks, CardId::Forge]);
        loser.played = plain(&[CardId::Barracks, CardId::Forge]);
        let late = run(RunEnding::Fallen, vec![round(1, 0.0, 0), round(2, 50.0, 0)]);
        let mut stuck = run(RunEnding::Stalled, Vec::new());
        stuck.seed = 9;
        vec![winner, loser, late, stuck]
    }

    #[test]
    fn bosses_are_compared_by_arrivals_in_the_same_band() {
        let mut runs: Vec<RunRecord> = Boss::ALL
            .into_iter()
            .map(|boss| {
                run(
                    RunEnding::Fallen,
                    vec![facing(round(15, 9.0, 0), boss, false, false)],
                )
            })
            .collect();
        runs.push(run(
            RunEnding::Fallen,
            vec![
                facing(round(15, 9.0, 0), Boss::Conqueror, false, false),
                round(16, 100.0, 0),
                facing(round(20, 9.0, 0), Boss::Prophet, false, false),
                facing(round(21, 9.0, 0), Boss::Prophet, true, false),
            ],
        ));
        let bands = aggregate(Policy::Greedy, &runs).arrival_bands;
        let counts = |band: usize| {
            bands[band]
                .bosses
                .map(|tally| (tally.runs_ended, tally.arrivals))
        };
        assert_eq!((bands[0].first_round, bands[1].first_round), (15, 20));
        assert_eq!(counts(0), [(1, 2), (1, 1), (1, 1), (1, 1)]);
        assert_eq!(counts(1), [(0, 0), (0, 0), (0, 0), (1, 1)]);
        assert_eq!(fair_rates(&bands), [0.5, 1.0, 1.0, 1.0]);
    }

    #[test]
    fn each_doctrine_counts_its_offers_picks_and_the_wins_of_its_runs() {
        let archers = [Doctrine::Ember, Doctrine::Furnace];
        let pick = |doctrine| DoctrinePick {
            doctrine,
            offered: archers,
        };
        let mut runs = sample();
        runs[0].doctrines = vec![pick(Doctrine::Ember), pick(Doctrine::Ember)];
        runs[0].milestones = [2, 1];
        runs[1].doctrines = vec![pick(Doctrine::Ember), pick(Doctrine::Furnace)];
        runs[1].milestones = [2, 0];
        let report = aggregate(Policy::Greedy, &runs);
        assert_eq!(
            report.doctrines,
            vec![
                DoctrineTally {
                    doctrine: Doctrine::Ember,
                    offered: 4,
                    picked: 3,
                    runs: 2,
                    victories: 1,
                },
                DoctrineTally {
                    doctrine: Doctrine::Furnace,
                    offered: 4,
                    picked: 1,
                    runs: 1,
                    victories: 0,
                },
            ]
        );
        assert_eq!(
            report.milestones,
            vec![
                MilestoneTally {
                    level: 5,
                    constructions: 4,
                    runs: 2,
                    victories: 1,
                },
                MilestoneTally {
                    level: 8,
                    constructions: 1,
                    runs: 1,
                    victories: 1,
                },
            ]
        );
        let text = render("Bot", &[report]);
        assert!(text.contains("Brasa"));
        assert!(text.contains("3/4  75.0%     2  50.0%"), "{text}");
        assert!(text.contains("nível 8"));
    }

    #[test]
    fn each_fusion_counts_a_run_once_when_it_arrives_and_when_it_is_played() {
        let legion = Card::from(CardId::MartyrLegion);
        let mut runs = sample();
        runs[0].offered = vec![legion, legion];
        runs[0].played = vec![legion];
        runs[1].offered = vec![legion];
        runs[1].played = vec![legion];
        runs[2].offered = vec![legion];
        let report = aggregate(Policy::Greedy, &runs);
        let fusions: Vec<Fusion> = report.fusions.iter().map(|tally| tally.fusion).collect();
        assert_eq!(fusions, Fusion::ALL);
        assert_eq!(
            report.fusions[0],
            FusionTally {
                fusion: Fusion::MartyrLegion,
                arrived: 3,
                played: 2,
                victories: 1,
            }
        );
        assert!(report.fusions[1..].iter().all(|tally| (
            tally.arrived,
            tally.played,
            tally.victories
        ) == (0, 0, 0)));
        let text = render("Bot", &[report]);
        assert!(text.contains("Legião dos Mártires"), "{text}");
        assert!(text.contains("3     2  50.0%  50.0%"), "{text}");
    }

    #[test]
    fn faction_cards_count_deliveries_purchases_and_the_waves_that_paid_them() {
        let militia = CardId::Militia;
        let bought = Card::sealed(militia, Seal::Golden);
        let mut runs = sample();
        runs[0].offered = vec![bought, militia.into()];
        runs[0].played = vec![bought];
        runs[1].offered = vec![bought];
        runs[1].played = vec![bought];
        let wave = |won, card| {
            Some(FactionWave {
                faction: Faction::Red,
                traits: 1,
                won,
                card,
            })
        };
        runs[0].rounds[0].faction = wave(true, true);
        runs[0].rounds[1].faction = wave(true, false);
        runs[1].rounds[0].faction = wave(false, false);
        let report = aggregate(Policy::Greedy, &runs);
        let sets: Vec<CardId> = Faction::ALL.into_iter().flat_map(faction_set).collect();
        let listed: Vec<CardId> = report
            .faction_cards
            .iter()
            .map(|tally| tally.card)
            .collect();
        assert_eq!(listed, sets);
        assert!(report.faction_cards.contains(&FactionCardTally {
            card: militia,
            offered: 3,
            played: 2,
            runs: 2,
            victories: 1,
        }));
        assert!(report.faction_waves.contains(&FactionWaveTally {
            faction: Faction::Red,
            traits: 1,
            won: 2,
            cards: 1,
        }));
        let text = render("Bot", &[report]);
        assert!(text.contains("2/3  66.7%     2  50.0%"), "{text}");
        assert!(text.contains("1 Traço            1/2  50.0%"), "{text}");
    }

    #[test]
    fn the_purchases_follow_the_list_of_works() {
        let report = aggregate(Policy::Greedy, &sample());
        let works: Vec<Work> = report
            .purchases
            .iter()
            .filter_map(|tally| match tally.purchase {
                Purchase::Work(work) => Some(work),
                Purchase::Level | Purchase::Reroll => None,
            })
            .collect();
        assert_eq!(works, Work::ALL);
    }

    #[test]
    fn victories_and_the_defeat_round_histogram_are_counted() {
        let report = aggregate(Policy::Greedy, &sample());
        assert_eq!(report.runs, 4);
        assert_eq!(report.victories, 1);
        assert_eq!(report.stalled, vec![9]);
        assert_eq!(report.win_rate(), 0.25);
        assert_eq!(report.defeats_by_round, BTreeMap::from([(1, 1), (2, 1)]));
        assert_eq!(report.reign_ends_by_round, BTreeMap::from([(2, 1)]));
    }

    #[test]
    fn each_round_averages_only_the_runs_that_reached_it() {
        let report = aggregate(Policy::Greedy, &sample());
        assert_eq!(
            report.rounds,
            vec![
                RoundAverage {
                    round: 1,
                    runs: 3,
                    castle_health: 100.0,
                    castle_fraction: 0.5,
                    gold_saved: 10.0,
                    median_blow: 0.0,
                    largest_blow: 0.0,
                },
                RoundAverage {
                    round: 2,
                    runs: 2,
                    castle_health: 75.0,
                    castle_fraction: 0.375,
                    gold_saved: 15.0,
                    median_blow: 0.0,
                    largest_blow: 0.0,
                },
            ]
        );
    }

    #[test]
    fn the_pick_rate_of_a_card_is_plays_over_offers() {
        let report = aggregate(Policy::Greedy, &sample());
        assert_eq!(
            report.cards,
            vec![
                CardRate {
                    card: CardId::Barracks,
                    offered: 3,
                    played: 2,
                },
                CardRate {
                    card: CardId::Tower,
                    offered: 1,
                    played: 0,
                },
                CardRate {
                    card: CardId::Forge,
                    offered: 1,
                    played: 1,
                },
            ]
        );
        assert_eq!(report.cards[1].rate(), 0.0);
        assert_eq!(report.cards[2].rate(), 1.0);
        assert!((report.mean_card_rate() - (2.0 / 3.0 + 0.0 + 1.0) / 3.0).abs() < 1e-6);
    }

    fn reign(victory: u32, ending: RunEnding, rounds: Vec<RoundRecord>) -> RunRecord {
        RunRecord {
            victory: Some(victory),
            ..run(ending, rounds)
        }
    }

    fn facing(record: RoundRecord, boss: Boss, rematch: bool, fell: bool) -> RoundRecord {
        RoundRecord {
            boss: Some(BossBattle {
                boss,
                rematch,
                fell,
            }),
            ..record
        }
    }

    #[test]
    fn the_final_round_is_apart_from_the_victory_and_shows_mean_median_and_largest() {
        let ending_at = |number| vec![round(number, 100.0, 0)];
        let mut capped = reign(15, RunEnding::Capped, ending_at(60));
        capped.seed = 8;
        let runs = [
            run(RunEnding::Fallen, ending_at(5)),
            reign(15, RunEnding::Fallen, ending_at(20)),
            reign(16, RunEnding::Fallen, ending_at(25)),
            capped,
        ];
        let report = aggregate(Policy::Greedy, &runs);
        assert_eq!(report.victories, 3);
        assert_eq!(report.capped, [8]);
        assert_eq!(
            report.final_round,
            Spread {
                count: 4,
                mean: 27.5,
                median: 22.5,
                largest: 60,
            }
        );
        assert_eq!(
            report.reign_final_round,
            Spread {
                count: 3,
                mean: 35.0,
                median: 25.0,
                largest: 60,
            }
        );
        assert_eq!(report.past_distant_round, 1);
    }

    #[test]
    fn the_idle_gold_of_the_reign_starts_after_the_victory() {
        let rounds = vec![
            round(15, 100.0, 900),
            round(16, 100.0, 10),
            round(17, 100.0, 30),
        ];
        let runs = [
            reign(15, RunEnding::Fallen, rounds.clone()),
            run(RunEnding::Fallen, rounds),
        ];
        let gold = aggregate(Policy::Greedy, &runs).reign_gold;
        assert_eq!((gold.count, gold.mean, gold.largest), (2, 20.0, 30));
    }

    #[test]
    fn every_boss_counts_arrivals_battles_falls_and_the_runs_it_ended() {
        let conqueror = Boss::Conqueror;
        let guardian = Boss::Guardian;
        let runs = [
            reign(
                16,
                RunEnding::Fallen,
                vec![
                    facing(round(15, 9.0, 0), conqueror, false, false),
                    facing(round(16, 9.0, 0), conqueror, true, true),
                    facing(round(20, 9.0, 0), guardian, false, false),
                ],
            ),
            run(
                RunEnding::Fallen,
                vec![facing(round(15, 9.0, 0), conqueror, false, false)],
            ),
            reign(
                15,
                RunEnding::Fallen,
                vec![
                    facing(round(15, 9.0, 0), guardian, false, true),
                    round(16, 9.0, 0),
                ],
            ),
        ];
        let report = aggregate(Policy::Greedy, &runs);
        assert_eq!(report.bosses.len(), Boss::ALL.len());
        let tally = |boss| {
            *report
                .bosses
                .iter()
                .find(|tally| tally.boss == boss)
                .unwrap()
        };
        assert_eq!(
            tally(conqueror),
            BossTally {
                boss: conqueror,
                arrivals: 2,
                battles: 3,
                falls: 1,
                runs_ended_before_victory: 1,
                runs_ended_in_reign: 0,
            }
        );
        assert_eq!(
            tally(guardian),
            BossTally {
                boss: guardian,
                arrivals: 2,
                battles: 2,
                falls: 1,
                runs_ended_before_victory: 0,
                runs_ended_in_reign: 1,
            }
        );
    }

    #[test]
    fn exhausted_battles_and_purchases_are_counted() {
        let tired = RoundRecord {
            exhausted: true,
            ..round(2, 100.0, 0)
        };
        let mut long = run(RunEnding::Fallen, vec![round(1, 100.0, 0), tired, tired]);
        long.purchases = vec![Purchase::Level, Purchase::Level, Purchase::Work(Work::Keep)];
        let short = run(RunEnding::Fallen, vec![round(1, 100.0, 0)]);
        let report = aggregate(Policy::Greedy, &[long, short]);
        assert_eq!(
            report.exhaustion,
            ExhaustionTally {
                battles: 4,
                exhausted: 2,
                runs: 1,
            }
        );
        let bought = |purchase| {
            report
                .purchases
                .iter()
                .find(|tally| tally.purchase == purchase)
                .map(|tally| (tally.total, tally.runs))
        };
        assert_eq!(bought(Purchase::Level), Some((2, 1)));
        assert_eq!(bought(Purchase::Work(Work::Keep)), Some((1, 1)));
        assert_eq!(bought(Purchase::Work(Work::Walls)), Some((0, 0)));
        assert_eq!(bought(Purchase::Reroll), Some((0, 0)));
    }

    #[test]
    fn an_empty_batch_reports_zeros() {
        let report = aggregate(Policy::Random, &[]);
        assert_eq!(report.runs, 0);
        assert_eq!(report.win_rate(), 0.0);
        assert!(report.rounds.is_empty());
        assert!(report.cards.is_empty());
        assert!(report.faction_waves.iter().all(|tally| tally.won == 0));
        assert!(report.faction_cards.iter().all(|tally| tally.offered == 0));
        assert!(render("Bot", &[report]).contains("Cartas de Facção"));
    }

    #[test]
    fn the_text_shows_every_section_of_each_policy() {
        let text = render("Brasão 0", &[aggregate(Policy::Greedy, &sample())]);
        assert!(text.starts_with("Brasão 0\n"));
        assert!(text.contains("== gulosa =="));
        assert!(text.contains("Vitórias: 1/4 (25.0%)"));
        assert!(text.contains("Travadas: 1 (seeds [9])"));
        assert!(text.contains("Teto de segurança: 0 (seeds [])"));
        assert!(text.contains("Rodada final, todas as runs: média 1.5, mediana 1.5, maior 2"));
        assert!(text.contains("Rodada final, só as que venceram: média 2.0, mediana 2.0, maior 2"));
        assert!(text.contains("Ouro parado por rodada no Reinado: média 30.0"));
        assert!(text.contains("Batalhas que chegaram à Exaustão: 0/5"));
        assert!(text.contains("Rodada de derrota sem Vitória"));
        assert!(text.contains("Rodada de queda no Reinado"));
        assert!(text.contains("(Conquistador, Guardião, Caçadora, Profeta):"));
        assert!(Boss::ALL.iter().all(|boss| text.contains(boss.name())));
        assert!(Work::ALL.iter().all(|work| text.contains(work.name())));
        assert!(text.contains("Vida do castelo e ouro guardado ao Batalhar"));
        assert!(text.contains("Taxa de escolha por carta"));
        assert!(text.contains("Quartel"));
        assert!(text.contains("2/3"));
        assert!(text.contains("66.7%"));
    }

    #[test]
    fn the_same_runs_render_the_same_text() {
        let reports = [aggregate(Policy::Greedy, &sample())];
        assert_eq!(render("x", &reports), render("x", &reports));
    }

    #[test]
    fn each_plan_compares_the_runs_that_formed_it_with_the_others() {
        let played = |plans: &[PlanKind], expansions, won: bool| RunRecord {
            plans: plans.iter().copied().collect(),
            expansions,
            victory: won.then_some(6),
            ..run(RunEnding::Fallen, vec![round(6, 100.0, 0)])
        };
        let runs = [
            played(&[PlanKind::Row, PlanKind::Square], 4, true),
            played(&[PlanKind::Row], 4, false),
            played(&[], 1, false),
        ];
        let report = aggregate(Policy::Greedy, &runs);
        assert_eq!(
            report.plans[0],
            PlanTally {
                plan: PlanKind::Row,
                runs: 2,
                victories: 1,
                runs_without: 1,
                victories_without: 0,
            }
        );
        let by_expansions: Vec<(u32, u32)> = report
            .expansions
            .iter()
            .map(|tally| (tally.runs, tally.victories))
            .collect();
        assert_eq!(by_expansions, vec![(0, 0), (1, 0), (0, 0), (0, 0), (2, 1)]);
        let text = render("título", &[report]);
        assert!(
            text.contains("  Fileira                      2  66.7%  50.0%   0.0%"),
            "{text}"
        );
        assert!(text.contains("   4     2  50.0%"), "{text}");
        assert!(!text.contains("NaN"), "{text}");
    }

    #[test]
    fn each_embargo_counts_its_elites_and_its_bosses_apart() {
        let under = |record: RoundRecord, embargo, won| RoundRecord {
            embargo: Some(EmbargoBattle { embargo, won }),
            ..record
        };
        let boss = facing(round(20, 90.0, 0), Boss::Guardian, false, true);
        let runs = vec![
            run(
                RunEnding::Fallen,
                vec![
                    under(round(5, 90.0, 0), Embargo::Silence, true),
                    under(round(10, 90.0, 0), Embargo::Silence, false),
                    under(boss, Embargo::Silence, true),
                ],
            ),
            run(
                RunEnding::Fallen,
                vec![under(round(5, 90.0, 0), Embargo::Fasting, true)],
            ),
        ];
        let report = aggregate(Policy::Greedy, &runs);
        let tally = |embargo| {
            let found = report.embargoes.iter().find(|own| own.embargo == embargo);
            let found = found.expect("Embargo ligado");
            [found.elites, found.bosses].map(|tally| (tally.battles, tally.won))
        };
        assert_eq!(report.embargoes.len(), Embargo::ALL.len());
        assert_eq!(tally(Embargo::Silence), [(2, 1), (1, 1)]);
        assert_eq!(tally(Embargo::Fasting), [(1, 1), (0, 0)]);
        assert_eq!(tally(Embargo::MuteTowers), [(0, 0), (0, 0)]);
        let text = render("Relatório", &[report]);
        assert!(text.contains("Torres mudas"));
        assert!(!text.contains("NaN"));
    }

    #[test]
    fn the_arks_count_how_many_opened_and_the_levels_they_gave() {
        let mut runs = sample();
        runs[0].arks = vec![1, 5];
        runs[1].arks = vec![3];
        let report = aggregate(Policy::Greedy, &runs);
        assert_eq!(
            report.arks,
            ArkTally {
                opened: 3,
                levels: 9
            }
        );
        let text = render("Relatório", &[report]);
        assert!(text.contains("Arcas abertas: 3 (0.75 por run), níveis dados: 9 (2.25 por run)"));
        assert_eq!(aggregate(Policy::Greedy, &[]).arks, ArkTally::default());
    }

    #[test]
    fn each_pact_counts_its_offers_and_the_runs_that_struck_it() {
        let mut runs = sample();
        let answer = |struck| PactAnswer {
            offered: vec![Pact::Loan, Pact::InterestDeed],
            struck,
        };
        runs[0].audiences = vec![answer(Some(Pact::Loan)), answer(None)];
        runs[1].audiences = vec![answer(Some(Pact::Loan))];
        let report = aggregate(Policy::Random, &runs);
        let tally = report
            .pacts
            .iter()
            .find(|tally| tally.pact == Pact::Loan)
            .expect("Pacto no relatório");
        assert_eq!((tally.offered, tally.struck, tally.runs), (3, 2, 2));
        assert_eq!(tally.victories, 1);
        assert_eq!(report.pacts.len(), Pact::ALL.len());
        let forced = Forced {
            pact: Some(Pact::Loan),
            ..Forced::default()
        };
        let text = render_comparison(forced, from_ref(&report), from_ref(&report));
        assert!(text.contains("o Pacto aconteceu em 2 de 4 runs"), "{text}");
        assert!(!text.contains("AVISO"), "{text}");
        let clash = Forced {
            pact: Some(Pact::WildDecree),
            trial: Some(Trial::Lawless),
            ..Forced::default()
        };
        let text = render_comparison(clash, from_ref(&report), from_ref(&report));
        let warning = "AVISO: o Pacto não combina com a Provação Sem lei";
        assert!(text.contains(warning), "{text}");
    }
}
