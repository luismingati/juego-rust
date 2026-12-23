use crate::board::Board;
use crate::cards::decrees::{Decree, Decrees};
use crate::cards::pyre::burnable_lots;
use crate::cards::{CardCollection, CardId, CardKind, Construct};
use crate::core::rng::GameRng;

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

    pub fn name(self) -> &'static str {
        match self {
            Self::Golden => "Dourada",
            Self::Twin => "Gêmea",
            Self::Ephemeral => "Efêmera",
            Self::Leased => "Arrendada",
            Self::Rooted => "Fincada",
        }
    }

    pub fn rule(self, balance: &SealBalance) -> String {
        match self {
            Self::Golden => format!("+{} de ouro por Espólio", balance.golden_income),
            Self::Twin => "Efeito vale duas vezes".to_string(),
            Self::Ephemeral => format!("Some após {} Batalhas", balance.ephemeral_battles),
            Self::Leased => format!("−{} de ouro por Espólio", balance.leased_fee),
            Self::Rooted => "+1 nível, preso ao Lote".to_string(),
        }
    }

    pub fn note(self, battles: u32, balance: &SealBalance) -> String {
        match self {
            Self::Ephemeral => days_left(battles, balance),
            seal => seal.rule(balance),
        }
    }
}

pub fn battles_left(battles: u32, balance: &SealBalance) -> u32 {
    balance.ephemeral_battles.saturating_sub(battles)
}

pub fn days_left(battles: u32, balance: &SealBalance) -> String {
    match battles_left(battles, balance) {
        1 => "Some no próximo Espólio".to_string(),
        left => format!("Some em {left} dias"),
    }
}

pub fn effect_copies(seal: Option<Seal>) -> u32 {
    match seal {
        Some(Seal::Twin) => 2,
        _ => 1,
    }
}

pub fn sealed_in_play(
    board: &Board,
    decrees: &Decrees,
    collection: &CardCollection,
    seal: Seal,
) -> u32 {
    let powers = collection.powers().iter();
    let count = board.sealed_lots(seal).count()
        + decrees
            .sealed()
            .iter()
            .filter(|copy| copy.seal == seal)
            .count()
        + powers.filter(|power| power.seal == Some(seal)).count();
    count as u32
}

pub fn extra_levels(seal: Option<Seal>) -> u8 {
    u8::from(seal == Some(Seal::Rooted))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SealRoom {
    pub expansions: usize,
    pub burnable: usize,
}

impl SealRoom {
    pub fn of(board: &Board) -> Self {
        Self {
            expansions: board.expansions_left(),
            burnable: burnable_lots(board).count(),
        }
    }
}

pub fn possible_seals(card: CardId, room: SealRoom) -> Vec<Seal> {
    match card.def().kind {
        CardKind::Legendary(_) => Vec::new(),
        CardKind::Construction(Construct::Building(_)) => Seal::ALL.to_vec(),
        CardKind::Construction(Construct::Expand) if room.expansions < 2 => Vec::new(),
        CardKind::Boon if card == CardId::Pyre && room.burnable < 2 => Vec::new(),
        CardKind::Construction(Construct::Expand) | CardKind::Boon => vec![Seal::Twin],
        CardKind::Upgrade(_) | CardKind::Power | CardKind::Decree => {
            let doubles = Decree::of_card(card).is_none_or(Decree::stacks);
            [Seal::Golden, Seal::Twin, Seal::Ephemeral, Seal::Leased]
                .into_iter()
                .filter(|seal| doubles || *seal != Seal::Twin)
                .collect()
        }
    }
}

pub fn roll_seal(card: CardId, room: SealRoom, balance: &SealBalance, rng: &mut GameRng) -> Card {
    let seals = possible_seals(card, room);
    if seals.is_empty() || rng.next_f32() >= balance.chance {
        return card.into();
    }
    Card::sealed(card, seals[rng.below(seals.len())])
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
    pub chance: f32,
    pub golden_income: u32,
    pub leased_fee: u32,
    pub ephemeral_battles: u32,
    pub twin_price: PriceShare,
    pub ephemeral_price: PriceShare,
    pub leased_price: PriceShare,
}

impl Default for SealBalance {
    fn default() -> Self {
        Self {
            chance: 0.08,
            golden_income: 5,
            leased_fee: 5,
            ephemeral_battles: 3,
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

    fn room(count: usize) -> SealRoom {
        SealRoom {
            expansions: count,
            burnable: count,
        }
    }

    #[test]
    fn each_card_type_takes_only_the_seals_of_the_table() {
        let seals = |card: CardId, count| possible_seals(card, room(count));
        let general = vec![Seal::Golden, Seal::Twin, Seal::Ephemeral, Seal::Leased];
        assert_eq!(seals(CardId::Barracks, 4), Seal::ALL.to_vec());
        for card in [CardId::Forge, CardId::Vanguard, CardId::ArrowRain] {
            assert_eq!(seals(card, 4), general, "{card:?}");
        }
        assert_eq!(seals(CardId::GoldChest, 0), vec![Seal::Twin]);
        assert!(seals(CardId::Bastille, 4).is_empty());
        assert_eq!(
            seals(CardId::SameBlade, 4),
            vec![Seal::Golden, Seal::Ephemeral, Seal::Leased]
        );
    }

    #[test]
    fn the_twin_pyre_needs_two_lots_to_burn() {
        assert!(possible_seals(CardId::Pyre, room(1)).is_empty());
        assert_eq!(possible_seals(CardId::Pyre, room(2)), vec![Seal::Twin]);
    }

    #[test]
    fn the_twin_expansion_needs_room_for_two() {
        let twin = |size| possible_seals(CardId::Expand, SealRoom::of(&Board::new(size)));
        use bevy::math::UVec2;
        assert_eq!(twin(UVec2::new(3, 3)), vec![Seal::Twin]);
        assert!(twin(UVec2::new(5, 4)).is_empty());
        assert!(twin(UVec2::new(5, 5)).is_empty());
    }

    #[test]
    fn seals_are_rare_and_equally_likely() {
        let balance = SealBalance::default();
        let mut rng = GameRng::seeded(7);
        let mut drawn = [0u32; Seal::COUNT];
        const SAMPLES: u32 = 50_000;
        for _ in 0..SAMPLES {
            if let Some(seal) = roll_seal(CardId::Barracks, room(4), &balance, &mut rng).seal {
                drawn[seal as usize] += 1;
            }
        }
        let total: u32 = drawn.iter().sum();
        let rate = total as f32 / SAMPLES as f32;
        assert!((rate - balance.chance).abs() < 0.01, "{rate}");
        for count in drawn {
            let share = count as f32 / total as f32;
            assert!((share - 0.2).abs() < 0.03, "{drawn:?}");
        }
    }

    #[test]
    fn a_legendary_never_gets_a_seal() {
        let always = SealBalance {
            chance: 1.0,
            ..SealBalance::default()
        };
        let mut rng = GameRng::seeded(3);
        assert_eq!(
            roll_seal(CardId::Bastille, room(4), &always, &mut rng).seal,
            None
        );
    }

    #[test]
    fn the_note_of_the_ephemeral_counts_the_days() {
        let balance = SealBalance::default();
        assert_eq!(Seal::Ephemeral.note(0, &balance), "Some em 3 dias");
        assert_eq!(Seal::Ephemeral.note(2, &balance), "Some no próximo Espólio");
        assert_eq!(Seal::Golden.note(2, &balance), "+5 de ouro por Espólio");
    }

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
