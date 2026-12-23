use bevy::prelude::*;

use crate::core::balance::Balance;
use crate::core::text::{percent, signed_percent};
use crate::rounds::audience::visitors::Visitor;
use crate::rounds::enemy_choice::FactionOption;
use crate::rounds::traits::{PermanentTraits, WaveTrait, WaveTraits};
use crate::rounds::waves::{WaveBalance, WavePlan};
use crate::rounds::{MorningStep, RoundState, RunPhase};
use crate::units::Faction;

pub struct RunEffectsPlugin;

impl Plugin for RunEffectsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RunEffects>().add_systems(
            OnEnter(RunPhase::Planning),
            expire_effects.before(MorningStep::Begin),
        );
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunEffect {
    DearReroll,
    RareHand,
    NoInterest,
    InterestCap,
    DearWork,
    BiggerWave,
    WaveTrait(WaveTrait, Visitor),
    RicherWave,
    FewerPowerUses,
    SilentMonks,
    Peace(Faction),
    War(Faction),
    HotTemper,
}

impl RunEffect {
    pub fn visitor(self) -> Visitor {
        match self {
            Self::DearReroll | Self::RareHand => Visitor::Merchant,
            Self::NoInterest | Self::InterestCap => Visitor::Usurer,
            Self::DearWork => Visitor::Builder,
            Self::BiggerWave | Self::FewerPowerUses => Visitor::Deserter,
            Self::WaveTrait(_, source) => source,
            Self::RicherWave => Visitor::Herald,
            Self::SilentMonks => Visitor::Abbess,
            Self::Peace(_) | Self::War(_) => Visitor::Ambassador,
            Self::HotTemper => Visitor::Smith,
        }
    }

    pub fn text(self, balance: &RunEffectBalance) -> String {
        match self {
            Self::DearReroll => format!("troca de Mão {}", multiple(balance.reroll_price)),
            Self::RareHand => format!("{} Raras na Mão", balance.hand_rares),
            Self::NoInterest => "sem Juros".to_string(),
            Self::InterestCap => format!("+{} no teto de Juros", balance.interest_cap),
            Self::DearWork => format!("Obra {}", multiple(balance.work_price)),
            Self::BiggerWave => format!("Onda {}% maior", percent(balance.wave_budget)),
            Self::WaveTrait(wave_trait, _) => format!("Onda {}", wave_trait.name()),
            Self::RicherWave => format!("abates pagam {}", multiple(balance.kill_gold)),
            Self::FewerPowerUses => "Poderes com 1 uso a menos".to_string(),
            Self::SilentMonks => "monges não curam".to_string(),
            Self::Peace(faction) => format!("Paz com a Facção {}", faction.name()),
            Self::War(faction) => format!("Guerra com a Facção {}", faction.name()),
            Self::HotTemper => temper_text(balance),
        }
    }

    pub fn term_text(self, term: Term, round: u32) -> String {
        match (self, term) {
            (_, Term::Forever) => "para sempre".to_string(),
            (_, Term::Battle(_)) => "nesta Batalha".to_string(),
            (Self::RareHand, Term::NextUse) => "próxima Mão".to_string(),
            (_, Term::NextUse) => "próxima Obra".to_string(),
            (_, Term::Through(_)) => match term.days_left(round) {
                Some(1) => "último dia".to_string(),
                days => format!("{} dias", days.unwrap_or(0)),
            },
        }
    }
}

pub fn temper_text(balance: &RunEffectBalance) -> String {
    format!(
        "tropas com {} de dano e {} de vida",
        signed_percent(balance.temper_damage - 1.0),
        signed_percent(balance.temper_health - 1.0)
    )
}

pub fn multiple(factor: u32) -> String {
    match factor {
        2 => "em dobro".to_string(),
        3 => "em triplo".to_string(),
        factor => format!("×{factor}"),
    }
}

