use crate::cards::card_text::card_text;
use crate::cards::fusions::Fusion;
use crate::core::balance::Balance;
use crate::meta::profile::Profile;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CodexPage {
    pub fusion: Fusion,
    pub name: &'static str,
    pub ingredients: String,
    pub effect: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CodexEntry {
    Discovered(CodexPage),
    Hidden,
}

fn codex_page(fusion: Fusion, balance: &Balance) -> CodexPage {
    let ingredients: Vec<String> = fusion
        .recipe()
        .ingredients
        .iter()
        .map(|ingredient| ingredient.label())
        .collect();
    CodexPage {
        fusion,
        name: fusion.name(),
        ingredients: ingredients.join(" + "),
        effect: card_text(fusion.card(), balance),
    }
}

pub fn codex_entries(profile: &Profile, balance: &Balance) -> Vec<CodexEntry> {
    Fusion::ALL
        .into_iter()
        .map(|fusion| match profile.discovered(fusion) {
            true => CodexEntry::Discovered(codex_page(fusion, balance)),
            false => CodexEntry::Hidden,
        })
        .collect()
}

pub fn codex_count(profile: &Profile) -> String {
    let discovered = Fusion::ALL
        .into_iter()
        .filter(|fusion| profile.discovered(*fusion))
        .count();
    format!("{discovered}/{}", Fusion::ALL.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::sim::Sim;
    use crate::meta::profile::{parse, serialize};

    #[test]
    fn the_codex_has_one_hidden_slot_for_each_fusion_of_the_catalog() {
        let entries = codex_entries(&Profile::default(), &Balance::default());
        assert_eq!(entries.len(), Fusion::ALL.len());
        assert!(entries.iter().all(|entry| *entry == CodexEntry::Hidden));
    }

    #[test]
    fn a_discovered_fusion_shows_its_card_ingredients_and_effect() {
        let mut profile = Profile::default();
        profile.discover(Fusion::EternalRain);
        let entries = codex_entries(&profile, &Balance::default());
        assert_eq!(
            entries[1],
            CodexEntry::Discovered(CodexPage {
                fusion: Fusion::EternalRain,
                name: "Chuva eterna",
                ingredients: "Arquearia + Farol".to_string(),
                effect: Fusion::EternalRain.card().def().text.to_string(),
            })
        );
        assert_eq!(entries[0], CodexEntry::Hidden);
    }

    #[test]
    fn at_the_council_a_partial_profile_shows_only_what_it_discovered() {
        let mut sim = Sim::at_council();
        sim.world_mut()
            .resource_mut::<Profile>()
            .discover(Fusion::Bastille);
        sim.step();
        let entries = codex_entries(&sim.resource::<Profile>(), &Balance::default());
        assert_eq!(entries.len(), Fusion::ALL.len());
        for (fusion, entry) in Fusion::ALL.into_iter().zip(entries) {
            let shown = entry != CodexEntry::Hidden;
            assert_eq!(shown, fusion == Fusion::Bastille, "{fusion:?}");
        }
    }

    #[test]
    fn the_count_reads_discoveries_over_the_whole_catalog() {
        let mut profile = Profile::default();
        assert_eq!(codex_count(&profile), format!("0/{}", Fusion::ALL.len()));
        profile.discover(Fusion::Cathedral);
        profile.discover(Fusion::MartyrLegion);
        assert_eq!(codex_count(&profile), format!("2/{}", Fusion::ALL.len()));
    }

    #[test]
    fn fusions_from_an_old_profile_file_show_as_discovered() {
        let old = "runs_played=7\ndiscovered_fusions=cathedral,kings_treasure\n";
        let entries = codex_entries(&parse(old), &Balance::default());
        let discovered: Vec<Fusion> = entries
            .iter()
            .filter_map(|entry| match entry {
                CodexEntry::Discovered(page) => Some(page.fusion),
                CodexEntry::Hidden => None,
            })
            .collect();
        assert_eq!(discovered, [Fusion::Cathedral, Fusion::KingsTreasure]);
    }

    #[test]
    fn the_saved_profile_keeps_no_trace_of_the_codex_or_the_tab() {
        let saved = serialize(&Profile::default());
        assert!(!saved.contains("codex"));
        assert!(!saved.contains("tab"));
    }

    #[test]
    fn a_doctrine_in_the_codex_says_which_construction_it_belongs_to() {
        let mut profile = Profile::default();
        profile.discover(Fusion::Inferno);
        let page = codex_entries(&profile, &Balance::default())
            .into_iter()
            .find_map(|entry| match entry {
                CodexEntry::Discovered(page) => Some(page),
                CodexEntry::Hidden => None,
            });
        assert_eq!(
            page.unwrap().ingredients,
            "Arquearia com Fornalha + Incêndio"
        );
    }
}
