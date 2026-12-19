use bevy::prelude::*;

use crate::buildings::BuildingKind;
use crate::units::UnitKind;

pub struct UnlocksPlugin;

impl Plugin for UnlocksPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Unlocks>();
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Unlock {
    Lancers,
    Archery,
    Monastery,
}

impl Unlock {
    pub const ALL: [Unlock; 3] = [Unlock::Lancers, Unlock::Archery, Unlock::Monastery];

    pub fn required_by_building(kind: BuildingKind) -> Option<Unlock> {
        match kind {
            BuildingKind::Archery => Some(Unlock::Archery),
            BuildingKind::Monastery => Some(Unlock::Monastery),
            BuildingKind::Castle
            | BuildingKind::House
            | BuildingKind::Barracks
            | BuildingKind::Tower => None,
        }
    }

    pub fn required_by_unit(kind: UnitKind) -> Option<Unlock> {
        match kind {
            UnitKind::Lancer => Some(Unlock::Lancers),
            UnitKind::Archer => Some(Unlock::Archery),
            UnitKind::Monk => Some(Unlock::Monastery),
            UnitKind::Pawn | UnitKind::Warrior => None,
        }
    }
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Unlocks {
    lancers: bool,
    archery: bool,
    monastery: bool,
}

impl Unlocks {
    pub fn all() -> Self {
        let mut unlocks = Self::default();
        unlocks.unlock_all();
        unlocks
    }

    fn slot(&mut self, unlock: Unlock) -> &mut bool {
        match unlock {
            Unlock::Lancers => &mut self.lancers,
            Unlock::Archery => &mut self.archery,
            Unlock::Monastery => &mut self.monastery,
        }
    }

    pub fn unlock(&mut self, unlock: Unlock) {
        *self.slot(unlock) = true;
    }

    pub fn unlock_all(&mut self) {
        for unlock in Unlock::ALL {
            self.unlock(unlock);
        }
    }

    pub fn is_unlocked(&self, unlock: Unlock) -> bool {
        match unlock {
            Unlock::Lancers => self.lancers,
            Unlock::Archery => self.archery,
            Unlock::Monastery => self.monastery,
        }
    }

    fn satisfies(&self, required: Option<Unlock>) -> bool {
        required.is_none_or(|unlock| self.is_unlocked(unlock))
    }

    pub fn allows_building(&self, kind: BuildingKind) -> bool {
        self.satisfies(Unlock::required_by_building(kind))
    }

    pub fn allows_unit(&self, kind: UnitKind) -> bool {
        self.satisfies(Unlock::required_by_unit(kind))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_starts_with_everything_locked() {
        let unlocks = Unlocks::default();
        assert!(Unlock::ALL.iter().all(|u| !unlocks.is_unlocked(*u)));
        assert!(!unlocks.allows_unit(UnitKind::Lancer));
        assert!(!unlocks.allows_building(BuildingKind::Archery));
        assert!(!unlocks.allows_building(BuildingKind::Monastery));
    }

    #[test]
    fn basic_buildings_and_units_never_need_unlocks() {
        let unlocks = Unlocks::default();
        assert!(unlocks.allows_building(BuildingKind::House));
        assert!(unlocks.allows_building(BuildingKind::Barracks));
        assert!(unlocks.allows_unit(UnitKind::Pawn));
        assert!(unlocks.allows_unit(UnitKind::Warrior));
    }

    #[test]
    fn unlocking_one_frees_only_its_building_and_unit() {
        let mut unlocks = Unlocks::default();
        unlocks.unlock(Unlock::Archery);
        assert!(unlocks.is_unlocked(Unlock::Archery));
        assert!(unlocks.allows_building(BuildingKind::Archery));
        assert!(unlocks.allows_unit(UnitKind::Archer));
        assert!(!unlocks.allows_building(BuildingKind::Monastery));
        assert!(!unlocks.allows_unit(UnitKind::Monk));
        assert!(!unlocks.allows_unit(UnitKind::Lancer));
    }

    #[test]
    fn unlock_all_frees_everything() {
        let unlocks = Unlocks::all();
        assert!(Unlock::ALL.iter().all(|u| unlocks.is_unlocked(*u)));
    }
}
