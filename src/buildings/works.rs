use std::collections::BTreeMap;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::board::Board;
use crate::board::levels::tower_damage_factor;
use crate::board::sheet::times;
use crate::board::specializations::TowerRank;
use crate::buildings::seal_house::{SealReserved, seal_targets};
use crate::buildings::tower::{TowerGun, tower_center};
use crate::buildings::{
    Building, BuildingKind, castle_heals, founding_castle_health, healed_castle,
};
use crate::cards::reserve::Reserve;
use crate::cards::run_rules::{RunRules, run_rules};
use crate::cards::seals::SealRoom;
use crate::core::balance::Balance;
use crate::economy::{CompoundPrice, Treasury};
use crate::game::GameSet;
use crate::meta::loadout::RunLoadout;
use crate::meta::trials::Trial;
use crate::rounds::calendar::BossHistory;
use crate::rounds::decisions::PlanningOrders;
use crate::rounds::run_effects::{RunEffect, RunEffects};
use crate::rounds::{RoundState, RunPhase};
use crate::units::combat::{AttackCooldown, Health};
use crate::world::map::Footprint;

pub struct WorksPlugin;

impl Plugin for WorksPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Works>()
            .add_message::<BuyWork>()
            .add_message::<SealReserved>()
            .add_message::<WorkBuilt>()
            .add_systems(
                FixedUpdate,
                charge_dear_works
                    .in_set(GameSet::Economy)
                    .run_if(resource_changed::<RunEffects>),
            )
            .add_systems(
                FixedUpdate,
                (buy_works, seal_reserved)
                    .chain()
                    .in_set(GameSet::Orders)
                    .run_if(in_state(RunPhase::Planning)),
            );
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Work {
    Walls,
    Keep,
    SecondReserve,
    WiderCourt,
    Battlements,
    Armory,
    SealHouse,
    Chancery,
}

impl Work {
    pub const ALL: [Self; 8] = [
        Self::Walls,
        Self::Keep,
        Self::SecondReserve,
        Self::WiderCourt,
        Self::Battlements,
        Self::Armory,
        Self::SealHouse,
        Self::Chancery,
    ];

    pub fn opened_by(self) -> Option<Self> {
        match self {
            Self::Walls | Self::Keep | Self::SecondReserve | Self::WiderCourt => None,
            Self::Battlements => Some(Self::Walls),
            Self::Armory => Some(Self::Keep),
            Self::SealHouse => Some(Self::SecondReserve),
            Self::Chancery => Some(Self::WiderCourt),
        }
    }

    pub fn beside_what_they_open() -> impl Iterator<Item = (Self, Option<Self>)> {
        let first_grade = |work: &Self| work.opened_by().is_none();
        Self::ALL.into_iter().filter(first_grade).map(|work| {
            let opened = Self::ALL
                .into_iter()
                .find(|other| other.opened_by() == Some(work));
            (work, opened)
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Walls => "Muralhas reforçadas",
            Self::Keep => "Torreão",
            Self::SecondReserve => "Segunda Reserva",
            Self::WiderCourt => "Corte ampliada",
            Self::Battlements => "Ameias",
            Self::Armory => "Armaria",
            Self::SealHouse => "Casa dos selos",
            Self::Chancery => "Chancelaria",
        }
    }
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct BuyWork(pub Work);

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorkBuilt(pub Work);

#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct Works {
    bought: BTreeMap<Work, u32>,
    pub surcharge: u32,
    chancery_round: Option<u32>,
}

impl Works {
    #[cfg(test)]
    pub const fn new() -> Self {
        Self {
            bought: BTreeMap::new(),
            surcharge: 0,
            chancery_round: None,
        }
    }

    #[cfg(test)]
    pub fn owning(bought: &[(Work, u32)]) -> Self {
        Self {
            bought: bought.iter().copied().collect(),
            ..Self::default()
        }
    }

    pub fn count(&self, work: Work) -> u32 {
        self.bought.get(&work).copied().unwrap_or(0)
    }

    pub fn has(&self, work: Work) -> bool {
        self.count(work) > 0
    }

    pub fn court_cards(&self, balance: &WorkBalance) -> usize {
        (self.count(Work::WiderCourt) * balance.court_cards) as usize
    }

