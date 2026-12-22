use bevy::prelude::*;

use crate::board::influence::UpgradeBoost;
use crate::board::{ConstructionKind, Squad};
use crate::core::text::percent;
use crate::meta::lineage::{Lineage, LineageBalance};
use crate::meta::loadout::RunLoadout;
use crate::meta::mastery::unlocks_alternative;
use crate::meta::profile::Profile;
use crate::rounds::RunPhase;
use crate::units::UnitKind;

pub struct HouseRulesPlugin;

impl Plugin for HouseRulesPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<ChooseRuleVariant>()
            .add_systems(OnEnter(RunPhase::Council), restore_original_rule)
            .add_systems(
                PreUpdate,
                choose_rule_variant
                    .after(crate::meta::lineage::choose_lineage)
                    .run_if(on_message::<ChooseRuleVariant>),
            );
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RuleVariant {
    #[default]
    Original,
    Alternative,
}

impl RuleVariant {
    pub const ALL: [Self; 2] = [Self::Original, Self::Alternative];

    pub fn name(self) -> &'static str {
        match self {
            Self::Original => "Original",
            Self::Alternative => "Alternativa",
        }
    }
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChooseRuleVariant(pub RuleVariant);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct HouseRule {
    pub lineage: Lineage,
    pub variant: RuleVariant,
}

impl HouseRule {
    pub fn original(lineage: Lineage) -> Self {
        Self {
            lineage,
            variant: RuleVariant::Original,
        }
    }

    pub fn alternative(lineage: Lineage) -> Self {
        Self {
            lineage,
            variant: RuleVariant::Alternative,
        }
    }

    pub fn label(self) -> String {
        match self.variant {
            RuleVariant::Original => self.lineage.name().to_string(),
            RuleVariant::Alternative => format!("{} (alternativa)", self.lineage.name()),
        }
    }

    pub fn is(self, lineage: Lineage, variant: RuleVariant) -> bool {
        self == Self { lineage, variant }
    }

    pub fn without_interest(self) -> bool {
        self.is(Lineage::Coin, RuleVariant::Alternative)
    }

    pub fn bounty_multiplier(self, balance: &LineageBalance) -> u32 {
        if self.is(Lineage::Coin, RuleVariant::Alternative) {
            balance.coin_bounty_multiplier
        } else {
            1
        }
    }

    pub fn starting_construction(self) -> ConstructionKind {
        match (self.lineage, self.variant) {
            (Lineage::Iron | Lineage::Coin, _) => ConstructionKind::Barracks,
            (Lineage::Bow, RuleVariant::Original) => ConstructionKind::Archery,
            (Lineage::Bow, RuleVariant::Alternative) => ConstructionKind::Tower,
            (Lineage::Faith, _) => ConstructionKind::Monastery,
        }
    }

    pub fn describe(self, balance: &LineageBalance) -> String {
        match self.variant {
            RuleVariant::Original => original_rule(self.lineage, balance),
            RuleVariant::Alternative => alternative_rule(self.lineage, balance),
        }
    }

    pub fn troop_boost(self, kind: UnitKind, balance: &LineageBalance) -> UpgradeBoost {
        use RuleVariant::{Alternative, Original};
        match (self.lineage, self.variant, kind) {
            (Lineage::Iron, Original, UnitKind::Warrior | UnitKind::Lancer) => UpgradeBoost {
                health: balance.iron_melee_health,
                ..default()
            },
            (Lineage::Bow, Original, UnitKind::Archer) => UpgradeBoost {
                range: balance.bow_archer_range,
                ..default()
            },
            (Lineage::Coin, Original, _) => UpgradeBoost {
                damage: -balance.coin_troop_damage_penalty,
                ..default()
            },
            (Lineage::Faith, Original, UnitKind::Monk) => UpgradeBoost {
                heal: balance.faith_monk_heal,
                ..default()
            },
            (Lineage::Faith, Alternative, UnitKind::Monk) => UpgradeBoost {
                heal: -balance.faith_monk_heal_penalty,
                ..default()
            },
            _ => UpgradeBoost::default(),
        }
    }

