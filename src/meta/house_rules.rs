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

    pub fn is(self, lineage: Lineage, variant: RuleVariant) -> bool {
        self == Self { lineage, variant }
    }

    pub fn starting_construction(self) -> ConstructionKind {
        match self.lineage {
            Lineage::Iron | Lineage::Coin => ConstructionKind::Barracks,
            Lineage::Bow => ConstructionKind::Archery,
            Lineage::Faith => ConstructionKind::Monastery,
        }
    }

    pub fn describe(self, balance: &LineageBalance) -> String {
        match self.variant {
            RuleVariant::Original => original_rule(self.lineage, balance),
            RuleVariant::Alternative => alternative_rule(self.lineage, balance),
        }
    }

    pub fn troop_boost(self, kind: UnitKind, balance: &LineageBalance) -> UpgradeBoost {
        if self.variant == RuleVariant::Alternative {
            return UpgradeBoost::default();
        }
        match (self.lineage, kind) {
            (Lineage::Iron, UnitKind::Warrior | UnitKind::Lancer) => UpgradeBoost {
                health: balance.iron_melee_health,
                ..default()
            },
            (Lineage::Bow, UnitKind::Archer) => UpgradeBoost {
                range: balance.bow_archer_range,
                ..default()
            },
            (Lineage::Coin, _) => UpgradeBoost {
                damage: -balance.coin_troop_damage_penalty,
                ..default()
            },
            (Lineage::Faith, UnitKind::Monk) => UpgradeBoost {
                heal: balance.faith_monk_heal,
                ..default()
            },
            _ => UpgradeBoost::default(),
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
            percent(balance.iron_melee_price),
            percent(balance.iron_ranged_price)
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
            "A cura que sobra vira Escudo desde o início; monges curam {}% menos.",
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
    use crate::core::sim::Sim;
    use crate::meta::lineage::ChooseLineage;
    use crate::rounds::restart::RestartRun;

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
}
