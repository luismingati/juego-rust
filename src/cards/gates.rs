use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::cards::Refusal;
use crate::rounds::decisions::PlanningOrders;
use crate::rounds::embargo::{Embargo, TodaysEmbargo};

pub fn gates_refusal(embargo: Option<Embargo>) -> Option<Refusal> {
    (embargo == Some(Embargo::ClosedGates)).then_some(Refusal::ClosedGates)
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
