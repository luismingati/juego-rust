use bevy::prelude::*;

use crate::board::Board;
use crate::buildings::works::{Work, WorkBuilt, buy_works};
use crate::cards::archetypes::{Archetypes, archetype_weight, owned_archetypes};
use crate::cards::decrees::{Decree, Decrees};
use crate::cards::effects::PlayerCards;
use crate::cards::run_rules::run_rules;
use crate::core::balance::{Balance, CardBalance};
use crate::core::rng::GameRng;
use crate::game::GameSet;
use crate::meta::loadout::RunLoadout;
use crate::rounds::calendar::{BossHistory, CalendarDay, calendar};
use crate::rounds::decisions::{PendingDecision, its_turn};
use crate::rounds::restart::RunSetup;
use crate::rounds::waves::{WaveBalance, WaveKind};
use crate::rounds::{BattleEnded, BattleOutcome, RoundState, RunPhase};

pub struct DecreeChoicePlugin;

impl Plugin for DecreeChoicePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<DecreeChoice>()
            .init_resource::<RareOwed>()
            .add_message::<ChooseDecree>()
            .add_systems(RunSetup, clear_decree_choice)
            .add_systems(OnEnter(RunPhase::Spoils), offer_decree_choice)
            .add_systems(
                FixedUpdate,
                (
                    its_turn(PendingDecision::Decree)
                        .pipe(choose_decrees)
                        .before(buy_works),
                    open_chancery.after(buy_works),
                )
                    .in_set(GameSet::Orders),
            );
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
    mut pool: Vec<Decree>,
    owned: Archetypes,
    balance: &CardBalance,
    rng: &mut GameRng,
) -> Vec<Decree> {
    let mut options = Vec::with_capacity(DECREE_OPTIONS);
    while options.len() < DECREE_OPTIONS {
        let Some(decree) = draw_decree(&pool, owned, balance, rng) else {
            break;
        };
        pool.retain(|other| *other != decree);
        options.push(decree);
    }
    options
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DecreeOrigin {
    #[default]
    Elite,
    Boss,
    Chancery,
}

#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct DecreeChoice {
    pub origin: DecreeOrigin,
    pub options: Vec<Decree>,
}

impl DecreeChoice {
    pub fn offering(options: impl Into<Vec<Decree>>) -> Self {
        Self {
            options: options.into(),
            ..default()
        }
    }

    pub fn from(self, origin: DecreeOrigin) -> Self {
        Self { origin, ..self }
    }

    pub fn pending(&self) -> bool {
        !self.options.is_empty()
    }

