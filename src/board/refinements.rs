use bevy::prelude::*;

use crate::board::influence::{AreaShape, UpgradeBoost, area_lots, upgrade_boost};
use crate::board::levels::can_level_up;
use crate::board::levels::fighting_level;
use crate::board::plans::plan_boost;
use crate::board::raising::gain_levels;
use crate::board::terrain::terrain_boost;
use crate::board::tower_doctrines::lookout_boost;
use crate::board::{Board, BoardBalance, Construction, ConstructionKind, Lot, MAX_CARD_LEVEL};
use crate::core::rng::GameRng;
use crate::core::text::percent;
use crate::game::GameSet;
use crate::meta::house_rules::HouseRule;
use crate::meta::loadout::RunLoadout;
use crate::rounds::decisions::{PendingDecision, its_turn};

pub struct RefinementsPlugin;

impl Plugin for RefinementsPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<ChooseRefinement>().add_systems(
            FixedUpdate,
            its_turn(PendingDecision::Refinement)
                .pipe(choose_refinements)
                .in_set(GameSet::Orders),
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
    ShieldWall,
    Damage,
    Cadence,
    Reach,
    Healing,
    Income,
    InterestCap,
    KillGold,
    Bunks,
    RingArea,
    Infirmary,
}

impl Refinement {
    pub fn name(self) -> &'static str {
        match self {
            Self::ExtraTroop => "Reforço",
            Self::Health => "Armadura",
            Self::ShieldWall => "Muralha de escudos",
            Self::Damage => "Fio afiado",
            Self::Cadence => "Ritmo",
            Self::Reach => "Alcance longo",
            Self::Healing => "Fé",
            Self::Income => "Rota comercial",
            Self::InterestCap => "Cofre real",
            Self::KillGold => "Prêmio por cabeça",
            Self::Bunks => "Beliches",
            Self::RingArea => "Vizinhança",
            Self::Infirmary => "Enfermaria",
        }
    }
}

pub fn refinement_text(
    refinement: Refinement,
    kind: ConstructionKind,
    balance: &RefinementBalance,
) -> String {
    match refinement {
        Refinement::ExtraTroop if kind == ConstructionKind::Monastery => {
            format!("+{} monge no Esquadrão", balance.extra_troops)
        }
        Refinement::ExtraTroop => format!("+{} tropa no Esquadrão", balance.extra_troops),
        Refinement::Health => format!("+{}% de vida", percent(balance.health)),
        Refinement::ShieldWall => format!(
            "{}% menos dano de arqueiros",
            percent(balance.shield_wall_arrow_reduction)
        ),
        Refinement::Damage => format!("+{}% de dano", percent(balance.damage)),
        Refinement::Cadence => format!("+{}% de cadência", percent(balance.cadence)),
        Refinement::Reach => format!("+{}% de alcance", percent(balance.reach_for(kind))),
        Refinement::Healing => format!("+{}% de cura", percent(balance.healing)),
        Refinement::Income => format!("+{} de ouro por dia", balance.market_income),
        Refinement::InterestCap => format!("+{} no teto de Juros", balance.interest_cap),
        Refinement::KillGold => format!("+{} de ouro por abate", balance.kill_gold),
        Refinement::Bunks => format!("+{} tropa a mais nos vizinhos", balance.house_troops),
        Refinement::RingArea => "área em Anel: os 8 Lotes em volta".to_string(),
        Refinement::Infirmary => {
            format!(
                "+{}% de vida nos vizinhos",
                percent(balance.neighbor_health)
            )
        }
    }
}

