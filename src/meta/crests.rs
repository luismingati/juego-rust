use bevy::prelude::*;

use crate::buildings::{Building, BuildingKind, spawn_starting_castle};
use crate::core::balance::Balance;
use crate::meta::loadout::RunLoadout;
use crate::meta::profile::Profile;
use crate::rounds::RunPhase;
use crate::rounds::reign::VictoryWon;
use crate::rounds::restart::RunSetup;
use crate::rounds::waves::WaveBalance;
use crate::units::combat::Health;

pub const MAX_CREST: u32 = 5;

pub struct CrestsPlugin;

impl Plugin for CrestsPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<ChooseCrest>()
            .add_systems(OnEnter(RunPhase::Council), restore_last_crest)
            .add_systems(Update, choose_crest.run_if(in_state(RunPhase::Council)))
            .add_systems(
                Update,
                record_crest_victory.run_if(on_message::<VictoryWon>),
            )
            .add_systems(RunSetup, weaken_castle.after(spawn_starting_castle));
    }
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChooseCrest(pub u32);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CrestBalance {
    pub enemy_health_bonus: f32,
    pub castle_health_penalty: f32,
    pub wave_budget_bonus: f32,
    pub reroll_price_multiplier: u32,
    pub wave_units_bonus: f32,
}

