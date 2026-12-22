use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::board::Board;
use crate::board::refinements::refined_kill_gold;
use crate::board::terrain::VeinDust;
use crate::cards::decrees::{Decrees, kill_gold};
use crate::core::balance::Balance;
use crate::economy::Treasury;
use crate::game::GameSet;
use crate::meta::loadout::RunLoadout;
use crate::rounds::reinforcements::Reinforcement;
use crate::rounds::run_effects::RunEffects;
use crate::rounds::traits::{WaveTrait, WaveTraits, has_trait};
use crate::rounds::waves::{WaveBalance, enemy_points, gold_for_kill};
use crate::rounds::{Empowered, PlanningStarted, WaveEnemy, empowerment_of};
use crate::units::combat::despawn_dead;
use crate::units::kills::{EnemyKilled, credit_kills};

pub struct BountyPlugin;

impl Plugin for BountyPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RoundGold>()
            .add_message::<KillGoldEarned>()
            .add_systems(FixedUpdate, reset_round_gold.in_set(GameSet::Orders))
            .add_systems(
                FixedUpdate,
                pay_kill_gold
                    .in_set(GameSet::Cleanup)
                    .after(credit_kills)
                    .before(despawn_dead),
            );
    }
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RoundGold {
    pub income: u32,
    pub market: u32,
    pub from_kills: u32,
    pub interest: u32,
    pub reward: u32,
    pub golden: u32,
    pub leased: u32,
    pub pension: u32,
    pub interest_capped: bool,
}

impl RoundGold {
    pub fn total(&self) -> u32 {
        self.settled().saturating_add(self.from_kills)
    }

    pub fn settled(&self) -> u32 {
        [
            self.income,
            self.market,
            self.interest,
            self.reward,
            self.golden,
            self.pension,
        ]
        .into_iter()
        .fold(0, u32::saturating_add)
    }
}

#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct KillGoldEarned {
    pub enemy: Entity,
    pub amount: u32,
    pub position: Vec2,
}

pub fn kill_payout(amount: u32, kills: u32, traits: Option<&WaveTraits>) -> u32 {
    if has_trait(traits, WaveTrait::Miserly) {
        0
    } else {
        amount.saturating_mul(kills)
    }
}

pub fn bounty(enemy: &WaveEnemy, empowered: Option<&Empowered>, balance: &WaveBalance) -> u32 {
    let points = enemy_points(enemy.spec, balance) * empowerment_of(empowered);
    gold_for_kill(points, balance)
}

fn reset_round_gold(
    mut started: MessageReader<PlanningStarted>,
    mut round_gold: ResMut<RoundGold>,
) {
    if started.read().count() > 0 {
        *round_gold = RoundGold::default();
    }
}

#[derive(SystemParam)]
pub struct KillGold<'w, 's> {
    treasury: ResMut<'w, Treasury>,
    round_gold: ResMut<'w, RoundGold>,
    earned: MessageWriter<'w, KillGoldEarned>,
    effects: Res<'w, RunEffects>,
    balance: Res<'w, Balance>,
    reinforcements: Query<'w, 's, (), With<Reinforcement>>,
    loadout: Res<'w, RunLoadout>,
    board: Res<'w, Board>,
    dust: ResMut<'w, VeinDust>,
}

impl KillGold<'_, '_> {
    pub fn pay(
        &mut self,
        kill: &EnemyKilled,
        per_kill: u32,
        traits: Option<&WaveTraits>,
        lift: f32,
    ) {
        let house = self
            .loadout
            .rule()
            .bounty_multiplier(&self.balance.lineages);
        let per_kill = per_kill.saturating_mul(house);
        let amount = kill_payout(per_kill, kill.count.saturating_mul(kill.prize), traits);
        let amount = amount.saturating_mul(self.effects.kill_gold_factor(&self.balance.effects));
        if amount == 0 || self.reinforcements.contains(kill.enemy) {
            return;
        }
        let mined = kill.credit.lot().map_or(0, |lot| {
            let terrains = &self.balance.board.terrains;
            self.dust.mined(&self.board, lot, amount, terrains)
        });
        let amount = amount.saturating_add(mined);
        self.treasury.earn(amount);
        self.round_gold.from_kills = self.round_gold.from_kills.saturating_add(amount);
        self.earned.write(KillGoldEarned {
            enemy: kill.enemy,
            amount,
            position: kill.position + Vec2::Y * lift,
        });
    }
}

