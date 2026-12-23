use bevy::prelude::*;

use crate::board::Board;
use crate::buildings::Building;
use crate::cards::archetypes::archetype_weight;
use crate::cards::decrees::Decrees;
use crate::cards::effects::PlayerCards;
use crate::cards::fusions::Fusion;
use crate::cards::hand::{Hand, castle_wounded};
use crate::cards::run_rules::{RunRules, run_rules};
use crate::cards::seals::{Card, SealRoom, roll_seal};
use crate::cards::{CardId, Kingdom, Rarity, catalog, playable_somewhere};
use crate::core::balance::Balance;
use crate::core::rng::GameRng;
use crate::meta::loadout::RunLoadout;
use crate::rounds::enemy_choice::{EnemyChoice, FactionReward, offer_factions, reward_times};
use crate::rounds::restart::RunSetup;
use crate::rounds::second_dawn::SecondDawn;
use crate::rounds::{BattleEnded, BattleOutcome, MorningStep, RoundState, RunPhase, SpoilsStep};
use crate::units::Faction;
use crate::units::combat::Health;

pub struct FactionCardsPlugin;

impl Plugin for FactionCardsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FactionCards>()
            .add_systems(RunSetup, forget_faction_cards)
            .add_systems(
                OnEnter(RunPhase::Spoils),
                earn_faction_card
                    .in_set(SpoilsStep::Factions)
                    .before(offer_factions),
            )
            .add_systems(
                OnEnter(RunPhase::Planning),
                deliver_faction_card.in_set(MorningStep::FactionCard),
            );
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FactionCardBalance {
    pub chance_by_traits: [f32; 3],
}

impl Default for FactionCardBalance {
    fn default() -> Self {
        Self {
            chance_by_traits: [0.25, 0.5, 1.0],
        }
    }
}

#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct FactionCards {
    offered: Vec<CardId>,
    pub earned: Option<Faction>,
}

impl FactionCards {
    pub fn having_offered(cards: &[CardId]) -> Self {
        Self {
            offered: cards.to_vec(),
            earned: None,
        }
    }

    pub fn already_offered(&self, card: CardId) -> bool {
        self.offered.contains(&card)
    }

    pub fn left_in_cycle(&self, useful: &[CardId]) -> Vec<CardId> {
        let left: Vec<CardId> = useful
            .iter()
            .copied()
            .filter(|card| !self.already_offered(*card))
            .collect();
        if left.is_empty() {
            useful.to_vec()
        } else {
            left
        }
    }

    pub fn mark_offered(&mut self, card: CardId, set: &[CardId], useful: &[CardId]) {
        if self.already_offered(card) {
            self.restart_cycle(set);
        }
        self.offered.push(card);
        if useful.iter().all(|card| self.already_offered(*card)) {
            self.restart_cycle(set);
        }
    }

    fn restart_cycle(&mut self, set: &[CardId]) {
        self.offered.retain(|card| !set.contains(card));
    }
}

pub fn faction_set(faction: Faction) -> Vec<CardId> {
    catalog()
        .iter()
        .filter(|def| def.faction == Some(faction))
        .map(|def| def.id)
        .collect()
}

pub fn open_set(faction: Faction, rules: &RunRules) -> Vec<CardId> {
    let set = faction_set(faction).into_iter();
    set.filter(|card| rules.allows(*card)).collect()
}

pub fn faction_card_chance(traits: usize, balance: &FactionCardBalance) -> f32 {
    let last = balance.chance_by_traits.len() - 1;
    balance.chance_by_traits[traits.min(last)]
}

pub fn faction_chance(
    faction: Faction,
    traits: usize,
    at_war: bool,
    rules: &RunRules,
    balance: &FactionCardBalance,
) -> Option<f32> {
    (!open_set(faction, rules).is_empty()).then(|| match at_war {
        true => 1.0,
        false => faction_card_chance(traits, balance),
    })
}

