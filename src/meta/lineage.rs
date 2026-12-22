use bevy::prelude::*;

use crate::buildings::{Building, BuildingKind};
use crate::cards::CardId;
use crate::cards::seals::PriceShare;
use crate::core::balance::Balance;
use crate::meta::house_rules::RuleVariant;
use crate::meta::loadout::RunLoadout;
use crate::meta::profile::Profile;
use crate::rounds::RunPhase;
use crate::units::combat::Health;

pub struct LineagePlugin;

impl Plugin for LineagePlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<ChooseLineage>()
            .add_systems(OnEnter(RunPhase::Council), recall_last_lineage)
            .add_systems(
                PreUpdate,
                choose_lineage.run_if(on_message::<ChooseLineage>),
            )
            .add_systems(OnEnter(RunPhase::Spoils), restore_faithful_castle)
            .add_systems(
                PostUpdate,
                record_unlocked_lineages.run_if(resource_changed::<Profile>),
            );
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Lineage {
    #[default]
    Iron,
    Bow,
    Coin,
    Faith,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineageUnlock {
    Always,
    ReachRound(u32),
    Victories(u32),
    WinCrest(u8),
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChooseLineage(pub Lineage);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LineageBalance {
    pub iron_melee_health: f32,
    pub bow_archer_range: f32,
    pub coin_interest_cap_bonus: u32,
    pub coin_troop_damage_penalty: f32,
    pub faith_monk_heal: f32,
    pub faith_castle_recovery: f32,
    pub iron_melee_price: PriceShare,
    pub iron_ranged_price: PriceShare,
    pub bow_tower_range: f32,
    pub coin_bounty_multiplier: u32,
    pub faith_monk_heal_penalty: f32,
    pub faith_innate_aegis: u32,
}

impl Default for LineageBalance {
    fn default() -> Self {
        Self {
            iron_melee_health: 0.2,
            bow_archer_range: 0.2,
            coin_interest_cap_bonus: 5,
            coin_troop_damage_penalty: 0.15,
            faith_monk_heal: 0.5,
            faith_castle_recovery: 0.15,
            iron_melee_price: PriceShare { parts: 1, whole: 2 },
            iron_ranged_price: PriceShare { parts: 2, whole: 1 },
            bow_tower_range: 0.2,
            coin_bounty_multiplier: 2,
            faith_monk_heal_penalty: 0.25,
            faith_innate_aegis: 1,
        }
    }
}

impl Lineage {
    pub const ALL: [Self; 4] = [Self::Iron, Self::Bow, Self::Coin, Self::Faith];

    pub fn name(self) -> &'static str {
        match self {
            Self::Iron => "Casa do Ferro",
            Self::Bow => "Casa do Arco",
            Self::Coin => "Casa da Moeda",
            Self::Faith => "Casa da Fé",
        }
    }

    pub fn exclusive_card(self) -> CardId {
        match self {
            Self::Iron => CardId::LivingWall,
            Self::Bow => CardId::EagleEye,
            Self::Coin => CardId::Allowance,
            Self::Faith => CardId::Procession,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Iron => "iron",
            Self::Bow => "bow",
            Self::Coin => "coin",
            Self::Faith => "faith",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|lineage| lineage.key() == key)
    }

    pub fn unlock(self) -> LineageUnlock {
        match self {
            Self::Iron => LineageUnlock::Always,
            Self::Bow => LineageUnlock::ReachRound(8),
            Self::Coin => LineageUnlock::Victories(1),
            Self::Faith => LineageUnlock::WinCrest(2),
        }
    }
}

impl LineageUnlock {
    pub fn met_by(self, profile: &Profile) -> bool {
        match self {
            Self::Always => true,
            Self::ReachRound(round) => profile.best_round >= round,
            Self::Victories(count) => profile.victories >= count,
            Self::WinCrest(crest) => won_crest(profile, crest),
        }
    }

    pub fn describe(self) -> String {
        match self {
            Self::Always => "Liberada desde o início.".to_string(),
            Self::ReachRound(round) => format!("Chegue ao dia {round}."),
            Self::Victories(1) => "Vença uma run.".to_string(),
            Self::Victories(count) => format!("Vença {count} runs."),
            Self::WinCrest(crest) => format!("Vença no Brasão {}.", crest_numeral(crest)),
        }
    }
}

pub fn crest_numeral(crest: u8) -> &'static str {
    ["0", "I", "II", "III", "IV", "V"]
        .get(crest as usize)
        .copied()
        .unwrap_or("?")
}

