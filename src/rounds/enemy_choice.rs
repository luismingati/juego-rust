use bevy::prelude::*;

use crate::board::Board;
use crate::buildings::Building;
use crate::cards::effects::PlayerCards;
use crate::cards::hand::{Hand, castle_wounded, deal_new_hand};
use crate::cards::{CardId, Kingdom, Rarity, card_def, dealable_cards};
use crate::core::balance::Balance;
use crate::core::rng::GameRng;
use crate::game::GameSet;
use crate::rounds::traits::{TraitBalance, WaveTraits, fixed_wave_traits};
use crate::rounds::waves::{
    WaveBalance, WaveKind, WavePlan, faction_for_round, plan_wave_for, wave_kind,
};
use crate::rounds::{LeaveSpoils, RoundBalance, RoundState, RunPhase, leave_spoils};
use crate::units::Faction;
use crate::units::combat::Health;

pub struct EnemyChoicePlugin;

impl Plugin for EnemyChoicePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<EnemyChoice>()
            .add_message::<ChooseFaction>()
            .add_systems(OnEnter(RunPhase::Spoils), offer_factions)
            .add_systems(
                OnEnter(RunPhase::Planning),
                grant_rare_card.after(deal_new_hand),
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
pub const FACTION_OPTIONS: usize = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FactionReward {
    Gold(u32),
    RareCard,
    Nothing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FactionOption {
    pub round: u32,
    pub faction: Faction,
    pub reward: FactionReward,
    pub seed: u64,
    pub traits: WaveTraits,
}

impl FactionOption {
    pub fn plan(&self, balance: &WaveBalance) -> WavePlan {
        plan_wave_for(
            self.round,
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
}

impl EnemyChoice {
    pub fn awaiting(&self) -> bool {
        !self.options.is_empty()
    }

    pub fn chosen_for(&self, round: u32) -> Option<FactionOption> {
        self.chosen.filter(|option| option.round == round)
    }

    pub fn gold_reward_for(&self, round: u32) -> u32 {
        match self.chosen_for(round).map(|option| option.reward) {
            Some(FactionReward::Gold(amount)) => amount,
            _ => 0,
        }
    }

    pub fn choose(&mut self, index: usize) -> Option<FactionOption> {
        let option = *self.options.get(index)?;
        self.chosen = Some(option);
        self.options.clear();
        Some(option)
    }
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChooseFaction {
    pub option: usize,
}

pub fn faction_is_fixed(round: u32, balance: &WaveBalance) -> bool {
    matches!(wave_kind(round, balance), WaveKind::Elite | WaveKind::Boss)
}

pub fn faction_reward(faction: Faction, round: u32, balance: &RoundBalance) -> FactionReward {
    let per_round = balance.reward_gold_per_round * round;
    match faction {
        Faction::Purple => FactionReward::RareCard,
        Faction::Yellow => FactionReward::Gold(balance.yellow_reward_gold + per_round),
        _ => FactionReward::Gold(balance.red_reward_gold + per_round),
    }
}

pub fn faction_options(
    round: u32,
    rounds: &RoundBalance,
    waves: &WaveBalance,
    rng: &mut GameRng,
) -> Vec<FactionOption> {
    if round > rounds.final_round || faction_is_fixed(round, waves) {
        return Vec::new();
    }
    let mut pool = CHOOSABLE_FACTIONS.to_vec();
    let mut options: Vec<FactionOption> = (0..FACTION_OPTIONS.min(pool.len()))
        .map(|_| {
            let faction = pool.remove(rng.below(pool.len()));
            FactionOption {
                round,
                faction,
                reward: faction_reward(faction, round, rounds),
                seed: rng.next_u64(),
                traits: WaveTraits::NONE,
            }
        })
        .collect();
    options.sort_by_key(|option| {
        CHOOSABLE_FACTIONS
            .iter()
            .position(|faction| *faction == option.faction)
    });
    options
}

pub fn fixed_option(
    round: u32,
    waves: &WaveBalance,
    traits: &TraitBalance,
    rng: &mut GameRng,
) -> FactionOption {
    let seed = rng.next_u64();
    FactionOption {
        round,
        faction: faction_for_round(round, waves),
        reward: FactionReward::Nothing,
        seed,
        traits: fixed_wave_traits(round, waves, traits, &mut GameRng::seeded(seed)),
    }
}

pub fn with_rare_card(hand: &[CardId], pool: &[CardId], rng: &mut GameRng) -> Vec<CardId> {
    let is_rare = |card: &CardId| card_def(*card).rarity == Rarity::Rare;
    if hand.iter().any(is_rare) {
        return hand.to_vec();
    }
    let rares: Vec<CardId> = pool
        .iter()
        .copied()
        .filter(|card| is_rare(card) && !hand.contains(card))
        .collect();
    if rares.is_empty() {
        return hand.to_vec();
    }
    let rare = rares[rng.below(rares.len())];
    let mut dealt = hand.to_vec();
    match dealt.last_mut() {
        Some(last) => *last = rare,
        None => dealt.push(rare),
    }
    dealt
}

pub fn offer_factions(
    balance: Res<Balance>,
    round: Res<RoundState>,
    mut rng: ResMut<GameRng>,
    mut choice: ResMut<EnemyChoice>,
) {
    let next = round.round + 1;
    choice.options = faction_options(next, &balance.rounds, &balance.waves, &mut rng);
    if !choice.awaiting() && next <= balance.rounds.final_round {
        choice.chosen = Some(fixed_option(
            next,
            &balance.waves,
            &balance.traits,
            &mut rng,
        ));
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

fn grant_rare_card(
    round: Res<RoundState>,
    choice: Res<EnemyChoice>,
    board: Res<Board>,
    cards: Res<PlayerCards>,
    buildings: Query<(&Building, &Health)>,
    mut rng: ResMut<GameRng>,
    mut hand: ResMut<Hand>,
) {
    let Some(option) = choice.chosen_for(round.round) else {
        return;
    };
    if option.reward != FactionReward::RareCard {
        return;
    }
    let kingdom = Kingdom {
        board: &board,
        collection: &cards.collection,
        castle_wounded: castle_wounded(buildings.iter()),
    };
    let pool = dealable_cards(&kingdom);
    let dealt: Vec<CardId> = hand.cards().collect();
    *hand = Hand::dealt(with_rare_card(&dealt, &pool, &mut rng));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::sim::Sim;
    use crate::economy::Treasury;
    use crate::economy::bounty::RoundGold;
    use crate::game::Scenario;
    use crate::rounds::waves::wave_preview;
    use crate::rounds::{StartBattle, WaveEnemy, WaveSchedule};

    fn rounds() -> RoundBalance {
        RoundBalance::default()
    }

    fn waves() -> WaveBalance {
        WaveBalance::default()
    }

    fn options(round: u32, seed: u64) -> Vec<FactionOption> {
        faction_options(round, &rounds(), &waves(), &mut GameRng::seeded(seed))
    }

    #[test]
    fn elite_and_boss_rounds_have_no_choice() {
        for round in [5, 10, 15] {
            assert!(options(round, 1).is_empty(), "round {round}");
        }
        assert!(options(16, 1).is_empty());
        assert_eq!(options(2, 1).len(), 2);
        assert_eq!(options(14, 1).len(), 2);
    }

    #[test]
    fn options_are_two_different_choosable_factions() {
        for seed in 0..50 {
            let offered = options(3, seed);
            assert_eq!(offered.len(), 2);
            assert_ne!(offered[0].faction, offered[1].faction);
            for option in &offered {
                assert!(CHOOSABLE_FACTIONS.contains(&option.faction));
                assert_eq!(option.round, 3);
            }
        }
    }

    #[test]
    fn same_seed_gives_the_same_options_and_every_pair_shows_up() {
        assert_eq!(options(4, 9), options(4, 9));
        let mut pairs: Vec<(Faction, Faction)> = (0..200)
            .map(|seed| {
                let offered = options(4, seed);
                (offered[0].faction, offered[1].faction)
            })
            .collect();
        pairs.sort_by_key(|(a, b)| (*a as u8, *b as u8));
        pairs.dedup();
        assert_eq!(pairs.len(), 3);
    }

    #[test]
    fn rewards_follow_the_faction() {
        let b = rounds();
        let red = faction_reward(Faction::Red, 4, &b);
        let yellow = faction_reward(Faction::Yellow, 4, &b);
        let (FactionReward::Gold(red), FactionReward::Gold(yellow)) = (red, yellow) else {
            panic!("vermelha e amarela pagam ouro");
        };
        assert!(yellow > red);
        assert_eq!(
            faction_reward(Faction::Purple, 4, &b),
            FactionReward::RareCard
        );
        let FactionReward::Gold(later) = faction_reward(Faction::Red, 9, &b) else {
            panic!("vermelha paga ouro");
        };
        assert!(later > red);
    }

    #[test]
    fn an_option_always_plans_the_same_wave_of_its_faction() {
        let option = options(3, 7)[0];
        let plan = option.plan(&waves());
        assert_eq!(plan, option.plan(&waves()));
        assert_eq!(plan.faction, option.faction);
        assert_eq!(plan.round, 3);
    }

    #[test]
    fn choosing_keeps_the_option_and_closes_the_offer() {
        let mut choice = EnemyChoice {
            options: options(3, 2),
            chosen: None,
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
        let hand = [CardId::Barracks, CardId::Tower, CardId::House];
        assert_eq!(
            with_rare_card(&hand, &pool, &mut rng),
            vec![CardId::Barracks, CardId::Tower, CardId::Market]
        );
        let rare_already = [CardId::Market, CardId::Tower, CardId::House];
        assert_eq!(with_rare_card(&rare_already, &pool, &mut rng), rare_already);
        let no_rares = [CardId::Barracks];
        assert_eq!(with_rare_card(&hand, &no_rares, &mut rng), hand);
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

    fn reach_spoils_with(sim: &mut Sim, faction: Faction) -> usize {
        win_round(sim);
        sim.step();
        let choice = sim.resource::<EnemyChoice>();
        choice
            .options
            .iter()
            .position(|option| option.faction == faction)
            .unwrap_or_else(|| {
                let mut choice = sim.world_mut().resource_mut::<EnemyChoice>();
                let round = choice.options[0].round;
                let reward = faction_reward(faction, round, &rounds());
                choice.options[0] = FactionOption {
                    faction,
                    reward,
                    ..choice.options[0]
                };
                0
            })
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
    fn elite_waves_carry_one_trait_shown_in_the_spoils_before() {
        for elite_round in waves().elite_rounds {
            let (fixed, plan, carried) = fixed_wave_after(elite_round - 1);
            assert_eq!(fixed.traits.len(), 1, "rodada {elite_round}");
            assert_eq!(plan.traits, fixed.traits);
            assert_eq!(wave_preview(&plan, &waves()).traits, fixed.traits);
            assert_eq!(carried.len(), plan.unit_count());
            assert!(carried.iter().all(|traits| *traits == fixed.traits));
        }
    }

    #[test]
    fn the_boss_wave_has_no_trait() {
        let boss_round = waves().boss_round;
        let (fixed, plan, carried) = fixed_wave_after(boss_round - 1);
        assert_eq!(plan.kind, WaveKind::Boss);
        assert!(fixed.traits.is_empty());
        assert!(plan.traits.is_empty());
        assert!(!carried.is_empty());
        assert!(carried.iter().all(WaveTraits::is_empty));
    }

    #[test]
    fn options_to_choose_come_without_traits() {
        for seed in 0..50 {
            let mut rng = GameRng::seeded(seed);
            for round in [2, 3, 9] {
                let options = faction_options(round, &rounds(), &waves(), &mut rng);
                assert!(options.iter().all(|option| option.traits.is_empty()));
            }
        }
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
    fn choosing_yellow_brings_a_yellow_wave_and_pays_its_reward() {
        let mut sim = Sim::new_run();
        sim.step();
        let yellow = reach_spoils_with(&mut sim, Faction::Yellow);
        let option = sim.resource::<EnemyChoice>().options[yellow];
        let FactionReward::Gold(reward) = option.reward else {
            panic!("amarela paga ouro");
        };
        sim.world_mut()
            .write_message(ChooseFaction { option: yellow });
        sim.run_until(1.0, |sim| phase(sim) == RunPhase::Planning);
        let plan = sim.resource::<WaveSchedule>().plan.unwrap();
        assert_eq!(plan.round, 2);
        assert_eq!(plan.faction, Faction::Yellow);
        assert_eq!(plan, option.plan(&sim.resource::<Balance>().waves));
        let before = sim.resource::<Treasury>().gold;
        win_round(&mut sim);
        let gold = sim.resource::<RoundGold>();
        assert_eq!(gold.reward, reward);
        assert_eq!(sim.resource::<Treasury>().gold, before + gold.total());
    }

    #[test]
    fn choosing_purple_guarantees_a_rare_card_in_the_next_hand() {
        let mut sim = Sim::build(Scenario::NewRun, |b| {
            b.cards.offer_rarity.rare = 0.0;
            b.cards.pity_start = 0.0;
            b.cards.pity_step = 0.0;
            b.cards.pity_cap = 0.0;
        });
        sim.step();
        let purple = reach_spoils_with(&mut sim, Faction::Purple);
        sim.world_mut()
            .write_message(ChooseFaction { option: purple });
        sim.run_until(1.0, |sim| phase(sim) == RunPhase::Planning);
        let hand = sim.resource::<Hand>();
        assert!(
            hand.cards()
                .any(|card| card_def(card).rarity == Rarity::Rare),
            "{hand:?}"
        );
        assert_eq!(sim.resource::<RoundGold>().reward, 0);
    }
}
