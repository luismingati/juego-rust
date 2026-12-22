use bevy::prelude::*;

use crate::cards::fusions::Fusion;
use crate::meta::feats::{Feat, Feats, RunFeats};
use crate::meta::lineage::Lineage;
use crate::meta::loadout::RunLoadout;
use crate::meta::mastery::{HouseWins, reached_milestone};
use crate::meta::relics::RelicId;
use crate::meta::trials::{Trial, TrialMarks};
use crate::meta::victory_news::VictoryNews;
use crate::rounds::reign::VictoryWon;
use crate::rounds::{RoundState, RunPhase};

pub const PROFILE_VERSION: u32 = 1;
const HOUSE_WINS_PREFIX: &str = "house_wins_";
const TRIAL_CREST_PREFIX: &str = "trial_crest_";

pub struct ProfilePlugin;

impl Plugin for ProfilePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Profile>()
            .init_resource::<VictoryNews>()
            .add_systems(Update, record_victory.run_if(on_message::<VictoryWon>))
            .add_systems(OnEnter(RunPhase::Retired), record_run_end)
            .add_systems(OnEnter(RunPhase::Defeat), record_run_end);
    }
}

#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct Profile {
    pub runs_played: u32,
    pub victories: u32,
    pub best_round: u32,
    pub relics: Vec<RelicId>,
    pub equipped_relics: Vec<RelicId>,
    pub best_crest_won: Option<u32>,
    pub last_crest: u32,
    pub unlocked_lineages: Vec<Lineage>,
    pub last_lineage: Lineage,
    pub discovered_fusions: Vec<Fusion>,
    pub feats: Feats,
    pub house_wins: HouseWins,
    pub trial_marks: TrialMarks,
}

impl Profile {
    pub fn record_run_end(&mut self, round: u32, feats: Feats) {
        self.runs_played += 1;
        self.best_round = self.best_round.max(round);
        self.feats.outdo(feats);
    }

    pub fn record_victory(
        &mut self,
        lineage: Lineage,
        trial: Option<Trial>,
        crest: u32,
    ) -> VictoryNews {
        self.victories += 1;
        self.house_wins.add(lineage);
        let already_crowned = self.trial_marks.complete();
        let mark = trial
            .filter(|trial| self.trial_marks.raise(*trial, crest))
            .map(|trial| (trial, crest));
        VictoryNews {
            milestone: reached_milestone(self.house_wins.of(lineage))
                .map(|milestone| (lineage, milestone)),
            mark,
            title: self.trial_marks.complete() && !already_crowned,
        }
    }

    pub fn owns(&self, relic: RelicId) -> bool {
        self.relics.contains(&relic)
    }

    pub fn gain_relic(&mut self, relic: RelicId) {
        if !self.owns(relic) {
            self.relics.push(relic);
        }
    }

    pub fn discovered(&self, fusion: Fusion) -> bool {
        self.discovered_fusions.contains(&fusion)
    }

    pub fn discover(&mut self, fusion: Fusion) {
        if !self.discovered(fusion) {
            self.discovered_fusions.push(fusion);
        }
    }

    pub fn record_crest_victory(&mut self, crest: u32) {
        self.best_crest_won = Some(self.best_crest_won.map_or(crest, |best| best.max(crest)));
    }
}

pub fn record_label(best_round: u32) -> String {
    match best_round {
        0 => "nenhum".to_string(),
        round => format!("Dia {round}"),
    }
}

pub fn parse(text: &str) -> Profile {
    let entries: Vec<(&str, &str)> = text
        .lines()
        .filter_map(|line| line.split_once('='))
        .map(|(key, value)| (key.trim(), value.trim()))
        .collect();
    let known_version = entries
        .iter()
        .filter(|(key, _)| *key == "version")
        .all(|(_, value)| value.parse() == Ok(PROFILE_VERSION));
    if !known_version {
        return Profile::default();
    }
    let mut profile = Profile::default();
    for (key, value) in entries {
        read_entry(&mut profile, key, value);
    }
    profile
}

fn read_entry(profile: &mut Profile, key: &str, value: &str) {
    let relics = match key {
        "relics" => Some(&mut profile.relics),
        "equipped_relics" => Some(&mut profile.equipped_relics),
        _ => None,
    };
    if let Some(relics) = relics {
        *relics = parse_relics(value);
        return;
    }
    if key == "best_crest_won" {
        profile.best_crest_won = value.parse().ok().or(profile.best_crest_won);
        return;
    }
    match key {
        "unlocked_lineages" => profile.unlocked_lineages = parse_lineages(value),
        "discovered_fusions" => profile.discovered_fusions = parse_fusions(value),
        "last_lineage" => {
            if let Some(lineage) = Lineage::from_key(value) {
                profile.last_lineage = lineage;
            }
        }
        _ => read_counter(profile, key, value),
    }
}

