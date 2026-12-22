use std::collections::BTreeMap;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::board::barracks_doctrines::Oath;
use crate::board::doctrines::{Doctrine, followers};
use crate::board::influence::{UpgradeBoost, boosted};
use crate::board::legendaries::InfernoBrand;
use crate::board::levels::{fighting_level, troop_rank};
use crate::board::multipliers::RunState;
use crate::board::squads::{SquadMember, mustered_squad};
use crate::board::tower_doctrines::{Alarm, alarm_at, ringing_alarms};
use crate::board::{Board, Lot};
use crate::buildings::tower::TowerGun;
use crate::core::balance::Balance;
use crate::economy::hoard::Hoard;
use crate::game::GameSet;
use crate::meta::loadout::RunLoadout;
use crate::units::burning::{Burning, cool_down};
use crate::units::combat::Health;
use crate::units::damage::Vulnerability;
use crate::units::formation::holds_the_rear;
use crate::units::role::Role;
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
    run: RunState<'w>,
    loadout: Res<'w, RunLoadout>,
    hoard: Res<'w, Hoard>,
}

impl Muster<'_> {
    pub fn troop_damage(&self, lot: Lot) -> Option<f32> {
        let level = fighting_level(&self.board, lot, &self.balance.board.plans)?;
        let squad = mustered_squad(
            &self.board,
            lot,
            self.run.sources(),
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

pub fn exposure(burning: bool, heat: f32, alarm: f32) -> f32 {
    let flames = if burning { heat } else { 0.0 };
    (1.0 + flames) * (1.0 + alarm)
}

pub fn sheltered(reductions: impl IntoIterator<Item = f32>) -> f32 {
    reductions
        .into_iter()
        .map(|reduction| 1.0 - reduction.clamp(0.0, 1.0))
        .product()
}

type Marked<'a> = (Has<Exposed>, Option<&'a mut Vulnerability>);

fn settle(commands: &mut Commands, unit: Entity, (exposed, current): Marks, wanted: f32) {
    match current {
        Some(_) if wanted == 1.0 && exposed => {
            commands.entity(unit).remove::<(Vulnerability, Exposed)>();
        }
        Some(mut current) if exposed => {
            current.set_if_neq(Vulnerability(wanted));
        }
        None if wanted != 1.0 => {
            commands
                .entity(unit)
                .insert((Vulnerability(wanted), Exposed));
        }
        _ => {}
    }
}

type Marks<'a> = (bool, Option<Mut<'a, Vulnerability>>);

type Endangered<'a> = (
    Entity,
    &'a Team,
    &'a Transform,
    Option<&'a Role>,
    Has<Burning>,
    Option<&'a InfernoBrand>,
    Marked<'a>,
);

fn expose_enemies(
    mut commands: Commands,
    board: Res<Board>,
    balance: Res<Balance>,
    towers: Query<(&TowerGun, &Alarm, Option<&UpgradeBoost>)>,
    mut enemies: Query<Endangered, With<Unit>>,
) {
    let heat = furnace_heat(&board, &balance);
    let alarms = ringing_alarms(&towers, &balance);
    for (enemy, team, transform, role, burning, brand, marks) in &mut enemies {
        if *team != Team::Enemy {
            continue;
        }
        let watched = matches!(role, Some(Role::Runner | Role::Besieger));
        let alarm = match watched {
            true => alarm_at(transform.translation.truncate(), alarms.iter().copied()),
            false => 0.0,
        };
        let branded = brand.map_or(0.0, InfernoBrand::heat);
        let wanted = exposure(burning, heat + branded, alarm);
        settle(&mut commands, enemy, marks, wanted);
    }
}

type Sheltered<'a> = (Entity, &'a Team, &'a UnitKind, Marked<'a>);

fn shelter_the_rear(
    mut commands: Commands,
    guards: Query<(&Oath, &SquadMember, &Health)>,
    mut troops: Query<Sheltered, With<Unit>>,
) {
    let oaths: BTreeMap<Lot, f32> = guards
        .iter()
        .filter(|(_, _, health)| !health.is_dead())
        .map(|(oath, member, _)| (member.lot, oath.reduction))
        .collect();
    let wanted = sheltered(oaths.into_values());
    for (troop, team, kind, marks) in &mut troops {
        if *team == Team::Player && holds_the_rear(*kind) {
            settle(&mut commands, troop, marks, wanted);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_who_burns_feels_the_heat_of_the_furnaces() {
        assert_eq!(exposure(false, 0.75, 0.0), 1.0);
        assert_eq!(exposure(true, 0.75, 0.0), 1.75);
    }

    #[test]
    fn the_alarm_multiplies_the_heat_of_the_furnaces() {
        assert_eq!(exposure(false, 0.5, 0.5), 1.5);
        assert_eq!(exposure(true, 0.5, 0.5), 2.25);
    }

    #[test]
    fn oaths_of_several_barracks_multiply() {
        assert_eq!(sheltered([]), 1.0);
        assert!((sheltered([0.2, 0.4]) - 0.48).abs() < 1e-6);
    }
}
