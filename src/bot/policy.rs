use crate::board::influence::{AreaShape, area_lots, placed_upgrades_affecting};
use crate::board::refinements::{house_shape, houses_affecting};
use crate::board::sheet::benefits_from;
use crate::board::{Board, ConstructionKind, Lot};
use crate::bot::view::PlanningView;
use crate::cards::reserve::CardSource;
use crate::cards::{
    CardId, CardKind, Construct, Refusal, card_def, card_price, validate_play, validate_replacement,
};
use crate::core::balance::CardBalance;
use crate::core::rng::GameRng;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Policy {
    Random,
    Greedy,
    Saver,
}

impl Policy {
    pub const ALL: [Policy; 3] = [Policy::Random, Policy::Greedy, Policy::Saver];

    pub fn name(self) -> &'static str {
        match self {
            Policy::Random => "aleatoria",
            Policy::Greedy => "gulosa",
            Policy::Saver => "poupadora",
        }
    }

    pub fn named(name: &str) -> Option<Policy> {
        Self::ALL.into_iter().find(|policy| policy.name() == name)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    Play { slot: usize, lot: Option<Lot> },
    ReplacePower { slot: usize, discard: usize },
    Stash { slot: usize, space: usize },
    PlayReserved { space: usize, lot: Option<Lot> },
    ReplacePowerWithReserved { space: usize, discard: usize },
    Reroll,
    Battle,
}

pub fn next_move(
    policy: Policy,
    view: &PlanningView,
    cards: &CardBalance,
    rng: &mut GameRng,
) -> Move {
    match policy {
        Policy::Random => random_move(view, cards, rng),
        Policy::Greedy => greedy_move(view, view.gold, cards),
        Policy::Saver => greedy_move(view, spendable(view.gold, view.interest_goal), cards),
    }
}

pub fn spendable(gold: u32, interest_goal: u32) -> u32 {
    gold.saturating_sub(interest_goal)
}

pub fn valid_moves(view: &PlanningView, cards: &CardBalance) -> Vec<Move> {
    let mut moves: Vec<Move> = (0..view.hand.len())
        .flat_map(|slot| slot_moves(view, slot, view.gold, cards))
        .collect();
    if view.gold >= view.reroll_price {
        moves.push(Move::Reroll);
    }
    moves
}

fn source_card(source: CardSource, view: &PlanningView) -> Option<CardId> {
    match source {
        CardSource::Hand(slot) => view.card(slot),
        CardSource::Reserve(space) => view.reserved(space),
    }
}

fn play_from(source: CardSource, lot: Option<Lot>) -> Move {
    match source {
        CardSource::Hand(slot) => Move::Play { slot, lot },
        CardSource::Reserve(space) => Move::PlayReserved { space, lot },
    }
}

fn replace_from(source: CardSource, discard: usize) -> Move {
    match source {
        CardSource::Hand(slot) => Move::ReplacePower { slot, discard },
        CardSource::Reserve(space) => Move::ReplacePowerWithReserved { space, discard },
    }
}

fn sources(view: &PlanningView) -> impl Iterator<Item = CardSource> {
    (0..view.hand.len())
        .map(CardSource::Hand)
        .chain((0..view.reserve.len()).map(CardSource::Reserve))
}

fn slot_moves(view: &PlanningView, slot: usize, budget: u32, cards: &CardBalance) -> Vec<Move> {
    source_moves(view, CardSource::Hand(slot), budget, cards)
}

fn source_moves(
    view: &PlanningView,
    source: CardSource,
    budget: u32,
    cards: &CardBalance,
) -> Vec<Move> {
    let Some(card) = source_card(source, view) else {
        return Vec::new();
    };
    let kingdom = view.kingdom();
    let fits = |lot| validate_play(card, lot, budget, &kingdom, cards);
    if card_def(card).needs_lot() {
        return view
            .board
            .lots()
            .filter(|lot| fits(Some(*lot)).is_ok())
            .map(|lot| play_from(source, Some(lot)))
            .collect();
    }
    match fits(None) {
        Ok(()) => vec![play_from(source, None)],
        Err(Refusal::PowerSlotsFull) => (0..view.powers.powers().len())
            .filter(|discard| {
                validate_replacement(card, *discard, budget, &view.powers, cards).is_ok()
            })
            .map(|discard| replace_from(source, discard))
            .collect(),
        Err(_) => Vec::new(),
    }
}