pub fn multiple_price(factor: u32) -> String {
    match factor {
        2 => "o dobro".to_string(),
        3 => "o triplo".to_string(),
        factor => format!("{factor} vezes o preço"),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Term {
    Forever,
    Through(u32),
    Battle(u32),
    NextUse,
}

impl Term {
    pub fn days(days: u32, from_round: u32) -> Self {
        Self::Through(from_round + days.saturating_sub(1))
    }

    pub fn days_left(self, round: u32) -> Option<u32> {
        match self {
            Self::Through(last) | Self::Battle(last) => Some((last + 1).saturating_sub(round)),
            Self::Forever | Self::NextUse => None,
        }
    }

    pub fn is_over(self, round: u32) -> bool {
        self.days_left(round) == Some(0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActiveEffect {
    pub effect: RunEffect,
    pub term: Term,
}

impl ActiveEffect {
    pub fn label(self, round: u32, balance: &RunEffectBalance) -> String {
        format!(
            "{}: {}, {}",
            self.effect.visitor().short_name(),
            self.effect.text(balance),
            self.effect.term_text(self.term, round)
        )
    }
}

#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct RunEffects {
    active: Vec<ActiveEffect>,
}

impl RunEffects {
    #[cfg(test)]
    pub const fn new() -> Self {
        Self { active: Vec::new() }
    }

    pub fn grant(&mut self, effect: RunEffect, term: Term) {
        self.active.push(ActiveEffect { effect, term });
    }

    pub fn active(&self) -> &[ActiveEffect] {
        &self.active
    }

    pub fn count(&self, effect: RunEffect) -> u32 {
        self.active
            .iter()
            .filter(|active| active.effect == effect)
            .count() as u32
    }

    pub fn has(&self, effect: RunEffect) -> bool {
        self.count(effect) > 0
    }

    pub fn use_up(&mut self, effect: RunEffect) {
        self.active
            .retain(|active| active.effect != effect || active.term != Term::NextUse);
    }

    pub fn expire(&mut self, round: u32) {
        self.active.retain(|active| !active.term.is_over(round));
    }

    pub fn reroll_price_factor(&self, balance: &Balance) -> u32 {
        balance
            .effects
            .reroll_price
            .saturating_pow(self.count(RunEffect::DearReroll))
    }

    pub fn work_surcharge(&self, balance: &RunEffectBalance) -> u32 {
        self.count(RunEffect::DearWork) * (balance.work_price - 1)
    }

    pub fn interest_cap(&self, balance: &RunEffectBalance) -> u32 {
        self.count(RunEffect::InterestCap) * balance.interest_cap
    }

    pub fn kill_gold_factor(&self, balance: &RunEffectBalance) -> u32 {
        balance
            .kill_gold
            .saturating_pow(self.count(RunEffect::RicherWave))
    }

    pub fn wave_budget_factor(&self, balance: &RunEffectBalance) -> f32 {
        1.0 + self.count(RunEffect::BiggerWave) as f32 * balance.wave_budget
    }

    pub fn wave_traits(&self) -> impl Iterator<Item = WaveTrait> + '_ {
        self.active.iter().filter_map(|active| match active.effect {
            RunEffect::WaveTrait(wave_trait, _) => Some(wave_trait),
            _ => None,
        })
    }

    pub fn shape_the_wave(&self) -> bool {
        self.has(RunEffect::BiggerWave) || self.wave_traits().next().is_some()
    }

    pub fn at_war(&self) -> impl Iterator<Item = Faction> + '_ {
        self.active.iter().filter_map(|active| match active.effect {
            RunEffect::War(faction) => Some(faction),
            _ => None,
        })
    }

    pub fn at_peace(&self) -> impl Iterator<Item = Faction> + '_ {
        self.active.iter().filter_map(|active| match active.effect {
            RunEffect::Peace(faction) => Some(faction),
            _ => None,
        })
    }
}

pub fn wave_of_the_day(
    option: &FactionOption,
    waves: &WaveBalance,
    permanent: PermanentTraits,
    effects: &RunEffects,
    balance: &RunEffectBalance,
) -> WavePlan {
    let waves = WaveBalance {
        budget_multiplier: waves.budget_multiplier * effects.wave_budget_factor(balance),
        ..waves.clone()
    };
    let plan = option.plan(&waves).with_permanent_traits(permanent);
    let traits = effects.wave_traits().fold(plan.traits, WaveTraits::with);
    plan.with_traits(traits)
}

#[derive(Clone, Debug, PartialEq)]
pub struct RunEffectBalance {
    pub reroll_price: u32,
    pub hand_rares: usize,
    pub interest_cap: u32,
    pub work_price: u32,
    pub wave_budget: f32,
    pub kill_gold: u32,
    pub temper_damage: f32,
    pub temper_health: f32,
}

impl Default for RunEffectBalance {
    fn default() -> Self {
        Self {
            reroll_price: 2,
            hand_rares: 2,
            interest_cap: 10,
            work_price: 2,
            wave_budget: 0.3,
            kill_gold: 3,
            temper_damage: 1.1,
            temper_health: 0.9,
        }
    }
}

fn expire_effects(round: Res<RoundState>, mut effects: ResMut<RunEffects>) {
    effects.expire(round.round);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::hand::{Hand, RerollHand};
    use crate::core::sim::Sim;
    use crate::economy::Treasury;
    use crate::meta::loadout::RunLoadout;
    use crate::meta::relics::RelicId;
    use crate::rounds::restart::RestartRun;

    const EFFECT: RunEffect = RunEffect::DearReroll;

    fn with(effects: &[(RunEffect, Term)]) -> RunEffects {
        let mut registry = RunEffects::default();
        for (effect, term) in effects {
            registry.grant(*effect, *term);
        }
        registry
    }

    #[test]
    fn three_rounds_from_the_third_day_end_on_the_fifth() {
        let term = Term::days(3, 3);
        let left: Vec<Option<u32>> = (3..=7).map(|round| term.days_left(round)).collect();
        assert_eq!(left, [Some(3), Some(2), Some(1), Some(0), Some(0)]);
        let mut effects = with(&[(EFFECT, term)]);
        for round in 3..=5 {
            effects.expire(round);
            assert_eq!(effects.count(EFFECT), 1, "dia {round}");
        }
        effects.expire(6);
        assert!(effects.active().is_empty());
    }

    #[test]
    fn a_permanent_effect_has_no_deadline_and_a_single_use_ends_when_used() {
        let mut effects = with(&[(EFFECT, Term::Forever), (EFFECT, Term::NextUse)]);
        effects.expire(1_000);
        assert_eq!(effects.count(EFFECT), 2);
        assert_eq!(Term::Forever.days_left(9), None);
        effects.use_up(EFFECT);
        assert_eq!(
            effects.active(),
            [ActiveEffect {
                effect: EFFECT,
                term: Term::Forever
            }]
        );
    }

    #[test]
    fn equal_effects_add_up() {
        let balance = Balance::default();
        let factor = |copies: usize| {
            with(&vec![(EFFECT, Term::Forever); copies]).reroll_price_factor(&balance)
        };
        assert_eq!([factor(0), factor(1), factor(2)], [1, 2, 4]);
    }

    fn planning(sim: &mut Sim, round: u32) {
        sim.world_mut().resource_mut::<RoundState>().round = round;
        sim.start_rounds();
        sim.step();
    }

    fn reroll_cost(sim: &mut Sim) -> u32 {
        sim.world_mut().resource_mut::<Treasury>().gold = 1_000;
        sim.world_mut().write_message(RerollHand);
        sim.step();
        sim.step();
        1_000 - sim.resource::<Treasury>().gold
    }

    fn grant(sim: &mut Sim, term: Term) {
        sim.world_mut()
            .resource_mut::<RunEffects>()
            .grant(EFFECT, term);
    }

    #[test]
    fn the_reroll_costs_twice_for_three_rounds_and_then_the_usual_price() {
        let mut sim = Sim::new_run();
        planning(&mut sim, 4);
        let base = sim.resource::<Balance>().cards.reroll_base_price;
        grant(&mut sim, Term::days(3, 4));
        let mut costs = vec![reroll_cost(&mut sim)];
        for round in 5..=7 {
            planning(&mut sim, round);
            costs.push(reroll_cost(&mut sim));
        }
        assert_eq!(costs, [2 * base, 2 * base, 2 * base, base]);
    }

    #[test]
    fn the_scout_map_stays_free_and_the_crest_multiplies() {
        let mut sim = Sim::new_run();
        sim.step();
        grant(&mut sim, Term::Forever);
        let (balance, effects) = (sim.resource::<Balance>(), sim.resource::<RunEffects>());
        let base = balance.cards.reroll_base_price;
        let price = |free_rerolls, loadout: &RunLoadout| {
            let hand = Hand {
                free_rerolls,
                ..Hand::default()
            };
            hand.reroll_price(&balance, loadout, &effects)
        };
        let scout = RunLoadout {
            relics: vec![RelicId::ScoutMap],
            ..default()
        };
        let crest = RunLoadout {
            crest: 5,
            ..default()
        };
        assert_eq!(price(1, &scout), Some(0));
        assert_eq!(price(0, &crest), Some(4 * base));
    }

    #[test]
    fn leaving_the_run_clears_the_registry() {
        let mut sim = Sim::new_run();
        sim.step();
        grant(&mut sim, Term::Forever);
        sim.world_mut().write_message(RestartRun);
        sim.step();
        sim.step();
        assert_eq!(sim.resource::<RunEffects>(), RunEffects::default());
    }

    #[test]
    fn every_effect_reads_with_its_visitor_and_its_deadline() {
        let balance = RunEffectBalance::default();
        let label = |effect, term, round| ActiveEffect { effect, term }.label(round, &balance);
        let reroll = Term::days(3, 3);
        assert_eq!(
            label(RunEffect::DearReroll, reroll, 4),
            "Mercador: troca de Mão em dobro, 2 dias"
        );
        assert_eq!(
            label(RunEffect::NoInterest, reroll, 5),
            "Agiota: sem Juros, último dia"
        );
        assert_eq!(
            label(RunEffect::DearWork, Term::NextUse, 5),
            "Mestre de obras: Obra em dobro, próxima Obra"
        );
        assert_eq!(
            label(RunEffect::RareHand, Term::NextUse, 5),
            "Mercador: 2 Raras na Mão, próxima Mão"
        );
        assert_eq!(
            label(RunEffect::BiggerWave, Term::Battle(5), 5),
            "Desertor: Onda 30% maior, nesta Batalha"
        );
        assert_eq!(
            label(RunEffect::Peace(Faction::Red), Term::Forever, 5),
            "Embaixador: Paz com a Facção Vermelha, para sempre"
        );
        assert_eq!(
            label(RunEffect::War(Faction::Purple), Term::Forever, 5),
            "Embaixador: Guerra com a Facção Roxa, para sempre"
        );
    }

    fn option(traits: WaveTraits) -> FactionOption {
        use crate::rounds::calendar::{BossHistory, calendar};
        use crate::rounds::enemy_choice::FactionReward;
        FactionOption {
            calendar: calendar(4, &BossHistory::default(), &WaveBalance::default()),
            faction: Faction::Purple,
            reward: FactionReward::RareCard,
            seed: 11,
            traits,
            war: None,
        }
    }

    fn todays(effects: &RunEffects, permanent: PermanentTraits) -> WavePlan {
        wave_of_the_day(
            &option(WaveTraits::one(WaveTrait::Armored)),
            &WaveBalance::default(),
            permanent,
            effects,
            &RunEffectBalance::default(),
        )
    }

    #[test]
    fn the_reshaped_wave_keeps_its_faction_and_calendar_and_only_grows() {
        let plain = todays(&RunEffects::default(), PermanentTraits::NONE);
        let bigger = todays(
            &with(&[(RunEffect::BiggerWave, Term::Battle(4))]),
            PermanentTraits::NONE,
        );
        assert_eq!(bigger.faction, plain.faction);
        assert_eq!(bigger.calendar, plain.calendar);
        assert_eq!(bigger.traits, plain.traits);
        assert!(bigger.total_points > 1.1 * plain.total_points);
    }

    #[test]
    fn one_or_two_traits_join_the_wave_until_the_limit_of_five() {
        let join = |traits: &[WaveTrait], permanent: PermanentTraits| {
            let effects: Vec<(RunEffect, Term)> = traits
                .iter()
                .map(|own| (RunEffect::WaveTrait(*own, Visitor::Herald), Term::Battle(4)))
                .collect();
            todays(&with(&effects), permanent).traits.len()
        };
        let none = PermanentTraits::NONE;
        assert_eq!(join(&[WaveTrait::Swift], none), 2);
        assert_eq!(join(&[WaveTrait::Swift, WaveTrait::Vengeful], none), 3);
        let mut permanent = none;
        for own in [
            WaveTrait::Profane,
            WaveTrait::Miserly,
            WaveTrait::Regenerating,
        ] {
            permanent.add(own);
        }
        assert_eq!(join(&[WaveTrait::Swift, WaveTrait::Vengeful], permanent), 5);
    }
}
