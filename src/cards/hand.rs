use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::board::demolition::{Demolisher, Refund, validate_demolition};
use crate::board::refinements::level_up_by;
use crate::board::ruins::lot_entry_extra;
use crate::board::{Board, Lot};
use crate::buildings::works::Works;
use crate::buildings::{Building, BuildingKind, healed_castle};
use crate::cards::decrees::Decrees;
use crate::cards::effects::PlayerCards;
use crate::cards::fusions::{
    Fusion, FusionRecord, fusion_progress, legendary_offer, legendary_on_board,
};
use crate::cards::gates::CardOrders;
use crate::cards::pyre::burns;
use crate::cards::reserve::Reserve;
use crate::cards::run_rules::{Checkout, run_rules};
use crate::cards::seals::{Card, Landing, effect_copies, passed_seal};
use crate::cards::{
    CardId, CardKind, Construct, Deal, HAND_SIZE, Kingdom, Refusal, deal_hand, landing,
    reroll_price, validate_play,
};
use crate::core::balance::Balance;
use crate::core::rng::GameRng;
use crate::economy::Treasury;
use crate::game::GameSet;
use crate::meta::loadout::RunLoadout;
use crate::meta::omens::{AnswerOmenSet, Omen, OmenSettled, omen_settled};
use crate::meta::relics::loadout_effects;
use crate::rounds::decisions::PlanningOrders;
use crate::rounds::run_effects::RunEffects;
use crate::rounds::second_dawn::SecondDawn;
use crate::rounds::{MorningStep, RunPhase};
use crate::units::combat::Health;

pub struct HandPlugin;

impl Plugin for HandPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Hand>()
            .add_message::<PlayCard>()
            .add_message::<RerollHand>()
            .add_message::<CardPlayed>()
            .add_systems(
                OnEnter(RunPhase::Planning),
                deal_new_hand.in_set(MorningStep::Hand).run_if(omen_settled),
            )
            .add_systems(OnEnter(RunPhase::Battle), discard_hand)
            .add_systems(
                FixedUpdate,
                deal_new_hand
                    .in_set(GameSet::Orders)
                    .after(AnswerOmenSet)
                    .run_if(on_message::<OmenSettled>),
            )
            .add_systems(
                FixedUpdate,
                (play_cards, reroll_hand)
                    .chain()
                    .in_set(GameSet::Orders)
                    .run_if(in_state(RunPhase::Planning)),
            );
    }
}

#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct Hand {
    pub slots: Vec<Option<Card>>,
    pub rerolls: u32,
    pub free_rerolls: u32,
}

impl Hand {
    pub fn dealt(cards: Vec<impl Into<Card>>) -> Self {
        Self {
            slots: cards.into_iter().map(|card| Some(card.into())).collect(),
            rerolls: 0,
            free_rerolls: 0,
        }
    }

    pub fn card(&self, slot: usize) -> Option<Card> {
        self.slots.get(slot).copied().flatten()
    }

    pub fn cards(&self) -> impl Iterator<Item = Card> + '_ {
        self.slots.iter().flatten().copied()
    }

    pub fn legendary(&self) -> Option<Card> {
        self.cards().find(|card| Fusion::of_card(card.id).is_some())
    }

    pub fn reroll_price(
        &self,
        balance: &Balance,
        loadout: &RunLoadout,
        effects: &RunEffects,
    ) -> Option<u32> {
        if loadout.has_omen(Omen::NoReturn) {
            return None;
        }
        Some(match self.rerolls.checked_sub(self.free_rerolls) {
            Some(paid) => {
                reroll_price(paid, &balance.cards)
                    * loadout.crest_rules(balance).reroll_price
                    * effects.reroll_price_factor(balance)
            }
            None => 0,
        })
    }
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlayCard {
    pub slot_in_hand: usize,
    pub lot: Option<Lot>,
}

#[derive(Message, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RerollHand;

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct CardPlayed {
    pub card: Card,
    pub lot: Option<Lot>,
}

