use bevy::ecs::system::SystemState;
use bevy::prelude::*;

use crate::board::demolition::{Demolisher, Refund};
use crate::board::raising::raise_on_board;
use crate::board::{Board, Lot};
use crate::buildings::{Building, BuildingKind, healed_castle};
use crate::cards::CardId;
use crate::cards::archetypes::owned_archetypes;
use crate::cards::decree_choice::draw_decree;
use crate::cards::decrees::{Decree, Decrees};
use crate::cards::effects::PlayerCards;
use crate::cards::run_rules::run_rules;
use crate::cards::seals::{Seal, extra_levels};
use crate::core::balance::Balance;
use crate::core::rng::GameRng;
use crate::economy::Treasury;
use crate::meta::loadout::RunLoadout;
use crate::rounds::audience::Tidings;
use crate::rounds::audience::offers::{Drawn, PactOffer, Target};
use crate::rounds::audience::seer::{Promise, SeerMarks};
use crate::rounds::audience::visitors::{Pact, Visitor};
use crate::rounds::run_effects::{RunEffect, RunEffects, Term};
use crate::rounds::trait_choice::keep_trait;
use crate::rounds::traits::{PermanentTraits, WaveTrait};
use crate::rounds::{RoundState, WaveSchedule};
use crate::units::combat::Health;

fn grant(world: &mut World, effect: RunEffect, term: Term) {
    world.resource_mut::<RunEffects>().grant(effect, term);
}

fn earn(world: &mut World, gold: u32) {
    world.resource_mut::<Treasury>().earn(gold);
}

fn pay(world: &mut World, gold: u32) {
    let mut treasury = world.resource_mut::<Treasury>();
    treasury.gold = treasury.gold.saturating_sub(gold);
}

fn announce(world: &mut World, text: String) {
    world.write_message(Tidings(text));
}

fn change_traits(world: &mut World, offer: &PactOffer, source: Visitor, today: Term) {
    for wave_trait in offer.traits() {
        grant(world, RunEffect::WaveTrait(*wave_trait, source), today);
    }
}

fn enact_drawn_decree(world: &mut World) {
    world.resource_scope(|world, mut rng: Mut<GameRng>| {
        let owned = owned_archetypes(
            world.resource::<Board>(),
            world.resource::<Decrees>(),
            &world.resource::<PlayerCards>().collection,
        );
        let balance = world.resource::<Balance>();
        let pool = run_rules(world.resource::<RunLoadout>(), balance).decrees();
        let Some(decree) = draw_decree(&pool, owned, &balance.cards, &mut rng) else {
            return;
        };
        world.resource_mut::<Decrees>().enact(decree);
        announce(
            world,
            format!("A Bruxa deu o Decreto {}", decree.card().def().name),
        );
    });
}

fn seal(world: &mut World, lot: Lot, seal: Seal) {
    world.resource_mut::<Board>().grant_seal(lot, Some(seal));
}

fn raise(world: &mut World, lot: Lot, levels: u8) {
    let reached = world.resource_scope(|world, mut rng: Mut<GameRng>| {
        raise_on_board(&mut world.resource_mut::<Board>(), lot, levels, &mut rng)
    });
    if let Some(reached) = reached {
        world.write_message(reached);
    }
}

fn raze(world: &mut World, lot: Lot) {
    let mut yard = SystemState::<(ResMut<Board>, ResMut<Treasury>, Demolisher)>::new(world);
    let (mut board, mut treasury, mut demolisher) = yard.get_mut(world).expect("canteiro");
    demolisher.raze(&mut board, &mut treasury, lot, Refund::Nothing);
}

fn wound_castle(world: &mut World, fraction: f32) {
    let mut buildings = world.query::<(&Building, &mut Health)>();
    for (building, mut health) in buildings.iter_mut(world) {
        if building.kind == BuildingKind::Castle {
            health.current -= fraction * health.max;
        }
    }
}

fn heal_castle(world: &mut World) {
    let loadout = world.resource::<RunLoadout>().clone();
    let mut buildings = world.query::<(&Building, &mut Health)>();
    for (building, mut health) in buildings.iter_mut(world) {
        if building.kind == BuildingKind::Castle {
            *health = healed_castle(*health, health.max, &loadout);
        }
    }
}

