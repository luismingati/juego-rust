use crate::meta::lineage::Lineage;

pub const ALTERNATIVE_RULE_WINS: u32 = 1;
pub const EXCLUSIVE_CARD_WINS: u32 = 3;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HouseWins([u32; Lineage::ALL.len()]);

impl HouseWins {
    pub fn of(&self, lineage: Lineage) -> u32 {
        self.0[lineage as usize]
    }

    pub fn of_mut(&mut self, lineage: Lineage) -> &mut u32 {
        &mut self.0[lineage as usize]
    }

    pub fn add(&mut self, lineage: Lineage) {
        *self.of_mut(lineage) += 1;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MasteryMilestone {
    AlternativeRule,
    ExclusiveCard,
}

impl MasteryMilestone {
    pub const ALL: [Self; 2] = [Self::AlternativeRule, Self::ExclusiveCard];

    pub fn wins(self) -> u32 {
        match self {
            Self::AlternativeRule => ALTERNATIVE_RULE_WINS,
            Self::ExclusiveCard => EXCLUSIVE_CARD_WINS,
        }
    }
}

pub fn unlocks_alternative(wins: u32) -> bool {
    wins >= ALTERNATIVE_RULE_WINS
}

pub fn unlocks_exclusive_card(wins: u32) -> bool {
    wins >= EXCLUSIVE_CARD_WINS
}

pub fn next_milestone(wins: u32) -> Option<MasteryMilestone> {
    MasteryMilestone::ALL
        .into_iter()
        .find(|milestone| wins < milestone.wins())
}

pub fn reached_milestone(wins: u32) -> Option<MasteryMilestone> {
    MasteryMilestone::ALL
        .into_iter()
        .find(|milestone| wins == milestone.wins())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_win_opens_the_rule_and_the_third_opens_the_card() {
        assert_eq!(
            [0, 1, 2, 3].map(unlocks_alternative),
            [false, true, true, true]
        );
        assert_eq!(
            [0, 1, 2, 3, 4].map(unlocks_exclusive_card),
            [false, false, false, true, true]
        );
    }

    #[test]
    fn the_next_milestone_moves_with_the_wins() {
        use MasteryMilestone::*;
        assert_eq!(
            [0, 1, 2, 3, 9].map(next_milestone),
            [
                Some(AlternativeRule),
                Some(ExclusiveCard),
                Some(ExclusiveCard),
                None,
                None
            ]
        );
        assert_eq!(
            [0, 1, 2, 3, 4].map(reached_milestone),
            [None, Some(AlternativeRule), None, Some(ExclusiveCard), None]
        );
    }

    #[test]
    fn a_win_counts_only_for_its_house() {
        let mut wins = HouseWins::default();
        wins.add(Lineage::Bow);
        wins.add(Lineage::Bow);
        assert_eq!(Lineage::ALL.map(|lineage| wins.of(lineage)), [0, 2, 0, 0]);
    }
}
