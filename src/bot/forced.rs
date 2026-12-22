use bevy::prelude::*;

use crate::meta::loadout::RunLoadout;
use crate::meta::trials::Trial;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Forced {
    pub trial: Option<Trial>,
}

impl Forced {
    pub fn force(&mut self, wanted: &str) -> Result<(), String> {
        let trial = Trial::ALL
            .into_iter()
            .find(|trial| argument_name(trial.name()) == wanted);
        if trial.is_none() {
            return Err(format!(
                "não dá para forçar {wanted}; os nomes aceitos são: {}",
                Self::accepted_names().join(", ")
            ));
        }
        self.trial = trial;
        Ok(())
    }

    pub fn accepted_names() -> Vec<String> {
        Trial::ALL.map(|trial| argument_name(trial.name())).to_vec()
    }

    pub fn describe(&self) -> Option<String> {
        self.trial.map(|trial| format!("Provação {}", trial.name()))
    }

    pub fn set_up(&self, world: &mut World) {
        world.resource_mut::<RunLoadout>().trial = self.trial;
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
            Forced::accepted_names(),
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