pub fn refinement_set(kind: ConstructionKind) -> Option<[Refinement; 3]> {
    use Refinement::*;
    match kind {
        ConstructionKind::Barracks => Some([ExtraTroop, Health, ShieldWall]),
        ConstructionKind::Lancery => Some([ExtraTroop, Damage, Reach]),
        ConstructionKind::Archery => Some([ExtraTroop, Cadence, Reach]),
        ConstructionKind::Monastery => Some([ExtraTroop, Healing, Reach]),
        ConstructionKind::Tower => Some([Damage, Cadence, Reach]),
        ConstructionKind::Market => Some([Income, InterestCap, KillGold]),
        ConstructionKind::House => Some([Bunks, RingArea, Infirmary]),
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
    level_up_by(current, kind, 0, rng)
}

pub fn entry_level(current: u8, extra: u8) -> u8 {
    current.max((current + 1 + extra).min(MAX_CARD_LEVEL))
}

pub fn level_up_by(
    current: Option<Construction>,
    kind: ConstructionKind,
    extra: u8,
    rng: &mut GameRng,
) -> Construction {
    match current {
        Some(existing) if can_level_up(current, kind) => {
            let levels = entry_level(existing.level, extra) - existing.level;
            gain_levels(existing, levels, rng)
        }
        Some(existing) if existing.kind == kind => existing,
        _ => gain_levels(Construction::new(kind), entry_level(0, extra) - 1, rng),
    }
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
    pub shield_wall_arrow_reduction: f32,
    pub damage: f32,
    pub cadence: f32,
    pub reach: f32,
    pub lancery_reach: f32,
    pub healing: f32,
    pub market_income: u32,
    pub interest_cap: u32,
    pub kill_gold: u32,
    pub house_troops: u32,
    pub neighbor_health: f32,
}

impl Default for RefinementBalance {
    fn default() -> Self {
        Self {
            extra_troops: 1,
            health: 0.2,
            shield_wall_arrow_reduction: 0.5,
            damage: 0.2,
            cadence: 0.2,
            reach: 0.2,
            lancery_reach: 0.15,
            healing: 0.25,
            market_income: 10,
            interest_cap: 2,
            kill_gold: 1,
            house_troops: 1,
            neighbor_health: 0.1,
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
        Some(_) | None => none,
    }
}

pub fn refinement_troops(construction: Construction, balance: &RefinementBalance) -> u32 {
    match construction.refinement.chosen() {
        Some(Refinement::ExtraTroop) => balance.extra_troops,
        _ => 0,
    }
}

fn chosen_count(board: &Board, refinement: Refinement) -> u32 {
    board
        .constructions()
        .filter(|(_, construction)| construction.refinement.chosen() == Some(refinement))
        .count() as u32
}

pub fn refinement_income(construction: Construction, balance: &RefinementBalance) -> u32 {
    match construction.refinement.chosen() {
        Some(Refinement::Income) => balance.market_income,
        _ => 0,
    }
}

pub fn refined_interest_cap(board: &Board, balance: &RefinementBalance) -> u32 {
    chosen_count(board, Refinement::InterestCap) * balance.interest_cap
}

pub fn refined_kill_gold(board: &Board, balance: &RefinementBalance) -> u32 {
    chosen_count(board, Refinement::KillGold) * balance.kill_gold
}

pub fn house_shape(construction: Construction) -> AreaShape {
    match construction.refinement.chosen() {
        Some(Refinement::RingArea) => AreaShape::Ring,
        _ => AreaShape::Cross,
    }
}

pub fn house_area(board: &Board, lot: Lot) -> Vec<Lot> {
    board
        .construction(lot)
        .filter(|construction| construction.kind == ConstructionKind::House)
        .map_or_else(Vec::new, |house| {
            area_lots(house_shape(house), lot, board.size())
        })
}

pub fn houses_affecting(board: &Board, lot: Lot) -> impl Iterator<Item = (Lot, Construction)> + '_ {
    board
        .constructions()
        .filter(move |(origin, _)| house_area(board, *origin).contains(&lot))
}

pub fn housing_troops(board: &Board, lot: Lot, balance: &BoardBalance) -> u32 {
    houses_affecting(board, lot)
        .filter_map(|(origin, house)| {
            let level = fighting_level(board, origin, &balance.plans)?;
            Some((origin, house, level))
        })
        .map(|(origin, house, level)| {
            let bunks = match house.refinement.chosen() {
                Some(Refinement::Bunks) => balance.refinements.house_troops,
                _ => 0,
            };
            (u32::from(level) * balance.house_bonus + bunks) * board.copies(origin)
        })
        .sum()
}

pub fn housing_health(board: &Board, lot: Lot, balance: &RefinementBalance) -> f32 {
    let infirmaries: u32 = houses_affecting(board, lot)
        .filter(|(_, house)| house.refinement.chosen() == Some(Refinement::Infirmary))
        .map(|(origin, _)| board.copies(origin))
        .sum();
    infirmaries as f32 * balance.neighbor_health
}

pub fn construction_boost(board: &Board, lot: Lot, balance: &BoardBalance) -> UpgradeBoost {
    amplified_construction_boost(board, lot, balance, 1.0)
}

pub fn amplified_construction_boost(
    board: &Board,
    lot: Lot,
    balance: &BoardBalance,
    upgrade_factor: f32,
) -> UpgradeBoost {
    let upgrades = upgrade_boost(board, lot, balance).amplified(upgrade_factor);
    board.construction(lot).map_or(upgrades, |construction| {
        let housing = match construction.kind.troop() {
            Some(_) => UpgradeBoost {
                health: housing_health(board, lot, &balance.refinements),
                ..UpgradeBoost::default()
            },
            None => UpgradeBoost::default(),
        };
        upgrades
            .plus(refinement_boost(construction, &balance.refinements))
            .plus(housing)
            .plus(plan_boost(board, lot, &balance.plans))
            .plus(terrain_boost(board, lot, &balance.terrains))
            .plus(lookout_boost(construction, &balance.doctrines.tower))
    })
}

pub fn closed_refinement(refinement: Refinement, rule: HouseRule) -> Option<&'static str> {
    (refinement == Refinement::InterestCap && rule.without_interest())
        .then_some("Fechado: esta regra da Casa não tem Juros")
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChooseRefinement {
    pub lot: Lot,
    pub refinement: Refinement,
}

fn choose_refinements(
    In(its_turn): In<bool>,
    mut requests: MessageReader<ChooseRefinement>,
    loadout: Res<RunLoadout>,
    mut board: ResMut<Board>,
) {
    for &ChooseRefinement { lot, refinement } in requests.read().filter(|_| its_turn) {
        if closed_refinement(refinement, loadout.rule()).is_some() {
            continue;
        }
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
    use crate::board::{Board, MAX_CARD_LEVEL, STARTING_SIZE};
    use crate::cards::seals::Seal;
    use crate::rounds::RunPhase;

    #[test]
    fn troop_buildings_and_the_tower_have_three_refinements_each() {
        use Refinement::*;
        assert_eq!(
            refinement_set(ConstructionKind::Barracks),
            Some([ExtraTroop, Health, ShieldWall])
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
        assert_eq!(
            refinement_set(ConstructionKind::Market),
            Some([Income, InterestCap, KillGold])
        );
        assert_eq!(
            refinement_set(ConstructionKind::House),
            Some([Bunks, RingArea, Infirmary])
        );
    }

    fn chosen(kind: ConstructionKind, refinement: Refinement) -> Construction {
        Construction {
            refinement: RefinementSlot::Chosen(refinement),
            ..Construction::at_level(kind, 2)
        }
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
        assert!(matches!(market.refinement, RefinementSlot::Offered(_)));
    }

    #[test]
    fn a_card_levels_the_same_building_up_to_the_cap() {
        let barracks = ConstructionKind::Barracks;
        let mut rng = GameRng::seeded(5);
        let mut current = None;
        let levels: Vec<u8> = (0..4)
            .map(|_| {
                current = Some(level_up(current, barracks, &mut rng));
                current.map_or(0, |construction| construction.level)
            })
            .collect();
        assert_eq!(levels, [1, 2, 3, MAX_CARD_LEVEL]);
        let swapped = level_up(current, ConstructionKind::Tower, &mut rng);
        assert_eq!(swapped, Construction::new(ConstructionKind::Tower));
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
        let barracks = chosen(ConstructionKind::Barracks, Refinement::ShieldWall);
        assert!(refinement_boost(barracks, &balance).is_empty());
        let troop = chosen(ConstructionKind::Barracks, Refinement::ExtraTroop);
        assert!(refinement_boost(troop, &balance).is_empty());
        assert_eq!(refinement_troops(troop, &balance), 1);
        assert_eq!(refinement_troops(barracks, &balance), 0);
        let offered = Construction {
            refinement: RefinementSlot::Offered([Refinement::Health, Refinement::ShieldWall]),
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
        let income = RefinementBalance {
            market_income: 6,
            ..RefinementBalance::default()
        };
        assert_eq!(
            refinement_text(Refinement::Income, ConstructionKind::Market, &income),
            "+6 de ouro por dia"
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
    }

    #[test]
    fn market_refinements_raise_income_interest_cap_and_kill_gold() {
        use crate::board::{BoardBalance, market_income};
        let balance = BoardBalance::default();
        let mut board = Board::new(STARTING_SIZE);
        board.place(
            Lot::new(0, 0),
            Construction::at_level(ConstructionKind::Market, 2),
        );
        assert_eq!(market_income(&board, &balance), 30);
        assert_eq!(refined_interest_cap(&board, &balance.refinements), 0);
        assert_eq!(refined_kill_gold(&board, &balance.refinements), 0);
        board.place(
            Lot::new(0, 0),
            chosen(ConstructionKind::Market, Refinement::Income),
        );
        assert_eq!(market_income(&board, &balance), 40);
        board.place(
            Lot::new(1, 0),
            chosen(ConstructionKind::Market, Refinement::InterestCap),
        );
        board.place(
            Lot::new(2, 0),
            chosen(ConstructionKind::Market, Refinement::KillGold),
        );
        board.place(
            Lot::new(2, 1),
            chosen(ConstructionKind::Market, Refinement::KillGold),
        );
        assert_eq!(refined_interest_cap(&board, &balance.refinements), 2);
        assert_eq!(refined_kill_gold(&board, &balance.refinements), 2);
    }

    #[test]
    fn a_house_in_ring_reaches_the_eight_lots_around_it() {
        let mut board = Board::new(STARTING_SIZE);
        let center = Lot::new(1, 1);
        board.place(center, Construction::at_level(ConstructionKind::House, 2));
        let mut cross = house_area(&board, center);
        cross.sort();
        assert_eq!(
            cross,
            vec![
                Lot::new(0, 1),
                Lot::new(1, 0),
                Lot::new(1, 2),
                Lot::new(2, 1)
            ]
        );
        board.place(
            center,
            chosen(ConstructionKind::House, Refinement::RingArea),
        );
        assert_eq!(house_area(&board, center).len(), 8);
        assert!(house_area(&board, Lot::new(0, 0)).is_empty());
    }

    #[test]
    fn houses_feed_troops_and_health_to_the_squads_in_their_area() {
        use crate::board::BoardBalance;
        let balance = BoardBalance::default();
        let mut board = Board::new(STARTING_SIZE);
        let corner = Lot::new(0, 0);
        board.place(corner, Construction::new(ConstructionKind::Barracks));
        board.place(
            Lot::new(1, 1),
            Construction::at_level(ConstructionKind::House, 2),
        );
        assert_eq!(housing_troops(&board, corner, &balance), 0);
        board.place(
            Lot::new(1, 1),
            chosen(ConstructionKind::House, Refinement::RingArea),
        );
        assert_eq!(housing_troops(&board, corner, &balance), 2);
        board.place(
            Lot::new(1, 0),
            chosen(ConstructionKind::House, Refinement::Bunks),
        );
        assert_eq!(housing_troops(&board, corner, &balance), 5);
        assert_eq!(construction_boost(&board, corner, &balance).health, 0.0);
        board.place(
            Lot::new(0, 1),
            chosen(ConstructionKind::House, Refinement::Infirmary),
        );
        assert!((construction_boost(&board, corner, &balance).health - 0.1).abs() < 1e-6);
        board.grant_seal(Lot::new(0, 1), Some(Seal::Twin));
        assert!((construction_boost(&board, corner, &balance).health - 0.2).abs() < 1e-6);
        let tower = Lot::new(2, 2);
        board.place(tower, Construction::new(ConstructionKind::Tower));
        board.place(
            Lot::new(2, 1),
            chosen(ConstructionKind::House, Refinement::Infirmary),
        );
        assert_eq!(construction_boost(&board, tower, &balance).health, 0.0);
    }

    #[test]
    fn amplifying_reaches_the_upgrades_and_spares_the_refinement() {
        use crate::board::BoardBalance;
        use crate::board::influence::UpgradeKind;
        let balance = BoardBalance::default();
        let mut board = Board::new(STARTING_SIZE);
        let lot = Lot::new(1, 1);
        board.place(lot, chosen(ConstructionKind::Barracks, Refinement::Damage));
        board.place_upgrade(Lot::new(0, 1), UpgradeKind::Forge);
        board.place_upgrade(Lot::new(2, 1), UpgradeKind::Arsenal);
        let refined = balance.refinements.damage;
        let plain = construction_boost(&board, lot, &balance);
        assert!((plain.damage - (0.25 + refined)).abs() < 1e-6);
        let amplified = amplified_construction_boost(&board, lot, &balance, 1.5);
        assert!((amplified.damage - (0.375 + refined)).abs() < 1e-6);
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
        use crate::economy::bounty::RoundGold;
        use crate::rounds::{StartBattle, WaveEnemy};
        use crate::units::combat::Health;
        use crate::units::damage_guard::ArrowGuard;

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
                Refinement::ShieldWall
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
            let troops: Vec<(UpgradeBoost, Option<ArrowGuard>)> = sim
                .world_mut()
                .query::<(&UpgradeBoost, Option<&ArrowGuard>, &SquadMember)>()
                .iter(sim.world())
                .filter(|(_, _, member)| member.lot == center)
                .map(|(boost, guard, _)| (*boost, guard.copied()))
                .collect();
            assert!(!troops.is_empty());
            let balance = RefinementBalance::default();
            for (boost, guard) in troops {
                match picked {
                    Refinement::Health => {
                        assert!(boost.health >= balance.health);
                        assert_eq!(guard, None);
                    }
                    _ => assert_eq!(guard, Some(ArrowGuard(balance.shield_wall_arrow_reduction))),
                }
            }
        }

        fn spoils_gold_with_a_market(sim: &mut Sim, market: Construction) -> RoundGold {
            sim.world_mut()
                .resource_mut::<Board>()
                .place(Lot::new(0, 0), market);
            send(sim, StartBattle);
            sim.run_until(60.0, |sim| {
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
            sim.resource::<RoundGold>()
        }

        #[test]
        fn a_market_with_more_income_pays_more_gold_in_the_spoils() {
            let plain = Construction::at_level(ConstructionKind::Market, 2);
            let refined = Construction {
                refinement: RefinementSlot::Chosen(Refinement::Income),
                ..plain
            };
            let plain_gold = spoils_gold_with_a_market(&mut planning_sim(), plain);
            let refined_gold = spoils_gold_with_a_market(&mut planning_sim(), refined);
            assert_eq!(plain_gold.market, 30);
            assert_eq!(refined_gold.market, 40);
            assert_eq!(refined_gold.total(), plain_gold.total() + 10);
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