fn take_power(world: &mut World, card: CardId) {
    let slots = world.resource::<Balance>().cards.max_power_slots;
    world
        .resource_mut::<PlayerCards>()
        .collection
        .take_power(card, slots);
}

fn swear_troops(world: &mut World, lot: Lot, troops: u32) {
    world.resource_mut::<Board>().swear_troops(lot, troops);
}

fn mark(world: &mut World, lots: &[Lot], promise: Promise) {
    world.resource_mut::<SeerMarks>().mark(lots, promise);
}

pub fn strike(world: &mut World, offer: &PactOffer, targets: &[Target]) {
    let round = world.resource::<RoundState>().round;
    let today = Term::Battle(round);
    let source = offer.pact.visitor();
    let pacts = world.resource::<Balance>().pacts.clone();
    match offer.pact {
        Pact::WildDecree => {
            change_traits(world, offer, source, today);
            enact_drawn_decree(world);
        }
        Pact::RareShipment => {
            pay(world, pacts.shipment_price);
            grant(world, RunEffect::RareHand, Term::NextUse);
        }
        Pact::QuickSale => {
            earn(world, pacts.sale_gold);
            grant(
                world,
                RunEffect::DearReroll,
                Term::days(pacts.sale_days, round),
            );
        }
        Pact::Loan => {
            earn(world, pacts.loan_gold);
            grant(
                world,
                RunEffect::NoInterest,
                Term::days(pacts.loan_days, round),
            );
        }
        Pact::InterestDeed => {
            pay(world, u32::MAX);
            grant(world, RunEffect::InterestCap, Term::Forever);
        }
        Pact::LandGrant => {
            world.resource_mut::<Board>().expand();
            grant(world, RunEffect::DearWork, Term::NextUse);
        }
        Pact::SwornTroops => {
            if let [Target::Squad(lot)] = targets {
                swear_troops(world, *lot, pacts.sworn_troops);
            }
            grant(world, RunEffect::BiggerWave, today);
        }
        Pact::StolenPower => {
            if let Drawn::Power(card) = offer.drawn {
                take_power(world, card);
            }
            grant(world, RunEffect::FewerPowerUses, today);
        }
        Pact::Convalescence => {
            heal_castle(world);
            grant(world, RunEffect::SilentMonks, today);
        }
        Pact::ProfaneAegis => {
            world.resource_mut::<Decrees>().enact(Decree::Aegis);
            change_traits(world, offer, source, today);
        }
        Pact::Challenge => {
            change_traits(world, offer, source, today);
            grant(world, RunEffect::RicherWave, today);
        }
        Pact::LastingOmen => {
            if let [Target::Trait(wave_trait), Target::Decree(decree)] = targets {
                keep_permanent(world, *wave_trait);
                world.resource_mut::<Decrees>().enact(*decree);
            }
        }
        Pact::TwinReflection => {
            if let [Target::Upgrade(lot)] = targets {
                seal(world, *lot, Seal::Twin);
            }
            wound_castle(world, pacts.reflection_wound);
        }
        Pact::AnvilSeal => {
            pay(world, pacts.seal_price);
            if let [Target::Building(lot), Target::Seal(chosen)] = targets {
                raise(world, *lot, extra_levels(Some(*chosen)));
                seal(world, *lot, *chosen);
            }
        }
        Pact::RaiseAndRaze => {
            for lot in offer.lots() {
                raze(world, *lot);
            }
            if let [Target::Building(lot)] = targets {
                raise(world, *lot, pacts.master_levels);
            }
        }
        Pact::HotTemper => grant(world, RunEffect::HotTemper, Term::Forever),
        Pact::MarkedLevels => mark(world, offer.lots(), Promise::Level),
        Pact::MarkedSquad => mark(world, offer.lots(), Promise::Double),
        Pact::Peace => {
            if let [Target::Faction(faction)] = targets {
                grant(world, RunEffect::Peace(*faction), Term::Forever);
            }
        }
        Pact::War => {
            if let [Target::Faction(faction)] = targets {
                grant(world, RunEffect::War(*faction), Term::Forever);
            }
        }
    }
}