pub fn chance_label(chance: f32) -> String {
    match chance >= 1.0 {
        true => "Certa".to_string(),
        false => format!("1 em {}", (1.0 / chance).round() as u32),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShownCard {
    pub id: CardId,
    pub offered: bool,
    pub barred: Option<&'static str>,
}

pub fn shown_set(faction: Faction, cards: &FactionCards, rules: &RunRules) -> Vec<ShownCard> {
    faction_set(faction)
        .into_iter()
        .map(|id| ShownCard {
            id,
            offered: cards.already_offered(id),
            barred: rules.barred_by(id),
        })
        .collect()
}

pub fn with_faction_card(hand: &[Card], card: Card, rares_due: usize) -> Option<Vec<Card>> {
    let is_rare = |held: &Card| held.id.def().rarity == Rarity::Rare;
    let rares_are_due = hand.iter().filter(|held| is_rare(held)).count() <= rares_due;
    let slot = hand.iter().rposition(|held| {
        Fusion::of_card(held.id).is_none() && !(rares_are_due && is_rare(held))
    })?;
    let mut dealt = hand.to_vec();
    dealt[slot] = card;
    Some(dealt)
}

fn forget_faction_cards(mut faction_cards: ResMut<FactionCards>) {
    *faction_cards = FactionCards::default();
}

fn earn_faction_card(
    balance: Res<Balance>,
    loadout: Res<RunLoadout>,
    round: Res<RoundState>,
    choice: Res<EnemyChoice>,
    mut ended: MessageReader<BattleEnded>,
    mut rng: ResMut<GameRng>,
    mut faction_cards: ResMut<FactionCards>,
) {
    let cleared = ended
        .read()
        .any(|ended| ended.outcome == BattleOutcome::WaveDefeated && ended.round == round.round);
    let Some(option) = choice.chosen_for(round.round).filter(|_| cleared) else {
        return;
    };
    let traits = option.traits.len();
    let rules = run_rules(&loadout, &balance);
    let Some(chance) = faction_chance(
        option.faction,
        traits,
        option.war.is_some(),
        &rules,
        &balance.cards.faction,
    ) else {
        return;
    };
    if rng.next_f32() < chance {
        faction_cards.earned = Some(option.faction);
    }
}

pub fn deliver_faction_card(
    balance: Res<Balance>,
    loadout: Res<RunLoadout>,
    round: Res<RoundState>,
    choice: Res<EnemyChoice>,
    board: Res<Board>,
    decrees: Res<Decrees>,
    dawn: Res<SecondDawn>,
    cards: Res<PlayerCards>,
    buildings: Query<(&Building, &Health)>,
    mut rng: ResMut<GameRng>,
    mut hand: ResMut<Hand>,
    mut faction_cards: ResMut<FactionCards>,
) {
    let Some(faction) = faction_cards.earned.take() else {
        return;
    };
    let kingdom = Kingdom {
        board: &board,
        collection: &cards.collection,
        decrees: &decrees,
        castle_wounded: castle_wounded(buildings.iter()),
        rules: run_rules(&loadout, &balance),
        dawn: *dawn,
    };
    let set = faction_set(faction);
    let useful: Vec<CardId> = open_set(faction, &kingdom.rules)
        .into_iter()
        .filter(|card| playable_somewhere(*card, &kingdom).is_ok())
        .collect();
    let pool = faction_cards.left_in_cycle(&useful);
    let owned = kingdom.archetypes();
    let weights: Vec<f32> = pool
        .iter()
        .map(|card| archetype_weight(*card, owned, &balance.cards))
        .collect();
    let Some(card) = rng.weighted_index(&weights).map(|picked| pool[picked]) else {
        return;
    };
    let rares_due = match choice.chosen_for(round.round).map(|option| option.reward) {
        Some(FactionReward::RareCard) => reward_times(&loadout, &balance.omens) as usize,
        _ => 0,
    };
    let held: Vec<Card> = hand.cards().collect();
    let sealed = roll_seal(card, SealRoom::of(&board), &balance.cards.seals, &mut rng);
    if let Some(dealt) = with_faction_card(&held, sealed, rares_due) {
        hand.slots = dealt.into_iter().map(Some).collect();
        faction_cards.mark_offered(card, &set, &useful);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::hand::RerollHand;
    use crate::cards::reserve::{Reserve, StashCard};
    use crate::core::sim::Sim;
    use crate::economy::Treasury;
    use crate::meta::omens::Omen;
    use crate::meta::trials::Trial;
    use crate::rounds::enemy_choice::War;
    use crate::rounds::traits::{WaveTrait, WaveTraits};

    const A: CardId = CardId::Forge;
    const B: CardId = CardId::Wall;
    const C: CardId = CardId::Altar;

    #[test]
    fn more_traits_make_the_faction_card_likelier() {
        let balance = FactionCardBalance::default();
        let chances: Vec<f32> = (0..5)
            .map(|traits| faction_card_chance(traits, &balance))
            .collect();
        assert_eq!(chances, [0.25, 0.5, 1.0, 1.0, 1.0]);
        assert_eq!(
            chances[..3]
                .iter()
                .copied()
                .map(chance_label)
                .collect::<Vec<_>>(),
            ["1 em 4", "1 em 2", "Certa"]
        );
        assert_eq!(
            faction_chance(Faction::Yellow, 1, false, &RunRules::STANDARD, &balance),
            Some(0.5)
        );
        assert_eq!(
            faction_chance(Faction::Yellow, 0, true, &RunRules::STANDARD, &balance),
            Some(1.0)
        );
        assert_eq!(
            faction_chance(Faction::Black, 1, true, &RunRules::STANDARD, &balance),
            None
        );
    }

    #[test]
    fn a_card_returns_only_after_every_useful_one_was_offered() {
        for set in [vec![A], vec![A, B], vec![A, B, C]] {
            let mut cards = FactionCards::default();
            for _ in 0..3 {
                let mut seen = Vec::new();
                for _ in 0..set.len() {
                    let next = cards.left_in_cycle(&set)[0];
                    assert!(!seen.contains(&next));
                    cards.mark_offered(next, &set, &set);
                    seen.push(next);
                }
                assert!(set.iter().all(|card| !cards.already_offered(*card)));
            }
        }
    }

    #[test]
    fn a_useless_card_neither_comes_nor_holds_the_cycle() {
        let set = [A, B, C];
        let mut cards = FactionCards::having_offered(&[A]);
        assert_eq!(cards.left_in_cycle(&[A, B]), [B]);
        cards.mark_offered(B, &set, &[A, B]);
        assert_eq!(cards.left_in_cycle(&set), set);
        let stuck = FactionCards::having_offered(&[A]);
        assert_eq!(stuck.left_in_cycle(&[A]), [A]);
        assert!(stuck.left_in_cycle(&[]).is_empty());
    }

    #[test]
    fn restarting_a_cycle_forgets_only_that_faction() {
        let mut cards = FactionCards::having_offered(&[C]);
        cards.mark_offered(A, &[A], &[A]);
        assert!(cards.already_offered(C) && !cards.already_offered(A));
    }

    #[test]
    fn faction_cards_are_only_dealt_by_their_faction() {
        for def in catalog() {
            let expected = def
                .faction
                .is_some_and(|faction| faction_set(faction).contains(&def.id));
            assert_eq!(expected, def.faction.is_some());
        }
        assert!(faction_set(Faction::Black).is_empty());
        assert_eq!(CardId::Pension.def().faction, Some(Faction::Yellow));
    }

    const LAWLESS: RunRules = RunRules {
        decrees_open: false,
        ..RunRules::STANDARD
    };

    #[test]
    fn without_decrees_the_set_shows_what_is_barred_and_promises_nothing_empty() {
        let balance = FactionCardBalance::default();
        let chance = |faction| faction_chance(faction, 2, true, &LAWLESS, &balance);
        assert_eq!(chance(Faction::Red), None);
        assert_eq!(chance(Faction::Yellow), Some(1.0));
        assert_eq!(open_set(Faction::Yellow, &LAWLESS), [CardId::Granary]);
        let barred = |rules| {
            shown_set(Faction::Yellow, &FactionCards::default(), rules)
                .into_iter()
                .filter_map(|shown| shown.barred)
                .collect::<Vec<_>>()
        };
        assert_eq!(barred(&LAWLESS), ["Sem lei", "Sem lei"]);
        assert!(barred(&RunRules::STANDARD).is_empty());
    }

    fn hand(cards: &[CardId]) -> Vec<Card> {
        cards.iter().copied().map(Card::from).collect()
    }

    #[test]
    fn the_faction_card_takes_an_ordinary_slot() {
        let pension = Card::from(CardId::Pension);
        let swap = |cards: &[CardId], rares| with_faction_card(&hand(cards), pension, rares);
        let legendary = [CardId::Tower, CardId::Forge, CardId::Inferno];
        assert_eq!(
            swap(&legendary, 0).unwrap(),
            hand(&[CardId::Tower, CardId::Pension, CardId::Inferno])
        );
        let rare = [CardId::Tower, CardId::Forge, CardId::Market];
        assert_eq!(
            swap(&rare, 1).unwrap(),
            hand(&[CardId::Tower, CardId::Pension, CardId::Market])
        );
        assert_eq!(
            swap(&rare, 0).unwrap(),
            hand(&[CardId::Tower, CardId::Forge, CardId::Pension])
        );
        let two_rares = [CardId::Market, CardId::Tower, CardId::Arena];
        assert_eq!(
            swap(&two_rares, 1).unwrap(),
            hand(&[CardId::Market, CardId::Tower, CardId::Pension])
        );
        assert_eq!(
            swap(&two_rares, 2).unwrap(),
            hand(&[CardId::Market, CardId::Pension, CardId::Arena])
        );
        assert_eq!(swap(&[CardId::Inferno], 0), None);
    }

    fn send<M: Message>(sim: &mut Sim, message: M) {
        sim.world_mut().write_message(message);
        sim.step();
        sim.step();
    }

    fn yellow_day(traits: &[WaveTrait]) -> Sim {
        let mut sim = days::planning_day(7);
        let mut choice = sim.world_mut().resource_mut::<EnemyChoice>();
        let chosen = choice.chosen.as_mut().expect("Onda escolhida");
        chosen.faction = Faction::Yellow;
        chosen.traits = traits
            .iter()
            .fold(WaveTraits::NONE, |all, wave_trait| all.with(*wave_trait));
        sim
    }

    const TWO_TRAITS: [WaveTrait; 2] = [WaveTrait::Swift, WaveTrait::Profane];

    fn dealt(sim: &Sim) -> Vec<CardId> {
        sim.resource::<Hand>().cards().map(|card| card.id).collect()
    }

    fn yellow_card(sim: &Sim) -> Option<CardId> {
        dealt(sim)
            .into_iter()
            .find(|card| card.def().faction == Some(Faction::Yellow))
    }

    #[test]
    fn beating_two_traits_always_brings_a_card_of_that_faction() {
        let mut sim = yellow_day(&TWO_TRAITS);
        let before = dealt(&sim).len();
        assert_eq!(yellow_card(&sim), None);
        days::end_battle(&mut sim);
        days::next_day(&mut sim, FactionReward::RareCard);
        let hand = dealt(&sim);
        assert!(yellow_card(&sim).is_some(), "{hand:?}");
        assert_eq!(hand.len(), before);
        assert!(hand.iter().any(|card| card.def().rarity == Rarity::Rare));
    }

    fn face(sim: &mut Sim, faction: Faction) {
        let mut choice = sim.world_mut().resource_mut::<EnemyChoice>();
        let chosen = choice.chosen.as_mut().expect("Onda escolhida");
        chosen.faction = faction;
        chosen.traits = TWO_TRAITS
            .into_iter()
            .fold(WaveTraits::NONE, WaveTraits::with);
    }

    #[test]
    fn a_lawless_run_only_gets_what_is_not_a_decree_and_the_cycle_restarts() {
        let mut sim = days::planning_day(6);
        sim.world_mut().resource_mut::<RunLoadout>().trial = Some(Trial::Lawless);
        for _ in 0..2 {
            face(&mut sim, Faction::Yellow);
            days::end_battle(&mut sim);
            let earned = sim.resource::<FactionCards>().earned;
            assert_eq!(earned, Some(Faction::Yellow));
            days::next_day(&mut sim, FactionReward::Gold(1));
            assert_eq!(yellow_card(&sim), Some(CardId::Granary));
        }
        face(&mut sim, Faction::Red);
        days::end_battle(&mut sim);
        assert_eq!(sim.resource::<FactionCards>().earned, None);
    }

    #[test]
    fn blindfolded_the_rares_come_twice_and_the_faction_card_once() {
        let mut sim = yellow_day(&TWO_TRAITS);
        sim.world_mut().resource_mut::<RunLoadout>().omen = Some(Omen::Blindfold);
        days::end_battle(&mut sim);
        days::next_day(&mut sim, FactionReward::RareCard);
        let hand = dealt(&sim);
        let count =
            |wanted: &dyn Fn(CardId) -> bool| hand.iter().filter(|card| wanted(**card)).count();
        assert_eq!(count(&|card| card.def().faction.is_some()), 1, "{hand:?}");
        assert_eq!(
            count(&|card| card.def().faction.is_none() && card.def().rarity == Rarity::Rare),
            2,
            "{hand:?}"
        );
    }

    #[test]
    fn beating_the_faction_at_war_always_brings_its_card_even_without_a_trait() {
        for seed in 0..6 {
            let mut sim = yellow_day(&[]);
            declare_war(&mut sim);
            *sim.world_mut().resource_mut::<GameRng>() = GameRng::seeded(seed);
            days::end_battle(&mut sim);
            days::next_day(&mut sim, FactionReward::Gold(1));
            assert!(yellow_card(&sim).is_some(), "seed {seed}");
        }
    }

    fn declare_war(sim: &mut Sim) {
        let mut choice = sim.world_mut().resource_mut::<EnemyChoice>();
        let chosen = choice.chosen.as_mut().expect("Onda escolhida");
        chosen.war = Some(War { extra_traits: 0 });
    }

    #[test]
    fn a_leak_brings_no_faction_card() {
        let mut sim = yellow_day(&TWO_TRAITS);
        declare_war(&mut sim);
        days::day_after(&mut sim);
        assert_eq!(yellow_card(&sim), None);
    }

    fn with_a_yellow_card() -> (Sim, CardId) {
        let mut sim = yellow_day(&TWO_TRAITS);
        days::end_battle(&mut sim);
        days::next_day(&mut sim, FactionReward::Gold(1));
        let card = yellow_card(&sim).expect("carta da Amarela");
        (sim, card)
    }

    #[test]
    fn the_shown_set_marks_the_dealt_card_until_the_cycle_restarts() {
        let (mut sim, card) = with_a_yellow_card();
        let offered = |sim: &Sim| -> Vec<CardId> {
            shown_set(
                Faction::Yellow,
                &sim.resource::<FactionCards>(),
                &RunRules::STANDARD,
            )
            .into_iter()
            .filter(|shown| shown.offered)
            .map(|shown| shown.id)
            .collect()
        };
        assert_eq!(offered(&sim), [card]);
        let set = faction_set(Faction::Yellow);
        let mut cards = sim.world_mut().resource_mut::<FactionCards>();
        for other in set.iter().filter(|other| **other != card) {
            cards.mark_offered(*other, &set, &set);
        }
        assert!(offered(&sim).is_empty());
    }

    #[test]
    fn the_faction_card_may_come_with_a_seal() {
        for (chance, sealed) in [(0.0, false), (1.0, true)] {
            let mut sim = yellow_day(&TWO_TRAITS);
            sim.world_mut().resource_mut::<Balance>().cards.seals.chance = chance;
            days::end_battle(&mut sim);
            days::next_day(&mut sim, FactionReward::Gold(1));
            let card = sim
                .resource::<Hand>()
                .cards()
                .find(|card| card.id.def().faction == Some(Faction::Yellow))
                .expect("carta da Amarela");
            assert_eq!(card.seal.is_some(), sealed);
        }
    }

    #[test]
    fn changing_the_hand_loses_the_faction_card() {
        let (mut sim, _) = with_a_yellow_card();
        sim.world_mut().resource_mut::<Treasury>().gold = 1000;
        for _ in 0..20 {
            send(&mut sim, RerollHand);
            assert_eq!(yellow_card(&sim), None);
        }
    }

    #[test]
    fn the_reserve_keeps_the_faction_card() {
        let (mut sim, card) = with_a_yellow_card();
        let slot_in_hand = dealt(&sim).iter().position(|held| *held == card).unwrap();
        send(
            &mut sim,
            StashCard {
                slot_in_hand,
                space: 0,
            },
        );
        days::day_after(&mut sim);
        assert!(sim.resource::<Reserve>().holds(card));
    }
}

#[cfg(test)]
pub(crate) mod days {
    use super::*;
    use crate::core::sim::Sim;
    use crate::game::Scenario;
    use crate::rounds::enemy_choice::ChooseFaction;
    use crate::rounds::{LeaveSpoils, StartBattle, WaveEnemy};
    use crate::units::Team;

    pub fn phase(sim: &Sim) -> RunPhase {
        *sim.world().resource::<State<RunPhase>>().get()
    }

    pub fn planning_day(round: u32) -> Sim {
        let mut sim = Sim::build(Scenario::NewRun, |b| b.castle.max_health = 1e6);
        sim.step();
        sim.close_the_court();
        sim.world_mut().resource_mut::<RoundState>().round = round - 1;
        day_after(&mut sim);
        sim
    }

    pub fn day_after(sim: &mut Sim) {
        fight(sim, |sim| {
            let arrived = sim.count::<WaveEnemy>() > 0;
            let troops: Vec<Entity> = sim
                .world_mut()
                .query_filtered::<(Entity, &Team), With<crate::units::Unit>>()
                .iter(sim.world())
                .filter(|(_, team)| arrived && **team == Team::Player)
                .map(|(entity, _)| entity)
                .collect();
            for troop in troops {
                sim.edit::<Health>(troop, |health| health.current = 0.0);
            }
        });
        assert!(sim.resource::<RoundState>().last_leak > 0.0);
        next_day(sim, FactionReward::Gold(1));
    }

    pub fn end_battle(sim: &mut Sim) {
        sim.hold_the_line();
        fight(sim, |sim| {
            let wave: Vec<Entity> = sim
                .world_mut()
                .query_filtered::<Entity, With<WaveEnemy>>()
                .iter(sim.world())
                .collect();
            for enemy in wave {
                sim.edit::<Health>(enemy, |health| health.current = 0.0);
            }
        });
    }

    fn fight(sim: &mut Sim, mut strike: impl FnMut(&mut Sim)) {
        sim.world_mut().write_message(StartBattle);
        assert!(sim.run_until(20.0, |sim| {
            strike(sim);
            matches!(phase(sim), RunPhase::Spoils | RunPhase::Victory)
        }));
        sim.step();
    }

    pub fn next_day(sim: &mut Sim, reward: FactionReward) {
        let mut choice = sim.world_mut().resource_mut::<EnemyChoice>();
        if let Some(option) = choice.options.first_mut() {
            option.reward = reward;
            sim.world_mut().write_message(ChooseFaction { option: 0 });
        } else {
            sim.world_mut().write_message(LeaveSpoils);
        }
        assert!(sim.run_until(1.0, |sim| phase(sim) == RunPhase::Planning));
        sim.step();
    }
}
