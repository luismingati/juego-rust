use crate::board::doctrines::Doctrine;
use crate::board::influence::{
    AreaShape, UpgradeKind, area_lots, placed_upgrades_affecting, played_upgrade,
};
use crate::board::plans::{PlanKind, widest_plan};
use crate::board::raising::{raise_refusal, validate_raise};
use crate::board::refinements::{house_shape, houses_affecting};
use crate::board::sheet::{benefits_from, gains_from};
use crate::board::{Board, ConstructionKind, Lot};
use crate::bot::view::PlanningView;
use crate::buildings::seal_house::SealReserved;
use crate::buildings::works::{Work, validate_work};
use crate::cards::decrees::Decree;
use crate::cards::gates::day_refusal;
use crate::cards::reserve::CardSource;
use crate::cards::seals::{Card, Landing, Seal};
use crate::cards::{
    CardId, CardKind, Construct, Refusal, card_def, landing, validate_play, validate_replacement,
};
use crate::core::balance::{Balance, CardBalance};
use crate::core::rng::GameRng;
use crate::meta::omens::OmenAnswer;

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
    Play {
        source: CardSource,
        lot: Option<Lot>,
    },
    ReplacePower {
        source: CardSource,
        discard: usize,
    },
    CopyDecree {
        source: CardSource,
        decree: Decree,
    },
    RaisePlan {
        source: CardSource,
        plan: PlanKind,
    },
    Stash {
        slot: usize,
        space: usize,
    },
    Raise {
        lot: Lot,
    },
    Buy(Work),
    Seal(SealReserved),
    Reroll,
    Battle,
}

pub fn next_move(
    policy: Policy,
    view: &PlanningView,
    balance: &Balance,
    rng: &mut GameRng,
) -> Move {
    match policy {
        Policy::Random => random_move(view, balance, rng),
        Policy::Greedy => greedy_move(view, view.gold, balance),
        Policy::Saver => greedy_move(view, spendable(view.gold, view.interest_goal), balance),
    }
}

pub fn choose_doctrine(policy: Policy, offered: [Doctrine; 2], rng: &mut GameRng) -> Doctrine {
    match policy {
        Policy::Random => offered[rng.below(offered.len())],
        Policy::Greedy | Policy::Saver => offered[0],
    }
}

pub fn choose_pact(policy: Policy, offers: usize, rng: &mut GameRng) -> Option<usize> {
    match policy {
        Policy::Random => Some(rng.below(offers + 1)).filter(|option| *option < offers),
        Policy::Greedy | Policy::Saver => None,
    }
}

pub fn answer_omen(policy: Policy, options: usize, rng: &mut GameRng) -> OmenAnswer {
    match policy {
        Policy::Random => match rng.below(options + 1) {
            option if option < options => OmenAnswer::Take(option),
            _ => OmenAnswer::Decline,
        },
        Policy::Greedy | Policy::Saver => OmenAnswer::Decline,
    }
}

pub fn spendable(gold: u32, interest_goal: u32) -> u32 {
    gold.saturating_sub(interest_goal)
}

pub fn valid_moves(view: &PlanningView, balance: &Balance) -> Vec<Move> {
    let plays =
        (0..view.hand.len()).flat_map(|slot| slot_moves(view, slot, view.gold, &balance.cards));
    let raises = view
        .board
        .lots()
        .filter(|lot| can_raise(view, *lot, view.gold))
        .map(|lot| Move::Raise { lot });
    let works = Work::ALL
        .into_iter()
        .filter(|work| can_buy(view, *work, view.gold, balance))
        .flat_map(|work| match work {
            Work::SealHouse => view.seal_targets().into_iter().map(Move::Seal).collect(),
            work => vec![Move::Buy(work)],
        });
    let reroll = reroll_move(view, view.gold);
    plays.chain(raises).chain(works).chain(reroll).collect()
}

fn can_raise(view: &PlanningView, lot: Lot, budget: u32) -> bool {
    validate_raise(&view.board, lot, budget, &view.raising).is_ok()
}

fn price_of(view: &PlanningView, work: Work, budget: u32, balance: &Balance) -> Option<u32> {
    validate_work(work, &view.works, view.work_day(), budget, &balance.works).ok()
}

fn can_buy(view: &PlanningView, work: Work, budget: u32, balance: &Balance) -> bool {
    price_of(view, work, budget, balance).is_some()
}

