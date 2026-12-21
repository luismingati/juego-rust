use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::board::Board;
use crate::board::doctrines::pending_doctrine;
use crate::board::levels::pending_specialization;
use crate::board::refinements::pending_refinement;
use crate::cards::decree_choice::DecreeChoice;
use crate::rounds::trait_choice::TraitChoice;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PendingDecision {
    Trait,
    Decree,
    Refinement,
    Specialization,
    Doctrine,
}

impl PendingDecision {
    pub fn hint(self) -> &'static str {
        match self {
            Self::Trait => "Escolha o Traço antes de batalhar",
            Self::Decree => "Escolha o Decreto antes de batalhar",
            Self::Refinement => "Escolha o Aprimoramento antes de batalhar",
            Self::Specialization => "Escolha a Especialização antes de batalhar",
            Self::Doctrine => "Escolha a Doutrina antes de batalhar",
        }
    }
}

fn reward_decision(
    trait_choice: &TraitChoice,
    decree_choice: &DecreeChoice,
) -> Option<PendingDecision> {
    if trait_choice.pending() {
        Some(PendingDecision::Trait)
    } else if decree_choice.pending() {
        Some(PendingDecision::Decree)
    } else {
        None
    }
}

fn building_decision(board: &Board) -> Option<PendingDecision> {
    if pending_refinement(board).is_some() {
        Some(PendingDecision::Refinement)
    } else if pending_specialization(board).is_some() {
        Some(PendingDecision::Specialization)
    } else if pending_doctrine(board).is_some() {
        Some(PendingDecision::Doctrine)
    } else {
        None
    }
}

#[derive(SystemParam)]
pub struct Decisions<'w> {
    trait_choice: Res<'w, TraitChoice>,
    decree_choice: Res<'w, DecreeChoice>,
}

impl Decisions<'_> {
    fn reward(&self) -> Option<PendingDecision> {
        reward_decision(&self.trait_choice, &self.decree_choice)
    }

    pub fn next(&self, board: &Board) -> Option<PendingDecision> {
        self.reward().or_else(|| building_decision(board))
    }
}

#[derive(SystemParam)]
pub struct PlanningOrders<'w, 's, M: Message> {
    requests: MessageReader<'w, 's, M>,
    decisions: Decisions<'w>,
}

impl<M: Message> PlanningOrders<'_, '_, M> {
    pub fn read(&mut self) -> impl Iterator<Item = &M> {
        let refused = self.decisions.reward().is_some();
        self.requests.read().filter(move |_| !refused)
    }
}

#[cfg(any(test, feature = "sim"))]
pub fn pending_decision(world: &World) -> Option<PendingDecision> {
    let trait_choice = world.resource::<TraitChoice>();
    let decree_choice = world.resource::<DecreeChoice>();
    reward_decision(trait_choice, decree_choice)
        .or_else(|| building_decision(world.resource::<Board>()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::doctrines::{Doctrine, adopt};
    use crate::board::levels::{Specialization, specialize};
    use crate::board::refinements::{Refinement, RefinementSlot, refine};
    use crate::board::{Construction, ConstructionKind, Lot};

    #[test]
    fn the_refinement_comes_before_the_specialization() {
        let mut board = Board::starting();
        assert_eq!(building_decision(&board), None);
        let lot = Lot::new(0, 0);
        let ripe = Construction {
            refinement: RefinementSlot::Offered([Refinement::Cadence, Refinement::Reach]),
            ..Construction::at_level(ConstructionKind::Archery, 3)
        };
        board.place(lot, ripe);
        assert_eq!(building_decision(&board), Some(PendingDecision::Refinement));
        board.place(lot, refine(ripe, Refinement::Reach).unwrap());
        assert_eq!(
            building_decision(&board),
            Some(PendingDecision::Specialization)
        );
    }

    #[test]
    fn a_level_5_construction_specialized_waits_for_its_doctrine() {
        let mut board = Board::starting();
        let lot = Lot::new(0, 0);
        let ripe = specialize(
            Construction::at_level(ConstructionKind::Archery, 5),
            Specialization::FireArrows,
        )
        .expect("an archery that specializes");
        board.place(lot, ripe);
        assert_eq!(building_decision(&board), Some(PendingDecision::Doctrine));
        assert!(PendingDecision::Doctrine.hint().contains("Doutrina"));
        board.place(lot, adopt(ripe, Doctrine::Ember).expect("a doctrine"));
        assert_eq!(building_decision(&board), None);
    }
}
