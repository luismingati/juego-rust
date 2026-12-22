use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::board::doctrines::awaits_doctrine;
use crate::board::levels::awaits_specialization;
use crate::board::refinements::RefinementSlot;
use crate::board::{Board, Lot, LotContent};
use crate::core::balance::Balance;
use crate::economy::Treasury;
use crate::game::GameSet;
use crate::rounds::RunPhase;
use crate::rounds::decisions::PlanningOrders;
use crate::rounds::restart::RunSetup;

pub struct DemolitionPlugin;

impl Plugin for DemolitionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Demolitions>()
            .add_message::<Demolish>()
            .add_message::<Demolished>()
            .add_systems(RunSetup, forget_demolitions)
            .add_systems(
                FixedUpdate,
                demolish_on_request
                    .in_set(GameSet::Orders)
                    .run_if(in_state(RunPhase::Planning)),
            );
    }
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Demolish {
    pub lot: Lot,
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Demolished {
    pub lot: Lot,
    pub fought: bool,
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Demolitions {
    pub counted: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DemolitionBalance {
    pub refund_percent: u32,
}

impl Default for DemolitionBalance {
    fn default() -> Self {
        Self { refund_percent: 50 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refund {
    Share,
    Whole,
    Nothing,
}

impl Refund {
    pub fn of(self, paid: u32, balance: &DemolitionBalance) -> u32 {
        match self {
            Self::Share => (u64::from(paid) * u64::from(balance.refund_percent) / 100) as u32,
            Self::Whole => paid,
            Self::Nothing => 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DemolishRefusal {
    OutsideBoard,
    EmptyLot,
    Rooted,
    AwaitsRefinement,
    AwaitsSpecialization,
    AwaitsDoctrine,
}

impl DemolishRefusal {
    pub fn text(self) -> &'static str {
        match self {
            Self::OutsideBoard => "Fora do Tabuleiro",
            Self::EmptyLot => "Não há nada para demolir neste Lote",
            Self::Rooted => "Construção Fincada: não pode ser demolida",
            Self::AwaitsRefinement => "Escolha antes o Aprimoramento",
            Self::AwaitsSpecialization => "Escolha antes a Especialização",
            Self::AwaitsDoctrine => "Escolha antes a Doutrina",
        }
    }
}

pub fn validate_demolition(board: &Board, lot: Lot) -> Result<(), DemolishRefusal> {
    if !board.contains(lot) {
        return Err(DemolishRefusal::OutsideBoard);
    }
    if board.is_rooted(lot) {
        return Err(DemolishRefusal::Rooted);
    }
    match board.content(lot) {
        None => Err(DemolishRefusal::EmptyLot),
        Some(LotContent::Upgrade(_)) => Ok(()),
        Some(LotContent::Construction(construction)) => {
            if matches!(construction.refinement, RefinementSlot::Offered(_)) {
                Err(DemolishRefusal::AwaitsRefinement)
            } else if awaits_specialization(construction) {
                Err(DemolishRefusal::AwaitsSpecialization)
            } else if awaits_doctrine(construction) {
                Err(DemolishRefusal::AwaitsDoctrine)
            } else {
                Ok(())
            }
        }
    }
}

#[derive(SystemParam)]
pub struct Demolisher<'w> {
    balance: Res<'w, Balance>,
    demolitions: ResMut<'w, Demolitions>,
    demolished: MessageWriter<'w, Demolished>,
}

impl Demolisher<'_> {
    pub fn demolish(
        &mut self,
        board: &mut Board,
        treasury: &mut Treasury,
        lot: Lot,
        refund: Refund,
    ) -> bool {
        if validate_demolition(board, lot).is_err() {
            return false;
        }
        self.raze(board, treasury, lot, refund);
        true
    }

    pub fn raze(&mut self, board: &mut Board, treasury: &mut Treasury, lot: Lot, refund: Refund) {
        let record = board.clear(lot);
        treasury.earn(refund.of(record.paid, &self.balance.board.demolition));
        if record.fought() {
            self.demolitions.counted += 1;
            board.ruin(lot);
        }
        self.demolished.write(Demolished {
            lot,
            fought: record.fought(),
        });
    }
}

fn demolish_on_request(
    mut requests: PlanningOrders<Demolish>,
    mut board: ResMut<Board>,
    mut treasury: ResMut<Treasury>,
    mut demolisher: Demolisher,
) {
    for &Demolish { lot } in requests.read() {
        demolisher.demolish(&mut board, &mut treasury, lot, Refund::Share);
    }
}

fn forget_demolitions(mut demolitions: ResMut<Demolitions>) {
    *demolitions = Demolitions::default();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::influence::UpgradeKind;
    use crate::board::levels::MoveConstruction;
    use crate::board::plans::PlanKind;
    use crate::board::plans::tests::sketch;
    use crate::board::raising::RaiseConstruction;
    use crate::board::refinements::Refinement;
    use crate::board::terrain::Terrain;
    use crate::board::{Construction, ConstructionKind, squad_for};
    use crate::cards::CardId;
    use crate::cards::decrees::{Decree, Decrees};
    use crate::cards::fusions::{Fusion, FusionRecord};
    use crate::cards::hand::{Hand, PlayCard};
    use crate::cards::reserve::{PlayReserved, Reserve};
    use crate::cards::seals::Landing;
    use crate::cards::{Refusal, card_price};
    use crate::core::sim::Sim;
    use crate::rounds::restart::RestartRun;
    use crate::rounds::{StartBattle, WaveEnemy};
    use crate::units::combat::Health;

    const CORNER: Lot = Lot::new(0, 0);
    const OTHER: Lot = Lot::new(2, 2);
    const CENTER: Lot = Lot::new(1, 1);

    fn planning() -> Sim {
        let mut sim = Sim::new_run();
        sim.step();
        sim.world_mut().resource_mut::<Treasury>().gold = 10_000;
        sim
    }

    fn gold(sim: &Sim) -> u32 {
        sim.resource::<Treasury>().gold
    }

    fn send<M: Message>(sim: &mut Sim, message: M) {
        sim.world_mut().write_message(message);
        sim.step();
        sim.step();
    }

    fn play(sim: &mut Sim, card: CardId, lot: Lot) {
        *sim.world_mut().resource_mut::<Hand>() = Hand::dealt(vec![card]);
        send(
            sim,
            PlayCard {
                slot_in_hand: 0,
                lot: Some(lot),
            },
        );
    }

    fn price(sim: &Sim, card: CardId) -> u32 {
        card_price(card, Landing::Fresh, &sim.resource::<Balance>().cards)
    }

    fn refund(sim: &mut Sim, lot: Lot) -> u32 {
        let before = gold(sim);
        send(sim, Demolish { lot });
        gold(sim) - before
    }

    fn ripe(kind: ConstructionKind) -> Construction {
        let specialization = crate::board::levels::specialization_options(kind).unwrap()[0];
        Construction {
            refinement: RefinementSlot::Chosen(Refinement::Reach),
            ..Construction::specialized(kind, specialization)
        }
    }

    fn fight(sim: &mut Sim) {
        send(sim, StartBattle);
        let phase = |sim: &Sim| *sim.world().resource::<State<RunPhase>>().get();
        let cleared = sim.run_until(120.0, |sim| {
            let enemies: Vec<Entity> = sim
                .world_mut()
                .query_filtered::<Entity, With<WaveEnemy>>()
                .iter(sim.world())
                .collect();
            for enemy in enemies {
                sim.edit::<Health>(enemy, |health| health.current = 0.0);
            }
            phase(sim) == RunPhase::Spoils
        });
        assert!(cleared);
        sim.world_mut()
            .write_message(crate::rounds::enemy_choice::ChooseFaction { option: 0 });
        assert!(sim.run_until(10.0, |sim| phase(sim) == RunPhase::Planning));
        sim.step();
    }

    #[test]
    fn the_refund_is_half_rounded_down_all_or_nothing() {
        let balance = DemolitionBalance::default();
        assert_eq!(Refund::Share.of(75, &balance), 37);
        assert_eq!(Refund::Whole.of(75, &balance), 75);
        assert_eq!(Refund::Nothing.of(75, &balance), 0);
        assert_eq!(Refund::Share.of(u32::MAX, &balance), u32::MAX / 2);
    }

    #[test]
    fn a_lot_is_refused_when_empty_outside_or_awaiting_a_choice() {
        let mut board = Board::starting();
        let check = |board: &Board, lot| validate_demolition(board, lot);
        assert_eq!(check(&board, CENTER), Ok(()));
        assert_eq!(check(&board, CORNER), Err(DemolishRefusal::EmptyLot));
        assert_eq!(
            check(&board, Lot::new(3, 0)),
            Err(DemolishRefusal::OutsideBoard)
        );
        board.place_upgrade(CORNER, UpgradeKind::Forge);
        assert_eq!(check(&board, CORNER), Ok(()));
        let offered = [Refinement::Reach, Refinement::Reach];
        board.place(
            CORNER,
            Construction {
                refinement: RefinementSlot::Offered(offered),
                ..Construction::at_level(ConstructionKind::Archery, 2)
            },
        );
        assert_eq!(
            check(&board, CORNER),
            Err(DemolishRefusal::AwaitsRefinement)
        );
        let mut young = ripe(ConstructionKind::Archery);
        young.specialization = None;
        board.place(CORNER, young);
        assert_eq!(
            check(&board, CORNER),
            Err(DemolishRefusal::AwaitsSpecialization)
        );
        board.place(
            CORNER,
            Construction {
                level: 5,
                ..ripe(ConstructionKind::Archery)
            },
        );
        assert_eq!(check(&board, CORNER), Err(DemolishRefusal::AwaitsDoctrine));
    }

    #[test]
    fn demolishing_gives_back_half_of_the_card_and_levels_and_frees_the_lot() {
        let mut sim = planning();
        let tower = price(&sim, CardId::Tower);
        play(&mut sim, CardId::Tower, CORNER);
        play(&mut sim, CardId::Tower, CORNER);
        let mut raised = ripe(ConstructionKind::Tower);
        sim.world_mut()
            .resource_mut::<Board>()
            .place(CORNER, raised);
        send(&mut sim, RaiseConstruction { lot: CORNER });
        raised.level = 4;
        let board = sim.resource::<Board>();
        assert_eq!(board.construction(CORNER), Some(raised));
        let raise = sim.resource::<Balance>().constructions.raising.price.base;
        assert_eq!(board.record(CORNER).paid, 2 * tower + raise);
        assert_eq!(refund(&mut sim, CORNER), (2 * tower + raise) / 2);
        assert!(sim.resource::<Board>().is_free(CORNER));
        assert_eq!(sim.resource::<Board>().record(CORNER), Default::default());
    }

    #[test]
    fn the_starting_building_only_gives_back_half_of_its_paid_levels() {
        let mut sim = planning();
        assert_eq!(sim.resource::<Board>().record(CENTER).paid, 0);
        play(&mut sim, CardId::Barracks, CENTER);
        let card = price(&sim, CardId::Barracks);
        let mut board = sim.world_mut().resource_mut::<Board>();
        let grown = Construction {
            refinement: RefinementSlot::Chosen(Refinement::Reach),
            ..board.construction(CENTER).unwrap()
        };
        board.place(CENTER, grown);
        assert_eq!(refund(&mut sim, CENTER), card / 2);
    }

    #[test]
    fn moving_and_expanding_keep_what_was_paid_and_the_move_is_not_refunded() {
        let mut sim = planning();
        play(&mut sim, CardId::Tower, CORNER);
        send(
            &mut sim,
            MoveConstruction {
                from: CORNER,
                to: CENTER,
            },
        );
        play(&mut sim, CardId::Expand, CENTER);
        let board = sim.resource::<Board>();
        assert_eq!(board.record(CENTER).paid, price(&sim, CardId::Tower));
        assert_eq!(board.record(CORNER).paid, 0);
        let half = price(&sim, CardId::Tower) / 2;
        assert_eq!(refund(&mut sim, CENTER), half);
    }

    #[test]
    fn a_pending_choice_leaves_the_lot_as_it_is() {
        let mut sim = planning();
        play(&mut sim, CardId::Barracks, CENTER);
        let board = sim.resource::<Board>();
        assert!(board.construction(CENTER).unwrap().level == 2);
        assert_eq!(refund(&mut sim, CENTER), 0);
        assert_eq!(sim.resource::<Board>(), board);
    }

    #[test]
    fn only_what_already_fought_counts_as_a_demolition() {
        let mut sim = planning();
        play(&mut sim, CardId::Tower, CORNER);
        fight(&mut sim);
        play(&mut sim, CardId::Tower, OTHER);
        let mut cursor = sim
            .world()
            .resource::<Messages<Demolished>>()
            .get_cursor_current();
        for (lot, fought, counted) in [(OTHER, false, 0), (CORNER, true, 1)] {
            send(&mut sim, Demolish { lot });
            assert_eq!(sim.resource::<Demolitions>().counted, counted);
            let told: Vec<Demolished> = cursor
                .read(sim.world().resource::<Messages<Demolished>>())
                .copied()
                .collect();
            assert_eq!(told, [Demolished { lot, fought }]);
        }
        send(&mut sim, RestartRun);
        sim.begin_run();
        assert_eq!(sim.resource::<Demolitions>().counted, 0);
    }

    #[test]
    fn a_level_on_the_same_day_does_not_erase_the_battle() {
        let mut sim = planning();
        fight(&mut sim);
        play(&mut sim, CardId::Barracks, CENTER);
        assert!(sim.resource::<Board>().record(CENTER).fought());
    }

    #[test]
    fn the_battle_goes_on_without_any_building() {
        let mut sim = planning();
        send(&mut sim, Demolish { lot: CENTER });
        assert!(
            sim.resource::<Board>()
                .lots()
                .all(|lot| sim.resource::<Board>().is_free(lot))
        );
        send(&mut sim, StartBattle);
        assert!(sim.run_until(60.0, |sim| {
            *sim.world().resource::<State<RunPhase>>().get() != RunPhase::Battle
        }));
    }

    #[test]
    fn a_demolished_upgrade_gives_half_of_the_card_and_takes_its_bonus() {
        use crate::board::influence::upgrades_affecting;
        let mut sim = planning();
        let beside = Lot::new(0, 1);
        play(&mut sim, CardId::Forge, beside);
        let boosted = |sim: &Sim| upgrades_affecting(&sim.resource::<Board>(), CENTER).len();
        assert_eq!(boosted(&sim), 1);
        let half = price(&sim, CardId::Forge) / 2;
        assert_eq!(refund(&mut sim, beside), half);
        assert_eq!(boosted(&sim), 0);
    }

    #[test]
    fn a_new_arena_starts_from_zero_after_the_old_one_falls() {
        let mut sim = planning();
        play(&mut sim, CardId::Arena, CORNER);
        sim.world_mut()
            .resource_mut::<Board>()
            .feed_upgrade(CORNER, 40);
        send(&mut sim, Demolish { lot: CORNER });
        play(&mut sim, CardId::Arena, CORNER);
        let board = sim.resource::<Board>();
        assert_eq!(board.placed_upgrade(CORNER).unwrap().growth, 0);
    }

    fn with_eternal_rain_ingredients(sim: &mut Sim) {
        let mut board = sim.world_mut().resource_mut::<Board>();
        board.place(CORNER, ripe(ConstructionKind::Archery));
        board.place_upgrade(OTHER, UpgradeKind::Lighthouse);
    }

    #[test]
    fn a_demolished_legendary_gives_back_half_of_everything_and_never_returns() {
        let mut sim = planning();
        with_eternal_rain_ingredients(&mut sim);
        play(&mut sim, CardId::EternalRain, CORNER);
        let half = price(&sim, CardId::EternalRain) / 2;
        assert_eq!(refund(&mut sim, CORNER), half);
        with_eternal_rain_ingredients(&mut sim);
        let record = sim.resource::<FusionRecord>();
        assert!(record.status(Fusion::EternalRain).played);
        fight(&mut sim);
        assert_eq!(sim.resource::<Hand>().legendary(), None);
    }

    #[test]
    fn a_legendary_waits_for_every_ingredient_and_wakes_up_when_it_returns() {
        for gone in [CORNER, OTHER] {
            let mut sim = planning();
            with_eternal_rain_ingredients(&mut sim);
            sim.world_mut()
                .insert_resource(Reserve::holding(&[Some(CardId::EternalRain)]));
            send(&mut sim, Demolish { lot: gone });
            let order = PlayReserved {
                space: 0,
                lot: Some(CORNER),
            };
            send(&mut sim, order);
            assert!(sim.resource::<Reserve>().holds(CardId::EternalRain));
            with_eternal_rain_ingredients(&mut sim);
            send(&mut sim, order);
            assert!(!sim.resource::<Reserve>().holds(CardId::EternalRain));
            let board = sim.resource::<Board>();
            assert_eq!(board.legendary(CORNER), Some(Fusion::EternalRain));
        }
    }

    #[test]
    fn the_refusal_names_the_missing_ingredient() {
        use crate::cards::{CardCollection, Kingdom, playable_somewhere};
        let mut board = Board::starting();
        board.place_upgrade(CORNER, UpgradeKind::Graveyard);
        let collection = CardCollection::default();
        let check = |decrees: &Decrees, board: &Board| {
            let kingdom = Kingdom {
                board,
                collection: &collection,
                decrees,
                castle_wounded: false,
                rules: crate::cards::run_rules::RunRules::STANDARD,
                dawn: crate::rounds::second_dawn::SecondDawn::default(),
            };
            playable_somewhere(CardId::MartyrLegion, &kingdom)
        };
        let ready = Decrees::with(&[Decree::ExplosiveDeath]);
        assert_eq!(check(&ready, &board), Ok(()));
        assert_eq!(
            check(&Decrees::default(), &board),
            Err(Refusal::MissingIngredient)
        );
        assert_eq!(
            check(&ready, &Board::starting()),
            Err(Refusal::MissingIngredient)
        );
    }

    fn planning_on(rows: &[&str]) -> Sim {
        let mut sim = planning();
        sim.world_mut().insert_resource(sketch(rows));
        sim.step();
        sim
    }

    #[test]
    fn demolishing_the_middle_of_a_row_takes_its_bonus_but_not_its_level() {
        let mut sim = planning_on(&["...", "...", "qqq"]);
        sim.world_mut()
            .resource_mut::<Board>()
            .raise_plan(PlanKind::Row);
        let edge = Lot::new(0, 0);
        let damage = |sim: &Sim| {
            let balance = sim.resource::<Balance>();
            let board = sim.resource::<Board>();
            squad_for(&board, edge, &balance.board).map(|squad| squad.boost.damage)
        };
        assert_eq!(damage(&sim), Some(0.4_f32 + 0.2));
        send(
            &mut sim,
            Demolish {
                lot: Lot::new(1, 0),
            },
        );
        assert_eq!(damage(&sim), Some(0.0));
        assert_eq!(sim.resource::<Board>().plan_level(PlanKind::Row), 1);
        fight(&mut sim);
        play(&mut sim, CardId::Barracks, Lot::new(1, 0));
        assert_eq!(damage(&sim), Some(0.4_f32 + 0.2));
    }

    #[test]
    fn the_terrain_outlives_the_building_and_serves_the_next_one() {
        let mut sim = planning_on(&["....", "....", "...q"]);
        let lot = Lot::new(3, 0);
        sim.world_mut()
            .resource_mut::<Board>()
            .set_terrains([(lot, Terrain::Pasture)].into());
        let troops = |sim: &Sim| {
            let balance = sim.resource::<Balance>();
            squad_for(&sim.resource::<Board>(), lot, &balance.board).map(|squad| squad.size)
        };
        let grazing = troops(&sim);
        send(&mut sim, Demolish { lot });
        assert_eq!(troops(&sim), None);
        assert_eq!(sim.resource::<Board>().terrain(lot), Some(Terrain::Pasture));
        play(&mut sim, CardId::Barracks, lot);
        assert_eq!(troops(&sim), grazing);
        sim.world_mut()
            .resource_mut::<Board>()
            .set_terrains(Default::default());
        assert_eq!(troops(&sim).map(|size| size + 1), grazing);
    }
}
