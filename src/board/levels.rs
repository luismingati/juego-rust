use crate::board::legendaries::LegendaryBalance;
use bevy::prelude::*;

use crate::board::plans::{PlanBalance, PlanKind, garrison_at, garrison_levels, plans_of};
use crate::board::raising::RaiseBalance;
use crate::board::{Board, Construction, ConstructionKind, Lot, MAX_CARD_LEVEL};
use crate::cards::fusions::Fusion;
use crate::core::balance::Balance;
use crate::economy::Treasury;
use crate::game::GameSet;
use crate::rounds::RunPhase;
use crate::rounds::decisions::{PendingDecision, PlanningOrders, its_turn};
use crate::world::map::TILE;

pub struct LevelsPlugin;

impl Plugin for LevelsPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<ChooseSpecialization>()
            .add_message::<MoveConstruction>()
            .add_systems(
                FixedUpdate,
                (
                    its_turn(PendingDecision::Specialization).pipe(choose_specializations),
                    move_constructions.run_if(in_state(RunPhase::Planning)),
                )
                    .chain()
                    .in_set(GameSet::Orders),
            );
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Specialization {
    FireArrows,
    PiercingArrows,
    Shieldbearers,
    Berserkers,
    LongSpears,
    Charge,
    AreaHeal,
    Blessing,
    Incendiary,
    RapidFire,
    RoyalGuard,
    Hunters,
    HuntingArrows,
    Reliquary,
    Watchtower,
}

impl Specialization {
    pub fn name(self) -> &'static str {
        match self {
            Self::FireArrows => "Flechas de fogo",
            Self::PiercingArrows => "Flechas perfurantes",
            Self::Shieldbearers => "Escudeiros",
            Self::Berserkers => "Berserkers",
            Self::LongSpears => "Lanças longas",
            Self::Charge => "Investida",
            Self::AreaHeal => "Cura em área",
            Self::Blessing => "Bênção",
            Self::Incendiary => "Torre incendiária",
            Self::RapidFire => "Torre rápida",
            Self::RoyalGuard => "Guarda real",
            Self::Hunters => "Caçadores",
            Self::HuntingArrows => "Flechas de caça",
            Self::Reliquary => "Relicário",
            Self::Watchtower => "Torre de vigia",
        }
    }

    pub fn text(self) -> &'static str {
        match self {
            Self::FireArrows => "Flechas explodem e queimam inimigos em volta do alvo",
            Self::PiercingArrows => "Flechas atravessam o alvo e ferem quem está atrás",
            Self::Shieldbearers => "Escudos bloqueiam parte de todo dano recebido",
            Self::Berserkers => "O dano cresce conforme perdem vida",
            Self::LongSpears => "O golpe alcança o dobro da distância",
            Self::Charge => "O primeiro golpe de cada carga causa dano triplo",
            Self::AreaHeal => "Cada cura também cura os aliados em volta",
            Self::Blessing => "Aliados perto dos monges causam mais dano",
            Self::Incendiary => "Flechas da torre queimam em área",
            Self::RapidFire => "A torre atira no dobro da velocidade",
            Self::RoyalGuard => "Os guerreiros recebem 35% menos dano de qualquer golpe",
            Self::Hunters => "Os lanceiros perseguem Corredores e causam dano dobrado neles",
            Self::HuntingArrows => "Abates dos arqueiros rendem ouro extra",
            Self::Reliquary => {
                "Monges mortos disparam o Mártires duas vezes; sem ele, curam em volta"
            }
            Self::Watchtower => "A torre causa dano dobrado em Sitiantes",
        }
    }
}

pub fn specialization_options(kind: ConstructionKind) -> Option<[Specialization; 3]> {
    use Specialization::*;
    match kind {
        ConstructionKind::Archery => Some([FireArrows, PiercingArrows, HuntingArrows]),
        ConstructionKind::Barracks => Some([Shieldbearers, Berserkers, RoyalGuard]),
        ConstructionKind::Lancery => Some([LongSpears, Charge, Hunters]),
        ConstructionKind::Monastery => Some([AreaHeal, Blessing, Reliquary]),
        ConstructionKind::Tower => Some([Incendiary, RapidFire, Watchtower]),
        ConstructionKind::Market | ConstructionKind::House => None,
    }
}

pub fn can_level_up(current: Option<Construction>, kind: ConstructionKind) -> bool {
    current.is_some_and(|c| c.kind == kind && c.level < MAX_CARD_LEVEL)
}

