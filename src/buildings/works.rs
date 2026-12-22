use std::collections::BTreeMap;

use bevy::prelude::*;

use crate::board::levels::tower_damage_factor;
use crate::board::specializations::TowerRank;
use crate::buildings::tower::{TowerGun, tower_center};
use crate::buildings::{Building, BuildingKind, founding_castle_health};
use crate::cards::reserve::Reserve;
use crate::core::balance::Balance;
use crate::economy::{CompoundPrice, Treasury};
use crate::game::GameSet;
use crate::meta::loadout::RunLoadout;
use crate::rounds::RunPhase;
use crate::rounds::decisions::PlanningOrders;
use crate::rounds::run_effects::{RunEffect, RunEffects};
use crate::units::combat::{AttackCooldown, Health};
use crate::world::map::Footprint;

pub struct WorksPlugin;

impl Plugin for WorksPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Works>()
            .add_message::<BuyWork>()
            .add_systems(
                FixedUpdate,
                charge_dear_works
                    .in_set(GameSet::Economy)
                    .run_if(resource_changed::<RunEffects>),
            )
            .add_systems(
                FixedUpdate,
                buy_works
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
}

impl Work {
    pub const ALL: [Self; 4] = [
        Self::Walls,
        Self::Keep,
        Self::SecondReserve,
        Self::WiderCourt,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Walls => "Muralhas reforçadas",
            Self::Keep => "Torreão",
            Self::SecondReserve => "Segunda Reserva",
            Self::WiderCourt => "Corte ampliada",
        }
    }
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct BuyWork(pub Work);

#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct Works {
    bought: BTreeMap<Work, u32>,
    pub surcharge: u32,
}

impl Works {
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
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkRefusal {
    Completed,
    NotEnoughGold,
}

impl WorkRefusal {
    pub fn text(self) -> &'static str {
        match self {
            Self::Completed => "Concluída",
            Self::NotEnoughGold => "Ouro insuficiente",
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

pub fn validate_work(
    work: Work,
    works: &Works,
    gold: u32,
    balance: &WorkBalance,
) -> Result<u32, WorkRefusal> {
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

pub fn work_gain(work: Work, bought: u32, balance: &Balance, loadout: &RunLoadout) -> String {
    match work {
        Work::Walls => format!(
            "+{} de vida máxima, já curada",
            walls_bonus(balance, loadout).round() as u32
        ),
        Work::Keep => format!("O castelo atira como uma Torre de nível {}", bought + 1),
        Work::SecondReserve => "Guarda mais 1 carta entre os dias".to_string(),
        Work::WiderCourt => format!(
            "+{} carta por Mão, a partir da próxima",
            balance.works.court_cards
        ),
    }
}

fn reinforced(health: Health, bonus: f32) -> Health {
    Health {
        current: health.current + bonus,
        max: health.max + bonus,
    }
}

fn keep_rank(bought: u32, balance: &Balance) -> TowerRank {
    let level = u8::try_from(bought).unwrap_or(u8::MAX);
    TowerRank(tower_damage_factor(level, &balance.constructions))
}

fn charge_dear_works(balance: Res<Balance>, effects: Res<RunEffects>, mut works: ResMut<Works>) {
    works.surcharge = effects.work_surcharge(&balance.effects);
}

#[allow(clippy::too_many_arguments)]
fn buy_works(
    mut commands: Commands,
    balance: Res<Balance>,
    loadout: Res<RunLoadout>,
    mut requests: PlanningOrders<BuyWork>,
    mut works: ResMut<Works>,
    mut effects: ResMut<RunEffects>,
    mut treasury: ResMut<Treasury>,
    mut reserve: ResMut<Reserve>,
    mut buildings: Query<(Entity, &Building, &Footprint, &mut Health)>,
) {
    for &BuyWork(work) in requests.read() {
        let Ok(price) = validate_work(work, &works, treasury.gold, &balance.works) else {
            continue;
        };
        let Some((castle, _, footprint, mut health)) = buildings
            .iter_mut()
            .find(|(_, building, ..)| building.kind == BuildingKind::Castle)
        else {
            continue;
        };
        treasury.gold -= price;
        works.add(work);
        effects.use_up(RunEffect::DearWork);
        works.surcharge = effects.work_surcharge(&balance.effects);
        match work {
            Work::Walls => *health = reinforced(*health, walls_bonus(&balance, &loadout)),
            Work::Keep => {
                commands.entity(castle).insert((
                    TowerGun {
                        center: tower_center(footprint),
                    },
                    AttackCooldown::default(),
                    keep_rank(works.count(work), &balance),
                ));
            }
            Work::SecondReserve => reserve.open_space(),
            Work::WiderCourt => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::Board;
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
        let mut balance = WorkBalance::default();
        balance.walls.limit = Some(1);
        assert_eq!(
            validate_work(Work::Walls, &sim.resource::<Works>(), 0, &balance),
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
        let gain = |work, bought| work_gain(work, bought, &balance, &RunLoadout::default());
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
}
