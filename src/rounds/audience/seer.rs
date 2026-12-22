use bevy::prelude::*;

use crate::board::doctrines::ApexReached;
use crate::board::raising::{levels_left, raise_on_board};
use crate::board::{Board, Lot};
use crate::core::balance::Balance;
use crate::core::rng::GameRng;
use crate::rounds::audience::Tidings;
use crate::rounds::enemy_choice::deliver_reward;
use crate::rounds::{RoundState, RunPhase};

pub struct SeerPlugin;

impl Plugin for SeerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SeerMarks>().add_systems(
            OnEnter(RunPhase::Planning),
            fulfill_marks.after(deliver_reward),
        );
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Promise {
    Level,
    Double,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SeerMark {
    pub lot: Lot,
    pub promise: Promise,
}

#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct SeerMarks {
    marks: Vec<SeerMark>,
}

impl SeerMarks {
    pub fn mark(&mut self, lots: &[Lot], promise: Promise) {
        self.marks
            .extend(lots.iter().map(|lot| SeerMark { lot: *lot, promise }));
    }

    pub fn iter(&self) -> impl Iterator<Item = SeerMark> + '_ {
        self.marks.iter().copied()
    }

    pub fn is_empty(&self) -> bool {
        self.marks.is_empty()
    }
}

pub fn seer_day(position: u32, state: &RoundState) -> u32 {
    state.today().round_of(position)
}

fn fulfill(
    mark: SeerMark,
    levels: u8,
    board: &mut Board,
    rng: &mut GameRng,
) -> (String, Option<ApexReached>) {
    let lost = "A marca da Vidente se perdeu".to_string();
    let Some(construction) = board.construction(mark.lot) else {
        return (lost, None);
    };
    let name = construction.kind.name();
    match mark.promise {
        Promise::Level if levels_left(construction) == 0 => (lost, None),
        Promise::Level => {
            let apex = raise_on_board(board, mark.lot, levels, rng);
            let text = format!("A Vidente cumpriu: {name} subiu {levels} nível");
            (text, apex)
        }
        Promise::Double if construction.kind.troop().is_none() => (lost, None),
        Promise::Double => {
            board.double_squad(mark.lot);
            let text = format!("A Vidente cumpriu: {name} com o dobro de tropas");
            (text, None)
        }
    }
}

