use bevy::prelude::*;

use crate::board::seniority::leading_lots;
use crate::board::view::ribbon_label;
use crate::board::{Board, Lot, Squad, building_base};
use crate::core::balance::Balance;
use crate::core::text::times;
use crate::meta::loadout::RunLoadout;
use crate::meta::omens::{Omen, OmenBalance};
use crate::rounds::RunPhase;

pub struct FirstbornsViewPlugin;

impl Plugin for FirstbornsViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, mark_firstborns);
    }
}

pub fn firstborn_lots(board: &Board) -> Vec<Lot> {
    leading_lots(board)
        .filter(|(kind, _)| kind.troop().is_some())
        .map(|(_, lot)| lot)
        .collect()
}

pub fn firstborn_size(size: u32, eldest: bool, balance: &OmenBalance) -> u32 {
    match eldest {
        true => (size as f32 * balance.firstborn_growth).ceil() as u32,
        false => size.div_ceil(balance.younger_cut),
    }
}

pub fn firstborn_squad(
    squad: Squad,
    board: &Board,
    lot: Lot,
    loadout: &RunLoadout,
    balance: &OmenBalance,
) -> Squad {
    if !loadout.has_omen(Omen::Firstborn) {
        return squad;
    }
    let eldest = firstborn_lots(board).contains(&lot);
    Squad {
        size: firstborn_size(squad.size, eldest, balance),
        ..squad
    }
}

#[derive(Component)]
struct FirstbornMark;

const MARK_OFFSET: Vec3 = Vec3::new(0.0, 92.0, 40.0);

