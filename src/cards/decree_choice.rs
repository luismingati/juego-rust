use bevy::prelude::*;

use crate::board::Board;
use crate::cards::archetypes::{Archetypes, archetype_weight, owned_archetypes};
use crate::cards::decrees::{Decree, Decrees};
use crate::cards::effects::PlayerCards;
use crate::core::balance::{Balance, CardBalance};
use crate::core::rng::GameRng;
use crate::game::GameSet;
use crate::rounds::restart::RunSetup;
use crate::rounds::waves::{WaveBalance, WaveKind, wave_kind};
use crate::rounds::{BattleEnded, BattleOutcome, RunPhase};

pub struct DecreeChoicePlugin;

impl Plugin for DecreeChoicePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<DecreeChoice>()
            .add_message::<ChooseDecree>()
            .add_systems(RunSetup, clear_decree_choice)
            .add_systems(OnEnter(RunPhase::Spoils), offer_decree_choice)
            .add_systems(FixedUpdate, choose_decrees.in_set(GameSet::Orders));
    }
}

pub const DECREE_OPTIONS: usize = 3;

pub fn decree_weight(decree: Decree, owned: Archetypes, balance: &CardBalance) -> f32 {
    archetype_weight(decree.card(), owned, balance)
}

pub fn draw_decree(
    pool: &[Decree],
    owned: Archetypes,
    balance: &CardBalance,
    rng: &mut GameRng,
) -> Option<Decree> {
    let weights: Vec<f32> = pool
        .iter()
        .map(|decree| decree_weight(*decree, owned, balance))
        .collect();
    rng.weighted_index(&weights).map(|picked| pool[picked])
}

