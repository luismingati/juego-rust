use crate::cards::powers::marks::marks_reached;
use crate::cards::seals::{Card, Landing, Seal, effect_copies, passed_seal};
use crate::cards::{CardCollection, CardId};
use crate::core::text::{signed_percent, times};

pub const COPIES_WITH_USES: u32 = 5;
pub const STRENGTH_PER_COPY: f32 = 0.2;

pub fn copy_uses(copies: u32) -> u32 {
    copies.min(COPIES_WITH_USES)
}

pub fn copy_strength(copies: u32) -> f32 {
    1.0 + STRENGTH_PER_COPY * copies.saturating_sub(COPIES_WITH_USES) as f32
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PowerSlot {
    pub card: CardId,
    pub seal: Option<Seal>,
    pub battles: u32,
    taken: u32,
}

impl PowerSlot {
    pub fn new(card: CardId, seal: Option<Seal>) -> Self {
        Self {
            card,
            seal,
            battles: 0,
            taken: 1,
        }
    }

    pub fn copies(&self) -> u32 {
        self.taken * effect_copies(self.seal)
    }

    pub fn uses(&self) -> u32 {
        copy_uses(self.copies())
    }

    pub fn strength(&self) -> f32 {
        copy_strength(self.copies())
    }

    pub fn reinforced(self, seal: Option<Seal>) -> Self {
        Self {
            taken: self.taken + 1,
            seal: self
                .seal
                .or_else(|| passed_seal(seal, Landing::Over(self.seal))),
            ..self
        }
    }
}

pub fn copies_after(card: Card, collection: &CardCollection) -> u32 {
    collection
        .power(card.id)
        .map_or(PowerSlot::new(card.id, card.seal), |held| {
            held.reinforced(card.seal)
        })
        .copies()
}

pub fn copies_count(copies: u32) -> String {
    counted(copies, "cópia", "cópias")
}

pub fn copies_label(held: PowerSlot) -> String {
    let copies = copies_count(held.copies());
    if held.strength() > 1.0 {
        format!("{copies}\nForça {}", times(held.strength()))
    } else {
        copies
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PurchaseNote {
    pub held: String,
    pub gain: String,
    pub reaches_mark: bool,
}

pub fn purchase_note(held: PowerSlot, seal: Option<Seal>) -> PurchaseNote {
    let after = held.reinforced(seal);
    let uses = after.uses() - held.uses();
    let strength = after.strength() - held.strength();
    let marks = marks_reached(held.card, held.copies(), after.copies());
    let marked: Vec<&str> = marks.iter().map(|reached| reached.text).collect();
    let gains: Vec<String> = [
        (uses > 0).then(|| format!("+{}", counted(uses, "uso", "usos"))),
        (strength > 0.0).then(|| format!("{} de força", signed_percent(strength))),
    ]
    .into_iter()
    .flatten()
    .collect();
    PurchaseNote {
        held: format!("Você tem {} · com esta:", held.copies()),
        gain: if marked.is_empty() {
            gains.join(" e ")
        } else {
            marked.join("\n")
        },
        reaches_mark: !marked.is_empty(),
    }
}

fn counted(count: u32, one: &str, many: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { many })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slot(copies: u32) -> PowerSlot {
        let first = PowerSlot::new(CardId::ArrowRain, None);
        (1..copies).fold(first, |slot, _| slot.reinforced(None))
    }

    #[test]
    fn copies_give_uses_up_to_the_fifth_and_strength_after_it() {
        for (copies, uses, strength) in [
            (1, 1, 1.0),
            (4, 4, 1.0),
            (5, 5, 1.0),
            (6, 5, 1.2),
            (10, 5, 2.0),
            (20, 5, 4.0),
        ] {
            let slot = slot(copies);
            assert_eq!(slot.copies(), copies);
            assert_eq!(slot.uses(), uses, "{copies}");
            assert!((slot.strength() - strength).abs() < 1e-5, "{copies}");
        }
    }

    #[test]
    fn the_card_says_how_many_copies_are_held_and_what_the_next_one_gives() {
        for (held, seal, note) in [
            (1, None, "Você tem 1 · com esta:\n+1 uso"),
            (5, None, "Você tem 5 · com esta:\n+20% de força"),
            (
                7,
                Some(Seal::Golden),
                "Você tem 7 · com esta:\n+20% de força",
            ),
            (1, Some(Seal::Twin), "Você tem 1 · com esta:\n+3 usos"),
            (6, None, "Você tem 6 · com esta:\n+20% de força"),
        ] {
            let found = purchase_note(slot(held), seal);
            assert_eq!(format!("{}\n{}", found.held, found.gain), note);
            assert!(!found.reaches_mark);
        }
        let twin = PowerSlot::new(CardId::Forge, Some(Seal::Twin));
        let two = purchase_note(twin, None);
        assert_eq!(
            (two.held.as_str(), two.gain.as_str()),
            ("Você tem 2 · com esta:", "+2 usos")
        );
        let four = purchase_note(twin.reinforced(None), None);
        assert_eq!(four.gain, "+1 uso e +20% de força");
    }

    #[test]
    fn a_purchase_that_reaches_a_mark_tells_the_mark_instead_of_the_strength() {
        let four = purchase_note(slot(4), None);
        assert_eq!(four.held, "Você tem 4 · com esta:");
        assert_eq!(four.gain, "Área 50% maior");
        assert!(four.reaches_mark);
        let nine = purchase_note(slot(9), None);
        assert_eq!(nine.gain, "Deixa alvos em chamas");
        let both = purchase_note(slot(4), Some(Seal::Twin));
        assert_eq!(both.gain, "Área 50% maior\nDeixa alvos em chamas");
        let unmarked = (1..4).fold(PowerSlot::new(CardId::Forge, None), |power, _| {
            power.reinforced(None)
        });
        assert!(!purchase_note(unmarked, None).reaches_mark);
    }

    #[test]
    fn the_strength_only_shows_when_it_grew() {
        assert_eq!(copies_label(slot(1)), "1 cópia");
        assert_eq!(copies_label(slot(5)), "5 cópias");
        assert_eq!(copies_label(slot(6)), "6 cópias\nForça ×1,2");
        assert_eq!(copies_label(slot(20)), "20 cópias\nForça ×4");
    }

    #[test]
    fn a_twin_power_counts_every_copy_twice_and_stops_at_five_uses() {
        let twin = PowerSlot::new(CardId::ArrowRain, Some(Seal::Twin));
        assert_eq!((twin.copies(), twin.uses()), (2, 2));
        let late = slot(3).reinforced(Some(Seal::Twin));
        assert_eq!((late.copies(), late.uses()), (8, 5));
        assert!((late.strength() - 1.6).abs() < 1e-5);
        assert_eq!(late.reinforced(None).copies(), 10);
        let golden = PowerSlot::new(CardId::ArrowRain, Some(Seal::Golden));
        assert_eq!(golden.reinforced(Some(Seal::Twin)).copies(), 2);
    }
}
