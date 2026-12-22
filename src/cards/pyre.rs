use bevy::prelude::*;

use crate::board::demolition::{DemolitionBalance, Refund, validate_demolition};
use crate::board::{Board, Lot};
use crate::cards::CardId;
use crate::cards::hand::{CardPlayed, Hand, Kingdoms, reroll_hand};
use crate::cards::reserve::{CardSource, Reserve};
use crate::cards::seals::{Card, effect_copies};
use crate::core::balance::Balance;
use crate::game::GameSet;
use crate::rounds::RunPhase;
use crate::rounds::decisions::PlanningOrders;

pub struct PyrePlugin;

impl Plugin for PyrePlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<BurnPair>().add_systems(
            FixedUpdate,
            burn_pairs
                .after(reroll_hand)
                .in_set(GameSet::Orders)
                .run_if(in_state(RunPhase::Planning)),
        );
    }
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct BurnPair {
    pub source: CardSource,
    pub lots: [Lot; 2],
}

pub fn burnable_lots(board: &Board) -> impl Iterator<Item = Lot> + '_ {
    board
        .lots()
        .filter(|lot| validate_demolition(board, *lot).is_ok())
}

pub fn burns(card: Card, board: &Board) -> usize {
    match card.id {
        CardId::Pyre => burnable_lots(board)
            .take(effect_copies(card.seal) as usize)
            .count(),
        _ => 0,
    }
}

pub fn pyre_refund(board: &Board, lot: Lot, balance: &DemolitionBalance) -> u32 {
    Refund::Whole.of(board.record(lot).paid, balance)
}

