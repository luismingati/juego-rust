use bevy::prelude::*;

use crate::buildings::BuildingKind;
use crate::economy::{ResourceKind, Stockpile};
use crate::map::TILE;
use crate::units::UnitKind;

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
pub struct BuildingStats {
    pub size: IVec2,
    pub wood_cost: u32,
    pub build_secs: f32,
    pub max_health: f32,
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
    pub pawn_combat: CombatStats,
    pub warrior_combat: CombatStats,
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
    pub house_population_bonus: u32,
    pub castle: BuildingStats,
    pub house: BuildingStats,
    pub barracks: BuildingStats,
    pub tower: BuildingStats,
    pub archery: BuildingStats,
    pub monastery: BuildingStats,
    pub foundation_health: f32,
    pub pawn_training: TrainStats,
    pub warrior_training: TrainStats,
    pub training_queue_limit: usize,
}

impl Default for Balance {
    fn default() -> Self {
        Self {
            pawn: UnitStats { speed: 170.0 },
            warrior: UnitStats { speed: 150.0 },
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
            pawn_training: TrainStats {
                gold_cost: 25,
                train_secs: 8.0,
            },
            warrior_training: TrainStats {
                gold_cost: 40,
                train_secs: 12.0,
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
        }
    }

    pub fn training_mut(&mut self, kind: UnitKind) -> &mut TrainStats {
        match kind {
            UnitKind::Pawn => &mut self.pawn_training,
            UnitKind::Warrior => &mut self.warrior_training,
        }
    }

    pub fn combat(&self, kind: UnitKind) -> &CombatStats {
        match kind {
            UnitKind::Pawn => &self.pawn_combat,
            UnitKind::Warrior => &self.warrior_combat,
        }
    }

    pub fn combat_mut(&mut self, kind: UnitKind) -> &mut CombatStats {
        match kind {
            UnitKind::Pawn => &mut self.pawn_combat,
            UnitKind::Warrior => &mut self.warrior_combat,
        }
    }
}
