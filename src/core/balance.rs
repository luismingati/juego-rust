use bevy::prelude::*;

use crate::buildings::BuildingKind;
use crate::economy::upkeep::UpkeepBalance;
use crate::economy::{ResourceKind, Stockpile};
use crate::rounds::RoundBalance;
use crate::rounds::waves::WaveBalance;
use crate::units::UnitKind;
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
pub struct GatherStats {
    pub work_secs: f32,
    pub source_amount: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RarityWeights {
    pub common: f32,
    pub uncommon: f32,
    pub rare: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CardBalance {
    pub offer_rarity: RarityWeights,
    pub elite_offer_rarity: RarityWeights,
    pub pity_start: f32,
    pub pity_step: f32,
    pub pity_cap: f32,
    pub synergy_weight: f32,
    pub variety_rounds: u32,
    pub max_cards_per_type: usize,
    pub max_power_slots: usize,
    pub reroll_base_price: u32,
    pub reroll_price_step: u32,
    pub skip_gold: u32,
}

impl Default for CardBalance {
    fn default() -> Self {
        Self {
            offer_rarity: RarityWeights {
                common: 65.0,
                uncommon: 30.0,
                rare: 5.0,
            },
            elite_offer_rarity: RarityWeights {
                common: 50.0,
                uncommon: 40.0,
                rare: 10.0,
            },
            pity_start: -5.0,
            pity_step: 1.0,
            pity_cap: 25.0,
            synergy_weight: 2.0,
            variety_rounds: 3,
            max_cards_per_type: 2,
            max_power_slots: 4,
            reroll_base_price: 15,
            reroll_price_step: 10,
            skip_gold: 20,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BuildingStats {
    pub size: IVec2,
    pub wood_cost: u32,
    pub build_secs: f32,
    pub max_health: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TowerStats {
    pub damage: f32,
    pub range: f32,
    pub attack_interval: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrainStats {
    pub gold_cost: u32,
    pub train_secs: f32,
}

#[derive(Resource, Clone, Debug, PartialEq)]
pub struct Balance {
    pub pawn: UnitStats,
    pub warrior: UnitStats,
    pub lancer: UnitStats,
    pub archer: UnitStats,
    pub monk: UnitStats,
    pub pawn_combat: CombatStats,
    pub warrior_combat: CombatStats,
    pub lancer_combat: CombatStats,
    pub archer_combat: CombatStats,
    pub monk_combat: CombatStats,
    pub lancer_sweep_half_width: f32,
    pub arrow_speed: f32,
    pub monk_heal: f32,
    pub detection_radius: f32,
    pub leash_radius: f32,
    pub target_keep_factor: f32,
    pub unit_radius: f32,
    pub formation_spacing: f32,
    pub wood: GatherStats,
    pub gold: GatherStats,
    pub meat: GatherStats,
    pub carry_capacity: u32,
    pub source_search_radius_tiles: f32,
    pub interact_reach: f32,
    pub starting_stock: Stockpile,
    pub base_population: u32,
    pub waves: WaveBalance,
    pub rounds: RoundBalance,
    pub upkeep: UpkeepBalance,
    pub cards: CardBalance,
    pub house_population_bonus: u32,
    pub castle: BuildingStats,
    pub house: BuildingStats,
    pub barracks: BuildingStats,
    pub tower: BuildingStats,
    pub archery: BuildingStats,
    pub monastery: BuildingStats,
    pub foundation_health: f32,
    pub tower_attack: TowerStats,
    pub repair_health_per_sec: f32,
    pub repair_wood_per_health: f32,
    pub demolish_refund_fraction: f32,
    pub breach_cost_per_health: f32,
    pub enemy_replan_secs: f32,
    pub pawn_flee_radius: f32,
    pub pawn_training: TrainStats,
    pub warrior_training: TrainStats,
    pub lancer_training: TrainStats,
    pub archer_training: TrainStats,
    pub monk_training: TrainStats,
    pub training_queue_limit: usize,
}

impl Default for Balance {
    fn default() -> Self {
        Self {
            pawn: UnitStats { speed: 170.0 },
            warrior: UnitStats { speed: 150.0 },
            lancer: UnitStats { speed: 140.0 },
            archer: UnitStats { speed: 150.0 },
            monk: UnitStats { speed: 140.0 },
            pawn_combat: CombatStats {
                max_health: 40.0,
                damage: 0.0,
                range: 0.0,
                attack_interval: 1.0,
            },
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
            leash_radius: 6.0 * TILE,
            target_keep_factor: 1.5,
            unit_radius: 18.0,
            formation_spacing: 56.0,
            wood: GatherStats {
                work_secs: 3.0,
                source_amount: 60,
            },
            gold: GatherStats {
                work_secs: 4.0,
                source_amount: 240,
            },
            meat: GatherStats {
                work_secs: 2.5,
                source_amount: 15,
            },
            carry_capacity: 5,
            source_search_radius_tiles: 8.0,
            interact_reach: 52.0,
            starting_stock: Stockpile {
                wood: 60,
                gold: 60,
                meat: 10,
            },
            base_population: 10,
            waves: WaveBalance::default(),
            rounds: RoundBalance::default(),
            upkeep: UpkeepBalance::default(),
            cards: CardBalance::default(),
            house_population_bonus: 5,
            castle: BuildingStats {
                size: IVec2::new(5, 3),
                wood_cost: 0,
                build_secs: 0.0,
                max_health: 2000.0,
            },
            house: BuildingStats {
                size: IVec2::new(2, 2),
                wood_cost: 40,
                build_secs: 12.0,
                max_health: 300.0,
            },
            barracks: BuildingStats {
                size: IVec2::new(3, 2),
                wood_cost: 60,
                build_secs: 20.0,
                max_health: 500.0,
            },
            tower: BuildingStats {
                size: IVec2::new(2, 2),
                wood_cost: 70,
                build_secs: 18.0,
                max_health: 400.0,
            },
            archery: BuildingStats {
                size: IVec2::new(3, 2),
                wood_cost: 80,
                build_secs: 22.0,
                max_health: 500.0,
            },
            monastery: BuildingStats {
                size: IVec2::new(3, 2),
                wood_cost: 100,
                build_secs: 25.0,
                max_health: 500.0,
            },
            foundation_health: 40.0,
            tower_attack: TowerStats {
                damage: 10.0,
                range: 7.0 * TILE,
                attack_interval: 1.1,
            },
            repair_health_per_sec: 12.0,
            repair_wood_per_health: 0.1,
            demolish_refund_fraction: 0.5,
            breach_cost_per_health: 0.05,
            enemy_replan_secs: 0.5,
            pawn_flee_radius: 4.0 * TILE,
            pawn_training: TrainStats {
                gold_cost: 25,
                train_secs: 8.0,
            },
            warrior_training: TrainStats {
                gold_cost: 40,
                train_secs: 12.0,
            },
            lancer_training: TrainStats {
                gold_cost: 65,
                train_secs: 15.0,
            },
            archer_training: TrainStats {
                gold_cost: 50,
                train_secs: 13.0,
            },
            monk_training: TrainStats {
                gold_cost: 65,
                train_secs: 16.0,
            },
            training_queue_limit: 5,
        }
    }
}

impl Balance {
    pub fn unit(&self, kind: UnitKind) -> &UnitStats {
        match kind {
            UnitKind::Pawn => &self.pawn,
            UnitKind::Warrior => &self.warrior,
            UnitKind::Lancer => &self.lancer,
            UnitKind::Archer => &self.archer,
            UnitKind::Monk => &self.monk,
        }
    }

    pub fn gather(&self, kind: ResourceKind) -> &GatherStats {
        match kind {
            ResourceKind::Wood => &self.wood,
            ResourceKind::Gold => &self.gold,
            ResourceKind::Meat => &self.meat,
        }
    }

    pub fn gather_mut(&mut self, kind: ResourceKind) -> &mut GatherStats {
        match kind {
            ResourceKind::Wood => &mut self.wood,
            ResourceKind::Gold => &mut self.gold,
            ResourceKind::Meat => &mut self.meat,
        }
    }

    pub fn unit_mut(&mut self, kind: UnitKind) -> &mut UnitStats {
        match kind {
            UnitKind::Pawn => &mut self.pawn,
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

    pub fn training(&self, kind: UnitKind) -> &TrainStats {
        match kind {
            UnitKind::Pawn => &self.pawn_training,
            UnitKind::Warrior => &self.warrior_training,
            UnitKind::Lancer => &self.lancer_training,
            UnitKind::Archer => &self.archer_training,
            UnitKind::Monk => &self.monk_training,
        }
    }

    pub fn training_mut(&mut self, kind: UnitKind) -> &mut TrainStats {
        match kind {
            UnitKind::Pawn => &mut self.pawn_training,
            UnitKind::Warrior => &mut self.warrior_training,
            UnitKind::Lancer => &mut self.lancer_training,
            UnitKind::Archer => &mut self.archer_training,
            UnitKind::Monk => &mut self.monk_training,
        }
    }

    pub fn combat(&self, kind: UnitKind) -> &CombatStats {
        match kind {
            UnitKind::Pawn => &self.pawn_combat,
            UnitKind::Warrior => &self.warrior_combat,
            UnitKind::Lancer => &self.lancer_combat,
            UnitKind::Archer => &self.archer_combat,
            UnitKind::Monk => &self.monk_combat,
        }
    }

    pub fn combat_mut(&mut self, kind: UnitKind) -> &mut CombatStats {
        match kind {
            UnitKind::Pawn => &mut self.pawn_combat,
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