fn burn_pairs(
    balance: Res<Balance>,
    mut requests: PlanningOrders<BurnPair>,
    mut hand: ResMut<Hand>,
    mut reserve: ResMut<Reserve>,
    mut kingdoms: Kingdoms,
    mut played: MessageWriter<CardPlayed>,
) {
    for &BurnPair { source, lots } in requests.read() {
        let Some(card) = source.card(&hand, &reserve) else {
            continue;
        };
        if !kingdoms.burn_pair(card, lots, &balance) {
            continue;
        }
        source.spend(&mut hand, &mut reserve);
        played.write(CardPlayed {
            card,
            lot: Some(lots[0]),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::demolition::Demolitions;
    use crate::board::influence::UpgradeKind;
    use crate::board::{Construction, ConstructionKind};
    use crate::cards::decrees::Decrees;
    use crate::cards::hand::PlayCard;
    use crate::cards::reserve::PlayReserved;
    use crate::cards::seals::Seal;
    use crate::cards::{CardCollection, Kingdom, Refusal, dealable_cards, validate_play};
    use crate::core::sim::Sim;
    use crate::economy::Treasury;

    const GOLD: u32 = 200;
    const PRICE: u32 = 25;
    const TOWER: Lot = Lot::new(0, 0);
    const FORGE: Lot = Lot::new(2, 0);

    fn paid_board() -> Board {
        let mut board = Board::default();
        board.place(TOWER, Construction::new(ConstructionKind::Tower));
        board.pay(TOWER, 70);
        board.place_upgrade(FORGE, UpgradeKind::Forge);
        board.pay(FORGE, 35);
        board
    }

    fn sim_holding(card: impl Into<Card>, board: Board) -> Sim {
        let mut sim = Sim::new_run();
        sim.step();
        sim.world_mut().insert_resource(board);
        sim.world_mut()
            .insert_resource(Hand::dealt(vec![card.into()]));
        sim.world_mut().insert_resource(Treasury { gold: GOLD });
        sim
    }

    fn send(sim: &mut Sim, message: impl Message) {
        sim.world_mut().write_message(message);
        sim.step();
        sim.step();
    }

    #[test]
    fn the_pyre_frees_the_lot_and_returns_all_the_gold() {
        let mut sim = sim_holding(CardId::Pyre, paid_board());
        send(
            &mut sim,
            PlayCard {
                slot_in_hand: 0,
                lot: Some(TOWER),
            },
        );
        assert_eq!(sim.resource::<Board>().content(TOWER), None);
        assert_eq!(sim.resource::<Treasury>().gold, GOLD - PRICE + 70);
        assert_eq!(sim.resource::<Hand>().card(0), None);
        assert_eq!(sim.resource::<Demolitions>().counted, 0);
    }

    #[test]
    fn the_pyre_in_the_reserve_burns_an_upgrade_that_fought() {
        let mut board = paid_board();
        board.count_battle();
        let mut sim = sim_holding(CardId::Tower, board);
        sim.world_mut()
            .insert_resource(Reserve::holding(&[Some(CardId::Pyre)]));
        send(
            &mut sim,
            PlayReserved {
                space: 0,
                lot: Some(FORGE),
            },
        );
        assert_eq!(sim.resource::<Board>().content(FORGE), None);
        assert_eq!(sim.resource::<Treasury>().gold, GOLD - PRICE + 35);
        assert_eq!(sim.resource::<Demolitions>().counted, 1);
    }

    #[test]
    fn the_twin_pyre_burns_two_lots_at_once() {
        let twin = Card::sealed(CardId::Pyre, Seal::Twin);
        let mut sim = sim_holding(twin, paid_board());
        let price = crate::cards::card_price(
            twin,
            crate::cards::seals::Landing::Fresh,
            &Balance::default().cards,
        );
        let alone = PlayCard {
            slot_in_hand: 0,
            lot: Some(TOWER),
        };
        send(&mut sim, alone);
        assert!(sim.resource::<Board>().content(TOWER).is_some());
        let burn = |lots| BurnPair {
            source: CardSource::Hand(0),
            lots,
        };
        send(&mut sim, burn([TOWER, TOWER]));
        assert_eq!(sim.resource::<Treasury>().gold, GOLD);
        send(&mut sim, burn([TOWER, FORGE]));
        assert_eq!(sim.resource::<Board>().lots().count(), 9);
        assert_eq!(sim.resource::<Board>().free_lots().count(), 9);
        assert_eq!(sim.resource::<Treasury>().gold, GOLD - price + 105);
        assert_eq!(sim.resource::<Hand>().card(0), None);
    }

    #[test]
    fn a_plain_pyre_never_burns_a_pair() {
        let mut sim = sim_holding(CardId::Pyre, paid_board());
        send(
            &mut sim,
            BurnPair {
                source: CardSource::Hand(0),
                lots: [TOWER, FORGE],
            },
        );
        assert_eq!(sim.resource::<Board>().free_lots().count(), 7);
    }

    #[test]
    fn a_twin_pyre_with_a_single_target_burns_just_it() {
        let mut board = Board::default();
        board.place(TOWER, Construction::new(ConstructionKind::Tower));
        let twin = Card::sealed(CardId::Pyre, Seal::Twin);
        assert_eq!(burns(twin, &board), 1);
        assert_eq!(burns(twin, &paid_board()), 2);
        assert_eq!(burns(CardId::Tower.into(), &paid_board()), 0);
        let mut sim = sim_holding(twin, board);
        send(
            &mut sim,
            PlayCard {
                slot_in_hand: 0,
                lot: Some(TOWER),
            },
        );
        assert_eq!(sim.resource::<Board>().content(TOWER), None);
    }

    #[test]
    fn the_pyre_needs_something_that_can_be_demolished() {
        let decrees = Decrees::default();
        let collection = CardCollection::default();
        let balance = Balance::default().cards;
        let check = |board: &Board, lot| {
            let kingdom = Kingdom {
                board,
                collection: &collection,
                decrees: &decrees,
                castle_wounded: false,
                dawn: crate::rounds::second_dawn::SecondDawn::default(),
            };
            (
                validate_play(CardId::Pyre, Some(lot), GOLD, &kingdom, &balance).err(),
                dealable_cards(&kingdom).contains(&CardId::Pyre),
            )
        };
        assert_eq!(
            check(&Board::default(), TOWER),
            (Some(Refusal::NothingToDemolish), false)
        );
        let mut rooted = Board::default();
        rooted.place(TOWER, Construction::new(ConstructionKind::Tower));
        rooted.grant_seal(TOWER, Some(Seal::Rooted));
        assert_eq!(
            check(&rooted, TOWER),
            (Some(Refusal::NothingToDemolish), false)
        );
        let mut waiting = paid_board();
        waiting.place(
            Lot::new(1, 1),
            Construction::at_level(ConstructionKind::Barracks, 3),
        );
        let (refusal, dealable) = check(&waiting, Lot::new(1, 1));
        assert!(matches!(refusal, Some(Refusal::CannotDemolish(_))));
        assert!(dealable);
        assert!(matches!(
            check(&paid_board(), Lot::new(1, 1)).0,
            Some(Refusal::CannotDemolish(_))
        ));
        assert_eq!(check(&paid_board(), FORGE).0, None);
    }
}