fn random_move(view: &PlanningView, cards: &CardBalance, rng: &mut GameRng) -> Move {
    let mut moves = valid_moves(view, cards);
    moves.push(Move::Battle);
    moves[rng.below(moves.len())]
}

fn greedy_move(view: &PlanningView, budget: u32, cards: &CardBalance) -> Move {
    let mut best: Option<((bool, u32), Vec<Move>)> = None;
    for source in sources(view) {
        let Some(card) = source_card(source, view) else {
            continue;
        };
        let moves = source_moves(view, source, budget, cards);
        let rank = (trains_troops(card), card_price(card, cards));
        let better = best.as_ref().is_none_or(|(top, _)| rank > *top);
        if !moves.is_empty() && better {
            best = Some((rank, moves));
        }
    }
    best.map(|(_, moves)| best_placed(view, &moves))
        .or_else(|| stash_move(view, budget, cards))
        .unwrap_or(Move::Battle)
}

fn trains_troops(card: CardId) -> bool {
    matches!(
        card_def(card).kind,
        CardKind::Construction(Construct::Building(kind)) if kind.troop().is_some()
    )
}

fn stash_move(view: &PlanningView, budget: u32, cards: &CardBalance) -> Option<Move> {
    let (space, held) = view
        .reserve
        .iter()
        .map(|held| held.map(|card| card_price(card, cards)))
        .enumerate()
        .min_by_key(|(_, held)| *held)?;
    let mut dearest: Option<(usize, u32)> = None;
    for slot in 0..view.hand.len() {
        let Some(price) = view.card(slot).map(|card| card_price(card, cards)) else {
            continue;
        };
        if price > budget && dearest.is_none_or(|(_, top)| price > top) {
            dearest = Some((slot, price));
        }
    }
    let (slot, price) = dearest?;
    held.is_none_or(|held| price > held)
        .then_some(Move::Stash { slot, space })
}

fn best_placed(view: &PlanningView, moves: &[Move]) -> Move {
    let mut best = moves[0];
    let mut best_reach = move_reach(view, best);
    for step in &moves[1..] {
        let reach = move_reach(view, *step);
        if reach > best_reach {
            best = *step;
            best_reach = reach;
        }
    }
    best
}

fn move_reach(view: &PlanningView, step: Move) -> usize {
    match step {
        Move::Play {
            slot,
            lot: Some(lot),
        } => view
            .card(slot)
            .map_or(0, |card| lot_reach(card, lot, &view.board)),
        Move::PlayReserved {
            space,
            lot: Some(lot),
        } => view
            .reserved(space)
            .map_or(0, |card| lot_reach(card, lot, &view.board)),
        _ => 0,
    }
}

