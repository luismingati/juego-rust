use bevy::prelude::*;

use crate::board::influence::{UpgradeBoost, upgrade_boost};
use crate::board::levels::pending_specialization;
use crate::board::{Board, BoardBalance, Construction, ConstructionKind, Lot, raised};
use crate::core::rng::GameRng;
use crate::game::GameSet;
use crate::rounds::RunPhase;

pub struct RefinementsPlugin;

impl Plugin for RefinementsPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<ChooseRefinement>().add_systems(
            FixedUpdate,
            choose_refinements
                .in_set(GameSet::Orders)
                .run_if(in_state(RunPhase::Planning)),
        );
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RefinementSlot {
    #[default]
    Unoffered,
    Offered([Refinement; 2]),
    Chosen(Refinement),
}

impl RefinementSlot {
    pub fn chosen(self) -> Option<Refinement> {
        match self {
            Self::Chosen(refinement) => Some(refinement),
            Self::Unoffered | Self::Offered(_) => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Refinement {
    ExtraTroop,
    Health,
    Weight,
    Damage,
    Cadence,
    Reach,
    Healing,
}

impl Refinement {
    pub fn name(self) -> &'static str {
        match self {
            Self::ExtraTroop => "Reforço",
            Self::Health => "Armadura",
            Self::Weight => "Muralha de escudos",
            Self::Damage => "Fio afiado",
            Self::Cadence => "Ritmo",
            Self::Reach => "Alcance longo",
            Self::Healing => "Fé",
        }
    }
}

pub fn refinement_text(
    refinement: Refinement,
    kind: ConstructionKind,
    balance: &RefinementBalance,
) -> String {
    let percent = |fraction: f32| (fraction * 100.0).round() as i32;
    match refinement {
        Refinement::ExtraTroop if kind == ConstructionKind::Monastery => {
            format!("+{} monge no Esquadrão", balance.extra_troops)
        }
        Refinement::ExtraTroop => format!("+{} tropa no Esquadrão", balance.extra_troops),
        Refinement::Health => format!("+{}% de vida", percent(balance.health)),
        Refinement::Weight => format!("+{} de Peso no choque", balance.weight.round() as i32),
        Refinement::Damage => format!("+{}% de dano", percent(balance.damage)),
        Refinement::Cadence => format!("+{}% de cadência", percent(balance.cadence)),
        Refinement::Reach => format!("+{}% de alcance", percent(balance.reach_for(kind))),
        Refinement::Healing => format!("+{}% de cura", percent(balance.healing)),
    }
}

pub fn refinement_set(kind: ConstructionKind) -> Option<[Refinement; 3]> {
    use Refinement::*;
    match kind {
        ConstructionKind::Barracks => Some([ExtraTroop, Health, Weight]),
        ConstructionKind::Lancery => Some([ExtraTroop, Damage, Reach]),
        ConstructionKind::Archery => Some([ExtraTroop, Cadence, Reach]),
        ConstructionKind::Monastery => Some([ExtraTroop, Healing, Reach]),
        ConstructionKind::Tower => Some([Damage, Cadence, Reach]),
        ConstructionKind::Market | ConstructionKind::House => None,
    }
}

pub fn roll_refinements(kind: ConstructionKind, rng: &mut GameRng) -> Option<[Refinement; 2]> {
    let set = refinement_set(kind)?;
    let first = rng.below(set.len());
    let second = (first + 1 + rng.below(set.len() - 1)) % set.len();
    Some([set[first], set[second]])
}

pub fn level_up(
    current: Option<Construction>,
    kind: ConstructionKind,
    rng: &mut GameRng,
) -> Construction {
    offer_refinement(raised(current, kind), rng)
}

pub fn offer_refinement(construction: Construction, rng: &mut GameRng) -> Construction {
    if construction.level < REFINEMENT_LEVEL || construction.refinement != RefinementSlot::Unoffered
    {
        return construction;
    }
    match roll_refinements(construction.kind, rng) {
        Some(pair) => Construction {
            refinement: RefinementSlot::Offered(pair),
            ..construction
        },
        None => construction,
    }
}

pub const REFINEMENT_LEVEL: u8 = 2;

pub fn pending_refinement(board: &Board) -> Option<(Lot, Construction, [Refinement; 2])> {
    board
        .constructions()
        .find_map(|(lot, construction)| match construction.refinement {
            RefinementSlot::Offered(pair) => Some((lot, construction, pair)),
            RefinementSlot::Unoffered | RefinementSlot::Chosen(_) => None,
        })
}

pub fn refine(construction: Construction, choice: Refinement) -> Option<Construction> {
    let RefinementSlot::Offered(pair) = construction.refinement else {
        return None;
    };
    pair.contains(&choice).then_some(Construction {
        refinement: RefinementSlot::Chosen(choice),
        ..construction
    })
}

#[derive(Clone, Debug, PartialEq)]
pub struct RefinementBalance {
    pub extra_troops: u32,
    pub health: f32,
    pub weight: f32,
    pub damage: f32,
    pub cadence: f32,
    pub reach: f32,
    pub lancery_reach: f32,
    pub healing: f32,
}

impl Default for RefinementBalance {
    fn default() -> Self {
        Self {
            extra_troops: 1,
            health: 0.2,
            weight: 2.0,
            damage: 0.2,
            cadence: 0.2,
            reach: 0.2,
            lancery_reach: 0.15,
            healing: 0.25,
        }
    }
}

impl RefinementBalance {
    pub fn reach_for(&self, kind: ConstructionKind) -> f32 {
        match kind {
            ConstructionKind::Lancery => self.lancery_reach,
            _ => self.reach,
        }
    }
}

pub fn refinement_boost(construction: Construction, balance: &RefinementBalance) -> UpgradeBoost {
    let none = UpgradeBoost::default();
    match construction.refinement.chosen() {
        Some(Refinement::Health) => UpgradeBoost {
            health: balance.health,
            ..none
        },
        Some(Refinement::Weight) => UpgradeBoost {
            weight: balance.weight,
            ..none
        },
        Some(Refinement::Damage) => UpgradeBoost {
            damage: balance.damage,
            ..none
        },
        Some(Refinement::Cadence) => UpgradeBoost {
            cadence: balance.cadence,
            ..none
        },
        Some(Refinement::Reach) => UpgradeBoost {
            range: balance.reach_for(construction.kind),
            ..none
        },
        Some(Refinement::Healing) => UpgradeBoost {
            heal: balance.healing,
            ..none
        },
        Some(Refinement::ExtraTroop) | None => none,
    }
}

pub fn refinement_troops(construction: Construction, balance: &RefinementBalance) -> u32 {
    match construction.refinement.chosen() {
        Some(Refinement::ExtraTroop) => balance.extra_troops,
        _ => 0,
    }
}

pub fn construction_boost(board: &Board, lot: Lot, balance: &BoardBalance) -> UpgradeBoost {
    let upgrades = upgrade_boost(board, lot, &balance.upgrades);
    board.construction(lot).map_or(upgrades, |construction| {
        upgrades.plus(refinement_boost(construction, &balance.refinements))
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PendingDecision {
    Refinement,
    Specialization,
}

impl PendingDecision {
    pub fn hint(self) -> &'static str {
        match self {
            Self::Refinement => "Escolha o Aprimoramento antes de batalhar",
            Self::Specialization => "Escolha a Especialização antes de batalhar",
        }
    }
}

pub fn pending_decision(board: &Board) -> Option<PendingDecision> {
    if pending_refinement(board).is_some() {
        Some(PendingDecision::Refinement)
    } else if pending_specialization(board).is_some() {
        Some(PendingDecision::Specialization)
    } else {
        None
    }
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChooseRefinement {
    pub lot: Lot,
    pub refinement: Refinement,
}

fn choose_refinements(mut requests: MessageReader<ChooseRefinement>, mut board: ResMut<Board>) {
    for &ChooseRefinement { lot, refinement } in requests.read() {
        let chosen = board
            .construction(lot)
            .and_then(|current| refine(current, refinement));
        if let Some(chosen) = chosen {
            board.place(lot, chosen);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::{Board, STARTING_SIZE};

    #[test]
    fn troop_buildings_and_the_tower_have_three_refinements_each() {
        use Refinement::*;
        assert_eq!(
            refinement_set(ConstructionKind::Barracks),
            Some([ExtraTroop, Health, Weight])
        );
        assert_eq!(
            refinement_set(ConstructionKind::Lancery),
            Some([ExtraTroop, Damage, Reach])
        );
        assert_eq!(
            refinement_set(ConstructionKind::Archery),
            Some([ExtraTroop, Cadence, Reach])
        );
        assert_eq!(
            refinement_set(ConstructionKind::Monastery),
            Some([ExtraTroop, Healing, Reach])
        );
        assert_eq!(
            refinement_set(ConstructionKind::Tower),
            Some([Damage, Cadence, Reach])
        );
        assert_eq!(refinement_set(ConstructionKind::Market), None);
        assert_eq!(refinement_set(ConstructionKind::House), None);
    }

    fn archery_offer() -> [Refinement; 2] {
        [Refinement::Cadence, Refinement::Reach]
    }

    #[test]
    fn reaching_level_two_stores_the_rolled_pair_and_later_levels_keep_it() {
        let mut rng = GameRng::seeded(5);
        let first = level_up(None, ConstructionKind::Archery, &mut rng);
        assert_eq!(first.refinement, RefinementSlot::Unoffered);
        let second = level_up(Some(first), ConstructionKind::Archery, &mut rng);
        let RefinementSlot::Offered(pair) = second.refinement else {
            panic!("no offer: {second:?}");
        };
        let third = level_up(Some(second), ConstructionKind::Archery, &mut rng);
        assert_eq!(third.level, 3);
        assert_eq!(third.refinement, RefinementSlot::Offered(pair));
        let market = level_up(
            Some(Construction::new(ConstructionKind::Market)),
            ConstructionKind::Market,
            &mut rng,
        );
        assert_eq!(market.refinement, RefinementSlot::Unoffered);
    }

    #[test]
    fn an_offered_building_waits_until_one_of_its_two_options_is_chosen() {
        let mut board = Board::new(STARTING_SIZE);
        let lot = Lot::new(0, 0);
        let offered = Construction {
            refinement: RefinementSlot::Offered(archery_offer()),
            ..Construction::at_level(ConstructionKind::Archery, 2)
        };
        board.place(lot, offered);
        assert_eq!(
            pending_refinement(&board),
            Some((lot, offered, archery_offer()))
        );
        assert_eq!(refine(offered, Refinement::ExtraTroop), None);
        let chosen = refine(offered, Refinement::Reach).expect("chosen");
        assert_eq!(chosen.refinement, RefinementSlot::Chosen(Refinement::Reach));
        assert_eq!(refine(chosen, Refinement::Cadence), None);
        board.place(lot, chosen);
        assert_eq!(pending_refinement(&board), None);
    }

    #[test]
    fn the_refinement_comes_before_the_specialization() {
        let mut board = Board::new(STARTING_SIZE);
        assert_eq!(pending_decision(&board), None);
        let top = Construction {
            refinement: RefinementSlot::Offered(archery_offer()),
            ..Construction::at_level(ConstructionKind::Archery, 3)
        };
        board.place(Lot::new(1, 1), top);
        assert_eq!(pending_decision(&board), Some(PendingDecision::Refinement));
        board.place(Lot::new(1, 1), refine(top, Refinement::Reach).unwrap());
        assert_eq!(
            pending_decision(&board),
            Some(PendingDecision::Specialization)
        );
    }

    fn chosen(kind: ConstructionKind, refinement: Refinement) -> Construction {
        Construction {
            refinement: RefinementSlot::Chosen(refinement),
            ..Construction::at_level(kind, 2)
        }
    }

    #[test]
    fn the_chosen_refinement_becomes_a_boost_from_the_balance() {
        let balance = RefinementBalance::default();
        let archery = chosen(ConstructionKind::Archery, Refinement::Cadence);
        assert_eq!(refinement_boost(archery, &balance).cadence, 0.2);
        let lancery = chosen(ConstructionKind::Lancery, Refinement::Reach);
        assert_eq!(refinement_boost(lancery, &balance).range, 0.15);
        let tower = chosen(ConstructionKind::Tower, Refinement::Reach);
        assert_eq!(refinement_boost(tower, &balance).range, 0.2);
        let monastery = chosen(ConstructionKind::Monastery, Refinement::Healing);
        assert_eq!(refinement_boost(monastery, &balance).heal, 0.25);
        let barracks = chosen(ConstructionKind::Barracks, Refinement::Weight);
        assert_eq!(refinement_boost(barracks, &balance).weight, 2.0);
        let troop = chosen(ConstructionKind::Barracks, Refinement::ExtraTroop);
        assert!(refinement_boost(troop, &balance).is_empty());
        assert_eq!(refinement_troops(troop, &balance), 1);
        assert_eq!(refinement_troops(barracks, &balance), 0);
        let offered = Construction {
            refinement: RefinementSlot::Offered([Refinement::Health, Refinement::Weight]),
            ..Construction::at_level(ConstructionKind::Barracks, 2)
        };
        assert!(refinement_boost(offered, &balance).is_empty());
    }

    #[test]
    fn squads_carry_the_refinement_with_the_upgrades_around_them() {
        use crate::board::influence::UpgradeKind;
        use crate::board::{BoardBalance, squad_for};
        let balance = BoardBalance::default();
        let mut board = Board::new(STARTING_SIZE);
        let lot = Lot::new(1, 1);
        board.place(lot, chosen(ConstructionKind::Barracks, Refinement::Health));
        board.place_upgrade(Lot::new(1, 0), UpgradeKind::Wall);
        let squad = squad_for(&board, lot, &balance).unwrap();
        let wall = balance.upgrades.wall_health;
        assert!((squad.boost.health - (wall + 0.2)).abs() < 1e-6);
        board.place(
            lot,
            chosen(ConstructionKind::Barracks, Refinement::ExtraTroop),
        );
        let plain = balance.squad_size(crate::units::UnitKind::Warrior, 2);
        assert_eq!(squad_for(&board, lot, &balance).unwrap().size, plain + 1);
    }

    #[test]
    fn the_option_text_carries_the_balance_value() {
        let balance = RefinementBalance::default();
        assert_eq!(
            refinement_text(Refinement::Reach, ConstructionKind::Lancery, &balance),
            "+15% de alcance"
        );
        assert_eq!(
            refinement_text(Refinement::Reach, ConstructionKind::Archery, &balance),
            "+20% de alcance"
        );
        assert_eq!(
            refinement_text(
                Refinement::ExtraTroop,
                ConstructionKind::Monastery,
                &balance
            ),
            "+1 monge no Esquadrão"
        );
    }

    #[test]
    fn the_roll_offers_two_distinct_refinements_of_the_building() {
        let mut seen = Vec::new();
        for seed in 0..64 {
            let mut rng = GameRng::seeded(seed);
            let [a, b] = roll_refinements(ConstructionKind::Archery, &mut rng).expect("offer");
            assert_ne!(a, b);
            let set = refinement_set(ConstructionKind::Archery).unwrap();
            assert!(set.contains(&a) && set.contains(&b));
            seen.extend([a, b]);
        }
        for refinement in refinement_set(ConstructionKind::Archery).unwrap() {
            assert!(seen.contains(&refinement), "{refinement:?}");
        }
        assert_eq!(
            roll_refinements(ConstructionKind::Market, &mut GameRng::seeded(1)),
            None
        );
    }

    mod in_the_run {
        use super::*;
        use crate::board::influence::UpgradeBoost;
        use crate::board::levels::MoveConstruction;
        use crate::board::squads::SquadMember;
        use crate::cards::CardId;
        use crate::cards::hand::{Hand, PlayCard};
        use crate::core::sim::Sim;
        use crate::economy::Treasury;
        use crate::rounds::StartBattle;

        fn planning_sim() -> Sim {
            let mut sim = Sim::new_run();
            sim.step();
            sim.world_mut().resource_mut::<Treasury>().gold = 10_000;
            sim
        }

        fn send<M: Message>(sim: &mut Sim, message: M) {
            sim.world_mut().write_message(message);
            sim.step();
            sim.step();
        }

        fn phase(sim: &Sim) -> RunPhase {
            *sim.world().resource::<State<RunPhase>>().get()
        }

        fn raise_center(sim: &mut Sim) -> Lot {
            let center = sim.resource::<Board>().center();
            *sim.world_mut().resource_mut::<Hand>() = Hand::dealt(vec![CardId::Barracks]);
            send(
                sim,
                PlayCard {
                    slot_in_hand: 0,
                    lot: Some(center),
                },
            );
            center
        }

        fn offered_pair(sim: &Sim) -> [Refinement; 2] {
            let (_, _, pair) = pending_refinement(&sim.resource::<Board>()).expect("pending");
            pair
        }

        #[test]
        fn reaching_level_two_blocks_the_battle_until_the_choice_and_then_fields_the_bonus() {
            let mut sim = planning_sim();
            let center = raise_center(&mut sim);
            let pair = offered_pair(&sim);
            send(&mut sim, StartBattle);
            assert_eq!(phase(&sim), RunPhase::Planning);
            let refused = refinement_set(ConstructionKind::Barracks)
                .unwrap()
                .into_iter()
                .find(|option| !pair.contains(option))
                .unwrap();
            send(
                &mut sim,
                ChooseRefinement {
                    lot: center,
                    refinement: refused,
                },
            );
            assert!(pending_refinement(&sim.resource::<Board>()).is_some());
            let picked = if pair.contains(&Refinement::Health) {
                Refinement::Health
            } else {
                Refinement::Weight
            };
            send(
                &mut sim,
                ChooseRefinement {
                    lot: center,
                    refinement: picked,
                },
            );
            assert_eq!(pending_refinement(&sim.resource::<Board>()), None);
            send(&mut sim, StartBattle);
            assert_eq!(phase(&sim), RunPhase::Battle);
            let boosts: Vec<UpgradeBoost> = sim
                .world_mut()
                .query::<(&UpgradeBoost, &SquadMember)>()
                .iter(sim.world())
                .filter(|(_, member)| member.lot == center)
                .map(|(boost, _)| *boost)
                .collect();
            assert!(!boosts.is_empty());
            let balance = RefinementBalance::default();
            for boost in boosts {
                match picked {
                    Refinement::Health => assert!(boost.health >= balance.health),
                    _ => assert!(boost.weight >= balance.weight),
                }
            }
        }

        #[test]
        fn the_rolled_pair_stays_across_frames_and_board_changes() {
            let mut sim = planning_sim();
            let center = raise_center(&mut sim);
            let pair = offered_pair(&sim);
            sim.run_secs(1.0);
            assert_eq!(offered_pair(&sim), pair);
            send(
                &mut sim,
                MoveConstruction {
                    from: center,
                    to: Lot::new(0, 0),
                },
            );
            assert_eq!(
                pending_refinement(&sim.resource::<Board>()),
                Some((
                    Lot::new(0, 0),
                    Construction {
                        refinement: RefinementSlot::Offered(pair),
                        ..Construction::at_level(ConstructionKind::Barracks, 2)
                    },
                    pair
                ))
            );
            sim.world_mut()
                .resource_mut::<Board>()
                .place_upgrade(Lot::new(1, 0), crate::board::influence::UpgradeKind::Forge);
            sim.run_secs(1.0);
            assert_eq!(offered_pair(&sim), pair);
        }
    }
}