fn mark_firstborns(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    phase: Res<State<RunPhase>>,
    board: Res<Board>,
    loadout: Res<RunLoadout>,
    balance: Res<Balance>,
    marks: Query<Entity, With<FirstbornMark>>,
) {
    if !phase.is_changed() && !board.is_changed() && !loadout.is_changed() {
        return;
    }
    for mark in &marks {
        commands.entity(mark).despawn();
    }
    if *phase.get() != RunPhase::Planning || !loadout.has_omen(Omen::Firstborn) {
        return;
    }
    let label = times(balance.omens.firstborn_growth);
    for lot in firstborn_lots(&board) {
        let base = building_base(board.size(), lot).extend(0.0);
        ribbon_label(&mut commands, &asset_server, &label, "blue").insert((
            FirstbornMark,
            Transform::from_translation(base + MARK_OFFSET),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::levels::Specialization;
    use crate::board::refinements::{Refinement, RefinementSlot};
    use crate::board::squads::{SquadMember, fielded_squads};
    use crate::board::{Construction, ConstructionKind};
    use crate::cards::decrees::Decrees;
    use crate::cards::fusions::Fusion;
    use crate::cards::seals::Seal;
    use crate::core::sim::Sim;
    use crate::rounds::StartBattle;

    const FIRST: Lot = Lot::new(2, 0);
    const SECOND: Lot = Lot::new(0, 0);
    const THIRD: Lot = Lot::new(1, 2);
    const CENTER: Lot = Lot::new(1, 1);

    fn barracks(level: u8) -> Construction {
        Construction::at_level(ConstructionKind::Barracks, level)
    }

    fn settled(level: u8) -> Construction {
        Construction {
            specialization: (level >= 3).then_some(Specialization::Berserkers),
            refinement: RefinementSlot::Chosen(Refinement::Health),
            ..barracks(level)
        }
    }

    fn board_of(built: &[(Lot, Construction)]) -> Board {
        let mut board = Board::default();
        for (lot, construction) in built {
            board.place(*lot, *construction);
        }
        board
    }

    #[test]
    fn the_firstborns_are_the_top_level_of_each_troop_kind_and_the_oldest_breaks_the_tie() {
        let mut board = board_of(&[
            (FIRST, barracks(2)),
            (SECOND, barracks(2)),
            (THIRD, Construction::new(ConstructionKind::Archery)),
            (Lot::new(0, 1), Construction::new(ConstructionKind::House)),
            (Lot::new(0, 2), Construction::new(ConstructionKind::Tower)),
            (Lot::new(2, 2), Construction::new(ConstructionKind::Market)),
        ]);
        assert_eq!(firstborn_lots(&board), [FIRST, THIRD]);
        assert!(board.swap(FIRST, Lot::new(1, 0)));
        assert_eq!(firstborn_lots(&board), [Lot::new(1, 0), THIRD]);
        board.place(SECOND, barracks(3));
        assert_eq!(firstborn_lots(&board), [SECOND, THIRD]);
    }

    #[test]
    fn the_firstborn_grows_and_the_others_shrink_rounding_up() {
        let balance = OmenBalance {
            firstborn_growth: 1.5,
            younger_cut: 2,
            ..OmenBalance::default()
        };
        let sizes = |eldest| [1, 3, 4].map(|size| firstborn_size(size, eldest, &balance));
        assert_eq!(sizes(true), [2, 5, 6]);
        assert_eq!(sizes(false), [1, 2, 2]);
    }

    fn fielded(omen: Option<Omen>, edit: impl FnOnce(&mut Balance), board: Board) -> [u32; 3] {
        let mut sim = match omen {
            Some(omen) => Sim::build_with(omen, edit),
            None => Sim::build(crate::game::Scenario::NewRun, edit),
        };
        sim.step();
        *sim.world_mut().resource_mut::<Board>() = board;
        sim.step();
        sim.world_mut().write_message(StartBattle);
        assert!(sim.run_until(1.0, |sim| sim.count::<SquadMember>() > 0));
        let members: Vec<Lot> = sim
            .world_mut()
            .query::<&SquadMember>()
            .iter(sim.world())
            .map(|member| member.lot)
            .collect();
        [FIRST, SECOND, THIRD]
            .map(|lot| members.iter().filter(|member| **member == lot).count() as u32)
    }

    fn older(size: u32) -> u32 {
        firstborn_size(size, true, &OmenBalance::default())
    }

    fn younger(size: u32) -> u32 {
        firstborn_size(size, false, &OmenBalance::default())
    }

    #[test]
    fn of_three_barracks_only_the_firstborn_grows() {
        let board = board_of(&[
            (FIRST, settled(1)),
            (SECOND, settled(3)),
            (THIRD, settled(2)),
        ]);
        let [first, second, third] = fielded(None, |_| {}, board.clone());
        assert!(first > 0 && second > 0 && third > 0);
        assert_eq!(
            fielded(Some(Omen::Firstborn), |_| {}, board),
            [younger(first), older(second), younger(third)]
        );
    }

    #[test]
    fn the_citadel_multiplies_before_and_the_cap_still_holds() {
        let mut board = board_of(&[(FIRST, settled(1)), (SECOND, settled(1))]);
        board.place(
            CENTER,
            Construction {
                specialization: Some(Specialization::RoyalGuard),
                refinement: RefinementSlot::Chosen(Refinement::Bunks),
                ..Construction::at_level(ConstructionKind::House, 3)
            },
        );
        board.place(Lot::new(1, 0), settled(3));
        assert!(board.transform(CENTER, Fusion::Citadel));
        let plain = fielded(None, |_| {}, board.clone());
        assert!(plain[0] > 0 && plain[1] > 0);
        let grown = fielded(Some(Omen::Firstborn), |_| {}, board.clone());
        assert_eq!(grown[..2], [younger(plain[0]), younger(plain[1])]);
        let capped = |balance: &mut Balance| balance.limits.max_allied_troops = 3;
        let board = board_of(&[(FIRST, settled(3))]);
        assert_eq!(fielded(Some(Omen::Firstborn), capped, board)[0], 3);
    }

    #[test]
    fn the_twin_multiplies_too_and_what_passes_the_cap_becomes_strength() {
        let mut board = board_of(&[(FIRST, settled(3)), (SECOND, settled(1))]);
        let sizes = |board: &Board, omen, balance: &Balance| -> Vec<(u32, u32, f32)> {
            let loadout = RunLoadout {
                omen,
                ..RunLoadout::default()
            };
            fielded_squads(board, &Decrees::default(), &loadout, 0, balance, None)
                .into_iter()
                .map(|fielded| (fielded.requested, fielded.squad.size, fielded.strength))
                .collect()
        };
        let mut balance = Balance::default();
        let single = sizes(&board, None, &balance);
        for lot in [FIRST, SECOND] {
            board.grant_seal(lot, Some(Seal::Twin));
        }
        let twins = sizes(&board, Some(Omen::Firstborn), &balance);
        let order: Vec<Lot> = board.constructions().map(|(lot, _)| lot).collect();
        for (index, lot) in order.into_iter().enumerate() {
            let twin = 2 * single[index].0;
            let expected = if lot == FIRST {
                older(twin)
            } else {
                younger(twin)
            };
            assert_eq!(twins[index].0, expected);
        }
        let requested: u32 = twins.iter().map(|(requested, ..)| requested).sum();
        balance.limits.max_allied_troops = requested / 2;
        let crowded = sizes(&board, Some(Omen::Firstborn), &balance);
        assert_eq!(
            crowded.iter().map(|(_, size, _)| size).sum::<u32>(),
            requested / 2
        );
        assert!(crowded.iter().all(|(.., strength)| *strength > 1.0));
    }
}