impl Default for CrestBalance {
    fn default() -> Self {
        Self {
            enemy_health_bonus: 0.2,
            castle_health_penalty: 0.2,
            wave_budget_bonus: 0.2,
            reroll_price_multiplier: 2,
            wave_units_bonus: 0.25,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CrestRules {
    pub enemy_health: f32,
    pub castle_health: f32,
    pub wave_units: f32,
    pub wave_budget: f32,
    pub reroll_price: u32,
}

impl CrestRules {
    pub const NONE: Self = Self {
        enemy_health: 1.0,
        castle_health: 1.0,
        wave_units: 1.0,
        wave_budget: 1.0,
        reroll_price: 1,
    };

    pub fn waves(&self, base: &WaveBalance) -> WaveBalance {
        let mut waves = base.clone();
        waves.budget_multiplier *= self.wave_budget;
        waves.unit_multiplier *= self.wave_units;
        waves
    }
}

pub fn crest_rules(level: u32, balance: &CrestBalance) -> CrestRules {
    let active = |crest: u32| level >= crest;
    CrestRules {
        enemy_health: bonus_if(active(1), balance.enemy_health_bonus),
        castle_health: bonus_if(active(2), -balance.castle_health_penalty),
        wave_units: bonus_if(active(3), balance.wave_units_bonus),
        wave_budget: bonus_if(active(4), balance.wave_budget_bonus),
        reroll_price: if active(5) {
            balance.reroll_price_multiplier
        } else {
            1
        },
    }
}

fn bonus_if(active: bool, bonus: f32) -> f32 {
    if active { 1.0 + bonus } else { 1.0 }
}

pub fn crest_name(level: u32) -> String {
    match level {
        0 => "Sem Brasão".to_string(),
        level => format!("Brasão {}", roman(level)),
    }
}

pub fn crest_short_name(level: u32) -> &'static str {
    match level {
        0 => "nenhum",
        level => roman(level),
    }
}

pub fn roman(level: u32) -> &'static str {
    match level {
        1 => "I",
        2 => "II",
        3 => "III",
        4 => "IV",
        5 => "V",
        _ => "",
    }
}

fn percent(fraction: f32) -> u32 {
    (fraction * 100.0).round() as u32
}

pub fn crest_rule_line(crest: u32, balance: &CrestBalance) -> String {
    match crest {
        1 => format!(
            "Inimigos com +{}% de vida",
            percent(balance.enemy_health_bonus)
        ),
        2 => format!(
            "Castelo com −{}% de vida máxima",
            percent(balance.castle_health_penalty)
        ),
        3 => format!(
            "+{}% de unidades na Onda",
            percent(balance.wave_units_bonus)
        ),
        4 => format!(
            "Ondas com +{}% de orçamento",
            percent(balance.wave_budget_bonus)
        ),
        5 => format!(
            "Trocar a Mão custa {}× mais",
            balance.reroll_price_multiplier
        ),
        _ => String::new(),
    }
}

pub fn crest_rule_lines(level: u32, balance: &CrestBalance) -> Vec<String> {
    (1..=level.min(MAX_CREST))
        .map(|crest| crest_rule_line(crest, balance))
        .collect()
}

pub fn highest_unlocked_crest(profile: &Profile) -> u32 {
    profile
        .best_crest_won
        .map_or(0, |won| (won + 1).min(MAX_CREST))
}

pub fn allowed_crest(wanted: u32, profile: &Profile) -> u32 {
    wanted.min(highest_unlocked_crest(profile))
}

fn restore_last_crest(profile: Res<Profile>, mut loadout: ResMut<RunLoadout>) {
    let crest = allowed_crest(profile.last_crest, &profile);
    if loadout.crest != crest {
        loadout.crest = crest;
    }
}

fn choose_crest(
    mut choices: MessageReader<ChooseCrest>,
    mut profile: ResMut<Profile>,
    mut loadout: ResMut<RunLoadout>,
) {
    for ChooseCrest(wanted) in choices.read() {
        let crest = allowed_crest(*wanted, &profile);
        loadout.crest = crest;
        if profile.last_crest != crest {
            profile.last_crest = crest;
        }
    }
}

fn record_crest_victory(loadout: Res<RunLoadout>, mut profile: ResMut<Profile>) {
    profile.record_crest_victory(loadout.crest);
}

fn weaken_castle(
    balance: Res<Balance>,
    loadout: Res<RunLoadout>,
    mut buildings: Query<(&Building, &mut Health)>,
) {
    let rules = loadout.crest_rules(&balance);
    if rules.castle_health == 1.0 {
        return;
    }
    for (building, mut health) in &mut buildings {
        if building.kind == BuildingKind::Castle {
            *health = Health::full(health.max * rules.castle_health);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::hand::{Hand, RerollHand};
    use crate::core::sim::Sim;
    use crate::economy::Treasury;
    use crate::rounds::restart::RestartRun;
    use crate::rounds::waves::{WaveKind, round_budget};
    use crate::rounds::{RoundState, StartBattle, WaveEnemy, WaveSchedule};

    fn assert_close(actual: f32, expected: f32) {
        assert!((actual - expected).abs() < 1e-3, "{actual} != {expected}");
    }

    #[test]
    fn crest_zero_has_no_rules() {
        assert_eq!(crest_rules(0, &CrestBalance::default()), CrestRules::NONE);
        assert!(crest_rule_lines(0, &CrestBalance::default()).is_empty());
    }

    #[test]
    fn crest_rules_accumulate_level_by_level() {
        let b = CrestBalance::default();
        let rules: Vec<CrestRules> = (0..=MAX_CREST).map(|n| crest_rules(n, &b)).collect();
        assert_eq!(rules[1].enemy_health, 1.2);
        assert_eq!(rules[1].castle_health, 1.0);
        assert_eq!(rules[2].enemy_health, 1.2);
        assert_eq!(rules[2].castle_health, 0.8);
        assert_eq!(rules[2].wave_units, 1.0);
        assert_eq!(rules[3].wave_units, 1.25);
        assert_eq!(rules[3].wave_budget, 1.0);
        assert_eq!(rules[4].wave_budget, 1.2);
        assert_eq!(rules[4].reroll_price, 1);
        assert_eq!(
            rules[5],
            CrestRules {
                enemy_health: 1.2,
                castle_health: 0.8,
                wave_units: 1.25,
                wave_budget: 1.2,
                reroll_price: 2,
            }
        );
    }

    #[test]
    fn rule_lines_list_every_crest_up_to_the_chosen_one() {
        let b = CrestBalance::default();
        assert_eq!(
            crest_rule_lines(2, &b),
            [
                "Inimigos com +20% de vida",
                "Castelo com −20% de vida máxima",
            ]
        );
        assert_eq!(crest_rule_lines(MAX_CREST, &b).len(), 5);
        assert_eq!(crest_rule_lines(9, &b).len(), 5);
        assert_eq!(crest_rule_lines(5, &b)[4], "Trocar a Mão custa 2× mais");
    }

    #[test]
    fn crest_names_use_roman_numerals() {
        assert_eq!(crest_name(0), "Sem Brasão");
        assert_eq!(crest_name(3), "Brasão III");
        assert_eq!(crest_name(5), "Brasão V");
        assert_eq!(crest_short_name(0), "nenhum");
        assert_eq!(crest_short_name(4), "IV");
    }

    #[test]
    fn winning_a_crest_unlocks_the_next_one_up_to_the_last() {
        let mut profile = Profile::default();
        assert_eq!(highest_unlocked_crest(&profile), 0);
        profile.record_crest_victory(0);
        assert_eq!(highest_unlocked_crest(&profile), 1);
        profile.record_crest_victory(3);
        profile.record_crest_victory(1);
        assert_eq!(profile.best_crest_won, Some(3));
        assert_eq!(highest_unlocked_crest(&profile), 4);
        profile.record_crest_victory(5);
        assert_eq!(highest_unlocked_crest(&profile), MAX_CREST);
        assert_eq!(allowed_crest(9, &profile), MAX_CREST);
        assert_eq!(allowed_crest(2, &Profile::default()), 0);
    }

    #[test]
    fn crest_three_raises_the_unit_count_but_not_the_budget() {
        let base = WaveBalance::default();
        let rules = crest_rules(3, &CrestBalance::default());
        let waves = rules.waves(&base);
        assert_close(waves.unit_multiplier, 1.25);
        assert_close(
            round_budget(1, WaveKind::Normal, &waves),
            round_budget(1, WaveKind::Normal, &base),
        );
        assert_eq!(
            crest_rule_line(3, &CrestBalance::default()),
            "+25% de unidades na Onda"
        );
    }

    fn run_at_crest(crest: u32) -> Sim {
        let mut sim = Sim::at_council();
        sim.step();
        sim.world_mut().resource_mut::<RunLoadout>().crest = crest;
        sim.begin_run();
        sim
    }

    fn castle_health(sim: &mut Sim) -> Health {
        sim.world_mut()
            .query::<(&Building, &Health)>()
            .iter(sim.world())
            .find(|(building, _)| building.kind == BuildingKind::Castle)
            .map(|(_, health)| *health)
            .unwrap()
    }

    fn wave_enemy_health(sim: &mut Sim) -> Vec<f32> {
        sim.world_mut().write_message(StartBattle);
        sim.run_until(5.0, |sim| sim.count::<WaveEnemy>() > 0);
        sim.step();
        let mut health: Vec<f32> = sim
            .world_mut()
            .query_filtered::<&Health, With<WaveEnemy>>()
            .iter(sim.world())
            .map(|health| health.max)
            .collect();
        health.sort_by(f32::total_cmp);
        health
    }

    fn first_plan(sim: &Sim) -> crate::rounds::waves::WavePlan {
        sim.resource::<WaveSchedule>().plan.unwrap()
    }

    #[test]
    fn crest_one_gives_enemies_more_health() {
        let plain = wave_enemy_health(&mut run_at_crest(0));
        let crested = wave_enemy_health(&mut run_at_crest(1));
        assert!(!plain.is_empty());
        assert_eq!(plain.len(), crested.len());
        for (plain, crested) in plain.iter().zip(&crested) {
            assert_close(*crested, plain * 1.2);
        }
    }

    #[test]
    fn crest_two_shrinks_the_castle() {
        let full = castle_health(&mut run_at_crest(1));
        let mut sim = run_at_crest(2);
        let weakened = castle_health(&mut sim);
        let max = sim.resource::<Balance>().castle.max_health;
        assert_eq!(full, Health::full(max));
        assert_eq!(weakened, Health::full(max * 0.8));
    }

    fn wave_size(sim: &mut Sim, round: u32) -> usize {
        sim.world_mut().resource_mut::<RoundState>().round = round;
        sim.world_mut()
            .resource_mut::<NextState<RunPhase>>()
            .set(RunPhase::Planning);
        sim.step();
        sim.step();
        sim.world_mut().write_message(StartBattle);
        sim.run_until(5.0, |sim| sim.count::<WaveEnemy>() > 0);
        sim.step();
        sim.count::<WaveEnemy>()
    }

    #[test]
    fn crest_three_brings_a_quarter_more_enemies() {
        let round = 12;
        let plain = wave_size(&mut run_at_crest(2), round);
        let crested = wave_size(&mut run_at_crest(3), round);
        assert!(plain >= 20, "plain wave of {plain}");
        let ratio = crested as f32 / plain as f32;
        assert!((1.2..=1.3).contains(&ratio), "{plain} -> {crested}");
    }

    #[test]
    fn crest_four_raises_the_wave_budget() {
        let base = WaveBalance::default();
        let raised = crest_rules(4, &CrestBalance::default()).waves(&base);
        assert_close(
            round_budget(1, WaveKind::Normal, &raised),
            round_budget(1, WaveKind::Normal, &base) * 1.2,
        );
        let plain = first_plan(&run_at_crest(3)).total_points;
        let crested = first_plan(&run_at_crest(4)).total_points;
        assert!(crested > plain, "{plain} -> {crested}");
    }

    #[test]
    fn crest_five_doubles_the_hand_reroll_price() {
        let mut sim = run_at_crest(5);
        let base = sim.resource::<Balance>().cards.reroll_base_price;
        sim.world_mut().resource_mut::<Treasury>().gold = 100;
        sim.world_mut().write_message(RerollHand);
        sim.step();
        assert_eq!(sim.resource::<Treasury>().gold, 100 - 2 * base);
        assert_eq!(sim.resource::<Hand>().rerolls, 1);
    }

    #[test]
    fn choosing_a_crest_is_limited_to_the_unlocked_ones_and_remembered() {
        let mut sim = Sim::at_council();
        sim.world_mut().resource_mut::<Profile>().best_crest_won = Some(1);
        sim.step();
        sim.world_mut().write_message(ChooseCrest(4));
        sim.step();
        assert_eq!(sim.resource::<RunLoadout>().crest, 2);
        assert_eq!(sim.resource::<Profile>().last_crest, 2);
        sim.world_mut().write_message(ChooseCrest(1));
        sim.step();
        assert_eq!(sim.resource::<RunLoadout>().crest, 1);
        assert_eq!(sim.resource::<Profile>().last_crest, 1);
    }

    #[test]
    fn council_restores_the_last_crest_within_the_unlocked_ones() {
        let mut sim = Sim::new_run();
        sim.step();
        {
            let mut profile = sim.world_mut().resource_mut::<Profile>();
            profile.best_crest_won = Some(0);
            profile.last_crest = 4;
        }
        sim.world_mut().write_message(RestartRun);
        sim.step();
        sim.step();
        assert_eq!(
            *sim.world().resource::<State<RunPhase>>().get(),
            RunPhase::Council
        );
        assert_eq!(sim.resource::<RunLoadout>().crest, 1);
    }

    #[test]
    fn winning_records_the_crest_of_the_run() {
        let mut sim = run_at_crest(0);
        sim.world_mut().write_message(VictoryWon);
        sim.step();
        assert_eq!(sim.resource::<Profile>().best_crest_won, Some(0));
        assert_eq!(highest_unlocked_crest(&sim.resource::<Profile>()), 1);
    }

    #[test]
    fn losing_does_not_unlock_crests() {
        let mut sim = run_at_crest(0);
        sim.world_mut()
            .resource_mut::<NextState<RunPhase>>()
            .set(RunPhase::Defeat);
        sim.step();
        assert_eq!(sim.resource::<Profile>().best_crest_won, None);
    }
}
