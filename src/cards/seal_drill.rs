use bevy::prelude::*;

use crate::board::demolition::{Demolish, Demolitions};
use crate::board::influence::{UpgradeKind, upgrade_boost};
use crate::board::levels::{MoveConstruction, Specialization};
use crate::board::plans::tests::sketch;
use crate::board::plans::{PlanKind, formed_plans};
use crate::board::refinements::RefinementSlot;
use crate::board::squads::SquadMember;
use crate::board::terrain::{Terrain, coming_terrains};
use crate::board::{Board, Construction, ConstructionKind, Lot, MAX_CARD_LEVEL};
use crate::cards::decrees::{Decree, Decrees};
use crate::cards::effects::PlayerCards;
use crate::cards::fusions::Fusion;
use crate::cards::hand::{Hand, PlayCard};
use crate::cards::powers::ReplacePower;
use crate::cards::reserve::CardSource;
use crate::cards::reserve::{PlayReserved, Reserve};
use crate::cards::royal_copy::CopyDecree;
use crate::cards::royal_design::RaisePlan;
use crate::cards::seals::{Card, Seal};
use crate::cards::{CardId, card_price, seals::Landing};
use crate::core::balance::Balance;
use crate::core::sim::Sim;
use crate::economy::Treasury;
use crate::economy::bounty::RoundGold;
use crate::rounds::RunPhase;
use crate::rounds::battle_report::{BattleReport, report_lines};

const CENTER: Lot = Lot::new(1, 1);
const FREE: Lot = Lot::new(0, 0);
const RICH: u32 = 10_000;

