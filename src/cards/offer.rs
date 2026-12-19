use bevy::prelude::*;

use crate::buildings::{Building, BuildingKind};
use crate::cards::effects::{CardPicked, PlayerCards, PowerReplaced};
use crate::cards::powers::DeclinePendingPower;
use crate::cards::{CardId, CardStatus, PlayerContext, SynergyTag, TagSet, generate_offer};
use crate::cards::{reroll_price, skip_reward};
use crate::core::balance::Balance;
use crate::core::rng::GameRng;
use crate::economy::Treasury;
use crate::game::{GameSet, Scenario};
use crate::rounds::waves::WaveKind;
use crate::rounds::{
    CompleteRoundEndStep, ManualRoundEndSteps, RoundEndStep, RoundState, WaveSchedule,
};
use crate::units::{Team, Unit, UnitKind};

pub struct CardOfferPlugin;

impl Plugin for CardOfferPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CardOffer>()
            .add_message::<ChooseCard>()
            .add_message::<RerollOffer>()
            .add_message::<SkipCard>()
            .add_systems(
                Startup,
                claim_card_choice.run_if(resource_equals(Scenario::NewRun)),
            )
            .add_systems(OnEnter(RoundEndStep::CardChoice), open_offer)
            .add_systems(OnExit(RoundEndStep::CardChoice), close_offer)
            .add_systems(
                FixedUpdate,
                (choose_card, skip_card, reroll_offer, finish_power_choice)
                    .chain()
                    .in_set(GameSet::Orders)
                    .run_if(in_state(RoundEndStep::CardChoice)),
            );
    }
}

#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct CardOffer {
    pub cards: Vec<CardId>,
    pub paid_rerolls: u32,
    pub awaiting_power: bool,
}

impl CardOffer {
    pub fn is_open(&self) -> bool {
        !self.cards.is_empty() && !self.awaiting_power
    }