pub fn fulfill_marks(
    balance: Res<Balance>,
    round: Res<RoundState>,
    mut marks: ResMut<SeerMarks>,
    mut board: ResMut<Board>,
    mut rng: ResMut<GameRng>,
    mut apex: MessageWriter<ApexReached>,
    mut tidings: MessageWriter<Tidings>,
) {
    if marks.is_empty() || round.today().position < balance.pacts.seer_position {
        return;
    }
    for mark in std::mem::take(&mut marks.marks) {
        let (text, reached) = fulfill(mark, balance.pacts.seer_levels, &mut board, &mut rng);
        tidings.write(Tidings(text));
        if let Some(reached) = reached {
            apex.write(reached);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::demolition::Demolish;
    use crate::board::influence::UpgradeKind;
    use crate::board::levels::MoveConstruction;
    use crate::board::squads::fielded_squads;
    use crate::board::{Construction, ConstructionKind};
    use crate::cards::decrees::Decrees;
    use crate::core::sim::Sim;
    use crate::economy::Treasury;
    use crate::meta::loadout::RunLoadout;
    use crate::rounds::audience::drill::{DAY, plan_day, run_on};
    use crate::rounds::decisions::{PendingDecision, pending_decision};

    const LOT: Lot = Lot::new(0, 0);

    fn marked(promise: Promise, construction: Option<Construction>) -> Sim {
        let mut sim = run_on(DAY);
        sim.world_mut()
            .resource_mut::<SeerMarks>()
            .mark(&[LOT], promise);
        if let Some(construction) = construction {
            sim.world_mut()
                .resource_mut::<Board>()
                .place(LOT, construction);
        }
        sim
    }

    fn built(sim: &Sim) -> Option<Construction> {
        sim.resource::<Board>().construction(LOT)
    }

    #[test]
    fn the_mark_acts_on_the_tenth_day_and_opens_the_choices_of_the_level() {
        let archery = Construction::at_level(ConstructionKind::Archery, 2);
        let mut sim = marked(Promise::Level, Some(archery));
        plan_day(&mut sim, 9);
        assert_eq!(built(&sim).map(|archery| archery.level), Some(2));
        plan_day(&mut sim, 10);
        assert_eq!(built(&sim).map(|archery| archery.level), Some(3));
        assert_eq!(
            pending_decision(sim.world()),
            Some(PendingDecision::Specialization)
        );
        assert!(sim.resource::<SeerMarks>().is_empty());
    }

    #[test]
    fn a_delayed_calendar_pushes_the_mark_and_the_day_it_announces() {
        let archery = Construction::new(ConstructionKind::Archery);
        let mut sim = marked(Promise::Level, Some(archery));
        sim.world_mut().resource_mut::<RoundState>().postpone(1);
        assert_eq!(seer_day(10, &sim.resource::<RoundState>()), 11);
        sim.world_mut().resource_mut::<RoundState>().advance();
        assert_eq!(seer_day(10, &sim.resource::<RoundState>()), 11);
        plan_day(&mut sim, 10);
        assert_eq!(built(&sim).map(|archery| archery.level), Some(1));
        plan_day(&mut sim, 11);
        assert_eq!(built(&sim).map(|archery| archery.level), Some(2));
    }

    #[test]
    fn the_double_squad_lasts_and_moves_with_the_building() {
        let archery = Construction::new(ConstructionKind::Archery);
        let mut sim = marked(Promise::Double, Some(archery));
        let size = |sim: &Sim, lot| {
            fielded_squads(
                &sim.resource::<Board>(),
                &Decrees::default(),
                &RunLoadout::default(),
                0,
                &sim.resource::<Balance>(),
                None,
            )
            .into_iter()
            .find(|fielded| fielded.lot == lot)
            .map_or(0, |fielded| fielded.squad.size)
        };
        let plain = size(&sim, LOT);
        plan_day(&mut sim, 10);
        assert_eq!(size(&sim, LOT), 2 * plain);
        sim.world_mut().resource_mut::<Treasury>().gold = 1_000;
        let to = Lot::new(2, 2);
        sim.world_mut()
            .write_message(MoveConstruction { from: LOT, to });
        sim.step();
        sim.step();
        assert_eq!(size(&sim, to), 2 * plain);
    }

    #[test]
    fn the_mark_is_lost_on_an_empty_lot_an_upgrade_or_a_topped_house() {
        let mut empty = marked(Promise::Level, None);
        plan_day(&mut empty, 10);
        assert!(empty.resource::<SeerMarks>().is_empty());
        assert_eq!(built(&empty), None);

        let mut upgraded = marked(Promise::Double, None);
        upgraded
            .world_mut()
            .resource_mut::<Board>()
            .place_upgrade(LOT, UpgradeKind::Forge);
        plan_day(&mut upgraded, 10);
        assert!(upgraded.resource::<SeerMarks>().is_empty());

        let house = Construction::at_level(ConstructionKind::House, 3);
        let mut topped = marked(Promise::Level, Some(house));
        plan_day(&mut topped, 10);
        assert_eq!(built(&topped), Some(house));
    }

    #[test]
    fn demolishing_the_lot_keeps_the_mark_for_the_next_building() {
        let archery = Construction::new(ConstructionKind::Archery);
        let mut sim = marked(Promise::Level, Some(archery));
        sim.world_mut().write_message(Demolish { lot: LOT });
        sim.step();
        sim.step();
        assert_eq!(built(&sim), None);
        assert!(!sim.resource::<SeerMarks>().is_empty());
        let tower = Construction::new(ConstructionKind::Tower);
        sim.world_mut().resource_mut::<Board>().place(LOT, tower);
        plan_day(&mut sim, 10);
        assert_eq!(built(&sim).map(|tower| tower.level), Some(2));
    }

    #[test]
    fn the_mark_stays_on_the_lot_when_the_board_grows() {
        let mut sim = marked(Promise::Level, None);
        sim.world_mut().resource_mut::<Board>().expand();
        let marks: Vec<Lot> = sim.resource::<SeerMarks>().iter().map(|m| m.lot).collect();
        assert_eq!(marks, [LOT]);
    }
}