fn read_number<T: std::str::FromStr>(field: &mut T, value: &str) {
    if let Ok(number) = value.parse() {
        *field = number;
    }
}

fn parse_lineages(value: &str) -> Vec<Lineage> {
    value
        .split(',')
        .filter_map(|key| Lineage::from_key(key.trim()))
        .collect()
}

fn parse_fusions(value: &str) -> Vec<Fusion> {
    let mut fusions = Vec::new();
    for fusion in value
        .split(',')
        .filter_map(|key| Fusion::from_key(key.trim()))
    {
        if !fusions.contains(&fusion) {
            fusions.push(fusion);
        }
    }
    fusions
}

fn fusion_list(fusions: &[Fusion]) -> String {
    fusions
        .iter()
        .map(|fusion| fusion.key())
        .collect::<Vec<_>>()
        .join(",")
}

fn read_counter(profile: &mut Profile, key: &str, value: &str) {
    if let Some(feat) = Feat::ALL.into_iter().find(|feat| feat.key() == key) {
        read_number(profile.feats.value_mut(feat), value);
        return;
    }
    if let Some(house) = key.strip_prefix(HOUSE_WINS_PREFIX) {
        if let Some(lineage) = Lineage::from_key(house) {
            read_number(profile.house_wins.of_mut(lineage), value);
        }
        return;
    }
    if let Some(trial) = key.strip_prefix(TRIAL_CREST_PREFIX) {
        if let (Some(trial), Ok(crest)) = (Trial::from_key(trial), value.parse()) {
            profile.trial_marks.raise(trial, crest);
        }
        return;
    }
    let field = match key {
        "runs_played" => &mut profile.runs_played,
        "victories" => &mut profile.victories,
        "best_round" => &mut profile.best_round,
        "last_crest" => &mut profile.last_crest,
        _ => return,
    };
    read_number(field, value);
}

fn parse_relics(value: &str) -> Vec<RelicId> {
    let mut relics = Vec::new();
    for relic in value
        .split(',')
        .filter_map(|key| RelicId::from_key(key.trim()))
    {
        if !relics.contains(&relic) {
            relics.push(relic);
        }
    }
    relics
}

fn relic_list(relics: &[RelicId]) -> String {
    relics
        .iter()
        .map(|relic| relic.key())
        .collect::<Vec<_>>()
        .join(",")
}

pub fn serialize(profile: &Profile) -> String {
    let entries = [
        ("version", PROFILE_VERSION.to_string()),
        ("runs_played", profile.runs_played.to_string()),
        ("victories", profile.victories.to_string()),
        ("best_round", profile.best_round.to_string()),
        ("relics", relic_list(&profile.relics)),
        ("equipped_relics", relic_list(&profile.equipped_relics)),
        ("last_crest", profile.last_crest.to_string()),
        (
            "unlocked_lineages",
            lineage_list(&profile.unlocked_lineages),
        ),
        ("last_lineage", profile.last_lineage.key().to_string()),
        (
            "discovered_fusions",
            fusion_list(&profile.discovered_fusions),
        ),
    ];
    let crest = profile
        .best_crest_won
        .map(|crest| ("best_crest_won", crest.to_string()));
    let feats = Feat::ALL.map(|feat| (feat.key(), profile.feats.value(feat).to_string()));
    let wins = Lineage::ALL.map(|lineage| {
        let key = format!("{HOUSE_WINS_PREFIX}{}", lineage.key());
        (key, profile.house_wins.of(lineage).to_string())
    });
    let marks = profile.trial_marks.iter().map(|(trial, crest)| {
        let key = format!("{TRIAL_CREST_PREFIX}{}", trial.key());
        (key, crest.to_string())
    });
    entries
        .into_iter()
        .chain(feats)
        .chain(crest)
        .map(|(key, value)| (key.to_string(), value))
        .chain(wins)
        .chain(marks)
        .map(|(key, value)| format!("{key}={value}\n"))
        .collect()
}

fn lineage_list(lineages: &[Lineage]) -> String {
    lineages
        .iter()
        .map(|lineage| lineage.key())
        .collect::<Vec<_>>()
        .join(",")
}

fn record_victory(
    loadout: Res<RunLoadout>,
    mut profile: ResMut<Profile>,
    mut news: ResMut<VictoryNews>,
) {
    *news = profile.record_victory(loadout.lineage, loadout.trial, loadout.crest);
}

