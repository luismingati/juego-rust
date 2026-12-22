use bevy::prelude::*;

use crate::board::doctrines::{ApexReached, apex_reached, awaits_doctrine};
use crate::board::levels::awaits_specialization;
use crate::board::refinements::RefinementSlot;
use crate::board::{Board, Construction, ConstructionKind, Lot, MAX_CARD_LEVEL};
use crate::core::balance::Balance;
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

fn raise_constructions(
    balance: Res<Balance>,
    loadout: Res<RunLoadout>,
    mut requests: PlanningOrders<RaiseConstruction>,
    mut board: ResMut<Board>,
    mut treasury: ResMut<Treasury>,
    mut reached: MessageWriter<ApexReached>,
) {
    let terms = raise_terms(&loadout, &balance);
    for &RaiseConstruction { lot } in requests.read() {
        let price = validate_raise(&board, lot, treasury.gold, &terms);
        let (Ok(price), Some(construction)) = (price, board.construction(lot)) else {
            continue;
        };
        treasury.gold -= price;
        let raised = Construction {
            level: construction.level + 1,
            ..construction
        };
        board.place(lot, raised);
        reached.write_batch(apex_reached(lot, construction, raised));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::doctrines::Doctrine;
    use crate::board::levels::Specialization;
    use crate::board::refinements::Refinement;
    use crate::board::squads::SquadMember;
    use crate::board::{Squad, market_income, squad_for};
    use crate::cards::fusions::{Fusion, ripe_ingredient};
    use crate::core::sim::Sim;
    use crate::rounds::StartBattle;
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
    fn in_a_small_realm_the_level_costs_half_rounded_up() {
        let mut sim = Sim::new_run_with(Omen::SmallRealm);
        sim.step();
        let balance = sim.resource::<Balance>();
        let terms = raise_terms(&sim.resource::<RunLoadout>(), &balance);
        let full = |level| raise_price(level, &balance.constructions.raising);
        assert_eq!([full(3), full(4)], [100, 135]);
        assert_eq!([raise_price(3, &terms), raise_price(4, &terms)], [50, 68]);
        sim.world_mut()
            .resource_mut::<Board>()
            .place(CENTER, berserkers());
        sim.world_mut().resource_mut::<Treasury>().gold = 60;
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
