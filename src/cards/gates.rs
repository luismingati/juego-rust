use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::cards::Refusal;
use crate::cards::run_rules::RunRules;
use crate::rounds::decisions::PlanningOrders;
use crate::rounds::embargo::{Embargo, TodaysEmbargo};

pub fn gates_refusal(embargo: Option<Embargo>) -> Option<Refusal> {
    (embargo == Some(Embargo::ClosedGates)).then_some(Refusal::ClosedGates)
}

pub fn day_refusal(embargo: Option<Embargo>, rules: &RunRules) -> Option<Refusal> {
    gates_refusal(embargo).or_else(|| rules.refusal())
}

#[derive(SystemParam)]
pub struct CardOrders<'w, 's, M: Message> {
    orders: PlanningOrders<'w, 's, M>,
    embargo: TodaysEmbargo<'w>,
}

impl<M: Message> CardOrders<'_, '_, M> {
    pub fn read(&mut self) -> impl Iterator<Item = &M> {
        let refused = gates_refusal(self.embargo.get()).is_some();
        self.orders.read().filter(move |_| !refused)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_closed_gates_speak_before_the_full_day() {
        let full = RunRules {
            plays_left: Some(0),
            ..RunRules::STANDARD
        };
        let gates = Some(Embargo::ClosedGates);
        assert_eq!(day_refusal(gates, &full), Some(Refusal::ClosedGates));
        assert_eq!(day_refusal(None, &full), Some(Refusal::DayIsFull));
        assert_eq!(
            day_refusal(Some(Embargo::Silence), &RunRules::STANDARD),
            None
        );
    }
}
