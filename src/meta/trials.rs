use bevy::prelude::*;

use crate::core::text::percent;
use crate::meta::crests::crest_name;
use crate::meta::loadout::RunLoadout;
use crate::meta::profile::Profile;
use crate::rounds::RunPhase;

pub const UNSHAKEN_CROWN: &str = "Coroa Inabalável";

pub struct TrialsPlugin;

impl Plugin for TrialsPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<ChooseTrial>()
            .add_systems(OnEnter(RunPhase::Council), leave_every_trial)
            .add_systems(PreUpdate, choose_trial.run_if(on_message::<ChooseTrial>));
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Trial {
    GoldWeight,
    Lawless,
    Inflation,
    SingleHand,
    ScorchedEarth,
    GlassRealm,
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChooseTrial(pub Option<Trial>);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrialBalance {
    pub gold_weight_minimum: u32,
    pub inflation_step: u32,
    pub cards_per_day: u32,
    pub scorched_levels: u32,
    pub glass_castle_health: f32,
}

impl Default for TrialBalance {
    fn default() -> Self {
        Self {
            gold_weight_minimum: 10,
            inflation_step: 1,
            cards_per_day: 2,
            scorched_levels: 1,
            glass_castle_health: 0.5,
        }
    }
}

impl Trial {
    pub const ALL: [Self; 6] = [
        Self::GoldWeight,
        Self::Lawless,
        Self::Inflation,
        Self::SingleHand,
        Self::ScorchedEarth,
        Self::GlassRealm,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::GoldWeight => "Peso do ouro",
            Self::Lawless => "Sem lei",
            Self::Inflation => "Inflação",
            Self::SingleHand => "Mão única",
            Self::ScorchedEarth => "Terra arrasada",
            Self::GlassRealm => "Reino de vidro",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::GoldWeight => "gold_weight",
            Self::Lawless => "lawless",
            Self::Inflation => "inflation",
            Self::SingleHand => "single_hand",
            Self::ScorchedEarth => "scorched_earth",
            Self::GlassRealm => "glass_realm",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|trial| trial.key() == key)
    }

    pub fn rule(self, balance: &TrialBalance) -> String {
        match self {
            Self::GoldWeight => format!(
                "Nenhum golpe causa mais dano que o ouro guardado naquele momento, com mínimo de {}.",
                balance.gold_weight_minimum
            ),
            Self::Lawless => "Nenhum Decreto na run.".to_string(),
            Self::Inflation => format!(
                "Cada carta comprada encarece as próximas em {} de ouro.",
                balance.inflation_step
            ),
            Self::SingleHand => format!(
                "Só dá para jogar {} cartas por dia, contando as da Reserva.",
                balance.cards_per_day
            ),
            Self::ScorchedEarth => format!(
                "No Espólio, a construção de maior nível perde {} nível, até o mínimo de 1.",
                balance.scorched_levels
            ),
            Self::GlassRealm => format!(
                "O castelo tem {}% da vida, e nada o cura.",
                percent(balance.glass_castle_health)
            ),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TrialMarks([Option<u32>; Trial::ALL.len()]);

impl TrialMarks {
    pub fn of(&self, trial: Trial) -> Option<u32> {
        self.0[trial as usize]
    }

    pub fn raise(&mut self, trial: Trial, crest: u32) -> bool {
        let mark = &mut self.0[trial as usize];
        let higher = mark.is_none_or(|best| crest > best);
        if higher {
            *mark = Some(crest);
        }
        higher
    }

    pub fn complete(&self) -> bool {
        self.0.iter().all(Option::is_some)
    }

    pub fn title(&self) -> Option<&'static str> {
        self.complete().then_some(UNSHAKEN_CROWN)
    }

    pub fn iter(&self) -> impl Iterator<Item = (Trial, u32)> + '_ {
        Trial::ALL
            .into_iter()
            .filter_map(|trial| Some((trial, self.of(trial)?)))
    }
}

pub fn blow_limit(trial: Option<Trial>, gold: u32, balance: &TrialBalance) -> Option<u32> {
    (trial == Some(Trial::GoldWeight)).then(|| gold.max(balance.gold_weight_minimum))
}

pub fn mark_label(mark: Option<u32>) -> String {
    match mark {
        None => "Sem marca".to_string(),
        Some(0) => "Vencida sem Brasão".to_string(),
        Some(crest) => format!("Vencida no {}", crest_name(crest)),
    }
}

pub fn trials_are_open(profile: &Profile) -> bool {
    profile.victories > 0
}

fn leave_every_trial(mut loadout: ResMut<RunLoadout>) {
    if loadout.trial.is_some() {
        loadout.trial = None;
    }
}

fn choose_trial(
    mut choices: MessageReader<ChooseTrial>,
    phase: Res<State<RunPhase>>,
    profile: Res<Profile>,
    mut loadout: ResMut<RunLoadout>,
) {
    for ChooseTrial(trial) in choices.read() {
        let allowed = trial.is_none() || trials_are_open(&profile);
        if *phase.get() == RunPhase::Council && allowed {
            loadout.trial = *trial;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::sim::Sim;
    use crate::meta::council::{ChooseCouncilTab, CouncilTab};
    use crate::meta::lineage::Lineage;
    use crate::rounds::reign::VictoryWon;
    use crate::rounds::restart::RestartRun;

    fn winner() -> Profile {
        Profile {
            victories: 1,
            best_crest_won: Some(1),
            ..Profile::default()
        }
    }

    fn council_with(profile: Profile) -> Sim {
        let mut sim = Sim::at_council();
        sim.world_mut().insert_resource(profile);
        sim.step();
        sim
    }

    fn choose(sim: &mut Sim, trial: Option<Trial>) {
        sim.world_mut().write_message(ChooseTrial(trial));
        sim.step();
    }

    fn chosen(sim: &Sim) -> Option<Trial> {
        sim.resource::<RunLoadout>().trial
    }

    fn end_run(sim: &mut Sim, phase: RunPhase) {
        sim.world_mut()
            .resource_mut::<NextState<RunPhase>>()
            .set(phase);
        sim.step();
    }

    #[test]
    fn winning_a_trial_shows_its_mark_back_in_the_council() {
        let mut sim = council_with(winner());
        choose(&mut sim, Some(Trial::ScorchedEarth));
        sim.world_mut()
            .write_message(ChooseCouncilTab(CouncilTab::Chronicles));
        sim.step();
        assert_eq!(chosen(&sim), Some(Trial::ScorchedEarth));
        sim.begin_run();
        sim.world_mut().write_message(VictoryWon);
        sim.step();
        sim.world_mut().write_message(RestartRun);
        sim.step();
        sim.step();
        let marks = sim.resource::<Profile>().trial_marks;
        assert_eq!(marks.of(Trial::ScorchedEarth), Some(0));
        assert_eq!(marks.iter().count(), 1);
        assert_eq!(chosen(&sim), None);
        assert_eq!(sim.resource::<CouncilTab>(), CouncilTab::Realm);
    }

    #[test]
    fn a_trial_asks_for_the_first_victory() {
        let mut sim = council_with(Profile::default());
        choose(&mut sim, Some(Trial::Lawless));
        assert_eq!(chosen(&sim), None);
        let mut sim = council_with(winner());
        let before = sim.resource::<Profile>();
        choose(&mut sim, Some(Trial::Lawless));
        assert_eq!(chosen(&sim), Some(Trial::Lawless));
        assert_eq!(sim.resource::<Profile>(), before);
        choose(&mut sim, None);
        assert_eq!(chosen(&sim), None);
    }

    #[test]
    fn the_trial_holds_for_the_run_and_leaves_when_the_council_opens() {
        let mut sim = council_with(winner());
        choose(&mut sim, Some(Trial::Inflation));
        sim.begin_run();
        choose(&mut sim, None);
        assert_eq!(chosen(&sim), Some(Trial::Inflation));
        sim.world_mut().write_message(RestartRun);
        sim.step();
        sim.step();
        assert_eq!(chosen(&sim), None);
        assert_eq!(sim.resource::<RunLoadout>().lineage, Lineage::Iron);
    }

    #[test]
    fn the_victory_marks_the_trial_and_the_house_and_a_later_fall_keeps_both() {
        let mut sim = council_with(winner());
        choose(&mut sim, Some(Trial::GlassRealm));
        sim.world_mut().resource_mut::<RunLoadout>().crest = 2;
        sim.begin_run();
        sim.world_mut().write_message(VictoryWon);
        sim.step();
        let won = sim.resource::<Profile>();
        assert_eq!(won.victories, 2);
        assert_eq!(won.trial_marks.of(Trial::GlassRealm), Some(2));
        assert_eq!(won.trial_marks.iter().count(), 1);
        assert_eq!(
            Lineage::ALL.map(|lineage| won.house_wins.of(lineage)),
            [1, 0, 0, 0]
        );
        end_run(&mut sim, RunPhase::Defeat);
        let fallen = sim.resource::<Profile>();
        assert_eq!(fallen.trial_marks, won.trial_marks);
        assert_eq!(fallen.house_wins, won.house_wins);
    }

    #[test]
    fn a_run_without_a_trial_leaves_no_mark() {
        let mut sim = council_with(winner());
        sim.begin_run();
        sim.world_mut().write_message(VictoryWon);
        sim.step();
        let profile = sim.resource::<Profile>();
        assert_eq!(profile.trial_marks, TrialMarks::default());
        assert_eq!(profile.house_wins.of(Lineage::Iron), 1);
    }

    #[test]
    fn a_mark_only_goes_up() {
        let mut marks = TrialMarks::default();
        assert!(marks.raise(Trial::Inflation, 0));
        assert!(!marks.raise(Trial::Inflation, 0));
        assert!(marks.raise(Trial::Inflation, 3));
        assert!(!marks.raise(Trial::Inflation, 1));
        assert_eq!(marks.of(Trial::Inflation), Some(3));
        assert_eq!(marks.of(Trial::Lawless), None);
    }

    #[test]
    fn the_title_asks_for_the_six_marks() {
        let mut marks = TrialMarks::default();
        for trial in Trial::ALL {
            assert_eq!(marks.title(), None);
            marks.raise(trial, 0);
        }
        assert_eq!(marks.title(), Some("Coroa Inabalável"));
    }

    #[test]
    fn keys_round_trip_and_rules_read_the_balance() {
        for trial in Trial::ALL {
            assert_eq!(Trial::from_key(trial.key()), Some(trial));
        }
        assert_eq!(Trial::from_key("nada"), None);
        let balance = TrialBalance {
            inflation_step: 4,
            ..TrialBalance::default()
        };
        assert_eq!(
            Trial::Inflation.rule(&balance),
            "Cada carta comprada encarece as próximas em 4 de ouro."
        );
        assert_eq!(
            Trial::GlassRealm.rule(&balance),
            "O castelo tem 50% da vida, e nada o cura."
        );
    }
}