pub fn castle_wounded<'a>(buildings: impl IntoIterator<Item = (&'a Building, &'a Health)>) -> bool {
    buildings
        .into_iter()
        .any(|(building, health)| building.kind == BuildingKind::Castle && health.is_wounded())
}

#[derive(SystemParam)]
pub(crate) struct Dealer<'w, 's> {
    balance: Res<'w, Balance>,
    board: Res<'w, Board>,
    loadout: Res<'w, RunLoadout>,
    rng: ResMut<'w, GameRng>,
    cards: ResMut<'w, PlayerCards>,
    decrees: Res<'w, Decrees>,
    fusions: ResMut<'w, FusionRecord>,
    reserve: Res<'w, Reserve>,
    works: Res<'w, Works>,
    dawn: Res<'w, SecondDawn>,
    buildings: Query<'w, 's, (&'static Building, &'static Health)>,
}

impl Dealer<'_, '_> {
    fn deal_keeping(&mut self, kept: Option<Card>) -> Vec<Card> {
        let mut cards = self.deal();
        if let Some(legendary) = kept.or_else(|| self.offer_legendary()) {
            cards.push(legendary);
        }
        cards
    }

    fn offer_legendary(&mut self) -> Option<Card> {
        let complete: Vec<Fusion> =
            fusion_progress(&self.board, &self.decrees, &self.cards.collection)
                .complete
                .into_iter()
                .filter(|fusion| !legendary_on_board(*fusion, &self.board))
                .filter(|fusion| !self.reserve.holds(fusion.card()))
                .collect();
        let chance = self.balance.cards.legendary_return_chance;
        let fusion = legendary_offer(&complete, &self.fusions, chance, &mut self.rng)?;
        self.fusions.mark_offered(fusion);
        Some(fusion.card().into())
    }

    fn deal(&mut self) -> Vec<Card> {
        let wounded = castle_wounded(self.buildings.iter());
        let PlayerCards { collection, pity } = &mut *self.cards;
        let kingdom = Kingdom {
            board: &self.board,
            collection,
            decrees: &self.decrees,
            castle_wounded: wounded,
            rules: run_rules(&self.loadout, &self.balance),
            dawn: *self.dawn,
        };
        let deal = Deal {
            size: loadout_effects(&self.loadout, &self.balance).hand_size(HAND_SIZE)
                + self.works.court_cards(&self.balance.works)
                + omen_cards(&self.loadout, &self.balance),
        };
        deal_hand(&mut self.rng, &kingdom, pity, deal, &self.balance.cards)
    }
}

pub fn omen_cards(loadout: &RunLoadout, balance: &Balance) -> usize {
    match loadout.has_omen(Omen::NoReturn) {
        true => balance.omens.no_return_cards,
        false => 0,
    }
}

pub(crate) fn deal_new_hand(mut dealer: Dealer, mut hand: ResMut<Hand>) {
    let free_rerolls = loadout_effects(&dealer.loadout, &dealer.balance).free_rerolls;
    *hand = Hand {
        free_rerolls,
        ..Hand::dealt(dealer.deal_keeping(None))
    };
}

fn discard_hand(mut hand: ResMut<Hand>) {
    hand.slots.clear();
}

pub(crate) fn reroll_hand(
    mut requests: PlanningOrders<RerollHand>,
    mut dealer: Dealer,
    loadout: Res<RunLoadout>,
    effects: Res<RunEffects>,
    mut hand: ResMut<Hand>,
    mut treasury: ResMut<Treasury>,
) {
    for RerollHand in requests.read() {
        let Some(price) = hand
            .reroll_price(&dealer.balance, &loadout, &effects)
            .filter(|price| treasury.gold >= *price)
        else {
            continue;
        };
        treasury.gold -= price;
        let rerolls = hand.rerolls + 1;
        let kept = hand.legendary();
        *hand = Hand {
            rerolls,
            free_rerolls: hand.free_rerolls,
            ..Hand::dealt(dealer.deal_keeping(kept))
        };
    }
}