pub fn record_run_end(round: Res<RoundState>, feats: Res<RunFeats>, mut profile: ResMut<Profile>) {
    profile.record_run_end(round.round, feats.0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::buildings::{Building, BuildingKind};
    use crate::cards::fusions::Fusion;
    use crate::core::sim::Sim;
    use crate::meta::codex::codex_count;
    use crate::units::combat::Health;

    fn veteran() -> Profile {
        let mut house_wins = HouseWins::default();
        house_wins.add(Lineage::Coin);
        let mut trial_marks = TrialMarks::default();
        trial_marks.raise(Trial::Inflation, 0);
        trial_marks.raise(Trial::GlassRealm, 2);
        Profile {
            runs_played: 12,
            victories: 3,
            best_round: 15,
            relics: vec![RelicId::Mill, RelicId::OldVault],
            equipped_relics: vec![RelicId::OldVault],
            best_crest_won: Some(2),
            last_crest: 3,
            unlocked_lineages: vec![Lineage::Bow, Lineage::Coin],
            last_lineage: Lineage::Coin,
            discovered_fusions: vec![Fusion::MartyrLegion, Fusion::Cathedral],
            feats: Feats::new(870, 12, 240),
            house_wins,
            trial_marks,
        }
    }

    #[test]
    fn serialized_profile_parses_back_to_itself() {
        assert_eq!(parse(&serialize(&veteran())), veteran());
        assert_eq!(parse(&serialize(&Profile::default())), Profile::default());
    }

    #[test]
    fn a_profile_from_before_the_feats_opens_with_them_at_zero() {
        let old: String = serialize(&veteran())
            .lines()
            .filter(|line| !Feat::ALL.iter().any(|feat| line.starts_with(feat.key())))
            .map(|line| format!("{line}\n"))
            .collect();
        assert!(old.starts_with("version=1\n"));
        assert_eq!(
            parse(&old),
            Profile {
                feats: Feats::default(),
                ..veteran()
            }
        );
        let text = format!("{old}strongest_hit=muito\nlongest_chain=7\n");
        assert_eq!(parse(&text).feats, Feats::new(0, 7, 0));
    }

    #[test]
    fn a_profile_from_before_the_mastery_opens_with_every_house_at_zero() {
        let old: String = serialize(&veteran())
            .lines()
            .filter(|line| !line.starts_with("house_wins_") && !line.starts_with("trial_crest_"))
            .map(|line| format!("{line}\n"))
            .collect();
        assert_eq!(
            parse(&old),
            Profile {
                house_wins: HouseWins::default(),
                trial_marks: TrialMarks::default(),
                ..veteran()
            }
        );
        let text = format!(
            "{old}house_wins_faith=2\nhouse_wins_lixo=9\ntrial_crest_lawless=4\ntrial_crest_lixo=1\ntrial_crest_inflation=x\n"
        );
        let profile = parse(&text);
        assert_eq!(
            Lineage::ALL.map(|lineage| profile.house_wins.of(lineage)),
            [0, 0, 0, 2]
        );
        assert_eq!(
            profile.trial_marks.iter().collect::<Vec<_>>(),
            [(Trial::Lawless, 4)]
        );
    }

    #[test]
    fn empty_file_becomes_the_default_profile() {
        assert_eq!(parse(""), Profile::default());
        assert_eq!(parse("\n\n   \n"), Profile::default());
    }

    #[test]
    fn invalid_lines_are_ignored_and_the_rest_is_kept() {
        let text = "version=1\nruns_played=oito\nlixo sem igual\nvictories=2\nunknown=7\n best_round = 9 \n";
        let profile = parse(text);
        assert_eq!(
            profile,
            Profile {
                runs_played: 0,
                victories: 2,
                best_round: 9,
                ..Profile::default()
            }
        );
    }

    #[test]
    fn relic_lists_skip_unknown_and_repeated_relics() {
        let profile = parse("relics=mill, lixo,mill,old_vault\nequipped_relics=\n");
        assert_eq!(profile.relics, vec![RelicId::Mill, RelicId::OldVault]);
        assert!(profile.equipped_relics.is_empty());
        let mut gained = profile.clone();
        gained.gain_relic(RelicId::Mill);
        gained.gain_relic(RelicId::ScoutMap);
        assert_eq!(
            gained.relics,
            vec![RelicId::Mill, RelicId::OldVault, RelicId::ScoutMap]
        );
    }

    #[test]
    fn lineage_entries_skip_unknown_houses() {
        let profile = parse("unlocked_lineages=bow, lixo,faith\nlast_lineage=nada\n");
        assert_eq!(profile.unlocked_lineages, [Lineage::Bow, Lineage::Faith]);
        assert_eq!(profile.last_lineage, Lineage::Iron);
        assert_eq!(parse("unlocked_lineages=\n").unlocked_lineages, []);
    }

    #[test]
    fn discovered_fusions_skip_unknown_and_repeated_keys() {
        let profile = parse("discovered_fusions=eternal_rain, lixo,eternal_rain,kings_treasure\n");
        assert_eq!(
            profile.discovered_fusions,
            [Fusion::EternalRain, Fusion::KingsTreasure]
        );
        assert!(profile.discovered(Fusion::EternalRain));
        assert!(!profile.discovered(Fusion::MartyrLegion));
    }

    #[test]
    fn the_new_fusions_are_saved_and_read_by_their_keys() {
        let line = "discovered_fusions=horizon_spears,bastille,war_drums,citadel,holy_bulwark\n";
        let discovered = [
            Fusion::HorizonSpears,
            Fusion::Bastille,
            Fusion::WarDrums,
            Fusion::Citadel,
            Fusion::HolyBulwark,
        ];
        let profile = parse(line);
        assert_eq!(profile.discovered_fusions, discovered);
        assert!(serialize(&profile).contains(line.trim_end()));
        assert_eq!(parse(&serialize(&profile)), profile);
    }

    #[test]
    fn a_profile_of_twelve_fusions_keeps_them_beside_the_newcomers() {
        let old = "version=1\ndiscovered_fusions=storm_eye,martyr_legion\n";
        let mut profile = parse(old);
        assert_eq!(codex_count(&profile), "2/17");
        profile.discover(Fusion::Renegades);
        profile.discover(Fusion::BrothersInArms);
        let read = parse(&serialize(&profile));
        assert_eq!(
            read.discovered_fusions,
            [
                Fusion::StormEye,
                Fusion::MartyrLegion,
                Fusion::Renegades,
                Fusion::BrothersInArms,
            ]
        );
        assert_eq!(codex_count(&read), "4/17");
    }

    #[test]
    fn an_old_profile_without_discoveries_is_still_read() {
        let old = "version=1\nruns_played=4\nvictories=1\nbest_round=9\nrelics=mill\n";
        let profile = parse(old);
        assert_eq!(profile.runs_played, 4);
        assert_eq!(profile.relics, [RelicId::Mill]);
        assert!(profile.discovered_fusions.is_empty());
    }

    #[test]
    fn discovering_a_fusion_twice_keeps_one_entry() {
        let mut profile = Profile::default();
        profile.discover(Fusion::IronFortress);
        profile.discover(Fusion::IronFortress);
        assert_eq!(profile.discovered_fusions, [Fusion::IronFortress]);
    }

    #[test]
    fn unknown_version_becomes_the_default_profile() {
        let text = serialize(&veteran()).replace("version=1", "version=99");
        assert_eq!(parse(&text), Profile::default());
        assert_eq!(parse("version=abc\nvictories=4\n"), Profile::default());
    }

    #[test]
    fn recording_a_run_counts_it_and_keeps_the_best_round() {
        let mut profile = veteran();
        profile.record_run_end(7, Feats::default());
        assert_eq!(profile.runs_played, 13);
        assert_eq!(profile.victories, 3);
        assert_eq!(profile.best_round, 15);
        let mut rookie = Profile::default();
        rookie.record_run_end(4, Feats::default());
        rookie.record_run_end(23, Feats::default());
        assert_eq!(record_label(rookie.best_round), "Dia 23");
        assert_eq!(record_label(0), "nenhum");
        assert_eq!(
            rookie,
            Profile {
                runs_played: 2,
                best_round: 23,
                ..Profile::default()
            }
        );
    }

    fn destroy_castle(sim: &mut Sim) {
        let castle = sim
            .world_mut()
            .query::<(Entity, &Building)>()
            .iter(sim.world())
            .find(|(_, building)| building.kind == BuildingKind::Castle)
            .map(|(entity, _)| entity)
            .unwrap();
        sim.edit::<Health>(castle, |health| health.current = 0.0);
        sim.run_secs(0.1);
    }

    #[test]
    fn defeat_records_the_run_in_the_profile() {
        let mut sim = Sim::new_run();
        sim.step();
        sim.world_mut().resource_mut::<RoundState>().round = 6;
        destroy_castle(&mut sim);
        assert_eq!(
            *sim.world().resource::<State<RunPhase>>().get(),
            RunPhase::Defeat
        );
        assert_eq!(
            sim.resource::<Profile>(),
            Profile {
                runs_played: 1,
                victories: 0,
                best_round: 6,
                ..Profile::default()
            }
        );
    }

    #[test]
    fn profile_survives_the_restart_back_to_the_council() {
        let mut sim = Sim::new_run();
        sim.step();
        destroy_castle(&mut sim);
        sim.world_mut()
            .write_message(crate::rounds::restart::RestartRun);
        sim.step();
        sim.step();
        assert_eq!(
            *sim.world().resource::<State<RunPhase>>().get(),
            RunPhase::Council
        );
        assert_eq!(sim.resource::<Profile>().runs_played, 1);
    }
}
