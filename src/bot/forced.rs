use bevy::prelude::*;

use crate::meta::loadout::RunLoadout;
use crate::meta::trials::Trial;
use crate::rounds::audience::ForcedPact;
use crate::rounds::audience::visitors::Pact;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Forced {
    pub trial: Option<Trial>,
    pub pact: Option<Pact>,
}

impl Forced {
    pub fn force(&mut self, wanted: &str) -> Result<(), String> {
        let trial = Trial::ALL
            .into_iter()
            .find(|trial| argument_name(trial.name()) == wanted);
        let pact = Pact::ALL.into_iter().find(|pact| pact.key() == wanted);
        if trial.is_none() && pact.is_none() {
            return Err(format!(
                "não dá para forçar {wanted}; os nomes aceitos são: {}",
                Self::accepted_names().join(", ")
            ));
        }
        self.trial = trial.or(self.trial);
        self.pact = pact.or(self.pact);
        Ok(())
    }

    pub fn accepted_names() -> Vec<String> {
        let trials = Trial::ALL.map(|trial| argument_name(trial.name()));
        let pacts = Pact::ALL.map(|pact| pact.key().to_string());
        trials.into_iter().chain(pacts).collect()
    }

    pub fn describe(&self) -> Option<String> {
        let trial = self.trial.map(|trial| format!("Provação {}", trial.name()));
        let pact = self.pact.map(|pact| format!("Pacto {}", pact.full_name()));
        let parts: Vec<String> = trial.into_iter().chain(pact).collect();
        (!parts.is_empty()).then(|| parts.join(" e "))
    }

    pub fn set_up(&self, world: &mut World) {
        world.resource_mut::<RunLoadout>().trial = self.trial;
        world.resource_mut::<ForcedPact>().0 = self.pact;
    }
}

pub fn argument_name(name: &str) -> String {
    name.to_lowercase()
        .chars()
        .map(|letter| match letter {
            'á' | 'à' | 'â' | 'ã' => 'a',
            'é' | 'ê' => 'e',
            'í' => 'i',
            'ó' | 'ô' | 'õ' => 'o',
            'ú' => 'u',
            'ç' => 'c',
            ' ' => '-',
            other => other,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_trial_is_forced_by_its_plain_name() {
        assert_eq!(
            Forced::accepted_names()[..Trial::ALL.len()],
            [
                "peso-do-ouro",
                "sem-lei",
                "inflacao",
                "mao-unica",
                "terra-arrasada",
                "reino-de-vidro"
            ]
        );
        for trial in Trial::ALL {
            let mut forced = Forced::default();
            assert_eq!(forced.force(&argument_name(trial.name())), Ok(()));
            assert_eq!(forced.trial, Some(trial));
        }
    }

    #[test]
    fn every_pact_is_forced_by_its_key_and_joins_a_trial() {
        let mut forced = Forced::default();
        assert_eq!(forced.force("sem-lei"), Ok(()));
        for pact in Pact::ALL {
            assert_eq!(forced.force(pact.key()), Ok(()));
            assert_eq!(forced.pact, Some(pact));
            let text = forced.describe().expect("texto");
            assert!(
                text.contains("Sem lei") && text.contains(&pact.full_name()),
                "{text}"
            );
        }
    }

    #[test]
    fn a_wrong_name_lists_the_accepted_ones_and_changes_nothing() {
        let mut forced = Forced::default();
        let problem = forced.force("peso").unwrap_err();
        for name in Forced::accepted_names() {
            assert!(problem.contains(&name), "{problem}");
        }
        assert_eq!(forced, Forced::default());
        assert_eq!(forced.describe(), None);
    }
}
