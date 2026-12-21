use std::collections::BTreeMap;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::board::barracks_doctrines::Oath;
use crate::board::doctrines::{Doctrine, followers};
use crate::board::influence::boosted;
use crate::board::levels::troop_rank;
use crate::board::squads::{SquadMember, mustered_squad};
use crate::board::{Board, Lot};
use crate::cards::decrees::Decrees;
use crate::core::balance::Balance;
use crate::economy::hoard::Hoard;
use crate::game::GameSet;
use crate::meta::loadout::RunLoadout;
use crate::units::burning::{Burning, cool_down};
use crate::units::combat::Health;
use crate::units::damage::Vulnerability;
use crate::units::formation::holds_the_rear;
use crate::units::{Team, Unit, UnitKind};

pub struct ExposurePlugin;

impl Plugin for ExposurePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            (expose_enemies.after(cool_down), shelter_the_rear).in_set(GameSet::Ai),
        );
    }
}

#[derive(Component)]
struct Exposed;

#[derive(SystemParam)]
pub struct Muster<'w> {
    pub board: Res<'w, Board>,
    pub balance: Res<'w, Balance>,
    decrees: Res<'w, Decrees>,
    loadout: Res<'w, RunLoadout>,
    hoard: Res<'w, Hoard>,
}

impl Muster<'_> {
    pub fn troop_damage(&self, lot: Lot) -> Option<f32> {
        let level = self.board.construction(lot)?.level;
        let squad = mustered_squad(
            &self.board,
            lot,
            &self.decrees,
            &self.loadout,
            self.hoard.gold,
            &self.balance,
        )?;
        let stats = boosted(*self.balance.combat(squad.kind), Some(&squad.boost));
        Some(stats.damage * troop_rank(level, &self.balance.constructions).damage)
    }
}

pub fn furnace_heat(board: &Board, balance: &Balance) -> f32 {
    let exposure = balance.board.doctrines.archery.furnace_exposure;
    followers(board, Doctrine::Furnace)
        .map(|(_, apex)| exposure.at(apex))
        .sum()
}

pub fn exposure(burning: bool, heat: f32) -> f32 {
    1.0 + if burning { heat } else { 0.0 }
}

pub fn sheltered(reductions: impl IntoIterator<Item = f32>) -> f32 {
    reductions
        .into_iter()
        .map(|reduction| 1.0 - reduction.clamp(0.0, 1.0))
        .product()
}

fn settle(commands: &mut Commands, unit: Entity, current: Option<Mut<Vulnerability>>, wanted: f32) {
    match current {
        Some(_) if wanted == 1.0 => {
            commands.entity(unit).remove::<(Vulnerability, Exposed)>();
        }
        Some(mut current) => {
            current.set_if_neq(Vulnerability(wanted));
        }
        None if wanted != 1.0 => {
            commands
                .entity(unit)
                .insert((Vulnerability(wanted), Exposed));
        }
        None => {}
    }
}

type Ablaze<'a> = (
    Entity,
    &'a Team,
    Has<Burning>,
    Option<&'a mut Vulnerability>,
);

fn expose_enemies(
    mut commands: Commands,
    board: Res<Board>,
    balance: Res<Balance>,
    mut enemies: Query<Ablaze, Or<(With<Burning>, With<Exposed>)>>,
) {
    let heat = furnace_heat(&board, &balance);
    for (enemy, team, burning, vulnerability) in &mut enemies {
        if *team == Team::Enemy {
            let wanted = exposure(burning, heat);
            settle(&mut commands, enemy, vulnerability, wanted);
        }
    }
}

type Sheltered<'a> = (
    Entity,
    &'a Team,
    &'a UnitKind,
    Option<&'a mut Vulnerability>,
);

fn shelter_the_rear(
    mut commands: Commands,
    guards: Query<(&Oath, &SquadMember, &Health)>,
    mut troops: Query<Sheltered, With<Unit>>,
    mut sworn: Local<bool>,
) {
    let oaths: BTreeMap<Lot, f32> = guards
        .iter()
        .filter(|(_, _, health)| !health.is_dead())
        .map(|(oath, member, _)| (member.lot, oath.reduction))
        .collect();
    if oaths.is_empty() && !*sworn {
        return;
    }
    *sworn = !oaths.is_empty();
    let wanted = sheltered(oaths.into_values());
    for (troop, team, kind, vulnerability) in &mut troops {
        if *team == Team::Player && holds_the_rear(*kind) {
            settle(&mut commands, troop, vulnerability, wanted);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_who_burns_feels_the_heat_of_the_furnaces() {
        assert_eq!(exposure(false, 0.75), 1.0);
        assert_eq!(exposure(true, 0.75), 1.75);
    }

    #[test]
    fn oaths_of_several_barracks_multiply() {
        assert_eq!(sheltered([]), 1.0);
        assert!((sheltered([0.2, 0.4]) - 0.48).abs() < 1e-6);
    }
}