pub fn has_upgradable(board: &Board, kind: ConstructionKind) -> bool {
    board
        .constructions()
        .any(|(_, construction)| can_level_up(Some(construction), kind))
}

pub fn awaits_specialization(construction: Construction) -> bool {
    construction.level >= MAX_CARD_LEVEL
        && construction.specialization.is_none()
        && specialization_options(construction.kind).is_some()
}

pub fn pending_specialization(board: &Board) -> Option<(Lot, Construction)> {
    board
        .constructions()
        .find(|(_, construction)| awaits_specialization(*construction))
}

pub fn specialize(construction: Construction, choice: Specialization) -> Option<Construction> {
    let offered = specialization_options(construction.kind)?;
    (awaits_specialization(construction) && offered.contains(&choice)).then_some(Construction {
        specialization: Some(choice),
        ..construction
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveRefusal {
    NotEnoughGold,
    NothingToMove,
    SameLot,
    OutsideBoard,
    Rooted,
    TargetRooted,
}

impl MoveRefusal {
    pub fn text(self) -> &'static str {
        match self {
            Self::NotEnoughGold => "Ouro insuficiente",
            Self::NothingToMove => "Não há construção neste Lote",
            Self::SameLot => "A construção já está neste Lote",
            Self::OutsideBoard => "Fora do Tabuleiro",
            Self::Rooted => "Construção Fincada: não sai do Lote",
            Self::TargetRooted => "A construção Fincada não troca de lugar",
        }
    }
}

pub fn validate_move(
    board: &Board,
    from: Lot,
    to: Lot,
    gold: u32,
    price: u32,
) -> Result<(), MoveRefusal> {
    if board.construction(from).is_none() {
        return Err(MoveRefusal::NothingToMove);
    }
    if !board.contains(to) {
        return Err(MoveRefusal::OutsideBoard);
    }
    if from == to {
        return Err(MoveRefusal::SameLot);
    }
    if board.is_rooted(from) {
        return Err(MoveRefusal::Rooted);
    }
    if board.is_rooted(to) {
        return Err(MoveRefusal::TargetRooted);
    }
    if gold < price {
        return Err(MoveRefusal::NotEnoughGold);
    }
    Ok(())
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct TroopRank {
    pub health: f32,
    pub damage: f32,
    pub healing: f32,
}

impl Default for TroopRank {
    fn default() -> Self {
        Self {
            health: 1.0,
            damage: 1.0,
            healing: 1.0,
        }
    }
}

impl TroopRank {
    pub fn strengthened(self, strength: f32) -> Self {
        Self {
            health: self.health * strength,
            damage: self.damage * strength,
            healing: self.healing * strength,
        }
    }
}

pub fn rank_healing(rank: Option<&TroopRank>) -> f32 {
    rank.map_or(1.0, |rank| rank.healing)
}

pub fn raised_to_fight(construction: Construction, extra: u32) -> u8 {
    let cap = match construction.kind {
        ConstructionKind::House => MAX_CARD_LEVEL.max(construction.level),
        _ => u8::MAX,
    };
    u32::from(construction.level)
        .saturating_add(extra)
        .min(u32::from(cap)) as u8
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Brotherhood {
    pub home: Lot,
    pub level: u8,
}

pub fn brotherhood_of(board: &Board, lot: Lot) -> Option<Brotherhood> {
    if !board.has_legendary(Fusion::BrothersInArms) {
        return None;
    }
    let row = plans_of(board, PlanKind::Row).find(|row| row.lots.contains(&lot))?;
    let home = row
        .lots
        .iter()
        .find(|lot| board.legendary(**lot) == Some(Fusion::BrothersInArms))?;
    let level = row
        .lots
        .iter()
        .filter_map(|lot| Some(board.construction(*lot)?.level))
        .max()?;
    Some(Brotherhood { home: *home, level })
}

pub fn borrowed_levels(paid: u8, garrison: u32, brotherhood: Option<u8>) -> u32 {
    let from_the_row = brotherhood.map_or(0, |level| level.saturating_sub(paid));
    garrison.max(u32::from(from_the_row))
}

fn garrison_extra(board: &Board, lot: Lot, balance: &PlanBalance) -> u32 {
    match garrison_at(board, lot) {
        Some(_) => garrison_levels(board, balance),
        None => 0,
    }
}

pub fn fighting_level(board: &Board, lot: Lot, balance: &PlanBalance) -> Option<u8> {
    let construction = board.construction(lot)?;
    let brotherhood = brotherhood_of(board, lot).map(|brotherhood| brotherhood.level);
    let garrison = garrison_extra(board, lot, balance);
    let extra = borrowed_levels(construction.level, garrison, brotherhood);
    Some(raised_to_fight(construction, extra))
}

fn by_level(values: &[f32; MAX_CARD_LEVEL as usize], level: u8) -> f32 {
    values[(level.clamp(1, MAX_CARD_LEVEL) - 1) as usize]
}

fn raised_growth(level: u8, balance: &ConstructionBalance) -> f32 {
    let paid_levels = level.saturating_sub(MAX_CARD_LEVEL);
    balance.raising.growth.powi(i32::from(paid_levels))
}

pub fn troop_rank(level: u8, balance: &ConstructionBalance) -> TroopRank {
    let growth = raised_growth(level, balance);
    TroopRank {
        health: by_level(&balance.health_by_level, level) * growth,
        damage: by_level(&balance.damage_by_level, level) * growth,
        healing: growth,
    }
}

pub fn tower_damage_factor(level: u8, balance: &ConstructionBalance) -> f32 {
    by_level(&balance.tower_damage_by_level, level) * raised_growth(level, balance)
}

#[derive(Clone, Debug, PartialEq)]
pub struct SpecializationBalance {
    pub fire_radius: f32,
    pub fire_damage: f32,
    pub pierce_reach: f32,
    pub pierce_half_width: f32,
    pub pierce_damage: f32,
    pub shield_block: f32,
    pub berserk_max_bonus: f32,
    pub long_spear_reach: f32,
    pub charge_damage: f32,
    pub charge_cooldown_secs: f32,
    pub area_heal_radius: f32,
    pub area_heal_fraction: f32,
    pub blessing_radius: f32,
    pub blessing_damage: f32,
    pub incendiary_radius: f32,
    pub incendiary_damage: f32,
    pub rapid_fire_interval: f32,
    pub royal_guard_reduction: f32,
    pub hunter_runner_damage: f32,
    pub hunting_arrows_gold: u32,
    pub reliquary_heal: f32,
    pub reliquary_radius: f32,
    pub watchtower_besieger_damage: f32,
}

impl Default for SpecializationBalance {
    fn default() -> Self {
        Self {
            fire_radius: 1.25 * TILE,
            fire_damage: 0.6,
            pierce_reach: 3.0 * TILE,
            pierce_half_width: 0.5 * TILE,
            pierce_damage: 0.8,
            shield_block: 0.4,
            berserk_max_bonus: 1.0,
            long_spear_reach: 3.5 * TILE,
            charge_damage: 3.0,
            charge_cooldown_secs: 6.0,
            area_heal_radius: 1.75 * TILE,
            area_heal_fraction: 0.75,
            blessing_radius: 3.0 * TILE,
            blessing_damage: 0.3,
            incendiary_radius: 1.25 * TILE,
            incendiary_damage: 0.7,
            rapid_fire_interval: 0.5,
            royal_guard_reduction: 0.35,
            hunter_runner_damage: 2.0,
            hunting_arrows_gold: 2,
            reliquary_heal: 20.0,
            reliquary_radius: 2.0 * TILE,
            watchtower_besieger_damage: 2.0,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ConstructionBalance {
    pub health_by_level: [f32; MAX_CARD_LEVEL as usize],
    pub damage_by_level: [f32; MAX_CARD_LEVEL as usize],
    pub tower_damage_by_level: [f32; MAX_CARD_LEVEL as usize],
    pub move_price: u32,
    pub raising: RaiseBalance,
    pub specializations: SpecializationBalance,
    pub legendaries: LegendaryBalance,
}

impl Default for ConstructionBalance {
    fn default() -> Self {
        Self {
            health_by_level: [1.0, 1.15, 1.3],
            damage_by_level: [1.0, 1.15, 1.3],
            tower_damage_by_level: [1.0, 1.4, 1.8],
            move_price: 15,
            raising: RaiseBalance::default(),
            specializations: SpecializationBalance::default(),
            legendaries: LegendaryBalance::default(),
        }
    }
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChooseSpecialization {
    pub lot: Lot,
    pub specialization: Specialization,
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct MoveConstruction {
    pub from: Lot,
    pub to: Lot,
}

fn choose_specializations(
    In(its_turn): In<bool>,
    mut requests: MessageReader<ChooseSpecialization>,
    mut board: ResMut<Board>,
) {
    for &ChooseSpecialization {
        lot,
        specialization,
    } in requests.read().filter(|_| its_turn)
    {
        let chosen = board
            .construction(lot)
            .and_then(|current| specialize(current, specialization));
        if let Some(chosen) = chosen {
            board.place(lot, chosen);
        }
    }
}

fn move_constructions(
    balance: Res<Balance>,
    mut requests: PlanningOrders<MoveConstruction>,
    mut board: ResMut<Board>,
    mut treasury: ResMut<Treasury>,
) {
    let price = balance.constructions.move_price;
    for &MoveConstruction { from, to } in requests.read() {
        if validate_move(&board, from, to, treasury.gold, price).is_ok() {
            treasury.gold -= price;
            board.swap(from, to);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn between_the_garrison_and_the_brotherhood_the_highest_level_wins_without_adding() {
        assert_eq!(borrowed_levels(2, 0, None), 0);
        assert_eq!(borrowed_levels(2, 2, None), 2);
        assert_eq!(borrowed_levels(2, 2, Some(7)), 5);
        assert_eq!(borrowed_levels(2, 2, Some(3)), 2);
        assert_eq!(borrowed_levels(7, 0, Some(7)), 0);
    }

    #[test]
    fn the_whole_row_of_the_brotherhood_fights_at_its_highest_level() {
        let mut board = Board::new(UVec2::new(4, 4));
        for (x, level) in [(0, 1), (1, 4), (2, 2)] {
            board.place(
                Lot::new(x, 0),
                Construction::at_level(ConstructionKind::Barracks, level),
            );
        }
        let alone = Lot::new(0, 2);
        board.place(alone, Construction::new(ConstructionKind::Barracks));
        let plans = PlanBalance::default();
        let level = |board: &Board, lot| fighting_level(board, lot, &plans).unwrap();
        assert_eq!(level(&board, Lot::new(0, 0)), 1);
        board.transform(Lot::new(2, 0), Fusion::BrothersInArms);
        let row = [0, 1, 2].map(|x| level(&board, Lot::new(x, 0)));
        assert_eq!(row, [4, 4, 4]);
        assert_eq!(level(&board, alone), 1);
        assert_eq!(board.construction(Lot::new(0, 0)).unwrap().level, 1);
        board.swap(Lot::new(2, 0), Lot::new(3, 3));
        assert_eq!(level(&board, Lot::new(0, 0)), 1);
        assert_eq!(level(&board, Lot::new(3, 3)), 2);
        board.swap(Lot::new(3, 3), Lot::new(2, 0));
        assert_eq!(level(&board, Lot::new(0, 0)), 4);
    }
    use crate::board::STARTING_SIZE;
    use crate::board::refinements::{ChooseRefinement, level_up, pending_refinement};
    use crate::cards::CardId;
    use crate::cards::hand::{Hand, PlayCard};
    use crate::core::rng::GameRng;
    use crate::core::sim::Sim;

    fn balance() -> ConstructionBalance {
        ConstructionBalance::default()
    }

    #[test]
    fn only_the_same_building_levels_up_and_level_three_is_the_cap_for_cards() {
        let archery = Construction::new(ConstructionKind::Archery);
        assert!(can_level_up(Some(archery), ConstructionKind::Archery));
        assert!(!can_level_up(Some(archery), ConstructionKind::Barracks));
        assert!(!can_level_up(None, ConstructionKind::Archery));
        let raised = |current| level_up(Some(current), archery.kind, &mut GameRng::seeded(1));
        let top = raised(raised(archery));
        assert_eq!(top.level, MAX_CARD_LEVEL);
        assert!(!can_level_up(Some(top), ConstructionKind::Archery));
        assert_eq!(raised(top).level, MAX_CARD_LEVEL);
        let paid = Construction::at_level(archery.kind, 7);
        assert!(!can_level_up(Some(paid), archery.kind));
        assert_eq!(raised(paid), paid);
    }

    #[test]
    fn raising_keeps_the_chosen_specialization() {
        let tower = Construction::specialized(ConstructionKind::Tower, Specialization::RapidFire);
        let raised = level_up(
            Some(tower),
            ConstructionKind::Tower,
            &mut GameRng::seeded(1),
        );
        assert_eq!(raised, tower);
    }

    #[test]
    fn each_level_gives_more_health_and_damage() {
        let b = balance();
        let ranks: Vec<TroopRank> = (1..=MAX_CARD_LEVEL).map(|l| troop_rank(l, &b)).collect();
        assert_eq!(ranks[0], TroopRank::default());
        assert!(ranks.windows(2).all(|w| w[1].health > w[0].health));
        assert!(ranks.windows(2).all(|w| w[1].damage > w[0].damage));
        assert!(tower_damage_factor(3, &b) > tower_damage_factor(2, &b));
        assert!(tower_damage_factor(2, &b) > tower_damage_factor(1, &b));
    }

    #[test]
    fn each_paid_level_multiplies_the_third_by_a_quarter_more() {
        let b = balance();
        let close = |a: f32, b: f32| (a - b).abs() < 1e-3;
        let fourth = troop_rank(4, &b);
        assert!(close(fourth.health, 1.625) && close(fourth.damage, 1.625));
        assert!(close(fourth.healing, 1.25));
        assert_eq!(troop_rank(3, &b).healing, 1.0);
        assert!(close(troop_rank(5, &b).damage, 2.03125));
        assert!(close(tower_damage_factor(4, &b), 2.25));
    }

    #[test]
    fn extra_levels_only_raise_the_fight_and_the_house_stops_at_three() {
        let fight =
            |kind, level, extra| raised_to_fight(Construction::at_level(kind, level), extra);
        let archery = ConstructionKind::Archery;
        assert_eq!(fight(archery, 1, 0), 1);
        assert_eq!(fight(archery, 1, 2), 3);
        assert_eq!(fight(archery, 3, 2), 5);
        assert_eq!(fight(archery, 7, 3), 10);
        assert_eq!(fight(archery, u8::MAX, 2), u8::MAX);
        let house = ConstructionKind::House;
        assert_eq!(fight(house, 1, 1), 2);
        assert_eq!(fight(house, 2, 2), MAX_CARD_LEVEL);
        assert_eq!(fight(house, 3, 5), MAX_CARD_LEVEL);
    }

    #[test]
    fn every_troop_building_and_the_tower_offer_three_specializations() {
        let mut seen = Vec::new();
        for kind in ConstructionKind::ALL {
            let expected = kind.troop().is_some() || kind == ConstructionKind::Tower;
            let options = specialization_options(kind);
            assert_eq!(options.is_some(), expected, "{kind:?}");
            for choice in options.into_iter().flatten() {
                assert!(!choice.name().is_empty() && !choice.text().is_empty());
                assert!(!seen.contains(&choice));
                seen.push(choice);
            }
        }
        assert_eq!(seen.len(), 15);
    }

    #[test]
    fn the_third_option_bridges_to_another_mechanic() {
        let third = |kind| specialization_options(kind).map(|options| options[2]);
        assert_eq!(
            third(ConstructionKind::Barracks),
            Some(Specialization::RoyalGuard)
        );
        assert_eq!(
            third(ConstructionKind::Lancery),
            Some(Specialization::Hunters)
        );
        assert_eq!(
            third(ConstructionKind::Archery),
            Some(Specialization::HuntingArrows)
        );
        assert_eq!(
            third(ConstructionKind::Monastery),
            Some(Specialization::Reliquary)
        );
        assert_eq!(
            third(ConstructionKind::Tower),
            Some(Specialization::Watchtower)
        );
        assert_eq!(Specialization::RoyalGuard.name(), "Guarda real");
        assert_eq!(Specialization::Hunters.name(), "Caçadores");
        assert_eq!(Specialization::HuntingArrows.name(), "Flechas de caça");
        assert_eq!(Specialization::Reliquary.name(), "Relicário");
        assert_eq!(Specialization::Watchtower.name(), "Torre de vigia");
    }

    #[test]
    fn only_level_three_without_a_choice_awaits_specialization() {
        let mut board = Board::new(STARTING_SIZE);
        board.place(
            Lot::new(0, 0),
            Construction::at_level(ConstructionKind::Archery, 2),
        );
        board.place(
            Lot::new(1, 0),
            Construction::at_level(ConstructionKind::Market, 3),
        );
        assert_eq!(pending_specialization(&board), None);
        let top = Construction::at_level(ConstructionKind::Archery, 3);
        board.place(Lot::new(2, 1), top);
        assert_eq!(pending_specialization(&board), Some((Lot::new(2, 1), top)));
        assert_eq!(specialize(top, Specialization::Charge), None);
        let fire = specialize(top, Specialization::FireArrows).unwrap();
        assert_eq!(fire.specialization, Some(Specialization::FireArrows));
        assert_eq!(specialize(fire, Specialization::PiercingArrows), None);
        board.place(Lot::new(2, 1), fire);
        assert_eq!(pending_specialization(&board), None);
    }

    #[test]
    fn moving_needs_a_building_another_lot_and_gold() {
        let board = Board::starting();
        let center = board.center();
        let corner = Lot::new(0, 0);
        assert_eq!(validate_move(&board, center, corner, 15, 15), Ok(()));
        assert_eq!(
            validate_move(&board, center, corner, 14, 15),
            Err(MoveRefusal::NotEnoughGold)
        );
        assert_eq!(
            validate_move(&board, corner, center, 99, 15),
            Err(MoveRefusal::NothingToMove)
        );
        assert_eq!(
            validate_move(&board, center, center, 99, 15),
            Err(MoveRefusal::SameLot)
        );
        assert_eq!(
            validate_move(&board, center, Lot::new(5, 0), 99, 15),
            Err(MoveRefusal::OutsideBoard)
        );
    }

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

    #[test]
    fn third_barracks_card_reaches_level_three_and_opens_the_choice() {
        let mut sim = planning_sim();
        let center = sim.resource::<Board>().center();
        for expected in 2..=MAX_CARD_LEVEL {
            *sim.world_mut().resource_mut::<Hand>() = Hand::dealt(vec![CardId::Barracks]);
            send(
                &mut sim,
                PlayCard {
                    slot_in_hand: 0,
                    lot: Some(center),
                },
            );
            let board = sim.resource::<Board>();
            assert_eq!(board.construction(center).unwrap().level, expected);
        }
        let board = sim.resource::<Board>();
        let (lot, construction) = pending_specialization(&board).unwrap();
        assert_eq!(lot, center);
        assert_eq!(construction.kind, ConstructionKind::Barracks);
        let (_, _, offered) = pending_refinement(&board).unwrap();
        send(
            &mut sim,
            ChooseRefinement {
                lot,
                refinement: offered[0],
            },
        );
        send(
            &mut sim,
            ChooseSpecialization {
                lot,
                specialization: Specialization::FireArrows,
            },
        );
        assert!(pending_specialization(&sim.resource::<Board>()).is_some());
        send(
            &mut sim,
            ChooseSpecialization {
                lot,
                specialization: Specialization::Berserkers,
            },
        );
        let board = sim.resource::<Board>();
        assert_eq!(pending_specialization(&board), None);
        assert_eq!(
            board.construction(center).unwrap().specialization,
            Some(Specialization::Berserkers)
        );
    }

    #[test]
    fn moving_a_building_charges_gold_and_keeps_its_level() {
        let mut sim = planning_sim();
        let center = sim.resource::<Board>().center();
        let raised = Construction::at_level(ConstructionKind::Barracks, 2);
        sim.world_mut()
            .resource_mut::<Board>()
            .place(center, raised);
        sim.step();
        let price = sim.resource::<Balance>().constructions.move_price;
        let corner = Lot::new(0, 2);
        send(
            &mut sim,
            MoveConstruction {
                from: center,
                to: corner,
            },
        );
        let board = sim.resource::<Board>();
        assert_eq!(board.construction(corner), Some(raised));
        assert!(board.is_free(center));
        assert_eq!(sim.resource::<Treasury>().gold, 10_000 - price);
        let buildings: Vec<Lot> = sim
            .world_mut()
            .query::<&crate::board::BoardBuilding>()
            .iter(sim.world())
            .map(|b| b.lot)
            .collect();
        assert_eq!(buildings, vec![corner]);
    }

    #[test]
    fn moving_onto_another_building_swaps_them_and_poor_kingdoms_cannot_move() {
        let mut sim = planning_sim();
        let center = sim.resource::<Board>().center();
        let tower = Construction::new(ConstructionKind::Tower);
        let corner = Lot::new(2, 2);
        sim.world_mut().resource_mut::<Board>().place(corner, tower);
        send(
            &mut sim,
            MoveConstruction {
                from: corner,
                to: center,
            },
        );
        let board = sim.resource::<Board>();
        assert_eq!(board.construction(center), Some(tower));
        assert_eq!(
            board.construction(corner).map(|c| c.kind),
            Some(ConstructionKind::Barracks)
        );
        sim.world_mut().resource_mut::<Treasury>().gold = 1;
        send(
            &mut sim,
            MoveConstruction {
                from: center,
                to: corner,
            },
        );
        assert_eq!(sim.resource::<Board>(), board);
        assert_eq!(sim.resource::<Treasury>().gold, 1);
    }
}