pub fn lot_reach(card: CardId, lot: Lot, board: &Board) -> usize {
    match card_def(card).kind {
        CardKind::Upgrade(upgrade) => area_lots(upgrade.shape(), lot, board.size())
            .into_iter()
            .filter_map(|reached| board.construction(reached))
            .filter(|construction| benefits_from(construction.kind, upgrade))
            .count(),
        CardKind::Construction(Construct::Building(ConstructionKind::House)) => {
            let shape = board
                .construction(lot)
                .map_or(AreaShape::Cross, house_shape);
            area_lots(shape, lot, board.size())
                .into_iter()
                .filter_map(|reached| board.construction(reached))
                .filter(|construction| construction.kind.troop().is_some())
                .count()
        }
        CardKind::Construction(Construct::Building(kind)) => {
            let upgrades = placed_upgrades_affecting(board, lot)
                .into_iter()
                .filter(|(_, placed)| benefits_from(kind, placed.kind))
                .count();
            let houses = match kind.troop() {
                Some(_) => houses_affecting(board, lot).count(),
                None => 0,
            };
            upgrades + houses
        }
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::influence::UpgradeKind;
    use crate::board::{Board, Construction, ConstructionKind};
    use crate::cards::decrees::Decrees;
    use crate::cards::{CardCollection, CardId, card_price};
    use crate::units::combat::Health;

    fn cards() -> CardBalance {
        CardBalance::default()
    }

    fn view(gold: u32, hand: &[CardId]) -> PlanningView {
        PlanningView {
            round: 1,
            gold,
            hand: hand.iter().copied().map(Some).collect(),
            reserve: vec![None],
            reroll_price: 1_000,
            board: Board::starting(),
            decrees: Decrees::default(),
            powers: CardCollection::default(),
            castle: Health::full(100.0),
            wave: None,
            interest_goal: 50,
        }
    }

    fn decide(policy: Policy, view: &PlanningView) -> Move {
        next_move(policy, view, &cards(), &mut GameRng::seeded(1))
    }

    fn full_powers() -> CardCollection {
        let mut powers = CardCollection::default();
        for card in [
            CardId::ArrowRain,
            CardId::WarCry,
            CardId::DivineHeal,
            CardId::Wildfire,
        ] {
            powers.take_power(card, cards().max_power_slots);
        }
        powers
    }

    #[test]
    fn greedy_buys_the_most_expensive_card_that_fits_the_gold() {
        let prices = cards();
        let hand = [CardId::House, CardId::Tower, CardId::CastleRepair];
        let rich = view(1_000, &hand);
        let Move::Play { slot, lot: Some(_) } = decide(Policy::Greedy, &rich) else {
            panic!("a gulosa deveria jogar uma carta");
        };
        assert_eq!(rich.card(slot), Some(CardId::Tower));

        let poor = view(card_price(CardId::Tower, &prices) - 1, &hand);
        let Move::Play { slot, .. } = decide(Policy::Greedy, &poor) else {
            panic!("a gulosa deveria jogar a carta que cabe");
        };
        assert_ne!(poor.card(slot), Some(CardId::Tower));
    }

    #[test]
    fn greedy_prefers_a_troop_construction_to_a_more_expensive_card() {
        let prices = cards();
        assert!(card_price(CardId::Tower, &prices) > card_price(CardId::Barracks, &prices));
        let state = view(1_000, &[CardId::Tower, CardId::Barracks, CardId::GoldChest]);
        let Move::Play { slot, lot: Some(_) } = decide(Policy::Greedy, &state) else {
            panic!("a gulosa deveria construir");
        };
        assert_eq!(state.card(slot), Some(CardId::Barracks));
    }

    fn played(policy: Policy, state: &PlanningView) -> Option<CardId> {
        match decide(policy, state) {
            Move::Play { slot, .. } => state.card(slot),
            _ => None,
        }
    }

    #[test]
    fn greedy_buys_the_most_expensive_troop_construction_that_fits_the_gold() {
        let prices = cards();
        let monastery = card_price(CardId::Monastery, &prices);
        assert!(monastery > card_price(CardId::Barracks, &prices));
        let hand = [CardId::Barracks, CardId::Monastery, CardId::Tower];
        assert_eq!(
            played(Policy::Greedy, &view(monastery, &hand)),
            Some(CardId::Monastery)
        );
        assert_eq!(
            played(Policy::Greedy, &view(monastery - 1, &hand)),
            Some(CardId::Barracks)
        );
    }

    #[test]
    fn greedy_buys_other_cards_when_no_troop_construction_fits_the_gold() {
        let prices = cards();
        let tower = card_price(CardId::Tower, &prices);
        assert!(card_price(CardId::Monastery, &prices) > tower);
        let short = view(tower, &[CardId::Monastery, CardId::Tower]);
        assert_eq!(played(Policy::Greedy, &short), Some(CardId::Tower));
        let none = view(1_000, &[CardId::Tower, CardId::GoldChest]);
        assert_eq!(played(Policy::Greedy, &none), Some(CardId::Tower));
    }

    #[test]
    fn saver_prefers_a_troop_construction_within_what_it_may_spend() {
        let prices = cards();
        let tower = card_price(CardId::Tower, &prices);
        assert!(tower > card_price(CardId::Barracks, &prices));
        assert!(card_price(CardId::Monastery, &prices) > tower);
        let goal = 50;
        let hand = [CardId::Tower, CardId::Barracks, CardId::Monastery];
        assert_eq!(
            played(Policy::Saver, &view(goal + tower, &hand)),
            Some(CardId::Barracks)
        );
        let no_troop_fits = [CardId::Tower, CardId::Monastery];
        assert_eq!(
            played(Policy::Saver, &view(goal + tower, &no_troop_fits)),
            Some(CardId::Tower)
        );
    }

    #[test]
    fn greedy_battles_when_there_is_nothing_to_play_or_stash() {
        assert_eq!(decide(Policy::Greedy, &view(1_000, &[])), Move::Battle);
        assert_eq!(decide(Policy::Greedy, &view(0, &[])), Move::Battle);
    }

    fn stashed(view: &PlanningView, slot: usize) -> PlanningView {
        let mut after = view.clone();
        after.hand[slot] = after.reserve[0].replace(view.card(slot).unwrap());
        after
    }

    #[test]
    fn greedy_stashes_the_most_expensive_card_that_did_not_fit_the_gold_and_then_battles() {
        let prices = cards();
        assert!(card_price(CardId::Tower, &prices) > card_price(CardId::House, &prices));
        let broke = view(0, &[CardId::House, CardId::Tower, CardId::Barracks]);
        assert_eq!(
            decide(Policy::Greedy, &broke),
            Move::Stash { slot: 1, space: 0 }
        );
        let kept = stashed(&broke, 1);
        assert_eq!(kept.reserve, [Some(CardId::Tower)]);
        assert_eq!(decide(Policy::Greedy, &kept), Move::Battle);
    }

    #[test]
    fn greedy_swaps_the_reserve_only_for_a_more_expensive_card() {
        let mut broke = view(0, &[CardId::Tower]);
        broke.reserve = vec![Some(CardId::House)];
        assert_eq!(
            decide(Policy::Greedy, &broke),
            Move::Stash { slot: 0, space: 0 }
        );
        let swapped = stashed(&broke, 0);
        assert_eq!(swapped.card(0), Some(CardId::House));
        assert_eq!(decide(Policy::Greedy, &swapped), Move::Battle);
        let mut same = view(0, &[CardId::Tower]);
        same.reserve = vec![Some(CardId::Tower)];
        assert_eq!(decide(Policy::Greedy, &same), Move::Battle);
    }

    #[test]
    fn greedy_fills_an_empty_space_first_and_then_swaps_the_cheapest_card() {
        let mut broke = view(0, &[CardId::Tower]);
        broke.reserve = vec![Some(CardId::House), None];
        assert_eq!(
            decide(Policy::Greedy, &broke),
            Move::Stash { slot: 0, space: 1 }
        );
        broke.reserve = vec![Some(CardId::Tower), Some(CardId::House)];
        assert_eq!(
            decide(Policy::Greedy, &broke),
            Move::Stash { slot: 0, space: 1 }
        );
    }

    #[test]
    fn greedy_plays_what_fits_before_stashing_what_does_not() {
        let prices = cards();
        let gold = card_price(CardId::Tower, &prices) - 1;
        let state = view(gold, &[CardId::House, CardId::Tower]);
        assert!(matches!(
            decide(Policy::Greedy, &state),
            Move::Play { slot: 0, .. }
        ));
    }

    #[test]
    fn a_card_refused_for_another_reason_is_not_stashed() {
        let state = view(1_000, &[CardId::CastleRepair]);
        assert_eq!(decide(Policy::Greedy, &state), Move::Battle);
    }

    #[test]
    fn greedy_plays_the_reserved_card_once_the_gold_pays_for_it() {
        let mut state = view(1_000, &[CardId::House]);
        state.reserve = vec![Some(CardId::Tower)];
        assert!(matches!(
            decide(Policy::Greedy, &state),
            Move::PlayReserved { lot: Some(_), .. }
        ));
        state.powers = full_powers();
        state.reserve = vec![Some(CardId::Explosion)];
        state.hand.clear();
        assert!(matches!(
            decide(Policy::Greedy, &state),
            Move::ReplacePowerWithReserved { .. }
        ));
    }

    #[test]
    fn greedy_places_an_upgrade_where_it_reaches_the_most_constructions() {
        let mut state = view(1_000, &[CardId::Forge]);
        state.board = Board::starting();
        state.board.place(
            Lot::new(0, 0),
            Construction::new(ConstructionKind::Barracks),
        );
        state
            .board
            .place(Lot::new(2, 0), Construction::new(ConstructionKind::Archery));
        assert_eq!(
            decide(Policy::Greedy, &state),
            Move::Play {
                slot: 0,
                lot: Some(Lot::new(1, 0))
            }
        );
    }

    #[test]
    fn greedy_places_a_construction_where_the_most_upgrades_reach_it() {
        let mut state = view(1_000, &[CardId::Archery]);
        state.board = Board::starting();
        state
            .board
            .place_upgrade(Lot::new(0, 1), UpgradeKind::Forge);
        state
            .board
            .place_upgrade(Lot::new(1, 2), UpgradeKind::Forge);
        assert_eq!(
            decide(Policy::Greedy, &state),
            Move::Play {
                slot: 0,
                lot: Some(Lot::new(0, 2))
            }
        );
    }

    #[test]
    fn a_tower_does_not_count_upgrades_that_ignore_it() {
        let mut board = Board::starting();
        board.place_upgrade(Lot::new(0, 0), UpgradeKind::Banner);
        board.place_upgrade(Lot::new(0, 2), UpgradeKind::Forge);
        assert_eq!(lot_reach(CardId::Tower, Lot::new(1, 0), &board), 0);
        assert_eq!(lot_reach(CardId::Barracks, Lot::new(1, 0), &board), 1);
        assert_eq!(lot_reach(CardId::Tower, Lot::new(0, 1), &board), 1);
    }

    #[test]
    fn greedy_swaps_a_power_when_the_slots_are_full() {
        let mut state = view(1_000, &[CardId::Explosion]);
        state.powers = full_powers();
        assert!(matches!(
            decide(Policy::Greedy, &state),
            Move::ReplacePower { slot: 0, .. }
        ));
    }

    #[test]
    fn saver_keeps_the_gold_that_reaches_the_interest_cap() {
        let prices = cards();
        let price = card_price(CardId::Barracks, &prices);
        let mut state = view(50 + price - 1, &[CardId::Barracks]);
        assert_eq!(
            decide(Policy::Saver, &state),
            Move::Stash { slot: 0, space: 0 }
        );
        assert!(matches!(
            decide(Policy::Greedy, &state),
            Move::Play { slot: 0, .. }
        ));
        let mut kept = stashed(&state, 0);
        assert_eq!(decide(Policy::Saver, &kept), Move::Battle);
        kept.gold = 50 + price;
        assert!(matches!(
            decide(Policy::Saver, &kept),
            Move::PlayReserved { lot: Some(_), .. }
        ));
        state.gold = 50 + price;
        assert!(matches!(
            decide(Policy::Saver, &state),
            Move::Play { slot: 0, .. }
        ));
    }

    #[test]
    fn valid_moves_cover_every_free_lot_and_level_up_and_skip_what_cannot_be_paid() {
        let prices = cards();
        let state = view(
            card_price(CardId::Barracks, &prices),
            &[CardId::Barracks, CardId::Tower],
        );
        let moves = valid_moves(&state, &prices);
        let affordable_tower = card_price(CardId::Tower, &prices) <= state.gold;
        let barracks_lots = moves
            .iter()
            .filter(|step| matches!(step, Move::Play { slot: 0, .. }))
            .count();
        assert_eq!(barracks_lots, 9);
        assert_eq!(
            moves
                .iter()
                .any(|step| matches!(step, Move::Play { slot: 1, .. })),
            affordable_tower
        );
    }

    #[test]
    fn random_only_picks_valid_moves_and_eventually_battles() {
        let prices = cards();
        let state = view(1_000, &[CardId::Barracks, CardId::GoldChest]);
        let valid = valid_moves(&state, &prices);
        let mut rng = GameRng::seeded(9);
        let picks: Vec<Move> = (0..200)
            .map(|_| next_move(Policy::Random, &state, &prices, &mut rng))
            .collect();
        assert!(
            picks
                .iter()
                .all(|step| *step == Move::Battle || valid.contains(step))
        );
        assert!(picks.contains(&Move::Battle));
        assert!(picks.iter().any(|step| *step != Move::Battle));
    }

    #[test]
    fn random_rerolls_only_when_the_gold_pays_for_it() {
        let prices = cards();
        let mut state = view(5, &[]);
        state.reroll_price = 6;
        assert!(!valid_moves(&state, &prices).contains(&Move::Reroll));
        state.reroll_price = 5;
        assert!(valid_moves(&state, &prices).contains(&Move::Reroll));
    }

    #[test]
    fn the_same_seed_gives_the_same_random_moves() {
        let prices = cards();
        let state = view(1_000, &[CardId::Barracks, CardId::Tower, CardId::Forge]);
        let picks = |seed| {
            let mut rng = GameRng::seeded(seed);
            (0..20)
                .map(|_| next_move(Policy::Random, &state, &prices, &mut rng))
                .collect::<Vec<Move>>()
        };
        assert_eq!(picks(3), picks(3));
    }
}
