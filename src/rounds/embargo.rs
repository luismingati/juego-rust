use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::board::stance::{flank_fights, has_duplicates};
use crate::board::{Board, ConstructionKind};
use crate::cards::Kingdom;
use crate::cards::decrees::Decrees;
use crate::cards::effects::PlayerCards;
use crate::cards::run_rules::run_rules;
use crate::core::balance::Balance;
use crate::core::rng::GameRng;
use crate::meta::loadout::RunLoadout;
use crate::rounds::calendar::{BossHistory, CalendarDay, calendar};
use crate::rounds::enemy_choice::deliver_reward;
use crate::rounds::fasting::can_heal;
use crate::rounds::second_dawn::SecondDawn;
use crate::rounds::waves::{WaveBalance, WaveKind};
use crate::rounds::{RoundState, RunPhase};

pub struct EmbargoPlugin;

impl Plugin for EmbargoPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Embargoes>()
            .add_systems(
                OnEnter(RunPhase::Planning),
                announce_embargo.after(deliver_reward),
            )
            .add_systems(OnExit(RunPhase::Battle), lift_embargo);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Embargo {
    ClosedFlank,
    Silence,
    OneOfEach,
    MuteTowers,
    Fasting,
    ClosedGates,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EmbargoBalance {
    pub duplicate_strength: f32,
}

impl Default for EmbargoBalance {
    fn default() -> Self {
        Self {
            duplicate_strength: 0.5,
        }
    }
}

impl Embargo {
    pub const ALL: [Self; 6] = [
        Self::ClosedFlank,
        Self::Silence,
        Self::OneOfEach,
        Self::MuteTowers,
        Self::Fasting,
        Self::ClosedGates,
    ];

    pub const ENABLED: [Self; 6] = [
        Self::ClosedFlank,
        Self::Silence,
        Self::OneOfEach,
        Self::MuteTowers,
        Self::Fasting,
        Self::ClosedGates,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::ClosedFlank => "Flanco fechado",
            Self::Silence => "Silêncio",
            Self::OneOfEach => "Um de cada",
            Self::MuteTowers => "Torres mudas",
            Self::Fasting => "Jejum",
            Self::ClosedGates => "Portões fechados",
        }
    }

    pub fn rule(self) -> &'static str {
        match self {
            Self::ClosedFlank => "A coluna leste do Tabuleiro não luta nem atira",
            Self::Silence => "Nenhum Poder pode ser usado",
            Self::OneOfEach => "As repetidas, menos a de maior nível: metade da vida e do dano",
            Self::MuteTowers => "As Torres não atiram",
            Self::Fasting => "Nenhuma cura funciona, nem gera Escudo",
            Self::ClosedGates => "Nenhuma carta pode ser jogada, nem da Reserva",
        }
    }

    pub fn icon_path(self) -> &'static str {
        match self {
            Self::ClosedFlank => "tiny_swords/UI Elements/UI Elements/Icons/Icon_08.png",
            Self::Silence => "tiny_swords/UI Elements/UI Elements/Icons/Icon_12.png",
            Self::OneOfEach => "tiny_swords/UI Elements/UI Elements/Icons/Icon_11.png",
            Self::MuteTowers => "tiny_swords/UI Elements/UI Elements/Icons/Icon_01.png",
            Self::Fasting => "tiny_swords/UI Elements/UI Elements/Icons/Icon_04.png",
            Self::ClosedGates => "tiny_swords/UI Elements/UI Elements/Icons/Icon_09.png",
        }
    }

    pub fn reaches(self, kingdom: &Kingdom) -> bool {
        match self {
            Self::ClosedFlank => flank_fights(kingdom.board),
            Self::MuteTowers => kingdom.board.count(ConstructionKind::Tower) > 0,
            Self::Silence => !kingdom.collection.powers().is_empty(),
            Self::ClosedGates => true,
            Self::OneOfEach => has_duplicates(kingdom.board),
            Self::Fasting => can_heal(kingdom),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EmbargoNotice {
    pub embargo: Embargo,
    pub day: u32,
}

impl EmbargoNotice {
    pub fn title(self, round: u32) -> String {
        let when = if self.day <= round {
            "de hoje".to_string()
        } else {
            format!("no dia {}", self.day)
        };
        format!("Embargo {when}: {}", self.embargo.name())
    }
}

#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct Embargoes {
    pub notice: Option<EmbargoNotice>,
    past: Vec<Embargo>,
}

impl Embargoes {
    pub fn announced(embargo: Embargo, day: u32) -> Self {
        Self {
            notice: Some(EmbargoNotice { embargo, day }),
            past: vec![embargo],
        }
    }

    pub fn on(&self, round: u32) -> Option<Embargo> {
        self.notice
            .filter(|notice| notice.day == round)
            .map(|notice| notice.embargo)
    }

    pub fn reschedule(&mut self, day: u32) {
        if let Some(notice) = &mut self.notice {
            notice.day = day;
        }
    }

    fn draw(&mut self, possible: &[Embargo], rng: &mut GameRng) -> Option<Embargo> {
        let unseen: Vec<Embargo> = possible
            .iter()
            .copied()
            .filter(|embargo| !self.past.contains(embargo))
            .collect();
        let pool = if unseen.is_empty() {
            self.past.retain(|embargo| !possible.contains(embargo));
            possible
        } else {
            &unseen
        };
        let drawn = *pool.get(rng.below(pool.len()))?;
        self.past.push(drawn);
        Some(drawn)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MarkedDay {
    pub day: u32,
    pub notice_rounds: u32,
}

impl MarkedDay {
    pub fn is_announced_on(self, round: u32) -> bool {
        self.day - round <= self.notice_rounds
    }
}

pub fn next_marked_day(
    today: impl Into<CalendarDay>,
    bosses: &BossHistory,
    balance: &WaveBalance,
) -> Option<MarkedDay> {
    let today = today.into();
    let horizon = today.position + balance.boss_interval + balance.boss_rest_rounds;
    (today.position..=horizon).find_map(|position| {
        let notice_rounds = match calendar(position, bosses, balance).kind {
            WaveKind::Elite => balance.elite_notice_rounds,
            WaveKind::Boss if bosses.won() => balance.boss_notice_rounds,
            _ => return None,
        };
        Some(MarkedDay {
            day: today.round_of(position),
            notice_rounds,
        })
    })
}

pub fn possible_embargoes(kingdom: &Kingdom) -> Vec<Embargo> {
    Embargo::ENABLED
        .into_iter()
        .filter(|embargo| embargo.reaches(kingdom))
        .collect()
}

#[derive(SystemParam)]
pub struct TodaysEmbargo<'w> {
    embargoes: Res<'w, Embargoes>,
    round: Res<'w, RoundState>,
}

impl TodaysEmbargo<'_> {
    pub fn get(&self) -> Option<Embargo> {
        self.embargoes.on(self.round.round)
    }

    pub fn is(&self, embargo: Embargo) -> bool {
        self.get() == Some(embargo)
    }

    pub fn is_changed(&self) -> bool {
        self.embargoes.is_changed()
    }
}

fn announce_embargo(
    balance: Res<Balance>,
    round: Res<RoundState>,
    bosses: Res<BossHistory>,
    board: Res<Board>,
    cards: Res<PlayerCards>,
    decrees: Res<Decrees>,
    loadout: Res<RunLoadout>,
    mut embargoes: ResMut<Embargoes>,
    mut rng: ResMut<GameRng>,
) {
    let Some(marked) = next_marked_day(round.today(), &bosses, &balance.waves) else {
        return;
    };
    embargoes.reschedule(marked.day);
    if embargoes.notice.is_some() || !marked.is_announced_on(round.round) {
        return;
    }
    let possible = possible_embargoes(&Kingdom {
        board: &board,
        collection: &cards.collection,
        decrees: &decrees,
        castle_wounded: false,
        rules: run_rules(&loadout, &balance),
        dawn: SecondDawn::default(),
    });
    embargoes.notice = embargoes
        .draw(&possible, &mut rng)
        .map(|embargo| EmbargoNotice {
            embargo,
            day: marked.day,
        });
}

fn lift_embargo(round: Res<RoundState>, mut embargoes: ResMut<Embargoes>) {
    if embargoes.on(round.round).is_some() {
        embargoes.notice = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::{Construction, Lot};
    use crate::cards::run_rules::RunRules;
    use crate::cards::{CardCollection, CardId};
    use crate::units::combat::Health;

    fn waves() -> WaveBalance {
        WaveBalance::default()
    }

    fn marked(round: u32, bosses: &BossHistory) -> Option<u32> {
        next_marked_day(round, bosses, &waves()).map(|marked| marked.day)
    }

    fn announced(round: u32, bosses: &BossHistory) -> Option<u32> {
        next_marked_day(round, bosses, &waves())
            .filter(|marked| marked.is_announced_on(round))
            .map(|marked| marked.day)
    }

    #[test]
    fn the_elites_are_marked_two_days_before_and_the_first_boss_never() {
        let bosses = BossHistory::default();
        let notices: Vec<Option<u32>> = (1..=15).map(|round| announced(round, &bosses)).collect();
        let mut expected = vec![None; 15];
        expected[2..5].fill(Some(5));
        expected[7..10].fill(Some(10));
        assert_eq!(notices, expected);
        assert_eq!(marked(11, &bosses), None);
    }

    #[test]
    fn a_reign_boss_is_marked_with_its_notice_and_a_rematch_is_not() {
        let mut bosses = BossHistory::default();
        bosses.record_fall(15);
        assert_eq!(announced(16, &bosses), None);
        for round in 17..=20 {
            assert_eq!(announced(round, &bosses), Some(20), "rodada {round}");
        }
        bosses.survivor = Some(Health::full(500.0));
        assert_eq!(marked(21, &bosses), None);
    }

    #[test]
    fn the_calendar_of_the_run_sets_the_day() {
        let moved = WaveBalance {
            elite_rounds: vec![7],
            elite_notice_rounds: 3,
            ..waves()
        };
        let day = next_marked_day(4, &BossHistory::default(), &moved).unwrap();
        assert_eq!(day.day, 7);
        assert!(day.is_announced_on(4) && !day.is_announced_on(3));
    }

    #[test]
    fn a_late_calendar_moves_the_day_and_the_notice() {
        let bosses = BossHistory::default();
        let day = |round, position, postponed| CalendarDay {
            round,
            position,
            postponed,
        };
        let marked = |today| next_marked_day(today, &bosses, &waves()).unwrap();
        for days in 1..=2 {
            let today = day(4, 4, days);
            assert_eq!(marked(today).day, 5 + days);
            let early = day(2 + days, 2, 0);
            assert_eq!(marked(early).day, 5 + days);
            assert!(!marked(early).is_announced_on(early.round));
        }
    }

    fn possible(board: &Board, powers: &[CardId]) -> Vec<Embargo> {
        let mut collection = CardCollection::default();
        for power in powers {
            collection.take_power(*power, powers.len());
        }
        possible_embargoes(&Kingdom {
            board,
            collection: &collection,
            decrees: &Decrees::default(),
            castle_wounded: false,
            rules: RunRules::STANDARD,
            dawn: SecondDawn::default(),
        })
    }

    #[test]
    fn closed_gates_always_reach_the_player() {
        let board = Board::new(crate::board::STARTING_SIZE);
        assert_eq!(possible(&board, &[]), [Embargo::ClosedGates]);
    }

    #[test]
    fn a_closed_flank_reaches_the_fighters_of_the_east_column() {
        let mut board = Board::starting();
        let east = Lot::new(2, 0);
        let reaches = |board: &Board| possible(board, &[]).contains(&Embargo::ClosedFlank);
        assert!(!reaches(&board));
        board.place(east, Construction::new(ConstructionKind::Market));
        assert!(!reaches(&board));
        for kind in [ConstructionKind::Monastery, ConstructionKind::Tower] {
            board.place(east, Construction::new(kind));
            assert!(reaches(&board), "{kind:?}");
        }
    }

    #[test]
    fn mute_towers_reach_who_has_a_tower() {
        let mut board = Board::starting();
        assert!(!possible(&board, &[]).contains(&Embargo::MuteTowers));
        board.place(Lot::new(0, 0), Construction::new(ConstructionKind::Tower));
        assert!(possible(&board, &[]).contains(&Embargo::MuteTowers));
    }

    #[test]
    fn one_of_each_reaches_who_repeats_a_construction_that_fights() {
        let mut board = Board::starting();
        let reaches = |board: &Board| possible(board, &[]).contains(&Embargo::OneOfEach);
        for (y, kind) in (0..).zip([ConstructionKind::Market, ConstructionKind::House]) {
            for x in 0..2 {
                board.place(Lot::new(x, y), Construction::new(kind));
            }
        }
        assert!(!reaches(&board));
        for x in 0..2 {
            let tower = Construction::new(ConstructionKind::Tower);
            board.place(Lot::new(x, 2), tower);
        }
        assert!(reaches(&board));
    }

    #[test]
    fn silence_only_reaches_who_has_a_power() {
        let board = Board::starting();
        assert!(!possible(&board, &[]).contains(&Embargo::Silence));
        assert!(possible(&board, &[CardId::WarCry]).contains(&Embargo::Silence));
    }

    #[test]
    fn no_embargo_repeats_until_all_the_possible_ones_have_come() {
        for seed in 0..30 {
            let mut rng = GameRng::seeded(seed);
            let mut embargoes = Embargoes::default();
            for _ in 0..3 {
                let mut cycle: Vec<Embargo> = (0..Embargo::ALL.len())
                    .filter_map(|_| embargoes.draw(&Embargo::ALL, &mut rng))
                    .collect();
                cycle.sort_by_key(|embargo| *embargo as u8);
                assert_eq!(cycle, Embargo::ALL);
            }
        }
    }

    #[test]
    fn only_the_embargoes_possible_that_day_come_back() {
        let mut rng = GameRng::seeded(1);
        let mut embargoes = Embargoes::default();
        let few = [Embargo::ClosedGates, Embargo::Silence];
        embargoes.draw(&[Embargo::MuteTowers], &mut rng);
        embargoes.draw(&few, &mut rng);
        embargoes.draw(&few, &mut rng);
        let third = embargoes.draw(&few, &mut rng).unwrap();
        assert!(few.contains(&third));
        let fresh = [third, Embargo::MuteTowers, Embargo::Fasting];
        assert_eq!(embargoes.draw(&fresh, &mut rng), Some(Embargo::Fasting));
        assert_eq!(embargoes.draw(&[], &mut rng), None);
    }

    #[test]
    fn the_notice_says_the_day_until_it_comes() {
        let notice = EmbargoNotice {
            embargo: Embargo::ClosedGates,
            day: 5,
        };
        assert_eq!(notice.title(3), "Embargo no dia 5: Portões fechados");
        assert_eq!(notice.title(5), "Embargo de hoje: Portões fechados");
    }

    #[test]
    fn every_embargo_has_its_own_name_rule_and_icon() {
        for (index, embargo) in Embargo::ALL.into_iter().enumerate() {
            assert!(!embargo.rule().is_empty());
            for other in &Embargo::ALL[index + 1..] {
                assert_ne!(embargo.name(), other.name());
                assert_ne!(embargo.icon_path(), other.icon_path());
            }
        }
    }

    mod run {
        use super::*;
        use crate::board::demolition::Demolish;
        use crate::board::raising::RaiseConstruction;
        use crate::cards::decrees::Decree;
        use crate::cards::hand::{Hand, PlayCard, RerollHand};
        use crate::cards::powers::ReplacePower;
        use crate::cards::pyre::BurnPair;
        use crate::cards::reserve::{
            CardSource, PlayReserved, ReplacePowerWithReserved, Reserve, StashCard,
        };
        use crate::cards::royal_copy::CopyDecree;
        use crate::cards::seals::{Card, Seal};
        use crate::core::sim::Sim;
        use crate::economy::Treasury;
        use crate::rounds::WaveSchedule;
        use crate::rounds::bosses::Boss;
        use crate::rounds::embargo_drill::{
            impose, next_planning, notice, pass_the_day, planning_on, send, start_battle,
            win_battle,
        };
        use crate::rounds::restart::RestartRun;

        const GOLD: u32 = 10_000;
        const EMPTY: Lot = Lot::new(0, 0);

        #[test]
        fn the_embargo_of_day_5_comes_on_day_3_and_lasts_until_its_battle_ends() {
            let mut sim = planning_on(2);
            assert_eq!(notice(&sim), None);
            pass_the_day(&mut sim);
            let announced = notice(&sim).expect("o aviso do dia 3");
            assert_eq!(announced.day, 5);
            for _ in 0..2 {
                *sim.world_mut().resource_mut::<Board>() = Board::starting();
                pass_the_day(&mut sim);
                assert_eq!(notice(&sim), Some(announced));
            }
            start_battle(&mut sim);
            assert_eq!(notice(&sim), Some(announced));
            win_battle(&mut sim);
            assert_eq!(notice(&sim), None);
            next_planning(&mut sim);
            assert_eq!(notice(&sim), None);
        }

        fn dawn_on(sim: &mut Sim, seal: Option<Seal>) {
            let card = Card {
                id: CardId::SecondDawn,
                seal,
            };
            let world = sim.world_mut();
            world.resource_mut::<Treasury>().gold = GOLD;
            world.insert_resource(Hand::dealt(vec![card]));
            send(
                sim,
                PlayCard {
                    slot_in_hand: 0,
                    lot: None,
                },
            );
            assert_eq!(sim.resource::<Hand>().cards().count(), 0);
        }

        #[test]
        fn a_second_dawn_after_the_notice_keeps_the_embargo_and_moves_its_day() {
            for (seal, elite) in [(None, 11), (Some(Seal::Twin), 12)] {
                let mut sim = planning_on(8);
                let announced = notice(&sim).expect("o aviso do dia 8");
                dawn_on(&mut sim, seal);
                let moved = EmbargoNotice {
                    day: elite,
                    ..announced
                };
                assert_eq!(notice(&sim), Some(moved));
                for _ in 8..elite {
                    *sim.world_mut().resource_mut::<Board>() = Board::starting();
                    pass_the_day(&mut sim);
                    assert_eq!(notice(&sim), Some(moved));
                }
                let plan = sim.resource::<WaveSchedule>().plan.unwrap();
                assert_eq!(plan.calendar.kind, WaveKind::Elite);
                start_battle(&mut sim);
                win_battle(&mut sim);
                assert_eq!(notice(&sim), None);
            }
        }

        #[test]
        fn a_second_dawn_before_the_notice_delays_it_too() {
            for (seal, days) in [(None, 1), (Some(Seal::Twin), 2)] {
                let mut sim = planning_on(7);
                dawn_on(&mut sim, seal);
                for _ in 0..days {
                    *sim.world_mut().resource_mut::<Board>() = Board::starting();
                    pass_the_day(&mut sim);
                    assert_eq!(notice(&sim), None);
                }
                *sim.world_mut().resource_mut::<Board>() = Board::starting();
                pass_the_day(&mut sim);
                assert_eq!(notice(&sim).map(|notice| notice.day), Some(10 + days));
            }
        }

        #[test]
        fn the_embargo_of_day_10_comes_on_day_8() {
            let mut sim = planning_on(7);
            assert_eq!(notice(&sim), None);
            pass_the_day(&mut sim);
            assert_eq!(notice(&sim).map(|notice| notice.day), Some(10));
        }

        fn reign_planning(fall: u32, round: u32, survivor: Option<Health>) -> Sim {
            let mut sim = Sim::new();
            sim.spawn_castle();
            let mut bosses = BossHistory::default();
            bosses.record_fall(fall);
            bosses.current = survivor.map(|_| Boss::Guardian);
            bosses.survivor = survivor;
            sim.world_mut().insert_resource(bosses);
            sim.world_mut().resource_mut::<RoundState>().round = round;
            sim.start_rounds();
            sim
        }

        #[test]
        fn the_reign_boss_brings_one_with_its_notice_but_not_the_first_nor_a_rematch() {
            for day in [12, 15] {
                assert_eq!(notice(&planning_on(day)), None);
            }
            assert_eq!(notice(&reign_planning(15, 16, None)), None);
            let sim = reign_planning(15, 17, None);
            assert_eq!(notice(&sim).map(|notice| notice.day), Some(20));
            assert!(sim.resource::<BossHistory>().current.is_some());
            let rematch = reign_planning(15, 21, Some(Health::full(500.0)));
            assert_eq!(notice(&rematch), None);
        }

        #[test]
        fn a_new_run_forgets_the_embargo_and_the_past_ones() {
            let mut sim = planning_on(3);
            assert_ne!(sim.resource::<Embargoes>(), Embargoes::default());
            sim.world_mut().write_message(RestartRun);
            sim.step();
            assert_eq!(sim.resource::<Embargoes>(), Embargoes::default());
        }

        fn gold(sim: &Sim) -> u32 {
            sim.resource::<Treasury>().gold
        }

        fn closed_day(hand: &[CardId], reserved: Option<CardId>) -> Sim {
            let mut sim = planning_on(3);
            impose(&mut sim, Embargo::ClosedGates);
            stock(&mut sim, hand, reserved);
            sim
        }

        fn stock(sim: &mut Sim, hand: &[CardId], reserved: Option<CardId>) {
            let world = sim.world_mut();
            world.insert_resource(Hand::dealt(hand.to_vec()));
            world.insert_resource(Reserve::holding(&[reserved]));
            world.resource_mut::<Treasury>().gold = GOLD;
            world.insert_resource(Decrees::with(&[Decree::Fury]));
        }

        fn try_every_play(sim: &mut Sim) {
            let lot = Some(EMPTY);
            send(
                sim,
                PlayCard {
                    slot_in_hand: 0,
                    lot,
                },
            );
            send(
                sim,
                PlayCard {
                    slot_in_hand: 1,
                    lot: None,
                },
            );
            send(
                sim,
                CopyDecree {
                    source: CardSource::Hand(2),
                    decree: Decree::Fury,
                },
            );
            send(
                sim,
                ReplacePower {
                    slot_in_hand: 1,
                    discard: 0,
                },
            );
            send(
                sim,
                PlayReserved {
                    space: 0,
                    lot: Some(Lot::new(2, 0)),
                },
            );
            send(
                sim,
                ReplacePowerWithReserved {
                    space: 0,
                    discard: 0,
                },
            );
        }

        #[test]
        fn closed_gates_refuse_every_card_that_day_and_open_the_next() {
            let hand = [CardId::Tower, CardId::GoldChest, CardId::RoyalCopy];
            let mut sim = closed_day(&hand, Some(CardId::Archery));
            let board = sim.resource::<Board>();
            try_every_play(&mut sim);
            assert_eq!(gold(&sim), GOLD);
            assert_eq!(sim.resource::<Hand>(), Hand::dealt(hand.to_vec()));
            assert_eq!(
                sim.resource::<Reserve>().card(0),
                Some(CardId::Archery.into())
            );
            assert_eq!(sim.resource::<Board>(), board);

            pass_the_day(&mut sim);
            stock(&mut sim, &hand, Some(CardId::Archery));
            try_every_play(&mut sim);
            assert_eq!(sim.resource::<Hand>().cards().count(), 0);
            assert_eq!(sim.resource::<Reserve>().card(0), None);
            assert_eq!(sim.resource::<Decrees>().count(Decree::Fury), 2);
        }

        #[test]
        fn closed_gates_refuse_a_power_that_would_replace_another() {
            let mut sim = closed_day(&[CardId::Explosion], Some(CardId::Explosion));
            let powers = [
                CardId::ArrowRain,
                CardId::WarCry,
                CardId::DivineHeal,
                CardId::Wildfire,
            ];
            for power in powers {
                sim.world_mut()
                    .resource_mut::<PlayerCards>()
                    .collection
                    .take_power(power, powers.len());
            }
            let discard = 0;
            send(
                &mut sim,
                ReplacePower {
                    slot_in_hand: 0,
                    discard,
                },
            );
            send(&mut sim, ReplacePowerWithReserved { space: 0, discard });
            let collection = sim.resource::<PlayerCards>().collection;
            assert_eq!(collection.power_slot_of(CardId::Explosion), None);
            assert_eq!(gold(&sim), GOLD);
        }

        #[test]
        fn closed_gates_refuse_a_twin_pyre_burning_a_pair() {
            let mut sim = closed_day(&[CardId::Tower], None);
            let twin = Card::sealed(CardId::Pyre, Seal::Twin);
            sim.world_mut().insert_resource(Hand::dealt(vec![twin]));
            let lots = [Lot::new(0, 0), Lot::new(0, 1)];
            for lot in lots {
                sim.world_mut()
                    .resource_mut::<Board>()
                    .place(lot, Construction::new(ConstructionKind::Market));
            }
            let source = CardSource::Hand(0);
            send(&mut sim, BurnPair { source, lots });
            let board = sim.resource::<Board>();
            assert!(lots.iter().all(|lot| board.construction(*lot).is_some()));
            assert_eq!(gold(&sim), GOLD);
        }

        #[test]
        fn closed_gates_refuse_the_faction_cards() {
            let hand = [CardId::Militia, CardId::SecondDawn];
            let mut sim = closed_day(&hand, None);
            for slot_in_hand in 0..hand.len() {
                send(
                    &mut sim,
                    PlayCard {
                        slot_in_hand,
                        lot: None,
                    },
                );
            }
            assert_eq!(sim.resource::<Hand>(), Hand::dealt(hand.to_vec()));
            assert_eq!(gold(&sim), GOLD);
        }

        #[test]
        fn closed_gates_refuse_the_pyre_but_not_the_demolition_of_the_panel() {
            let mut sim = closed_day(&[CardId::Pyre], Some(CardId::Pyre));
            sim.world_mut()
                .resource_mut::<Board>()
                .place(EMPTY, Construction::new(ConstructionKind::Market));
            let lot = Some(EMPTY);
            send(
                &mut sim,
                PlayCard {
                    slot_in_hand: 0,
                    lot,
                },
            );
            send(&mut sim, PlayReserved { space: 0, lot });
            assert!(sim.resource::<Board>().construction(EMPTY).is_some());
            send(&mut sim, Demolish { lot: EMPTY });
            assert!(sim.resource::<Board>().construction(EMPTY).is_none());
        }

        #[test]
        fn closed_gates_leave_levels_the_reserve_and_the_reroll_free() {
            let mut sim = closed_day(&[CardId::Tower, CardId::Forge, CardId::Market], None);
            sim.world_mut()
                .resource_mut::<Board>()
                .place(EMPTY, Construction::at_level(ConstructionKind::Market, 3));
            send(&mut sim, RaiseConstruction { lot: EMPTY });
            assert_eq!(
                sim.resource::<Board>().construction(EMPTY).unwrap().level,
                4
            );
            send(
                &mut sim,
                StashCard {
                    slot_in_hand: 0,
                    space: 0,
                },
            );
            assert_eq!(
                sim.resource::<Reserve>().card(0),
                Some(CardId::Tower.into())
            );
            send(&mut sim, RerollHand);
            assert_eq!(sim.resource::<Hand>().rerolls, 1);
        }

        #[test]
        fn the_elite_day_wave_has_no_trait() {
            let sim = planning_on(5);
            let plan = sim.resource::<WaveSchedule>().plan.unwrap();
            assert_eq!(plan.calendar.kind, WaveKind::Elite);
            assert!(plan.traits.is_empty());
            assert_eq!(notice(&sim).map(|notice| notice.day), Some(5));
        }
    }
}
