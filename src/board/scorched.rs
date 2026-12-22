use bevy::prelude::*;

use crate::board::seniority::leader;
use crate::board::{Board, Construction, Lot};
use crate::cards::expiry::expire_ephemerals;
use crate::core::balance::Balance;
use crate::meta::loadout::RunLoadout;
use crate::meta::trials::Trial;
use crate::rounds::enemy_choice::offer_factions;
use crate::rounds::restart::RunSetup;
use crate::rounds::{RunPhase, begin_spoils};

pub struct ScorchedPlugin;

impl Plugin for ScorchedPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ScorchedEarth>()
            .add_systems(RunSetup, forget_the_fire)
            .add_systems(
                OnEnter(RunPhase::Spoils),
                scorch_the_strongest
                    .after(begin_spoils)
                    .after(expire_ephemerals)
                    .after(offer_factions),
            );
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scorched {
    pub lot: Lot,
    pub before: Construction,
    pub left: u8,
}

impl Scorched {
    pub fn line(&self) -> String {
        format!(
            "Terra arrasada: {} caiu do nível {} para o {}",
            self.before.kind.name(),
            self.before.level,
            self.left
        )
    }
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScorchedEarth(pub Option<Scorched>);

impl ScorchedEarth {
    pub fn board_in_battle(&self, board: &Board) -> Board {
        let mut fought = board.clone();
        if let Some(scorched) = self.0 {
            fought.place(scorched.lot, scorched.before);
        }
        fought
    }
}

pub fn scorch(board: &mut Board, levels: u8) -> Option<Scorched> {
    let (lot, before) = leader(board, |_| true)?;
    let left = before.level.saturating_sub(levels).max(1);
    if left >= before.level {
        return None;
    }
    board.place(
        lot,
        Construction {
            level: left,
            ..before
        },
    );
    Some(Scorched { lot, before, left })
}

fn forget_the_fire(mut scorched: ResMut<ScorchedEarth>) {
    *scorched = ScorchedEarth::default();
}

pub fn scorch_the_strongest(
    balance: Res<Balance>,
    loadout: Res<RunLoadout>,
    mut board: ResMut<Board>,
    mut scorched: ResMut<ScorchedEarth>,
) {
    if loadout.trial == Some(Trial::ScorchedEarth) {
        let levels = u8::try_from(balance.trials.scorched_levels).unwrap_or(u8::MAX);
        *scorched = ScorchedEarth(scorch(&mut board, levels));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::ConstructionKind::{self, Archery, Barracks, Market};
    use crate::board::doctrines::{Doctrine, awaits_doctrine, has_apex};
    use crate::board::levels::{Specialization, awaits_specialization, pending_specialization};
    use crate::board::refinements::{Refinement, RefinementSlot, offer_refinement};
    use crate::board::seniority::leading_lot;
    use crate::board::squads::SquadMember;
    use crate::core::rng::GameRng;
    use crate::core::sim::Sim;
    use crate::rounds::StartBattle;

    const FIRST: Lot = Lot::new(0, 0);
    const SECOND: Lot = Lot::new(2, 0);

    fn board_of(built: &[(Lot, ConstructionKind, u8)]) -> Board {
        let mut board = Board::new(UVec2::new(3, 3));
        for (lot, kind, level) in built {
            board.place(*lot, Construction::at_level(*kind, *level));
        }
        board
    }

    fn levels(board: &Board) -> [u8; 2] {
        [FIRST, SECOND].map(|lot| board.construction(lot).unwrap().level)
    }

    #[test]
    fn the_strongest_construction_loses_a_level_of_any_kind() {
        let mut board = board_of(&[(FIRST, Barracks, 2), (SECOND, Market, 4)]);
        let scorched = scorch(&mut board, 1).unwrap();
        assert_eq!(levels(&board), [2, 3]);
        assert_eq!(
            scorched.line(),
            "Terra arrasada: Mercado caiu do nível 4 para o 3"
        );
        assert_eq!(
            levels(&ScorchedEarth(Some(scorched)).board_in_battle(&board)),
            [2, 4]
        );
    }

    #[test]
    fn nothing_falls_below_the_first_level() {
        let mut board = board_of(&[(FIRST, Barracks, 1), (SECOND, Market, 1)]);
        assert_eq!(scorch(&mut board, 1), None);
        assert_eq!(levels(&board), [1, 1]);
        assert_eq!(scorch(&mut Board::new(UVec2::new(3, 3)), 1), None);
    }

    #[test]
    fn a_tie_takes_the_oldest_even_after_a_move() {
        let mut board = board_of(&[(SECOND, Barracks, 3), (FIRST, Market, 3)]);
        assert_eq!(scorch(&mut board.clone(), 1).unwrap().lot, SECOND);
        board.swap(FIRST, SECOND);
        assert_eq!(scorch(&mut board, 1).unwrap().lot, FIRST);
        assert_eq!(levels(&board), [2, 3]);
    }

    #[test]
    fn the_fire_and_the_embargo_agree_on_who_came_first() {
        let mut board = board_of(&[(SECOND, Barracks, 3), (FIRST, Barracks, 3)]);
        for _ in 0..2 {
            let burnt = scorch(&mut board.clone(), 1).map(|burnt| burnt.lot);
            assert_eq!(burnt, leading_lot(&board, Barracks));
            board.swap(FIRST, SECOND);
        }
    }

    #[test]
    fn the_choices_already_made_stay_and_do_not_open_again() {
        let mut board = Board::new(UVec2::new(3, 3));
        let veteran = Construction {
            level: 8,
            doctrine: Some(Doctrine::Ricochet),
            refinement: RefinementSlot::Chosen(Refinement::Reach),
            ..Construction::specialized(Archery, Specialization::PiercingArrows)
        };
        board.place(FIRST, veteran);
        assert!(has_apex(veteran));
        scorch(&mut board, 1);
        let fallen = board.construction(FIRST).unwrap();
        assert!(!has_apex(fallen));
        assert_eq!(Construction { level: 8, ..fallen }, veteran);
        for _ in 0..6 {
            scorch(&mut board, 1);
        }
        let low = board.construction(FIRST).unwrap();
        assert_eq!(low.level, 1);
        assert_eq!(Construction { level: 8, ..low }, veteran);
        for level in 2..=8 {
            let back = Construction { level, ..low };
            assert!(!awaits_specialization(back) && !awaits_doctrine(back));
            assert_eq!(offer_refinement(back, &mut GameRng::seeded(1)), back);
        }
    }

    #[test]
    fn a_choice_not_made_waits_for_the_level_to_return() {
        let mut board = board_of(&[(FIRST, Barracks, 3)]);
        assert!(pending_specialization(&board).is_some());
        scorch(&mut board, 1);
        assert!(pending_specialization(&board).is_none());
        let offered = RefinementSlot::Offered([Refinement::Health, Refinement::Damage]);
        let pending = Construction {
            refinement: offered,
            ..Construction::at_level(Barracks, 2)
        };
        board.place(FIRST, pending);
        scorch(&mut board, 1);
        assert_eq!(board.construction(FIRST).unwrap().refinement, offered);
    }

    fn spoils_under(trial: Option<Trial>) -> Sim {
        let mut sim = Sim::new_run();
        sim.step();
        sim.world_mut().resource_mut::<RunLoadout>().trial = trial;
        let mut board = Board::new(UVec2::new(3, 3));
        board.place(
            FIRST,
            Construction::specialized(Barracks, Specialization::Berserkers),
        );
        sim.world_mut().insert_resource(board);
        sim.world_mut()
            .resource_mut::<NextState<RunPhase>>()
            .set(RunPhase::Spoils);
        sim.step();
        sim
    }

    #[test]
    fn the_spoils_burn_a_level_only_in_the_trial() {
        let level = |sim: &Sim| sim.resource::<Board>().construction(FIRST).unwrap().level;
        let calm = spoils_under(None);
        assert_eq!(level(&calm), 3);
        assert_eq!(calm.resource::<ScorchedEarth>().0, None);
        let burnt = spoils_under(Some(Trial::ScorchedEarth));
        assert_eq!(level(&burnt), 2);
        assert_eq!(burnt.resource::<ScorchedEarth>().0.unwrap().left, 2);
    }

    #[test]
    fn a_specialization_still_fights_below_its_level() {
        let mut sim = spoils_under(Some(Trial::ScorchedEarth));
        sim.world_mut()
            .resource_mut::<NextState<RunPhase>>()
            .set(RunPhase::Planning);
        sim.step();
        sim.world_mut().write_message(StartBattle);
        sim.run_until(1.0, |sim| sim.count::<SquadMember>() > 0);
        sim.step();
        assert!(sim.count::<crate::board::specializations::Berserk>() > 0);
    }

    #[test]
    fn a_defeat_burns_nothing() {
        let mut sim = Sim::new_run();
        sim.step();
        sim.world_mut().resource_mut::<RunLoadout>().trial = Some(Trial::ScorchedEarth);
        sim.world_mut()
            .insert_resource(board_of(&[(FIRST, Barracks, 2), (SECOND, Market, 1)]));
        for phase in [RunPhase::Battle, RunPhase::Defeat] {
            sim.world_mut()
                .resource_mut::<NextState<RunPhase>>()
                .set(phase);
            sim.step();
        }
        assert_eq!(levels(&sim.resource::<Board>()), [2, 1]);
    }
}
