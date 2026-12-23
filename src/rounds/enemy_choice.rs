use bevy::prelude::*;

use crate::board::Board;
use crate::buildings::{Building, BuildingKind, healed_castle};
use crate::cards::archetypes::owned_archetypes;
use crate::cards::decree_choice::{RareOwed, draw_decree};
use crate::cards::decrees::Decrees;
use crate::cards::effects::PlayerCards;
use crate::cards::fusions::Fusion;
use crate::cards::hand::{Hand, castle_wounded};
use crate::cards::run_rules::run_rules;
use crate::cards::seals::{Card, SealBalance, SealRoom, roll_seal};
use crate::cards::{CardId, Kingdom, Rarity, card_def, dealable_cards};
use crate::core::balance::Balance;
use crate::core::rng::GameRng;
use crate::game::GameSet;
use crate::meta::loadout::RunLoadout;
use crate::meta::omens::{Omen, OmenBalance};
use crate::rounds::calendar::{BossHistory, CalendarRound, calendar};
use crate::rounds::run_effects::RunEffects;
use crate::rounds::second_dawn::SecondDawn;
use crate::rounds::traits::{
    PermanentTraits, WaveTrait, WaveTraits, draw_extra_traits, draw_traits,
};
use crate::rounds::waves::{WaveBalance, WavePlan, faction_for_round, plan_wave_for};
use crate::rounds::{
    LeaveSpoils, MorningStep, RoundBalance, RoundState, RunPhase, SpoilsStep, leave_spoils,
};
use crate::units::Faction;
use crate::units::combat::Health;

pub struct EnemyChoicePlugin;

impl Plugin for EnemyChoicePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<EnemyChoice>()
            .add_message::<ChooseFaction>()
            .add_systems(
                OnEnter(RunPhase::Spoils),
                offer_factions.in_set(SpoilsStep::Factions),
            )
            .add_systems(
                OnEnter(RunPhase::Planning),
                deliver_reward.in_set(MorningStep::Reward),
            )
            .add_systems(
                FixedUpdate,
                choose_faction
                    .in_set(GameSet::Orders)
                    .before(leave_spoils)
                    .run_if(in_state(RunPhase::Spoils)),
            );
    }
}

