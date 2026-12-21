use crate::board::doctrines::{
    APEX_LEVEL, DOCTRINE_LEVEL, Doctrine, doctrine_options, has_apex, offered_doctrines,
};
use crate::board::levels::specialization_options;
use crate::board::refinements::{REFINEMENT_LEVEL, refinement_set};
use crate::board::{Construction, MAX_CARD_LEVEL};
use crate::ui::action_panel::{TreeBranch, TreeStep};

fn branch(name: &str, lit: bool) -> TreeBranch {
    TreeBranch {
        name: name.to_string(),
        lit,
    }
}

fn refinement_branches(construction: Construction) -> Vec<TreeBranch> {
    let chosen = construction.refinement.chosen();
    refinement_set(construction.kind)
        .into_iter()
        .flatten()
        .map(|option| branch(option.name(), chosen == Some(option)))
        .collect()
}

fn specialization_branches(construction: Construction) -> Vec<TreeBranch> {
    specialization_options(construction.kind)
        .into_iter()
        .flatten()
        .map(|option| branch(option.name(), construction.specialization == Some(option)))
        .collect()
}

fn has_doctrines(construction: Construction) -> bool {
    specialization_options(construction.kind)
        .into_iter()
        .flatten()
        .any(|option| doctrine_options(option).is_some())
}

fn doctrine_branches(construction: Construction) -> Vec<TreeBranch> {
    match offered_doctrines(construction) {
        Some(offered) => offered
            .iter()
            .map(|option| branch(option.name(), construction.doctrine == Some(*option)))
            .collect(),
        None if construction.specialization.is_none() && has_doctrines(construction) => {
            vec![branch("2 por Especialização", false)]
        }
        None => Vec::new(),
    }
}

fn apex_branches(construction: Construction, doctrines: &[TreeBranch]) -> Vec<TreeBranch> {
    if doctrines.is_empty() {
        return Vec::new();
    }
    let text = construction
        .doctrine
        .map_or("Amplia a Doutrina", Doctrine::apex_text);
    vec![branch(text, has_apex(construction))]
}

pub fn path_tree(construction: Construction) -> Vec<TreeStep> {
    let doctrines = doctrine_branches(construction);
    let apex = apex_branches(construction, &doctrines);
    let steps = [
        (
            REFINEMENT_LEVEL,
            "Aprimoramento",
            refinement_branches(construction),
        ),
        (
            MAX_CARD_LEVEL,
            "Especialização",
            specialization_branches(construction),
        ),
        (DOCTRINE_LEVEL, "Doutrina", doctrines),
        (APEX_LEVEL, "Ápice", apex),
    ];
    let mut found_next = false;
    steps
        .into_iter()
        .filter(|(.., branches)| !branches.is_empty())
        .map(|(level, name, branches)| {
            let walked = branches.iter().any(|branch| branch.lit);
            let next = !walked && !found_next && construction.level <= level;
            found_next |= next;
            TreeStep {
                level,
                name,
                next,
                branches,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::ConstructionKind;
    use crate::board::levels::Specialization;
    use crate::board::refinements::{Refinement, RefinementSlot};

    fn lit(steps: &[TreeStep]) -> Vec<(u8, Vec<&str>)> {
        steps
            .iter()
            .map(|step| {
                let lit = step.branches.iter().filter(|branch| branch.lit);
                (step.level, lit.map(|branch| branch.name.as_str()).collect())
            })
            .collect()
    }

    #[test]
    fn the_whole_walked_path_is_lit_at_the_apex() {
        let construction = Construction {
            level: APEX_LEVEL,
            doctrine: Some(Doctrine::Furnace),
            refinement: RefinementSlot::Chosen(Refinement::Cadence),
            ..Construction::specialized(ConstructionKind::Archery, Specialization::FireArrows)
        };
        let steps = path_tree(construction);
        assert_eq!(
            lit(&steps),
            vec![
                (2, vec![Refinement::Cadence.name()]),
                (3, vec!["Flechas de fogo"]),
                (5, vec!["Fornalha"]),
                (8, vec![Doctrine::Furnace.apex_text()]),
            ]
        );
        assert!(steps.iter().all(|step| !step.next));
        assert_eq!(steps[2].branches.len(), 2);
    }

    #[test]
    fn the_next_step_is_the_first_one_not_walked_yet() {
        let archery =
            Construction::specialized(ConstructionKind::Archery, Specialization::FireArrows);
        let next = |construction| {
            path_tree(construction)
                .into_iter()
                .filter(|step| step.next)
                .map(|step| step.level)
                .collect::<Vec<_>>()
        };
        assert_eq!(next(Construction::new(ConstructionKind::Archery)), vec![2]);
        assert_eq!(next(archery), vec![5]);
        let ember = Construction {
            level: 6,
            doctrine: Some(Doctrine::Ember),
            ..archery
        };
        assert_eq!(next(ember), vec![8]);
        assert_eq!(lit(&path_tree(ember))[3], (8, vec![]));
    }

    #[test]
    fn the_market_only_has_the_refinement_step() {
        let steps = path_tree(Construction::new(ConstructionKind::Market));
        assert_eq!(steps.len(), 1);
        assert_eq!(steps[0].level, REFINEMENT_LEVEL);
    }
}
