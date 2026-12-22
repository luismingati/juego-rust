use crate::board::Board;
use crate::cards::decrees::{Decree, Decrees};
use crate::cards::{CardCollection, CardId, CardKind, Construct, catalog};
use crate::core::balance::CardBalance;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Archetype {
    Death,
    Kill,
    Healing,
    Gold,
}

impl Archetype {
    pub const COUNT: usize = 4;
    pub const ALL: [Archetype; Self::COUNT] = [Self::Death, Self::Kill, Self::Healing, Self::Gold];
}

pub fn card_archetype(card: CardId) -> Option<Archetype> {
    card.def().archetype
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Archetypes {
    owned: [bool; Archetype::COUNT],
}

impl Archetypes {
    pub fn with(archetypes: &[Archetype]) -> Self {
        let mut owned = Self::default();
        for archetype in archetypes {
            owned.add(*archetype);
        }
        owned
    }

    pub fn add(&mut self, archetype: Archetype) {
        self.owned[archetype as usize] = true;
    }

    pub fn has(self, archetype: Archetype) -> bool {
        self.owned[archetype as usize]
    }
}

pub fn owned_archetypes(
    board: &Board,
    decrees: &Decrees,
    collection: &CardCollection,
) -> Archetypes {
    let mut owned = Archetypes::default();
    for def in catalog() {
        if let Some(archetype) = def.archetype
            && holds(def.id, board, decrees, collection)
        {
            owned.add(archetype);
        }
    }
    owned
}

fn holds(card: CardId, board: &Board, decrees: &Decrees, collection: &CardCollection) -> bool {
    match card.def().kind {
        CardKind::Construction(Construct::Building(kind)) => board.count(kind) > 0,
        CardKind::Upgrade(kind) => board.upgrades().any(|(_, placed)| placed == kind),
        CardKind::Decree => Decree::of_card(card).is_some_and(|decree| decrees.count(decree) > 0),
        CardKind::Power => collection.power_slot_of(card).is_some(),
        CardKind::Legendary(fusion) => board.has_legendary(fusion),
        CardKind::Construction(Construct::Expand) | CardKind::Boon => false,
    }
}

pub fn archetype_weight(card: CardId, owned: Archetypes, balance: &CardBalance) -> f32 {
    match card_archetype(card) {
        Some(archetype) if owned.has(archetype) => balance.archetype_weight,
        _ => 1.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::influence::UpgradeKind;
    use crate::board::{Construction, ConstructionKind, Lot};
    use crate::cards::fusions::Fusion;

    fn powers(cards: &[CardId]) -> CardCollection {
        let mut collection = CardCollection::default();
        for card in cards {
            collection.take_power(*card, 4);
        }
        collection
    }

    fn owned_with(board: &Board, decrees: &[Decree], held: &[CardId]) -> Archetypes {
        owned_archetypes(board, &Decrees::with(decrees), &powers(held))
    }

    #[test]
    fn a_mirror_copying_a_graveyard_does_not_own_its_archetype() {
        let mut board = Board::starting();
        board.place_upgrade(Lot::new(0, 0), UpgradeKind::Graveyard);
        board.place_upgrade(Lot::new(1, 0), UpgradeKind::Mirror);
        assert!(owned_with(&board, &[], &[]).has(Archetype::Death));
        board.place(Lot::new(0, 0), Construction::new(ConstructionKind::Market));
        board.place_upgrade(Lot::new(0, 2), UpgradeKind::Graveyard);
        board.place(
            Lot::new(0, 2),
            Construction::new(ConstructionKind::Barracks),
        );
        assert!(!owned_with(&board, &[], &[]).has(Archetype::Death));
        let mut mirrored = Board::new(bevy::math::UVec2::new(3, 3));
        mirrored.place_upgrade(Lot::new(1, 0), UpgradeKind::Mirror);
        assert_eq!(owned_with(&mirrored, &[], &[]), Archetypes::default());
        assert_eq!(card_archetype(CardId::Mirror), None);
    }

    #[test]
    fn a_kingdom_without_marked_cards_has_no_archetype() {
        let mut board = Board::starting();
        board.place_upgrade(Lot::new(0, 0), UpgradeKind::Forge);
        let owned = owned_with(&board, &[Decree::Fury], &[CardId::ArrowRain]);
        assert_eq!(owned, Archetypes::default());
    }

    #[test]
    fn a_building_on_the_board_gives_its_archetype() {
        let mut board = Board::starting();
        board.place(Lot::new(0, 0), Construction::new(ConstructionKind::Market));
        assert_eq!(
            owned_with(&board, &[], &[]),
            Archetypes::with(&[Archetype::Gold])
        );
    }

    #[test]
    fn an_upgrade_on_the_board_gives_its_archetype_even_after_a_fusion() {
        let mut board = Board::starting();
        let lot = Lot::new(0, 0);
        board.place_upgrade(lot, UpgradeKind::Graveyard);
        let death = Archetypes::with(&[Archetype::Death]);
        assert_eq!(owned_with(&board, &[], &[]), death);
        assert!(board.transform(lot, Fusion::MartyrLegion));
        assert_eq!(owned_with(&board, &[], &[]), death);
    }

    #[test]
    fn an_active_decree_gives_its_archetype() {
        let owned = owned_with(&Board::starting(), &[Decree::WarSpoils], &[]);
        assert_eq!(owned, Archetypes::with(&[Archetype::Kill]));
    }

    #[test]
    fn a_power_in_a_slot_gives_its_archetype() {
        let owned = owned_with(&Board::starting(), &[], &[CardId::DivineHeal]);
        assert_eq!(owned, Archetypes::with(&[Archetype::Healing]));
    }

    #[test]
    fn archetypes_from_every_source_add_up() {
        let mut board = Board::starting();
        board.place_upgrade(Lot::new(0, 0), UpgradeKind::Treasury);
        let owned = owned_with(&board, &[Decree::Usury], &[CardId::DivineHeal]);
        assert_eq!(
            owned,
            Archetypes::with(&[Archetype::Kill, Archetype::Gold, Archetype::Healing])
        );
        assert!(!owned.has(Archetype::Death));
    }

    fn cards_of(archetype: Archetype) -> Vec<CardId> {
        catalog()
            .iter()
            .filter(|def| def.faction.is_none() && def.archetype == Some(archetype))
            .map(|def| def.id)
            .collect()
    }

    #[test]
    fn the_current_cards_carry_the_archetype_marks_of_the_spec() {
        assert_eq!(
            cards_of(Archetype::Death),
            [
                CardId::Pyre,
                CardId::Graveyard,
                CardId::BloodPact,
                CardId::ExplosiveDeath,
                CardId::Martyrs,
                CardId::RuinSpoils,
                CardId::Foundations
            ]
        );
        assert_eq!(
            cards_of(Archetype::Kill),
            [
                CardId::Treasury,
                CardId::Trophies,
                CardId::Arena,
                CardId::WarSpoils,
                CardId::Bloodthirst,
                CardId::MercyBlow
            ]
        );
        assert_eq!(
            cards_of(Archetype::Healing),
            [
                CardId::Monastery,
                CardId::DivineHeal,
                CardId::Altar,
                CardId::Sanctuary,
                CardId::Aegis,
                CardId::Retribution
            ]
        );
        assert_eq!(
            cards_of(Archetype::Gold),
            [
                CardId::Market,
                CardId::Vault,
                CardId::Usury,
                CardId::Mercenaries,
                CardId::Pay,
                CardId::RoyalBank
            ]
        );
    }

    #[test]
    fn a_card_of_an_owned_archetype_weighs_double() {
        let balance = CardBalance::default();
        let death = Archetypes::with(&[Archetype::Death]);
        assert_eq!(archetype_weight(CardId::Graveyard, death, &balance), 2.0);
        assert_eq!(archetype_weight(CardId::Martyrs, death, &balance), 2.0);
        assert_eq!(archetype_weight(CardId::Usury, death, &balance), 1.0);
        let none = Archetypes::default();
        assert_eq!(archetype_weight(CardId::Graveyard, none, &balance), 1.0);
    }

    #[test]
    fn an_unmarked_card_never_weighs_more() {
        let balance = CardBalance::default();
        let all = Archetypes::with(&Archetype::ALL);
        assert_eq!(archetype_weight(CardId::Barracks, all, &balance), 1.0);
        assert_eq!(archetype_weight(CardId::Fury, all, &balance), 1.0);
    }

    #[test]
    fn the_archetype_weight_comes_from_the_balance() {
        let heavier = CardBalance {
            archetype_weight: 3.5,
            ..CardBalance::default()
        };
        let gold = Archetypes::with(&[Archetype::Gold]);
        assert_eq!(archetype_weight(CardId::Market, gold, &heavier), 3.5);
    }
}
