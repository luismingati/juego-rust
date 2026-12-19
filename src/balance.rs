use bevy::prelude::*;

use crate::economy::{ResourceKind, Stockpile};
use crate::units::UnitKind;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UnitStats {
    pub speed: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GatherStats {
    pub work_secs: f32,
    pub source_amount: u32,
}

#[derive(Resource, Clone, Debug, PartialEq)]
pub struct Balance {
    pub pawn: UnitStats,
    pub warrior: UnitStats,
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
}

impl Default for Balance {
    fn default() -> Self {
        Self {
            pawn: UnitStats { speed: 170.0 },
            warrior: UnitStats { speed: 150.0 },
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
}
