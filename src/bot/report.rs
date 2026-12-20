use std::collections::BTreeMap;
use std::fmt::Write;

use crate::bot::policy::Policy;
use crate::cards::CardId;
use crate::units::combat::Health;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RunOutcome {
    Victory,
    Defeat,
    Stalled,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoundRecord {
    pub round: u32,
    pub castle: Health,
    pub gold_saved: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RunRecord {
    pub policy: Policy,
    pub seed: u64,
    pub crest: u32,
    pub outcome: RunOutcome,
    pub final_round: u32,
    pub rounds: Vec<RoundRecord>,
    pub offered: Vec<CardId>,
    pub played: Vec<CardId>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoundAverage {
    pub round: u32,
    pub runs: u32,
    pub castle_health: f32,
    pub castle_fraction: f32,
    pub gold_saved: f32,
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

#[derive(Clone, Debug, PartialEq)]
pub struct PolicyReport {
    pub policy: Policy,
    pub runs: u32,
    pub victories: u32,
    pub stalled: Vec<u64>,
    pub defeats_by_round: BTreeMap<u32, u32>,
    pub rounds: Vec<RoundAverage>,
    pub cards: Vec<CardRate>,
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

pub fn aggregate(policy: Policy, runs: &[RunRecord]) -> PolicyReport {
    let victories = runs
        .iter()
        .filter(|run| run.outcome == RunOutcome::Victory)
        .count() as u32;
    let mut defeats_by_round = BTreeMap::new();
    for run in runs.iter().filter(|run| run.outcome == RunOutcome::Defeat) {
        *defeats_by_round.entry(run.final_round).or_insert(0) += 1;
    }
    PolicyReport {
        policy,
        runs: runs.len() as u32,
        victories,
        stalled: runs
            .iter()
            .filter(|run| run.outcome == RunOutcome::Stalled)
            .map(|run| run.seed)
            .collect(),
        defeats_by_round,
        rounds: round_averages(runs),
        cards: card_rates(runs),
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
            }
        })
        .collect()
}

fn card_rates(runs: &[RunRecord]) -> Vec<CardRate> {
    let mut rates: BTreeMap<CardId, CardRate> = BTreeMap::new();
    for run in runs {
        for card in &run.offered {
            rate_of(&mut rates, *card).offered += 1;
        }
        for card in &run.played {
            rate_of(&mut rates, *card).played += 1;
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
    let _ = writeln!(text, "\nRodada de derrota (rodada, runs):");
    let largest = report.defeats_by_round.values().copied().max().unwrap_or(0);
    for (round, defeats) in &report.defeats_by_round {
        let _ = writeln!(text, "  {round:>2} {defeats:>5} {}", bar(*defeats, largest));
    }
    let _ = writeln!(
        text,
        "\nVida do castelo e ouro guardado ao Batalhar (rodada, runs, vida, vida %, ouro):"
    );
    for average in &report.rounds {
        let _ = writeln!(
            text,
            "  {:>2} {:>5} {:>8.1} {:>5.1}% {:>8.1}",
            average.round,
            average.runs,
            average.castle_health,
            average.castle_fraction * 100.0,
            average.gold_saved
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

    fn round(round: u32, castle: f32, gold_saved: u32) -> RoundRecord {
        RoundRecord {
            round,
            castle: Health {
                current: castle,
                max: 200.0,
            },
            gold_saved,
        }
    }

    fn run(outcome: RunOutcome, rounds: Vec<RoundRecord>) -> RunRecord {
        RunRecord {
            policy: Policy::Greedy,
            seed: 1,
            crest: 0,
            outcome,
            final_round: rounds.last().map_or(1, |last| last.round),
            rounds,
            offered: Vec::new(),
            played: Vec::new(),
        }
    }

    fn sample() -> Vec<RunRecord> {
        let mut winner = run(
            RunOutcome::Victory,
            vec![round(1, 200.0, 10), round(2, 100.0, 30)],
        );
        winner.offered = vec![CardId::Barracks, CardId::Tower, CardId::Barracks];
        winner.played = vec![CardId::Barracks];
        let mut loser = run(RunOutcome::Defeat, vec![round(1, 100.0, 20)]);
        loser.offered = vec![CardId::Barracks, CardId::Forge];
        loser.played = vec![CardId::Barracks, CardId::Forge];
        let late = run(
            RunOutcome::Defeat,
            vec![round(1, 0.0, 0), round(2, 50.0, 0)],
        );
        let mut stuck = run(RunOutcome::Stalled, Vec::new());
        stuck.seed = 9;
        vec![winner, loser, late, stuck]
    }

    #[test]
    fn victories_and_the_defeat_round_histogram_are_counted() {
        let report = aggregate(Policy::Greedy, &sample());
        assert_eq!(report.runs, 4);
        assert_eq!(report.victories, 1);
        assert_eq!(report.stalled, vec![9]);
        assert_eq!(report.win_rate(), 0.25);
        assert_eq!(report.defeats_by_round, BTreeMap::from([(1, 1), (2, 1)]));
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
                },
                RoundAverage {
                    round: 2,
                    runs: 2,
                    castle_health: 75.0,
                    castle_fraction: 0.375,
                    gold_saved: 15.0,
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

    #[test]
    fn an_empty_batch_reports_zeros() {
        let report = aggregate(Policy::Random, &[]);
        assert_eq!(report.runs, 0);
        assert_eq!(report.win_rate(), 0.0);
        assert!(report.rounds.is_empty());
        assert!(report.cards.is_empty());
    }

    #[test]
    fn the_text_shows_every_section_of_each_policy() {
        let text = render("Brasão 0", &[aggregate(Policy::Greedy, &sample())]);
        assert!(text.starts_with("Brasão 0\n"));
        assert!(text.contains("== gulosa =="));
        assert!(text.contains("Vitórias: 1/4 (25.0%)"));
        assert!(text.contains("Travadas: 1 (seeds [9])"));
        assert!(text.contains("Rodada de derrota"));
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
}
