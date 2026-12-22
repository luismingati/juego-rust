use bevy::prelude::*;

use crate::board::doctrines::{Doctrine, Milestone};
use crate::board::specializations::{ChargeAttack, RoleBane, refresh_troop_damage};
use crate::core::balance::Balance;
use crate::game::GameSet;
use crate::rounds::WaveEnemy;
use crate::units::combat::{CombatStep, Strike, despawn_dead};
use crate::units::control::{Pushed, Stunned, renewed, yields_to_control};
use crate::units::kills::{EnemyKilled, credit_kills};
use crate::units::role::Role;
use crate::units::spatial::{SpatialGrid, rebuild_spatial_grid};
use crate::units::{Team, Unit, UnitKind};
use crate::world::map::TILE;

pub struct LanceryDoctrinesPlugin;

impl Plugin for LanceryDoctrinesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            form_phalanx
                .in_set(GameSet::Ai)
                .after(rebuild_spatial_grid)
                .before(refresh_troop_damage),
        )
        .add_systems(
            FixedUpdate,
            (shove_the_struck, stun_the_charged)
                .in_set(GameSet::Combat)
                .after(CombatStep::Apply),
        )
        .add_systems(
            FixedUpdate,
            (recharge_on_kills, follow_the_trail)
                .in_set(GameSet::Cleanup)
                .after(credit_kills)
                .before(despawn_dead),
        );
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LanceryDoctrineBalance {
    pub phalanx_bonus: Milestone<f32>,
    pub phalanx_neighbors: usize,
    pub phalanx_reach: f32,
    pub thrust_distance: Milestone<f32>,
    pub recharge_damage: f32,
    pub impact_secs: Milestone<f32>,
    pub ambush_factor: Milestone<f32>,
    pub trail_bonus: Milestone<f32>,
}

