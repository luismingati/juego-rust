use bevy::prelude::*;

use crate::board::BoardBalance;
use crate::board::levels::ConstructionBalance;
use crate::buildings::BuildingKind;
use crate::buildings::works::WorkBalance;
use crate::cards::CardId;
use crate::cards::decrees::DecreeBalance;
use crate::cards::faction::FactionCardBalance;
use crate::cards::faction_decrees::FactionDecreeBalance;
use crate::cards::growth::GrowthBalance;
use crate::cards::power_force::PowerBalance;
use crate::cards::seals::SealBalance;
use crate::economy::hoard::HoardBalance;
use crate::economy::pension::PensionBalance;
use crate::meta::crests::CrestBalance;
use crate::meta::lineage::LineageBalance;
use crate::meta::omens::OmenBalance;
use crate::meta::relics::RelicBalance;
use crate::meta::trials::TrialBalance;
use crate::rounds::RoundBalance;
use crate::rounds::ark::ArkBalance;
use crate::rounds::audience::visitors::PactBalance;
use crate::rounds::embargo::EmbargoBalance;
use crate::rounds::enemy_looks::EnemyLooks;
use crate::rounds::run_effects::RunEffectBalance;
use crate::rounds::speed::SpeedBalance;
use crate::rounds::traits::TraitBalance;
use crate::rounds::waves::WaveBalance;
use crate::units::UnitKind;
use crate::units::burning::BurningBalance;
use crate::units::control::ControlBalance;
use crate::units::decree_effects::BattleLimits;
use crate::units::exhaustion::ExhaustionBalance;
use crate::units::kills::KillBalance;
use crate::units::squad_blows::SquadBlowBalance;
use crate::units::turncoats::TurncoatBalance;
use crate::world::map::TILE;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UnitStats {
    pub speed: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CombatStats {
    pub max_health: f32,
    pub damage: f32,
    pub range: f32,
    pub attack_interval: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RarityWeights {
    pub common: f32,
    pub uncommon: f32,
    pub rare: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CardPrices {
    pub barracks: u32,
    pub lancery: u32,
    pub archery: u32,
    pub monastery: u32,
    pub tower: u32,
    pub market: u32,
    pub house: u32,
    pub expand: u32,
    pub power: u32,
    pub castle_repair: u32,
    pub gold_chest: u32,
    pub royal_copy: u32,
    pub royal_design: u32,
    pub pyre: u32,
    pub upgrade: u32,
    pub rare_upgrade: u32,
    pub arsenal: u32,
    pub mirror: u32,
    pub growing: u32,
    pub decree: u32,
    pub rare_house_card: u32,
    pub great_work: u32,
    pub rare_faction: u32,
    pub legendary: u32,
}

impl Default for CardPrices {
    fn default() -> Self {
        Self {
            barracks: 30,
            lancery: 35,
            archery: 35,
            monastery: 40,
            tower: 35,
            market: 45,
            house: 30,
            expand: 45,
            power: 40,
            castle_repair: 25,
            gold_chest: 0,
            royal_copy: 60,
            royal_design: 35,
            pyre: 25,
            upgrade: 35,
            rare_upgrade: 50,
            arsenal: 60,
            mirror: 60,
            growing: 60,
            decree: 35,
            rare_house_card: 60,
            great_work: 60,
            rare_faction: 60,
            legendary: 80,
        }
    }
}

impl CardPrices {
    pub fn of(&self, card: CardId) -> u32 {
        match card {
            CardId::Barracks => self.barracks,
            CardId::Lancery => self.lancery,
            CardId::Archery => self.archery,
            CardId::Monastery => self.monastery,
            CardId::Tower => self.tower,
            CardId::Market => self.market,
            CardId::House => self.house,
            CardId::Expand => self.expand,
            CardId::ArrowRain
            | CardId::WarCry
            | CardId::DivineHeal
            | CardId::Wildfire
            | CardId::Explosion
            | CardId::Gale => self.power,
            CardId::CastleRepair => self.castle_repair,
            CardId::GoldChest => self.gold_chest,
            CardId::RoyalCopy => self.royal_copy,
            CardId::RoyalDesign => self.royal_design,
            CardId::Pyre => self.pyre,
            CardId::Graveyard | CardId::Treasury => self.rare_upgrade,
            CardId::Arsenal => self.arsenal,
            CardId::Mirror => self.mirror,
            CardId::GreatWork => self.great_work,
            CardId::LivingWall | CardId::EagleEye => self.rare_house_card,
            CardId::Arena | CardId::WarChronicle | CardId::RoyalBank | CardId::RuinSpoils => {
                self.growing
            }
            CardId::Forge
            | CardId::Banner
            | CardId::Altar
            | CardId::Wall
            | CardId::Workshop
            | CardId::Lighthouse
            | CardId::Sanctuary
            | CardId::Trophies
            | CardId::Vault => self.upgrade,
            CardId::BloodPact
            | CardId::ExplosiveDeath
            | CardId::Recruitment
            | CardId::WarSpoils
            | CardId::Fury
            | CardId::Martyrs
            | CardId::Vanguard
            | CardId::Usury
            | CardId::Aegis
            | CardId::Retribution
            | CardId::Bloodthirst
            | CardId::MercyBlow
            | CardId::Mercenaries
            | CardId::Pay
            | CardId::Foundations
            | CardId::Militia
            | CardId::Pension
            | CardId::Clearing
            | CardId::TenthBlow
            | CardId::Allowance
            | CardId::Procession => self.decree,
            CardId::Turncoat
            | CardId::Granary
            | CardId::Millstone
            | CardId::SameBlade
            | CardId::SecondDawn => self.rare_faction,
            CardId::MartyrLegion
            | CardId::EternalRain
            | CardId::IronFortress
            | CardId::Cathedral
            | CardId::KingsTreasure
            | CardId::HorizonSpears
            | CardId::Bastille
            | CardId::Citadel
            | CardId::HolyBulwark
            | CardId::WarDrums
            | CardId::Inferno
            | CardId::StormEye
            | CardId::Renegades
            | CardId::WildsTower
            | CardId::BoneEngine
            | CardId::RuinForge
            | CardId::BrothersInArms => self.legendary,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CardBalance {
    pub offer_rarity: RarityWeights,
    pub pity_start: f32,
    pub pity_step: f32,
    pub pity_cap: f32,
    pub synergy_weight: f32,
    pub archetype_weight: f32,
    pub max_power_slots: usize,
    pub reroll_base_price: u32,
    pub reroll_price_step: u32,
    pub legendary_return_chance: f32,
    pub prices: CardPrices,
    pub powers: PowerBalance,
    pub seals: SealBalance,
    pub faction: FactionCardBalance,
    pub faction_decrees: FactionDecreeBalance,
}

impl Default for CardBalance {
    fn default() -> Self {
        Self {
            offer_rarity: RarityWeights {
                common: 65.0,
                uncommon: 30.0,
                rare: 5.0,
            },
            pity_start: -5.0,
            pity_step: 1.0,
            pity_cap: 25.0,
            synergy_weight: 2.0,
            archetype_weight: 2.0,
            max_power_slots: 4,
            reroll_base_price: 10,
            reroll_price_step: 10,
            legendary_return_chance: 0.3,
            prices: CardPrices::default(),
            powers: PowerBalance::default(),
            seals: SealBalance::default(),
            faction: FactionCardBalance::default(),
            faction_decrees: FactionDecreeBalance::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BuildingStats {
    pub size: IVec2,
    pub max_health: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TowerStats {
    pub damage: f32,
    pub range: f32,
    pub attack_interval: f32,
}

#[derive(Resource, Clone, Debug, PartialEq)]
pub struct Balance {
    pub warrior: UnitStats,
    pub lancer: UnitStats,
    pub archer: UnitStats,
    pub monk: UnitStats,
    pub warrior_combat: CombatStats,
    pub lancer_combat: CombatStats,
    pub archer_combat: CombatStats,
    pub monk_combat: CombatStats,
    pub lancer_sweep_half_width: f32,
    pub arrow_speed: f32,
    pub monk_heal: f32,
    pub detection_radius: f32,
    pub unit_radius: f32,
    pub formation_spacing: f32,
    pub starting_gold: u32,
    pub waves: WaveBalance,
    pub looks: EnemyLooks,
    pub traits: TraitBalance,
    pub rounds: RoundBalance,
    pub effects: RunEffectBalance,
    pub pacts: PactBalance,
    pub board: BoardBalance,
    pub constructions: ConstructionBalance,
    pub burning: BurningBalance,
    pub control: ControlBalance,
    pub cards: CardBalance,
    pub works: WorkBalance,
    pub castle: BuildingStats,
    pub house: BuildingStats,
    pub barracks: BuildingStats,
    pub tower: BuildingStats,
    pub archery: BuildingStats,
    pub monastery: BuildingStats,
    pub tower_attack: TowerStats,
    pub breach_cost_per_health: f32,
    pub enemy_replan_secs: f32,
    pub decrees: DecreeBalance,
    pub growth: GrowthBalance,
    pub limits: BattleLimits,
    pub kills: KillBalance,
    pub exhaustion: ExhaustionBalance,
    pub hoard: HoardBalance,
    pub pension: PensionBalance,
    pub squad_blows: SquadBlowBalance,
    pub turncoats: TurncoatBalance,
    pub speed: SpeedBalance,
    pub embargoes: EmbargoBalance,
    pub ark: ArkBalance,
    pub relics: RelicBalance,
    pub omens: OmenBalance,
    pub crests: CrestBalance,
    pub lineages: LineageBalance,
    pub trials: TrialBalance,
    pub retarget_margin: f32,
    pub separation_rate: f32,
    pub runner_alarm_radius: f32,
    pub queue_depth: f32,
    pub central_line: f32,
    pub formation_half_gap: f32,
    pub formation_max_secs: f32,
    pub formation_tolerance: f32,
    pub rear_depth_share: f32,
}

impl Default for Balance {
    fn default() -> Self {
        Self {
            warrior: UnitStats { speed: 150.0 },
            lancer: UnitStats { speed: 140.0 },
            archer: UnitStats { speed: 150.0 },
            monk: UnitStats { speed: 140.0 },
            warrior_combat: CombatStats {
                max_health: 120.0,
                damage: 12.0,
                range: TILE,
                attack_interval: 1.0,
            },
            lancer_combat: CombatStats {
                max_health: 100.0,
                damage: 20.0,
                range: 1.75 * TILE,
                attack_interval: 1.5,
            },
            archer_combat: CombatStats {
                max_health: 60.0,
                damage: 8.0,
                range: 5.5 * TILE,
                attack_interval: 1.2,
            },
            monk_combat: CombatStats {
                max_health: 70.0,
                damage: 0.0,
                range: 2.5 * TILE,
                attack_interval: 1.5,
            },
            lancer_sweep_half_width: 0.45 * TILE,
            arrow_speed: 640.0,
            monk_heal: 9.0,
            detection_radius: 5.0 * TILE,
            unit_radius: 18.0,
            formation_spacing: 56.0,
            starting_gold: 60,
            waves: WaveBalance::default(),
            looks: EnemyLooks::default(),
            traits: TraitBalance::default(),
            rounds: RoundBalance::default(),
            effects: RunEffectBalance::default(),
            pacts: PactBalance::default(),
            board: BoardBalance::default(),
            constructions: ConstructionBalance::default(),
            burning: BurningBalance::default(),
            control: ControlBalance::default(),
            cards: CardBalance::default(),
            works: WorkBalance::default(),
            castle: BuildingStats {
                size: IVec2::new(5, 3),
                max_health: 2000.0,
            },
            house: BuildingStats {
                size: IVec2::new(2, 2),
                max_health: 300.0,
            },
            barracks: BuildingStats {
                size: IVec2::new(3, 2),
                max_health: 500.0,
            },
            tower: BuildingStats {
                size: IVec2::new(2, 2),
                max_health: 400.0,
            },
            archery: BuildingStats {
                size: IVec2::new(3, 2),
                max_health: 500.0,
            },
            monastery: BuildingStats {
                size: IVec2::new(3, 2),
                max_health: 500.0,
            },
            tower_attack: TowerStats {
                damage: 10.0,
                range: 7.0 * TILE,
                attack_interval: 1.1,
            },
            breach_cost_per_health: 0.05,
            enemy_replan_secs: 0.5,
            decrees: DecreeBalance::default(),
            growth: GrowthBalance::default(),
            limits: BattleLimits::default(),
            kills: KillBalance::default(),
            exhaustion: ExhaustionBalance::default(),
            hoard: HoardBalance::default(),
            pension: PensionBalance::default(),
            squad_blows: SquadBlowBalance::default(),
            turncoats: TurncoatBalance::default(),
            speed: SpeedBalance::default(),
            embargoes: EmbargoBalance::default(),
            ark: ArkBalance::default(),
            relics: RelicBalance::default(),
            omens: OmenBalance::default(),
            crests: CrestBalance::default(),
            lineages: LineageBalance::default(),
            trials: TrialBalance::default(),
            retarget_margin: 1.5 * TILE,
            separation_rate: 12.0,
            runner_alarm_radius: 10.0 * TILE,
            queue_depth: 1.5 * TILE,
            central_line: 8.5 * TILE,
            formation_half_gap: 1.5 * TILE,
            formation_max_secs: 8.0,
            formation_tolerance: 0.5 * TILE,
            rear_depth_share: 0.4,
        }
    }
}

impl Balance {
    pub fn unit(&self, kind: UnitKind) -> &UnitStats {
        match kind {
            UnitKind::Warrior => &self.warrior,
            UnitKind::Lancer => &self.lancer,
            UnitKind::Archer => &self.archer,
            UnitKind::Monk => &self.monk,
        }
    }

    pub fn unit_mut(&mut self, kind: UnitKind) -> &mut UnitStats {
        match kind {
            UnitKind::Warrior => &mut self.warrior,
            UnitKind::Lancer => &mut self.lancer,
            UnitKind::Archer => &mut self.archer,
            UnitKind::Monk => &mut self.monk,
        }
    }

    pub fn building(&self, kind: BuildingKind) -> &BuildingStats {
        match kind {
            BuildingKind::Castle => &self.castle,
            BuildingKind::House => &self.house,
            BuildingKind::Barracks => &self.barracks,
            BuildingKind::Tower => &self.tower,
            BuildingKind::Archery => &self.archery,
            BuildingKind::Monastery => &self.monastery,
        }
    }

    pub fn building_mut(&mut self, kind: BuildingKind) -> &mut BuildingStats {
        match kind {
            BuildingKind::Castle => &mut self.castle,
            BuildingKind::House => &mut self.house,
            BuildingKind::Barracks => &mut self.barracks,
            BuildingKind::Tower => &mut self.tower,
            BuildingKind::Archery => &mut self.archery,
            BuildingKind::Monastery => &mut self.monastery,
        }
    }

    pub fn combat(&self, kind: UnitKind) -> &CombatStats {
        match kind {
            UnitKind::Warrior => &self.warrior_combat,
            UnitKind::Lancer => &self.lancer_combat,
            UnitKind::Archer => &self.archer_combat,
            UnitKind::Monk => &self.monk_combat,
        }
    }

    pub fn combat_mut(&mut self, kind: UnitKind) -> &mut CombatStats {
        match kind {
            UnitKind::Warrior => &mut self.warrior_combat,
            UnitKind::Lancer => &mut self.lancer_combat,
            UnitKind::Archer => &mut self.archer_combat,
            UnitKind::Monk => &mut self.monk_combat,
        }
    }

    pub fn detection_for(&self, kind: UnitKind) -> f32 {
        match kind {
            UnitKind::Archer => self.detection_radius.max(self.archer_combat.range),
            _ => self.detection_radius,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn archer_detects_at_least_as_far_as_it_shoots() {
        let mut balance = Balance::default();
        balance.archer_combat.range = balance.detection_radius * 2.0;
        assert_eq!(
            balance.detection_for(UnitKind::Archer),
            balance.archer_combat.range
        );
        balance.archer_combat.range = balance.detection_radius / 2.0;
        assert_eq!(
            balance.detection_for(UnitKind::Archer),
            balance.detection_radius
        );
    }

    #[test]
    fn other_troops_use_the_shared_detection_radius() {
        let balance = Balance::default();
        assert_eq!(
            balance.detection_for(UnitKind::Lancer),
            balance.detection_radius
        );
    }
}