    pub fn reroll_price(&self, cards: &PlayerCards, balance: &Balance) -> u32 {
        reroll_price(self.paid_rerolls, cards.free_reroll_used, &balance.cards)
    }
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChooseCard(pub usize);

#[derive(Message, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RerollOffer;

#[derive(Message, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SkipCard;

pub fn claim_card_choice(mut manual: ResMut<ManualRoundEndSteps>) {
    manual.claim(RoundEndStep::CardChoice);
}

pub fn unit_tag(kind: UnitKind) -> SynergyTag {
    match kind {
        UnitKind::Warrior => SynergyTag::Warrior,
        UnitKind::Lancer => SynergyTag::Lancer,
        UnitKind::Archer => SynergyTag::Archer,
        UnitKind::Monk => SynergyTag::Monk,
    }
}

pub fn building_tag(kind: BuildingKind) -> Option<SynergyTag> {
    match kind {
        BuildingKind::Tower => Some(SynergyTag::Tower),
        BuildingKind::Castle
        | BuildingKind::House
        | BuildingKind::Barracks
        | BuildingKind::Archery
        | BuildingKind::Monastery => None,
    }
}

pub fn player_context(
    units: impl IntoIterator<Item = UnitKind>,
    buildings: impl IntoIterator<Item = BuildingKind>,
) -> PlayerContext {
    let present = units
        .into_iter()
        .map(unit_tag)
        .chain(buildings.into_iter().filter_map(building_tag))
        .fold(TagSet::default(), TagSet::with);
    PlayerContext {
        present,
        available: PlayerContext::new_run().available.union(present),
    }
}

pub fn is_after_elite(schedule: &WaveSchedule) -> bool {
    schedule
        .plan
        .as_ref()
        .is_some_and(|plan| matches!(plan.kind, WaveKind::Elite | WaveKind::Boss))
}

#[derive(bevy::ecs::system::SystemParam)]
struct OfferSource<'w, 's> {
    balance: Res<'w, Balance>,
    round: Res<'w, RoundState>,
    schedule: Res<'w, WaveSchedule>,
    rng: ResMut<'w, GameRng>,
    units: Query<'w, 's, (&'static UnitKind, &'static Team), With<Unit>>,
    buildings: Query<'w, 's, &'static Building>,
}

impl OfferSource<'_, '_> {
    fn roll(&mut self, cards: &mut PlayerCards) -> Vec<CardId> {
        let context = player_context(
            self.units
                .iter()
                .filter(|(_, team)| **team == Team::Player)
                .map(|(kind, _)| *kind),
            self.buildings.iter().map(|building| building.kind),
        );
        generate_offer(
            self.round.round,
            &cards.collection,
            &context,
            &mut self.rng,
            &mut cards.pity,
            is_after_elite(&self.schedule),
            &self.balance.cards,
        )
        .to_vec()
    }
}

fn open_offer(
    manual: Res<ManualRoundEndSteps>,
    mut source: OfferSource,
    mut cards: ResMut<PlayerCards>,
    mut offer: ResMut<CardOffer>,
) {
    if !manual.is_manual(RoundEndStep::CardChoice) {
        return;
    }
    *offer = CardOffer {
        cards: source.roll(&mut cards),
        paid_rerolls: 0,
        awaiting_power: false,
    };
}

fn close_offer(mut offer: ResMut<CardOffer>) {
    *offer = CardOffer::default();
}

fn complete(offer: &mut CardOffer, completed: &mut MessageWriter<CompleteRoundEndStep>) {
    *offer = CardOffer::default();
    completed.write(CompleteRoundEndStep(RoundEndStep::CardChoice));
}

fn choose_card(
    balance: Res<Balance>,
    cards: Res<PlayerCards>,
    mut choices: MessageReader<ChooseCard>,
    mut offer: ResMut<CardOffer>,
    mut picks: MessageWriter<CardPicked>,
    mut completed: MessageWriter<CompleteRoundEndStep>,
) {
    for ChooseCard(index) in choices.read() {
        if !offer.is_open() {
            continue;
        }
        let Some(card) = offer.cards.get(*index).copied() else {
            continue;
        };
        picks.write(CardPicked(card));
        let status = cards.collection.status_of(card, &balance.cards);
        if status == CardStatus::RequiresDiscard {
            offer.awaiting_power = true;
        } else {
            complete(&mut offer, &mut completed);
        }
    }
}

fn skip_card(
    balance: Res<Balance>,
    mut skips: MessageReader<SkipCard>,
    mut offer: ResMut<CardOffer>,
    mut treasury: ResMut<Treasury>,
    mut completed: MessageWriter<CompleteRoundEndStep>,
) {
    for SkipCard in skips.read() {
        if !offer.is_open() {
            continue;
        }
        treasury.gold += skip_reward(&balance.cards);
        complete(&mut offer, &mut completed);
    }
}

fn reroll_offer(
    mut rerolls: MessageReader<RerollOffer>,
    mut source: OfferSource,
    mut cards: ResMut<PlayerCards>,
    mut offer: ResMut<CardOffer>,
    mut treasury: ResMut<Treasury>,
) {
    for RerollOffer in rerolls.read() {
        if !offer.is_open() {
            continue;
        }
        let price = offer.reroll_price(&cards, &source.balance);
        if treasury.gold < price {
            continue;
        }
        treasury.gold -= price;
        if cards.free_reroll_used {
            offer.paid_rerolls += 1;
        } else {
            cards.free_reroll_used = true;
        }
        offer.cards = source.roll(&mut cards);
    }
}

fn finish_power_choice(
    mut replacements: MessageReader<PowerReplaced>,
    mut declines: MessageReader<DeclinePendingPower>,
    mut offer: ResMut<CardOffer>,
    mut completed: MessageWriter<CompleteRoundEndStep>,
) {
    let resolved = replacements.read().count() + declines.read().count() > 0;
    if offer.awaiting_power && resolved {
        complete(&mut offer, &mut completed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::{CardType, card_def};
    use crate::core::sim::Sim;
    use crate::rounds::RunPhase;

    fn card_choice_sim() -> Sim {
        let mut sim = Sim::new();
        sim.spawn_castle();
        sim.world_mut()
            .resource_mut::<ManualRoundEndSteps>()
            .claim(RoundEndStep::CardChoice);
        sim.start_rounds();
        sim
    }

    fn phase(sim: &Sim) -> RunPhase {
        *sim.world().resource::<State<RunPhase>>().get()
    }

    fn step(sim: &Sim) -> Option<RoundEndStep> {
        sim.world()
            .get_resource::<State<RoundEndStep>>()
            .map(|state| *state.get())
    }

    fn end_round(sim: &mut Sim, round: u32) {
        sim.world_mut().resource_mut::<RoundState>().round = round;
        sim.world_mut()
            .resource_mut::<NextState<RunPhase>>()
            .set(RunPhase::RoundEnd);
        let reached = sim.run_until(1.0, |sim| step(sim) == Some(RoundEndStep::CardChoice));
        assert!(reached, "card choice never opened");
    }

    fn offer(sim: &Sim) -> CardOffer {
        sim.resource::<CardOffer>()
    }

    fn gold(sim: &Sim) -> u32 {
        sim.resource::<Treasury>().gold
    }

    fn set_gold(sim: &mut Sim, gold: u32) {
        sim.world_mut().resource_mut::<Treasury>().gold = gold;
    }

    fn send<M: Message>(sim: &mut Sim, message: M) {
        sim.world_mut().write_message(message);
        sim.step();
        sim.step();
    }

    fn force_offer(sim: &mut Sim, cards: [CardId; 3]) {
        sim.world_mut().resource_mut::<CardOffer>().cards = cards.to_vec();
    }

    fn types(cards: &[CardId]) -> Vec<CardType> {
        cards.iter().map(|id| card_def(*id).card_type).collect()
    }

    #[test]
    fn context_tags_come_from_units_and_buildings() {
        let context = player_context(
            [UnitKind::Archer],
            [BuildingKind::Castle, BuildingKind::Tower],
        );
        assert!(context.present.contains(SynergyTag::Archer));
        assert!(context.present.contains(SynergyTag::Tower));
        assert!(!context.present.contains(SynergyTag::Warrior));
        assert!(context.available.contains(SynergyTag::Warrior));
        assert!(context.available.contains(SynergyTag::Tower));
        let empty = player_context([], [BuildingKind::Castle]);
        assert!(!empty.available.contains(SynergyTag::Tower));
    }

    #[test]
    fn card_choice_opens_with_three_distinct_cards() {
        let mut sim = card_choice_sim();
        end_round(&mut sim, 1);
        let offer = offer(&sim);
        assert!(offer.is_open());
        assert_eq!(offer.cards.len(), 3);
        assert!(
            offer
                .cards
                .iter()
                .all(|c| offer.cards.iter().filter(|o| *o == c).count() == 1)
        );
    }

    #[test]
    fn same_seed_gives_the_same_offer() {
        let mut first = card_choice_sim();
        let mut second = card_choice_sim();
        end_round(&mut first, 4);
        end_round(&mut second, 4);
        assert_eq!(offer(&first).cards, offer(&second).cards);
    }

    #[test]
    fn rounds_one_to_three_offer_an_upgrade_a_power_and_a_boon() {
        let mut sim = card_choice_sim();
        for round in 1..=3 {
            end_round(&mut sim, round);
            assert_eq!(
                types(&offer(&sim).cards),
                vec![CardType::Upgrade, CardType::Power, CardType::Boon],
                "round {round}"
            );
            send(&mut sim, SkipCard);
            assert_eq!(phase(&sim), RunPhase::Preparation);
        }
    }

    #[test]
    fn choosing_a_maxed_upgrade_keeps_it_out_of_later_offers() {
        let mut sim = card_choice_sim();
        end_round(&mut sim, 1);
        force_offer(&mut sim, [CardId::Fencing, CardId::Plunder, CardId::WarCry]);
        send(&mut sim, ChooseCard(1));
        assert_eq!(
            sim.resource::<PlayerCards>()
                .collection
                .upgrade_count(CardId::Plunder),
            1
        );
        assert_eq!(phase(&sim), RunPhase::Preparation);
        set_gold(&mut sim, 100_000);
        for round in 2..=12 {
            end_round(&mut sim, round);
            for _ in 0..5 {
                assert!(!offer(&sim).cards.contains(&CardId::Plunder));
                send(&mut sim, RerollOffer);
            }
            send(&mut sim, SkipCard);
        }
    }

    #[test]
    fn boon_chosen_on_the_screen_applies_and_preparation_follows() {
        let mut sim = card_choice_sim();
        end_round(&mut sim, 4);
        force_offer(
            &mut sim,
            [CardId::GoldChest, CardId::Fencing, CardId::WarCry],
        );
        set_gold(&mut sim, 0);
        send(&mut sim, ChooseCard(0));
        let chest = CardId::GoldChest.def().values.amount as u32;
        let income = Balance::default().rounds.preparation_gold_income;
        assert_eq!(phase(&sim), RunPhase::Preparation);
        assert_eq!(sim.resource::<RoundState>().round, 5);
        assert_eq!(gold(&sim), chest + income);
        assert!(!offer(&sim).is_open());
    }

    #[test]
    fn rerolling_is_free_once_per_run_then_costs_more_each_time() {
        let mut sim = card_choice_sim();
        end_round(&mut sim, 4);
        set_gold(&mut sim, 100);
        let cards = Balance::default().cards;
        send(&mut sim, RerollOffer);
        assert_eq!(gold(&sim), 100);
        assert!(sim.resource::<PlayerCards>().free_reroll_used);
        send(&mut sim, RerollOffer);
        assert_eq!(gold(&sim), 100 - cards.reroll_base_price);
        send(&mut sim, RerollOffer);
        let second = cards.reroll_base_price + cards.reroll_price_step;
        assert_eq!(gold(&sim), 100 - cards.reroll_base_price - second);
        assert!(offer(&sim).is_open());
        send(&mut sim, SkipCard);
        end_round(&mut sim, 5);
        assert_eq!(offer(&sim).paid_rerolls, 0);
        set_gold(&mut sim, 100);
        send(&mut sim, RerollOffer);
        assert_eq!(gold(&sim), 100 - cards.reroll_base_price);
    }

    #[test]
    fn reroll_without_gold_is_refused() {
        let mut sim = card_choice_sim();
        sim.world_mut()
            .resource_mut::<PlayerCards>()
            .free_reroll_used = true;
        end_round(&mut sim, 4);
        let before = offer(&sim).cards;
        set_gold(&mut sim, 5);
        send(&mut sim, RerollOffer);
        assert_eq!(gold(&sim), 5);
        assert_eq!(offer(&sim).cards, before);
        assert_eq!(offer(&sim).paid_rerolls, 0);
    }

    #[test]
    fn skipping_gives_gold_and_starts_the_next_preparation() {
        let mut sim = card_choice_sim();
        end_round(&mut sim, 4);
        sim.run_secs(1.0);
        assert_eq!(step(&sim), Some(RoundEndStep::CardChoice));
        set_gold(&mut sim, 0);
        send(&mut sim, SkipCard);
        let balance = Balance::default();
        assert_eq!(phase(&sim), RunPhase::Preparation);
        assert_eq!(sim.resource::<RoundState>().round, 5);
        assert_eq!(
            gold(&sim),
            skip_reward(&balance.cards) + balance.rounds.preparation_gold_income
        );
    }

    #[test]
    fn fifth_power_keeps_the_choice_open_until_resolved() {
        let mut sim = card_choice_sim();
        for card in [
            CardId::ArrowRain,
            CardId::WarCry,
            CardId::Wildfire,
            CardId::DivineHeal,
        ] {
            sim.world_mut().write_message(CardPicked(card));
            sim.step();
        }
        end_round(&mut sim, 4);
        force_offer(
            &mut sim,
            [CardId::Explosion, CardId::Fencing, CardId::GoldChest],
        );
        send(&mut sim, ChooseCard(0));
        assert_eq!(step(&sim), Some(RoundEndStep::CardChoice));
        assert!(offer(&sim).awaiting_power);
        assert!(!offer(&sim).is_open());
        sim.run_secs(0.5);
        assert_eq!(step(&sim), Some(RoundEndStep::CardChoice));
        send(&mut sim, PowerReplaced { slot: 2 });
        assert_eq!(phase(&sim), RunPhase::Preparation);
        let cards = sim.resource::<PlayerCards>();
        assert_eq!(cards.collection.powers()[2].card, CardId::Explosion);
    }

    #[test]
    fn declining_the_fifth_power_also_ends_the_choice() {
        let mut sim = card_choice_sim();
        for card in [
            CardId::ArrowRain,
            CardId::WarCry,
            CardId::Wildfire,
            CardId::DivineHeal,
        ] {
            sim.world_mut().write_message(CardPicked(card));
            sim.step();
        }
        end_round(&mut sim, 4);
        force_offer(
            &mut sim,
            [CardId::Explosion, CardId::Fencing, CardId::GoldChest],
        );
        send(&mut sim, ChooseCard(0));
        send(&mut sim, DeclinePendingPower);
        assert_eq!(phase(&sim), RunPhase::Preparation);
        assert_eq!(sim.resource::<PlayerCards>().pending_power, None);
    }

    #[test]
    fn new_run_holds_the_card_choice() {
        let sim = Sim::new_run();
        assert!(
            sim.resource::<ManualRoundEndSteps>()
                .is_manual(RoundEndStep::CardChoice)
        );
    }

    #[test]
    fn unclaimed_card_choice_passes_straight_through() {
        let mut sim = Sim::new();
        sim.spawn_castle();
        sim.start_rounds();
        sim.world_mut()
            .resource_mut::<NextState<RunPhase>>()
            .set(RunPhase::RoundEnd);
        let reached = sim.run_until(1.0, |sim| phase(sim) == RunPhase::Preparation);
        assert!(reached);
        assert!(offer(&sim).cards.is_empty());
    }
}
