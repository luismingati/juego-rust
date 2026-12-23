use crate::board::Board;
use crate::board::raising::RaiseBalance;
use crate::buildings::seal_house::{SealReserved, seal_targets};
use crate::buildings::works::{WorkDay, Works};
use crate::cards::decrees::Decrees;
use crate::cards::gates::gates_refusal;
use crate::cards::reserve::Reserve;
use crate::cards::run_rules::RunRules;
use crate::cards::seals::{Card, SealRoom};
use crate::cards::{CardCollection, Kingdom};
use crate::rounds::embargo::Embargo;
use crate::rounds::second_dawn::SecondDawn;
use crate::rounds::waves::WavePreview;
use crate::units::combat::Health;

#[derive(Clone, Debug, PartialEq)]
pub struct PlanningView {
    pub round: u32,
    pub gold: u32,
    pub hand: Vec<Option<Card>>,
    pub reserve: Vec<Option<Card>>,
    pub reroll_price: Option<u32>,
    pub raising: RaiseBalance,
    pub board: Board,
    pub decrees: Decrees,
    pub powers: CardCollection,
    pub castle: Health,
    pub wave: Option<WavePreview>,
    pub interest_goal: u32,
    pub works: Works,
    pub rules: RunRules,
    pub embargo: Option<Embargo>,
    pub reigning: bool,
    pub dawn: SecondDawn,
}

impl PlanningView {
    pub fn kingdom(&self) -> Kingdom<'_> {
        Kingdom {
            board: &self.board,
            collection: &self.powers,
            decrees: &self.decrees,
            castle_wounded: self.castle.is_wounded(),
            rules: self.rules,
            dawn: self.dawn,
        }
    }

    pub fn seal_targets(&self) -> Vec<SealReserved> {
        seal_targets(&Reserve::holding(&self.reserve), SealRoom::of(&self.board))
    }

    pub fn work_day(&self) -> WorkDay {
        WorkDay {
            round: self.round,
            reigning: self.reigning,
            sealable: !self.seal_targets().is_empty(),
            without_decrees: !self.rules.decrees_open,
        }
    }

    pub fn gates_closed(&self) -> bool {
        gates_refusal(self.embargo).is_some()
    }

    pub fn card(&self, slot: usize) -> Option<Card> {
        self.hand.get(slot).copied().flatten()
    }

    pub fn reserved(&self, space: usize) -> Option<Card> {
        self.reserve.get(space).copied().flatten()
    }
}