    fn add(&mut self, work: Work) {
        *self.bought.entry(work).or_default() += 1;
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorkTerms {
    pub price: CompoundPrice,
    pub limit: Option<u32>,
}

impl WorkTerms {
    pub const fn once(price: u32) -> Self {
        Self {
            price: CompoundPrice::fixed(price),
            limit: Some(1),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorkBalance {
    pub walls: WorkTerms,
    pub walls_health_share: f32,
    pub keep: WorkTerms,
    pub second_reserve: WorkTerms,
    pub wider_court: WorkTerms,
    pub court_cards: u32,
    pub battlements: WorkTerms,
    pub battlements_health: f32,
    pub armory: WorkTerms,
    pub armory_damage: f32,
    pub seal_house: WorkTerms,
    pub chancery: WorkTerms,
}

impl Default for WorkBalance {
    fn default() -> Self {
        Self {
            walls: WorkTerms {
                price: CompoundPrice {
                    base: 80,
                    growth: 1.4,
                },
                limit: None,
            },
            walls_health_share: 0.25,
            keep: WorkTerms {
                price: CompoundPrice {
                    base: 120,
                    growth: 1.4,
                },
                limit: None,
            },
            second_reserve: WorkTerms::once(150),
            wider_court: WorkTerms::once(250),
            court_cards: 1,
            battlements: WorkTerms {
                price: CompoundPrice {
                    base: 400,
                    growth: 1.4,
                },
                limit: None,
            },
            battlements_health: 1.1,
            armory: WorkTerms {
                price: CompoundPrice {
                    base: 400,
                    growth: 1.4,
                },
                limit: None,
            },
            armory_damage: 1.1,
            seal_house: WorkTerms {
                price: CompoundPrice {
                    base: 500,
                    growth: 1.4,
                },
                limit: None,
            },
            chancery: WorkTerms {
                price: CompoundPrice {
                    base: 600,
                    growth: 1.5,
                },
                limit: None,
            },
        }
    }
}

impl WorkBalance {
    pub fn terms(&self, work: Work) -> WorkTerms {
        match work {
            Work::Walls => self.walls,
            Work::Keep => self.keep,
            Work::SecondReserve => self.second_reserve,
            Work::WiderCourt => self.wider_court,
            Work::Battlements => self.battlements,
            Work::Armory => self.armory,
            Work::SealHouse => self.seal_house,
            Work::Chancery => self.chancery,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkRefusal {
    Completed,
    ClosedUntilReign,
    Needs(Work),
    OncePerDay,
    WithoutDecrees,
    NothingToSeal,
    NotEnoughGold,
}

impl WorkRefusal {
    pub fn text(self) -> String {
        match self {
            Self::Completed => "Concluída".to_string(),
            Self::ClosedUntilReign => "Abre no Reinado".to_string(),
            Self::Needs(work) => format!("Abre com {}", work.name()),
            Self::OncePerDay => "Só uma por dia".to_string(),
            Self::WithoutDecrees => format!("{}: não há Decretos", Trial::Lawless.name()),
            Self::NothingToSeal => "Nenhuma carta da Reserva aceita Selo".to_string(),
            Self::NotEnoughGold => "Ouro insuficiente".to_string(),
        }
    }
}

pub fn work_price(work: Work, works: &Works, balance: &WorkBalance) -> u32 {
    let price = balance.terms(work).price.after(works.count(work));
    price * (1 + works.surcharge)
}

pub fn work_completed(bought: u32, terms: WorkTerms) -> bool {
    terms.limit.is_some_and(|limit| bought >= limit)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WorkDay {
    pub round: u32,
    pub reigning: bool,
    pub sealable: bool,
    pub without_decrees: bool,
}

impl WorkDay {
    pub fn of(
        round: &RoundState,
        bosses: &BossHistory,
        reserve: &Reserve,
        board: &Board,
        rules: &RunRules,
    ) -> Self {
        Self {
            round: round.round,
            reigning: bosses.won(),
            sealable: !seal_targets(reserve, SealRoom::of(board)).is_empty(),
            without_decrees: !rules.decrees_open,
        }
    }
}

pub fn closed_work(work: Work, works: &Works, day: WorkDay) -> Option<WorkRefusal> {
    if work == Work::Chancery && day.without_decrees {
        return Some(WorkRefusal::WithoutDecrees);
    }
    let opener = work.opened_by()?;
    if !day.reigning {
        return Some(WorkRefusal::ClosedUntilReign);
    }
    if !works.has(opener) {
        return Some(WorkRefusal::Needs(opener));
    }
    match work {
        Work::Chancery if works.chancery_round == Some(day.round) => Some(WorkRefusal::OncePerDay),
        Work::SealHouse if !day.sealable => Some(WorkRefusal::NothingToSeal),
        _ => None,
    }
}

pub fn validate_work(
    work: Work,
    works: &Works,
    day: WorkDay,
    gold: u32,
    balance: &WorkBalance,
) -> Result<u32, WorkRefusal> {
    if let Some(refusal) = closed_work(work, works, day) {
        return Err(refusal);
    }
    if work_completed(works.count(work), balance.terms(work)) {
        return Err(WorkRefusal::Completed);
    }
    let price = work_price(work, works, balance);
    if gold < price {
        return Err(WorkRefusal::NotEnoughGold);
    }
    Ok(price)
}

pub fn walls_bonus(balance: &Balance, loadout: &RunLoadout) -> f32 {
    founding_castle_health(balance, loadout) * balance.works.walls_health_share
}

pub fn armory_factor(works: &Works, balance: &WorkBalance) -> f32 {
    balance.armory_damage.powi(works.count(Work::Armory) as i32)
}

fn keep_gain(works: &Works, balance: &Balance) -> String {
    let shot = format!(
        "O castelo atira como uma Torre de nível {}",
        works.count(Work::Keep) + 1
    );
    match works.has(Work::Armory) {
        true => format!(
            "{shot}, com dano {}",
            times(armory_factor(works, &balance.works))
        ),
        false => shot,
    }
}

pub fn work_gain(work: Work, works: &Works, balance: &Balance, loadout: &RunLoadout) -> String {
    match work {
        Work::Walls => {
            let cure = match castle_heals(loadout) {
                true => "já curada",
                false => "sem curar: no Reino de vidro, nada cura o castelo",
            };
            let bonus = walls_bonus(balance, loadout).round() as u32;
            format!("+{bonus} de vida máxima, {cure}")
        }
        Work::Keep => keep_gain(works, balance),
        Work::SecondReserve => "Guarda mais 1 carta entre os dias".to_string(),
        Work::WiderCourt => format!(
            "+{} carta por Mão, a partir da próxima",
            balance.works.court_cards
        ),
        Work::Battlements => format!(
            "Vida das tropas {}",
            times(balance.works.battlements_health)
        ),
        Work::Armory => format!(
            "Dano das tropas, Torres e Torreão {}",
            times(balance.works.armory_damage)
        ),
        Work::SealHouse => "Põe um Selo numa carta da Reserva, à escolha".to_string(),
        Work::Chancery => "Escolha 1 Decreto entre 3, na hora".to_string(),
    }
}

fn keep_rank(works: &Works, balance: &Balance) -> TowerRank {
    let level = u8::try_from(works.count(Work::Keep)).unwrap_or(u8::MAX);
    TowerRank(
        tower_damage_factor(level, &balance.constructions) * armory_factor(works, &balance.works),
    )
}

fn charge_dear_works(balance: Res<Balance>, effects: Res<RunEffects>, mut works: ResMut<Works>) {
    works.surcharge = effects.work_surcharge(&balance.effects);
}

#[derive(SystemParam)]
pub struct WorkOffice<'w> {
    balance: Res<'w, Balance>,
    round: Res<'w, RoundState>,
    bosses: Res<'w, BossHistory>,
    board: Res<'w, Board>,
    loadout: Res<'w, RunLoadout>,
    works: ResMut<'w, Works>,
    effects: ResMut<'w, RunEffects>,
    treasury: ResMut<'w, Treasury>,
    reserve: ResMut<'w, Reserve>,
    built: MessageWriter<'w, WorkBuilt>,
}

impl WorkOffice<'_> {
    fn sell(&mut self, work: Work) -> bool {
        let rules = run_rules(&self.loadout, &self.balance);
        let day = WorkDay::of(
            &self.round,
            &self.bosses,
            &self.reserve,
            &self.board,
            &rules,
        );
        let gold = self.treasury.gold;
        let Ok(price) = validate_work(work, &self.works, day, gold, &self.balance.works) else {
            return false;
        };
        self.treasury.gold -= price;
        self.works.add(work);
        self.effects.use_up(RunEffect::DearWork);
        self.works.surcharge = self.effects.work_surcharge(&self.balance.effects);
        self.built.write(WorkBuilt(work));
        true
    }
}

pub fn buy_works(
    mut commands: Commands,
    mut requests: PlanningOrders<BuyWork>,
    mut office: WorkOffice,
    mut buildings: Query<(Entity, &Building, &Footprint, &mut Health)>,
) {
    for &BuyWork(work) in requests.read() {
        let Some((castle, _, footprint, mut health)) = buildings
            .iter_mut()
            .find(|(_, building, ..)| building.kind == BuildingKind::Castle)
        else {
            continue;
        };
        if work == Work::SealHouse || !office.sell(work) {
            continue;
        }
        let (balance, loadout) = (&office.balance, &office.loadout);
        match work {
            Work::Walls => {
                let bonus = walls_bonus(balance, loadout);
                health.max += bonus;
                *health = healed_castle(*health, bonus, loadout);
            }
            Work::Keep => {
                commands.entity(castle).insert((
                    TowerGun {
                        center: tower_center(footprint),
                    },
                    AttackCooldown::default(),
                    keep_rank(&office.works, balance),
                ));
            }
            Work::SecondReserve => office.reserve.open_space(),
            Work::Armory => {
                commands
                    .entity(castle)
                    .insert(keep_rank(&office.works, balance));
            }
            Work::Chancery => office.works.chancery_round = Some(office.round.round),
            Work::WiderCourt | Work::Battlements | Work::SealHouse => {}
        }
    }
}

fn seal_reserved(mut requests: PlanningOrders<SealReserved>, mut office: WorkOffice) {
    for &order in requests.read() {
        let room = SealRoom::of(&office.board);
        if seal_targets(&office.reserve, room).contains(&order) && office.sell(Work::SealHouse) {
            office.reserve.reseal(order.space, order.seal);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::influence::{UpgradeBoost, UpgradeKind};
    use crate::board::squads::SquadMember;
    use crate::board::{Board, BoardBuilding, Construction, ConstructionKind, Lot};
    use crate::cards::decrees::{Decree, Decrees};
    use crate::cards::hand::{Hand, RerollHand};
    use crate::core::sim::Sim;
    use crate::game::Scenario;
    use crate::meta::relics::RelicId;
    use crate::rounds::StartBattle;
    use crate::rounds::battle_report::{BattleReport, ReportSource};
    use crate::rounds::restart::RestartRun;
    use crate::units::UnitKind;
    use crate::units::battle_cry::HoldBattleCry;
    use crate::units::troops::Projectile;
    use crate::world::map::CASTLE_TILE;

    fn castle(sim: &Sim) -> Entity {
        sim.grid().occupant(CASTLE_TILE).unwrap()
    }

    fn castle_health(sim: &Sim) -> Health {
        sim.get::<Health>(castle(sim))
    }

    fn gold(sim: &Sim) -> u32 {
        sim.resource::<Treasury>().gold
    }

    fn planning(gold: u32) -> Sim {
        planning_with(gold, |_| {})
    }

    fn planning_with(gold: u32, edit: impl FnOnce(&mut Balance)) -> Sim {
        let mut sim = Sim::build(Scenario::NewRun, edit);
        sim.step();
        sim.world_mut().resource_mut::<Treasury>().gold = gold;
        sim
    }

    fn buy(sim: &mut Sim, work: Work) {
        sim.world_mut().write_message(BuyWork(work));
        sim.step();
        sim.step();
    }

    fn start_battle(sim: &mut Sim) {
        sim.world_mut().write_message(StartBattle);
        sim.step();
        sim.step();
    }

    fn enemy_by_the_castle(sim: &mut Sim, health: f32) -> Entity {
        let enemy = sim.spawn_enemy(UnitKind::Warrior, CASTLE_TILE + IVec2::new(5, 0));
        sim.edit::<Health>(enemy, |h| *h = Health::full(health));
        enemy
    }

    fn first_arrow_damage(sim: &mut Sim) -> f32 {
        let castle = castle(sim);
        let found = sim.run_until(3.0, |sim| arrow_from(sim, castle).is_some());
        assert!(found, "the castle never fired");
        arrow_from(sim, castle).unwrap()
    }

    fn arrow_from(sim: &mut Sim, shooter: Entity) -> Option<f32> {
        sim.world_mut()
            .query::<&Projectile>()
            .iter(sim.world())
            .find(|arrow| arrow.shooter == shooter)
            .map(|arrow| arrow.damage)
    }

    #[test]
    fn walls_raise_the_castle_and_heal_the_same_amount() {
        let mut sim = planning(190);
        let castle = castle(&sim);
        sim.edit::<Health>(castle, |h| h.current = 700.0);
        buy(&mut sim, Work::Walls);
        let once = castle_health(&sim);
        assert_eq!((once.current, once.max), (1200.0, 2500.0));
        assert_eq!(gold(&sim), 110);
        buy(&mut sim, Work::Walls);
        let twice = castle_health(&sim);
        assert_eq!((twice.current, twice.max), (1700.0, 3000.0));
        assert_eq!(gold(&sim), 0);
        assert_eq!(sim.resource::<Works>().count(Work::Walls), 2);
    }

    #[test]
    fn walls_grow_a_quarter_of_what_the_crest_and_the_relics_left() {
        let mut sim = Sim::at_council();
        sim.step();
        sim.world_mut().insert_resource(RunLoadout {
            relics: vec![RelicId::ReinforcedWall],
            crest: 2,
            ..default()
        });
        sim.world_mut()
            .run_schedule(crate::rounds::restart::RunSetup);
        sim.start_rounds();
        assert_eq!(castle_health(&sim), Health::full(2000.0));
        sim.world_mut().resource_mut::<Treasury>().gold = 200;
        buy(&mut sim, Work::Walls);
        buy(&mut sim, Work::Walls);
        assert_eq!(castle_health(&sim), Health::full(3000.0));
    }

    #[test]
    fn a_work_without_gold_or_outside_the_planning_is_refused() {
        let mut sim = planning(79);
        buy(&mut sim, Work::Walls);
        buy(&mut sim, Work::Keep);
        assert_eq!(gold(&sim), 79);
        assert_eq!(sim.resource::<Works>(), Works::default());
        assert_eq!(castle_health(&sim), Health::full(2000.0));
        sim.world_mut().resource_mut::<Treasury>().gold = 1_000;
        start_battle(&mut sim);
        buy(&mut sim, Work::Walls);
        assert_eq!(sim.resource::<Works>(), Works::default());
    }

    #[test]
    fn the_second_reserve_and_the_wider_court_are_sold_only_once() {
        for (work, price) in [(Work::SecondReserve, 150), (Work::WiderCourt, 250)] {
            let mut sim = planning(price - 1);
            buy(&mut sim, work);
            assert!(!sim.resource::<Works>().has(work));
            sim.world_mut().resource_mut::<Treasury>().gold = 1_000;
            buy(&mut sim, work);
            buy(&mut sim, work);
            assert_eq!(gold(&sim), 1_000 - price);
            assert_eq!(sim.resource::<Works>().count(work), 1);
        }
    }

    fn dealt(sim: &Sim) -> usize {
        sim.resource::<Hand>().cards().count()
    }

    #[test]
    fn the_wider_court_adds_a_card_from_the_next_hand_on_and_stacks_with_the_chalice() {
        for (relics, plain) in [(vec![], 3), (vec![RelicId::GoldenChalice], 4)] {
            let mut sim = Sim::at_council();
            sim.step();
            sim.world_mut().insert_resource(RunLoadout {
                relics,
                ..default()
            });
            sim.world_mut()
                .run_schedule(crate::rounds::restart::RunSetup);
            sim.start_rounds();
            sim.world_mut().resource_mut::<Treasury>().gold = 1_000;
            buy(&mut sim, Work::WiderCourt);
            assert_eq!(dealt(&sim), plain);
            sim.world_mut().write_message(RerollHand);
            sim.step();
            sim.step();
            assert_eq!(dealt(&sim), plain + 1);
            sim.world_mut()
                .run_system_cached(crate::cards::hand::deal_new_hand)
                .unwrap();
            assert_eq!(dealt(&sim), plain + 1);
            sim.world_mut().write_message(RestartRun);
            sim.step();
            sim.begin_run();
            assert!(sim.resource::<RunLoadout>().relics.is_empty());
            assert_eq!(dealt(&sim), 3);
        }
    }

    #[test]
    fn a_work_with_a_limit_is_completed_and_not_sold_again() {
        let mut sim = planning_with(500, |b| b.works.walls.limit = Some(1));
        buy(&mut sim, Work::Walls);
        buy(&mut sim, Work::Walls);
        assert_eq!(gold(&sim), 420);
        assert_eq!(sim.resource::<Works>().count(Work::Walls), 1);
        assert_eq!(
            validate_work(
                Work::SecondReserve,
                &Works::owning(&[(Work::SecondReserve, 1)]),
                WorkDay::default(),
                0,
                &WorkBalance::default()
            ),
            Err(WorkRefusal::Completed)
        );
    }

    #[test]
    fn each_purchase_costs_more() {
        let balance = WorkBalance::default();
        let prices = |work| {
            [0, 1, 4].map(|bought| work_price(work, &Works::owning(&[(work, bought)]), &balance))
        };
        assert_eq!(prices(Work::Walls), [80, 110, 305]);
        assert_eq!(prices(Work::Keep), [120, 170, 460]);
    }

    #[test]
    fn each_keep_makes_the_castle_shoot_like_the_next_tower_level() {
        for (bought, damage) in [(1, 10.0), (2, 14.0), (3, 18.0), (4, 22.5)] {
            let mut sim = planning(2_000);
            for _ in 0..bought {
                buy(&mut sim, Work::Keep);
            }
            start_battle(&mut sim);
            enemy_by_the_castle(&mut sim, 1_000.0);
            sim.run_until(10.0, |sim| {
                sim.resource::<crate::units::battle_cry::BattleStage>()
                    == crate::units::battle_cry::BattleStage::Fighting
            });
            let shot = first_arrow_damage(&mut sim);
            assert!((shot - damage).abs() < 1e-3, "{bought} keeps shot {shot}");
        }
    }

    #[test]
    fn the_keep_waits_for_the_cry_and_a_bare_castle_never_shoots() {
        let mut held = planning(120);
        buy(&mut held, Work::Keep);
        held.world_mut().insert_resource(HoldBattleCry);
        start_battle(&mut held);
        enemy_by_the_castle(&mut held, 1_000.0);
        let castle_entity = castle(&held);
        assert!(!held.run_until(9.0, |sim| arrow_from(sim, castle_entity).is_some()));
        held.world_mut().remove_resource::<HoldBattleCry>();
        assert!(held.run_until(3.0, |sim| arrow_from(sim, castle_entity).is_some()));

        let mut bare = planning(120);
        start_battle(&mut bare);
        enemy_by_the_castle(&mut bare, 1_000.0);
        let castle_entity = castle(&bare);
        assert!(!bare.run_until(10.0, |sim| arrow_from(sim, castle_entity).is_some()));
    }

    #[test]
    fn the_report_gives_the_castle_its_damage_and_kills_even_through_mercy_blows() {
        let mut sim = planning(120);
        buy(&mut sim, Work::Keep);
        sim.world_mut().insert_resource(Board::default());
        sim.world_mut()
            .insert_resource(Decrees::with(&[Decree::MercyBlow]));
        sim.hold_the_line();
        start_battle(&mut sim);
        let near = enemy_by_the_castle(&mut sim, 6.0);
        let next = sim.spawn_enemy(UnitKind::Warrior, CASTLE_TILE + IVec2::new(6, 0));
        sim.edit::<Health>(next, |h| *h = Health::full(2.0));
        let slain = sim.run_until(20.0, |sim| !sim.is_alive(near) && !sim.is_alive(next));
        assert!(slain);
        let tally = sim.resource::<BattleReport>().tally(ReportSource::Castle);
        assert!(tally.damage >= 6.0, "{tally:?}");
        assert_eq!(tally.kills, 2);
    }

    #[test]
    fn a_new_run_starts_without_works() {
        let mut sim = planning(1_000);
        buy(&mut sim, Work::Walls);
        buy(&mut sim, Work::Keep);
        sim.world_mut().write_message(RestartRun);
        sim.step();
        sim.begin_run();
        assert_eq!(sim.resource::<Works>(), Works::default());
        assert_eq!(castle_health(&sim), Health::full(2000.0));
        assert!(!sim.has::<TowerGun>(castle(&sim)));
    }

    #[test]
    fn the_gain_says_what_the_next_purchase_brings() {
        let balance = Balance::default();
        let gain = |work, bought| {
            let works = Works::owning(&[(work, bought)]);
            work_gain(work, &works, &balance, &RunLoadout::default())
        };
        assert_eq!(gain(Work::Walls, 3), "+500 de vida máxima, já curada");
        assert_eq!(
            gain(Work::Keep, 0),
            "O castelo atira como uma Torre de nível 1"
        );
        assert_eq!(
            gain(Work::Keep, 2),
            "O castelo atira como uma Torre de nível 3"
        );
    }

    #[test]
    fn a_run_without_decrees_never_opens_the_chancery() {
        let day = WorkDay {
            round: 20,
            reigning: true,
            without_decrees: true,
            ..default()
        };
        let works = Works::owning(&[(Work::WiderCourt, 1), (Work::Keep, 1)]);
        let check = |work| validate_work(work, &works, day, 9_999, &WorkBalance::default());
        assert_eq!(check(Work::Chancery), Err(WorkRefusal::WithoutDecrees));
        assert!(check(Work::Armory).is_ok());
        assert_eq!(
            WorkRefusal::WithoutDecrees.text(),
            "Sem lei: não há Decretos"
        );
    }

    #[test]
    fn the_second_grade_opens_in_the_reign_beside_the_work_that_opens_it() {
        let balance = WorkBalance::default();
        let check = |work, works: &Works, reigning, gold| {
            validate_work(
                work,
                works,
                WorkDay {
                    round: 20,
                    reigning,
                    sealable: true,
                    ..default()
                },
                gold,
                &balance,
            )
        };
        let bare = Works::default();
        for (work, opener) in [(Work::Battlements, Work::Walls), (Work::Armory, Work::Keep)] {
            let opened = Works::owning(&[(opener, 1)]);
            assert_eq!(
                check(work, &opened, false, 9_999),
                Err(WorkRefusal::ClosedUntilReign)
            );
            assert_eq!(
                check(work, &bare, true, 9_999),
                Err(WorkRefusal::Needs(opener))
            );
            assert_eq!(
                check(work, &opened, true, 399),
                Err(WorkRefusal::NotEnoughGold)
            );
            assert_eq!(check(work, &opened, true, 400), Ok(400));
            let twice = Works::owning(&[(opener, 1), (work, 2)]);
            assert_eq!(check(work, &twice, true, 9_999), Ok(785));
            assert!(check(opener, &twice, true, 9_999).is_ok());
        }
        let court = Works::owning(&[(Work::WiderCourt, 1)]);
        let spent = Works {
            chancery_round: Some(20),
            ..Works::owning(&[(Work::WiderCourt, 1), (Work::Chancery, 1)])
        };
        assert_eq!(
            check(Work::Chancery, &bare, true, 9_999),
            Err(WorkRefusal::Needs(Work::WiderCourt))
        );
        assert_eq!(check(Work::Chancery, &court, true, 9_999), Ok(600));
        assert_eq!(
            check(Work::Chancery, &spent, true, 9_999),
            Err(WorkRefusal::OncePerDay)
        );
        let tomorrow = WorkDay {
            round: 21,
            reigning: true,
            sealable: true,
            ..default()
        };
        assert_eq!(
            validate_work(Work::Chancery, &spent, tomorrow, 9_999, &balance),
            Ok(900)
        );
        assert_eq!(WorkRefusal::ClosedUntilReign.text(), "Abre no Reinado");
        assert_eq!(
            WorkRefusal::Needs(Work::Walls).text(),
            "Abre com Muralhas reforçadas"
        );
    }

    #[test]
    fn every_second_grade_work_stands_beside_its_opener() {
        let pairs: Vec<_> = Work::beside_what_they_open().collect();
        assert_eq!(pairs[0], (Work::Walls, Some(Work::Battlements)));
        assert_eq!(pairs[1], (Work::Keep, Some(Work::Armory)));
        let shown = pairs.len() + pairs.iter().filter_map(|(_, opened)| *opened).count();
        assert_eq!(shown, Work::ALL.len());
    }

    fn reigning(gold: u32) -> Sim {
        let mut sim = planning(gold);
        sim.world_mut().resource_mut::<BossHistory>().first_fall = Some(15);
        sim
    }

    const HOME: Lot = Lot::new(1, 1);

    fn guard_health(sim: &mut Sim) -> f32 {
        start_battle(sim);
        let guard = squad(sim)[0];
        sim.get::<Health>(guard).max
    }

    fn squad(sim: &mut Sim) -> Vec<Entity> {
        sim.world_mut()
            .query::<(Entity, &SquadMember)>()
            .iter(sim.world())
            .filter(|(_, member)| member.lot == HOME)
            .map(|(entity, _)| entity)
            .collect()
    }

    #[test]
    fn battlements_wait_for_the_reign_and_for_the_walls() {
        let mut early = planning(5_000);
        buy(&mut early, Work::Walls);
        buy(&mut early, Work::Battlements);
        assert_eq!(gold(&early), 4_920);
        let mut wall_less = reigning(5_000);
        buy(&mut wall_less, Work::Battlements);
        assert_eq!(gold(&wall_less), 5_000);
        assert!(!wall_less.resource::<Works>().has(Work::Battlements));
    }

    #[test]
    fn two_battlements_multiply_the_health_of_the_troops_and_nothing_else() {
        let mut plain = planning(0);
        let base = guard_health(&mut plain);
        let mut sim = reigning(5_000);
        buy(&mut sim, Work::Walls);
        let walls = castle_health(&sim);
        buy(&mut sim, Work::Battlements);
        buy(&mut sim, Work::Battlements);
        assert_eq!(gold(&sim), 5_000 - 80 - 400 - 560);
        assert_eq!(castle_health(&sim), walls);
        let raised = guard_health(&mut sim);
        assert!((raised - base * 1.21).abs() < 1e-3, "{raised} de {base}");
        let guard = squad(&mut sim)[0];
        let health = sim.get::<Health>(guard);
        assert_eq!(health.current, health.max);
        sim.world_mut().write_message(RestartRun);
        sim.step();
        sim.begin_run();
        assert!(!sim.resource::<Works>().has(Work::Battlements));
    }

    #[test]
    fn a_revived_troop_keeps_the_health_multiplied_once() {
        let mut sim = reigning(5_000);
        sim.world_mut()
            .resource_mut::<Board>()
            .place_upgrade(Lot::new(1, 0), UpgradeKind::Graveyard);
        buy(&mut sim, Work::Walls);
        buy(&mut sim, Work::Battlements);
        let raised = guard_health(&mut sim);
        let guard = squad(&mut sim)[0];
        sim.edit::<Health>(guard, |health| health.current = 0.0);
        let back = sim.run_until(1.0, |sim| {
            sim.is_alive(guard) && sim.get::<Health>(guard).current > 0.0
        });
        assert!(back);
        assert_eq!(sim.get::<Health>(guard).max, raised);
    }

    fn troop_boost(sim: &mut Sim) -> f32 {
        let guard = squad(sim)[0];
        sim.get::<UpgradeBoost>(guard).multipliers.damage
    }

    fn tower_boost(sim: &mut Sim) -> f32 {
        sim.world_mut()
            .query::<(&BoardBuilding, &TowerGun, Option<&UpgradeBoost>)>()
            .iter(sim.world())
            .map(|(.., boost)| boost.map_or(1.0, |boost| boost.multipliers.damage))
            .next()
            .expect("a Torre")
    }

    #[test]
    fn two_armories_multiply_troops_and_towers_already_on_the_board() {
        let mut sim = reigning(5_000);
        let mut board = sim.world_mut().resource_mut::<Board>();
        board.place(Lot::new(0, 0), Construction::new(ConstructionKind::Tower));
        board.place_upgrade(Lot::new(1, 0), UpgradeKind::Arsenal);
        sim.step();
        assert!((tower_boost(&mut sim) - 1.5).abs() < 1e-5);
        buy(&mut sim, Work::Armory);
        assert!(!sim.resource::<Works>().has(Work::Armory));
        buy(&mut sim, Work::Keep);
        buy(&mut sim, Work::Armory);
        buy(&mut sim, Work::Armory);
        assert!((tower_boost(&mut sim) - 1.5 * 1.21).abs() < 1e-5);
        start_battle(&mut sim);
        assert!((troop_boost(&mut sim) - 1.5 * 1.21).abs() < 1e-5);
    }

    #[test]
    fn the_keep_and_the_armory_update_its_damage_in_any_order() {
        let mut sim = reigning(9_000);
        let factor = |sim: &Sim| sim.get::<TowerRank>(castle(sim)).0;
        buy(&mut sim, Work::Keep);
        assert!((factor(&sim) - 1.0).abs() < 1e-5);
        buy(&mut sim, Work::Armory);
        buy(&mut sim, Work::Armory);
        assert!((factor(&sim) - 1.21).abs() < 1e-5);
        buy(&mut sim, Work::Keep);
        assert!((factor(&sim) - 1.4 * 1.21).abs() < 1e-5);
        assert_eq!(
            work_gain(
                Work::Keep,
                &sim.resource::<Works>(),
                &Balance::default(),
                &RunLoadout::default()
            ),
            "O castelo atira como uma Torre de nível 3, com dano ×1,21"
        );
    }
}