fn pay_kill_gold(
    balance: Res<Balance>,
    decrees: Res<Decrees>,
    board: Res<Board>,
    mut gold: KillGold,
    mut kills: MessageReader<EnemyKilled>,
    enemies: Query<(&WaveEnemy, Option<&Empowered>, Option<&WaveTraits>)>,
) {
    let market_bounty = refined_kill_gold(&board, &balance.board.refinements);
    for kill in kills.read() {
        let Ok((enemy, empowered, traits)) = enemies.get(kill.enemy) else {
            continue;
        };
        let spoils = kill_gold(
            bounty(enemy, empowered, &balance.waves),
            &decrees,
            &balance.decrees,
        );
        gold.pay(kill, spoils.saturating_add(market_bounty), traits, 0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::decrees::Decree;
    use crate::core::sim::Sim;
    use crate::meta::house_rules::RuleVariant;
    use crate::meta::lineage::Lineage;
    use crate::rounds::waves::EnemySpec;
    use crate::rounds::{StartBattle, spawn_wave_enemies};
    use crate::units::combat::Health;
    use crate::units::{Faction, UnitKind};

    fn spawn_enemy(sim: &mut Sim, spec: EnemySpec) -> Entity {
        let balance = sim.resource::<Balance>();
        let grid = sim.resource::<crate::core::grid::Grid>();
        let mut commands = sim.world_mut().commands();
        let spawned = spawn_wave_enemies(
            &mut commands,
            &grid,
            &balance,
            Faction::Red,
            crate::rounds::traits::WaveTraits::NONE,
            1,
            &[spec],
        );
        sim.world_mut().flush();
        sim.step();
        spawned.enemies[0].0
    }

    fn kill(sim: &mut Sim, enemy: Entity) {
        sim.edit::<Health>(enemy, |h| h.current = 0.0);
        sim.step();
    }

    fn gold(sim: &Sim) -> u32 {
        sim.resource::<Treasury>().gold
    }

    #[test]
    fn killing_a_wave_enemy_pays_gold_by_its_points() {
        let mut sim = Sim::new();
        let waves = sim.resource::<Balance>().waves;
        let warrior = spawn_enemy(&mut sim, EnemySpec::regular(UnitKind::Warrior));
        let lancer = spawn_enemy(&mut sim, EnemySpec::regular(UnitKind::Lancer));
        let before = gold(&sim);
        kill(&mut sim, warrior);
        assert!(!sim.is_alive(warrior));
        let warrior_gold = gold_for_kill(waves.warrior.points, &waves);
        assert_eq!(gold(&sim), before + warrior_gold);
        kill(&mut sim, lancer);
        let lancer_gold = gold_for_kill(waves.lancer.points, &waves);
        assert!(lancer_gold > warrior_gold);
        assert_eq!(gold(&sim), before + warrior_gold + lancer_gold);
        assert_eq!(
            sim.resource::<RoundGold>().from_kills,
            warrior_gold + lancer_gold
        );
    }

    #[test]
    fn a_richer_wave_pays_three_times_and_the_total_counts_it() {
        use crate::rounds::run_effects::{RunEffect, Term};
        let mut sim = Sim::new();
        sim.world_mut()
            .resource_mut::<RunEffects>()
            .grant(RunEffect::RicherWave, Term::Forever);
        let waves = sim.resource::<Balance>().waves;
        let warrior = spawn_enemy(&mut sim, EnemySpec::regular(UnitKind::Warrior));
        let before = gold(&sim);
        kill(&mut sim, warrior);
        let paid = 3 * gold_for_kill(waves.warrior.points, &waves);
        assert_eq!(gold(&sim), before + paid);
        assert_eq!(sim.resource::<RoundGold>().from_kills, paid);
    }

    #[test]
    fn a_miserly_kill_pays_nothing_and_any_other_pays_in_full() {
        let miserly = WaveTraits::one(WaveTrait::Miserly);
        let swift = WaveTraits::one(WaveTrait::Swift);
        assert_eq!(kill_payout(7, 1, Some(&miserly)), 0);
        assert_eq!(kill_payout(7, 1, Some(&swift.with(WaveTrait::Miserly))), 0);
        assert_eq!(kill_payout(7, 1, Some(&swift)), 7);
        assert_eq!(kill_payout(7, 1, None), 7);
    }

    #[test]
    fn a_kill_that_counts_twice_pays_twice_unless_the_wave_is_miserly() {
        let miserly = WaveTraits::one(WaveTrait::Miserly);
        assert_eq!(kill_payout(7, 2, None), 14);
        assert_eq!(kill_payout(7, 3, None), 21);
        assert_eq!(kill_payout(7, 2, Some(&miserly)), 0);
    }

    #[test]
    fn elite_pays_more_than_regular() {
        let mut sim = Sim::new();
        let regular = spawn_enemy(&mut sim, EnemySpec::regular(UnitKind::Warrior));
        let elite = spawn_enemy(&mut sim, EnemySpec::elite(UnitKind::Warrior));
        let start = gold(&sim);
        kill(&mut sim, regular);
        let regular_gold = gold(&sim) - start;
        kill(&mut sim, elite);
        let elite_gold = gold(&sim) - start - regular_gold;
        assert!(elite_gold >= regular_gold * 2);
    }

    #[test]
    fn player_deaths_pay_nothing() {
        let mut sim = Sim::new();
        let warrior = sim.spawn_player(UnitKind::Warrior, IVec2::new(5, 5));
        let before = gold(&sim);
        kill(&mut sim, warrior);
        assert_eq!(gold(&sim), before);
    }

    #[test]
    fn round_gold_resets_each_planning() {
        let mut sim = Sim::new();
        sim.spawn_castle();
        sim.start_rounds();
        sim.hold_the_line();
        sim.world_mut().write_message(StartBattle);
        sim.run_until(2.0, |sim| sim.count::<WaveEnemy>() > 0);
        let enemy = sim
            .world_mut()
            .query_filtered::<Entity, With<WaveEnemy>>()
            .iter(sim.world())
            .next()
            .unwrap();
        kill(&mut sim, enemy);
        assert!(sim.resource::<RoundGold>().from_kills > 0);
        sim.world_mut().write_message(PlanningStarted { round: 2 });
        sim.step();
        assert_eq!(sim.resource::<RoundGold>().from_kills, 0);
    }

    #[test]
    fn the_alternative_of_the_coin_doubles_every_kill_but_the_miserly_ones() {
        let earned = |variant, traits: Option<WaveTraits>| {
            let mut sim = Sim::new();
            let mut loadout = sim.world_mut().resource_mut::<RunLoadout>();
            loadout.lineage = Lineage::Coin;
            loadout.variant = variant;
            sim.world_mut()
                .insert_resource(Decrees::with(&[Decree::WarSpoils]));
            let enemy = spawn_enemy(&mut sim, EnemySpec::elite(UnitKind::Warrior));
            if let Some(traits) = traits {
                sim.world_mut().entity_mut(enemy).insert(traits);
            }
            let before = gold(&sim);
            kill(&mut sim, enemy);
            gold(&sim) - before
        };
        let original = earned(RuleVariant::Original, None);
        assert!(original > 0);
        assert_eq!(earned(RuleVariant::Alternative, None), original * 2);
        let miserly = Some(WaveTraits::one(WaveTrait::Miserly));
        assert_eq!(earned(RuleVariant::Alternative, miserly), 0);
    }
}
