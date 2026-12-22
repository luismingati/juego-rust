use std::cmp::Reverse;

use crate::board::{Board, Construction, ConstructionKind, Lot};

pub fn leader(
    board: &Board,
    contends: impl Fn(Construction) -> bool,
) -> Option<(Lot, Construction)> {
    board
        .constructions()
        .filter(|(_, construction)| contends(*construction))
        .max_by_key(|(lot, construction)| (construction.level, Reverse(board.build_order(*lot))))
}

pub fn leading_lot(board: &Board, kind: ConstructionKind) -> Option<Lot> {
    leader(board, |construction| construction.kind == kind).map(|(lot, _)| lot)
}

pub fn leading_lots(board: &Board) -> impl Iterator<Item = (ConstructionKind, Lot)> + '_ {
    ConstructionKind::ALL
        .into_iter()
        .filter_map(|kind| leading_lot(board, kind).map(|lot| (kind, lot)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::Construction;
    use crate::board::levels::Specialization;
    use crate::board::raised;
    use crate::board::refinements::level_up;
    use crate::cards::fusions::Fusion;
    use crate::core::rng::GameRng;

    const FIRST: Lot = Lot::new(2, 2);
    const SECOND: Lot = Lot::new(0, 0);

    fn two_archeries() -> Board {
        let mut board = Board::starting();
        board.place(FIRST, Construction::new(ConstructionKind::Archery));
        board.place(SECOND, Construction::new(ConstructionKind::Archery));
        board
    }

    fn leading_archery(board: &Board) -> Option<Lot> {
        leading_lot(board, ConstructionKind::Archery)
    }

    #[test]
    fn the_starting_construction_is_the_oldest() {
        let board = two_archeries();
        let order = |lot| board.build_order(lot);
        assert!(order(board.center()) < order(FIRST));
        assert!(order(FIRST) < order(SECOND));
        assert_eq!(order(Lot::new(0, 1)), None);
    }

    #[test]
    fn the_highest_level_leads_and_the_oldest_breaks_the_tie() {
        let mut board = two_archeries();
        assert_eq!(leading_archery(&board), Some(FIRST));
        board.place(SECOND, Construction::at_level(ConstructionKind::Archery, 2));
        assert_eq!(leading_archery(&board), Some(SECOND));
        board.place(FIRST, Construction::at_level(ConstructionKind::Archery, 2));
        assert_eq!(leading_archery(&board), Some(FIRST));
    }

    #[test]
    fn each_kind_has_its_own_leader() {
        let board = two_archeries();
        assert_eq!(
            leading_lots(&board).collect::<Vec<_>>(),
            [
                (ConstructionKind::Barracks, board.center()),
                (ConstructionKind::Archery, FIRST)
            ]
        );
    }

    #[test]
    fn growing_specializing_and_fusing_keep_the_order() {
        let mut board = two_archeries();
        let before = board.build_order(FIRST);
        let grown = level_up(
            board.construction(FIRST),
            ConstructionKind::Archery,
            &mut GameRng::seeded(1),
        );
        board.place(FIRST, grown);
        board.place(
            FIRST,
            Construction::specialized(ConstructionKind::Archery, Specialization::FireArrows),
        );
        board.transform(FIRST, Fusion::EternalRain);
        assert_eq!(board.build_order(FIRST), before);
    }

    #[test]
    fn moving_takes_the_order_along() {
        let mut board = two_archeries();
        board.swap(FIRST, SECOND);
        assert_eq!(leading_archery(&board), Some(SECOND));
        board.swap(SECOND, Lot::new(1, 0));
        assert_eq!(leading_archery(&board), Some(Lot::new(1, 0)));
    }

    #[test]
    fn expanding_keeps_the_order_and_the_next_one_is_still_the_newest() {
        let mut board = two_archeries();
        assert!(board.expand() && board.expand());
        assert_eq!(leading_archery(&board), Some(FIRST));
        let newest = Lot::new(1, 0);
        board.place(newest, Construction::new(ConstructionKind::Archery));
        assert!(board.build_order(newest) > board.build_order(SECOND));
    }

    #[test]
    fn a_different_construction_on_the_same_lot_is_a_new_one() {
        let mut board = two_archeries();
        board.place(FIRST, Construction::new(ConstructionKind::Tower));
        assert!(board.build_order(FIRST) > board.build_order(SECOND));
    }

    #[test]
    fn boards_compare_equal_whatever_the_order() {
        let archery = Construction::new(ConstructionKind::Archery);
        let mut reversed = Board::starting();
        reversed.place(SECOND, archery);
        reversed.place(FIRST, archery);
        assert_eq!(two_archeries(), reversed);
    }
}