fn keep_permanent(world: &mut World, wave_trait: WaveTrait) {
    world.resource_scope(|world, mut permanent: Mut<PermanentTraits>| {
        let mut schedule = world.resource_mut::<WaveSchedule>();
        keep_trait(wave_trait, &mut permanent, &mut schedule);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::demolition::Demolitions;
    use crate::board::influence::UpgradeKind;
    use crate::board::levels::MoveConstruction;
    use crate::board::squads::fielded_squads;
    use crate::board::{Construction, ConstructionKind};
    use crate::bot::driver::castle_health;
    use crate::buildings::works::{BuyWork, Work, Works, work_price};
    use crate::cards::fusions::{Fusion, FusionRecord};
    use crate::core::sim::Sim;
    use crate::economy::bounty::RoundGold;
    use crate::economy::interest::{InterestCap, InterestForecast, round_interest};
    use crate::meta::loadout::RunLoadout;
    use crate::meta::trials::{Trial, blow_limit};
    use crate::rounds::RunPhase;
    use crate::rounds::audience::drill::{
        DAY, choose_wave, plan_day, run_on, strike_deal, wave_points, wave_traits,
    };
    use crate::rounds::audience::{AnswerAudience, Audience, drill};
    use crate::rounds::decisions::{PendingDecision, pending_decision};
    use crate::rounds::traits::WaveTraits;
    use crate::units::troops::TroopHealing;

    fn gold(sim: &Sim) -> u32 {
        sim.resource::<Treasury>().gold
    }

    fn set_gold(sim: &mut Sim, gold: u32) {
        sim.world_mut().resource_mut::<Treasury>().gold = gold;
    }

    fn forecast(sim: &Sim) -> InterestForecast {
        round_interest(
            gold(sim),
            sim.resource::<RoundState>().round,
            &sim.resource::<Decrees>(),
            &sim.resource::<Board>(),
            &sim.resource::<RunLoadout>(),
            &sim.resource::<RunEffects>(),
            &sim.resource::<Balance>(),
        )
    }

    fn spoils_interest(sim: &mut Sim) -> u32 {
        sim.world_mut()
            .resource_mut::<NextState<RunPhase>>()
            .set(RunPhase::Spoils);
        sim.step();
        sim.resource::<RoundGold>().interest
    }

    #[test]
    fn the_hot_temper_changes_damage_and_health_of_every_troop() {
        use crate::board::influence::UpgradeBoost;
        use crate::rounds::StartBattle;
        use crate::units::Unit;
        let troop = |temper: bool| {
            let mut sim = run_on(DAY);
            if temper {
                strike_deal(&mut sim, Pact::HotTemper, Vec::new());
            }
            sim.world_mut().write_message(StartBattle);
            sim.step();
            sim.step();
            let world = sim.world_mut();
            let mut troops = world.query_filtered::<(&Health, &UpgradeBoost), With<Unit>>();
            let (health, boost) = troops.iter(world).next().expect("tropa");
            (health.max, boost.multipliers.damage)
        };
        let ((health, damage), (tempered_health, tempered_damage)) = (troop(false), troop(true));
        assert!((tempered_health - 0.9 * health).abs() < 1e-3);
        assert!((tempered_damage - 1.1 * damage).abs() < 1e-3);
    }

    fn placed(lots: &[(Lot, Construction)]) -> Sim {
        let mut sim = run_on(DAY);
        for (lot, construction) in lots {
            sim.world_mut()
                .resource_mut::<Board>()
                .place(*lot, *construction);
        }
        sim
    }

    fn level_at(sim: &Sim, lot: Lot) -> Option<u8> {
        sim.resource::<Board>()
            .construction(lot)
            .map(|construction| construction.level)
    }

    const CORNER: Lot = Lot::new(0, 0);
    const SIDE: Lot = Lot::new(2, 2);

    #[test]
    fn the_reflection_doubles_the_upgrade_and_wounds_the_castle() {
        let mut sim = run_on(DAY);
        sim.world_mut()
            .resource_mut::<Board>()
            .place_upgrade(CORNER, UpgradeKind::Forge);
        let before = castle_health(&mut sim);
        strike_deal(
            &mut sim,
            Pact::TwinReflection,
            vec![Target::Upgrade(CORNER)],
        );
        assert_eq!(sim.resource::<Board>().seal(CORNER), Some(Seal::Twin));
        assert_eq!(sim.resource::<Board>().copies(CORNER), 2);
        let after = castle_health(&mut sim);
        assert!((before.current - after.current - 0.2 * before.max).abs() < 1e-3);
    }

    #[test]
    fn the_anvil_takes_the_gold_and_gives_the_chosen_seal() {
        for seal in [Seal::Golden, Seal::Twin, Seal::Rooted] {
            let mut sim = placed(&[(CORNER, Construction::new(ConstructionKind::Archery))]);
            set_gold(&mut sim, 160);
            let targets = vec![Target::Building(CORNER), Target::Seal(seal)];
            strike_deal(&mut sim, Pact::AnvilSeal, targets);
            assert_eq!(gold(&sim), 10);
            assert_eq!(sim.resource::<Board>().seal(CORNER), Some(seal));
            let rooted = seal == Seal::Rooted;
            assert_eq!(level_at(&sim, CORNER), Some(1 + u8::from(rooted)));
            assert_eq!(
                pending_decision(sim.world()),
                rooted.then_some(PendingDecision::Refinement)
            );
        }
    }

    #[test]
    fn one_building_rises_two_levels_and_the_drawn_one_falls_without_gold_back() {
        let mut sim = run_on(DAY);
        let center = sim.resource::<Board>().center();
        sim.world_mut()
            .resource_mut::<Board>()
            .place(CORNER, Construction::new(ConstructionKind::Archery));
        sim.world_mut()
            .resource_mut::<Board>()
            .grant_seal(CORNER, Some(Seal::Rooted));
        sim.world_mut().resource_mut::<Board>().count_battle();
        sim.world_mut()
            .resource_mut::<Decrees>()
            .enact(Decree::RuinSpoils);
        let saved = gold(&sim);
        strike_deal(&mut sim, Pact::RaiseAndRaze, vec![Target::Building(CORNER)]);
        assert_eq!(sim.resource::<Decrees>().growth(Decree::RuinSpoils), 1);
        assert_eq!(level_at(&sim, CORNER), Some(3));
        assert_eq!(level_at(&sim, center), None);
        assert_eq!(gold(&sim), saved);
        assert_eq!(sim.resource::<Demolitions>().counted, 1);
        assert!(sim.resource::<Board>().is_ruined(center));
        assert!(matches!(
            pending_decision(sim.world()),
            Some(PendingDecision::Refinement | PendingDecision::Specialization)
        ));
    }

    #[test]
    fn a_legendary_can_fall_and_never_returns() {
        let mut sim = placed(&[
            (CORNER, Construction::at_level(ConstructionKind::Archery, 3)),
            (SIDE, Construction::new(ConstructionKind::Tower)),
        ]);
        let center = sim.resource::<Board>().center();
        {
            let world = sim.world_mut();
            let mut board = world.resource_mut::<Board>();
            board.transform(CORNER, Fusion::EternalRain);
            for lot in [center, SIDE] {
                board.grant_seal(lot, Some(Seal::Rooted));
            }
            world
                .resource_mut::<FusionRecord>()
                .mark_played(Fusion::EternalRain);
        }
        strike_deal(&mut sim, Pact::RaiseAndRaze, vec![Target::Building(SIDE)]);
        assert_eq!(sim.resource::<Board>().legendary(CORNER), None);
        assert_eq!(level_at(&sim, CORNER), None);
        assert!(
            sim.resource::<FusionRecord>()
                .status(Fusion::EternalRain)
                .played
        );
    }

    #[test]
    fn the_loan_pays_now_and_stops_the_interest_of_three_spoils() {
        let mut sim = run_on(DAY);
        set_gold(&mut sim, 100);
        strike_deal(&mut sim, Pact::Loan, Vec::new());
        let lent = sim.resource::<Balance>().pacts.loan_gold;
        assert_eq!(gold(&sim), 100 + lent);
        let mut paid = vec![spoils_interest(&mut sim)];
        for round in [6, 7, 9] {
            plan_day(&mut sim, round);
            paid.push(spoils_interest(&mut sim));
        }
        assert_eq!(paid[..2], [0, 0]);
        assert!(paid[3] > 0);
    }

    #[test]
    fn the_deed_takes_all_the_gold_and_raises_the_cap_forever() {
        let mut sim = run_on(DAY);
        set_gold(&mut sim, 60);
        let InterestCap::Limit(before) = forecast(&sim).ceiling else {
            panic!("sem teto");
        };
        strike_deal(&mut sim, Pact::InterestDeed, Vec::new());
        assert_eq!(gold(&sim), 0);
        assert_eq!(forecast(&sim).ceiling, InterestCap::Limit(before + 10));
    }

    #[test]
    fn spending_in_a_deal_lowers_the_weight_of_gold_at_once() {
        let mut sim = run_on(DAY);
        sim.world_mut().resource_mut::<RunLoadout>().trial = Some(Trial::GoldWeight);
        set_gold(&mut sim, 160);
        let limit = |sim: &Sim| {
            let trial = sim.resource::<RunLoadout>().trial;
            blow_limit(trial, gold(sim), &sim.resource::<Balance>().trials)
        };
        assert_eq!(limit(&sim), Some(160));
        strike_deal(&mut sim, Pact::RareShipment, Vec::new());
        let left = 160 - sim.resource::<Balance>().pacts.shipment_price;
        assert_eq!(limit(&sim), Some(left));
        strike_deal(&mut sim, Pact::InterestDeed, Vec::new());
        assert_eq!(limit(&sim), Some(10));
    }

    #[test]
    fn the_free_land_doubles_only_the_next_work() {
        let mut sim = run_on(DAY);
        set_gold(&mut sim, 10_000);
        let size = sim.resource::<Board>().size();
        let price = |sim: &Sim| {
            let works = sim.resource::<Works>();
            work_price(Work::Keep, &works, &sim.resource::<Balance>().works)
        };
        let usual = price(&sim);
        strike_deal(&mut sim, Pact::LandGrant, Vec::new());
        assert_ne!(sim.resource::<Board>().size(), size);
        assert_eq!(price(&sim), 2 * usual);
        for work in [Work::Walls, Work::Walls] {
            sim.world_mut().write_message(BuyWork(work));
        }
        sim.step();
        sim.step();
        assert_eq!(gold(&sim), 10_000 - 2 * 80 - 110);
        assert_eq!(price(&sim), usual);
    }

    #[test]
    fn the_sworn_troops_follow_the_building_and_the_wave_grows_for_the_day() {
        let mut sim = run_on(DAY);
        let (center, corner) = (sim.resource::<Board>().center(), Lot::new(0, 0));
        let size = |sim: &Sim, lot| {
            fielded_squads(
                &sim.resource::<Board>(),
                &sim.resource::<Decrees>(),
                &sim.resource::<RunLoadout>(),
                0,
                &sim.resource::<Balance>(),
                None,
            )
            .into_iter()
            .find(|fielded| fielded.lot == lot)
            .map(|fielded| fielded.squad.size)
        };
        let (troops, points) = (size(&sim, center).expect("quartel"), wave_points(&sim));
        strike_deal(&mut sim, Pact::SwornTroops, vec![Target::Squad(center)]);
        assert_eq!(size(&sim, center), Some(troops + 2));
        assert!(wave_points(&sim) > 1.15 * points);
        set_gold(&mut sim, 1_000);
        sim.world_mut().write_message(MoveConstruction {
            from: center,
            to: corner,
        });
        sim.step();
        sim.step();
        assert_eq!(size(&sim, corner), Some(troops + 2));
        choose_wave(&mut sim, 6, &[]);
        plan_day(&mut sim, 6);
        let grown = wave_points(&sim);
        let mut plain = run_on(6);
        plan_day(&mut plain, 6);
        assert_eq!(grown, wave_points(&plain));
    }

    #[test]
    fn the_stolen_power_arrives_and_every_power_has_one_use_less_for_the_day() {
        use crate::cards::powers::PowerCharges;
        let mut sim = run_on(DAY);
        strike_deal(&mut sim, Pact::StolenPower, Vec::new());
        let left = |sim: &Sim| {
            let collection = sim.resource::<PlayerCards>().collection;
            let charges = sim.resource::<PowerCharges>();
            let uses = collection.uses_per_battle(0);
            (uses, charges.remaining(&collection, 0))
        };
        let (uses, remaining) = left(&sim);
        assert_eq!(remaining, uses - 1);
        plan_day(&mut sim, 6);
        let (uses, remaining) = left(&sim);
        assert_eq!(remaining, uses);
    }

    #[test]
    fn the_stolen_power_takes_a_use_from_the_top_of_five_even_with_copies_to_spare() {
        use crate::cards::powers::PowerCharges;
        let mut sim = run_on(DAY);
        for _ in 0..8 {
            let mut cards = sim.world_mut().resource_mut::<PlayerCards>();
            cards.collection.take_power(CardId::WarCry, 4);
        }
        let left = |sim: &Sim| {
            let collection = &sim.resource::<PlayerCards>().collection;
            sim.resource::<PowerCharges>().remaining(collection, 0)
        };
        assert_eq!(left(&sim), 5);
        strike_deal(&mut sim, Pact::StolenPower, Vec::new());
        assert_eq!(left(&sim), 4);
        plan_day(&mut sim, 6);
        assert_eq!(left(&sim), 5);
    }

    #[test]
    fn the_vigil_heals_the_castle_and_silences_the_monks_for_the_day() {
        let mut sim = run_on(DAY);
        let castle = {
            let world = sim.world_mut();
            world
                .query::<(Entity, &Building)>()
                .iter(world)
                .find(|(_, building)| building.kind == BuildingKind::Castle)
                .map(|(entity, _)| entity)
                .expect("castelo")
        };
        sim.edit::<Health>(castle, |health| health.current = 10.0);
        strike_deal(&mut sim, Pact::Convalescence, Vec::new());
        let healed = castle_health(&mut sim);
        assert_eq!(healed.current, healed.max);
        assert!(sim.resource::<TroopHealing>().from_monks().is_halted());
        assert!(!sim.resource::<TroopHealing>().is_halted());
        plan_day(&mut sim, 6);
        assert!(!sim.resource::<TroopHealing>().from_monks().is_halted());
    }

    #[test]
    fn the_profane_aegis_gives_the_decree_and_profanes_only_todays_wave() {
        let mut sim = run_on(DAY);
        strike_deal(&mut sim, Pact::ProfaneAegis, Vec::new());
        assert!(sim.resource::<Decrees>().has(Decree::Aegis));
        assert_eq!(wave_traits(&sim), [WaveTrait::Profane]);
        choose_wave(&mut sim, 6, &[]);
        plan_day(&mut sim, 6);
        assert!(wave_traits(&sim).is_empty());
    }

    #[test]
    fn the_wild_decree_comes_with_the_offered_trait() {
        let mut sim = run_on(DAY);
        drill::offer(&mut sim, Pact::WildDecree);
        let offered = sim.resource::<Audience>().visit.expect("visita").offers[0].clone();
        drill::answer(
            &mut sim,
            AnswerAudience::Accept {
                option: 0,
                targets: Vec::new(),
            },
        );
        assert_eq!(wave_traits(&sim), offered.traits());
        assert_eq!(sim.resource::<Decrees>().active().count(), 1);
    }

    #[test]
    fn the_challenge_adds_two_traits_and_triples_the_kill_gold_for_the_day() {
        let mut sim = run_on(DAY);
        strike_deal(&mut sim, Pact::Challenge, Vec::new());
        assert_eq!(wave_traits(&sim).len(), 2);
        let factor = |sim: &Sim| {
            sim.resource::<RunEffects>()
                .kill_gold_factor(&sim.resource::<Balance>().effects)
        };
        assert_eq!(factor(&sim), 3);
        choose_wave(&mut sim, 6, &[]);
        plan_day(&mut sim, 6);
        assert_eq!(factor(&sim), 1);
        assert!(wave_traits(&sim).is_empty());
    }

    #[test]
    fn the_lasting_omen_gives_the_chosen_trait_and_decree_at_once() {
        let mut sim = run_on(DAY);
        drill::offer(&mut sim, Pact::LastingOmen);
        let offered = sim.resource::<Audience>().visit.expect("visita").offers[0].clone();
        let Drawn::Omen { traits, decrees } = offered.drawn else {
            panic!("sem presságio");
        };
        let targets = vec![Target::Trait(traits[1]), Target::Decree(decrees[2])];
        drill::answer(&mut sim, AnswerAudience::Accept { option: 0, targets });
        assert!(sim.resource::<PermanentTraits>().has(traits[1]));
        assert!(sim.resource::<Decrees>().has(decrees[2]));
        assert_eq!(wave_traits(&sim), [traits[1]]);
    }

    #[test]
    fn peace_removes_the_faction_from_every_later_spoils() {
        use crate::rounds::enemy_choice::EnemyChoice;
        use crate::units::Faction;
        let mut sim = run_on(DAY);
        let plan = wave_points(&sim);
        strike_deal(
            &mut sim,
            Pact::Peace,
            vec![Target::Faction(Faction::Yellow)],
        );
        assert_eq!(wave_points(&sim), plan);
        for (round, most) in [(5, 1), (6, 1), (7, 1), (8, 2), (10, 2)] {
            sim.world_mut().resource_mut::<RoundState>().round = round;
            spoils_interest(&mut sim);
            let options = sim.resource::<EnemyChoice>().options;
            assert_eq!(options.len(), 2, "rodada {round}");
            assert!(
                options
                    .iter()
                    .all(|option| option.faction != Faction::Yellow)
            );
            let mut traits: Vec<usize> = options.iter().map(|option| option.traits.len()).collect();
            traits.sort_unstable();
            assert_eq!(traits, [0, most], "rodada {round}");
        }
    }

    #[test]
    fn war_adds_a_trait_from_the_next_spoils_on_and_leaves_today_alone() {
        use crate::rounds::enemy_choice::{EnemyChoice, War};
        use crate::units::Faction;
        let mut sim = run_on(DAY);
        let plan = wave_points(&sim);
        let target = Target::Faction(Faction::Yellow);
        strike_deal(&mut sim, Pact::War, vec![target]);
        assert_eq!(wave_points(&sim), plan);
        assert!(wave_traits(&sim).is_empty());
        assert!(
            sim.resource::<EnemyChoice>()
                .chosen
                .is_some_and(|today| today.war.is_none())
        );
        for round in [6, 7, 8] {
            sim.world_mut().resource_mut::<RoundState>().round = round;
            spoils_interest(&mut sim);
            for option in sim.resource::<EnemyChoice>().options {
                let enemy = option.faction == Faction::Yellow;
                assert_eq!(option.war, enemy.then_some(War { extra_traits: 1 }));
                assert!(!enemy || !option.traits.is_empty());
            }
        }
    }

    #[test]
    fn the_sworn_troops_survive_a_level_and_the_legendary_change() {
        use crate::board::raising::raise_on_board;
        use crate::cards::fusions::Fusion;
        let mut board = Board::starting();
        let center = board.center();
        board.swear_troops(center, 2);
        board.double_squad(center);
        raise_on_board(&mut board, center, 2, &mut GameRng::seeded(1));
        board.transform(center, Fusion::IronFortress);
        let construction = board.construction(center).expect("quartel");
        assert_eq!(construction.level, 3);
        assert_eq!((construction.sworn_troops, construction.doubled), (2, true));
    }

    #[test]
    fn a_doubled_squad_adds_to_the_citadel() {
        let mut board = Board::starting();
        let center = board.center();
        board.double_squad(center);
        board.place(
            Lot::new(0, 1),
            Construction::at_level(ConstructionKind::House, 3),
        );
        let size = |board: &Board| {
            fielded_squads(
                board,
                &Decrees::default(),
                &RunLoadout::default(),
                0,
                &Balance::default(),
                None,
            )[0]
            .squad
            .size
        };
        let doubled = size(&board);
        board.transform(Lot::new(0, 1), crate::cards::fusions::Fusion::Citadel);
        assert_eq!(size(&board), doubled / 2 * 3);
    }

    #[test]
    fn the_wave_never_passes_five_traits() {
        let mut permanent = PermanentTraits::NONE;
        for wave_trait in [WaveTrait::Swift, WaveTrait::Profane, WaveTrait::Miserly] {
            permanent.add(wave_trait);
        }
        let full = WaveTraits::one(WaveTrait::Armored)
            .with(WaveTrait::Vengeful)
            .with_permanent(permanent);
        assert!(full.free_traits().is_empty());
        let more = full.with(WaveTrait::Regenerating);
        assert_eq!(more, full);
        assert_eq!(more.len(), 5);
    }
}
