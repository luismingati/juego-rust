use bevy::prelude::*;

use crate::board::doctrines::ApexReached;
use crate::board::raising::{levels_left, raise_on_board};
use crate::board::{Board, Lot};
use crate::core::balance::Balance;
use crate::core::rng::GameRng;
use crate::game::GameSet;
use crate::rounds::decisions::{PendingDecision, its_turn};
use crate::rounds::prizes::EarnedPrize;
use crate::rounds::{RunPhase, SpoilsStep};

pub struct ArkPlugin;

impl Plugin for ArkPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Ark>()
            .add_message::<ToggleGift>()
            .add_message::<ConfirmArk>()
            .add_message::<ArkGiven>()
            .add_systems(OnEnter(RunPhase::Spoils), earn_ark.in_set(SpoilsStep::Ark))
            .add_systems(
                FixedUpdate,
                (
                    open_ark.run_if(its_turn(PendingDecision::Ark)),
                    its_turn(PendingDecision::Ark).pipe(toggle_gifts),
                    its_turn(PendingDecision::Ark).pipe(confirm_ark),
                )
                    .chain()
                    .in_set(GameSet::Orders),
            );
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ArkBalance {
    pub sizes: Vec<(usize, f32)>,
}

impl Default for ArkBalance {
    fn default() -> Self {
        Self {
            sizes: vec![(1, 0.6), (3, 0.3), (5, 0.1)],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArkGift {
    pub lot: Lot,
    pub accepted: bool,
}

#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub enum Ark {
    #[default]
    Absent,
    Sealed,
    Open(Vec<ArkGift>),
}

impl Ark {
    pub fn opened(lots: impl IntoIterator<Item = Lot>) -> Self {
        let gifts = lots.into_iter().map(|lot| ArkGift {
            lot,
            accepted: true,
        });
        Self::Open(gifts.collect())
    }

    pub fn pending(&self) -> bool {
        *self != Self::Absent
    }

    pub fn gifts(&self) -> &[ArkGift] {
        match self {
            Self::Open(gifts) => gifts,
            Self::Absent | Self::Sealed => &[],
        }
    }

    pub fn toggle(&mut self, lot: Lot) {
        if let Self::Open(gifts) = self {
            for gift in gifts.iter_mut().filter(|gift| gift.lot == lot) {
                gift.accepted = !gift.accepted;
            }
        }
    }
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ToggleGift {
    pub lot: Lot,
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConfirmArk;

#[derive(Message, Clone, Debug, PartialEq, Eq)]
pub struct ArkGiven {
    pub lots: Vec<Lot>,
}

pub fn draw_size(balance: &ArkBalance, rng: &mut GameRng) -> usize {
    let weights: Vec<f32> = balance.sizes.iter().map(|(_, chance)| *chance).collect();
    rng.weighted_index(&weights)
        .map_or(0, |drawn| balance.sizes[drawn].0)
}

pub fn raisable_lots(board: &Board) -> Vec<Lot> {
    board
        .constructions()
        .filter(|(_, construction)| levels_left(*construction) > 0)
        .map(|(lot, _)| lot)
        .collect()
}

pub fn draw_lots(mut lots: Vec<Lot>, size: usize, rng: &mut GameRng) -> Vec<Lot> {
    let mut drawn = Vec::new();
    while drawn.len() < size && !lots.is_empty() {
        drawn.push(lots.remove(rng.below(lots.len())));
    }
    drawn
}

fn earn_ark(mut prize: EarnedPrize, mut ark: ResMut<Ark>) {
    if prize.take().is_some_and(|prize| prize.ark) && !ark.pending() {
        *ark = Ark::Sealed;
    }
}

fn open_ark(
    balance: Res<Balance>,
    board: Res<Board>,
    mut ark: ResMut<Ark>,
    mut rng: ResMut<GameRng>,
) {
    if *ark != Ark::Sealed {
        return;
    }
    let size = draw_size(&balance.ark, &mut rng);
    let lots = draw_lots(raisable_lots(&board), size, &mut rng);
    *ark = match lots.is_empty() {
        true => Ark::Absent,
        false => Ark::opened(lots),
    };
}

fn toggle_gifts(
    In(its_turn): In<bool>,
    mut requests: MessageReader<ToggleGift>,
    mut ark: ResMut<Ark>,
) {
    for request in requests.read().filter(|_| its_turn) {
        ark.toggle(request.lot);
    }
}

fn confirm_ark(
    In(its_turn): In<bool>,
    mut requests: MessageReader<ConfirmArk>,
    mut ark: ResMut<Ark>,
    mut board: ResMut<Board>,
    mut rng: ResMut<GameRng>,
    mut reached: MessageWriter<ApexReached>,
    mut given: MessageWriter<ArkGiven>,
) {
    if requests.read().count() == 0 || !its_turn {
        return;
    }
    let lots: Vec<Lot> = ark
        .gifts()
        .iter()
        .filter(|gift| gift.accepted)
        .map(|gift| gift.lot)
        .collect();
    for lot in &lots {
        reached.write_batch(raise_on_board(&mut board, *lot, 1, &mut rng));
    }
    *ark = Ark::Absent;
    given.write(ArkGiven { lots });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::demolition::Demolish;
    use crate::board::doctrines::ChooseDoctrine;
    use crate::board::doctrines::Doctrine;
    use crate::board::levels::Specialization;
    use crate::board::scorched::scorch;
    use crate::board::{Construction, ConstructionKind, STARTING_SIZE};
    use crate::buildings::works::Works;
    use crate::cards::decree_choice::{ChooseDecree, DecreeChoice};
    use crate::cards::decrees::{Decree, Decrees};
    use crate::cards::faction_decrees::militia_multipliers;
    use crate::cards::hand::{Hand, PlayCard, RerollHand};
    use crate::cards::seals::Seal;
    use crate::cards::{CardId, Rarity};
    use crate::core::sim::Sim;
    use crate::economy::Treasury;
    use crate::meta::loadout::RunLoadout;
    use crate::meta::trials::Trial;
    use crate::rounds::audience::visitors::Visitor;
    use crate::rounds::audience::{AnswerAudience, Visit};
    use crate::rounds::bosses::Boss;
    use crate::rounds::calendar::BossHistory;
    use crate::rounds::decisions::pending_decision;
    use crate::rounds::embargo_drill::{
        next_planning, phase, planning_on, send, start_battle, win_battle,
    };
    use crate::rounds::reign::KeepReigning;
    use crate::rounds::restart::RestartRun;
    use crate::rounds::trait_choice::{ChooseTrait, TraitChoice};
    use crate::rounds::traits::WaveTrait;
    use crate::rounds::{RoundState, StartBattle, WaveEnemy};
    use crate::units::combat::Health;

    #[test]
    fn six_arks_in_ten_raise_one_three_raise_three_and_one_raises_five() {
        let balance = ArkBalance::default();
        let mut rng = GameRng::seeded(5);
        let mut counts = [0; 6];
        for _ in 0..10_000 {
            counts[draw_size(&balance, &mut rng)] += 1;
        }
        for (size, expected) in [(1, 6_000), (3, 3_000), (5, 1_000)] {
            let gap = i32::abs(counts[size] - expected);
            assert!(gap < 250, "{size}: {}", counts[size]);
        }
    }

    fn kingdom_of(kinds: &[(ConstructionKind, u8)]) -> Board {
        let mut board = Board::new(STARTING_SIZE);
        let lots: Vec<Lot> = board.lots().collect();
        for (lot, (kind, level)) in lots.into_iter().zip(kinds) {
            board.place(lot, Construction::at_level(*kind, *level));
        }
        board
    }

    #[test]
    fn the_draw_never_repeats_a_construction() {
        let board = kingdom_of(&[(ConstructionKind::Market, 1); 9]);
        let mut rng = GameRng::seeded(7);
        for _ in 0..50 {
            let mut drawn = draw_lots(raisable_lots(&board), 5, &mut rng);
            assert_eq!(drawn.len(), 5);
            drawn.sort();
            drawn.dedup();
            assert_eq!(drawn.len(), 5);
        }
        let few = kingdom_of(&[(ConstructionKind::Tower, 2), (ConstructionKind::House, 1)]);
        assert_eq!(draw_lots(raisable_lots(&few), 5, &mut rng).len(), 2);
    }

    #[test]
    fn only_a_full_house_stays_out_of_the_ark() {
        let board = kingdom_of(&[
            (ConstructionKind::House, 3),
            (ConstructionKind::House, 2),
            (ConstructionKind::Market, 9),
            (ConstructionKind::Tower, 3),
        ]);
        let full = board.lots().next().unwrap();
        let raisable = raisable_lots(&board);
        assert_eq!(raisable.len(), 3);
        assert!(!raisable.contains(&full));
    }

    fn pending(sim: &Sim) -> Option<PendingDecision> {
        pending_decision(sim.world())
    }

    fn with_ark_of(size: usize, board: Board) -> Sim {
        let mut sim = planning_on(6);
        sim.world_mut().resource_mut::<Balance>().ark.sizes = vec![(size, 1.0)];
        *sim.world_mut().resource_mut::<Board>() = board;
        sim.world_mut().insert_resource(Ark::Sealed);
        sim.step();
        sim.step();
        sim
    }

    fn gifts(sim: &Sim) -> Vec<Lot> {
        let ark = sim.resource::<Ark>();
        ark.gifts().iter().map(|gift| gift.lot).collect()
    }

    fn levels(sim: &Sim) -> Vec<u8> {
        let board = sim.resource::<Board>();
        board
            .constructions()
            .map(|(_, construction)| construction.level)
            .collect()
    }

    #[test]
    fn beating_the_elite_opens_the_decree_and_then_the_ark() {
        let mut sim = planning_on(5);
        *sim.world_mut().resource_mut::<Board>() = kingdom_of(&[(ConstructionKind::Market, 1)]);
        sim.hold_the_line();
        start_battle(&mut sim);
        win_battle(&mut sim);
        next_planning(&mut sim);
        assert_eq!(pending(&sim), Some(PendingDecision::Decree));
        assert_eq!(sim.resource::<Ark>(), Ark::Sealed);
        send(&mut sim, ConfirmArk);
        assert_eq!(sim.resource::<Ark>(), Ark::Sealed);
        send(&mut sim, ChooseDecree { option: 0 });
        assert_eq!(pending(&sim), Some(PendingDecision::Ark));
        assert!(!gifts(&sim).is_empty());
        send(&mut sim, ConfirmArk);
        assert_ne!(pending(&sim), Some(PendingDecision::Ark));
    }

    #[test]
    fn without_decrees_the_elite_pays_a_rare_card_and_the_ark_opens_at_once() {
        let mut sim = planning_on(5);
        sim.world_mut().resource_mut::<RunLoadout>().trial = Some(Trial::Lawless);
        *sim.world_mut().resource_mut::<Board>() = kingdom_of(&[(ConstructionKind::Market, 1)]);
        sim.hold_the_line();
        start_battle(&mut sim);
        win_battle(&mut sim);
        next_planning(&mut sim);
        assert!(!sim.resource::<DecreeChoice>().pending());
        assert_eq!(pending(&sim), Some(PendingDecision::Ark));
        assert!(!gifts(&sim).is_empty());
        let rare = |card: crate::cards::seals::Card| card.id.def().rarity == Rarity::Rare;
        assert!(sim.resource::<Hand>().cards().any(rare));
    }

    #[test]
    fn a_level_of_the_ark_can_burn_in_the_next_spoils_without_reopening_a_choice() {
        let mut board = Board::new(STARTING_SIZE);
        let lot = Lot::new(1, 1);
        board.place(
            lot,
            Construction {
                level: 4,
                ..Construction::specialized(ConstructionKind::Archery, Specialization::FireArrows)
            },
        );
        let mut sim = with_ark_of(1, board);
        send(&mut sim, ConfirmArk);
        assert_eq!(pending(&sim), Some(PendingDecision::Doctrine));
        send(
            &mut sim,
            ChooseDoctrine {
                lot,
                doctrine: Doctrine::Ember,
            },
        );
        assert_eq!(pending(&sim), None);
        for expected in [4, 5] {
            let mut board = sim.world_mut().resource_mut::<Board>();
            if expected == 4 {
                assert_eq!(scorch(&mut board, 1).map(|burnt| burnt.lot), Some(lot));
            } else {
                raise_on_board(&mut board, lot, 1, &mut GameRng::seeded(1));
            }
            sim.step();
            assert_eq!(levels(&sim), [expected]);
            assert_eq!(pending(&sim), None);
            let kept = sim.resource::<Board>().construction(lot).unwrap();
            assert_eq!(kept.doctrine, Some(Doctrine::Ember));
        }
    }

    #[test]
    fn a_leak_against_the_elite_gives_neither() {
        let mut sim = planning_on(5);
        start_battle(&mut sim);
        assert!(sim.run_until(60.0, |sim| phase(sim) == RunPhase::Spoils));
        assert!(sim.resource::<RoundState>().last_leak > 0.0);
        next_planning(&mut sim);
        assert_eq!(sim.resource::<Ark>(), Ark::Absent);
        assert!(!sim.resource::<DecreeChoice>().pending());
    }

    fn after_the_boss_of(day: u32, bosses: BossHistory) -> Sim {
        let mut sim = Sim::new();
        sim.spawn_castle();
        *sim.world_mut().resource_mut::<Board>() = kingdom_of(&[(ConstructionKind::Market, 1)]);
        sim.world_mut().insert_resource(bosses);
        sim.world_mut().resource_mut::<RoundState>().round = day;
        sim.start_rounds();
        sim.hold_the_line();
        start_battle(&mut sim);
        assert!(sim.run_until(20.0, |sim| {
            let boss = sim
                .world_mut()
                .query::<(Entity, &WaveEnemy)>()
                .iter(sim.world())
                .find(|(_, enemy)| enemy.spec.is_boss())
                .map(|(boss, _)| boss);
            if let Some(boss) = boss {
                sim.edit::<Health>(boss, |health| health.current = 0.0);
            }
            phase(sim) != RunPhase::Battle
        }));
        if phase(&sim) == RunPhase::Victory {
            send(&mut sim, KeepReigning);
        }
        assert_eq!(phase(&sim), RunPhase::Spoils);
        next_planning(&mut sim);
        send(&mut sim, ChooseTrait { option: 0 });
        assert_eq!(pending(&sim), Some(PendingDecision::Decree));
        send(&mut sim, ChooseDecree { option: 0 });
        sim
    }

    fn reigning() -> BossHistory {
        let mut bosses = BossHistory::default();
        bosses.record_fall(15);
        bosses
    }

    #[test]
    fn the_first_boss_gives_no_ark_and_the_bosses_of_the_reign_do_even_in_a_rematch() {
        let first = after_the_boss_of(15, BossHistory::default());
        assert_eq!(first.resource::<Ark>(), Ark::Absent);
        let wounded = BossHistory {
            survivor: Some(Health::full(500.0)),
            current: Some(Boss::Guardian),
            ..reigning()
        };
        for (day, bosses) in [(20, reigning()), (21, wounded)] {
            let sim = after_the_boss_of(day, bosses);
            assert_eq!(gifts(&sim).len(), 1, "dia {day}");
        }
    }

    #[test]
    fn the_fifth_level_opens_the_doctrine() {
        let archery = Construction {
            level: 4,
            ..Construction::specialized(ConstructionKind::Archery, Specialization::FireArrows)
        };
        let mut board = Board::new(STARTING_SIZE);
        board.place(Lot::new(1, 1), archery);
        let mut sim = with_ark_of(1, board);
        send(&mut sim, ConfirmArk);
        assert_eq!(levels(&sim), [5]);
        assert_eq!(pending(&sim), Some(PendingDecision::Doctrine));
    }

    #[test]
    fn the_free_level_reaching_the_eighth_announces_the_apex() {
        let archery = Construction {
            level: 7,
            doctrine: Some(Doctrine::Ember),
            ..Construction::specialized(ConstructionKind::Archery, Specialization::FireArrows)
        };
        let mut board = Board::new(STARTING_SIZE);
        board.place(Lot::new(1, 1), archery);
        let mut sim = with_ark_of(1, board);
        let mut reached = sim.world().resource::<Messages<ApexReached>>().get_cursor();
        send(&mut sim, ConfirmArk);
        let messages = sim.world().resource::<Messages<ApexReached>>();
        assert_eq!(reached.read(messages).count(), 1);
    }

    #[test]
    fn a_refused_level_leaves_the_construction_as_it_was() {
        let board = kingdom_of(&[(ConstructionKind::Market, 1); 3]);
        let mut sim = with_ark_of(3, board);
        let refused = gifts(&sim)[0];
        send(&mut sim, ToggleGift { lot: refused });
        send(&mut sim, ToggleGift { lot: refused });
        send(&mut sim, ToggleGift { lot: refused });
        send(&mut sim, ConfirmArk);
        let raised = sim.resource::<Board>();
        for (lot, construction) in raised.constructions() {
            assert_eq!(construction.level, if lot == refused { 1 } else { 2 });
        }
    }

    #[test]
    fn every_level_can_be_refused() {
        let mut sim = with_ark_of(3, kingdom_of(&[(ConstructionKind::Market, 4); 3]));
        for lot in gifts(&sim) {
            send(&mut sim, ToggleGift { lot });
        }
        send(&mut sim, ConfirmArk);
        assert_eq!(levels(&sim), [4, 4, 4]);
        assert_eq!(pending(&sim), None);
    }

    #[test]
    fn with_fewer_constructions_than_drawn_each_one_goes_up_once() {
        let mut sim = with_ark_of(5, kingdom_of(&[(ConstructionKind::Market, 1); 2]));
        send(&mut sim, ConfirmArk);
        assert_eq!(levels(&sim), [2, 2]);
    }

    #[test]
    fn an_ark_without_anyone_to_raise_solves_itself() {
        let sim = with_ark_of(5, kingdom_of(&[(ConstructionKind::House, 3)]));
        assert_eq!(sim.resource::<Ark>(), Ark::Absent);
        assert_eq!(pending(&sim), None);
    }

    #[test]
    fn the_planning_waits_for_the_ark_and_the_draw_does_not_change() {
        let mut sim = with_ark_of(1, kingdom_of(&[(ConstructionKind::Market, 1); 4]));
        let before = gifts(&sim);
        let gold = 10_000;
        sim.world_mut().resource_mut::<Treasury>().gold = gold;
        sim.world_mut()
            .insert_resource(Hand::dealt(vec![CardId::GoldChest]));
        send(
            &mut sim,
            PlayCard {
                slot_in_hand: 0,
                lot: None,
            },
        );
        send(&mut sim, RerollHand);
        send(&mut sim, StartBattle);
        sim.set_paused(true);
        sim.run_secs(1.0);
        sim.set_paused(false);
        sim.run_secs(1.0);
        assert_eq!(phase(&sim), RunPhase::Planning);
        assert_eq!(sim.resource::<Treasury>().gold, gold);
        assert_eq!(sim.resource::<Hand>().rerolls, 0);
        assert_eq!(sim.resource::<Works>(), Works::default());
        assert_eq!(gifts(&sim), before);
    }

    #[test]
    fn a_demolition_does_not_pay_for_the_level_of_the_ark() {
        let mut sim = with_ark_of(1, kingdom_of(&[(ConstructionKind::Market, 4)]));
        let lot = gifts(&sim)[0];
        sim.world_mut().resource_mut::<Board>().pay(lot, 40);
        send(&mut sim, ConfirmArk);
        assert_eq!(levels(&sim), [5]);
        let before = sim.resource::<Treasury>().gold;
        send(&mut sim, Demolish { lot });
        assert!(levels(&sim).is_empty());
        assert_eq!(sim.resource::<Treasury>().gold - before, 20);
    }

    #[test]
    fn a_rooted_building_takes_the_level_and_keeps_its_seal() {
        let mut board = kingdom_of(&[(ConstructionKind::Market, 1); 2]);
        let lots: Vec<Lot> = board.constructions().map(|(lot, _)| lot).collect();
        board.grant_seal(lots[0], Some(Seal::Rooted));
        board.grant_seal(lots[1], Some(Seal::Twin));
        let mut sim = with_ark_of(3, board);
        send(&mut sim, ConfirmArk);
        assert_eq!(levels(&sim), [2, 2]);
        let board = sim.resource::<Board>();
        assert_eq!(board.seal(lots[0]), Some(Seal::Rooted));
        assert_eq!(board.seal(lots[1]), Some(Seal::Twin));
    }

    #[test]
    fn refusing_the_level_of_a_first_level_barracks_keeps_the_militia() {
        for (refuses, factor) in [(true, 2.0), (false, 1.0)] {
            let mut sim = with_ark_of(1, kingdom_of(&[(ConstructionKind::Barracks, 1)]));
            let decrees = Decrees::with(&[Decree::Militia]);
            sim.world_mut().insert_resource(decrees.clone());
            let lot = gifts(&sim)[0];
            if refuses {
                send(&mut sim, ToggleGift { lot });
            }
            send(&mut sim, ConfirmArk);
            let board = sim.resource::<Board>();
            let balance = Balance::default().cards.faction_decrees;
            let militia = militia_multipliers(&board, lot, &decrees, &balance);
            assert_eq!(militia.damage, factor);
        }
    }

    #[test]
    fn with_an_audience_the_ark_waits_for_its_turn_in_the_whole_queue() {
        use PendingDecision as Next;
        let archery = Construction {
            level: 4,
            ..Construction::specialized(ConstructionKind::Archery, Specialization::FireArrows)
        };
        let mut board = Board::new(STARTING_SIZE);
        board.place(Lot::new(1, 1), archery);
        let mut sim = planning_on(6);
        let world = sim.world_mut();
        world.resource_mut::<Balance>().ark.sizes = vec![(1, 1.0)];
        *world.resource_mut::<Board>() = board;
        world.insert_resource(Ark::Sealed);
        world.insert_resource(DecreeChoice::offering([
            Decree::Fury,
            Decree::Usury,
            Decree::Aegis,
        ]));
        world.insert_resource(TraitChoice::offering([
            WaveTrait::Swift,
            WaveTrait::Armored,
        ]));
        world.insert_resource(crate::rounds::audience::Audience {
            visit: Some(Visit {
                visitor: Visitor::Merchant,
                offers: Vec::new(),
            }),
        });
        let reroll_is_held = |sim: &mut Sim| {
            sim.world_mut().resource_mut::<Treasury>().gold = 1_000;
            send(sim, RerollHand);
            sim.resource::<Hand>().rerolls == 0
        };
        assert_eq!(pending(&sim), Some(Next::Audience));
        assert!(reroll_is_held(&mut sim));
        send(&mut sim, AnswerAudience::Refuse);
        assert_eq!(pending(&sim), Some(Next::Trait));
        assert!(reroll_is_held(&mut sim));
        send(&mut sim, ChooseTrait { option: 0 });
        assert_eq!(pending(&sim), Some(Next::Decree));
        assert!(reroll_is_held(&mut sim));
        send(&mut sim, ChooseDecree { option: 0 });
        assert_eq!(pending(&sim), Some(Next::Ark));
        assert!(reroll_is_held(&mut sim));
        send(&mut sim, ConfirmArk);
        assert_eq!(pending(&sim), Some(Next::Doctrine));
        assert!(!reroll_is_held(&mut sim));
        send(&mut sim, StartBattle);
        assert_eq!(phase(&sim), RunPhase::Planning);
    }

    #[test]
    fn a_new_run_starts_without_an_ark() {
        let mut sim = with_ark_of(1, kingdom_of(&[(ConstructionKind::Market, 1)]));
        send(&mut sim, RestartRun);
        assert_eq!(sim.resource::<Ark>(), Ark::Absent);
    }
}