    pub fn construction_boost(
        self,
        kind: ConstructionKind,
        balance: &LineageBalance,
    ) -> UpgradeBoost {
        if kind == ConstructionKind::Tower && self.is(Lineage::Bow, RuleVariant::Alternative) {
            return UpgradeBoost {
                range: balance.bow_tower_range,
                ..default()
            };
        }
        UpgradeBoost::default()
    }

    pub fn innate_aegis(self, balance: &LineageBalance) -> u32 {
        if self.is(Lineage::Faith, RuleVariant::Alternative) {
            balance.faith_innate_aegis
        } else {
            0
        }
    }

    pub fn interest_cap_bonus(self, balance: &LineageBalance) -> u32 {
        if self.is(Lineage::Coin, RuleVariant::Original) {
            balance.coin_interest_cap_bonus
        } else {
            0
        }
    }

    pub fn castle_recovery(self, balance: &LineageBalance) -> f32 {
        if self.is(Lineage::Faith, RuleVariant::Original) {
            balance.faith_castle_recovery
        } else {
            0.0
        }
    }
}

fn original_rule(lineage: Lineage, balance: &LineageBalance) -> String {
    match lineage {
        Lineage::Iron => format!(
            "Guerreiros e lanceiros com +{}% de vida.",
            percent(balance.iron_melee_health)
        ),
        Lineage::Bow => format!(
            "Arqueiros com +{}% de alcance.",
            percent(balance.bow_archer_range)
        ),
        Lineage::Coin => format!(
            "Teto de Juros +{}; tropas com -{}% de dano.",
            balance.coin_interest_cap_bonus,
            percent(balance.coin_troop_damage_penalty)
        ),
        Lineage::Faith => format!(
            "Monges curam +{}%; o castelo recupera {}% da vida no Espólio.",
            percent(balance.faith_monk_heal),
            percent(balance.faith_castle_recovery)
        ),
    }
}

fn alternative_rule(lineage: Lineage, balance: &LineageBalance) -> String {
    match lineage {
        Lineage::Iron => format!(
            "Quartel e Lançaria custam {}% do preço; Arquearia e Monastério, {}%.",
            percent(balance.iron_melee_price.factor()),
            percent(balance.iron_ranged_price.factor())
        ),
        Lineage::Bow => format!(
            "Começa com uma Torre; Torres com +{}% de alcance.",
            percent(balance.bow_tower_range)
        ),
        Lineage::Coin => format!(
            "Abates pagam {}× o ouro; não há Juros.",
            balance.coin_bounty_multiplier
        ),
        Lineage::Faith => format!(
            "A Égide vale desde o início: a cura que sobra vira Escudo. Monges curam {}% menos.",
            percent(balance.faith_monk_heal_penalty)
        ),
    }
}

pub fn ruled_squad(squad: Squad, rule: HouseRule, balance: &LineageBalance) -> Squad {
    Squad {
        boost: squad.boost.plus(rule.troop_boost(squad.kind, balance)),
        ..squad
    }
}

fn restore_original_rule(mut loadout: ResMut<RunLoadout>) {
    if loadout.variant != RuleVariant::Original {
        loadout.variant = RuleVariant::Original;
    }
}

