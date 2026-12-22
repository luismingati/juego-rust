use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::board::Board;
use crate::board::doctrines::pending_doctrine;
use crate::board::levels::pending_specialization;
use crate::board::refinements::pending_refinement;
use crate::cards::decree_choice::DecreeChoice;
use crate::meta::omens::OmenChoice;
use crate::rounds::RunPhase;
use crate::rounds::ark::Ark;
use crate::rounds::audience::Audience;
use crate::rounds::trait_choice::TraitChoice;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PendingDecision {
    Omen,
    Audience,
    Trait,
    Decree,
    Ark,
    Refinement,
    Specialization,
    Doctrine,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hold {
    Planning,
    Battle,
}

impl PendingDecision {
    pub const COUNT: usize = 8;
    pub const QUEUE: [(Self, Hold); Self::COUNT] = [
        (Self::Omen, Hold::Planning),
        (Self::Audience, Hold::Planning),
        (Self::Trait, Hold::Planning),
        (Self::Decree, Hold::Planning),
        (Self::Ark, Hold::Planning),
        (Self::Refinement, Hold::Battle),
        (Self::Specialization, Hold::Battle),
        (Self::Doctrine, Hold::Battle),
    ];

    pub fn in_order() -> impl Iterator<Item = Self> {
        Self::QUEUE.into_iter().map(|(decision, _)| decision)
    }

    pub fn hint(self) -> &'static str {
        match self {
            Self::Omen => {
                "Escolha o Presságio ou recuse: nada mais pode ser feito antes da resposta"
            }
            Self::Audience => "Responda à Audiência: nada mais pode ser feito antes da resposta",
            Self::Trait => "Escolha o Traço: nada mais pode ser feito antes da resposta",
            Self::Decree => "Escolha o Decreto: nada mais pode ser feito antes da resposta",
            Self::Ark => {
                "Abra a Arca antes de batalhar: nada mais pode ser feito antes da resposta"
            }
            Self::Refinement => "Escolha o Aprimoramento: só o \"Batalhar\" espera a resposta",
            Self::Specialization => "Escolha a Especialização: só o \"Batalhar\" espera a resposta",
            Self::Doctrine => "Escolha a Doutrina: só o \"Batalhar\" espera a resposta",
        }
    }
}

fn first_waiting(waits: impl Fn(PendingDecision) -> bool) -> Option<PendingDecision> {
    PendingDecision::in_order().find(|decision| waits(*decision))
}

fn planning_held(waits: impl Fn(PendingDecision) -> bool) -> bool {
    PendingDecision::QUEUE
        .into_iter()
        .any(|(decision, hold)| hold == Hold::Planning && waits(decision))
}

fn building_waits(decision: PendingDecision, board: &Board) -> bool {
    match decision {
        PendingDecision::Refinement => pending_refinement(board).is_some(),
        PendingDecision::Specialization => pending_specialization(board).is_some(),
        PendingDecision::Doctrine => pending_doctrine(board).is_some(),
        PendingDecision::Omen
        | PendingDecision::Audience
        | PendingDecision::Trait
        | PendingDecision::Decree
        | PendingDecision::Ark => false,
    }
}

struct RunChoices<'a> {
    omen_choice: &'a OmenChoice,
    audience: &'a Audience,
    trait_choice: &'a TraitChoice,
    decree_choice: &'a DecreeChoice,
    ark: &'a Ark,
}

impl RunChoices<'_> {
    fn waits(&self, decision: PendingDecision) -> bool {
        match decision {
            PendingDecision::Omen => self.omen_choice.pending(),
            PendingDecision::Audience => self.audience.pending(),
            PendingDecision::Trait => self.trait_choice.pending(),
            PendingDecision::Decree => self.decree_choice.pending(),
            PendingDecision::Ark => self.ark.pending(),
            PendingDecision::Refinement
            | PendingDecision::Specialization
            | PendingDecision::Doctrine => false,
        }
    }

    fn next(&self, board: &Board) -> Option<PendingDecision> {
        first_waiting(|decision| self.waits(decision) || building_waits(decision, board))
    }
}

#[derive(SystemParam)]
pub struct Decisions<'w> {
    omen_choice: Res<'w, OmenChoice>,
    audience: Res<'w, Audience>,
    trait_choice: Res<'w, TraitChoice>,
    decree_choice: Res<'w, DecreeChoice>,
    ark: Res<'w, Ark>,
}