#[derive(SystemParam)]
pub(crate) struct Kingdoms<'w, 's> {
    board: ResMut<'w, Board>,
    cards: ResMut<'w, PlayerCards>,
    decrees: Res<'w, Decrees>,
    checkout: Checkout<'w>,
    loadout: Res<'w, RunLoadout>,
    dawn: Res<'w, SecondDawn>,
    rng: ResMut<'w, GameRng>,
    demolisher: Demolisher<'w>,
    buildings: Query<'w, 's, (&'static Building, &'static mut Health)>,
}

impl Kingdoms<'_, '_> {
    pub(crate) fn play(&mut self, card: Card, lot: Option<Lot>, balance: &Balance) -> bool {
        if self.check(card, lot, balance).is_err() {
            return false;
        }
        self.apply(card, lot, balance);
        true
    }

    fn check(&self, card: Card, lot: Option<Lot>, balance: &Balance) -> Result<(), Refusal> {
        let kingdom = Kingdom {
            board: &self.board,
            collection: &self.cards.collection,
            decrees: &self.decrees,
            castle_wounded: castle_wounded(self.buildings.iter()),
            rules: self.checkout.rules(&self.decrees),
            dawn: *self.dawn,
        };
        validate_play(
            card,
            lot,
            self.checkout.treasury.gold,
            &kingdom,
            &balance.cards,
        )
    }

    fn apply(&mut self, card: Card, lot: Option<Lot>, balance: &Balance) {
        let landing = landing(card.id, lot, &self.board, &self.cards.collection);
        let price = self.checkout.buy(card, landing, lot, &self.decrees);
        let seal = passed_seal(card.seal, landing);
        let copies = effect_copies(seal);
        match (card.id.def().kind, lot) {
            (CardKind::Construction(Construct::Building(kind)), Some(lot)) => {
                let current = self.board.construction(lot);
                let extra = lot_entry_extra(&self.board, lot, seal, &self.decrees);
                let built = level_up_by(current, kind, extra, &mut self.rng);
                self.board.place(lot, built);
                self.board.pay(lot, price);
                self.board.grant_seal(lot, seal);
            }
            (CardKind::Upgrade(kind), Some(lot)) => {
                self.board.place_upgrade(lot, kind);
                self.board.pay(lot, price);
                self.board.grant_seal(lot, seal);
            }
            (CardKind::Construction(Construct::Expand), _) => {
                for _ in 0..copies {
                    self.board.expand();
                }
            }
            (CardKind::Power, _) => {
                self.cards
                    .collection
                    .take_power(card, balance.cards.max_power_slots);
            }
            (CardKind::Boon, Some(lot)) => self.burn(lot),
            (CardKind::Boon, _) => self.grant_boon(card.id, copies),
            (CardKind::Legendary(fusion), Some(lot)) => {
                self.board.transform(lot, fusion);
                self.board.pay(lot, price);
            }
            _ => {}
        }
    }

    fn burn(&mut self, lot: Lot) {
        self.demolisher.demolish(
            &mut self.board,
            &mut self.checkout.treasury,
            lot,
            Refund::Whole,
        );
    }

    pub(crate) fn burn_pair(&mut self, card: Card, lots: [Lot; 2], balance: &Balance) -> bool {
        let rules = self.checkout.rules(&self.decrees);
        let price = rules.price(card, Landing::Fresh, &balance.cards);
        let allowed = lots[0] != lots[1]
            && rules.refusal().is_none()
            && burns(card, &self.board) == lots.len()
            && lots
                .iter()
                .all(|lot| validate_demolition(&self.board, *lot).is_ok());
        if !allowed || self.checkout.treasury.gold < price {
            return false;
        }
        self.checkout
            .buy(card, Landing::Fresh, Some(lots[0]), &self.decrees);
        for lot in lots {
            self.burn(lot);
        }
        true
    }

