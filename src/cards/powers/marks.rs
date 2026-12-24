use bevy::prelude::*;

use crate::cards::effects::PlayerCards;
use crate::cards::gale;
use crate::cards::powers::{arrow_rain, divine_heal, explosion, war_cry, wildfire};
use crate::cards::{CardId, PowerSlot};
use crate::game::GameSet;

pub struct MarksPlugin;

impl Plugin for MarksPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<MarksReached>()
            .add_systems(FixedUpdate, notice_marks.in_set(GameSet::Orders));
    }
}

#[derive(Message, Clone, Debug, PartialEq, Eq)]
pub struct MarksReached {
    pub card: CardId,
    pub marks: Vec<PowerMark>,
}

fn notice_marks(
    cards: Res<PlayerCards>,
    mut known: Local<Vec<PowerSlot>>,
    mut reached: MessageWriter<MarksReached>,
) {
    if !cards.is_changed() {
        return;
    }
    let powers = cards.collection.powers();
    for power in powers {
        let before = known
            .iter()
            .find(|known| known.card == power.card)
            .map_or(0, PowerSlot::copies);
        let marks = marks_reached(power.card, before, power.copies());
        if !marks.is_empty() {
            reached.write(MarksReached {
                card: power.card,
                marks,
            });
        }
    }
    *known = powers.to_vec();
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Fifth,
    Tenth,
    Twentieth,
}

impl Mark {
    pub const ALL: [Self; 3] = [Self::Fifth, Self::Tenth, Self::Twentieth];

    pub fn copies(self) -> u32 {
        match self {
            Self::Fifth => 5,
            Self::Tenth => 10,
            Self::Twentieth => 20,
        }
    }

    pub fn reached(self, copies: u32) -> bool {
        copies >= self.copies()
    }
}

pub type MarkTexts = [&'static str; Mark::ALL.len()];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PowerMark {
    pub mark: Mark,
    pub text: &'static str,
}

fn mark_texts(card: CardId) -> Option<MarkTexts> {
    match card {
        CardId::ArrowRain => arrow_rain::MARKS,
        CardId::WarCry => war_cry::MARKS,
        CardId::DivineHeal => divine_heal::MARKS,
        CardId::Wildfire => wildfire::MARKS,
        CardId::Explosion => explosion::MARKS,
        CardId::Gale => gale::MARKS,
        _ => None,
    }
}

pub fn power_marks(card: CardId) -> Vec<PowerMark> {
    let texts = mark_texts(card).into_iter().flatten();
    Mark::ALL
        .into_iter()
        .zip(texts)
        .map(|(mark, text)| PowerMark { mark, text })
        .collect()
}

pub fn marks_reached(card: CardId, before: u32, after: u32) -> Vec<PowerMark> {
    power_marks(card)
        .into_iter()
        .filter(|gained| gained.mark.reached(after) && !gained.mark.reached(before))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::catalog;
    use crate::cards::powers::drill::holding;
    use crate::cards::seals::{Card, Seal};
    use crate::core::sim::Sim;

    const LONGEST_TEXT: usize = 27;

    fn announced(sim: &mut Sim, take: Card) -> Vec<(CardId, Vec<u32>)> {
        let mut cursor = sim
            .world()
            .resource::<Messages<MarksReached>>()
            .get_cursor_current();
        let mut cards = sim.world_mut().resource_mut::<PlayerCards>();
        cards.collection.take_power(take, 4);
        let mut found = Vec::new();
        for _ in 0..3 {
            sim.step();
            let messages = sim.world().resource::<Messages<MarksReached>>();
            found.extend(cursor.read(messages).map(|reached| {
                let marks = reached.marks.iter().map(|mark| mark.mark.copies());
                (reached.card, marks.collect())
            }));
        }
        found
    }

    #[test]
    fn reaching_a_mark_is_announced_once_and_by_any_purchase() {
        let rain = Card::from(CardId::ArrowRain);
        let mut sim = holding(rain, 3);
        assert!(announced(&mut sim, rain).is_empty());
        assert_eq!(
            announced(&mut sim, rain),
            vec![(CardId::ArrowRain, vec![5])]
        );
        assert!(announced(&mut sim, rain).is_empty());
        let twin = Card::sealed(CardId::ArrowRain, Seal::Twin);
        assert_eq!(
            announced(&mut holding(rain, 4), twin),
            vec![(CardId::ArrowRain, vec![5, 10])]
        );
    }

    fn gained(card: CardId, before: u32, after: u32) -> Vec<u32> {
        marks_reached(card, before, after)
            .iter()
            .map(|reached| reached.mark.copies())
            .collect()
    }

    #[test]
    fn a_power_reaches_its_marks_at_five_ten_and_twenty_copies() {
        for (copies, reached) in [
            (1, vec![]),
            (4, vec![]),
            (5, vec![5]),
            (9, vec![5]),
            (10, vec![5, 10]),
            (19, vec![5, 10]),
            (20, vec![5, 10, 20]),
            (300, vec![5, 10, 20]),
        ] {
            assert_eq!(gained(CardId::ArrowRain, 0, copies), reached, "{copies}");
        }
    }

    #[test]
    fn a_purchase_only_brings_the_marks_it_crosses() {
        assert_eq!(gained(CardId::ArrowRain, 4, 5), vec![5]);
        assert_eq!(gained(CardId::ArrowRain, 5, 6), Vec::<u32>::new());
        assert_eq!(gained(CardId::ArrowRain, 4, 10), vec![5, 10]);
        assert_eq!(gained(CardId::ArrowRain, 20, 1), Vec::<u32>::new());
    }

    #[test]
    fn every_mark_fits_in_one_line_of_the_card() {
        for def in catalog() {
            for PowerMark { text, .. } in power_marks(def.id) {
                assert!(text.chars().count() <= LONGEST_TEXT, "{text}");
            }
        }
    }

    #[test]
    fn who_has_no_marks_shows_none() {
        assert_eq!(power_marks(CardId::ArrowRain).len(), 3);
        assert!(power_marks(CardId::Forge).is_empty());
        assert_eq!(gained(CardId::Forge, 0, 20), Vec::<u32>::new());
    }
}