pub const CHOOSABLE_FACTIONS: [Faction; 3] = [Faction::Red, Faction::Yellow, Faction::Purple];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FactionReward {
    Gold(u32),
    RareCard,
    CastleRepair,
    FreeDecree,
    FreeExpansion,
    Nothing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RewardLimits {
    pub castle_wounded: bool,
    pub can_expand: bool,
    pub decrees_open: bool,
}

impl RewardLimits {
    pub fn substitute(&self, reward: FactionReward) -> FactionReward {
        match reward {
            FactionReward::FreeDecree | FactionReward::FreeExpansion if self.decrees_open => reward,
            FactionReward::FreeDecree | FactionReward::FreeExpansion if self.can_expand => {
                FactionReward::FreeExpansion
            }
            FactionReward::FreeDecree | FactionReward::FreeExpansion => FactionReward::RareCard,
            _ => reward,
        }
    }

    pub fn allows(&self, reward: FactionReward) -> bool {
        match reward {
            FactionReward::CastleRepair => self.castle_wounded,
            FactionReward::FreeExpansion => self.can_expand,
            FactionReward::FreeDecree => self.decrees_open,
            _ => true,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct War {
    pub extra_traits: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FactionOption {
    pub calendar: CalendarRound,
    pub faction: Faction,
    pub reward: FactionReward,
    pub seed: u64,
    pub traits: WaveTraits,
    pub war: Option<War>,
}

impl FactionOption {
    pub fn plan(&self, balance: &WaveBalance) -> WavePlan {
        plan_wave_for(
            self.calendar,
            self.faction,
            balance,
            &mut GameRng::seeded(self.seed),
        )
        .with_traits(self.traits)
    }
}

#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct EnemyChoice {
    pub options: Vec<FactionOption>,
    pub chosen: Option<FactionOption>,
    pub spare_gold: u32,
}

impl EnemyChoice {
    pub fn awaiting(&self) -> bool {
        !self.options.is_empty()
    }

    pub fn chosen_for(&self, round: u32) -> Option<FactionOption> {
        self.chosen.filter(|option| option.calendar.round == round)
    }

    pub fn gold_reward_for(&self, round: u32, times: u32) -> u32 {
        match self.chosen_for(round).map(|option| option.reward) {
            Some(FactionReward::Gold(amount)) => amount.saturating_mul(times),
            Some(_) => self.spare_gold,
            None => 0,
        }
    }

    pub fn choose(&mut self, index: usize) -> Option<FactionOption> {
        let option = *self.options.get(index)?;
        self.chosen = Some(option);
        self.spare_gold = 0;
        self.options.clear();
        Some(option)
    }
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChooseFaction {
    pub option: usize,
}

pub fn small_reward_gold(round: u32, balance: &RoundBalance) -> u32 {
    balance.small_reward_gold + balance.reward_gold_per_round * round
}

pub fn large_reward_gold(round: u32, balance: &RoundBalance) -> u32 {
    balance.large_reward_gold + balance.reward_gold_per_round * round
}

pub fn option_trait_counts(round: u32, balance: &RoundBalance) -> [usize; 3] {
    if round < balance.first_trait_round {
        [0, 0, 0]
    } else if round < balance.two_trait_round {
        [0, 1, 1]
    } else {
        [0, 1, 2]
    }
}

pub fn rewards_for(
    traits: usize,
    round: u32,
    balance: &RoundBalance,
    limits: RewardLimits,
) -> Vec<FactionReward> {
    let rewards = match traits {
        0 => vec![FactionReward::Gold(small_reward_gold(round, balance))],
        1 => vec![
            FactionReward::Gold(large_reward_gold(round, balance)),
            FactionReward::RareCard,
            FactionReward::CastleRepair,
        ],
        _ => vec![FactionReward::FreeDecree, FactionReward::FreeExpansion],
    };
    rewards
        .into_iter()
        .map(|reward| limits.substitute(reward))
        .filter(|reward| limits.allows(*reward))
        .collect()
}

pub fn draw_reward(
    traits: usize,
    round: u32,
    balance: &RoundBalance,
    limits: RewardLimits,
    rng: &mut GameRng,
) -> FactionReward {
    let rewards = rewards_for(traits, round, balance, limits);
    rewards[rng.below(rewards.len())]
}

pub fn reward_at_delivery(
    reward: FactionReward,
    round: u32,
    balance: &RoundBalance,
    limits: RewardLimits,
) -> FactionReward {
    let reward = limits.substitute(reward);
    if limits.allows(reward) {
        reward
    } else {
        FactionReward::Gold(large_reward_gold(round, balance))
    }
}

fn shuffled<const N: usize>(mut items: [usize; N], rng: &mut GameRng) -> [usize; N] {
    for last in (1..N).rev() {
        items.swap(last, rng.below(last + 1));
    }
    items
}

fn extreme_counts(counts: &[usize], wanted: usize) -> Vec<usize> {
    if wanted >= counts.len() {
        return counts.to_vec();
    }
    let most = counts.iter().copied().max().unwrap_or(0);
    let mut kept: Vec<usize> = Vec::new();
    for count in counts.iter().copied() {
        if (count == 0 || count == most) && !kept.contains(&count) {
            kept.push(count);
        }
    }
    kept.resize(wanted, 0);
    kept
}

pub fn faction_options(
    calendar: CalendarRound,
    rounds: &RoundBalance,
    limits: RewardLimits,
    permanent: PermanentTraits,
    effects: &RunEffects,
    rng: &mut GameRng,
) -> Vec<FactionOption> {
    if calendar.kind.has_fixed_faction() {
        return Vec::new();
    }
    let round = calendar.round;
    let counts = shuffled(option_trait_counts(calendar.position, rounds), rng);
    let factions: Vec<Faction> = CHOOSABLE_FACTIONS
        .into_iter()
        .filter(|faction| effects.at_peace().all(|friend| friend != *faction))
        .collect();
    let counts = extreme_counts(&counts, factions.len());
    let mut taken = WaveTraits::NONE.with_permanent(permanent);
    let mut options: Vec<FactionOption> = factions
        .into_iter()
        .zip(counts)
        .map(|(faction, count)| {
            let traits = draw_traits(count, taken, rng);
            taken = traits.iter().fold(taken, WaveTraits::with);
            FactionOption {
                calendar,
                faction,
                reward: draw_reward(traits.len(), round, rounds, limits, rng),
                seed: rng.next_u64(),
                traits,
                war: None,
            }
        })
        .collect();
    let mut drawn: Vec<WaveTrait> = options.iter().flat_map(|o| o.traits.drawn()).collect();
    for option in &mut options {
        if effects.at_war().all(|enemy| enemy != option.faction) {
            continue;
        }
        let mut free = option.traits.with_permanent(permanent).free_traits();
        free.retain(|wave_trait| !drawn.contains(wave_trait));
        let extra = draw_extra_traits(rounds.war_traits, free, rng).unwrap_or_default();
        option.traits = extra.iter().copied().fold(option.traits, WaveTraits::with);
        option.war = Some(War {
            extra_traits: extra.len(),
        });
        if !extra.is_empty() {
            option.reward = draw_reward(option.traits.len(), round, rounds, limits, rng);
        }
        drawn.extend(extra);
    }
    options
}

pub fn fixed_option(
    calendar: CalendarRound,
    waves: &WaveBalance,
    rng: &mut GameRng,
) -> FactionOption {
    FactionOption {
        calendar,
        faction: faction_for_round(calendar, waves),
        reward: FactionReward::Nothing,
        seed: rng.next_u64(),
        traits: WaveTraits::NONE,
        war: None,
    }
}

fn is_rare(card: CardId) -> bool {
    card_def(card).rarity == Rarity::Rare
}

pub fn with_rares(
    hand: &[Card],
    pool: &[CardId],
    wanted: usize,
    seal: impl Fn(CardId, &mut GameRng) -> Card,
    rng: &mut GameRng,
) -> Vec<Card> {
    let mut dealt = hand.to_vec();
    let mut rares: Vec<CardId> = pool
        .iter()
        .copied()
        .filter(|card| is_rare(*card) && hand.iter().all(|held| held.id != *card))
        .collect();
    let missing = wanted.saturating_sub(hand.iter().filter(|card| is_rare(card.id)).count());
    for _ in 0..missing.min(rares.len()) {
        let rare = rares.remove(rng.below(rares.len()));
        let rare = seal(rare, rng);
        match dealt.iter_mut().rfind(|card| {
            let def = card.id.def();
            Fusion::of_card(card.id).is_none() && def.faction.is_none() && !is_rare(card.id)
        }) {
            Some(last) => *last = rare,
            None => dealt.insert(0, rare),
        }
    }
    dealt
}

pub fn reward_times(loadout: &RunLoadout, balance: &OmenBalance) -> u32 {
    match loadout.has_omen(Omen::Blindfold) {
        true => balance.blindfold_reward,
        false => 1,
    }
}

#[allow(clippy::too_many_arguments)]
pub fn offer_factions(
    balance: Res<Balance>,
    loadout: Res<RunLoadout>,
    round: Res<RoundState>,
    mut bosses: ResMut<BossHistory>,
    permanent: Res<PermanentTraits>,
    effects: Res<RunEffects>,
    board: Res<Board>,
    buildings: Query<(&Building, &Health)>,
    mut rng: ResMut<GameRng>,
    mut choice: ResMut<EnemyChoice>,
) {
    let tomorrow = round.tomorrow();
    bosses.announce(tomorrow, &balance.waves, &mut rng);
    let next = calendar(tomorrow, &bosses, &balance.waves);
    let rules = run_rules(&loadout, &balance);
    let limits = RewardLimits {
        castle_wounded: rules.castle_heals && castle_wounded(buildings.iter()),
        can_expand: board.can_expand(),
        decrees_open: rules.decrees_open,
    };
    choice.spare_gold = 0;
    choice.options = faction_options(
        next,
        &balance.rounds,
        limits,
        *permanent,
        &effects,
        &mut rng,
    );
    if !choice.awaiting() {
        choice.chosen = Some(fixed_option(next, &balance.waves, &mut rng));
    }
}

fn choose_faction(
    mut requests: MessageReader<ChooseFaction>,
    mut choice: ResMut<EnemyChoice>,
    mut leave: MessageWriter<LeaveSpoils>,
) {
    for request in requests.read() {
        if choice.choose(request.option).is_some() {
            leave.write(LeaveSpoils);
        }
    }
}

pub fn guarantee_rares(
    hand: &mut Hand,
    kingdom: &Kingdom,
    wanted: usize,
    balance: &SealBalance,
    rng: &mut GameRng,
) {
    let room = SealRoom::of(kingdom.board);
    let seal = |card, rng: &mut GameRng| roll_seal(card, room, balance, rng);
    let dealt: Vec<Card> = hand.cards().collect();
    hand.slots = with_rares(&dealt, &dealable_cards(kingdom), wanted, seal, rng)
        .into_iter()
        .map(Some)
        .collect();
}

pub fn deliver_reward(
    balance: Res<Balance>,
    loadout: Res<RunLoadout>,
    round: Res<RoundState>,
    cards: Res<PlayerCards>,
    dawn: Res<SecondDawn>,
    mut choice: ResMut<EnemyChoice>,
    mut owed: ResMut<RareOwed>,
    mut board: ResMut<Board>,
    mut decrees: ResMut<Decrees>,
    mut buildings: Query<(&Building, &mut Health)>,
    mut rng: ResMut<GameRng>,
    mut hand: ResMut<Hand>,
) {
    let rules = run_rules(&loadout, &balance);
    let limits = RewardLimits {
        castle_wounded: rules.castle_heals && castle_wounded(buildings.iter()),
        can_expand: board.can_expand(),
        decrees_open: rules.decrees_open,
    };
    let mut reward = FactionReward::Nothing;
    if let Some(option) = choice.chosen_for(round.round) {
        let promised = option.calendar.round;
        reward = reward_at_delivery(option.reward, promised, &balance.rounds, limits);
        if reward != option.reward {
            choice.chosen = Some(FactionOption { reward, ..option });
        }
    }
    let times = reward_times(&loadout, &balance.omens);
    let promised_rares = match reward {
        FactionReward::RareCard => times as usize,
        _ => 0,
    };
    let rares = owed.settle() + promised_rares;
    if rares > 0 {
        let kingdom = Kingdom {
            board: &board,
            collection: &cards.collection,
            decrees: &decrees,
            castle_wounded: limits.castle_wounded,
            rules,
            dawn: *dawn,
        };
        guarantee_rares(&mut hand, &kingdom, rares, &balance.cards.seals, &mut rng);
    }
    match reward {
        FactionReward::CastleRepair => {
            for (building, mut health) in &mut buildings {
                if building.kind == BuildingKind::Castle {
                    let repaired =
                        health.max * balance.rounds.reward_repair_fraction * times as f32;
                    *health = healed_castle(*health, repaired, &loadout);
                }
            }
        }
        FactionReward::FreeDecree => {
            for _ in 0..times {
                let owned = owned_archetypes(&board, &decrees, &cards.collection);
                let pool = rules.decrees();
                if let Some(decree) = draw_decree(&pool, owned, &balance.cards, &mut rng) {
                    decrees.enact(decree);
                }
            }
        }
        FactionReward::FreeExpansion => {
            let refused = (0..times).filter(|_| !board.expand()).count() as u32;
            choice.spare_gold = refused * large_reward_gold(round.round, &balance.rounds);
        }
        FactionReward::RareCard | FactionReward::Gold(_) | FactionReward::Nothing => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unsealed(card: CardId, _: &mut GameRng) -> Card {
        card.into()
    }
    use crate::board::{Construction, ConstructionKind, Lot};
    use crate::cards::CardType;
    use crate::cards::archetypes::{Archetype, Archetypes, card_archetype};
    use crate::cards::decree_choice::DecreeChoice;
    use crate::cards::decrees::Decree;
    use crate::core::balance::CardBalance;
    use crate::core::sim::Sim;
    use crate::economy::Treasury;
    use crate::economy::bounty::RoundGold;
    use crate::game::Scenario;
    use crate::meta::relics::RelicId;
    use crate::meta::trials::Trial;
    use crate::rounds::run_effects::{RunEffect, Term};
    use crate::rounds::waves::WaveKind;
    use crate::rounds::{StartBattle, WaveEnemy, WaveSchedule};

    fn rounds() -> RoundBalance {
        RoundBalance::default()
    }

    fn waves() -> WaveBalance {
        WaveBalance::default()
    }

    fn first_act(round: u32) -> CalendarRound {
        calendar(round, &BossHistory::default(), &waves())
    }

    fn options(round: u32, seed: u64) -> Vec<FactionOption> {
        faction_options(
            first_act(round),
            &rounds(),
            open(),
            PermanentTraits::NONE,
            &RunEffects::default(),
            &mut GameRng::seeded(seed),
        )
    }

    #[test]
    fn elite_and_boss_rounds_have_no_choice() {
        for round in [5, 10, 15] {
            assert!(options(round, 1).is_empty(), "round {round}");
        }
        assert_eq!(options(2, 1).len(), 3);
        assert_eq!(options(14, 1).len(), 3);
    }

    fn trait_counts_of(offered: &[FactionOption]) -> Vec<usize> {
        offered.iter().map(|option| option.traits.len()).collect()
    }

    fn sorted(mut counts: Vec<usize>) -> Vec<usize> {
        counts.sort();
        counts
    }

    #[test]
    fn options_are_always_red_yellow_and_purple_in_that_order() {
        for seed in 0..50 {
            for round in [2, 3, 9, 14] {
                let offered = options(round, seed);
                let factions: Vec<Faction> = offered.iter().map(|option| option.faction).collect();
                assert_eq!(
                    factions,
                    vec![Faction::Red, Faction::Yellow, Faction::Purple]
                );
                assert!(offered.iter().all(|option| option.calendar.round == round));
            }
        }
    }

    #[test]
    fn trait_counts_grow_with_the_round() {
        for seed in 0..50 {
            assert_eq!(trait_counts_of(&options(2, seed)), vec![0, 0, 0]);
            for round in [3, 4, 6, 7, 8] {
                assert_eq!(
                    sorted(trait_counts_of(&options(round, seed))),
                    vec![0, 1, 1],
                    "rodada {round}"
                );
            }
            for round in [9, 11, 12, 13, 14] {
                assert_eq!(
                    sorted(trait_counts_of(&options(round, seed))),
                    vec![0, 1, 2],
                    "rodada {round}"
                );
            }
        }
    }

    #[test]
    fn traits_of_different_options_are_different() {
        for seed in 0..200 {
            for round in [3, 9] {
                let all: Vec<WaveTrait> = options(round, seed)
                    .iter()
                    .flat_map(|option| option.traits.iter().collect::<Vec<_>>())
                    .collect();
                let mut unique = all.clone();
                unique.sort_by_key(|wave_trait| *wave_trait as u8);
                unique.dedup();
                assert_eq!(unique.len(), all.len(), "seed {seed} rodada {round}");
            }
        }
    }

    #[test]
    fn the_spoils_never_offer_a_permanent_trait() {
        let mut permanent = PermanentTraits::NONE;
        for wave_trait in [WaveTrait::Swift, WaveTrait::Profane, WaveTrait::Miserly] {
            permanent.add(wave_trait);
        }
        for seed in 0..200 {
            let rng = &mut GameRng::seeded(seed);
            let offered = faction_options(
                first_act(9),
                &rounds(),
                open(),
                permanent,
                &RunEffects::default(),
                rng,
            );
            assert_eq!(sorted(trait_counts_of(&offered)), [0, 1, 2]);
            for option in offered {
                assert!(option.traits.iter().all(|own| !permanent.has(own)));
            }
        }
    }

    #[test]
    fn same_seed_gives_the_same_options_and_every_faction_gets_every_trait_count() {
        assert_eq!(options(9, 9), options(9, 9));
        let mut seen: Vec<(Faction, usize)> = (0..200)
            .flat_map(|seed| options(9, seed))
            .map(|option| (option.faction, option.traits.len()))
            .collect();
        seen.sort_by_key(|(faction, count)| (*faction as u8, *count));
        seen.dedup();
        assert_eq!(seen.len(), 9);
    }

    fn open() -> RewardLimits {
        RewardLimits {
            castle_wounded: true,
            can_expand: true,
            decrees_open: true,
        }
    }

    fn rewards_drawn(traits: usize, limits: RewardLimits) -> Vec<FactionReward> {
        let mut drawn: Vec<FactionReward> = Vec::new();
        for seed in 0..200 {
            let reward = draw_reward(traits, 4, &rounds(), limits, &mut GameRng::seeded(seed));
            if !drawn.contains(&reward) {
                drawn.push(reward);
            }
        }
        drawn
    }

    fn same_rewards(drawn: Vec<FactionReward>, expected: &[FactionReward]) -> bool {
        drawn.len() == expected.len() && expected.iter().all(|reward| drawn.contains(reward))
    }

    #[test]
    fn the_reward_follows_the_number_of_traits() {
        let b = rounds();
        let small = FactionReward::Gold(small_reward_gold(4, &b));
        let large = FactionReward::Gold(large_reward_gold(4, &b));
        assert_eq!(small, FactionReward::Gold(18));
        assert_eq!(large, FactionReward::Gold(28));
        assert!(small_reward_gold(9, &b) > small_reward_gold(4, &b));
        assert!(same_rewards(rewards_drawn(0, open()), &[small]));
        assert!(same_rewards(
            rewards_drawn(1, open()),
            &[large, FactionReward::RareCard, FactionReward::CastleRepair]
        ));
        assert!(same_rewards(
            rewards_drawn(2, open()),
            &[FactionReward::FreeDecree, FactionReward::FreeExpansion]
        ));
    }

    #[test]
    fn rewards_that_cannot_be_delivered_stay_out_of_the_draw() {
        let b = rounds();
        let large = FactionReward::Gold(large_reward_gold(4, &b));
        let whole_castle = RewardLimits {
            castle_wounded: false,
            ..open()
        };
        assert!(same_rewards(
            rewards_drawn(1, whole_castle),
            &[large, FactionReward::RareCard]
        ));
        let full_board = RewardLimits {
            can_expand: false,
            ..open()
        };
        assert!(same_rewards(
            rewards_drawn(2, full_board),
            &[FactionReward::FreeDecree]
        ));
        for seed in 0..50 {
            let offered = faction_options(
                first_act(9),
                &b,
                full_board,
                PermanentTraits::NONE,
                &RunEffects::default(),
                &mut GameRng::seeded(seed),
            );
            assert!(
                offered
                    .iter()
                    .all(|option| option.reward != FactionReward::FreeExpansion)
            );
        }
    }

    #[test]
    fn the_faction_at_war_has_one_more_trait_and_the_prize_of_its_count() {
        let b = rounds();
        let mut war = RunEffects::default();
        war.grant(RunEffect::War(Faction::Yellow), Term::Forever);
        let mut counts = Vec::new();
        for seed in 0..60 {
            let offered = |effects: &RunEffects| {
                let rng = &mut GameRng::seeded(seed);
                faction_options(
                    first_act(9),
                    &b,
                    open(),
                    PermanentTraits::NONE,
                    effects,
                    rng,
                )
            };
            let plain = offered(&RunEffects::default());
            for (option, before) in offered(&war).iter().zip(&plain) {
                let extra = usize::from(option.faction == Faction::Yellow);
                assert_eq!(option.traits.len(), before.traits.len() + extra);
                assert_eq!(option.war.map_or(0, |war| war.extra_traits), extra);
                let possible = rewards_for(option.traits.len(), 9, &b, open());
                assert!(possible.contains(&option.reward));
                if extra == 1 {
                    counts.push(option.traits.len());
                }
            }
        }
        assert!([1, 2, 3].iter().all(|count| counts.contains(count)));
    }

    #[test]
    fn without_a_free_trait_the_war_stays_declared_and_adds_nothing() {
        let mut permanent = PermanentTraits::NONE;
        for wave_trait in [WaveTrait::Swift, WaveTrait::Profane, WaveTrait::Armored] {
            permanent.add(wave_trait);
        }
        let mut war = RunEffects::default();
        war.grant(RunEffect::War(Faction::Purple), Term::Forever);
        for seed in 0..40 {
            let rng = &mut GameRng::seeded(seed);
            let options = faction_options(first_act(9), &rounds(), open(), permanent, &war, rng);
            let enemy = options.iter().find(|option| option.war.is_some());
            assert_eq!(
                enemy.and_then(|enemy| enemy.war),
                Some(War { extra_traits: 0 })
            );
            let mut counts: Vec<usize> = options.iter().map(|o| o.traits.len()).collect();
            counts.sort_unstable();
            assert_eq!(counts, [0, 1, 2]);
        }
    }

    #[test]
    fn a_reward_that_became_impossible_turns_into_the_larger_gold() {
        let b = rounds();
        let large = FactionReward::Gold(large_reward_gold(6, &b));
        let closed = RewardLimits {
            castle_wounded: false,
            can_expand: false,
            decrees_open: true,
        };
        assert_eq!(
            reward_at_delivery(FactionReward::CastleRepair, 6, &b, closed),
            large
        );
        assert_eq!(
            reward_at_delivery(FactionReward::FreeExpansion, 6, &b, closed),
            large
        );
        for reward in [
            FactionReward::CastleRepair,
            FactionReward::FreeExpansion,
            FactionReward::FreeDecree,
            FactionReward::RareCard,
            FactionReward::Gold(7),
        ] {
            assert_eq!(reward_at_delivery(reward, 6, &b, open()), reward);
        }
        assert_eq!(
            reward_at_delivery(FactionReward::FreeDecree, 6, &b, closed),
            FactionReward::FreeDecree
        );
    }

    fn draw_reward_decree(owned: Archetypes, balance: &CardBalance, rng: &mut GameRng) -> Decree {
        draw_decree(&Decree::drawable(), owned, balance, rng).unwrap()
    }

    #[test]
    fn the_reward_decree_of_an_owned_archetype_comes_more_often() {
        let cards = CardBalance::default();
        let death_share = |owned: Archetypes| {
            let mut rng = GameRng::seeded(42);
            let deadly = (0..20_000)
                .map(|_| draw_reward_decree(owned, &cards, &mut rng))
                .filter(|decree| card_archetype(decree.card()) == Some(Archetype::Death))
                .count();
            deadly as f32 / 20_000.0
        };
        let decrees = Decree::drawable().len() as f32;
        assert!((death_share(Archetypes::default()) - 5.0 / decrees).abs() < 0.015);
        let owning = death_share(Archetypes::with(&[Archetype::Death]));
        assert!((owning - 10.0 / (decrees + 5.0)).abs() < 0.015, "{owning}");
    }

    #[test]
    fn the_reward_decree_is_any_decree_and_the_same_for_the_same_seed() {
        let cards = CardBalance::default();
        let draw =
            |seed| draw_reward_decree(Archetypes::default(), &cards, &mut GameRng::seeded(seed));
        assert_eq!(draw(3), draw(3));
        let mut drawn: Vec<Decree> = (0..400).map(draw).collect();
        drawn.sort_by_key(|decree| *decree as u8);
        drawn.dedup();
        assert_eq!(drawn.len(), Decree::drawable().len());
    }

    #[test]
    fn an_option_always_plans_the_same_wave_of_its_faction() {
        let option = options(3, 7)[0];
        let plan = option.plan(&waves());
        assert_eq!(plan, option.plan(&waves()));
        assert_eq!(plan.faction, option.faction);
        assert_eq!(plan.calendar.round, 3);
    }

    #[test]
    fn choosing_keeps_the_option_and_closes_the_offer() {
        let mut choice = EnemyChoice {
            options: options(3, 2),
            chosen: None,
            ..EnemyChoice::default()
        };
        assert!(choice.awaiting());
        assert_eq!(choice.choose(5), None);
        let picked = choice.choose(1).unwrap();
        assert!(!choice.awaiting());
        assert_eq!(choice.chosen_for(3), Some(picked));
        assert_eq!(choice.chosen_for(4), None);
    }

    #[test]
    fn a_hand_without_a_rare_gets_one_in_the_last_slot() {
        let pool = [CardId::Barracks, CardId::Tower, CardId::Market];
        let mut rng = GameRng::seeded(1);
        let hand = [CardId::Barracks, CardId::Tower, CardId::House].map(Card::from);
        assert_eq!(
            with_rares(&hand, &pool, 1, unsealed, &mut rng),
            [CardId::Barracks, CardId::Tower, CardId::Market].map(Card::from)
        );
        let rare_already = [CardId::Market, CardId::Tower, CardId::House].map(Card::from);
        assert_eq!(
            with_rares(&rare_already, &pool, 1, unsealed, &mut rng),
            rare_already
        );
        let no_rares = [CardId::Barracks];
        assert_eq!(with_rares(&hand, &no_rares, 1, unsealed, &mut rng), hand);
    }

    #[test]
    fn the_rare_card_never_takes_the_place_of_a_legendary() {
        let pool = [CardId::Barracks, CardId::Market];
        let hand = [
            CardId::Barracks,
            CardId::Tower,
            CardId::House,
            CardId::MartyrLegion,
        ]
        .map(Card::from);
        assert_eq!(
            with_rares(&hand, &pool, 1, unsealed, &mut GameRng::seeded(1)),
            [
                CardId::Barracks,
                CardId::Tower,
                CardId::Market,
                CardId::MartyrLegion
            ]
            .map(Card::from)
        );
    }

    #[test]
    fn two_rares_fill_the_hand_without_taking_the_legendary_or_a_rare() {
        let pool = [
            CardId::Barracks,
            CardId::Market,
            CardId::RoyalCopy,
            CardId::Tower,
        ];
        let rares = pool.into_iter().filter(|card| is_rare(*card)).count();
        assert!(rares >= 2);
        let hand = [
            CardId::Barracks,
            CardId::House,
            CardId::Market,
            CardId::MartyrLegion,
        ]
        .map(Card::from);
        let dealt = with_rares(&hand, &pool, 2, unsealed, &mut GameRng::seeded(1));
        assert_eq!(dealt.len(), hand.len());
        assert_eq!(dealt.iter().filter(|card| is_rare(card.id)).count(), 2);
        assert_eq!(
            (dealt[0].id, dealt[2].id),
            (CardId::Barracks, CardId::Market)
        );
        assert_eq!(dealt[3].id, CardId::MartyrLegion);
    }

    fn blindfolded(round_won: u32) -> Sim {
        let mut sim = Sim::new_run_with(Omen::Blindfold);
        sim.step();
        reach_spoils(&mut sim, round_won);
        sim
    }

    #[test]
    fn blindfolded_the_gold_reward_pays_double_in_the_spoils() {
        let mut sim = blindfolded(1);
        choose_with_reward(&mut sim, FactionReward::Gold(37));
        win_round(&mut sim);
        assert_eq!(sim.resource::<RoundGold>().reward, 74);
    }

    #[test]
    fn blindfolded_the_rare_reward_brings_two_different_rares() {
        let mut sim = blindfolded(1);
        choose_with_reward(&mut sim, FactionReward::RareCard);
        let rares: Vec<CardId> = sim
            .resource::<Hand>()
            .cards()
            .map(|card| card.id)
            .filter(|card| is_rare(*card))
            .collect();
        assert!(rares.len() >= 2, "{rares:?}");
        assert_ne!(rares[0], rares[1]);
    }

    #[test]
    fn blindfolded_the_repair_doubles_up_to_the_whole_castle() {
        let fraction = RoundBalance::default().reward_repair_fraction;
        for (left, expected) in [(0.1, 0.1 + 2.0 * fraction), (0.9, 1.0)] {
            let mut sim = blindfolded(1);
            wound_castle(&mut sim, left);
            choose_with_reward(&mut sim, FactionReward::CastleRepair);
            let found = castle_health(&mut sim).fraction();
            assert!((found - expected).abs() < 1e-3, "{found} != {expected}");
        }
    }

    #[test]
    fn blindfolded_the_free_decree_comes_twice() {
        let mut sim = blindfolded(1);
        let before = decree_count(&sim);
        choose_with_reward(&mut sim, FactionReward::FreeDecree);
        assert_eq!(decree_count(&sim), before + 2);
    }

    fn decree_count(sim: &Sim) -> u32 {
        let decrees = sim.resource::<Decrees>();
        Decree::ALL
            .iter()
            .map(|decree| decrees.count(*decree))
            .sum()
    }

    #[test]
    fn blindfolded_the_board_grows_twice_and_what_does_not_fit_becomes_gold() {
        let mut sim = blindfolded(1);
        let lots = sim.resource::<Board>().lots().count();
        choose_with_reward(&mut sim, FactionReward::FreeExpansion);
        let mut twice = Board::default();
        assert_eq!(twice.lots().count(), lots);
        assert!(twice.expand() && twice.expand());
        assert_eq!(sim.resource::<Board>().size(), twice.size());

        let mut sim = blindfolded(1);
        let mut board = Board::default();
        let mut steps = 0;
        while board.expand() {
            steps += 1;
        }
        for _ in 1..steps {
            sim.world_mut().resource_mut::<Board>().expand();
        }
        choose_with_reward(&mut sim, FactionReward::FreeExpansion);
        assert_eq!(sim.resource::<Board>().size(), board.size());
        win_round(&mut sim);
        let large = large_reward_gold(2, &sim.resource::<Balance>().rounds);
        assert_eq!(sim.resource::<RoundGold>().reward, large);
        assert_eq!(sim.resource::<EnemyChoice>().spare_gold, 0);
    }

    #[test]
    fn blindfolded_the_wave_that_comes_is_the_planned_one() {
        let mut sim = blindfolded(1);
        let option = choose_with_reward(&mut sim, FactionReward::Gold(10));
        let planned = sim.resource::<WaveSchedule>().plan.expect("plano");
        assert_eq!(planned.faction, option.faction);
        assert_eq!(planned.enemies, option.plan(&waves()).enemies);
    }

    fn phase(sim: &Sim) -> RunPhase {
        *sim.world().resource::<State<RunPhase>>().get()
    }

    fn win_round(sim: &mut Sim) {
        sim.world_mut().write_message(StartBattle);
        let done = sim.run_until(60.0, |sim| {
            let enemies: Vec<Entity> = sim
                .world_mut()
                .query_filtered::<Entity, With<WaveEnemy>>()
                .iter(sim.world())
                .collect();
            for enemy in enemies {
                sim.edit::<Health>(enemy, |h| h.current = 0.0);
            }
            phase(sim) == RunPhase::Spoils
        });
        assert!(done);
    }

    fn reach_spoils(sim: &mut Sim, round_won: u32) {
        sim.world_mut().resource_mut::<RoundState>().round = round_won;
        win_round(sim);
        sim.step();
    }

    fn offered(sim: &Sim) -> Vec<FactionOption> {
        sim.resource::<EnemyChoice>().options.clone()
    }

    fn choose(sim: &mut Sim, option: usize) {
        sim.world_mut().write_message(ChooseFaction { option });
        let planning = sim.run_until(1.0, |sim| phase(sim) == RunPhase::Planning);
        assert!(planning);
    }

    fn choose_with_reward(sim: &mut Sim, reward: FactionReward) -> FactionOption {
        let mut choice = sim.world_mut().resource_mut::<EnemyChoice>();
        choice.options[1].reward = reward;
        let option = choice.options[1];
        choose(sim, 1);
        option
    }

    fn castle_health(sim: &mut Sim) -> Health {
        sim.world_mut()
            .query::<(&Building, &Health)>()
            .iter(sim.world())
            .find(|(building, _)| building.kind == BuildingKind::Castle)
            .map(|(_, health)| *health)
            .unwrap()
    }

    fn wound_castle(sim: &mut Sim, fraction_left: f32) {
        let mut castles = sim.world_mut().query::<(&Building, &mut Health)>();
        for (building, mut health) in castles.iter_mut(sim.world_mut()) {
            if building.kind == BuildingKind::Castle {
                health.current = health.max * fraction_left;
            }
        }
    }

    #[test]
    fn a_fixed_round_plans_the_wave_shown_in_the_spoils() {
        let mut sim = Sim::new_run();
        sim.step();
        sim.world_mut().resource_mut::<RoundState>().round = 4;
        win_round(&mut sim);
        sim.step();
        let choice = sim.resource::<EnemyChoice>();
        assert!(!choice.awaiting());
        let fixed = choice.chosen_for(5).unwrap();
        assert_eq!(fixed.faction, Faction::Black);
        sim.world_mut().write_message(LeaveSpoils);
        sim.run_until(1.0, |sim| phase(sim) == RunPhase::Planning);
        let plan = sim.resource::<WaveSchedule>().plan.unwrap();
        assert_eq!(plan, fixed.plan(&sim.resource::<Balance>().waves));
    }

    fn fixed_wave_after(round_won: u32) -> (FactionOption, WavePlan, Vec<WaveTraits>) {
        let mut sim = Sim::new_run();
        sim.step();
        sim.world_mut().resource_mut::<RoundState>().round = round_won;
        win_round(&mut sim);
        sim.step();
        let fixed = sim
            .resource::<EnemyChoice>()
            .chosen_for(round_won + 1)
            .unwrap();
        sim.world_mut().write_message(LeaveSpoils);
        sim.run_until(1.0, |sim| phase(sim) == RunPhase::Planning);
        let plan = sim.resource::<WaveSchedule>().plan.unwrap();
        sim.world_mut().write_message(StartBattle);
        sim.run_until(5.0, |sim| sim.count::<WaveEnemy>() > 0);
        let carried = sim
            .world_mut()
            .query_filtered::<&WaveTraits, With<WaveEnemy>>()
            .iter(sim.world())
            .copied()
            .collect();
        (fixed, plan, carried)
    }

    #[test]
    fn elite_waves_have_no_trait() {
        for elite_round in waves().elite_rounds {
            let (fixed, plan, carried) = fixed_wave_after(elite_round - 1);
            assert!(fixed.traits.is_empty(), "rodada {elite_round}");
            assert!(plan.traits.is_empty());
            assert_eq!(carried.len(), plan.unit_count());
            assert!(carried.iter().all(WaveTraits::is_empty));
        }
    }

    #[test]
    fn the_boss_wave_has_no_trait() {
        let boss_round = waves().boss_round;
        let (fixed, plan, carried) = fixed_wave_after(boss_round - 1);
        assert_eq!(plan.calendar.kind, WaveKind::Boss);
        assert!(fixed.traits.is_empty());
        assert!(plan.traits.is_empty());
        assert!(!carried.is_empty());
        assert!(carried.iter().all(WaveTraits::is_empty));
    }

    #[test]
    fn spoils_wait_for_the_choice() {
        let mut sim = Sim::new_run();
        sim.step();
        win_round(&mut sim);
        let spoils = sim.resource::<Balance>().rounds.spoils_secs;
        sim.world_mut().write_message(LeaveSpoils);
        sim.run_secs(spoils + 2.0);
        assert_eq!(phase(&sim), RunPhase::Spoils);
        assert!(sim.resource::<EnemyChoice>().awaiting());
        sim.world_mut().write_message(ChooseFaction { option: 0 });
        sim.run_until(1.0, |sim| phase(sim) == RunPhase::Planning);
        assert_eq!(sim.resource::<RoundState>().round, 2);
    }

    #[test]
    fn options_for_round_two_are_the_three_factions_without_traits() {
        let mut sim = Sim::new_run();
        sim.step();
        reach_spoils(&mut sim, 1);
        let options = offered(&sim);
        let factions: Vec<Faction> = options.iter().map(|option| option.faction).collect();
        assert_eq!(factions, CHOOSABLE_FACTIONS.to_vec());
        let small = FactionReward::Gold(small_reward_gold(2, &rounds()));
        for option in options {
            assert_eq!(option.calendar.round, 2);
            assert!(option.traits.is_empty());
            assert_eq!(option.reward, small);
        }
    }

    #[test]
    fn options_for_round_three_have_exactly_one_without_traits() {
        let mut sim = Sim::new_run();
        sim.step();
        reach_spoils(&mut sim, 2);
        let options = offered(&sim);
        let factions: Vec<Faction> = options.iter().map(|option| option.faction).collect();
        assert_eq!(factions, CHOOSABLE_FACTIONS.to_vec());
        assert_eq!(sorted(trait_counts_of(&options)), vec![0, 1, 1]);
    }

    #[test]
    fn choosing_an_option_plans_the_wave_with_its_faction_and_traits() {
        let mut sim = Sim::new_run();
        sim.step();
        reach_spoils(&mut sim, 11);
        let options = offered(&sim);
        let risky = options
            .iter()
            .position(|option| option.traits.len() == 2)
            .unwrap();
        let option = options[risky];
        choose(&mut sim, risky);
        let plan = sim.resource::<WaveSchedule>().plan.unwrap();
        assert_eq!(plan.calendar.round, 12);
        assert_eq!(plan.faction, option.faction);
        assert_eq!(plan.traits, option.traits);
        assert_eq!(plan, option.plan(&sim.resource::<Balance>().waves));
        sim.world_mut().write_message(StartBattle);
        sim.run_until(5.0, |sim| sim.count::<WaveEnemy>() > 0);
        let carried: Vec<WaveTraits> = sim
            .world_mut()
            .query_filtered::<&WaveTraits, With<WaveEnemy>>()
            .iter(sim.world())
            .copied()
            .collect();
        assert_eq!(carried.len(), plan.unit_count());
        assert!(carried.iter().all(|traits| *traits == option.traits));
    }

    #[test]
    fn a_gold_reward_is_paid_in_the_spoils_of_the_chosen_wave() {
        let mut sim = Sim::new_run();
        sim.step();
        reach_spoils(&mut sim, 1);
        let option = choose_with_reward(&mut sim, FactionReward::Gold(33));
        assert_eq!(option.calendar.round, 2);
        let before = sim.resource::<Treasury>().gold;
        win_round(&mut sim);
        let gold = sim.resource::<RoundGold>();
        assert_eq!(gold.reward, 33);
        assert_eq!(sim.resource::<Treasury>().gold, before + gold.total());
    }

    #[test]
    fn a_rare_card_reward_comes_in_the_next_hand_and_keeps_the_free_rerolls() {
        let mut sim = Sim::build(Scenario::NewRun, |b| {
            b.cards.offer_rarity.rare = 0.0;
            b.cards.pity_start = 0.0;
            b.cards.pity_step = 0.0;
            b.cards.pity_cap = 0.0;
        });
        sim.world_mut()
            .resource_mut::<RunLoadout>()
            .relics
            .push(RelicId::ScoutMap);
        sim.step();
        reach_spoils(&mut sim, 1);
        choose_with_reward(&mut sim, FactionReward::RareCard);
        let hand = sim.resource::<Hand>();
        assert!(
            hand.cards()
                .any(|card| card_def(card.id).rarity == Rarity::Rare),
            "{hand:?}"
        );
        assert!(hand.free_rerolls > 0);
        assert_eq!(sim.resource::<RoundGold>().reward, 0);
    }

    #[test]
    fn a_castle_repair_reward_heals_the_castle_at_the_next_planning() {
        let mut sim = Sim::new_run();
        sim.step();
        reach_spoils(&mut sim, 1);
        wound_castle(&mut sim, 0.5);
        choose_with_reward(&mut sim, FactionReward::CastleRepair);
        let health = castle_health(&mut sim);
        let fraction = sim.resource::<Balance>().rounds.reward_repair_fraction;
        assert!(fraction > 0.0);
        assert!((health.current - health.max * (0.5 + fraction)).abs() < 0.01);
    }

    #[test]
    fn a_free_decree_reward_enacts_one_decree_at_the_next_planning() {
        let mut sim = Sim::new_run();
        sim.step();
        reach_spoils(&mut sim, 1);
        let before: u32 = sim.resource::<Decrees>().active().map(|(_, n)| n).sum();
        let gold = sim.resource::<Treasury>().gold;
        choose_with_reward(&mut sim, FactionReward::FreeDecree);
        let after: u32 = sim.resource::<Decrees>().active().map(|(_, n)| n).sum();
        assert_eq!(after, before + 1);
        assert_eq!(sim.resource::<Treasury>().gold, gold);
    }

    #[test]
    fn the_free_decree_reward_follows_the_archetypes_of_the_kingdom() {
        let mut sim = Sim::new_run();
        sim.step();
        sim.world_mut()
            .resource_mut::<Balance>()
            .cards
            .archetype_weight = 1e9;
        sim.world_mut()
            .resource_mut::<Board>()
            .place(Lot::new(0, 0), Construction::new(ConstructionKind::Market));
        reach_spoils(&mut sim, 1);
        choose_with_reward(&mut sim, FactionReward::FreeDecree);
        let decrees = sim.resource::<Decrees>();
        let rewarded: Vec<Option<Archetype>> = decrees
            .active()
            .map(|(decree, _)| card_archetype(decree.card()))
            .collect();
        assert_eq!(rewarded, [Some(Archetype::Gold)]);
    }

    #[test]
    fn a_free_expansion_reward_grows_the_board_at_the_next_planning() {
        let mut sim = Sim::new_run();
        sim.step();
        reach_spoils(&mut sim, 1);
        let before = sim.resource::<Board>().size();
        let gold = sim.resource::<Treasury>().gold;
        choose_with_reward(&mut sim, FactionReward::FreeExpansion);
        assert_eq!(
            Some(sim.resource::<Board>().size()),
            crate::board::expanded_size(before)
        );
        assert_eq!(sim.resource::<Treasury>().gold, gold);
    }

    #[test]
    fn a_reward_that_became_impossible_pays_the_larger_gold_instead() {
        let mut sim = Sim::new_run();
        sim.step();
        reach_spoils(&mut sim, 1);
        wound_castle(&mut sim, 0.5);
        sim.world_mut().resource_mut::<EnemyChoice>().options[1].reward =
            FactionReward::CastleRepair;
        wound_castle(&mut sim, 1.0);
        choose(&mut sim, 1);
        let large = large_reward_gold(2, &sim.resource::<Balance>().rounds);
        assert_eq!(
            sim.resource::<EnemyChoice>().chosen_for(2).unwrap().reward,
            FactionReward::Gold(large)
        );
        let before = sim.resource::<Treasury>().gold;
        win_round(&mut sim);
        let gold = sim.resource::<RoundGold>();
        assert_eq!(gold.reward, large);
        assert_eq!(sim.resource::<Treasury>().gold, before + gold.total());
    }

    #[test]
    fn a_full_board_turns_a_drawn_expansion_into_the_larger_gold() {
        let mut sim = Sim::new_run();
        sim.step();
        reach_spoils(&mut sim, 1);
        while sim.world_mut().resource_mut::<Board>().expand() {}
        let size = sim.resource::<Board>().size();
        choose_with_reward(&mut sim, FactionReward::FreeExpansion);
        assert_eq!(sim.resource::<Board>().size(), size);
        let large = large_reward_gold(2, &sim.resource::<Balance>().rounds);
        assert_eq!(
            sim.resource::<EnemyChoice>().chosen_for(2).unwrap().reward,
            FactionReward::Gold(large)
        );
    }

    #[test]
    fn with_a_full_board_no_option_offers_an_expansion() {
        for seed in 0..12 {
            let mut sim = Sim::new_run();
            sim.step();
            *sim.world_mut().resource_mut::<GameRng>() = GameRng::seeded(seed);
            while sim.world_mut().resource_mut::<Board>().expand() {}
            reach_spoils(&mut sim, 11);
            let options = offered(&sim);
            let risky = options
                .iter()
                .find(|option| option.traits.len() == 2)
                .unwrap();
            assert_eq!(risky.reward, FactionReward::FreeDecree, "seed {seed}");
        }
    }

    #[test]
    fn in_a_small_realm_no_option_offers_an_expansion() {
        for seed in 0..12 {
            let mut sim = Sim::new_run_with(Omen::SmallRealm);
            sim.step();
            *sim.world_mut().resource_mut::<GameRng>() = GameRng::seeded(seed);
            reach_spoils(&mut sim, 11);
            let options = offered(&sim);
            assert!(
                options
                    .iter()
                    .all(|option| option.reward != FactionReward::FreeExpansion),
                "seed {seed}"
            );
        }
    }

    #[test]
    fn with_a_whole_castle_no_option_offers_a_repair() {
        for seed in 0..12 {
            let mut sim = Sim::new_run();
            sim.step();
            *sim.world_mut().resource_mut::<GameRng>() = GameRng::seeded(seed);
            reach_spoils(&mut sim, 2);
            assert!(
                offered(&sim)
                    .iter()
                    .all(|option| option.reward != FactionReward::CastleRepair),
                "seed {seed}"
            );
        }
    }

    fn lawless() -> RewardLimits {
        RewardLimits {
            decrees_open: false,
            ..open()
        }
    }

    #[test]
    fn without_decrees_the_reward_becomes_territory_or_a_rare_card() {
        let b = rounds();
        let full = RewardLimits {
            can_expand: false,
            ..lawless()
        };
        let expansion = FactionReward::FreeExpansion;
        assert!(same_rewards(rewards_drawn(2, lawless()), &[expansion]));
        assert!(same_rewards(
            rewards_drawn(2, full),
            &[FactionReward::RareCard]
        ));
        let delivered = |reward, limits| reward_at_delivery(reward, 6, &b, limits);
        assert_eq!(delivered(FactionReward::FreeDecree, lawless()), expansion);
        assert_eq!(delivered(expansion, full), FactionReward::RareCard);
        let gold = FactionReward::Gold(7);
        assert_eq!(delivered(gold, full), gold);
    }

    #[test]
    fn two_promised_rare_cards_come_together() {
        let pool = [CardId::Barracks, CardId::Market, CardId::Arsenal];
        let hand = [CardId::Barracks, CardId::Tower, CardId::House].map(Card::from);
        let dealt = with_rares(&hand, &pool, 2, unsealed, &mut GameRng::seeded(1));
        assert_eq!(dealt.len(), 3);
        assert_eq!(dealt[0].id, CardId::Barracks);
        assert!(dealt[1..].iter().all(|card| pool[1..].contains(&card.id)));
        assert_ne!(dealt[1], dealt[2]);
    }

    #[test]
    fn a_lawless_run_never_sees_a_decree() {
        let mut sim = Sim::new_run();
        sim.step();
        sim.world_mut().resource_mut::<RunLoadout>().trial = Some(Trial::Lawless);
        let elite = waves().elite_rounds[0];
        reach_spoils(&mut sim, elite);
        assert!(!sim.resource::<DecreeChoice>().pending());
        assert_eq!(sim.resource::<RareOwed>(), RareOwed(1));
        if sim.resource::<EnemyChoice>().awaiting() {
            choose_with_reward(&mut sim, FactionReward::RareCard);
        } else {
            sim.world_mut().write_message(LeaveSpoils);
            sim.run_until(1.0, |sim| phase(sim) == RunPhase::Planning);
        }
        let hand = sim.resource::<Hand>();
        let rares = hand
            .cards()
            .filter(|card| card_def(card.id).rarity == Rarity::Rare);
        assert!(rares.count() >= 1);
        assert_eq!(sim.resource::<RareOwed>(), RareOwed(0));
        for _ in 0..100 {
            sim.world_mut()
                .run_system_cached(crate::cards::hand::deal_new_hand)
                .unwrap();
            let hand = sim.resource::<Hand>();
            let is_decree = |card: Card| card_def(card.id).card_type() == CardType::Decree;
            assert!(!hand.cards().any(is_decree));
        }
        assert!(sim.resource::<Decrees>().is_empty());
    }
}