impl Decisions<'_> {
    fn choices(&self) -> RunChoices<'_> {
        RunChoices {
            omen_choice: &self.omen_choice,
            audience: &self.audience,
            trait_choice: &self.trait_choice,
            decree_choice: &self.decree_choice,
            ark: &self.ark,
        }
    }

    pub fn next(&self, board: &Board) -> Option<PendingDecision> {
        self.choices().next(board)
    }

    pub fn hold_planning(&self) -> bool {
        let choices = self.choices();
        planning_held(|decision| choices.waits(decision))
    }
}

pub fn its_turn(
    decision: PendingDecision,
) -> impl Fn(Res<State<RunPhase>>, Decisions, Res<Board>) -> bool + Clone {
    move |phase, decisions, board| {
        *phase.get() == RunPhase::Planning && decisions.next(&board) == Some(decision)
    }
}

#[derive(SystemParam)]
pub struct PlanningOrders<'w, 's, M: Message> {
    requests: MessageReader<'w, 's, M>,
    decisions: Decisions<'w>,
}

impl<M: Message> PlanningOrders<'_, '_, M> {
    pub fn read(&mut self) -> impl Iterator<Item = &M> {
        let refused = self.decisions.hold_planning();
        self.requests.read().filter(move |_| !refused)
    }
}

#[cfg(any(test, feature = "sim"))]
pub fn pending_decision(world: &World) -> Option<PendingDecision> {
    let choices = RunChoices {
        omen_choice: world.resource::<OmenChoice>(),
        audience: world.resource::<Audience>(),
        trait_choice: world.resource::<TraitChoice>(),
        decree_choice: world.resource::<DecreeChoice>(),
        ark: world.resource::<Ark>(),
    };
    choices.next(world.resource::<Board>())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::doctrines::{Doctrine, adopt};
    use crate::board::levels::{Specialization, specialize};
    use crate::board::refinements::{Refinement, RefinementSlot, refine};
    use crate::board::{Construction, ConstructionKind, Lot};

    fn next_building(board: &Board) -> Option<PendingDecision> {
        first_waiting(|decision| building_waits(decision, board))
    }

    #[test]
    fn with_everything_pending_the_choices_leave_one_by_one_in_the_fixed_order() {
        use PendingDecision::{
            Ark, Audience, Decree, Doctrine, Omen, Refinement, Specialization, Trait,
        };
        let mut waiting = vec![
            Doctrine,
            Refinement,
            Ark,
            Decree,
            Omen,
            Audience,
            Specialization,
            Trait,
        ];
        let mut answered = Vec::new();
        while let Some(next) = first_waiting(|decision| waiting.contains(&decision)) {
            waiting.retain(|decision| *decision != next);
            answered.push(next);
        }
        assert_eq!(
            answered,
            [
                Omen,
                Audience,
                Trait,
                Decree,
                Ark,
                Refinement,
                Specialization,
                Doctrine
            ]
        );
        assert!(waiting.is_empty());
    }

    #[test]
    fn the_run_choices_hold_the_planning_and_the_building_ones_only_the_battle() {
        for (decision, hold) in PendingDecision::QUEUE {
            assert_eq!(
                planning_held(|waiting| waiting == decision),
                hold == Hold::Planning
            );
            let held = match hold {
                Hold::Planning => "nada mais",
                Hold::Battle => "só o \"Batalhar\"",
            };
            assert!(decision.hint().contains(held), "{}", decision.hint());
        }
        assert_eq!(first_waiting(|_| false), None);
    }

    #[test]
    fn the_refinement_comes_before_the_specialization() {
        let mut board = Board::starting();
        assert_eq!(next_building(&board), None);
        let lot = Lot::new(0, 0);
        let ripe = Construction {
            refinement: RefinementSlot::Offered([Refinement::Cadence, Refinement::Reach]),
            ..Construction::at_level(ConstructionKind::Archery, 3)
        };
        board.place(lot, ripe);
        assert_eq!(next_building(&board), Some(PendingDecision::Refinement));
        board.place(lot, refine(ripe, Refinement::Reach).unwrap());
        assert_eq!(next_building(&board), Some(PendingDecision::Specialization));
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
        assert_eq!(next_building(&board), Some(PendingDecision::Doctrine));
        assert!(PendingDecision::Doctrine.hint().contains("Doutrina"));
        board.place(lot, adopt(ripe, Doctrine::Ember).expect("a doctrine"));
        assert_eq!(next_building(&board), None);
    }
}
