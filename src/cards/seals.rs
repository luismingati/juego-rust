use crate::cards::CardId;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Seal {
    Golden,
    Twin,
    Ephemeral,
    Leased,
    Rooted,
}

impl Seal {
    pub const COUNT: usize = 5;
    pub const ALL: [Seal; Self::COUNT] = [
        Self::Golden,
        Self::Twin,
        Self::Ephemeral,
        Self::Leased,
        Self::Rooted,
    ];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Card {
    pub id: CardId,
    pub seal: Option<Seal>,
}

impl Card {
    pub const fn sealed(id: CardId, seal: Seal) -> Self {
        Self {
            id,
            seal: Some(seal),
        }
    }
}

impl From<CardId> for Card {
    fn from(id: CardId) -> Self {
        Self { id, seal: None }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Landing {
    #[default]
    Fresh,
    Over(Option<Seal>),
}

pub fn passed_seal(seal: Option<Seal>, landing: Landing) -> Option<Seal> {
    match landing {
        Landing::Fresh => seal,
        Landing::Over(None) => seal.filter(|seal| *seal != Seal::Ephemeral),
        Landing::Over(Some(_)) => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PriceShare {
    pub parts: u32,
    pub whole: u32,
}

impl PriceShare {
    pub const FULL: Self = Self { parts: 1, whole: 1 };

    pub fn factor(self) -> f32 {
        self.parts as f32 / self.whole as f32
    }

    pub fn of(self, price: u32) -> u32 {
        (price * self.parts).div_ceil(self.whole)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SealBalance {
    pub twin_price: PriceShare,
    pub ephemeral_price: PriceShare,
    pub leased_price: PriceShare,
}

impl Default for SealBalance {
    fn default() -> Self {
        Self {
            twin_price: PriceShare { parts: 3, whole: 2 },
            ephemeral_price: PriceShare { parts: 1, whole: 2 },
            leased_price: PriceShare { parts: 1, whole: 3 },
        }
    }
}

pub fn sealed_price(price: u32, seal: Option<Seal>, balance: &SealBalance) -> u32 {
    match seal {
        Some(Seal::Twin) => balance.twin_price.of(price),
        Some(Seal::Ephemeral) => balance.ephemeral_price.of(price),
        Some(Seal::Leased) => balance.leased_price.of(price),
        Some(Seal::Golden | Seal::Rooted) | None => price,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_seal_changes_the_price_and_rounds_it_up() {
        let balance = SealBalance::default();
        let prices = |price| Seal::ALL.map(|seal| sealed_price(price, Some(seal), &balance));
        assert_eq!(prices(30), [30, 45, 15, 10, 30]);
        assert_eq!(prices(25), [25, 38, 13, 9, 25]);
        assert_eq!(sealed_price(25, None, &balance), 25);
    }

    #[test]
    fn a_seal_only_passes_to_what_has_none_and_the_ephemeral_one_never_passes() {
        for seal in Seal::ALL {
            assert_eq!(passed_seal(Some(seal), Landing::Fresh), Some(seal));
            assert_eq!(
                passed_seal(Some(seal), Landing::Over(Some(Seal::Golden))),
                None
            );
            let passes = seal != Seal::Ephemeral;
            assert_eq!(
                passed_seal(Some(seal), Landing::Over(None)),
                passes.then_some(seal)
            );
        }
        assert_eq!(passed_seal(None, Landing::Fresh), None);
    }
}
