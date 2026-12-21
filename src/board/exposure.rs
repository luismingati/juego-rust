use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::board::doctrines::{Doctrine, followers};
use crate::board::influence::boosted;
use crate::board::levels::troop_rank;
use crate::board::squads::mustered_squad;
use crate::board::{Board, Lot};
use crate::cards::decrees::Decrees;
use crate::core::balance::Balance;
use crate::economy::hoard::Hoard;
use crate::game::GameSet;
use crate::meta::loadout::RunLoadout;
use crate::units::burning::{Burning, cool_down};
use crate::units::damage::Vulnerability;

pub struct ExposurePlugin;

impl Plugin for ExposurePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            expose_enemies.in_set(GameSet::Ai).after(cool_down),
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

type Ablaze<'a> = (Entity, Has<Burning>, Option<&'a mut Vulnerability>);

fn expose_enemies(
    mut commands: Commands,
    board: Res<Board>,
    balance: Res<Balance>,
    mut enemies: Query<Ablaze, Or<(With<Burning>, With<Exposed>)>>,
) {
    let heat = furnace_heat(&board, &balance);
    for (entity, burning, vulnerability) in &mut enemies {
        let wanted = exposure(burning, heat);
        match vulnerability {
            Some(_) if wanted == 1.0 => {
                commands.entity(entity).remove::<(Vulnerability, Exposed)>();
            }
            Some(mut current) => {
                current.set_if_neq(Vulnerability(wanted));
            }
            None if wanted != 1.0 => {
                commands
                    .entity(entity)
                    .insert((Vulnerability(wanted), Exposed));
            }
            None => {}
        }
    }
}