pub fn decree_options(
    owned: Archetypes,
    balance: &CardBalance,
    rng: &mut GameRng,
) -> [Decree; DECREE_OPTIONS] {
    let mut pool = Decree::ALL.to_vec();
    std::array::from_fn(|_| {
        let decree = draw_decree(&pool, owned, balance, rng).unwrap_or(pool[0]);
        pool.retain(|other| *other != decree);
        decree
    })
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DecreeChoice {
    pub options: Option<[Decree; DECREE_OPTIONS]>,
}

impl DecreeChoice {
    pub fn offering(options: [Decree; DECREE_OPTIONS]) -> Self {
        Self {
            options: Some(options),
        }
    }

    pub fn pending(&self) -> bool {
        self.options.is_some()
    }

    pub fn option(&self, index: usize) -> Option<Decree> {
        self.options?.get(index).copied()
    }
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChooseDecree {
    pub option: usize,
}

pub fn elite_won(ended: BattleEnded, waves: &WaveBalance) -> bool {
    ended.outcome == BattleOutcome::WaveDefeated && wave_kind(ended.round, waves) == WaveKind::Elite
}

fn clear_decree_choice(mut choice: ResMut<DecreeChoice>) {
    *choice = DecreeChoice::default();
}

fn offer_decree_choice(
    balance: Res<Balance>,
    board: Res<Board>,
    decrees: Res<Decrees>,
    cards: Res<PlayerCards>,
    mut ended: MessageReader<BattleEnded>,
    mut rng: ResMut<GameRng>,
    mut choice: ResMut<DecreeChoice>,
) {
    let won = ended.read().any(|ended| elite_won(*ended, &balance.waves));
    if won && !choice.pending() {
        let owned = owned_archetypes(&board, &decrees, &cards.collection);
        *choice = DecreeChoice::offering(decree_options(owned, &balance.cards, &mut rng));
    }
}

fn choose_decrees(
    mut requests: MessageReader<ChooseDecree>,
    mut choice: ResMut<DecreeChoice>,
    mut decrees: ResMut<Decrees>,
) {
    for request in requests.read() {
        if let Some(decree) = choice.option(request.option) {
            decrees.enact(decree);
            *choice = DecreeChoice::default();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::refinements::{PendingDecision, pending_decision};
    use crate::cards::archetypes::Archetype;
    use crate::core::sim::Sim;
    use crate::economy::Treasury;
    use crate::rounds::enemy_choice::ChooseFaction;
    use crate::rounds::{LeaveSpoils, RoundState, RunPhase, StartBattle, WaveSchedule};
    use crate::units::combat::Health;
    use crate::units::{Team, Unit};

    fn phase(sim: &Sim) -> RunPhase {
        *sim.world().resource::<State<RunPhase>>().get()
    }

    fn kill_enemies(sim: &mut Sim) {
        let enemies: Vec<Entity> = sim
            .world_mut()
            .query_filtered::<(Entity, &Team), With<Unit>>()
            .iter(sim.world())
            .filter(|(_, team)| **team == Team::Enemy)
            .map(|(entity, _)| entity)
            .collect();
        for enemy in enemies {
            sim.edit::<Health>(enemy, |health| health.current = 0.0);
        }
    }

    fn order_battle(sim: &mut Sim) {
        sim.world_mut().write_message(StartBattle);
        sim.step();
        sim.step();
    }

    fn win_round(sim: &mut Sim, round: u32) {
        sim.world_mut().resource_mut::<RoundState>().round = round;
        order_battle(sim);
        assert_eq!(phase(sim), RunPhase::Battle);
        sim.run_until(60.0, |sim| {
            if sim.resource::<WaveSchedule>().pending_units() == 0 {
                kill_enemies(sim);
            }
            phase(sim) == RunPhase::Spoils
        });
        sim.run_until(5.0, |sim| {
            sim.world_mut().write_message(ChooseFaction { option: 0 });
            sim.world_mut().write_message(LeaveSpoils);
            phase(sim) == RunPhase::Planning
        });
        assert_eq!(sim.resource::<RoundState>().round, round + 1);
    }

    fn after_winning(round: u32) -> Sim {
        let mut sim = Sim::new_run();
        sim.step();
        win_round(&mut sim, round);
        sim
    }

    fn offered(sim: &Sim) -> Option<[Decree; DECREE_OPTIONS]> {
        sim.resource::<DecreeChoice>().options
    }

    fn choose(sim: &mut Sim, option: usize) {
        sim.world_mut().write_message(ChooseDecree { option });
        sim.step();
        sim.step();
    }

    #[test]
    fn winning_round_five_leaves_a_decree_choice_pending_and_blocks_the_battle() {
        let mut sim = after_winning(5);
        let options = offered(&sim).expect("escolha pendente");
        assert_eq!(
            pending_decision(&sim.resource::<Board>(), &sim.resource::<DecreeChoice>()),
            Some(PendingDecision::Decree)
        );
        order_battle(&mut sim);
        assert_eq!(phase(&sim), RunPhase::Planning);
        assert_eq!(offered(&sim), Some(options));
        choose(&mut sim, 1);
        assert_eq!(offered(&sim), None);
        order_battle(&mut sim);
        assert_eq!(phase(&sim), RunPhase::Battle);
    }

    #[test]
    fn choosing_enacts_the_decree_without_touching_the_gold() {
        let mut sim = after_winning(5);
        let options = offered(&sim).expect("escolha pendente");
        let gold = sim.resource::<Treasury>().gold;
        choose(&mut sim, 2);
        assert_eq!(sim.resource::<Decrees>(), Decrees::with(&[options[2]]));
        assert_eq!(sim.resource::<Treasury>().gold, gold);
    }

    #[test]
    fn choosing_a_decree_that_is_already_active_stacks_it() {
        let mut sim = after_winning(10);
        let options = offered(&sim).expect("escolha pendente");
        sim.world_mut()
            .insert_resource(Decrees::with(&[options[0]]));
        choose(&mut sim, 0);
        assert_eq!(sim.resource::<Decrees>().count(options[0]), 2);
    }

    #[test]
    fn an_option_out_of_range_keeps_the_choice_pending() {
        let mut sim = after_winning(5);
        let options = offered(&sim);
        choose(&mut sim, DECREE_OPTIONS);
        assert_eq!(offered(&sim), options);
        assert_eq!(sim.resource::<Decrees>(), Decrees::default());
    }

    #[test]
    fn a_building_reaching_level_three_waits_behind_the_decree_choice() {
        use crate::board::levels::{ChooseSpecialization, Specialization};
        use crate::board::{Construction, ConstructionKind, Lot};
        let mut sim = after_winning(5);
        let options = offered(&sim);
        let lot = Lot::new(0, 0);
        let pending =
            |sim: &Sim| pending_decision(&sim.resource::<Board>(), &sim.resource::<DecreeChoice>());
        sim.world_mut()
            .resource_mut::<Board>()
            .place(lot, Construction::at_level(ConstructionKind::Archery, 3));
        sim.step();
        assert_eq!(offered(&sim), options);
        assert_eq!(pending(&sim), Some(PendingDecision::Decree));
        choose(&mut sim, 0);
        assert_eq!(pending(&sim), Some(PendingDecision::Specialization));
        assert_eq!(sim.resource::<Decrees>().active().count(), 1);
        order_battle(&mut sim);
        assert_eq!(phase(&sim), RunPhase::Planning);
        sim.world_mut().write_message(ChooseSpecialization {
            lot,
            specialization: Specialization::FireArrows,
        });
        sim.step();
        assert_eq!(pending(&sim), None);
        assert_eq!(sim.resource::<Decrees>().active().count(), 1);
        order_battle(&mut sim);
        assert_eq!(phase(&sim), RunPhase::Battle);
    }

    #[test]
    fn the_specialization_can_be_answered_while_the_decree_choice_waits() {
        use crate::board::levels::{ChooseSpecialization, Specialization};
        use crate::board::{Construction, ConstructionKind, Lot};
        let mut sim = after_winning(5);
        let options = offered(&sim);
        let lot = Lot::new(0, 0);
        sim.world_mut()
            .resource_mut::<Board>()
            .place(lot, Construction::at_level(ConstructionKind::Archery, 3));
        sim.world_mut().write_message(ChooseSpecialization {
            lot,
            specialization: Specialization::FireArrows,
        });
        sim.step();
        sim.step();
        assert_eq!(offered(&sim), options);
        assert_eq!(sim.resource::<Decrees>(), Decrees::default());
        order_battle(&mut sim);
        assert_eq!(phase(&sim), RunPhase::Planning);
    }

    #[test]
    fn winning_a_common_round_opens_no_choice() {
        let mut sim = after_winning(4);
        assert_eq!(offered(&sim), None);
        order_battle(&mut sim);
        assert_eq!(phase(&sim), RunPhase::Battle);
    }

    #[test]
    fn only_a_defeated_elite_wave_earns_the_choice() {
        let waves = WaveBalance::default();
        let ended = |round, outcome| BattleEnded {
            round,
            outcome,
            leak: 0.0,
        };
        assert!(elite_won(ended(5, BattleOutcome::WaveDefeated), &waves));
        assert!(elite_won(ended(10, BattleOutcome::WaveDefeated), &waves));
        assert!(!elite_won(ended(5, BattleOutcome::TroopsDefeated), &waves));
        assert!(!elite_won(ended(6, BattleOutcome::WaveDefeated), &waves));
        assert!(!elite_won(ended(15, BattleOutcome::WaveDefeated), &waves));
    }

    fn options_owning(owned: Archetypes, rng: &mut GameRng) -> [Decree; DECREE_OPTIONS] {
        decree_options(owned, &CardBalance::default(), rng)
    }

    fn offers_owning(owned: Archetypes) -> Vec<[Decree; DECREE_OPTIONS]> {
        let mut rng = GameRng::seeded(42);
        (0..SAMPLES)
            .map(|_| options_owning(owned, &mut rng))
            .collect()
    }

    fn offered_times(offers: &[[Decree; DECREE_OPTIONS]], decree: Decree) -> f32 {
        offers
            .iter()
            .filter(|offer| offer.contains(&decree))
            .count() as f32
    }

    const SAMPLES: usize = 20_000;

    #[test]
    fn the_draw_brings_three_different_decrees() {
        let mut rng = GameRng::seeded(7);
        for owned in [Archetypes::default(), Archetypes::with(&Archetype::ALL)] {
            for _ in 0..200 {
                let options = options_owning(owned, &mut rng);
                assert_ne!(options[0], options[1]);
                assert_ne!(options[0], options[2]);
                assert_ne!(options[1], options[2]);
            }
        }
    }

    #[test]
    fn every_decree_can_come_in_the_draw() {
        let mut rng = GameRng::seeded(7);
        let mut seen = std::collections::HashSet::new();
        for _ in 0..200 {
            seen.extend(options_owning(Archetypes::default(), &mut rng));
        }
        assert_eq!(seen.len(), Decree::COUNT);
    }

    #[test]
    fn a_decree_of_an_owned_archetype_weighs_double_in_the_draw() {
        let balance = CardBalance::default();
        let death = Archetypes::with(&[Archetype::Death]);
        assert_eq!(decree_weight(Decree::Martyrs, death, &balance), 2.0);
        assert_eq!(decree_weight(Decree::Usury, death, &balance), 1.0);
        assert_eq!(decree_weight(Decree::Fury, death, &balance), 1.0);
        let none = Archetypes::default();
        assert_eq!(decree_weight(Decree::Martyrs, none, &balance), 1.0);
    }

    #[test]
    fn the_choice_offers_decrees_of_an_owned_archetype_more_often() {
        let plain = offers_owning(Archetypes::default());
        let deadly = offers_owning(Archetypes::with(&[Archetype::Death]));
        for decree in [Decree::BloodPact, Decree::ExplosiveDeath, Decree::Martyrs] {
            let (before, after) = (
                offered_times(&plain, decree),
                offered_times(&deadly, decree),
            );
            assert!(after > before * 1.25, "{decree:?}: {before} → {after}");
        }
        for decree in [Decree::Fury, Decree::Usury, Decree::WarSpoils] {
            let (before, after) = (
                offered_times(&plain, decree),
                offered_times(&deadly, decree),
            );
            assert!(after < before, "{decree:?}: {before} → {after}");
        }
        let unmarked = |offers: &[[Decree; DECREE_OPTIONS]]| {
            offered_times(offers, Decree::Fury) / offered_times(offers, Decree::Vanguard)
        };
        assert!((unmarked(&deadly) - unmarked(&plain)).abs() < 0.05);
    }

    #[test]
    fn the_choice_after_the_elite_follows_the_archetypes_of_the_kingdom() {
        use crate::board::Lot;
        use crate::board::influence::UpgradeKind;
        let mut sim = Sim::new_run();
        sim.step();
        sim.world_mut()
            .resource_mut::<Board>()
            .place_upgrade(Lot::new(0, 0), UpgradeKind::Graveyard);
        sim.world_mut()
            .resource_mut::<Balance>()
            .cards
            .archetype_weight = 1e9;
        win_round(&mut sim, 5);
        let mut options = offered(&sim).expect("escolha pendente").to_vec();
        options.sort_by_key(|decree| *decree as u8);
        assert_eq!(
            options,
            [Decree::BloodPact, Decree::ExplosiveDeath, Decree::Martyrs]
        );
    }
}
