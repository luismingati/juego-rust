use bevy::prelude::*;

use crate::rounds::bosses::Boss;
use crate::rounds::waves::{EnemySpec, enemy_faction};
use crate::units::appearance::{
    ARCHER_SHEETS, Appearance, LANCER_SHEETS, Look, MONK_SHEETS, WARRIOR_SHEETS,
};
use crate::units::{Faction, UnitKind};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EnemyLooks {
    pub warrior: Look,
    pub archer: Look,
    pub lancer: Look,
    pub monk: Look,
    pub conqueror: Look,
    pub guardian: Look,
    pub huntress: Look,
    pub prophet: Look,
}

impl Default for EnemyLooks {
    fn default() -> Self {
        Self {
            warrior: Look::of_unit(UnitKind::Warrior),
            archer: Look::of_unit(UnitKind::Archer),
            lancer: Look::of_unit(UnitKind::Lancer),
            monk: Look::of_unit(UnitKind::Monk),
            conqueror: Look {
                sheets: &LANCER_SHEETS,
                tint: Color::srgb(1.0, 0.45, 0.4),
                scale: 1.6,
            },
            guardian: Look {
                sheets: &WARRIOR_SHEETS,
                tint: Color::srgb(0.45, 0.85, 1.0),
                scale: 1.9,
            },
            huntress: Look {
                sheets: &ARCHER_SHEETS,
                tint: Color::srgb(0.5, 1.0, 0.4),
                scale: 1.8,
            },
            prophet: Look {
                sheets: &MONK_SHEETS,
                tint: Color::srgb(1.0, 0.8, 0.25),
                scale: 1.8,
            },
        }
    }
}

impl EnemyLooks {
    pub fn look(&self, spec: EnemySpec) -> Look {
        match spec.boss {
            Some(Boss::Conqueror) => return self.conqueror,
            Some(Boss::Guardian) => return self.guardian,
            Some(Boss::Huntress) => return self.huntress,
            Some(Boss::Prophet) => return self.prophet,
            None => {}
        }
        match spec.kind {
            UnitKind::Warrior => self.warrior,
            UnitKind::Archer => self.archer,
            UnitKind::Lancer => self.lancer,
            UnitKind::Monk => self.monk,
        }
    }

    pub fn appearance(&self, spec: EnemySpec, wave_faction: Faction) -> Appearance {
        Appearance {
            look: self.look(spec),
            colors: enemy_faction(spec, wave_faction),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::sim::Sim;
    use crate::rounds::traits::WaveTraits;
    use crate::rounds::{RoundState, StartBattle, WaveEnemy};
    use crate::units::combat::Health;

    const DISGUISE: Look = Look {
        sheets: &MONK_SHEETS,
        tint: Color::srgb(0.4, 0.9, 0.4),
        scale: 2.5,
    };

    fn disguised() -> EnemyLooks {
        EnemyLooks {
            warrior: DISGUISE,
            archer: DISGUISE,
            lancer: DISGUISE,
            monk: DISGUISE,
            conqueror: DISGUISE,
            guardian: DISGUISE,
            huntress: DISGUISE,
            prophet: DISGUISE,
        }
    }

    type Snapshot = Vec<(EnemySpec, Vec3, Health, WaveTraits)>;

    fn battle_with(looks: EnemyLooks, round: u32) -> (Vec<Snapshot>, Vec<Appearance>) {
        let mut sim = Sim::with_balance(|balance| balance.looks = looks);
        sim.spawn_castle();
        for row in 6..14 {
            sim.spawn_player(UnitKind::Warrior, IVec2::new(24, row));
            sim.spawn_player(UnitKind::Archer, IVec2::new(22, row));
        }
        sim.world_mut().resource_mut::<RoundState>().round = round;
        sim.start_rounds();
        sim.world_mut().write_message(StartBattle);
        let mut story = Vec::new();
        let mut worn = Vec::new();
        for _ in 0..20 {
            sim.run_secs(1.0);
            let mut enemies =
                sim.world_mut()
                    .query::<(&WaveEnemy, &Transform, &Health, &WaveTraits, &Appearance)>();
            let mut snapshot = Snapshot::new();
            for (enemy, transform, health, traits, appearance) in enemies.iter(sim.world()) {
                snapshot.push((enemy.spec, transform.translation, *health, *traits));
                worn.push(*appearance);
            }
            story.push(snapshot);
        }
        (story, worn)
    }

    #[test]
    fn a_new_look_changes_the_appearance_and_nothing_in_the_battle() {
        for round in [10, 15] {
            let (plain, plain_looks) = battle_with(EnemyLooks::default(), round);
            let (disguise, disguise_looks) = battle_with(disguised(), round);
            assert!(plain.iter().any(|snapshot| !snapshot.is_empty()));
            assert_ne!(plain.first(), plain.last(), "nobody moved or fought");
            assert_eq!(plain, disguise, "round {round}");
            assert!(disguise_looks.iter().all(|worn| worn.look == DISGUISE));
            assert!(plain_looks.iter().all(|worn| worn.look != DISGUISE));
        }
    }

    #[test]
    fn the_look_follows_the_catalog_and_not_the_unit_kind() {
        let looks = EnemyLooks {
            archer: Look::plain(&WARRIOR_SHEETS),
            ..default()
        };
        let archer = EnemySpec::regular(UnitKind::Archer);
        let appearance = looks.appearance(archer, Faction::Yellow);
        assert_eq!(appearance.look.sheets, &WARRIOR_SHEETS);
        assert_eq!(appearance.colors, Faction::Yellow);
        let boss = looks.appearance(EnemySpec::boss(Boss::Conqueror), Faction::Yellow);
        assert_eq!(boss.look.sheets, &LANCER_SHEETS);
        assert_eq!(boss.colors, Faction::Black);
    }
}