fn source_card(source: CardSource, view: &PlanningView) -> Option<Card> {
    match source {
        CardSource::Hand(slot) => view.card(slot),
        CardSource::Reserve(space) => view.reserved(space),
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
    let Some(card) = source_card(source, view).filter(|_| !view.gates_closed()) else {
        return Vec::new();
    };
    if card.id == CardId::Pyre {
        return Vec::new();
    }
    let kingdom = view.kingdom();
    let fits = |lot| validate_play(card, lot, budget, &kingdom, cards);
    if card_def(card.id).needs_lot() {
        return view
            .board
            .lots()
            .filter(|lot| fits(Some(*lot)).is_ok())
            .map(|lot| Move::Play {
                source,
                lot: Some(lot),
            })
            .collect();
    }
    match fits(None) {
        Ok(()) => vec![Move::Play { source, lot: None }],
        Err(Refusal::PowerSlotsFull) => (0..view.powers.powers().len())
            .filter(|discard| {
                validate_replacement(card, *discard, budget, &view.powers, view.rules, cards)
                    .is_ok()
            })
            .map(|discard| Move::ReplacePower { source, discard })
            .collect(),
        Err(Refusal::NeedsDecree) => view
            .decrees
            .copyable()
            .map(|(decree, _)| Move::CopyDecree { source, decree })
            .collect(),
        Err(Refusal::NeedsPlan) => widest_plan(&view.board)
            .map(|plan| Move::RaisePlan { source, plan })
            .into_iter()
            .collect(),
        Err(_) => Vec::new(),
    }
}

fn random_move(view: &PlanningView, balance: &Balance, rng: &mut GameRng) -> Move {
    let mut moves = valid_moves(view, balance);
    moves.push(Move::Battle);
    moves[rng.below(moves.len())]
}

fn greedy_move(view: &PlanningView, budget: u32, balance: &Balance) -> Move {
    let cards = &balance.cards;
    card_move(view, budget, cards)
        .or_else(|| stash_move(view, budget, cards))
        .or_else(|| raise_move(view, budget))
        .or_else(|| work_move(view, budget, balance))
        .or_else(|| reroll_move(view, budget))
        .unwrap_or(Move::Battle)
}

fn card_move(view: &PlanningView, budget: u32, cards: &CardBalance) -> Option<Move> {
    let mut best: Option<((bool, u32), Move)> = None;
    for source in sources(view) {
        let Some(card) = source_card(source, view) else {
            continue;
        };
        let moves = source_moves(view, source, budget, cards);
        if moves.is_empty() {
            continue;
        }
        let step = best_placed(view, &moves);
        let rank = (trains_troops(card.id), move_price(view, card, step, cards));
        if best.is_none_or(|(top, _)| rank > top) {
            best = Some((rank, step));
        }
    }
    best.map(|(_, step)| step)
}

fn move_price(view: &PlanningView, card: Card, step: Move, cards: &CardBalance) -> u32 {
    let lot = match step {
        Move::Play { lot, .. } => lot,
        _ => None,
    };
    let landing = landing(card.id, lot, &view.board, &view.powers);
    view.rules.price(card, landing, cards)
}

fn raise_move(view: &PlanningView, budget: u32) -> Option<Move> {
    let lot = strongest_troop_construction(&view.board)?;
    can_raise(view, lot, budget).then_some(Move::Raise { lot })
}

fn strongest_troop_construction(board: &Board) -> Option<Lot> {
    let mut strongest: Option<((u8, usize), Lot)> = None;
    for (lot, construction) in board.constructions() {
        if construction.kind.troop().is_none() || raise_refusal(construction).is_some() {
            continue;
        }
        let strength = (
            construction.level,
            construction_reach(construction.kind, lot, board),
        );
        if strongest.is_none_or(|(top, _)| strength > top) {
            strongest = Some((strength, lot));
        }
    }
    strongest.map(|(_, lot)| lot)
}

const WALLS_WANTED_BELOW: f32 = 0.5;
const WORK_PRIORITY: [Work; 4] = [
    Work::Walls,
    Work::Keep,
    Work::SecondReserve,
    Work::WiderCourt,
];

fn work_move(view: &PlanningView, budget: u32, balance: &Balance) -> Option<Move> {
    let walls_wanted = view.castle.fraction() < WALLS_WANTED_BELOW;
    WORK_PRIORITY
        .into_iter()
        .filter(|work| *work != Work::Walls || walls_wanted)
        .find(|work| can_buy(view, *work, budget, balance))
        .map(Move::Buy)
        .or_else(|| cheapest_second_grade(view, budget, balance))
}

fn cheapest_second_grade(view: &PlanningView, budget: u32, balance: &Balance) -> Option<Move> {
    Work::ALL
        .into_iter()
        .filter(|work| work.opened_by().is_some())
        .filter_map(|work| {
            let price = price_of(view, work, budget, balance)?;
            let bought = match work {
                Work::SealHouse => Move::Seal(dearest_twin(view, &balance.cards)?),
                work => Move::Buy(work),
            };
            Some((price, bought))
        })
        .min_by_key(|(price, _)| *price)
        .map(|(_, bought)| bought)
}

fn dearest_twin(view: &PlanningView, cards: &CardBalance) -> Option<SealReserved> {
    let price = |target: &SealReserved| {
        view.reserved(target.space)
            .map(|held| view.rules.price(held.id, Landing::Fresh, cards))
    };
    view.seal_targets()
        .into_iter()
        .filter(|target| target.seal == Seal::Twin)
        .rev()
        .max_by_key(price)
}

fn reroll_move(view: &PlanningView, budget: u32) -> Option<Move> {
    let price = view.reroll_price?;
    let playable = day_refusal(view.embargo, &view.rules).is_none();
    (playable && budget >= price).then_some(Move::Reroll)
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
        .map(|held| held.map(|card| view.rules.price(card, Landing::Fresh, cards)))
        .enumerate()
        .min_by_key(|(_, held)| *held)?;
    let mut dearest: Option<(usize, u32)> = None;
    for slot in 0..view.hand.len() {
        let Some(price) = view
            .card(slot)
            .filter(|card| card.id != CardId::Pyre)
            .map(|card| view.rules.price(card, Landing::Fresh, cards))
        else {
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
            source,
            lot: Some(lot),
        } => source_card(source, view).map_or(0, |card| lot_reach(card.id, lot, &view.board)),
        _ => 0,
    }
}

pub fn lot_reach(card: CardId, lot: Lot, board: &Board) -> usize {
    match card_def(card).kind {
        CardKind::Upgrade(upgrade) => upgrade_reach(upgrade, lot, board),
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
        CardKind::Construction(Construct::Building(kind)) => construction_reach(kind, lot, board),
        _ => 0,
    }
}

fn upgrade_reach(upgrade: UpgradeKind, lot: Lot, board: &Board) -> usize {
    let Some(played) = played_upgrade(board, lot, upgrade) else {
        return 0;
    };
    played
        .area(lot, board.size())
        .into_iter()
        .filter_map(|reached| board.construction(reached))
        .filter(|construction| benefits_from(construction.kind, played))
        .count()
}

fn construction_reach(kind: ConstructionKind, lot: Lot, board: &Board) -> usize {
    let upgrades = placed_upgrades_affecting(board, lot)
        .into_iter()
        .filter(|(_, placed)| gains_from(kind, *placed))
        .count();
    let houses = match kind.troop() {
        Some(_) => houses_affecting(board, lot).count(),
        None => 0,
    };
    upgrades + houses
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::levels::Specialization;
    use crate::board::plans::tests::sketch;
    use crate::board::raising::RaiseBalance;
    use crate::board::{Board, Construction, ConstructionKind};
    use crate::buildings::works::Works;
    use crate::cards::decrees::Decrees;
    use crate::cards::run_rules::RunRules;
    use crate::cards::seals::Seal;
    use crate::cards::{CardCollection, CardId, card_price};
    use crate::rounds::embargo::Embargo;
    use crate::units::combat::Health;

    fn cards() -> CardBalance {
        CardBalance::default()
    }

    fn view(gold: u32, hand: &[CardId]) -> PlanningView {
        PlanningView {
            round: 1,
            gold,
            hand: hand.iter().map(|card| Some((*card).into())).collect(),
            reserve: vec![None],
            reroll_price: Some(1_000),
            raising: RaiseBalance::default(),
            board: Board::starting(),
            decrees: Decrees::default(),
            powers: CardCollection::default(),
            castle: Health::full(100.0),
            wave: None,
            interest_goal: 50,
            works: Works::default(),
            rules: RunRules::STANDARD,
            embargo: None,
            reigning: false,
            dawn: Default::default(),
        }
    }

    fn decide(policy: Policy, view: &PlanningView) -> Move {
        next_move(policy, view, &Balance::default(), &mut GameRng::seeded(1))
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
    fn without_a_reroll_price_no_policy_rerolls() {
        let mut stuck = view(1_000, &[]);
        stuck.reroll_price = None;
        let moves = valid_moves(&stuck, &Balance::default());
        assert!(!moves.contains(&Move::Reroll));
        assert_eq!(reroll_move(&stuck, 1_000), None);
    }

    #[test]
    fn greedy_and_saver_decline_the_omen_and_random_covers_every_answer() {
        let mut rng = GameRng::seeded(3);
        for policy in [Policy::Greedy, Policy::Saver] {
            assert_eq!(answer_omen(policy, 3, &mut rng), OmenAnswer::Decline);
        }
        let answers: Vec<OmenAnswer> = (0..400)
            .map(|_| answer_omen(Policy::Random, 3, &mut rng))
            .collect();
        for expected in [
            OmenAnswer::Take(0),
            OmenAnswer::Take(1),
            OmenAnswer::Take(2),
            OmenAnswer::Decline,
        ] {
            let count = answers.iter().filter(|answer| **answer == expected).count();
            assert!((60..=140).contains(&count), "{expected:?}: {count}");
        }
    }

    #[test]
    fn greedy_and_saver_take_the_first_doctrine_without_drawing() {
        let offered = [Doctrine::Ricochet, Doctrine::HeavyTip];
        for policy in [Policy::Greedy, Policy::Saver] {
            let mut rng = GameRng::seeded(3);
            assert_eq!(
                choose_doctrine(policy, offered, &mut rng),
                Doctrine::Ricochet
            );
            assert_eq!(rng.below(1_000), GameRng::seeded(3).below(1_000));
        }
    }

    #[test]
    fn the_random_policy_draws_both_doctrines() {
        let offered = [Doctrine::Taunt, Doctrine::Oath];
        let mut rng = GameRng::seeded(3);
        let picks: Vec<Doctrine> = (0..200)
            .map(|_| choose_doctrine(Policy::Random, offered, &mut rng))
            .collect();
        for doctrine in offered {
            let taken = picks.iter().filter(|pick| **pick == doctrine).count();
            assert!((70..=130).contains(&taken), "{doctrine:?}: {taken}");
        }
    }

    #[test]
    fn greedy_buys_the_most_expensive_card_that_fits_the_gold() {
        let prices = cards();
        let hand = [CardId::House, CardId::Tower, CardId::CastleRepair];
        let rich = view(1_000, &hand);
        let Move::Play {
            source,
            lot: Some(_),
        } = decide(Policy::Greedy, &rich)
        else {
            panic!("a gulosa deveria jogar uma carta");
        };
        assert_eq!(source_card(source, &rich), Some(CardId::Tower.into()));

        let poor = view(
            card_price(CardId::Tower, Landing::Fresh, &prices) - 1,
            &hand,
        );
        let Move::Play { source, .. } = decide(Policy::Greedy, &poor) else {
            panic!("a gulosa deveria jogar a carta que cabe");
        };
        assert_ne!(source_card(source, &poor), Some(CardId::Tower.into()));
    }

    #[test]
    fn greedy_prefers_a_troop_construction_to_a_more_expensive_card() {
        let prices = cards();
        assert!(
            card_price(CardId::Tower, Landing::Fresh, &prices)
                > card_price(CardId::Barracks, Landing::Fresh, &prices)
        );
        let state = view(1_000, &[CardId::Tower, CardId::Barracks, CardId::GoldChest]);
        let Move::Play {
            source,
            lot: Some(_),
        } = decide(Policy::Greedy, &state)
        else {
            panic!("a gulosa deveria construir");
        };
        assert_eq!(source_card(source, &state), Some(CardId::Barracks.into()));
    }

    fn played(policy: Policy, state: &PlanningView) -> Option<CardId> {
        match decide(policy, state) {
            Move::Play { source, .. } => source_card(source, state).map(|card| card.id),
            _ => None,
        }
    }

    #[test]
    fn greedy_buys_the_most_expensive_troop_construction_that_fits_the_gold() {
        let prices = cards();
        let monastery = card_price(CardId::Monastery, Landing::Fresh, &prices);
        assert!(monastery > card_price(CardId::Barracks, Landing::Fresh, &prices));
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
    fn a_seal_discount_only_counts_where_the_seal_passes() {
        let prices = cards();
        let ephemeral = Card::sealed(CardId::Tower, Seal::Ephemeral);
        let discounted = card_price(ephemeral, Landing::Fresh, &prices);
        assert!(discounted < card_price(CardId::Tower, Landing::Fresh, &prices));
        let mut state = view(discounted, &[CardId::Tower]);
        let ranked = Lot::new(0, 0);
        state.board = Board::starting();
        state
            .board
            .place(ranked, Construction::new(ConstructionKind::Tower));
        state.hand = vec![Some(ephemeral)];
        let moves = slot_moves(&state, 0, state.gold, &prices);
        assert!(!moves.is_empty());
        assert!(moves.iter().all(|step| !matches!(
            step,
            Move::Play { lot: Some(lot), .. } if *lot == ranked
        )));
    }

    #[test]
    fn the_bot_neither_plays_nor_stashes_the_pyre() {
        let state = view(1_000, &[CardId::Pyre]);
        assert!(slot_moves(&state, 0, state.gold, &cards()).is_empty());
        let poor = view(0, &[CardId::Pyre]);
        assert_eq!(stash_move(&poor, 0, &cards()), None);
    }

    #[test]
    fn greedy_buys_other_cards_when_no_troop_construction_fits_the_gold() {
        let prices = cards();
        let tower = card_price(CardId::Tower, Landing::Fresh, &prices);
        assert!(card_price(CardId::Monastery, Landing::Fresh, &prices) > tower);
        let short = view(tower, &[CardId::Monastery, CardId::Tower]);
        assert_eq!(played(Policy::Greedy, &short), Some(CardId::Tower));
        let none = view(1_000, &[CardId::Tower, CardId::GoldChest]);
        assert_eq!(played(Policy::Greedy, &none), Some(CardId::Tower));
    }

    #[test]
    fn saver_prefers_a_troop_construction_within_what_it_may_spend() {
        let prices = cards();
        let tower = card_price(CardId::Tower, Landing::Fresh, &prices);
        assert!(tower > card_price(CardId::Barracks, Landing::Fresh, &prices));
        assert!(card_price(CardId::Monastery, Landing::Fresh, &prices) > tower);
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
        assert!(
            card_price(CardId::Tower, Landing::Fresh, &prices)
                > card_price(CardId::House, Landing::Fresh, &prices)
        );
        let broke = view(0, &[CardId::House, CardId::Tower, CardId::Barracks]);
        assert_eq!(
            decide(Policy::Greedy, &broke),
            Move::Stash { slot: 1, space: 0 }
        );
        let kept = stashed(&broke, 1);
        assert_eq!(kept.reserve, [Some(CardId::Tower.into())]);
        assert_eq!(decide(Policy::Greedy, &kept), Move::Battle);
    }

    #[test]
    fn greedy_swaps_the_reserve_only_for_a_more_expensive_card() {
        let mut broke = view(0, &[CardId::Tower]);
        broke.reserve = vec![Some(CardId::House.into())];
        assert_eq!(
            decide(Policy::Greedy, &broke),
            Move::Stash { slot: 0, space: 0 }
        );
        let swapped = stashed(&broke, 0);
        assert_eq!(swapped.card(0), Some(CardId::House.into()));
        assert_eq!(decide(Policy::Greedy, &swapped), Move::Battle);
        let mut same = view(0, &[CardId::Tower]);
        same.reserve = vec![Some(CardId::Tower.into())];
        assert_eq!(decide(Policy::Greedy, &same), Move::Battle);
    }

    #[test]
    fn greedy_fills_an_empty_space_first_and_then_swaps_the_cheapest_card() {
        let mut broke = view(0, &[CardId::Tower]);
        broke.reserve = vec![Some(CardId::House.into()), None];
        assert_eq!(
            decide(Policy::Greedy, &broke),
            Move::Stash { slot: 0, space: 1 }
        );
        broke.reserve = vec![Some(CardId::Tower.into()), Some(CardId::House.into())];
        assert_eq!(
            decide(Policy::Greedy, &broke),
            Move::Stash { slot: 0, space: 1 }
        );
    }

    #[test]
    fn greedy_plays_what_fits_before_stashing_what_does_not() {
        let prices = cards();
        let gold = card_price(CardId::Tower, Landing::Fresh, &prices) - 1;
        let state = view(gold, &[CardId::House, CardId::Tower]);
        assert!(matches!(
            decide(Policy::Greedy, &state),
            Move::Play {
                source: CardSource::Hand(0),
                ..
            }
        ));
    }

    #[test]
    fn a_card_refused_for_another_reason_is_not_stashed() {
        let state = view(100, &[CardId::CastleRepair]);
        assert!(card_price(CardId::CastleRepair, Landing::Fresh, &cards()) <= state.gold);
        assert_eq!(decide(Policy::Greedy, &state), Move::Battle);
    }

    #[test]
    fn greedy_plays_the_reserved_card_once_the_gold_pays_for_it() {
        let mut state = view(1_000, &[CardId::House]);
        state.reserve = vec![Some(CardId::Tower.into())];
        assert!(matches!(
            decide(Policy::Greedy, &state),
            Move::Play {
                source: CardSource::Reserve(_),
                lot: Some(_)
            }
        ));
        state.powers = full_powers();
        state.reserve = vec![Some(CardId::Explosion.into())];
        state.hand.clear();
        assert!(matches!(
            decide(Policy::Greedy, &state),
            Move::ReplacePower {
                source: CardSource::Reserve(_),
                ..
            }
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
                source: CardSource::Hand(0),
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
                source: CardSource::Hand(0),
                lot: Some(Lot::new(0, 2))
            }
        );
    }

    #[test]
    fn a_mirror_reaches_what_its_copy_would_reach_from_the_lot() {
        let mut board = Board::starting();
        board.place_upgrade(Lot::new(0, 0), UpgradeKind::Forge);
        assert_eq!(lot_reach(CardId::Mirror, Lot::new(1, 0), &board), 1);
        assert_eq!(lot_reach(CardId::Mirror, Lot::new(0, 1), &board), 0);
        assert_eq!(lot_reach(CardId::Mirror, Lot::new(2, 2), &board), 0);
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
            Move::ReplacePower {
                source: CardSource::Hand(0),
                ..
            }
        ));
    }

    #[test]
    fn saver_keeps_the_gold_that_reaches_the_interest_cap() {
        let prices = cards();
        let price = card_price(CardId::Barracks, Landing::Fresh, &prices);
        let mut state = view(50 + price - 1, &[CardId::Barracks]);
        assert_eq!(
            decide(Policy::Saver, &state),
            Move::Stash { slot: 0, space: 0 }
        );
        assert!(matches!(
            decide(Policy::Greedy, &state),
            Move::Play {
                source: CardSource::Hand(0),
                ..
            }
        ));
        let mut kept = stashed(&state, 0);
        assert_eq!(decide(Policy::Saver, &kept), Move::Battle);
        kept.gold = 50 + price;
        assert!(matches!(
            decide(Policy::Saver, &kept),
            Move::Play {
                source: CardSource::Reserve(_),
                lot: Some(_)
            }
        ));
        state.gold = 50 + price;
        assert!(matches!(
            decide(Policy::Saver, &state),
            Move::Play {
                source: CardSource::Hand(0),
                ..
            }
        ));
    }

    #[test]
    fn valid_moves_cover_every_free_lot_and_level_up_and_skip_what_cannot_be_paid() {
        let balance = Balance::default();
        let prices = balance.cards;
        let state = view(
            card_price(CardId::Barracks, Landing::Fresh, &prices),
            &[CardId::Barracks, CardId::Tower],
        );
        let moves = valid_moves(&state, &balance);
        let affordable_tower = card_price(CardId::Tower, Landing::Fresh, &prices) <= state.gold;
        let barracks_lots = moves
            .iter()
            .filter(|step| {
                matches!(
                    step,
                    Move::Play {
                        source: CardSource::Hand(0),
                        ..
                    }
                )
            })
            .count();
        assert_eq!(barracks_lots, 9);
        assert_eq!(
            moves.iter().any(|step| matches!(
                step,
                Move::Play {
                    source: CardSource::Hand(1),
                    ..
                }
            )),
            affordable_tower
        );
    }

    #[test]
    fn random_only_picks_valid_moves_and_eventually_battles() {
        let balance = Balance::default();
        let state = view(1_000, &[CardId::Barracks, CardId::GoldChest]);
        let valid = valid_moves(&state, &balance);
        let mut rng = GameRng::seeded(9);
        let picks: Vec<Move> = (0..200)
            .map(|_| next_move(Policy::Random, &state, &balance, &mut rng))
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
        let balance = Balance::default();
        let mut state = view(5, &[]);
        state.reroll_price = Some(6);
        assert!(!valid_moves(&state, &balance).contains(&Move::Reroll));
        state.reroll_price = Some(5);
        assert!(valid_moves(&state, &balance).contains(&Move::Reroll));
    }

    #[test]
    fn the_same_seed_gives_the_same_random_moves() {
        let balance = Balance::default();
        let state = view(1_000, &[CardId::Barracks, CardId::Tower, CardId::Forge]);
        let picks = |seed| {
            let mut rng = GameRng::seeded(seed);
            (0..20)
                .map(|_| next_move(Policy::Random, &state, &balance, &mut rng))
                .collect::<Vec<Move>>()
        };
        assert_eq!(picks(3), picks(3));
    }

    fn trained(level: u8) -> Construction {
        Construction {
            level,
            ..Construction::specialized(ConstructionKind::Barracks, Specialization::Berserkers)
        }
    }

    const WEAKER: Lot = Lot::new(0, 0);
    const STRONGER: Lot = Lot::new(2, 2);

    fn developed(gold: u32) -> PlanningView {
        let mut state = view(gold, &[]);
        state.board.place(WEAKER, trained(3));
        state.board.place(STRONGER, trained(4));
        state.castle.current = 0.4 * state.castle.max;
        state.reroll_price = Some(5);
        state
    }

    #[test]
    fn with_the_gates_closed_nobody_plays_or_rerolls_and_the_gold_buys_levels() {
        let mut state = developed(10_000);
        state.hand = vec![Some(CardId::Tower.into())];
        state.reserve = vec![Some(CardId::Forge.into())];
        state.embargo = Some(Embargo::ClosedGates);
        assert_eq!(
            decide(Policy::Greedy, &state),
            Move::Raise { lot: STRONGER }
        );
        assert!(
            valid_moves(&state, &Balance::default())
                .iter()
                .all(|action| matches!(action, Move::Raise { .. } | Move::Buy(_)))
        );
        state.gold = 0;
        state.reroll_price = Some(0);
        assert_eq!(decide(Policy::Greedy, &state), Move::Battle);
    }

    #[test]
    fn without_a_card_greedy_raises_walls_keeps_completes_works_and_rerolls_in_that_order() {
        assert_eq!(
            decide(Policy::Greedy, &developed(135)),
            Move::Raise { lot: STRONGER }
        );
        let mut state = developed(134);
        assert_eq!(decide(Policy::Greedy, &state), Move::Buy(Work::Walls));
        state.castle.current = 0.5 * state.castle.max;
        assert_eq!(decide(Policy::Greedy, &state), Move::Buy(Work::Keep));
        state.gold = 250;
        state.board = Board::starting();
        state.works = Works::owning(&[(Work::Keep, 3)]);
        assert_eq!(
            decide(Policy::Greedy, &state),
            Move::Buy(Work::SecondReserve)
        );
        state.works = Works::owning(&[(Work::Keep, 3), (Work::SecondReserve, 1)]);
        assert_eq!(decide(Policy::Greedy, &state), Move::Buy(Work::WiderCourt));
        state.works = Works::owning(&[
            (Work::Keep, 3),
            (Work::SecondReserve, 1),
            (Work::WiderCourt, 1),
        ]);
        assert_eq!(decide(Policy::Greedy, &state), Move::Reroll);
        state.gold = 4;
        assert_eq!(decide(Policy::Greedy, &state), Move::Battle);
    }

    #[test]
    fn the_works_of_the_reign_are_only_valid_after_the_victory_and_beside_their_opener() {
        let mut state = view(5_000, &[]);
        state.works = Works::owning(&[(Work::Walls, 1)]);
        let bought = |state: &PlanningView| {
            valid_moves(state, &Balance::default())
                .into_iter()
                .filter_map(|step| match step {
                    Move::Buy(work) => work.opened_by().map(|_| work),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        assert!(bought(&state).is_empty());
        state.reigning = true;
        assert_eq!(bought(&state), [Work::Battlements]);
    }

    #[test]
    fn a_rich_reign_buys_the_cheapest_second_grade_work_after_the_first_ones() {
        let mut state = view(2_000, &[]);
        state.reigning = true;
        state.round = 20;
        let opened = [
            (Work::Walls, 1),
            (Work::Keep, 30),
            (Work::SecondReserve, 1),
            (Work::WiderCourt, 1),
        ];
        let after = |bought: &[(Work, u32)]| Works::owning(&[&opened[..], bought].concat());
        state.works = after(&[]);
        assert_eq!(decide(Policy::Greedy, &state), Move::Buy(Work::Battlements));
        state.works = after(&[(Work::Battlements, 1)]);
        assert_eq!(decide(Policy::Greedy, &state), Move::Buy(Work::Armory));
        state.works = after(&[(Work::Battlements, 2), (Work::Armory, 2)]);
        assert_eq!(decide(Policy::Greedy, &state), Move::Buy(Work::Chancery));
        state.rules.decrees_open = false;
        assert_ne!(decide(Policy::Greedy, &state), Move::Buy(Work::Chancery));
        state.rules.decrees_open = true;
        state.reigning = false;
        assert_eq!(decide(Policy::Greedy, &state), Move::Reroll);
    }

    fn sealing(reserve: &[Card]) -> PlanningView {
        let mut state = view(5_000, &[]);
        state.reigning = true;
        state.reserve = reserve.iter().copied().map(Some).collect();
        state.works = Works::owning(&[
            (Work::Keep, 50),
            (Work::SecondReserve, 1),
            (Work::WiderCourt, 1),
        ]);
        state.gold = 600;
        state
    }

    #[test]
    fn the_seal_house_twins_the_dearest_card_of_the_reserve() {
        let bought =
            |reserve: &[Card]| cheapest_second_grade(&sealing(reserve), 600, &Balance::default());
        let twin = |space| {
            Some(Move::Seal(SealReserved {
                space,
                seal: Seal::Twin,
            }))
        };
        let (cheap, dear) = (CardId::Barracks.into(), CardId::ExplosiveDeath.into());
        assert_eq!(bought(&[cheap, dear]), Some(Move::Buy(Work::Armory)));
        let sealed_only = |reserve: &[Card]| {
            let mut state = sealing(reserve);
            state.works = Works::owning(&[(Work::SecondReserve, 1)]);
            cheapest_second_grade(&state, 600, &Balance::default())
        };
        assert_eq!(sealed_only(&[cheap, dear]), twin(1));
        assert_eq!(sealed_only(&[dear, cheap]), twin(0));
        let twinned = Card::sealed(CardId::ExplosiveDeath, Seal::Twin);
        assert_eq!(sealed_only(&[twinned, cheap]), twin(1));
        assert_eq!(sealed_only(&[twinned, CardId::EternalRain.into()]), None);
    }

    #[test]
    fn the_random_bot_sees_every_card_and_seal_of_the_seal_house() {
        let state = sealing(&[CardId::Tower.into(), CardId::GoldChest.into()]);
        let seals = valid_moves(&state, &Balance::default())
            .into_iter()
            .filter(|step| matches!(step, Move::Seal(_)))
            .count();
        assert_eq!(seals, 4);
        let bare = sealing(&[]);
        assert!(
            !valid_moves(&bare, &Balance::default())
                .iter()
                .any(|step| matches!(step, Move::Seal(_) | Move::Buy(Work::SealHouse)))
        );
    }

    #[test]
    fn a_royal_copy_becomes_one_move_for_each_active_decree() {
        let mut state = view(1_000, &[CardId::RoyalCopy]);
        let copies = |state: &PlanningView| {
            valid_moves(state, &Balance::default())
                .into_iter()
                .filter_map(|step| match step {
                    Move::CopyDecree { decree, .. } => Some(decree),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(copies(&state), []);
        state.decrees = Decrees::with(&[Decree::Fury, Decree::Usury, Decree::Fury]);
        assert_eq!(copies(&state), [Decree::Fury, Decree::Usury]);
        state.gold = 59;
        assert_eq!(copies(&state), []);
    }

    #[test]
    fn the_royal_design_raises_the_widest_plan_in_every_policy() {
        let mut state = view(35, &[CardId::RoyalDesign]);
        let raises = |state: &PlanningView| {
            valid_moves(state, &Balance::default())
                .into_iter()
                .filter(|step| matches!(step, Move::RaisePlan { .. }))
                .collect::<Vec<_>>()
        };
        assert_eq!(raises(&state), []);
        state.board = sketch(&["la.", "mt.", "qqq"]);
        let widest = Move::RaisePlan {
            source: CardSource::Hand(0),
            plan: PlanKind::Square,
        };
        assert_eq!(raises(&state), [widest]);
        assert_eq!(decide(Policy::Greedy, &state), widest);
        state.gold += state.interest_goal;
        assert_eq!(decide(Policy::Saver, &state), widest);
        state.gold = 34;
        assert_eq!(raises(&state), []);
    }

    #[test]
    fn a_card_that_fits_comes_before_levels_and_works() {
        let mut state = developed(1_000);
        state.hand = vec![Some(CardId::GoldChest.into())];
        assert!(matches!(
            decide(Policy::Greedy, &state),
            Move::Play {
                source: CardSource::Hand(0),
                ..
            }
        ));
    }

    #[test]
    fn a_card_that_does_not_fit_is_stashed_before_the_hand_is_rerolled() {
        let mut state = view(10, &[CardId::Tower]);
        state.reroll_price = Some(5);
        assert_eq!(
            decide(Policy::Greedy, &state),
            Move::Stash { slot: 0, space: 0 }
        );
        assert_eq!(decide(Policy::Greedy, &stashed(&state, 0)), Move::Reroll);
    }

    #[test]
    fn saver_buys_levels_and_works_only_with_what_exceeds_the_interest_cap() {
        let goal = developed(0).interest_goal;
        assert_eq!(
            decide(Policy::Saver, &developed(goal + 135)),
            Move::Raise { lot: STRONGER }
        );
        assert_eq!(
            decide(Policy::Saver, &developed(goal + 134)),
            Move::Buy(Work::Walls)
        );
        assert_eq!(decide(Policy::Saver, &developed(goal + 5)), Move::Reroll);
        assert_eq!(decide(Policy::Saver, &developed(goal + 4)), Move::Battle);
    }

    #[test]
    fn valid_moves_include_every_level_and_work_the_gold_pays() {
        let balance = Balance::default();
        assert_eq!(
            valid_moves(&developed(119), &balance),
            [
                Move::Raise { lot: WEAKER },
                Move::Buy(Work::Walls),
                Move::Reroll
            ]
        );
        let mut rich = developed(1_000);
        rich.works = Works::owning(&[(Work::SecondReserve, 1)]);
        assert_eq!(
            valid_moves(&rich, &balance),
            [
                Move::Raise { lot: WEAKER },
                Move::Raise { lot: STRONGER },
                Move::Buy(Work::Walls),
                Move::Buy(Work::Keep),
                Move::Buy(Work::WiderCourt),
                Move::Reroll
            ]
        );
    }
}