fn planning() -> Sim {
    let mut sim = Sim::new_run();
    sim.step();
    set_gold(&mut sim, RICH);
    sim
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

fn play(sim: &mut Sim, card: impl Into<Card>, lot: Option<Lot>) -> u32 {
    let before = gold(sim);
    *sim.world_mut().resource_mut::<Hand>() = Hand::dealt(vec![card.into()]);
    send(
        sim,
        PlayCard {
            slot_in_hand: 0,
            lot,
        },
    );
    before - gold(sim)
}

fn base(sim: &Sim, card: CardId) -> u32 {
    card_price(card, Landing::Fresh, &sim.resource::<Balance>().cards)
}

fn go_to(sim: &mut Sim, phase: RunPhase) {
    sim.world_mut()
        .resource_mut::<NextState<RunPhase>>()
        .set(phase);
    sim.step();
}

fn fight(sim: &mut Sim) -> RoundGold {
    go_to(sim, RunPhase::Battle);
    go_to(sim, RunPhase::Spoils);
    sim.resource::<RoundGold>()
}

fn next_day(sim: &mut Sim) -> RoundGold {
    let paid = fight(sim);
    go_to(sim, RunPhase::Planning);
    paid
}

fn board(sim: &Sim) -> Board {
    sim.resource::<Board>()
}

fn edit_board(sim: &mut Sim, edit: impl FnOnce(&mut Board)) {
    edit(&mut sim.world_mut().resource_mut::<Board>());
}

fn squad_size(sim: &mut Sim, lot: Lot) -> usize {
    go_to(sim, RunPhase::Battle);
    sim.world_mut()
        .query::<&SquadMember>()
        .iter(sim.world())
        .filter(|member| member.lot == lot)
        .count()
}

#[test]
fn golden_cards_cost_the_same_and_pay_in_every_spoils() {
    let mut sim = planning();
    let paid = play(
        &mut sim,
        Card::sealed(CardId::Archery, Seal::Golden),
        Some(FREE),
    );
    assert_eq!(paid, base(&sim, CardId::Archery));
    assert_eq!(board(&sim).seal(FREE), Some(Seal::Golden));
    let day = next_day(&mut sim);
    assert_eq!(day.golden, 5);
    assert_eq!(
        day.settled(),
        day.income + day.market + day.interest + day.reward + 5
    );
    play(
        &mut sim,
        Card::sealed(CardId::Forge, Seal::Golden),
        Some(Lot::new(1, 0)),
    );
    assert_eq!(next_day(&mut sim).golden, 10);
}

#[test]
fn a_mirror_copying_a_golden_upgrade_does_not_pay() {
    let mut sim = planning();
    play(
        &mut sim,
        Card::sealed(CardId::Forge, Seal::Golden),
        Some(FREE),
    );
    play(&mut sim, CardId::Mirror, Some(Lot::new(1, 0)));
    assert_eq!(fight(&mut sim).golden, 5);
}

#[test]
fn a_seal_passes_only_to_a_construction_without_one() {
    let mut sim = planning();
    play(
        &mut sim,
        Card::sealed(CardId::Barracks, Seal::Leased),
        Some(CENTER),
    );
    assert_eq!(board(&sim).seal(CENTER), Some(Seal::Leased));
    edit_board(&mut sim, |board| {
        board.place(
            CENTER,
            Construction::at_level(ConstructionKind::Barracks, 2),
        );
    });
    let paid = play(
        &mut sim,
        Card::sealed(CardId::Barracks, Seal::Twin),
        Some(CENTER),
    );
    assert_eq!(paid, base(&sim, CardId::Barracks));
    assert_eq!(board(&sim).seal(CENTER), Some(Seal::Leased));
    assert_eq!(board(&sim).construction(CENTER).unwrap().level, 3);
}

#[test]
fn the_seal_follows_the_move_the_expansion_and_the_fusion() {
    let mut sim = planning();
    edit_board(&mut sim, |board| {
        board.grant_seal(CENTER, Some(Seal::Golden));
    });
    send(
        &mut sim,
        MoveConstruction {
            from: CENTER,
            to: FREE,
        },
    );
    assert_eq!(board(&sim).seal(FREE), Some(Seal::Golden));
    assert_eq!(board(&sim).seal(CENTER), None);
    play(&mut sim, CardId::Expand, None);
    assert_eq!(board(&sim).seal(FREE), Some(Seal::Golden));
    edit_board(&mut sim, |board| {
        board.transform(FREE, Fusion::IronFortress);
    });
    assert_eq!(board(&sim).seal(FREE), Some(Seal::Golden));
}

#[test]
fn a_reserved_card_keeps_its_seal_when_played() {
    let mut sim = planning();
    sim.world_mut()
        .insert_resource(Reserve::holding(&[Some(Card::sealed(
            CardId::Archery,
            Seal::Golden,
        ))]));
    send(
        &mut sim,
        PlayReserved {
            space: 0,
            lot: Some(FREE),
        },
    );
    assert_eq!(board(&sim).seal(FREE), Some(Seal::Golden));
}

#[test]
fn sealed_decrees_count_each_copy_and_the_royal_copy_has_none() {
    let mut sim = planning();
    play(&mut sim, CardId::Vanguard, None);
    play(&mut sim, Card::sealed(CardId::Vanguard, Seal::Golden), None);
    *sim.world_mut().resource_mut::<Hand>() = Hand::dealt(vec![CardId::RoyalCopy]);
    send(
        &mut sim,
        CopyDecree {
            source: CardSource::Hand(0),
            decree: Decree::Vanguard,
        },
    );
    assert_eq!(sim.resource::<Decrees>().count(Decree::Vanguard), 3);
    assert_eq!(fight(&mut sim).golden, 5);
}

#[test]
fn discarding_a_sealed_power_ends_its_seal() {
    let mut sim = planning();
    let powers = [
        Card::sealed(CardId::ArrowRain, Seal::Golden),
        CardId::WarCry.into(),
        CardId::Explosion.into(),
        CardId::DivineHeal.into(),
    ];
    for card in powers {
        play(&mut sim, card, None);
    }
    assert_eq!(next_day(&mut sim).golden, 5);
    set_gold(&mut sim, RICH);
    *sim.world_mut().resource_mut::<Hand>() = Hand::dealt(vec![CardId::Wildfire]);
    send(
        &mut sim,
        ReplacePower {
            slot_in_hand: 0,
            discard: 0,
        },
    );
    assert_eq!(fight(&mut sim).golden, 0);
}

fn power_copies(sim: &Sim) -> Vec<(u32, Option<Seal>)> {
    sim.resource::<PlayerCards>()
        .collection
        .powers()
        .iter()
        .map(|power| (power.copies(), power.seal))
        .collect()
}

#[test]
fn a_repeated_power_follows_the_rule_of_passing_the_seal() {
    let mut sim = planning();
    play(&mut sim, CardId::ArrowRain, None);
    play(&mut sim, Card::sealed(CardId::ArrowRain, Seal::Twin), None);
    assert_eq!(power_copies(&sim), [(4, Some(Seal::Twin))]);
    let paid = play(
        &mut sim,
        Card::sealed(CardId::ArrowRain, Seal::Leased),
        None,
    );
    assert_eq!(paid, base(&sim, CardId::ArrowRain));
    assert_eq!(power_copies(&sim), [(6, Some(Seal::Twin))]);
    let collection = &sim.resource::<PlayerCards>().collection;
    assert_eq!(collection.uses_per_battle(0), 5);
}

#[test]
fn a_twin_construction_doubles_the_squad_and_stacks_with_the_citadel() {
    let size = |seal, citadel: bool| {
        let mut sim = planning();
        edit_board(&mut sim, |board| {
            board.place(FREE, Construction::at_level(ConstructionKind::House, 1));
            board.place(Lot::new(0, 1), Construction::new(ConstructionKind::Archery));
            board.grant_seal(Lot::new(0, 1), seal);
            if citadel {
                board.transform(FREE, Fusion::Citadel);
            }
        });
        squad_size(&mut sim, Lot::new(0, 1))
    };
    let plain = size(None, false);
    assert_eq!(size(Some(Seal::Twin), false), 2 * plain);
    assert_eq!(size(Some(Seal::Twin), true), 4 * plain);
}

#[test]
fn a_twin_card_costs_half_more_and_doubles_income_and_housing() {
    let mut sim = planning();
    let paid = play(
        &mut sim,
        Card::sealed(CardId::Market, Seal::Twin),
        Some(FREE),
    );
    assert_eq!(paid, (base(&sim, CardId::Market) * 3).div_ceil(2));
    let income = sim.resource::<Balance>().board.market_income;
    assert_eq!(next_day(&mut sim).market, 2 * income);
    let before = {
        let mut sim = planning();
        squad_size(&mut sim, CENTER)
    };
    edit_board(&mut sim, |board| {
        let house = Lot::new(1, 0);
        board.place(house, Construction::new(ConstructionKind::House));
        board.grant_seal(house, Some(Seal::Twin));
    });
    let bonus = sim.resource::<Balance>().board.house_bonus as usize;
    assert_eq!(squad_size(&mut sim, CENTER), before + 2 * bonus);
}

#[test]
fn a_twin_expansion_grows_twice_and_a_twin_chest_pays_twice() {
    let mut sim = planning();
    play(&mut sim, Card::sealed(CardId::Expand, Seal::Twin), None);
    assert_eq!(board(&sim).size(), UVec2::new(4, 4));
    let price = (base(&sim, CardId::GoldChest) * 3).div_ceil(2);
    let chest = CardId::GoldChest.def().values.amount as u32;
    set_gold(&mut sim, price);
    *sim.world_mut().resource_mut::<Hand>() =
        Hand::dealt(vec![Card::sealed(CardId::GoldChest, Seal::Twin)]);
    send(
        &mut sim,
        PlayCard {
            slot_in_hand: 0,
            lot: None,
        },
    );
    assert_eq!(gold(&sim), 2 * chest);
}

#[test]
fn a_twin_expansion_is_refused_when_only_one_fits() {
    let mut sim = planning();
    edit_board(&mut sim, |board| *board = Board::new(UVec2::new(5, 4)));
    assert_eq!(
        play(&mut sim, Card::sealed(CardId::Expand, Seal::Twin), None),
        0
    );
    assert_eq!(board(&sim).size(), UVec2::new(5, 4));
}

#[test]
fn a_twin_decree_counts_as_two_copies_and_the_twin_royal_copy_gives_two() {
    let mut sim = planning();
    play(&mut sim, Card::sealed(CardId::Vanguard, Seal::Twin), None);
    assert_eq!(sim.resource::<Decrees>().count(Decree::Vanguard), 2);
    *sim.world_mut().resource_mut::<Hand>() =
        Hand::dealt(vec![Card::sealed(CardId::RoyalCopy, Seal::Twin)]);
    send(
        &mut sim,
        CopyDecree {
            source: CardSource::Hand(0),
            decree: Decree::Vanguard,
        },
    );
    assert_eq!(sim.resource::<Decrees>().count(Decree::Vanguard), 4);
}

#[test]
fn leased_cards_cost_a_third_in_every_type_and_charge_after_the_golden() {
    let mut sim = planning();
    let cards = [
        (CardId::Archery, Some(FREE)),
        (CardId::Forge, Some(Lot::new(1, 0))),
        (CardId::Vanguard, None),
        (CardId::ArrowRain, None),
    ];
    for (card, lot) in cards {
        let paid = play(&mut sim, Card::sealed(card, Seal::Leased), lot);
        assert_eq!(paid, base(&sim, card).div_ceil(3), "{card:?}");
    }
    set_gold(&mut sim, 100);
    let day = fight(&mut sim);
    assert_eq!(day.leased, 20);
    assert_eq!(gold(&sim), 100 + day.settled() - 20);
}

#[test]
fn the_lease_stops_at_zero_and_never_becomes_debt() {
    let mut sim = Sim::build(crate::game::Scenario::NewRun, |b| {
        b.rounds.round_income = 0;
        b.cards.seals.golden_income = 3;
    });
    sim.step();
    set_gold(&mut sim, 0);
    edit_board(&mut sim, |board| {
        board.grant_seal(CENTER, Some(Seal::Leased));
        board.place_upgrade(FREE, UpgradeKind::Forge);
        board.grant_seal(FREE, Some(Seal::Golden));
    });
    let day = next_day(&mut sim);
    assert_eq!((day.golden, day.leased), (3, 3));
    assert_eq!(gold(&sim), 0);
    edit_board(&mut sim, |board| {
        board.clear(FREE);
    });
    let empty = next_day(&mut sim);
    assert_eq!((empty.golden, empty.leased), (0, 0));
}

#[test]
fn ephemeral_cards_leave_in_the_spoils_of_the_third_battle() {
    let mut sim = planning();
    let cards = [
        (CardId::Archery, Some(FREE)),
        (CardId::Forge, Some(Lot::new(1, 0))),
        (CardId::Vanguard, None),
        (CardId::ArrowRain, None),
    ];
    for (card, lot) in cards {
        let paid = play(&mut sim, Card::sealed(card, Seal::Ephemeral), lot);
        assert_eq!(paid, base(&sim, card).div_ceil(2), "{card:?}");
    }
    next_day(&mut sim);
    next_day(&mut sim);
    assert!(board(&sim).construction(FREE).is_some());
    assert_eq!(power_copies(&sim).len(), 1);
    let income = sim.resource::<Treasury>().gold;
    let day = fight(&mut sim);
    assert_eq!(gold(&sim), income + day.settled());
    assert!(board(&sim).is_free(FREE));
    assert!(board(&sim).is_free(Lot::new(1, 0)));
    assert!(sim.resource::<Decrees>().is_empty());
    assert!(power_copies(&sim).is_empty());
    assert_eq!(sim.resource::<Demolitions>().counted, 2);
    let lines = report_lines(&board(&sim), &sim.resource::<BattleReport>(), false);
    assert!(lines.iter().any(|line| line.source == FREE.into()));
}

#[test]
fn the_seals_settle_in_order_after_the_interest_in_the_same_spoils() {
    let settle = |sealed: bool| {
        let mut sim = planning();
        set_gold(&mut sim, 100);
        edit_board(&mut sim, |board| {
            for (x, seal) in (0..).zip([Seal::Golden, Seal::Leased, Seal::Ephemeral]) {
                let lot = Lot::new(x, 2);
                board.place_upgrade(lot, UpgradeKind::Workshop);
                board.grant_seal(lot, sealed.then_some(seal));
            }
            board.count_battle();
            board.count_battle();
        });
        let day = fight(&mut sim);
        (day, gold(&sim), board(&sim).upgrades().count())
    };
    let (plain, plain_gold, plain_lots) = settle(false);
    let (day, sealed_gold, lots) = settle(true);
    assert!(plain.interest > 0);
    assert_eq!(day.interest, plain.interest);
    assert_eq!((day.golden, day.leased), (5, 5));
    assert_eq!(sealed_gold, plain_gold);
    assert_eq!((plain_lots, lots), (3, 2));
}

#[test]
fn an_ephemeral_card_never_passes_its_seal_and_costs_the_full_price() {
    let mut sim = planning();
    let paid = play(
        &mut sim,
        Card::sealed(CardId::Barracks, Seal::Ephemeral),
        Some(CENTER),
    );
    assert_eq!(paid, base(&sim, CardId::Barracks));
    assert_eq!(board(&sim).seal(CENTER), None);
    assert_eq!(board(&sim).construction(CENTER).unwrap().level, 2);
}

#[test]
fn a_fusion_makes_the_ephemeral_permanent() {
    let mut sim = planning();
    edit_board(&mut sim, |board| {
        board.grant_seal(CENTER, Some(Seal::Ephemeral));
        board.transform(CENTER, Fusion::IronFortress);
    });
    for _ in 0..4 {
        next_day(&mut sim);
    }
    assert!(board(&sim).construction(CENTER).is_some());
}

#[test]
fn an_ephemeral_demolished_early_returns_half_of_the_reduced_price() {
    let mut sim = planning();
    let paid = play(
        &mut sim,
        Card::sealed(CardId::Archery, Seal::Ephemeral),
        Some(FREE),
    );
    let before = gold(&sim);
    send(&mut sim, Demolish { lot: FREE });
    assert_eq!(gold(&sim), before + paid / 2);
}

#[test]
fn the_growth_of_a_decree_stays_only_while_another_copy_remains() {
    for (copies, kept) in [(1, 0), (2, 5)] {
        let mut decrees = Decrees::default();
        decrees.enact_sealed(Decree::WarChronicle, Some(Seal::Ephemeral));
        for _ in 0..5 {
            decrees.grow(Decree::WarChronicle);
        }
        for _ in 1..copies {
            decrees.enact(Decree::WarChronicle);
        }
        for _ in 0..3 {
            decrees.count_battle();
        }
        decrees.expire(3);
        assert_eq!(decrees.count(Decree::WarChronicle), copies - 1);
        assert_eq!(decrees.growth(Decree::WarChronicle), kept);
    }
}

#[test]
fn a_rooted_construction_enters_one_level_above_for_the_normal_price() {
    let mut sim = planning();
    let paid = play(
        &mut sim,
        Card::sealed(CardId::Archery, Seal::Rooted),
        Some(FREE),
    );
    assert_eq!(paid, base(&sim, CardId::Archery));
    assert_eq!(board(&sim).record(FREE).paid, paid);
    let built = board(&sim).construction(FREE).unwrap();
    assert_eq!(built.level, 2);
    assert!(matches!(built.refinement, RefinementSlot::Offered(_)));
}

#[test]
fn a_rooted_card_takes_a_level_one_to_three_with_both_choices() {
    let mut sim = planning();
    play(
        &mut sim,
        Card::sealed(CardId::Barracks, Seal::Rooted),
        Some(CENTER),
    );
    let built = board(&sim).construction(CENTER).unwrap();
    assert_eq!(built.level, MAX_CARD_LEVEL);
    assert_eq!(built.specialization, None);
    assert!(matches!(built.refinement, RefinementSlot::Offered(_)));
}

#[test]
fn nothing_moves_pushes_or_demolishes_a_rooted_construction() {
    let mut sim = planning();
    edit_board(&mut sim, |board| {
        board.place(
            FREE,
            Construction::specialized(ConstructionKind::Archery, Specialization::FireArrows),
        );
        board.grant_seal(CENTER, Some(Seal::Rooted));
    });
    let before = board(&sim);
    for (from, to) in [(CENTER, Lot::new(2, 2)), (FREE, CENTER)] {
        send(&mut sim, MoveConstruction { from, to });
        assert_eq!(board(&sim), before);
    }
    send(&mut sim, Demolish { lot: CENTER });
    assert_eq!(board(&sim), before);
    assert_eq!(gold(&sim), RICH);
}

fn sketched(sim: &mut Sim, rows: &[&str], seals: &[(Lot, Seal)]) {
    let mut board = sketch(rows);
    for (lot, seal) in seals {
        board.grant_seal(*lot, Some(*seal));
    }
    sim.world_mut().insert_resource(board);
    sim.step();
}

const COURTYARD: &[&str] = &[".q.", "lFa", ".m."];

#[test]
fn a_seal_never_changes_the_drawing_of_a_plan() {
    for rows in [
        &["qqq", "...", "..."][..],
        &["ql.", "am.", "..."],
        &[".q.", "qlq", ".q."],
        COURTYARD,
    ] {
        let plain = sketch(rows);
        for seal in Seal::ALL {
            let mut sealed = plain.clone();
            for lot in plain.lots() {
                sealed.grant_seal(lot, Some(seal));
            }
            assert_eq!(
                formed_plans(&sealed),
                formed_plans(&plain),
                "{rows:?} {seal:?}"
            );
        }
    }
}

#[test]
fn a_twin_upgrade_in_the_courtyard_counts_four_times_and_six_with_a_level() {
    let mut sim = planning();
    let damage = |sim: &Sim| {
        let balance = sim.resource::<Balance>();
        let boost = upgrade_boost(&board(sim), Lot::new(1, 2), &balance.board);
        (boost.damage / balance.board.upgrades.forge_damage).round() as u32
    };
    sketched(&mut sim, COURTYARD, &[]);
    assert_eq!(damage(&sim), 2);
    sketched(&mut sim, COURTYARD, &[(CENTER, Seal::Twin)]);
    assert_eq!(damage(&sim), 4);
    edit_board(&mut sim, |board| board.raise_plan(PlanKind::Courtyard));
    assert_eq!(damage(&sim), 6);
}

#[test]
fn a_twin_royal_design_raises_two_levels() {
    let mut sim = planning();
    sketched(&mut sim, &["...", "...", "qqq"], &[]);
    let twin = Card::sealed(CardId::RoyalDesign, Seal::Twin);
    *sim.world_mut().resource_mut::<Hand>() = Hand::dealt(vec![twin]);
    let before = gold(&sim);
    let source = CardSource::Hand(0);
    let plan = PlanKind::Row;
    send(&mut sim, RaisePlan { source, plan });
    assert_eq!(board(&sim).plan_level(plan), 2);
    let price = card_price(twin, Landing::Fresh, &sim.resource::<Balance>().cards);
    assert_eq!(before - gold(&sim), price);
    assert!(price > base(&sim, CardId::RoyalDesign));
}

#[test]
fn a_twin_expansion_reveals_the_terrains_of_both() {
    let mut sim = planning();
    let promised = coming_terrains(&board(&sim), 2);
    assert_eq!(promised.len(), 4);
    play(&mut sim, Card::sealed(CardId::Expand, Seal::Twin), None);
    let revealed: Vec<_> = board(&sim).terrains().collect();
    assert_eq!(revealed, promised);
}

#[test]
fn the_pasture_adds_before_the_twin_squad_doubles() {
    let size = |seals: &[(Lot, Seal)], terrain: Option<Terrain>| {
        let mut sim = planning();
        sketched(&mut sim, &["...", "...", "q.."], seals);
        edit_board(&mut sim, |board| {
            board.set_terrains(terrain.map(|terrain| (FREE, terrain)).into_iter().collect());
        });
        squad_size(&mut sim, FREE)
    };
    let plain = size(&[], None);
    let twin = [(FREE, Seal::Twin)];
    assert_eq!(size(&[], Some(Terrain::Pasture)), plain + 1);
    assert_eq!(size(&twin, Some(Terrain::Pasture)), 2 * (plain + 1));
}

#[test]
fn a_twin_market_on_the_vein_doubles_what_the_vein_already_raised() {
    let income = |seals: &[(Lot, Seal)]| {
        let mut sim = planning();
        sketched(&mut sim, &["...", "...", "$.."], seals);
        edit_board(&mut sim, |board| {
            board.set_terrains([(FREE, Terrain::GoldVein)].into());
        });
        next_day(&mut sim).market
    };
    assert!(income(&[]) > 0);
    assert_eq!(income(&[(FREE, Seal::Twin)]), 2 * income(&[]));
}

#[test]
fn the_vein_leaves_the_gold_of_the_seals_alone() {
    let settled = |seal: Seal, terrain: Option<Terrain>| {
        let mut sim = planning();
        sketched(&mut sim, &["...", "...", "q.."], &[(FREE, seal)]);
        edit_board(&mut sim, |board| {
            board.set_terrains(terrain.map(|terrain| (FREE, terrain)).into_iter().collect());
        });
        let day = next_day(&mut sim);
        (day.golden, day.settled(), gold(&sim))
    };
    for seal in [Seal::Golden, Seal::Leased] {
        assert_eq!(settled(seal, Some(Terrain::GoldVein)), settled(seal, None));
    }
}
