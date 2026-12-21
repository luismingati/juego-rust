use bevy::prelude::*;

use crate::board::influence::{UpgradeBoost, boosted};
use crate::core::balance::Balance;
use crate::game::GameSet;
use crate::rounds::{RunPhase, WaveEnemy, WaveSchedule};
use crate::units::combat::{CombatStep, Health};
use crate::units::formation::{Field, Recruit, formation_slots};
use crate::units::role::Role;
use crate::units::side::Side;
use crate::units::{MoveTarget, Path, Team, Unit, UnitKind};
use crate::world::map::walkable_rect;

pub struct BattleCryPlugin;

impl Plugin for BattleCryPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<BattleStage>()
            .add_message::<BattleCry>()
            .add_systems(OnEnter(RunPhase::Battle), begin_formation)
            .add_systems(OnExit(RunPhase::Battle), end_formation)
            .add_systems(
                FixedUpdate,
                (enroll_armies.run_if(awaiting_enrollment), sound_battle_cry)
                    .chain()
                    .run_if(forming)
                    .in_set(FormationStep)
                    .in_set(GameSet::Ai),
            )
            .configure_sets(FixedUpdate, CombatStep::Resolve.run_if(battle_unleashed));
    }
}

#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FormationStep;

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub enum BattleStage {
    #[default]
    Fighting,
    Forming {
        elapsed: f32,
        enrolled: bool,
    },
}

impl BattleStage {
    pub fn is_forming(self) -> bool {
        matches!(self, BattleStage::Forming { .. })
    }
}

#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct HoldBattleCry;

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct BattleCry;

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct FormationSlot(pub Vec2);

pub fn cry_due(elapsed: f32, max_secs: f32, all_formed: bool) -> bool {
    all_formed || elapsed >= max_secs
}

pub fn is_formed(pos: Vec2, slot: Vec2, marching: bool, tolerance: f32) -> bool {
    !marching || pos.distance(slot) <= tolerance
}

pub fn battle_unleashed(stage: Option<Res<BattleStage>>) -> bool {
    stage.is_none_or(|stage| !stage.is_forming())
}

fn forming(stage: Res<BattleStage>) -> bool {
    stage.is_forming()
}

fn awaiting_enrollment(stage: Res<BattleStage>, schedule: Res<WaveSchedule>) -> bool {
    matches!(
        *stage,
        BattleStage::Forming {
            enrolled: false,
            ..
        }
    ) && schedule.released
}

fn begin_formation(mut stage: ResMut<BattleStage>) {
    *stage = BattleStage::Forming {
        elapsed: 0.0,
        enrolled: false,
    };
}

fn end_formation(mut stage: ResMut<BattleStage>) {
    *stage = BattleStage::Fighting;
}

pub fn battle_field(balance: &Balance) -> Field {
    Field {
        central_line: balance.central_line,
        half_gap: balance.formation_half_gap,
        bounds: walkable_rect(),
        spacing: balance.formation_spacing,
        rear_share: balance.rear_depth_share,
    }
}

type Enlisted<'a> = (
    Entity,
    &'a UnitKind,
    &'a Team,
    &'a Health,
    Option<&'a Role>,
    Option<&'a WaveEnemy>,
    Option<&'a UpgradeBoost>,
);

fn enroll_armies(
    mut commands: Commands,
    balance: Res<Balance>,
    mut stage: ResMut<BattleStage>,
    units: Query<Enlisted, With<Unit>>,
) {
    if let BattleStage::Forming { enrolled, .. } = stage.as_mut() {
        *enrolled = true;
    }
    let field = battle_field(&balance);
    for team in [Team::Player, Team::Enemy] {
        let (entities, recruits): (Vec<Entity>, Vec<Recruit>) = units
            .iter()
            .filter(|(_, _, other, health, ..)| **other == team && !health.is_dead())
            .map(|(entity, kind, _, _, role, enemy, boost)| {
                let recruit = Recruit {
                    kind: *kind,
                    range: boosted(*balance.combat(*kind), boost).range,
                    role: role.copied().unwrap_or_default(),
                    boss: enemy.is_some_and(|enemy| enemy.spec.is_boss()),
                };
                (entity, recruit)
            })
            .unzip();
        let slots = formation_slots(&recruits, Side::of(team), &field);
        for (entity, slot) in entities.into_iter().zip(slots) {
            commands
                .entity(entity)
                .insert((FormationSlot(slot), MoveTarget(slot)));
        }
    }
}