pub fn won_crest(profile: &Profile, crest: u8) -> bool {
    profile
        .best_crest_won
        .is_some_and(|best| best >= u32::from(crest))
}

pub fn is_unlocked(lineage: Lineage, profile: &Profile) -> bool {
    profile.unlocked_lineages.contains(&lineage) || lineage.unlock().met_by(profile)
}

pub fn earned_lineages(profile: &Profile) -> Vec<Lineage> {
    Lineage::ALL
        .into_iter()
        .filter(|lineage| lineage.unlock() != LineageUnlock::Always)
        .filter(|lineage| is_unlocked(*lineage, profile))
        .collect()
}

pub fn remembered_lineage(profile: &Profile) -> Lineage {
    if is_unlocked(profile.last_lineage, profile) {
        profile.last_lineage
    } else {
        Lineage::default()
    }
}

pub fn recovered(health: Health, fraction: f32) -> Health {
    if health.is_dead() || fraction <= 0.0 {
        return health;
    }
    Health {
        current: (health.current + health.max * fraction).min(health.max),
        max: health.max,
    }
}

fn recall_last_lineage(profile: Res<Profile>, mut loadout: ResMut<RunLoadout>) {
    let lineage = remembered_lineage(&profile);
    if loadout.lineage != lineage {
        loadout.lineage = lineage;
    }
}

pub fn choose_lineage(
    mut choices: MessageReader<ChooseLineage>,
    phase: Res<State<RunPhase>>,
    mut profile: ResMut<Profile>,
    mut loadout: ResMut<RunLoadout>,
) {
    for ChooseLineage(lineage) in choices.read() {
        if *phase.get() != RunPhase::Council || !is_unlocked(*lineage, &profile) {
            continue;
        }
        if loadout.lineage != *lineage {
            loadout.lineage = *lineage;
            loadout.variant = RuleVariant::Original;
        }
        if profile.last_lineage != *lineage {
            profile.last_lineage = *lineage;
        }
    }
}

fn restore_faithful_castle(
    balance: Res<Balance>,
    loadout: Res<RunLoadout>,
    mut buildings: Query<(&Building, &mut Health)>,
) {
    let fraction = loadout.rule().castle_recovery(&balance.lineages);
    for (building, mut health) in &mut buildings {
        if building.kind == BuildingKind::Castle {
            *health = recovered(*health, fraction);
        }
    }
}

