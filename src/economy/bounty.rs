use bevy::prelude::*;

use crate::cards::effects::PlayerCards;
use crate::cards::modifiers::kill_gold;
use crate::core::balance::Balance;
use crate::economy::Treasury;
use crate::game::GameSet;
use crate::rounds::waves::{WaveBalance, enemy_points, gold_for_kill};
use crate::rounds::{PlanningStarted, WaveEnemy};
use crate::units::combat::{Health, despawn_dead};

pub struct BountyPlugin;

impl Plugin for BountyPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RoundGold>()
            .add_message::<KillGoldEarned>()
            .add_systems(FixedUpdate, reset_round_gold.in_set(GameSet::Orders))
            .add_systems(
                FixedUpdate,
                pay_kill_gold.in_set(GameSet::Cleanup).before(despawn_dead),
            );
    }
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RoundGold {
    pub income: u32,
    pub from_kills: u32,
}

impl RoundGold {
    pub fn total(&self) -> u32 {
        self.income + self.from_kills
    }
}

#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct KillGoldEarned {
    pub enemy: Entity,
    pub amount: u32,
    pub position: Vec2,
}

pub fn bounty(enemy: &WaveEnemy, cards: &PlayerCards, balance: &WaveBalance) -> u32 {
    let base = gold_for_kill(enemy_points(enemy.spec, balance), balance);
    kill_gold(&cards.collection, base)
}

fn reset_round_gold(
    mut started: MessageReader<PlanningStarted>,
    mut round_gold: ResMut<RoundGold>,
) {
    if started.read().count() > 0 {
        *round_gold = RoundGold::default();
    }
}

fn pay_kill_gold(
    balance: Res<Balance>,
    cards: Res<PlayerCards>,
    mut treasury: ResMut<Treasury>,
    mut round_gold: ResMut<RoundGold>,
    enemies: Query<(Entity, &WaveEnemy, &Health, &Transform)>,
    mut earned: MessageWriter<KillGoldEarned>,
) {
    for (entity, enemy, health, transform) in &enemies {
        if !health.is_dead() {
            continue;
        }
        let amount = bounty(enemy, &cards, &balance.waves);
        treasury.gold += amount;
        round_gold.from_kills += amount;
        earned.write(KillGoldEarned {
            enemy: entity,
            amount,
            position: transform.translation.truncate(),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::CardId;
    use crate::cards::effects::CardPicked;
    use crate::core::sim::Sim;
    use crate::rounds::waves::{EnemySpec, WaveGroup};
    use crate::rounds::{StartBattle, spawn_wave_group};
    use crate::units::{Faction, UnitKind};

    fn spawn_enemy(sim: &mut Sim, spec: EnemySpec) -> Entity {
        let balance = sim.resource::<Balance>();
        let grid = sim.resource::<crate::core::grid::Grid>();
        let group = WaveGroup {
            spawn_point: 0,
            units: vec![spec],
        };
        let mut commands = sim.world_mut().commands();
        let spawned = spawn_wave_group(&mut commands, &grid, &balance, Faction::Red, 1, &group);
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
    fn plunder_doubles_kill_gold() {
        let mut sim = Sim::new();
        sim.world_mut().write_message(CardPicked(CardId::Plunder));
        sim.step();
        let waves = sim.resource::<Balance>().waves;
        let warrior = spawn_enemy(&mut sim, EnemySpec::regular(UnitKind::Warrior));
        let before = gold(&sim);
        kill(&mut sim, warrior);
        let base = gold_for_kill(waves.warrior.points, &waves);
        assert_eq!(gold(&sim), before + base * 2);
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
}