fn sound_battle_cry(
    mut commands: Commands,
    time: Res<Time>,
    balance: Res<Balance>,
    hold: Option<Res<HoldBattleCry>>,
    mut stage: ResMut<BattleStage>,
    mut cry: MessageWriter<BattleCry>,
    ranks: Query<(Entity, &Transform, &FormationSlot, &Health, Has<MoveTarget>)>,
) {
    let BattleStage::Forming { elapsed, enrolled } = stage.as_mut() else {
        return;
    };
    *elapsed += time.delta_secs();
    if !*enrolled {
        return;
    }
    let all_formed = ranks
        .iter()
        .filter(|(.., health, _)| !health.is_dead())
        .all(|(_, transform, slot, _, marching)| {
            is_formed(
                transform.translation.truncate(),
                slot.0,
                marching,
                balance.formation_tolerance,
            )
        });
    if hold.is_some() || !cry_due(*elapsed, balance.formation_max_secs, all_formed) {
        return;
    }
    *stage = BattleStage::Fighting;
    for (entity, ..) in &ranks {
        commands
            .entity(entity)
            .remove::<(FormationSlot, MoveTarget, Path)>();
    }
    cry.write(BattleCry);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::{Board, Construction, ConstructionKind, Lot};
    use crate::buildings::{Building, BuildingKind};
    use crate::core::sim::Sim;
    use crate::rounds::StartBattle;
    use crate::rounds::speed::CycleBattleSpeed;
    use crate::units::combat::Target;
    use crate::world::map::TILE;

    const FRONT_GAP_TOLERANCE: f32 = 0.25 * TILE;

    fn phase(sim: &Sim) -> RunPhase {
        *sim.world().resource::<State<RunPhase>>().get()
    }

    fn stage(sim: &Sim) -> BattleStage {
        sim.resource::<BattleStage>()
    }

    fn planned(extra_board: &[(Lot, ConstructionKind)]) -> Sim {
        let mut sim = Sim::new_run();
        sim.step();
        let mut board = sim.world_mut().resource_mut::<Board>();
        for (lot, kind) in extra_board {
            board.place(*lot, Construction::new(*kind));
        }
        sim.step();
        sim
    }

    fn start_battle(sim: &mut Sim) {
        sim.world_mut().write_message(StartBattle);
        sim.step();
        sim.step();
        assert_eq!(phase(sim), RunPhase::Battle);
    }

    fn mixed_board() -> Vec<(Lot, ConstructionKind)> {
        vec![
            (Lot::new(0, 1), ConstructionKind::Archery),
            (Lot::new(1, 2), ConstructionKind::Lancery),
            (Lot::new(0, 2), ConstructionKind::Monastery),
        ]
    }

    fn ranks(sim: &mut Sim, team: Team) -> Vec<(Entity, UnitKind, Role, Vec2)> {
        sim.world_mut()
            .query::<(Entity, &UnitKind, &Team, &Transform, Option<&Role>)>()
            .iter(sim.world())
            .filter(|(_, _, other, ..)| **other == team)
            .map(|(entity, kind, _, transform, role)| {
                (
                    entity,
                    *kind,
                    role.copied().unwrap_or_default(),
                    transform.translation.truncate(),
                )
            })
            .collect()
    }

    fn front_x(sim: &mut Sim, team: Team) -> f32 {
        let xs = ranks(sim, team)
            .into_iter()
            .filter(|(_, kind, role, _)| {
                matches!(kind, UnitKind::Warrior | UnitKind::Lancer) && *role != Role::Runner
            })
            .map(|(.., pos)| pos.x);
        match team {
            Team::Player => xs.fold(f32::MIN, f32::max),
            Team::Enemy => xs.fold(f32::MAX, f32::min),
        }
    }

    fn formed_armies(extra_board: &[(Lot, ConstructionKind)], double_wave: bool) -> Sim {
        let mut sim = planned(extra_board);
        if double_wave {
            let mut schedule = sim.world_mut().resource_mut::<WaveSchedule>();
            let plan = schedule.plan.as_mut().unwrap();
            let copies = plan.enemies.clone();
            plan.enemies.extend(copies);
        }
        sim.world_mut().insert_resource(HoldBattleCry);
        start_battle(&mut sim);
        sim.run_secs(10.0);
        assert!(stage(&sim).is_forming());
        sim
    }

    fn everyone_unhurt(sim: &mut Sim) -> bool {
        sim.world_mut()
            .query::<&Health>()
            .iter(sim.world())
            .all(|health| !health.is_wounded())
    }

    #[test]
    fn both_armies_form_three_tiles_apart_with_the_rear_behind() {
        let mut sim = formed_armies(&mixed_board(), false);
        let player_front = front_x(&mut sim, Team::Player);
        let enemy_front = front_x(&mut sim, Team::Enemy);
        let balance = sim.resource::<Balance>();
        let gap = enemy_front - player_front;
        assert!(
            (gap - 3.0 * TILE).abs() < FRONT_GAP_TOLERANCE,
            "fronts {player_front} and {enemy_front}"
        );
        assert!((player_front - (balance.central_line - 1.5 * TILE)).abs() < FRONT_GAP_TOLERANCE);
        let rear = |kind: UnitKind| matches!(kind, UnitKind::Archer | UnitKind::Monk);
        let player = ranks(&mut sim, Team::Player);
        assert!(player.iter().any(|(_, kind, ..)| rear(*kind)));
        for (_, kind, _, pos) in &player {
            if rear(*kind) {
                assert!(pos.x < player_front - balance.formation_spacing * 0.5);
            }
        }
        for (_, kind, _, pos) in ranks(&mut sim, Team::Enemy) {
            if rear(kind) {
                assert!(pos.x > enemy_front + balance.formation_spacing * 0.5);
            }
        }
    }

    #[test]
    fn twice_the_units_keep_the_fronts_in_the_same_place() {
        let mut small = formed_armies(&mixed_board(), false);
        let mut board = mixed_board();
        board.push((Lot::new(2, 1), ConstructionKind::Barracks));
        board.push((Lot::new(2, 2), ConstructionKind::Barracks));
        let mut big = formed_armies(&board, true);
        assert!(ranks(&mut big, Team::Enemy).len() >= 2 * ranks(&mut small, Team::Enemy).len());
        assert!(ranks(&mut big, Team::Player).len() > ranks(&mut small, Team::Player).len());
        for team in [Team::Player, Team::Enemy] {
            let shift = front_x(&mut big, team) - front_x(&mut small, team);
            assert!(shift.abs() < FRONT_GAP_TOLERANCE, "{team:?} moved {shift}");
        }
    }

    #[test]
    fn nobody_strikes_before_the_cry_not_even_the_towers() {
        let mut sim = planned(&[]);
        sim.spawn_building(BuildingKind::Tower, IVec2::new(30, 4));
        start_battle(&mut sim);
        let mut forming_secs = 0.0;
        while stage(&sim).is_forming() {
            assert!(everyone_unhurt(&mut sim), "dano aos {forming_secs:.2} s");
            sim.step();
            forming_secs += 1.0 / 64.0;
            assert!(forming_secs < 9.0);
        }
        assert!(forming_secs > 1.0);
        let tower_fired = sim.run_until(3.0, |sim| {
            sim.world_mut()
                .query::<(&Building, &crate::units::combat::AttackCooldown)>()
                .iter(sim.world())
                .any(|(building, cooldown)| {
                    building.kind == BuildingKind::Tower && cooldown.0 > 0.0
                })
        });
        assert!(tower_fired);
        let fought = sim.run_until(6.0, |sim| !everyone_unhurt(sim));
        assert!(fought);
    }

    #[test]
    fn the_cry_comes_at_the_time_limit_when_a_straggler_is_late() {
        let mut sim = planned(&[(Lot::new(0, 1), ConstructionKind::Monastery)]);
        sim.world_mut().resource_mut::<Balance>().monk.speed = 20.0;
        start_battle(&mut sim);
        sim.run_until(1.0, |sim| {
            matches!(stage(sim), BattleStage::Forming { enrolled: true, .. })
        });
        let straggler = ranks(&mut sim, Team::Player)
            .into_iter()
            .find(|(_, kind, ..)| *kind == UnitKind::Monk)
            .unwrap()
            .0;
        let slot = sim.get::<FormationSlot>(straggler).0;
        let mut cried_at = 0.0;
        sim.run_until(10.0, |sim| match stage(sim) {
            BattleStage::Forming { elapsed, .. } => {
                cried_at = elapsed;
                false
            }
            BattleStage::Fighting => true,
        });
        assert!(!stage(&sim).is_forming());
        let limit = sim.resource::<Balance>().formation_max_secs;
        assert!((cried_at - limit).abs() < 0.05, "Grito aos {cried_at} s");
        assert!(sim.pos(straggler).distance(slot) > TILE);
        assert!(!sim.has::<FormationSlot>(straggler));
    }

    #[test]
    fn the_cry_comes_as_soon_as_everyone_is_formed() {
        let mut sim = planned(&[]);
        start_battle(&mut sim);
        let mut cried_at = 0.0;
        sim.run_until(10.0, |sim| match stage(sim) {
            BattleStage::Forming { elapsed, .. } => {
                cried_at = elapsed;
                false
            }
            BattleStage::Fighting => true,
        });
        assert!(cried_at > 1.0);
        assert!(cried_at < sim.resource::<Balance>().formation_max_secs - 1.0);
    }

    #[test]
    fn a_troop_raised_during_the_fight_goes_straight_into_combat() {
        let mut sim = planned(&[]);
        start_battle(&mut sim);
        sim.run_until(10.0, |sim| !stage(sim).is_forming());
        let enemy_front = front_x(&mut sim, Team::Enemy);
        let tile = crate::core::grid::world_to_tile(Vec2::new(enemy_front - 2.0 * TILE, 0.0));
        let fresh = sim.spawn_player(UnitKind::Warrior, IVec2::new(tile.x, 9));
        sim.step();
        sim.step();
        assert!(sim.has::<Target>(fresh));
        assert!(!sim.has::<FormationSlot>(fresh));
    }

    fn steps_to_form(speed_presses: usize) -> usize {
        let mut sim = planned(&[]);
        start_battle(&mut sim);
        for _ in 0..speed_presses {
            sim.world_mut().write_message(CycleBattleSpeed);
        }
        let mut steps = 0;
        while stage(&sim).is_forming() {
            sim.step();
            steps += 1;
            assert!(steps < 64 * 10);
        }
        steps
    }

    #[test]
    fn at_quadruple_speed_the_formation_takes_a_quarter_of_the_real_time() {
        let normal = steps_to_form(0) as f32;
        let fast = steps_to_form(2) as f32;
        let ratio = normal / fast;
        assert!(
            (ratio - 4.0).abs() < 0.3,
            "{normal} passos a 1×, {fast} a 4×"
        );
    }

    #[test]
    fn the_cry_comes_when_everyone_is_formed_or_time_runs_out() {
        assert!(!cry_due(2.0, 8.0, false));
        assert!(cry_due(2.0, 8.0, true));
        assert!(cry_due(8.0, 8.0, false));
        assert!(cry_due(9.0, 8.0, false));
    }

    #[test]
    fn a_unit_is_formed_on_its_slot_or_once_it_stopped_marching() {
        let slot = Vec2::new(100.0, 0.0);
        assert!(is_formed(Vec2::new(110.0, 0.0), slot, true, 32.0));
        assert!(!is_formed(Vec2::new(200.0, 0.0), slot, true, 32.0));
        assert!(is_formed(Vec2::new(200.0, 0.0), slot, false, 32.0));
    }
}