    pub fn option(&self, index: usize) -> Option<Decree> {
        self.options.get(index).copied()
    }
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RareOwed(pub usize);

impl RareOwed {
    pub fn settle(&mut self) -> usize {
        std::mem::take(&mut self.0)
    }
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChooseDecree {
    pub option: usize,
}

pub fn elite_won(
    ended: BattleEnded,
    day: impl Into<CalendarDay>,
    bosses: &BossHistory,
    waves: &WaveBalance,
) -> bool {
    ended.outcome == BattleOutcome::WaveDefeated
        && calendar(day, bosses, waves).kind == WaveKind::Elite
}

fn clear_decree_choice(mut choice: ResMut<DecreeChoice>, mut owed: ResMut<RareOwed>) {
    *choice = DecreeChoice::default();
    *owed = RareOwed::default();
}

#[allow(clippy::too_many_arguments)]
pub fn offer_decree_choice(
    balance: Res<Balance>,
    loadout: Res<RunLoadout>,
    board: Res<Board>,
    decrees: Res<Decrees>,
    cards: Res<PlayerCards>,
    bosses: Res<BossHistory>,
    round: Res<RoundState>,
    mut ended: MessageReader<BattleEnded>,
    mut rng: ResMut<GameRng>,
    mut choice: ResMut<DecreeChoice>,
    mut owed: ResMut<RareOwed>,
) {
    let elite_fell = ended
        .read()
        .any(|ended| elite_won(*ended, round.today(), &bosses, &balance.waves));
    let origin = if bosses.just_fell(round.round) {
        DecreeOrigin::Boss
    } else if elite_fell {
        DecreeOrigin::Elite
    } else {
        return;
    };
    if !choice.pending() {
        let owned = owned_archetypes(&board, &decrees, &cards.collection);
        let pool = run_rules(&loadout, &balance).decrees();
        if pool.is_empty() {
            owed.0 += 1;
            return;
        }
        let options = decree_options(pool, owned, &balance.cards, &mut rng);
        *choice = DecreeChoice::offering(options).from(origin);
    }
}

fn open_chancery(
    balance: Res<Balance>,
    loadout: Res<RunLoadout>,
    board: Res<Board>,
    decrees: Res<Decrees>,
    cards: Res<PlayerCards>,
    mut built: MessageReader<WorkBuilt>,
    mut rng: ResMut<GameRng>,
    mut choice: ResMut<DecreeChoice>,
) {
    let opened = built.read().any(|work| work.0 == Work::Chancery);
    if opened {
        let owned = owned_archetypes(&board, &decrees, &cards.collection);
        let pool = run_rules(&loadout, &balance).decrees();
        *choice = DecreeChoice::offering(decree_options(pool, owned, &balance.cards, &mut rng))
            .from(DecreeOrigin::Chancery);
    }
}

fn choose_decrees(
    In(its_turn): In<bool>,
    mut requests: MessageReader<ChooseDecree>,
    mut choice: ResMut<DecreeChoice>,
    mut decrees: ResMut<Decrees>,
) {
    for request in requests.read().filter(|_| its_turn) {
        if let Some(decree) = choice.option(request.option) {
            decrees.enact(decree);
            *choice = DecreeChoice::default();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::levels::{ChooseSpecialization, MoveConstruction, Specialization};
    use crate::board::refinements::{ChooseRefinement, Refinement, RefinementSlot};
    use crate::board::{Construction, ConstructionKind, Lot};
    use crate::buildings::works::{BuyWork, Works};
    use crate::cards::archetypes::{Archetype, card_archetype};
    use crate::cards::hand::{Hand, PlayCard, RerollHand};
    use crate::cards::powers::ReplacePower;
    use crate::cards::reserve::{PlayReserved, ReplacePowerWithReserved, Reserve, StashCard};
    use crate::cards::run_rules::RunRules;
    use crate::cards::{CardCollection, CardId};
    use crate::core::sim::Sim;
    use crate::economy::Treasury;
    use crate::rounds::decisions::pending_decision;
    use crate::rounds::enemy_choice::ChooseFaction;
    use crate::rounds::trait_choice::{ChooseTrait, TraitChoice};
    use crate::rounds::traits::WaveTrait;
    use crate::rounds::{LeaveSpoils, StartBattle, WaveSchedule};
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

    fn offered(sim: &Sim) -> Option<Vec<Decree>> {
        let options = sim.resource::<DecreeChoice>().options;
        (!options.is_empty()).then_some(options)
    }

    fn pending(sim: &Sim) -> Option<PendingDecision> {
        pending_decision(sim.world())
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
        assert_eq!(pending(&sim), Some(PendingDecision::Decree));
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
        let mut sim = after_winning(5);
        let options = offered(&sim);
        let lot = Lot::new(0, 0);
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

    fn choose_the_building_decisions(sim: &mut Sim) {
        order(
            sim,
            ChooseRefinement {
                lot: UPGRADED,
                refinement: Refinement::Reach,
            },
        );
        order(
            sim,
            ChooseSpecialization {
                lot: UPGRADED,
                specialization: Specialization::FireArrows,
            },
        );
    }

    const UPGRADED: Lot = Lot::new(0, 0);

    fn with_both_building_decisions(sim: &mut Sim) {
        let offered = Construction {
            refinement: RefinementSlot::Offered([Refinement::Cadence, Refinement::Reach]),
            ..Construction::at_level(ConstructionKind::Archery, 3)
        };
        sim.world_mut()
            .resource_mut::<Board>()
            .place(UPGRADED, offered);
        sim.step();
    }

    fn upgraded(sim: &Sim) -> Construction {
        let board = sim.resource::<Board>();
        board.construction(UPGRADED).expect("a Arquearia")
    }

    #[test]
    fn after_the_decree_only_the_battle_waits_for_the_refinement() {
        let mut sim = after_winning(5);
        let offered = Construction {
            refinement: RefinementSlot::Offered([Refinement::Cadence, Refinement::Reach]),
            ..Construction::at_level(ConstructionKind::Archery, 2)
        };
        sim.world_mut()
            .resource_mut::<Board>()
            .place(UPGRADED, offered);
        rich_kingdom_with_a_full_power_bar(&mut sim);
        deal(&mut sim, &[CardId::Tower], None);
        let play = PlayCard {
            slot_in_hand: 0,
            lot: Some(Lot::new(2, 2)),
        };
        let before = kingdom(&sim);
        order(&mut sim, play);
        assert_eq!(kingdom(&sim), before);
        choose(&mut sim, 0);
        assert_eq!(pending(&sim), Some(PendingDecision::Refinement));
        order(&mut sim, play);
        assert_ne!(kingdom(&sim), before);
        order_battle(&mut sim);
        assert_eq!(phase(&sim), RunPhase::Planning);
        order(
            &mut sim,
            ChooseRefinement {
                lot: UPGRADED,
                refinement: Refinement::Reach,
            },
        );
        order_battle(&mut sim);
        assert_eq!(phase(&sim), RunPhase::Battle);
    }

    #[test]
    fn the_building_decisions_are_refused_while_the_decree_choice_waits() {
        let mut sim = after_winning(5);
        with_both_building_decisions(&mut sim);
        let before = upgraded(&sim);
        choose_the_building_decisions(&mut sim);
        assert_eq!(upgraded(&sim), before);
        choose(&mut sim, 0);
        assert_eq!(upgraded(&sim), before);
        choose_the_building_decisions(&mut sim);
        assert_eq!(pending(&sim), None);
    }

    #[test]
    fn the_building_decisions_are_refused_while_the_trait_choice_waits() {
        let mut sim = Sim::new_run();
        sim.step();
        sim.world_mut().insert_resource(TraitChoice::offering([
            WaveTrait::Armored,
            WaveTrait::Vengeful,
        ]));
        with_both_building_decisions(&mut sim);
        let before = upgraded(&sim);
        choose_the_building_decisions(&mut sim);
        assert_eq!(upgraded(&sim), before);
        order(&mut sim, ChooseTrait { option: 0 });
        choose_the_building_decisions(&mut sim);
        assert_eq!(pending(&sim), None);
    }

    #[test]
    fn the_specialization_is_refused_while_the_refinement_waits() {
        let mut sim = Sim::new_run();
        sim.step();
        with_both_building_decisions(&mut sim);
        let before = upgraded(&sim);
        order(
            &mut sim,
            ChooseSpecialization {
                lot: UPGRADED,
                specialization: Specialization::FireArrows,
            },
        );
        assert_eq!(upgraded(&sim), before);
        choose_the_building_decisions(&mut sim);
        assert_eq!(pending(&sim), None);
    }

    type Kingdom = (Hand, Reserve, Board, CardCollection, u32);

    fn kingdom(sim: &Sim) -> Kingdom {
        (
            sim.resource::<Hand>(),
            sim.resource::<Reserve>(),
            sim.resource::<Board>(),
            sim.resource::<PlayerCards>().collection,
            sim.resource::<Treasury>().gold,
        )
    }

    fn order<M: Message>(sim: &mut Sim, message: M) {
        sim.world_mut().write_message(message);
        sim.step();
        sim.step();
    }

    fn rich_kingdom_with_a_full_power_bar(sim: &mut Sim) {
        sim.world_mut().resource_mut::<Treasury>().gold = 10_000;
        let slots = sim.resource::<Balance>().cards.max_power_slots;
        let powers = [
            CardId::ArrowRain,
            CardId::WarCry,
            CardId::Wildfire,
            CardId::DivineHeal,
        ];
        assert_eq!(slots, powers.len());
        let mut cards = sim.world_mut().resource_mut::<PlayerCards>();
        cards.collection = CardCollection::default();
        for power in powers {
            cards.collection.take_power(power, slots);
        }
    }

    fn deal(sim: &mut Sim, hand: &[CardId], reserve: Option<CardId>) {
        *sim.world_mut().resource_mut::<Hand>() = Hand::dealt(hand.to_vec());
        *sim.world_mut().resource_mut::<Reserve>() = Reserve::holding(&[reserve]);
    }

    type Order = (Option<CardId>, Box<dyn Fn(&mut Sim)>);

    fn planning_orders(sim: &mut Sim) -> Vec<Order> {
        let board = sim.resource::<Board>();
        let built = board.constructions().next().expect("uma construção").0;
        let free = board
            .lots()
            .find(|lot| board.is_free(*lot))
            .expect("um Lote livre");
        let lot = Some(free);
        let play = PlayCard {
            slot_in_hand: 0,
            lot,
        };
        let replace = ReplacePower {
            slot_in_hand: 1,
            discard: 0,
        };
        let moving = MoveConstruction {
            from: built,
            to: free,
        };
        vec![
            (None, Box::new(move |sim| order(sim, play))),
            (None, Box::new(|sim| order(sim, RerollHand))),
            (
                None,
                Box::new(|sim| {
                    order(
                        sim,
                        StashCard {
                            slot_in_hand: 0,
                            space: 0,
                        },
                    )
                }),
            ),
            (
                Some(CardId::Tower),
                Box::new(move |sim| order(sim, PlayReserved { space: 0, lot })),
            ),
            (None, Box::new(move |sim| order(sim, replace))),
            (
                Some(CardId::Explosion),
                Box::new(|sim| {
                    order(
                        sim,
                        ReplacePowerWithReserved {
                            space: 0,
                            discard: 1,
                        },
                    )
                }),
            ),
            (None, Box::new(move |sim| order(sim, moving))),
        ]
    }

    fn kingdom_change(sim: &mut Sim, (reserve, send): &Order) -> (Kingdom, Kingdom) {
        rich_kingdom_with_a_full_power_bar(sim);
        deal(sim, &[CardId::Tower, CardId::Explosion], *reserve);
        let before = kingdom(sim);
        send(sim);
        (before, kingdom(sim))
    }

    #[test]
    fn with_the_decree_choice_pending_every_planning_order_is_refused() {
        let mut sim = after_winning(5);
        rich_kingdom_with_a_full_power_bar(&mut sim);
        for (index, order) in planning_orders(&mut sim).iter().enumerate() {
            let (before, after) = kingdom_change(&mut sim, order);
            assert_eq!(after, before, "ordem {index}");
        }
        assert!(offered(&sim).is_some());
    }

    #[test]
    fn an_order_refused_by_the_pending_choice_does_not_happen_after_choosing() {
        let mut sim = after_winning(5);
        rich_kingdom_with_a_full_power_bar(&mut sim);
        deal(&mut sim, &[CardId::Tower], None);
        let before = kingdom(&sim);
        let lot = sim
            .resource::<Board>()
            .lots()
            .find(|lot| sim.resource::<Board>().is_free(*lot));
        sim.world_mut().write_message(PlayCard {
            slot_in_hand: 0,
            lot,
        });
        sim.step();
        choose(&mut sim, 0);
        sim.run_secs(0.5);
        assert_eq!(offered(&sim), None);
        assert_eq!(kingdom(&sim), before);
    }

    #[test]
    fn once_the_decree_is_chosen_the_planning_orders_are_accepted_again() {
        let mut sim = after_winning(5);
        rich_kingdom_with_a_full_power_bar(&mut sim);
        choose(&mut sim, 0);
        for (index, order) in planning_orders(&mut sim).iter().enumerate() {
            let (before, after) = kingdom_change(&mut sim, order);
            assert_ne!(after, before, "ordem {index}");
        }
    }

    #[test]
    fn a_decree_chosen_during_the_spoils_is_not_accepted() {
        let mut sim = Sim::new_run();
        sim.step();
        sim.world_mut().resource_mut::<RoundState>().round = 5;
        order_battle(&mut sim);
        sim.run_until(60.0, |sim| {
            if sim.resource::<WaveSchedule>().pending_units() == 0 {
                kill_enemies(sim);
            }
            phase(sim) == RunPhase::Spoils
        });
        let options = offered(&sim);
        assert!(options.is_some());
        choose(&mut sim, 0);
        assert_eq!(phase(&sim), RunPhase::Spoils);
        assert_eq!(offered(&sim), options);
        sim.run_until(5.0, |sim| {
            sim.world_mut().write_message(ChooseFaction { option: 0 });
            sim.world_mut().write_message(LeaveSpoils);
            phase(sim) == RunPhase::Planning
        });
        sim.run_secs(0.5);
        assert_eq!(offered(&sim), options);
        assert_eq!(sim.resource::<Decrees>(), Decrees::default());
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
        assert!(elite_won(
            ended(5, BattleOutcome::WaveDefeated),
            5,
            &BossHistory::default(),
            &waves
        ));
        assert!(elite_won(
            ended(10, BattleOutcome::WaveDefeated),
            10,
            &BossHistory::default(),
            &waves
        ));
        assert!(!elite_won(
            ended(5, BattleOutcome::TroopsDefeated),
            5,
            &BossHistory::default(),
            &waves
        ));
        assert!(!elite_won(
            ended(6, BattleOutcome::WaveDefeated),
            6,
            &BossHistory::default(),
            &waves
        ));
        assert!(!elite_won(
            ended(15, BattleOutcome::WaveDefeated),
            15,
            &BossHistory::default(),
            &waves
        ));
    }

    fn options_owning(owned: Archetypes, rng: &mut GameRng) -> [Decree; DECREE_OPTIONS] {
        let pool = RunRules::STANDARD.decrees();
        decree_options(pool, owned, &CardBalance::default(), rng)
            .try_into()
            .expect("3 Decretos")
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
        assert_eq!(seen.len(), Decree::drawable().len());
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
        let options = offered(&sim).expect("escolha pendente");
        let archetype = |decree: Decree| card_archetype(decree.card());
        assert!(
            options
                .iter()
                .all(|decree| archetype(*decree) == Some(Archetype::Death)),
            "{options:?}"
        );
    }

    fn reigning(works: &[(Work, u32)]) -> Sim {
        let mut sim = Sim::new_run();
        sim.step();
        let world = sim.world_mut();
        world.insert_resource(Works::owning(works));
        world.resource_mut::<Treasury>().gold = 5_000;
        world.resource_mut::<RoundState>().round = 16;
        world.resource_mut::<BossHistory>().first_fall = Some(15);
        sim
    }

    fn pay_chancery(sim: &mut Sim) {
        sim.world_mut().write_message(BuyWork(Work::Chancery));
        sim.step();
        sim.step();
    }

    fn gold(sim: &Sim) -> u32 {
        sim.resource::<Treasury>().gold
    }

    #[test]
    fn the_chancery_offers_three_decrees_at_once_and_enacts_the_chosen_one() {
        let mut sim = reigning(&[(Work::WiderCourt, 1)]);
        pay_chancery(&mut sim);
        assert_eq!(gold(&sim), 4_400);
        assert_eq!(
            sim.resource::<DecreeChoice>().origin,
            DecreeOrigin::Chancery
        );
        assert_eq!(pending(&sim), Some(PendingDecision::Decree));
        let options = offered(&sim).expect("3 Decretos");
        let before = sim.resource::<Decrees>().count(options[1]);
        order_battle(&mut sim);
        assert_eq!(phase(&sim), RunPhase::Planning);
        sim.world_mut().write_message(BuyWork(Work::Walls));
        sim.step();
        sim.step();
        assert_eq!(gold(&sim), 4_400);
        choose(&mut sim, 1);
        assert_eq!(sim.resource::<Decrees>().count(options[1]), before + 1);
        assert_eq!(pending(&sim), None);
        assert_eq!(phase(&sim), RunPhase::Planning);
    }

    #[test]
    fn the_chancery_opens_once_a_day_and_again_the_next_day() {
        let mut sim = reigning(&[(Work::WiderCourt, 1)]);
        pay_chancery(&mut sim);
        choose(&mut sim, 0);
        pay_chancery(&mut sim);
        assert_eq!(gold(&sim), 4_400);
        assert_eq!(offered(&sim), None);
        sim.world_mut().resource_mut::<RoundState>().round += 1;
        pay_chancery(&mut sim);
        assert_eq!(gold(&sim), 3_500);
        assert!(offered(&sim).is_some());
    }

    #[test]
    fn the_chancery_refuses_without_the_court_or_with_a_pending_reward() {
        let mut courtless = reigning(&[]);
        pay_chancery(&mut courtless);
        assert_eq!(gold(&courtless), 5_000);
        assert_eq!(offered(&courtless), None);
        let mut busy = reigning(&[(Work::WiderCourt, 1)]);
        let waiting = DecreeChoice::offering([Decree::Fury, Decree::Usury, Decree::Martyrs]);
        busy.world_mut().insert_resource(waiting.clone());
        pay_chancery(&mut busy);
        assert_eq!(gold(&busy), 5_000);
        assert_eq!(busy.resource::<DecreeChoice>(), waiting);
    }
}
