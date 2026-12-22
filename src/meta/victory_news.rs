use bevy::prelude::*;

use crate::meta::crests::crest_name;
use crate::meta::lineage::Lineage;
use crate::meta::mastery::MasteryMilestone;
use crate::meta::trials::{Trial, UNSHAKEN_CROWN};

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VictoryNews {
    pub milestone: Option<(Lineage, MasteryMilestone)>,
    pub mark: Option<(Trial, u32)>,
    pub title: bool,
}

impl VictoryNews {
    pub fn lines(&self) -> Vec<String> {
        let milestone = self.milestone.map(|(lineage, milestone)| match milestone {
            MasteryMilestone::AlternativeRule => {
                format!("{}: regra alternativa liberada", lineage.name())
            }
            MasteryMilestone::ExclusiveCard => format!(
                "{}: carta {} liberada",
                lineage.name(),
                lineage.exclusive_card().def().name
            ),
        });
        let mark = self.mark.map(|(trial, crest)| {
            let crest = crest_name(crest);
            format!("Marca nova em {}: {crest}", trial.name())
        });
        let title = self
            .title
            .then(|| format!("As seis Provações vencidas: {UNSHAKEN_CROWN}"));
        [milestone, mark, title].into_iter().flatten().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::sim::Sim;
    use crate::meta::loadout::RunLoadout;
    use crate::meta::profile::Profile;
    use crate::rounds::reign::VictoryWon;
    use crate::rounds::restart::RestartRun;

    fn news_after(profile: Profile, trial: Option<Trial>, crest: u32) -> (Sim, VictoryNews) {
        let mut sim = Sim::at_council();
        sim.world_mut().insert_resource(profile);
        sim.step();
        let mut loadout = sim.world_mut().resource_mut::<RunLoadout>();
        loadout.trial = trial;
        loadout.crest = crest;
        sim.begin_run();
        sim.world_mut().write_message(VictoryWon);
        sim.step();
        let news = sim.resource::<VictoryNews>();
        (sim, news)
    }

    fn with_wins(wins: u32) -> Profile {
        let mut profile = Profile {
            victories: wins,
            ..Profile::default()
        };
        *profile.house_wins.of_mut(Lineage::Iron) = wins;
        profile
    }

    #[test]
    fn only_the_first_and_the_third_win_of_the_house_bring_news() {
        let lines = |wins| news_after(with_wins(wins), None, 0).1.lines();
        assert_eq!(lines(0), ["Casa do Ferro: regra alternativa liberada"]);
        assert!(lines(1).is_empty());
        assert_eq!(lines(2), ["Casa do Ferro: carta Muralha viva liberada"]);
        assert!(lines(3).is_empty());
    }

    #[test]
    fn a_mark_is_news_only_when_it_goes_up() {
        let mut profile = with_wins(5);
        let mark = |profile: &Profile, crest| {
            news_after(profile.clone(), Some(Trial::Lawless), crest)
                .1
                .lines()
        };
        assert_eq!(mark(&profile, 0), ["Marca nova em Sem lei: Sem Brasão"]);
        profile.trial_marks.raise(Trial::Lawless, 1);
        assert!(mark(&profile, 1).is_empty());
        assert_eq!(mark(&profile, 2), ["Marca nova em Sem lei: Brasão II"]);
    }

    #[test]
    fn the_sixth_mark_announces_the_title_once() {
        let mut profile = with_wins(5);
        for trial in &Trial::ALL[1..] {
            profile.trial_marks.raise(*trial, 0);
        }
        let first = Some(Trial::ALL[0]);
        let (sim, news) = news_after(profile, first, 0);
        assert_eq!(news.lines().len(), 2);
        assert!(news.lines()[1].contains(UNSHAKEN_CROWN));
        let (_, again) = news_after(sim.resource::<Profile>(), first, 1);
        assert_eq!(again.lines(), ["Marca nova em Peso do ouro: Brasão I"]);
    }

    #[test]
    fn a_new_run_forgets_the_news() {
        let (mut sim, news) = news_after(with_wins(0), None, 0);
        assert_ne!(news, VictoryNews::default());
        sim.world_mut().write_message(RestartRun);
        sim.step();
        assert_eq!(sim.resource::<VictoryNews>(), VictoryNews::default());
    }
}
