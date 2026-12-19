use bevy::prelude::*;

use crate::units::UnitKind;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UnitStats {
    pub speed: f32,
}

#[derive(Resource, Clone, Debug, PartialEq)]
pub struct Balance {
    pub pawn: UnitStats,
    pub warrior: UnitStats,
    pub unit_radius: f32,
    pub formation_spacing: f32,
}

impl Default for Balance {
    fn default() -> Self {
        Self {
            pawn: UnitStats { speed: 170.0 },
            warrior: UnitStats { speed: 150.0 },
            unit_radius: 18.0,
            formation_spacing: 56.0,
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

    pub fn unit_mut(&mut self, kind: UnitKind) -> &mut UnitStats {
        match kind {
            UnitKind::Pawn => &mut self.pawn,
            UnitKind::Warrior => &mut self.warrior,
        }
    }
}