    fn grant_boon(&mut self, card: CardId, copies: u32) {
        let amount = card.def().values.amount * copies as f32;
        match card {
            CardId::GoldChest => self.checkout.treasury.earn(amount as u32),
            CardId::CastleRepair => self.repair_castle(amount),
            _ => {}
        }
    }

    fn repair_castle(&mut self, amount: f32) {
        for (building, mut health) in &mut self.buildings {
            if building.kind == BuildingKind::Castle {
                *health = healed_castle(*health, health.max * amount, &self.loadout);
            }
        }
    }
}

fn play_cards(
    balance: Res<Balance>,
    mut requests: CardOrders<PlayCard>,
    mut hand: ResMut<Hand>,
    mut kingdoms: Kingdoms,
) {
    for &PlayCard { slot_in_hand, lot } in requests.read() {
        let Some(card) = hand.card(slot_in_hand) else {
            continue;
        };
        if !kingdoms.play(card, lot, &balance) {
            continue;
        }
        hand.slots[slot_in_hand] = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::influence::UpgradeKind;
    use crate::board::{Construction, ConstructionKind, MAX_SIZE, squads::SquadMember};
    use crate::buildings::works::Work;
    use crate::cards::Rarity;
    use crate::cards::card_price;
    use crate::cards::decrees::Decree;
    use crate::cards::seals::Landing;
    use crate::core::sim::Sim;
    use crate::meta::relics::RelicId;
    use crate::rounds::StartBattle;
    use crate::units::{Team, UnitKind};
    use bevy::math::UVec2;

    fn planning_sim() -> Sim {
        let mut sim = Sim::new_run();
        sim.step();
        sim
    }

    fn give_hand(sim: &mut Sim, cards: &[CardId]) {
        *sim.world_mut().resource_mut::<Hand>() = Hand::dealt(cards.to_vec());
    }

    fn set_gold(sim: &mut Sim, gold: u32) {
        sim.world_mut().resource_mut::<Treasury>().gold = gold;
    }

    fn gold(sim: &Sim) -> u32 {
        sim.resource::<Treasury>().gold
    }

    fn send<M: Message>(sim: &mut Sim, message: M) {
        sim.world_mut().write_message(message);
        sim.step();
        sim.step();
    }

    fn play(sim: &mut Sim, slot_in_hand: usize, lot: Option<Lot>) {
        send(sim, PlayCard { slot_in_hand, lot });
    }

    fn price(sim: &Sim, card: CardId) -> u32 {
        card_price(card, Landing::Fresh, &sim.resource::<Balance>().cards)
    }

    fn start_battle(sim: &mut Sim) {
        send(sim, StartBattle);
        assert_eq!(
            *sim.world().resource::<State<RunPhase>>().get(),
            RunPhase::Battle
        );
    }

    fn fielded(sim: &mut Sim, kind: UnitKind, lot: Lot) -> usize {
        sim.world_mut()
            .query::<(&UnitKind, &Team, &SquadMember)>()
            .iter(sim.world())
            .filter(|(k, t, m)| **k == kind && **t == Team::Player && m.lot == lot)
            .count()
    }

    #[test]
    fn the_hand_of_a_run_weighs_the_archetypes_of_the_active_decrees() {
        let mut sim = planning_sim();
        sim.world_mut()
            .resource_mut::<Balance>()
            .cards
            .archetype_weight = 1e9;
        sim.world_mut()
            .insert_resource(Decrees::with(&[Decree::Martyrs]));
        set_gold(&mut sim, 1_000_000);
        let mut with_uncommons = 0;
        for _ in 0..40 {
            send(&mut sim, RerollHand);
            let hand: Vec<CardId> = sim.resource::<Hand>().cards().map(|card| card.id).collect();
            if hand
                .iter()
                .any(|card| card.def().rarity == Rarity::Uncommon)
            {
                with_uncommons += 1;
                let deadly = [
                    CardId::BloodPact,
                    CardId::Martyrs,
                    CardId::Foundations,
                    CardId::Pyre,
                ];
                assert!(hand.iter().any(|card| deadly.contains(card)), "{hand:?}");
            }
        }
        assert!(with_uncommons > 10);
    }

    #[test]
    fn planning_deals_three_cards() {
        let sim = planning_sim();
        let hand = sim.resource::<Hand>();
        assert_eq!(hand.cards().count(), HAND_SIZE);
        assert_eq!(hand.rerolls, 0);
    }

    #[test]
    fn with_no_return_the_hand_has_one_more_card_and_cannot_be_rerolled() {
        let mut sim = Sim::new_run_with(Omen::NoReturn);
        sim.step();
        let first = sim.resource::<Hand>();
        assert_eq!(first.cards().count(), HAND_SIZE + 1);
        for free_rerolls in [0, 1] {
            sim.world_mut().resource_mut::<Hand>().free_rerolls = free_rerolls;
            set_gold(&mut sim, 1_000);
            send(&mut sim, RerollHand);
            let kept = sim.resource::<Hand>();
            assert_eq!((kept.slots, kept.rerolls), (first.slots.clone(), 0));
            assert_eq!(gold(&sim), 1_000);
        }
    }

    #[test]
    fn the_fullest_hand_has_seven_cards() {
        let mut sim = Sim::new_run_with(Omen::NoReturn);
        sim.world_mut().resource_mut::<RunLoadout>().relics = vec![RelicId::GoldenChalice];
        sim.world_mut()
            .insert_resource(Works::owning(&[(Work::WiderCourt, 1)]));
        sim.world_mut()
            .resource_mut::<Board>()
            .place_upgrade(Lot::new(0, 0), UpgradeKind::Graveyard);
        sim.world_mut()
            .insert_resource(Decrees::with(&[Decree::ExplosiveDeath]));
        sim.world_mut()
            .run_system_cached(deal_new_hand)
            .expect("nova Mão");
        let hand = sim.resource::<Hand>();
        assert_eq!(hand.cards().count(), 7);
        assert!(hand.legendary().is_some());
    }

    #[test]
    fn same_seed_deals_the_same_first_hand() {
        assert_eq!(
            planning_sim().resource::<Hand>(),
            planning_sim().resource::<Hand>()
        );
    }

    #[test]
    fn playing_an_archery_charges_gold_and_fields_archers_next_battle() {
        let mut sim = planning_sim();
        give_hand(
            &mut sim,
            &[CardId::GoldChest, CardId::Archery, CardId::Tower],
        );
        let lot = Lot::new(0, 2);
        let before = gold(&sim);
        play(&mut sim, 1, Some(lot));
        assert_eq!(gold(&sim), before - price(&sim, CardId::Archery));
        assert_eq!(
            sim.resource::<Board>().construction(lot),
            Some(Construction::new(ConstructionKind::Archery))
        );
        let hand = sim.resource::<Hand>();
        assert_eq!(hand.card(1), None);
        assert_eq!(hand.cards().count(), 2);
        start_battle(&mut sim);
        let expected = sim.resource::<Balance>().board.squad_sizes[0] as usize;
        assert_eq!(fielded(&mut sim, UnitKind::Archer, lot), expected);
        assert!(sim.resource::<Hand>().slots.is_empty());
    }

    #[test]
    fn refused_plays_change_nothing() {
        let mut sim = planning_sim();
        give_hand(&mut sim, &[CardId::Archery, CardId::Lancery, CardId::Tower]);
        let board = sim.resource::<Board>();
        set_gold(&mut sim, 1000);
        play(&mut sim, 0, Some(board.center()));
        play(&mut sim, 1, None);
        play(&mut sim, 2, Some(Lot::new(7, 7)));
        play(&mut sim, 5, Some(Lot::new(0, 0)));
        set_gold(&mut sim, 1);
        play(&mut sim, 0, Some(Lot::new(0, 0)));
        assert_eq!(gold(&sim), 1);
        assert_eq!(sim.resource::<Board>(), board);
        assert_eq!(sim.resource::<Hand>().cards().count(), 3);
    }

    #[test]
    fn rerolling_costs_more_each_time_and_resets_next_round() {
        let mut sim = planning_sim();
        let b = sim.resource::<Balance>().cards;
        set_gold(&mut sim, 100);
        send(&mut sim, RerollHand);
        assert_eq!(gold(&sim), 100 - b.reroll_base_price);
        send(&mut sim, RerollHand);
        let spent = 2 * b.reroll_base_price + b.reroll_price_step;
        assert_eq!(gold(&sim), 100 - spent);
        let hand = sim.resource::<Hand>();
        assert_eq!(hand.rerolls, 2);
        assert_eq!(hand.cards().count(), HAND_SIZE);
        set_gold(&mut sim, 1);
        send(&mut sim, RerollHand);
        assert_eq!(gold(&sim), 1);
        assert_eq!(sim.resource::<Hand>(), hand);
    }

    #[test]
    fn expanding_grows_the_board_up_to_five_by_five_and_keeps_buildings() {
        let mut sim = planning_sim();
        set_gold(&mut sim, 10_000);
        let start = sim.resource::<Board>();
        let mut sizes = vec![start.size()];
        for _ in 0..6 {
            give_hand(&mut sim, &[CardId::Expand]);
            play(&mut sim, 0, None);
            sizes.push(sim.resource::<Board>().size());
        }
        assert_eq!(
            sizes,
            vec![
                UVec2::new(3, 3),
                UVec2::new(4, 3),
                UVec2::new(4, 4),
                UVec2::new(5, 4),
                MAX_SIZE,
                MAX_SIZE,
                MAX_SIZE,
            ]
        );
        let board = sim.resource::<Board>();
        assert_eq!(
            board.construction(start.center()),
            start.construction(start.center())
        );
        assert_eq!(sim.resource::<Hand>().card(0), Some(CardId::Expand.into()));
        let spent = 10_000 - gold(&sim);
        assert_eq!(spent, 4 * price(&sim, CardId::Expand));
    }

    #[test]
    fn houses_add_troops_to_squads_in_cross_and_markets_raise_income() {
        let mut sim = planning_sim();
        set_gold(&mut sim, 10_000);
        let center = sim.resource::<Board>().center();
        give_hand(&mut sim, &[CardId::House, CardId::House, CardId::Market]);
        play(&mut sim, 0, Some(Lot::new(center.x + 1, center.y)));
        play(&mut sim, 1, Some(Lot::new(0, 0)));
        play(&mut sim, 2, Some(Lot::new(0, 2)));
        let balance = sim.resource::<Balance>();
        let gold_before_battle = gold(&sim);
        start_battle(&mut sim);
        let expected = balance.board.squad_sizes[0] + balance.board.house_bonus;
        assert_eq!(
            fielded(&mut sim, UnitKind::Warrior, center),
            expected as usize
        );
        sim.run_until(60.0, |sim| {
            let enemies: Vec<Entity> = sim
                .world_mut()
                .query_filtered::<Entity, With<crate::rounds::WaveEnemy>>()
                .iter(sim.world())
                .collect();
            for enemy in enemies {
                sim.edit::<Health>(enemy, |h| h.current = 0.0);
            }
            *sim.world().resource::<State<RunPhase>>().get() == RunPhase::Spoils
        });
        let round_gold = sim.resource::<crate::economy::bounty::RoundGold>();
        assert_eq!(round_gold.income, balance.rounds.round_income);
        assert_eq!(round_gold.market, balance.board.market_income);
        assert_eq!(gold(&sim), gold_before_battle + round_gold.total());
    }

    #[test]
    fn playing_an_upgrade_puts_it_on_a_free_lot_and_boosts_its_area() {
        use crate::board::influence::{UpgradeBoost, UpgradeKind};
        let mut sim = planning_sim();
        set_gold(&mut sim, 1000);
        let center = sim.resource::<Board>().center();
        give_hand(&mut sim, &[CardId::Forge, CardId::Graveyard]);
        play(&mut sim, 1, Some(center));
        let forge_lot = Lot::new(center.x, center.y + 1);
        play(&mut sim, 0, Some(forge_lot));
        let board = sim.resource::<Board>();
        assert_eq!(board.upgrade(forge_lot), Some(UpgradeKind::Forge));
        assert!(board.construction(center).is_some());
        assert_eq!(gold(&sim), 1000 - price(&sim, CardId::Forge));
        assert_eq!(
            sim.resource::<Hand>().card(1),
            Some(CardId::Graveyard.into())
        );
        start_battle(&mut sim);
        let boosted: Vec<UpgradeBoost> = sim
            .world_mut()
            .query::<(&UpgradeBoost, &SquadMember)>()
            .iter(sim.world())
            .filter(|(_, member)| member.lot == center)
            .map(|(boost, _)| *boost)
            .collect();
        assert!(!boosted.is_empty());
        assert!(boosted.iter().all(|boost| boost.damage > 0.0));
    }

    #[test]
    fn powers_take_a_free_slot_and_full_slots_refuse_new_ones() {
        let mut sim = planning_sim();
        set_gold(&mut sim, 10_000);
        give_hand(
            &mut sim,
            &[CardId::ArrowRain, CardId::WarCry, CardId::Wildfire],
        );
        for slot in 0..3 {
            play(&mut sim, slot, None);
        }
        give_hand(
            &mut sim,
            &[CardId::DivineHeal, CardId::Explosion, CardId::WarCry],
        );
        play(&mut sim, 0, None);
        play(&mut sim, 1, None);
        play(&mut sim, 2, None);
        let cards = sim.resource::<PlayerCards>();
        assert_eq!(cards.collection.powers().len(), 4);
        assert_eq!(cards.collection.power_slot_of(CardId::Explosion), None);
        assert_eq!(cards.collection.powers()[1].uses_per_round, 2);
        assert_eq!(
            sim.resource::<Hand>().card(1),
            Some(CardId::Explosion.into())
        );
    }

    #[test]
    fn boons_pay_gold_or_repair_the_castle() {
        let mut sim = planning_sim();
        let castle = sim
            .world_mut()
            .query::<(Entity, &Building)>()
            .iter(sim.world())
            .find(|(_, b)| b.kind == BuildingKind::Castle)
            .map(|(e, _)| e)
            .unwrap();
        give_hand(&mut sim, &[CardId::CastleRepair, CardId::GoldChest]);
        set_gold(&mut sim, 100);
        play(&mut sim, 0, None);
        assert_eq!(gold(&sim), 100);
        sim.edit::<Health>(castle, |h| h.current = h.max * 0.5);
        play(&mut sim, 0, None);
        let health = sim.get::<Health>(castle);
        assert!((health.current - health.max * 0.8).abs() < 1e-3);
        let after_repair = gold(&sim);
        assert_eq!(after_repair, 100 - price(&sim, CardId::CastleRepair));
        play(&mut sim, 1, None);
        let chest = CardId::GoldChest.def().values.amount as u32;
        assert_eq!(
            gold(&sim),
            after_repair - price(&sim, CardId::GoldChest) + chest
        );
    }

    #[test]
    fn restarting_during_planning_deals_a_fresh_hand() {
        let mut sim = planning_sim();
        give_hand(&mut sim, &[CardId::GoldChest]);
        play(&mut sim, 0, None);
        send(&mut sim, crate::rounds::restart::RestartRun);
        sim.begin_run();
        assert_eq!(sim.resource::<Hand>().cards().count(), HAND_SIZE);
    }
}