fn choose_rule_variant(
    mut choices: MessageReader<ChooseRuleVariant>,
    phase: Res<State<RunPhase>>,
    profile: Res<Profile>,
    mut loadout: ResMut<RunLoadout>,
) {
    for ChooseRuleVariant(variant) in choices.read() {
        let allowed = *variant == RuleVariant::Original
            || unlocks_alternative(profile.house_wins.of(loadout.lineage));
        if *phase.get() == RunPhase::Council && allowed {
            loadout.variant = *variant;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::influence::{UpgradeKind, boosted_tower};
    use crate::board::refinements::{
        ChooseRefinement, Refinement, RefinementSlot, pending_refinement,
    };
    use crate::board::sheet::building_sheet;
    use crate::board::squads::SquadMember;
    use crate::board::{Board, Construction, Lot};
    use crate::buildings::tower::TowerGun;
    use crate::buildings::{Building, BuildingKind};
    use crate::cards::CardId;
    use crate::cards::decrees::{Decree, Decrees};
    use crate::cards::hand::Hand;
    use crate::cards::reserve::{PlayReserved, Reserve};
    use crate::core::balance::Balance;
    use crate::core::sim::Sim;
    use crate::economy::Treasury;
    use crate::economy::bounty::RoundGold;
    use crate::meta::lineage::ChooseLineage;
    use crate::meta::relics::RelicId;
    use crate::rounds::StartBattle;
    use crate::rounds::reign::VictoryWon;
    use crate::rounds::restart::RestartRun;
    use crate::rounds::run_stats::RunStats;
    use crate::units::battle_cry::BattleStage;
    use crate::units::combat::Health;
    use crate::units::troops::TroopHealing;

    fn council_with(profile: Profile) -> Sim {
        let mut sim = Sim::at_council();
        sim.world_mut().insert_resource(profile);
        sim.step();
        sim
    }

    fn champion_of(lineage: Lineage) -> Profile {
        let mut profile = Profile {
            best_round: 15,
            victories: 1,
            ..Profile::default()
        };
        profile.house_wins.add(lineage);
        profile
    }

    fn choose(sim: &mut Sim, variant: RuleVariant) {
        sim.world_mut().write_message(ChooseRuleVariant(variant));
        sim.step();
    }

    fn rule(sim: &Sim) -> HouseRule {
        sim.resource::<RunLoadout>().rule()
    }

    #[test]
    fn the_alternative_asks_for_a_win_with_that_same_house() {
        let mut sim = council_with(champion_of(Lineage::Bow));
        choose(&mut sim, RuleVariant::Alternative);
        assert_eq!(rule(&sim), HouseRule::original(Lineage::Iron));
        sim.world_mut().write_message(ChooseLineage(Lineage::Bow));
        choose(&mut sim, RuleVariant::Alternative);
        assert_eq!(rule(&sim), HouseRule::alternative(Lineage::Bow));
        choose(&mut sim, RuleVariant::Original);
        assert_eq!(rule(&sim), HouseRule::original(Lineage::Bow));
    }

    #[test]
    fn winning_a_run_opens_the_alternative_of_that_house_only() {
        let mut sim = council_with(Profile {
            best_round: 9,
            ..Profile::default()
        });
        sim.begin_run();
        sim.world_mut().write_message(VictoryWon);
        sim.step();
        sim.world_mut().write_message(RestartRun);
        sim.step();
        sim.step();
        choose(&mut sim, RuleVariant::Alternative);
        assert_eq!(rule(&sim), HouseRule::alternative(Lineage::Iron));
        sim.world_mut().write_message(ChooseLineage(Lineage::Bow));
        choose(&mut sim, RuleVariant::Alternative);
        assert_eq!(rule(&sim), HouseRule::original(Lineage::Bow));
    }

    #[test]
    fn another_house_brings_the_original_rule_back() {
        let mut sim = council_with(champion_of(Lineage::Iron));
        choose(&mut sim, RuleVariant::Alternative);
        sim.world_mut().write_message(ChooseLineage(Lineage::Iron));
        sim.step();
        assert_eq!(rule(&sim), HouseRule::alternative(Lineage::Iron));
        sim.world_mut().write_message(ChooseLineage(Lineage::Bow));
        sim.step();
        assert_eq!(rule(&sim), HouseRule::original(Lineage::Bow));
    }

    #[test]
    fn the_rule_cannot_change_during_the_run_and_comes_back_to_the_original() {
        let mut sim = council_with(champion_of(Lineage::Iron));
        let before = sim.resource::<Profile>();
        choose(&mut sim, RuleVariant::Alternative);
        assert_eq!(sim.resource::<Profile>(), before);
        sim.begin_run();
        choose(&mut sim, RuleVariant::Original);
        assert_eq!(rule(&sim), HouseRule::alternative(Lineage::Iron));
        sim.world_mut().write_message(RestartRun);
        sim.step();
        sim.step();
        assert_eq!(rule(&sim), HouseRule::original(Lineage::Iron));
    }

    #[test]
    fn every_house_reads_both_rules_from_the_balance() {
        let balance = LineageBalance::default();
        for lineage in Lineage::ALL {
            let original = HouseRule::original(lineage).describe(&balance);
            let alternative = HouseRule::alternative(lineage).describe(&balance);
            assert_ne!(original, alternative);
        }
        assert_eq!(
            HouseRule::original(Lineage::Bow).describe(&balance),
            "Arqueiros com +20% de alcance."
        );
        assert_eq!(
            HouseRule::alternative(Lineage::Iron).describe(&balance),
            "Quartel e Lançaria custam 50% do preço; Arquearia e Monastério, 200%."
        );
        assert_eq!(
            HouseRule::alternative(Lineage::Coin).describe(&balance),
            "Abates pagam 2× o ouro; não há Juros."
        );
    }

    #[test]
    fn the_alternative_drops_what_the_original_gives() {
        let balance = LineageBalance::default();
        for lineage in Lineage::ALL {
            let rule = HouseRule::alternative(lineage);
            assert_eq!(rule.interest_cap_bonus(&balance), 0);
            assert_eq!(rule.castle_recovery(&balance), 0.0);
        }
        let iron = HouseRule::alternative(Lineage::Iron);
        assert_eq!(
            iron.troop_boost(UnitKind::Warrior, &balance),
            UpgradeBoost::default()
        );
    }

    fn started(lineage: Lineage, variant: RuleVariant, relics: Vec<RelicId>) -> Sim {
        let mut sim = Sim::at_council();
        sim.step();
        let mut loadout = sim.world_mut().resource_mut::<RunLoadout>();
        loadout.lineage = lineage;
        loadout.variant = variant;
        loadout.relics = relics;
        sim.begin_run();
        sim
    }

    fn starting_construction(sim: &Sim) -> Construction {
        let board = sim.resource::<Board>();
        assert_eq!(board.constructions().count(), 1);
        board.constructions().next().unwrap().1
    }

    fn tower_range(sim: &mut Sim) -> f32 {
        let boost = sim
            .world_mut()
            .query_filtered::<Option<&UpgradeBoost>, With<TowerGun>>()
            .single(sim.world())
            .unwrap()
            .copied();
        boosted_tower(sim.resource::<Balance>().tower_attack, boost.as_ref()).range
    }

    #[test]
    fn the_alternative_of_the_bow_opens_with_a_tower_that_reaches_further() {
        let mut sim = started(Lineage::Bow, RuleVariant::Alternative, Vec::new());
        assert_eq!(starting_construction(&sim).kind, ConstructionKind::Tower);
        sim.step();
        let balance = sim.resource::<Balance>();
        let base = balance.tower_attack.range;
        assert!((tower_range(&mut sim) - base * 1.2).abs() < 1e-3);
        let archers =
            HouseRule::alternative(Lineage::Bow).troop_boost(UnitKind::Archer, &balance.lineages);
        assert_eq!(archers, UpgradeBoost::default());
    }

    #[test]
    fn the_longer_range_of_the_bow_adds_to_the_lighthouse() {
        let mut sim = started(Lineage::Bow, RuleVariant::Alternative, Vec::new());
        let center = sim.resource::<Board>().center();
        sim.world_mut()
            .resource_mut::<Board>()
            .place_upgrade(Lot::new(center.x, center.y - 1), UpgradeKind::Lighthouse);
        sim.step();
        sim.step();
        let balance = sim.resource::<Balance>();
        let bonus = balance.board.upgrades.lighthouse_range + balance.lineages.bow_tower_range;
        let expected = balance.tower_attack.range * (1.0 + bonus);
        assert!((tower_range(&mut sim) - expected).abs() < 1e-3);
    }

    #[test]
    fn a_battle_without_a_single_squad_goes_from_the_formation_to_the_end() {
        let mut sim = started(Lineage::Bow, RuleVariant::Alternative, Vec::new());
        sim.world_mut().write_message(StartBattle);
        sim.run_secs(0.2);
        assert!(matches!(
            sim.world().resource::<BattleStage>(),
            BattleStage::Forming { .. }
        ));
        let sounded = sim.run_until(20.0, |sim| {
            *sim.world().resource::<BattleStage>() == BattleStage::Fighting
        });
        assert!(sounded);
        assert_eq!(sim.count::<SquadMember>(), 0);
        let ended = sim.run_until(300.0, |sim| {
            *sim.world().resource::<State<RunPhase>>().get() != RunPhase::Battle
        });
        assert!(ended);
        assert!(sim.resource::<RunStats>().enemies_killed > 0);
    }

    #[test]
    fn the_foundation_stone_raises_the_starting_tower_and_opens_its_refinement() {
        let sim = started(
            Lineage::Bow,
            RuleVariant::Alternative,
            vec![RelicId::Cornerstone],
        );
        let tower = starting_construction(&sim);
        assert_eq!((tower.kind, tower.level), (ConstructionKind::Tower, 2));
        assert!(matches!(tower.refinement, RefinementSlot::Offered(_)));
    }

    #[test]
    fn the_alternative_of_the_faith_turns_spare_healing_into_shield_without_a_decree() {
        let mut sim = started(Lineage::Faith, RuleVariant::Alternative, Vec::new());
        sim.step();
        let cap = sim.resource::<Balance>().decrees.aegis_shield_cap;
        assert_eq!(sim.world().resource::<TroopHealing>().shield_cap, cap);
        assert_eq!(sim.resource::<Decrees>(), Decrees::default());
        sim.world_mut()
            .insert_resource(Decrees::with(&[Decree::Aegis]));
        sim.step();
        assert_eq!(sim.world().resource::<TroopHealing>().shield_cap, 2.0 * cap);
        let mut original = started(Lineage::Faith, RuleVariant::Original, Vec::new());
        original.step();
        assert_eq!(original.world().resource::<TroopHealing>().shield_cap, 0.0);
    }

    #[test]
    fn the_monks_of_the_alternative_heal_less_and_the_castle_stays_hurt() {
        let mut sim = started(Lineage::Faith, RuleVariant::Alternative, Vec::new());
        sim.world_mut().write_message(StartBattle);
        sim.run_secs(0.2);
        let heals: Vec<f32> = sim
            .world_mut()
            .query_filtered::<&UpgradeBoost, With<SquadMember>>()
            .iter(sim.world())
            .map(|boost| boost.heal)
            .collect();
        assert!(!heals.is_empty());
        assert!(heals.iter().all(|heal| *heal == -0.25));
        let castle = sim
            .world_mut()
            .query::<(Entity, &Building)>()
            .iter(sim.world())
            .find(|(_, building)| building.kind == BuildingKind::Castle)
            .map(|(entity, _)| entity)
            .unwrap();
        sim.edit::<Health>(castle, |health| health.current = 500.0);
        sim.world_mut()
            .resource_mut::<NextState<RunPhase>>()
            .set(RunPhase::Spoils);
        sim.step();
        assert_eq!(sim.get::<Health>(castle).current, 500.0);
    }

    fn sheet_lines(sim: &Sim) -> Vec<String> {
        let board = sim.resource::<Board>();
        building_sheet(
            &board,
            &sim.resource::<Decrees>(),
            board.center(),
            &sim.resource::<Balance>(),
            &sim.resource::<RunLoadout>(),
            0,
        )
        .unwrap()
        .effect_lines()
    }

    #[test]
    fn the_sheet_names_the_house_behind_each_bonus() {
        let bow = started(Lineage::Bow, RuleVariant::Alternative, Vec::new());
        assert_eq!(sheet_lines(&bow), ["Alcance +20% Casa do Arco"]);
        let faith = started(Lineage::Faith, RuleVariant::Alternative, Vec::new());
        assert_eq!(
            sheet_lines(&faith),
            [
                "Cura -25% Casa da Fé",
                "Escudo da cura que sobra até 50% da vida Casa da Fé"
            ]
        );
    }

    fn run_under(rule: HouseRule) -> Sim {
        let mut sim = council_with(Profile::default());
        let mut loadout = sim.world_mut().resource_mut::<RunLoadout>();
        loadout.lineage = rule.lineage;
        loadout.variant = rule.variant;
        sim.begin_run();
        sim
    }

    #[test]
    fn the_alternative_of_the_iron_trades_health_for_the_price_of_the_cards() {
        let paid = |rule, card: CardId| {
            let mut sim = run_under(rule);
            sim.world_mut().resource_mut::<Treasury>().gold = 500;
            sim.world_mut()
                .insert_resource(Reserve::holding(&[Some(card)]));
            sim.world_mut().write_message(PlayReserved {
                space: 0,
                lot: Some(Lot::new(0, 0)),
            });
            sim.step();
            sim.step();
            500 - sim.resource::<Treasury>().gold
        };
        let (original, alternative) = (
            HouseRule::original(Lineage::Iron),
            HouseRule::alternative(Lineage::Iron),
        );
        for card in [CardId::Barracks, CardId::Lancery] {
            let full = paid(original, card);
            assert!(full > 0);
            assert_eq!(paid(alternative, card), full.div_ceil(2));
        }
        for card in [CardId::Archery, CardId::Monastery] {
            assert_eq!(paid(alternative, card), paid(original, card) * 2);
        }
        assert_eq!(
            paid(alternative, CardId::Tower),
            paid(original, CardId::Tower)
        );
    }

    #[test]
    fn the_alternative_of_the_coin_earns_no_interest_and_closes_what_lives_of_it() {
        let interest = |rule| {
            let mut sim = run_under(rule);
            sim.world_mut().resource_mut::<Treasury>().gold = 200;
            sim.world_mut()
                .resource_mut::<NextState<RunPhase>>()
                .set(RunPhase::Spoils);
            sim.step();
            sim.resource::<RoundGold>().interest
        };
        assert!(interest(HouseRule::original(Lineage::Coin)) > 0);
        assert_eq!(interest(HouseRule::alternative(Lineage::Coin)), 0);
        let mut sim = run_under(HouseRule::alternative(Lineage::Coin));
        for _ in 0..100 {
            sim.world_mut()
                .run_system_cached(crate::cards::hand::deal_new_hand)
                .unwrap();
            let hand = sim.resource::<Hand>();
            let closed = [CardId::Usury, CardId::RoyalBank];
            assert!(hand.cards().all(|card| !closed.contains(&card.id)));
        }
    }

    #[test]
    fn the_real_vault_cannot_be_chosen_without_interest() {
        let mut sim = run_under(HouseRule::alternative(Lineage::Coin));
        let lot = Lot::new(0, 0);
        let offered = [Refinement::InterestCap, Refinement::Income];
        sim.world_mut().resource_mut::<Board>().place(
            lot,
            Construction {
                refinement: RefinementSlot::Offered(offered),
                ..Construction::at_level(ConstructionKind::Market, 2)
            },
        );
        sim.step();
        for (refinement, refused) in offered.into_iter().zip([true, false]) {
            sim.world_mut()
                .write_message(ChooseRefinement { lot, refinement });
            sim.step();
            sim.step();
            let pending = pending_refinement(&sim.resource::<Board>()).is_some();
            assert_eq!(pending, refused, "{refinement:?}");
        }
    }
}