impl Default for LanceryDoctrineBalance {
    fn default() -> Self {
        Self {
            phalanx_bonus: Milestone::new(0.15, 0.3),
            phalanx_neighbors: 2,
            phalanx_reach: 1.25 * TILE,
            thrust_distance: Milestone::new(0.5 * TILE, TILE),
            recharge_damage: 5.0,
            impact_secs: Milestone::new(1.5, 3.0),
            ambush_factor: Milestone::new(2.0, 3.0),
            trail_bonus: Milestone::new(0.05, 0.1),
        }
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Phalanx {
    pub bonus: f32,
    pub most: usize,
    pub reach: f32,
    pub neighbors: usize,
}

impl Phalanx {
    pub fn factor(&self) -> f32 {
        1.0 + self.bonus * self.neighbors.min(self.most) as f32
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Thrust(pub f32);

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct FreshCharge;

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Impact {
    pub secs: f32,
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Trail {
    pub bonus: f32,
    pub runners: u32,
}

impl Trail {
    pub fn factor(&self) -> f32 {
        1.0 + self.bonus * self.runners as f32
    }
}

pub fn equip_lancery_doctrine(
    lancer: &mut EntityCommands,
    doctrine: Doctrine,
    apex: bool,
    balance: &Balance,
) {
    let doctrines = &balance.board.doctrines.lancery;
    match doctrine {
        Doctrine::Phalanx => {
            lancer.insert(Phalanx {
                bonus: doctrines.phalanx_bonus.at(apex),
                most: doctrines.phalanx_neighbors,
                reach: doctrines.phalanx_reach,
                neighbors: 0,
            });
        }
        Doctrine::Thrust => {
            lancer.insert(Thrust(doctrines.thrust_distance.at(apex)));
        }
        Doctrine::FreshCharge => {
            lancer.insert(FreshCharge);
            if apex {
                lancer.insert(ChargeAttack {
                    factor: doctrines.recharge_damage,
                    ..ChargeAttack::ready(&balance.constructions.specializations)
                });
            }
        }
        Doctrine::Impact => {
            lancer.insert(Impact {
                secs: doctrines.impact_secs.at(apex),
            });
        }
        Doctrine::Ambush => {
            let factor = doctrines.ambush_factor.at(apex);
            lancer.insert(RoleBane {
                runners: factor,
                besiegers: factor,
            });
        }
        Doctrine::Trail => {
            lancer.insert(Trail {
                bonus: doctrines.trail_bonus.at(apex),
                runners: 0,
            });
        }
        _ => {}
    }
}

fn form_phalanx(
    spatial: Res<SpatialGrid>,
    mut lancers: Query<(Entity, &Team, &Transform, &mut Phalanx)>,
    kinds: Query<&UnitKind>,
) {
    for (entity, team, transform, mut phalanx) in &mut lancers {
        let neighbors = spatial
            .within(transform.translation.truncate(), phalanx.reach)
            .iter()
            .filter(|near| {
                near.entity != entity
                    && near.team == *team
                    && kinds.get(near.entity) == Ok(&UnitKind::Lancer)
            })
            .count();
        if phalanx.neighbors != neighbors {
            phalanx.neighbors = neighbors;
        }
    }
}

type Shaken<'a> = (&'a Team, Option<&'a WaveEnemy>);

fn shove_the_struck(
    mut commands: Commands,
    balance: Res<Balance>,
    mut strikes: MessageReader<Strike>,
    lancers: Query<&Thrust>,
    foes: Query<Shaken, (With<Unit>, Without<Pushed>)>,
) {
    for strike in strikes.read() {
        let (Ok(Thrust(distance)), Ok((team, enemy))) =
            (lancers.get(strike.attacker), foes.get(strike.target))
        else {
            continue;
        };
        if yields_to_control(*team, enemy) {
            commands.entity(strike.target).insert(Pushed {
                distance: *distance,
                rest: balance.control.push_rest_secs,
            });
        }
    }
}

fn stun_the_charged(
    mut commands: Commands,
    mut strikes: MessageReader<Strike>,
    chargers: Query<(&Impact, &ChargeAttack)>,
    foes: Query<(Shaken, Option<&Stunned>), With<Unit>>,
) {
    for strike in strikes.read() {
        let (Ok((impact, charge)), Ok(((team, enemy), stunned))) =
            (chargers.get(strike.attacker), foes.get(strike.target))
        else {
            continue;
        };
        if charge.just_spent() && yields_to_control(*team, enemy) {
            commands
                .entity(strike.target)
                .insert(renewed(stunned, impact.secs));
        }
    }
}

fn recharge_on_kills(
    mut kills: MessageReader<EnemyKilled>,
    mut chargers: Query<&mut ChargeAttack, With<FreshCharge>>,
) {
    for kill in kills.read() {
        if let Some(Ok(mut charge)) = kill.attacker.map(|lancer| chargers.get_mut(lancer)) {
            charge.remaining = 0.0;
        }
    }
}

fn follow_the_trail(
    mut kills: MessageReader<EnemyKilled>,
    roles: Query<&Role>,
    mut hunters: Query<&mut Trail>,
) {
    let runners: u32 = kills
        .read()
        .filter(|kill| roles.get(kill.enemy) == Ok(&Role::Runner))
        .map(|kill| kill.count)
        .sum();
    if runners > 0 {
        for mut trail in &mut hunters {
            trail.runners += runners;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::doctrine_drill::{
        drill, first_loss, following, idle_foe, left_with, lost, recruit, sturdy, sturdy_foe,
        undecided, wave_foe,
    };
    use crate::core::sim::Sim;
    use crate::rounds::bosses::Boss;
    use crate::rounds::waves::EnemySpec;
    use crate::units::combat::{Health, LastAttacker, Target};
    use crate::world::map::walkable_rect;

    const LANCER: IVec2 = IVec2::new(10, 10);
    const FOE: IVec2 = IVec2::new(11, 10);

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < a.abs().max(1.0) * 1e-3
    }

    fn blow(doctrine: Option<Doctrine>, base: Doctrine, apex: bool, beside: usize) -> f32 {
        let mut sim = drill(crate::board::Construction {
            doctrine,
            ..following(base, apex)
        });
        let lancer = recruit(&mut sim, UnitKind::Lancer, LANCER);
        for tile in [(10, 11), (10, 9), (9, 10)].into_iter().take(beside) {
            let ally = sim.spawn_player(UnitKind::Lancer, IVec2::from(tile));
            sim.world_mut()
                .entity_mut(ally)
                .insert(crate::units::combat::DamageScale(0.0));
        }
        let foe = sturdy_foe(&mut sim, FOE);
        sim.world_mut().entity_mut(lancer).insert(Target(foe));
        first_loss(&mut sim, foe)
    }

    #[test]
    fn the_phalanx_grows_with_up_to_two_lancers_beside() {
        let phalanx = Some(Doctrine::Phalanx);
        for (apex, bonus) in [(false, 0.15), (true, 0.3)] {
            let alone = blow(phalanx, Doctrine::Phalanx, apex, 0);
            assert!(close(alone, blow(None, Doctrine::Phalanx, apex, 0)));
            for (beside, counted) in [(1, 1.0), (2, 2.0), (3, 2.0)] {
                let hit = blow(phalanx, Doctrine::Phalanx, apex, beside);
                assert!(close(hit, alone * (1.0 + bonus * counted)), "{hit}");
            }
        }
    }

    fn struck(doctrine: Doctrine, apex: bool, spec: EnemySpec) -> (Sim, Entity, Vec2) {
        let mut sim = drill(following(doctrine, apex));
        recruit(&mut sim, UnitKind::Lancer, LANCER);
        let foe = wave_foe(&mut sim, spec, FOE);
        sturdy(&mut sim, foe);
        let before = sim.pos(foe);
        first_loss(&mut sim, foe);
        (sim, foe, before)
    }

    #[test]
    fn the_thrust_pushes_the_struck_east_but_never_the_boss() {
        let common = EnemySpec::regular(UnitKind::Warrior);
        for (apex, tiles) in [(false, 0.5), (true, 1.0)] {
            let (mut sim, foe, before) = struck(Doctrine::Thrust, apex, common);
            sim.run_secs(0.4);
            let moved = sim.pos(foe).x - before.x;
            assert!((moved - tiles * TILE).abs() < 4.0, "{moved}");
        }
        let boss = EnemySpec::boss(Boss::Conqueror);
        let (mut sim, foe, before) = struck(Doctrine::Thrust, true, boss);
        sim.run_secs(0.4);
        assert!((sim.pos(foe).x - before.x).abs() < 4.0);
    }

    #[test]
    fn the_push_stops_at_the_edge_of_the_field() {
        let mut sim = drill(following(Doctrine::Thrust, true));
        let edge = crate::core::grid::world_to_tile(walkable_rect().max - Vec2::splat(1.0));
        let foe = sturdy_foe(&mut sim, IVec2::new(edge.x, 10));
        sim.world_mut().entity_mut(foe).insert(Pushed {
            distance: 5.0 * TILE,
            rest: 1.0,
        });
        sim.run_secs(0.9);
        assert!(sim.pos(foe).x <= walkable_rect().max.x);
    }

    fn charge_after_a_kill(construction: crate::board::Construction) -> ChargeAttack {
        let mut sim = drill(construction);
        let lancer = recruit(&mut sim, UnitKind::Lancer, LANCER);
        sim.step();
        sim.edit::<ChargeAttack>(lancer, |charge| charge.remaining = 5.0);
        let prey = idle_foe(&mut sim, UnitKind::Warrior, IVec2::new(20, 16));
        sim.world_mut()
            .entity_mut(prey)
            .insert(LastAttacker(lancer));
        left_with(&mut sim, prey, 0.0);
        sim.step();
        sim.get::<ChargeAttack>(lancer)
    }

    #[test]
    fn a_kill_recharges_the_charge_and_the_apex_hits_five_times_harder() {
        let base = following(Doctrine::FreshCharge, false);
        assert!(charge_after_a_kill(undecided(base)).remaining > 4.0);
        let fresh = charge_after_a_kill(base);
        assert_eq!((fresh.remaining, fresh.factor), (0.0, 3.0));
        let apex = charge_after_a_kill(following(Doctrine::FreshCharge, true));
        assert_eq!((apex.remaining, apex.factor), (0.0, 5.0));
    }

    #[test]
    fn the_impact_of_the_charge_stuns_but_not_the_boss() {
        let common = EnemySpec::regular(UnitKind::Warrior);
        for (apex, secs) in [(false, 1.5), (true, 3.0)] {
            let (sim, foe, _) = struck(Doctrine::Impact, apex, common);
            let left = sim.get::<Stunned>(foe).remaining;
            assert!((left - secs).abs() < 0.1, "{left}");
        }
        let (sim, foe, _) = struck(Doctrine::Impact, true, EnemySpec::boss(Boss::Conqueror));
        assert!(!sim.has::<Stunned>(foe));
    }

    #[test]
    fn a_stunned_enemy_neither_walks_nor_strikes() {
        let mut sim = Sim::new();
        let ally = sim.spawn_player(UnitKind::Monk, LANCER);
        sturdy(&mut sim, ally);
        let near = sim.spawn_enemy(UnitKind::Warrior, FOE);
        let far = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(16, 10));
        for foe in [near, far] {
            sim.world_mut()
                .entity_mut(foe)
                .insert(Stunned { remaining: 1.5 });
        }
        let start = sim.pos(far);
        sim.run_secs(1.3);
        assert_eq!(lost(&sim, ally), 0.0);
        assert!(sim.pos(far).distance(start) < 1.0);
        sim.run_secs(1.5);
        assert!(!sim.has::<Stunned>(near));
        assert!(lost(&sim, ally) > 0.0);
        assert!(sim.pos(far).distance(start) > 1.0);
    }

    fn blow_on(doctrine: Option<Doctrine>, base: Doctrine, apex: bool, role: Role) -> f32 {
        let mut sim = drill(crate::board::Construction {
            doctrine,
            ..following(base, apex)
        });
        let lancer = recruit(&mut sim, UnitKind::Lancer, LANCER);
        let foe = sturdy_foe(&mut sim, FOE);
        sim.world_mut().entity_mut(foe).insert(role);
        sim.world_mut().entity_mut(lancer).insert(Target(foe));
        first_loss(&mut sim, foe)
    }

    #[test]
    fn the_ambush_reaches_besiegers_and_triples_at_the_apex() {
        let ambush = Some(Doctrine::Ambush);
        let on = |doctrine, apex, role| blow_on(doctrine, Doctrine::Ambush, apex, role);
        let plain = on(None, false, Role::Common);
        assert!(close(on(None, false, Role::Runner), 2.0 * plain));
        assert!(close(on(None, false, Role::Besieger), plain));
        assert!(close(on(ambush, false, Role::Besieger), 2.0 * plain));
        let plain = on(None, true, Role::Common);
        assert!(close(on(ambush, true, Role::Besieger), 3.0 * plain));
        assert!(close(on(ambush, true, Role::Runner), 3.0 * plain));
    }

    #[test]
    fn each_fallen_runner_strengthens_the_hunters_until_the_battle_ends() {
        for (apex, bonus) in [(false, 0.05), (true, 0.1)] {
            let mut sim = drill(following(Doctrine::Trail, apex));
            let hunter = recruit(&mut sim, UnitKind::Lancer, LANCER);
            sim.step();
            for role in [Role::Runner, Role::Runner, Role::Besieger] {
                let prey = idle_foe(&mut sim, UnitKind::Warrior, IVec2::new(20, 16));
                sim.world_mut().entity_mut(prey).insert(role);
                sim.edit::<Health>(prey, |health| health.current = 0.0);
                sim.step();
            }
            let factor = sim.get::<Trail>(hunter).factor();
            assert!(close(factor, 1.0 + 2.0 * bonus), "{factor}");
        }
    }
}