fn record_unlocked_lineages(mut profile: ResMut<Profile>) {
    let earned = earned_lineages(&profile);
    if profile.unlocked_lineages != earned {
        profile.unlocked_lineages = earned;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::influence::UpgradeBoost;
    use crate::board::squads::SquadMember;
    use crate::board::{Board, ConstructionKind};
    use crate::core::sim::Sim;
    use crate::economy::Treasury;
    use crate::rounds::{RoundState, StartBattle};
    use crate::units::UnitKind;

    fn profile(best_round: u32, victories: u32, crest: u8) -> Profile {
        Profile {
            best_round,
            victories,
            best_crest_won: (crest > 0).then_some(u32::from(crest)),
            ..Profile::default()
        }
    }

    #[test]
    fn only_the_house_of_iron_starts_unlocked() {
        let rookie = Profile::default();
        let unlocked: Vec<Lineage> = Lineage::ALL
            .into_iter()
            .filter(|lineage| is_unlocked(*lineage, &rookie))
            .collect();
        assert_eq!(unlocked, [Lineage::Iron]);
        assert!(earned_lineages(&rookie).is_empty());
    }

    #[test]
    fn milestones_unlock_each_house() {
        assert!(!is_unlocked(Lineage::Bow, &profile(7, 0, 0)));
        assert!(is_unlocked(Lineage::Bow, &profile(8, 0, 0)));
        assert!(!is_unlocked(Lineage::Coin, &profile(15, 0, 0)));
        assert!(is_unlocked(Lineage::Coin, &profile(15, 1, 0)));
        assert!(!is_unlocked(Lineage::Faith, &profile(15, 4, 1)));
        assert!(is_unlocked(Lineage::Faith, &profile(15, 4, 2)));
        assert_eq!(
            earned_lineages(&profile(15, 1, 2)),
            [Lineage::Bow, Lineage::Coin, Lineage::Faith]
        );
    }

    #[test]
    fn a_house_saved_as_unlocked_stays_unlocked() {
        let saved = Profile {
            unlocked_lineages: vec![Lineage::Faith],
            ..Profile::default()
        };
        assert!(is_unlocked(Lineage::Faith, &saved));
        assert!(!is_unlocked(Lineage::Bow, &saved));
    }

    #[test]
    fn locked_last_house_falls_back_to_iron() {
        let mut veteran = profile(9, 0, 0);
        veteran.last_lineage = Lineage::Bow;
        assert_eq!(remembered_lineage(&veteran), Lineage::Bow);
        veteran.last_lineage = Lineage::Faith;
        assert_eq!(remembered_lineage(&veteran), Lineage::Iron);
    }

    #[test]
    fn keys_round_trip_and_conditions_read_well() {
        for lineage in Lineage::ALL {
            assert_eq!(Lineage::from_key(lineage.key()), Some(lineage));
        }
        assert_eq!(Lineage::from_key("bogus"), None);
        assert_eq!(Lineage::Bow.unlock().describe(), "Chegue ao dia 8.");
        assert_eq!(Lineage::Coin.unlock().describe(), "Vença uma run.");
        assert_eq!(Lineage::Faith.unlock().describe(), "Vença no Brasão II.");
    }

    #[test]
    fn recovery_heals_a_fraction_of_max_without_raising_the_dead() {
        let wounded = Health {
            current: 500.0,
            max: 2000.0,
        };
        assert_eq!(recovered(wounded, 0.15).current, 800.0);
        assert_eq!(recovered(Health::full(2000.0), 0.15).current, 2000.0);
        let dead = Health {
            current: 0.0,
            max: 2000.0,
        };
        assert_eq!(recovered(dead, 0.15), dead);
        assert_eq!(recovered(wounded, 0.0), wounded);
    }

    fn run_with(lineage: Lineage, profile: Profile) -> Sim {
        let mut sim = Sim::at_council();
        sim.world_mut().insert_resource(profile);
        sim.step();
        sim.world_mut().write_message(ChooseLineage(lineage));
        sim.step();
        assert_eq!(sim.resource::<RunLoadout>().lineage, lineage);
        sim.begin_run();
        sim
    }

    fn fielded_boosts(sim: &mut Sim) -> Vec<(UnitKind, UpgradeBoost, Health)> {
        sim.world_mut().write_message(StartBattle);
        sim.run_secs(0.2);
        sim.world_mut()
            .query_filtered::<(&UnitKind, &UpgradeBoost, &Health), With<SquadMember>>()
            .iter(sim.world())
            .map(|(kind, boost, health)| (*kind, *boost, *health))
            .collect()
    }

    fn starting_construction(sim: &Sim) -> ConstructionKind {
        let board = sim.resource::<Board>();
        let (_, construction) = board.constructions().next().unwrap();
        assert_eq!(board.constructions().count(), 1);
        construction.kind
    }

    #[test]
    fn locked_house_cannot_be_chosen() {
        let mut sim = Sim::at_council();
        sim.step();
        sim.world_mut().write_message(ChooseLineage(Lineage::Faith));
        sim.step();
        assert_eq!(sim.resource::<RunLoadout>().lineage, Lineage::Iron);
        assert_eq!(sim.resource::<Profile>().last_lineage, Lineage::Iron);
    }

    #[test]
    fn house_of_iron_starts_with_barracks_and_tougher_warriors() {
        let mut sim = run_with(Lineage::Iron, Profile::default());
        assert_eq!(starting_construction(&sim), ConstructionKind::Barracks);
        let balance = sim.resource::<Balance>();
        let troops = fielded_boosts(&mut sim);
        assert!(!troops.is_empty());
        for (kind, _, health) in troops {
            assert_eq!(kind, UnitKind::Warrior);
            let expected =
                balance.warrior_combat.max_health * (1.0 + balance.lineages.iron_melee_health);
            assert!((health.max - expected).abs() < 1e-3);
        }
    }

    #[test]
    fn house_of_the_bow_starts_with_archery_and_longer_range() {
        let mut sim = run_with(Lineage::Bow, profile(8, 0, 0));
        assert_eq!(starting_construction(&sim), ConstructionKind::Archery);
        let range = sim.resource::<Balance>().lineages.bow_archer_range;
        let troops = fielded_boosts(&mut sim);
        assert!(!troops.is_empty());
        for (kind, boost, _) in troops {
            assert_eq!(kind, UnitKind::Archer);
            assert_eq!(boost.range, range);
        }
        assert_eq!(sim.resource::<Profile>().last_lineage, Lineage::Bow);
    }

    #[test]
    fn house_of_coin_earns_more_interest_with_weaker_troops() {
        let mut sim = run_with(Lineage::Coin, profile(15, 1, 0));
        assert_eq!(starting_construction(&sim), ConstructionKind::Barracks);
        let balance = sim.resource::<Balance>();
        let troops = fielded_boosts(&mut sim);
        assert!(!troops.is_empty());
        for (_, boost, _) in &troops {
            assert_eq!(boost.damage, -balance.lineages.coin_troop_damage_penalty);
        }
        sim.world_mut().resource_mut::<Treasury>().gold = 200;
        let before = sim.resource::<Treasury>().gold;
        sim.world_mut()
            .resource_mut::<NextState<RunPhase>>()
            .set(RunPhase::Spoils);
        sim.step();
        let gold = sim.world().resource::<crate::economy::bounty::RoundGold>();
        let cap = balance.rounds.interest_base_cap
            + balance.rounds.interest_cap_per_round
            + balance.lineages.coin_interest_cap_bonus;
        assert_eq!(gold.interest, cap);
        assert!(sim.resource::<Treasury>().gold >= before + cap);
    }

    #[test]
    fn house_of_faith_starts_with_monastery_and_mends_the_castle_in_spoils() {
        let mut sim = run_with(Lineage::Faith, profile(15, 3, 2));
        assert_eq!(starting_construction(&sim), ConstructionKind::Monastery);
        let balance = sim.resource::<Balance>();
        let troops = fielded_boosts(&mut sim);
        assert!(!troops.is_empty());
        for (kind, boost, _) in troops {
            assert_eq!(kind, UnitKind::Monk);
            assert_eq!(boost.heal, balance.lineages.faith_monk_heal);
        }
        let castle = sim
            .world_mut()
            .query::<(Entity, &Building)>()
            .iter(sim.world())
            .find(|(_, building)| building.kind == BuildingKind::Castle)
            .map(|(entity, _)| entity)
            .unwrap();
        let max = balance.castle.max_health;
        sim.edit::<Health>(castle, |health| health.current = max * 0.5);
        sim.world_mut()
            .resource_mut::<NextState<RunPhase>>()
            .set(RunPhase::Spoils);
        sim.step();
        let health = *sim.world().get::<Health>(castle).unwrap();
        let expected = max * (0.5 + balance.lineages.faith_castle_recovery);
        assert!((health.current - expected).abs() < 1e-3);
    }

    #[test]
    fn end_of_run_saves_the_unlocked_houses() {
        let mut sim = Sim::new_run();
        sim.step();
        sim.world_mut().resource_mut::<RoundState>().round = 15;
        sim.world_mut()
            .write_message(crate::rounds::reign::VictoryWon);
        sim.world_mut()
            .resource_mut::<NextState<RunPhase>>()
            .set(RunPhase::Retired);
        sim.step();
        assert_eq!(
            sim.resource::<Profile>().unlocked_lineages,
            [Lineage::Bow, Lineage::Coin]
        );
    }
}
