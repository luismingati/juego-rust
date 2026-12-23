use bevy::prelude::*;

use crate::board::doctrines::{ApexReached, apex_reached, awaits_doctrine};
use crate::board::levels::awaits_specialization;
use crate::board::refinements::{REFINEMENT_LEVEL, RefinementSlot, offer_refinement};
use crate::board::{Board, Construction, ConstructionKind, Lot, MAX_CARD_LEVEL};
use crate::core::balance::Balance;
use crate::core::rng::GameRng;
use crate::core::share::share_rounded_up;
use crate::core::text::percent;
use crate::economy::{CompoundPrice, Treasury};
use crate::game::GameSet;
use crate::meta::loadout::RunLoadout;
use crate::meta::omens::Omen;
use crate::rounds::RunPhase;
use crate::rounds::decisions::PlanningOrders;

pub struct RaisingPlugin;

impl Plugin for RaisingPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<RaiseConstruction>().add_systems(
            FixedUpdate,
            raise_constructions
                .in_set(GameSet::Orders)
                .run_if(in_state(RunPhase::Planning)),
        );
    }
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct RaiseConstruction {
    pub lot: Lot,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RaiseBalance {
    pub price: CompoundPrice,
    pub growth: f32,
    pub share: f32,
}

impl Default for RaiseBalance {
    fn default() -> Self {
        Self {
            price: CompoundPrice {
                base: 100,
                growth: 1.35,
            },
            growth: 1.25,
            share: 1.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RaiseRefusal {
    NothingToRaise,
    AwaitsRefinement,
    AwaitsSpecialization,
    AwaitsDoctrine,
    NeedsCard,
    HouseCapped,
    Topped,
    NotEnoughGold,
}

impl RaiseRefusal {
    pub fn text(self) -> &'static str {
        match self {
            Self::NothingToRaise => "Não há construção neste Lote",
            Self::AwaitsRefinement => "Escolha antes o Aprimoramento",
            Self::AwaitsSpecialization => "Escolha antes a Especialização",
            Self::AwaitsDoctrine => "Escolha antes a Doutrina",
            Self::NeedsCard => "Até o nível 3, sobe com a carta da construção",
            Self::HouseCapped => "O Alojamento não passa do nível 3",
            Self::Topped => "Já está no nível máximo",
            Self::NotEnoughGold => "Ouro insuficiente",
        }
    }
}

pub fn raise_price(level: u8, balance: &RaiseBalance) -> u32 {
    let paid_levels = u32::from(level.saturating_sub(MAX_CARD_LEVEL));
    share_rounded_up(balance.price.after(paid_levels), balance.share)
}

pub fn raise_terms(loadout: &RunLoadout, balance: &Balance) -> RaiseBalance {
    let raising = balance.constructions.raising;
    match loadout.has_omen(Omen::SmallRealm) {
        true => RaiseBalance {
            share: raising.share * balance.omens.small_realm_level_price,
            ..raising
        },
        false => raising,
    }
}

pub fn raise_refusal(construction: Construction) -> Option<RaiseRefusal> {
    if matches!(construction.refinement, RefinementSlot::Offered(_)) {
        Some(RaiseRefusal::AwaitsRefinement)
    } else if awaits_specialization(construction) {
        Some(RaiseRefusal::AwaitsSpecialization)
    } else if awaits_doctrine(construction) {
        Some(RaiseRefusal::AwaitsDoctrine)
    } else if construction.level < MAX_CARD_LEVEL {
        Some(RaiseRefusal::NeedsCard)
    } else if construction.kind == ConstructionKind::House {
        Some(RaiseRefusal::HouseCapped)
    } else if construction.level == u8::MAX {
        Some(RaiseRefusal::Topped)
    } else {
        None
    }
}

pub fn validate_raise(
    board: &Board,
    lot: Lot,
    gold: u32,
    balance: &RaiseBalance,
) -> Result<u32, RaiseRefusal> {
    let construction = board
        .construction(lot)
        .ok_or(RaiseRefusal::NothingToRaise)?;
    if let Some(refusal) = raise_refusal(construction) {
        return Err(refusal);
    }
    let price = raise_price(construction.level, balance);
    if gold < price {
        return Err(RaiseRefusal::NotEnoughGold);
    }
    Ok(price)
}

pub fn raise_gain(kind: ConstructionKind, balance: &Balance) -> String {
    let percent = percent(balance.constructions.raising.growth - 1.0);
    match kind {
        ConstructionKind::Barracks | ConstructionKind::Lancery | ConstructionKind::Archery => {
            format!("+{percent}% de vida e dano das tropas")
        }
        ConstructionKind::Monastery => format!("+{percent}% de vida e cura dos monges"),
        ConstructionKind::Tower => format!("+{percent}% de dano da Torre"),
        ConstructionKind::Market => {
            format!("+{} de ouro por dia", balance.board.market_income)
        }
        ConstructionKind::House => String::new(),
    }
}

pub fn levels_left(construction: Construction) -> u8 {
    let ceiling = match construction.kind {
        ConstructionKind::House => MAX_CARD_LEVEL,
        _ => u8::MAX,
    };
    ceiling.saturating_sub(construction.level)
}

pub fn gain_levels(construction: Construction, levels: u8, rng: &mut GameRng) -> Construction {
    let raised = Construction {
        level: construction.level + levels.min(levels_left(construction)),
        ..construction
    };
    match construction.level < REFINEMENT_LEVEL {
        true => offer_refinement(raised, rng),
        false => raised,
    }
}

pub fn raise_on_board(
    board: &mut Board,
    lot: Lot,
    levels: u8,
    rng: &mut GameRng,
) -> Option<ApexReached> {
    let before = board.construction(lot)?;
    let after = gain_levels(before, levels, rng);
    board.place(lot, after);
    apex_reached(lot, before, after)
}

fn raise_constructions(
    balance: Res<Balance>,
    loadout: Res<RunLoadout>,
    mut requests: PlanningOrders<RaiseConstruction>,
    mut board: ResMut<Board>,
    mut treasury: ResMut<Treasury>,
    mut rng: ResMut<GameRng>,
    mut reached: MessageWriter<ApexReached>,
) {
    let terms = raise_terms(&loadout, &balance);
    for &RaiseConstruction { lot } in requests.read() {
        if let Ok(price) = validate_raise(&board, lot, treasury.gold, &terms) {
            treasury.gold -= price;
            reached.write_batch(raise_on_board(&mut board, lot, 1, &mut rng));
            board.pay(lot, price);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::doctrines::Doctrine;
    use crate::board::levels::{ChooseSpecialization, Specialization};
    use crate::board::refinements::{ChooseRefinement, Refinement, pending_refinement};
    use crate::board::squads::SquadMember;
    use crate::board::{Squad, market_income, squad_for};
    use crate::cards::fusions::{Fusion, ripe_ingredient};
    use crate::cards::hand::RerollHand;
    use crate::core::sim::Sim;
    use crate::rounds::StartBattle;
    use crate::rounds::decisions::{PendingDecision, pending_decision};
    use crate::units::combat::{DamageScale, Health};

    const CENTER: Lot = Lot::new(1, 1);

    fn berserkers() -> Construction {
        Construction::specialized(ConstructionKind::Barracks, Specialization::Berserkers)
    }

    fn planning_with(construction: Construction, gold: u32) -> Sim {
        let mut sim = Sim::new_run();
        sim.step();
        sim.world_mut()
            .resource_mut::<Board>()
            .place(CENTER, construction);
        sim.world_mut().resource_mut::<Treasury>().gold = gold;
        sim.step();
        sim
    }

    #[test]
    fn in_a_small_realm_the_level_costs_its_share_rounded_up() {
        let mut sim = Sim::new_run_with(Omen::SmallRealm);
        sim.step();
        let balance = sim.resource::<Balance>();
        let terms = raise_terms(&sim.resource::<RunLoadout>(), &balance);
        let full = |level| raise_price(level, &balance.constructions.raising);
        assert_eq!([full(3), full(4)], [100, 135]);
        let share = balance.omens.small_realm_level_price;
        let cheaper = [100.0, 135.0].map(|price: f32| (price * share).round() as u32);
        assert_eq!([raise_price(3, &terms), raise_price(4, &terms)], cheaper);
        sim.world_mut()
            .resource_mut::<Board>()
            .place(CENTER, berserkers());
        sim.world_mut().resource_mut::<Treasury>().gold = cheaper[0] + 10;
        raise(&mut sim);
        assert_eq!(sim.resource::<Treasury>().gold, 10);
        let raised = sim.resource::<Board>().construction(CENTER).unwrap();
        assert_eq!(raised.level, 4);
    }

    fn raise(sim: &mut Sim) {
        sim.world_mut()
            .write_message(RaiseConstruction { lot: CENTER });
        sim.step();
        sim.step();
    }

    fn raised_to(sim: &Sim) -> (u8, u32) {
        let level = sim.resource::<Board>().construction(CENTER).unwrap().level;
        (level, sim.resource::<Treasury>().gold)
    }

    fn fielded(sim: &mut Sim) -> Vec<(f32, f32)> {
        sim.world_mut().write_message(StartBattle);
        for _ in 0..3 {
            sim.step();
        }
        sim.world_mut()
            .query_filtered::<(&Health, &DamageScale), With<SquadMember>>()
            .iter(sim.world())
            .map(|(health, damage)| (health.max, damage.0))
            .collect()
    }

    #[test]
    fn paying_raises_a_level_as_often_as_the_gold_allows() {
        let mut sim = planning_with(berserkers(), 260);
        raise(&mut sim);
        assert_eq!(raised_to(&sim), (4, 160));
        raise(&mut sim);
        assert_eq!(raised_to(&sim), (5, 25));
        raise(&mut sim);
        assert_eq!(raised_to(&sim), (5, 25));
    }

    fn gained(construction: Construction, levels: u8) -> Construction {
        gain_levels(construction, levels, &mut GameRng::seeded(3))
    }

    fn market(level: u8) -> Construction {
        Construction::at_level(ConstructionKind::Market, level)
    }

    #[test]
    fn free_levels_open_every_choice_they_reach() {
        let third = gained(Construction::new(ConstructionKind::Archery), 2);
        assert_eq!(third.level, 3);
        assert!(matches!(third.refinement, RefinementSlot::Offered(_)));
        assert!(awaits_specialization(third));
        let fourth = gained(
            Construction {
                refinement: third.refinement,
                ..Construction::at_level(ConstructionKind::Archery, 2)
            },
            2,
        );
        assert_eq!((fourth.level, fourth.refinement), (4, third.refinement));
        let fifth = gained(
            Construction {
                level: 4,
                ..berserkers()
            },
            1,
        );
        assert!(awaits_doctrine(fifth));
    }

    #[test]
    fn only_the_house_has_a_ceiling() {
        let house = |level| Construction::at_level(ConstructionKind::House, level);
        assert_eq!([1, 2, 3].map(|level| levels_left(house(level))), [2, 1, 0]);
        assert_eq!(gained(house(2), 2).level, 3);
        assert_eq!(gained(house(3), 1), house(3));
        assert_eq!(levels_left(market(3)), u8::MAX - 3);
        assert_eq!(gained(market(u8::MAX - 1), 2).level, u8::MAX);
    }

    fn grant_free_levels(sim: &mut Sim, levels: u8) -> Option<ApexReached> {
        let reached = sim
            .world_mut()
            .resource_scope(|world, mut board: Mut<Board>| {
                raise_on_board(
                    &mut board,
                    CENTER,
                    levels,
                    &mut world.resource_mut::<GameRng>(),
                )
            });
        sim.step();
        reached
    }

    #[test]
    fn free_levels_reaching_the_eighth_announce_the_apex_and_keep_the_legendary() {
        let fortress = Construction {
            level: 6,
            doctrine: Some(Doctrine::Thirst),
            legendary: Some(Fusion::IronFortress),
            ..berserkers()
        };
        let mut sim = planning_with(fortress, 0);
        assert_eq!(
            grant_free_levels(&mut sim, 2),
            Some(ApexReached {
                lot: CENTER,
                doctrine: Doctrine::Thirst
            })
        );
        let raised = sim.resource::<Board>().construction(CENTER);
        assert_eq!(
            raised,
            Some(Construction {
                level: 8,
                ..fortress
            })
        );
        assert_eq!(grant_free_levels(&mut sim, 1), None);
    }

    fn send<M: Message>(sim: &mut Sim, message: M) {
        sim.world_mut().write_message(message);
        sim.step();
        sim.step();
    }

    #[test]
    fn two_free_levels_open_two_choices_in_a_row_that_only_hold_the_battle() {
        let mut sim = planning_with(Construction::new(ConstructionKind::Barracks), 1_000);
        grant_free_levels(&mut sim, 2);
        let phase = |sim: &Sim| *sim.world().resource::<State<RunPhase>>().get();
        assert_eq!(
            pending_decision(sim.world()),
            Some(PendingDecision::Refinement)
        );
        send(&mut sim, RerollHand);
        assert!(sim.resource::<Treasury>().gold < 1_000);
        send(&mut sim, StartBattle);
        assert_eq!(phase(&sim), RunPhase::Planning);
        let (lot, _, [refinement, _]) = pending_refinement(&sim.resource::<Board>()).unwrap();
        send(&mut sim, ChooseRefinement { lot, refinement });
        assert_eq!(
            pending_decision(sim.world()),
            Some(PendingDecision::Specialization)
        );
        send(
            &mut sim,
            ChooseSpecialization {
                lot,
                specialization: Specialization::Berserkers,
            },
        );
        send(&mut sim, StartBattle);
        assert_eq!(phase(&sim), RunPhase::Battle);
    }

    #[test]
    fn a_paid_level_fields_the_same_number_of_stronger_troops() {
        let third = fielded(&mut planning_with(berserkers(), 0));
        let mut sim = planning_with(berserkers(), 100);
        raise(&mut sim);
        let fourth = fielded(&mut sim);
        assert!(!third.is_empty());
        assert_eq!(third.len(), fourth.len());
        assert!((fourth[0].0 / third[0].0 - 1.25).abs() < 1e-3);
        assert!((fourth[0].1 / third[0].1 - 1.25).abs() < 1e-3);
    }

    #[test]
    fn houses_low_levels_and_pending_choices_do_not_rise() {
        let offered = Construction {
            refinement: RefinementSlot::Offered([Refinement::Income, Refinement::KillGold]),
            ..Construction::at_level(ConstructionKind::Market, 3)
        };
        let refused = [
            (
                Construction::at_level(ConstructionKind::House, 3),
                RaiseRefusal::HouseCapped,
            ),
            (
                Construction::at_level(ConstructionKind::House, 2),
                RaiseRefusal::NeedsCard,
            ),
            (
                Construction::at_level(ConstructionKind::Market, 2),
                RaiseRefusal::NeedsCard,
            ),
            (offered, RaiseRefusal::AwaitsRefinement),
            (
                Construction::at_level(ConstructionKind::Tower, 3),
                RaiseRefusal::AwaitsSpecialization,
            ),
        ];
        for (construction, refusal) in refused {
            let mut sim = planning_with(construction, 1_000);
            assert_eq!(
                validate_raise(
                    &sim.resource::<Board>(),
                    CENTER,
                    1_000,
                    &RaiseBalance::default()
                ),
                Err(refusal)
            );
            assert!(!refusal.text().is_empty());
            raise(&mut sim);
            assert_eq!(raised_to(&sim), (construction.level, 1_000));
        }
    }

    #[test]
    fn levels_are_not_sold_during_the_battle() {
        let mut sim = planning_with(berserkers(), 1_000);
        fielded(&mut sim);
        raise(&mut sim);
        assert_eq!(raised_to(&sim), (3, 1_000));
    }

    #[test]
    fn the_fourth_level_costs_a_hundred_and_each_next_a_third_more() {
        let prices = [3, 4, 5, 10].map(|level| raise_price(level, &RaiseBalance::default()));
        assert_eq!(prices, [100, 135, 180, 815]);
        let board = Board::new(UVec2::new(3, 3));
        assert_eq!(
            validate_raise(&board, CENTER, 1_000, &RaiseBalance::default()),
            Err(RaiseRefusal::NothingToRaise)
        );
    }

    #[test]
    fn the_highest_level_there_is_refuses_to_charge() {
        let topped = Construction {
            level: u8::MAX,
            doctrine: Some(Doctrine::Thirst),
            ..berserkers()
        };
        let mut sim = planning_with(topped, u32::MAX);
        raise(&mut sim);
        assert_eq!(raised_to(&sim), (u8::MAX, u32::MAX));
        assert_eq!(raise_refusal(topped), Some(RaiseRefusal::Topped));
    }

    #[test]
    fn a_transformed_building_rises_and_keeps_its_legendary() {
        let fortress = Construction {
            legendary: Some(Fusion::IronFortress),
            ..berserkers()
        };
        let mut sim = planning_with(fortress, 100);
        raise(&mut sim);
        assert_eq!(
            sim.resource::<Board>().construction(CENTER),
            Some(Construction {
                level: 4,
                ..fortress
            })
        );
    }

    #[test]
    fn paid_levels_still_serve_as_ingredients() {
        assert!(ripe_ingredient(Construction {
            level: 6,
            ..berserkers()
        }));
    }

    #[test]
    fn a_paid_market_level_adds_income_and_squads_stop_growing() {
        let balance = Balance::default().board;
        let board_with = |construction| {
            let mut board = Board::new(UVec2::new(3, 3));
            board.place(CENTER, construction);
            board
        };
        let market = |level| {
            let market = Construction::at_level(ConstructionKind::Market, level);
            market_income(&board_with(market), &balance)
        };
        assert_eq!((market(3), market(4), market(6)), (45, 60, 90));
        let size = |level| {
            let barracks = Construction::at_level(ConstructionKind::Barracks, level);
            squad_for(&board_with(barracks), CENTER, &balance).map(|Squad { size, .. }| size)
        };
        assert_eq!((size(3), size(9)), (Some(7), Some(7)));
    }

    #[test]
    fn the_gain_names_what_grows() {
        let balance = Balance::default();
        assert_eq!(
            raise_gain(ConstructionKind::Archery, &balance),
            "+25% de vida e dano das tropas"
        );
        assert_eq!(
            raise_gain(ConstructionKind::Monastery, &balance),
            "+25% de vida e cura dos monges"
        );
        assert_eq!(
            raise_gain(ConstructionKind::Market, &balance),
            "+15 de ouro por dia"
        );
    }
}
