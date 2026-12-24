use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::board::millstone::grind_troops;
use crate::board::multipliers::{RunSources, RunState};
use crate::board::sheet::{squad_figures, tower_shot};
use crate::board::squads::fielded_squads;
use crate::board::{Board, ConstructionKind};
use crate::core::balance::Balance;
use crate::economy::Treasury;
use crate::economy::hoard::{Hoard, hoard_in_effect};
use crate::game::GameSet;
use crate::meta::loadout::RunLoadout;
use crate::rounds::RunPhase;
use crate::rounds::embargo::{Embargo, TodaysEmbargo};
use crate::units::battle_cry::{BattleCry, FormationStep};

pub struct ReferenceBlowPlugin;

impl Plugin for ReferenceBlowPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<BlowAtTheCry>()
            .add_systems(OnEnter(RunPhase::Battle), forget_the_blow)
            .add_systems(OnExit(RunPhase::Battle), forget_the_blow)
            .add_systems(
                FixedUpdate,
                measure_the_blow
                    .in_set(GameSet::Ai)
                    .after(FormationStep)
                    .after(grind_troops),
            );
    }
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct BlowAtTheCry(Option<f32>);

pub fn strongest_blow<'a>(
    board: &Board,
    run: impl Into<RunSources<'a>>,
    balance: &Balance,
    loadout: &RunLoadout,
    gold: u32,
    embargo: Option<Embargo>,
) -> f32 {
    let run = run.into();
    let squads = fielded_squads(board, run, loadout, gold, balance, embargo);
    let blades = squads
        .iter()
        .filter_map(|fielded| squad_figures(board, fielded, balance)?.damage);
    let shots = board
        .constructions()
        .filter(|(_, construction)| construction.kind == ConstructionKind::Tower)
        .filter_map(|(lot, _)| tower_shot(board, run, lot, balance, embargo));
    blades.chain(shots).fold(0.0, f32::max)
}

#[derive(SystemParam)]
pub struct ReferenceBlow<'w> {
    at_the_cry: Res<'w, BlowAtTheCry>,
    board: Res<'w, Board>,
    run: RunState<'w>,
    balance: Res<'w, Balance>,
    loadout: Res<'w, RunLoadout>,
    treasury: Res<'w, Treasury>,
    hoard: Res<'w, Hoard>,
    phase: Res<'w, State<RunPhase>>,
    embargo: TodaysEmbargo<'w>,
}

impl ReferenceBlow<'_> {
    pub fn damage(&self) -> f32 {
        self.at_the_cry.0.unwrap_or_else(|| self.of_the_board())
    }

    fn of_the_board(&self) -> f32 {
        strongest_blow(
            &self.board,
            self.run.sources(),
            &self.balance,
            &self.loadout,
            hoard_in_effect(*self.phase.get(), self.treasury.gold, self.hoard.gold),
            self.embargo.get(),
        )
    }
}

fn forget_the_blow(mut at_the_cry: ResMut<BlowAtTheCry>) {
    at_the_cry.0 = None;
}

pub fn measure_the_blow(
    mut cries: MessageReader<BattleCry>,
    mut blow: ParamSet<(ReferenceBlow, ResMut<BlowAtTheCry>)>,
) {
    if cries.read().count() == 0 {
        return;
    }
    let measured = blow.p0().of_the_board();
    blow.p1().0 = Some(measured);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::influence::UpgradeKind;
    use crate::board::{Construction, ConstructionKind, Lot, STARTING_SIZE};
    use crate::cards::decrees::{Decree, Decrees};
    use crate::economy::hoard::mercenary_factor;

    const CORNER: Lot = Lot::new(0, 0);
    const MIDDLE: Lot = Lot::new(1, 1);
    const EAST: Lot = Lot::new(2, 2);

    fn at_level(kind: ConstructionKind, level: u8) -> Construction {
        Construction {
            level,
            ..Construction::new(kind)
        }
    }

    fn board_with(contents: &[(Lot, Construction)]) -> Board {
        let mut board = Board::new(STARTING_SIZE);
        for (lot, construction) in contents {
            board.place(*lot, *construction);
        }
        board
    }

    const GOLD: u32 = 1_000;

    fn blow_of(board: &Board, decrees: &[Decree], embargo: Option<Embargo>) -> f32 {
        let decrees = Decrees::with(decrees);
        let (balance, loadout) = (Balance::default(), RunLoadout::default());
        strongest_blow(board, &decrees, &balance, &loadout, GOLD, embargo)
    }

    fn assert_close(found: f32, expected: f32) {
        assert!((found - expected).abs() < 1e-3, "{found} != {expected}");
    }

    #[test]
    fn the_strongest_squad_or_tower_gives_the_blow() {
        use ConstructionKind::{Barracks, Lancery, Market, Monastery, Tower};
        let squads = board_with(&[
            (CORNER, at_level(Barracks, 1)),
            (EAST, at_level(Lancery, 1)),
        ]);
        assert_close(blow_of(&squads, &[], None), 20.0);
        let towers = board_with(&[(CORNER, at_level(Tower, 1)), (EAST, at_level(Tower, 3))]);
        assert_close(blow_of(&towers, &[], None), 18.0);
        let idle = board_with(&[
            (CORNER, at_level(Monastery, 3)),
            (EAST, at_level(Market, 1)),
        ]);
        assert_eq!(blow_of(&idle, &[], None), 0.0);
        assert_eq!(blow_of(&board_with(&[]), &[], None), 0.0);
    }

    #[test]
    fn level_and_multipliers_count_but_the_factors_of_each_troop_do_not() {
        let mut board = board_with(&[(MIDDLE, at_level(ConstructionKind::Barracks, 3))]);
        assert_close(blow_of(&board, &[], None), 12.0 * 1.3);
        board.place_upgrade(Lot::new(0, 1), UpgradeKind::Arsenal);
        let armed = blow_of(&board, &[], None);
        assert_close(armed, 12.0 * 1.3 * 1.5);
        let per_troop = [Decree::Fury, Decree::BloodPact, Decree::Mercenaries];
        let mercenaries = Decrees::with(&[Decree::Mercenaries]);
        assert!(mercenary_factor(GOLD, 0, &mercenaries, &Balance::default().hoard) > 1.0);
        assert_close(blow_of(&board, &per_troop, None), armed);
    }

    #[test]
    fn troops_past_the_cap_give_their_extra_force_to_the_blow() {
        let board = board_with(&[(MIDDLE, at_level(ConstructionKind::Barracks, 1))]);
        let mut balance = Balance::default();
        balance.limits.max_allied_troops = 1;
        let (decrees, loadout) = (Decrees::default(), RunLoadout::default());
        let troops = balance.board.squad_size(crate::units::UnitKind::Warrior, 1) as f32;
        let blow = strongest_blow(&board, &decrees, &balance, &loadout, 0, None);
        assert!(troops > 1.0);
        assert_close(blow, 12.0 * troops);
    }

    #[test]
    fn a_construction_silenced_by_the_embargo_gives_no_blow() {
        let board = board_with(&[
            (CORNER, at_level(ConstructionKind::Barracks, 1)),
            (EAST, at_level(ConstructionKind::Tower, 3)),
        ]);
        assert_close(blow_of(&board, &[], Some(Embargo::MuteTowers)), 12.0);
        assert_close(blow_of(&board, &[], Some(Embargo::ClosedFlank)), 12.0);
    }
}
