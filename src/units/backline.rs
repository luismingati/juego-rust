use std::collections::HashSet;

use bevy::prelude::*;

use crate::units::ai::nearest_within;
use crate::units::combat::in_range;
use crate::units::formation::clash_center;
use crate::units::runner::runner_past_the_line;
use crate::world::map::TILE;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BacklineBalance {
    pub threat_radius: f32,
    pub retreat_step: f32,
    pub refuge_gap: f32,
    pub heal_reach_share: f32,
}

impl Default for BacklineBalance {
    fn default() -> Self {
        Self {
            threat_radius: 1.75 * TILE,
            retreat_step: 2.0 * TILE,
            refuge_gap: 3.0 * TILE,
            heal_reach_share: 0.8,
        }
    }
}

pub type Foes = Vec<(Entity, Vec2)>;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Battlefield {
    pub threats: Foes,
    pub front_foes: Foes,
    pub clash: Option<Vec2>,
}

pub fn read_battlefield(
    backliners: &[Vec2],
    front_liners: &[Vec2],
    enemies: &[(Entity, Vec2)],
    threat_radius: f32,
    contact_reach: f32,
) -> Battlefield {
    let touching = |pos: Vec2, others: &[Vec2], reach: f32| {
        others.iter().any(|other| in_range(pos, *other, reach))
    };
    let threats = enemies
        .iter()
        .copied()
        .filter(|(_, pos)| touching(*pos, backliners, threat_radius))
        .collect();
    let front_foes = enemies
        .iter()
        .copied()
        .filter(|(_, pos)| touching(*pos, front_liners, contact_reach))
        .collect();
    let engaged: Vec<Vec2> = front_liners
        .iter()
        .copied()
        .filter(|pos| {
            enemies
                .iter()
                .any(|(_, foe)| in_range(*pos, *foe, contact_reach))
        })
        .collect();
    Battlefield {
        threats,
        front_foes,
        clash: clash_center(&engaged),
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArcherAim {
    pub from: Vec2,
    pub range: f32,
    pub front_x: Option<f32>,
}

pub fn closest_to(
    center: Vec2,
    from: Vec2,
    range: f32,
    candidates: &[(Entity, Vec2)],
) -> Option<Entity> {
    candidates
        .iter()
        .filter(|(_, pos)| in_range(from, *pos, range))
        .min_by(|a, b| {
            a.1.distance_squared(center)
                .total_cmp(&b.1.distance_squared(center))
        })
        .map(|(entity, _)| *entity)
}

pub fn archer_target(
    aim: ArcherAim,
    runners: &[(Entity, Vec2)],
    field: &Battlefield,
) -> Option<Entity> {
    runner_past_the_line(aim.from, aim.range, aim.front_x, runners)
        .or_else(|| nearest_within(aim.from, aim.range, field.threats.iter().copied()))
        .or_else(|| {
            field
                .clash
                .and_then(|center| closest_to(center, aim.from, aim.range, &field.front_foes))
        })
}

pub fn nearest_threat(from: Vec2, radius: f32, enemies: &[(Entity, Vec2)]) -> Option<Vec2> {
    let chosen = nearest_within(from, radius, enemies.iter().copied())?;
    enemies
        .iter()
        .find(|(entity, _)| *entity == chosen)
        .map(|(_, pos)| *pos)
}

pub fn retreat_point(pos: Vec2, threat: Vec2, step: f32, bounds: Rect) -> Vec2 {
    let away = (pos - threat).normalize_or(Vec2::NEG_X);
    let turns = [0.0_f32, 50.0, -50.0, 90.0, -90.0];
    turns
        .iter()
        .map(|degrees| {
            let heading = Vec2::from_angle(degrees.to_radians()).rotate(away);
            (pos + heading * step).clamp(bounds.min, bounds.max)
        })
        .find(|point| point.distance(pos) >= step * 0.5)
        .unwrap_or(pos)
}

pub fn refuge_point(
    pos: Vec2,
    threat: Vec2,
    front_x: Option<f32>,
    rules: &BacklineBalance,
    bounds: Rect,
) -> Vec2 {
    let away = retreat_point(pos, threat, rules.retreat_step, bounds);
    let x = front_x.map_or(away.x, |front| away.x.min(front - rules.refuge_gap));
    let behind = Vec2::new(x, away.y).clamp(bounds.min, bounds.max);
    let safer = behind.distance(threat) >= pos.distance(threat) + rules.retreat_step / 2.0;
    if safer { behind } else { away }
}

pub fn heal_limit(under_attack: bool, hold_x: Option<f32>) -> Option<f32> {
    hold_x.filter(|_| under_attack)
}

pub fn reachable_from_behind(patient: Vec2, limit: Option<f32>, reach: f32) -> bool {
    limit.is_none_or(|x| patient.x <= x + reach)
}

pub fn heal_spot(patient: Vec2, limit: Option<f32>) -> Vec2 {
    limit.map_or(patient, |x| Vec2::new(patient.x.min(x), patient.y))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Guard {
    pub entity: Entity,
    pub pos: Vec2,
    pub target: Option<Entity>,
    pub free: bool,
}

pub fn assign_rescuers(
    threats: &[(Entity, Vec2)],
    guards: &[Guard],
    contact_reach: f32,
) -> Vec<(Entity, Entity)> {
    let mut taken: HashSet<Entity> = HashSet::new();
    let mut pairs = Vec::new();
    for &(threat, at) in threats {
        let already = guards.iter().find(|g| {
            g.target == Some(threat)
                && (g.free || in_range(g.pos, at, contact_reach))
                && !taken.contains(&g.entity)
        });
        let nearest = || {
            guards
                .iter()
                .filter(|g| g.free && !taken.contains(&g.entity))
                .min_by(|a, b| {
                    a.pos
                        .distance_squared(at)
                        .total_cmp(&b.pos.distance_squared(at))
                })
        };
        if let Some(guard) = already.or_else(nearest) {
            taken.insert(guard.entity);
            pairs.push((guard.entity, threat));
        }
    }
    pairs
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::balance::Balance;
    use crate::core::grid::world_to_tile;
    use crate::core::sim::Sim;
    use crate::units::UnitKind;
    use crate::units::ai::rally_x;
    use crate::units::combat::{Health, Target};

    fn entity(n: u32) -> Entity {
        Entity::from_raw_u32(n).unwrap()
    }

    fn field() -> Rect {
        Rect::new(0.0, 0.0, 2000.0, 1000.0)
    }

    const AIM: ArcherAim = ArcherAim {
        from: Vec2::new(400.0, 500.0),
        range: 300.0,
        front_x: Some(600.0),
    };

    #[test]
    fn archers_shoot_threats_to_the_backline_before_the_clash_center() {
        let center_foe = (entity(1), Vec2::new(620.0, 500.0));
        let threat = (entity(2), Vec2::new(450.0, 560.0));
        let field = Battlefield {
            threats: vec![threat],
            front_foes: vec![center_foe],
            clash: Some(Vec2::new(600.0, 500.0)),
        };
        assert_eq!(archer_target(AIM, &[], &field), Some(entity(2)));
        let calm = Battlefield {
            threats: vec![],
            ..field
        };
        assert_eq!(archer_target(AIM, &[], &calm), Some(entity(1)));
    }

    #[test]
    fn runners_past_the_line_come_before_everything() {
        let runner = (entity(3), Vec2::new(500.0, 300.0));
        let field = Battlefield {
            threats: vec![(entity(2), Vec2::new(450.0, 560.0))],
            front_foes: vec![(entity(1), Vec2::new(620.0, 500.0))],
            clash: Some(Vec2::new(600.0, 500.0)),
        };
        assert_eq!(archer_target(AIM, &[runner], &field), Some(entity(3)));
        let ahead = (entity(4), Vec2::new(650.0, 300.0));
        assert_eq!(archer_target(AIM, &[ahead], &field), Some(entity(2)));
    }

    #[test]
    fn in_the_clash_archers_pick_the_foe_closest_to_the_center() {
        let foes = vec![
            (entity(1), Vec2::new(620.0, 380.0)),
            (entity(2), Vec2::new(630.0, 505.0)),
            (entity(3), Vec2::new(1500.0, 500.0)),
        ];
        let field = Battlefield {
            threats: vec![],
            front_foes: foes,
            clash: Some(Vec2::new(600.0, 500.0)),
        };
        assert_eq!(archer_target(AIM, &[], &field), Some(entity(2)));
        let far_center = Battlefield {
            clash: Some(Vec2::new(1500.0, 500.0)),
            ..field.clone()
        };
        assert_eq!(archer_target(AIM, &[], &far_center), Some(entity(2)));
        let no_clash = Battlefield {
            clash: None,
            ..field
        };
        assert_eq!(archer_target(AIM, &[], &no_clash), None);
    }

    #[test]
    fn the_battlefield_lists_threats_foes_in_contact_and_the_clash_center() {
        let backliners = [Vec2::new(100.0, 100.0)];
        let front = [Vec2::new(300.0, 100.0), Vec2::new(300.0, 300.0)];
        let enemies = [
            (entity(1), Vec2::new(150.0, 100.0)),
            (entity(2), Vec2::new(350.0, 100.0)),
            (entity(3), Vec2::new(900.0, 100.0)),
        ];
        let field = read_battlefield(&backliners, &front, &enemies, 80.0, 80.0);
        assert_eq!(field.threats, vec![enemies[0]]);
        assert_eq!(field.front_foes, vec![enemies[1]]);
        assert_eq!(field.clash, Some(Vec2::new(300.0, 100.0)));
    }

    #[test]
    fn retreat_moves_away_from_the_threat_and_slides_along_walls() {
        let away = retreat_point(
            Vec2::new(500.0, 500.0),
            Vec2::new(560.0, 500.0),
            100.0,
            field(),
        );
        assert_eq!(away, Vec2::new(400.0, 500.0));
        let cornered = retreat_point(
            Vec2::new(0.0, 500.0),
            Vec2::new(60.0, 500.0),
            100.0,
            field(),
        );
        assert!(cornered.distance(Vec2::new(0.0, 500.0)) >= 50.0);
        assert!(cornered.distance(Vec2::new(60.0, 500.0)) > 60.0);
    }

    #[test]
    fn the_refuge_is_behind_the_front() {
        let rules = BacklineBalance {
            retreat_step: 100.0,
            refuge_gap: 150.0,
            ..default()
        };
        let pos = Vec2::new(550.0, 500.0);
        let threat = Vec2::new(550.0, 560.0);
        let refuge = refuge_point(pos, threat, Some(600.0), &rules, field());
        assert_eq!(refuge, Vec2::new(450.0, 400.0));
        let alone = refuge_point(pos, threat, None, &rules, field());
        assert_eq!(alone, Vec2::new(550.0, 400.0));
        let from_behind = Vec2::new(480.0, 500.0);
        let refuge = refuge_point(pos, from_behind, Some(600.0), &rules, field());
        assert_eq!(refuge, Vec2::new(650.0, 500.0));
    }

    #[test]
    fn during_the_clash_monks_heal_only_from_behind_the_line() {
        let limit = heal_limit(true, Some(500.0));
        assert_eq!(limit, Some(500.0));
        assert!(reachable_from_behind(Vec2::new(560.0, 0.0), limit, 100.0));
        assert!(!reachable_from_behind(Vec2::new(700.0, 0.0), limit, 100.0));
        assert_eq!(
            heal_spot(Vec2::new(560.0, 40.0), limit),
            Vec2::new(500.0, 40.0)
        );
        assert_eq!(
            heal_spot(Vec2::new(300.0, 40.0), limit),
            Vec2::new(300.0, 40.0)
        );
        let between = heal_limit(false, Some(500.0));
        assert!(reachable_from_behind(
            Vec2::new(5000.0, 0.0),
            between,
            100.0
        ));
        assert_eq!(heal_spot(Vec2::new(5000.0, 0.0), between).x, 5000.0);
    }

    fn guard(n: u32, x: f32, target: Option<u32>, free: bool) -> Guard {
        Guard {
            entity: entity(n),
            pos: Vec2::new(x, 0.0),
            target: target.map(entity),
            free,
        }
    }

    #[test]
    fn the_nearest_free_front_liner_answers_each_threat() {
        let threats = [(entity(10), Vec2::ZERO), (entity(11), Vec2::new(50.0, 0.0))];
        let guards = [
            guard(1, 40.0, None, false),
            guard(2, 60.0, None, true),
            guard(3, 300.0, None, true),
            guard(4, 900.0, None, true),
        ];
        assert_eq!(
            assign_rescuers(&threats, &guards, 20.0),
            vec![(entity(2), entity(10)), (entity(3), entity(11))]
        );
    }

    #[test]
    fn a_front_liner_already_on_the_threat_keeps_the_job() {
        let threats = [(entity(10), Vec2::ZERO)];
        let guards = [guard(1, 10.0, None, true), guard(2, 400.0, Some(10), true)];
        assert_eq!(
            assign_rescuers(&threats, &guards, 20.0),
            vec![(entity(2), entity(10))]
        );
        let fighting_it = [guard(1, 10.0, None, true), guard(2, 15.0, Some(10), false)];
        assert_eq!(
            assign_rescuers(&threats, &fighting_it, 20.0),
            vec![(entity(2), entity(10))]
        );
        let busy_elsewhere = [guard(1, 10.0, None, true), guard(2, 400.0, Some(10), false)];
        assert_eq!(
            assign_rescuers(&threats, &busy_elsewhere, 20.0),
            vec![(entity(1), entity(10))]
        );
        assert_eq!(assign_rescuers(&[], &guards, 20.0), vec![]);
    }

    fn tile_at(pos: Vec2, offset: IVec2) -> IVec2 {
        world_to_tile(pos) + offset
    }

    fn brute(sim: &mut Sim, tile: IVec2) -> Entity {
        let enemy = sim.spawn_enemy(UnitKind::Warrior, tile);
        sim.edit::<Health>(enemy, |h| *h = Health::full(1e6));
        enemy
    }

    fn hurt(sim: &Sim, unit: Entity) -> bool {
        sim.get::<Health>(unit).is_wounded()
    }

    #[test]
    fn a_reached_archer_backs_away_while_shooting() {
        let mut sim = Sim::new();
        let archer = sim.spawn_player(UnitKind::Archer, IVec2::new(16, 10));
        sim.run_secs(8.0);
        let start = sim.pos(archer);
        let enemy = brute(&mut sim, tile_at(start, IVec2::new(1, 0)));
        let backed = sim.run_until(5.0, |sim| {
            start.x - sim.pos(archer).x > 2.5 * TILE && hurt(sim, enemy)
        });
        assert!(backed, "arqueiro em {}", sim.pos(archer).x / TILE);
        assert!(sim.is_alive(archer));
    }

    fn wall_with_a_monk(sim: &mut Sim) -> (Vec<Entity>, Entity) {
        let warriors = (9..12)
            .map(|row| sim.spawn_player(UnitKind::Warrior, IVec2::new(12, row)))
            .collect();
        let monk = sim.spawn_player(UnitKind::Monk, IVec2::new(10, 3));
        sim.run_secs(12.0);
        (warriors, monk)
    }

    fn front_x(sim: &Sim, warriors: &[Entity]) -> f32 {
        warriors
            .iter()
            .map(|w| sim.pos(*w).x)
            .fold(f32::NEG_INFINITY, f32::max)
    }

    #[test]
    fn a_reached_monk_flees_behind_the_line() {
        let mut sim = Sim::new();
        let (warriors, monk) = wall_with_a_monk(&mut sim);
        let front = front_x(&sim, &warriors);
        let gap = sim.resource::<Balance>().backline.refuge_gap;
        let near_the_monk = tile_at(sim.pos(monk), IVec2::new(2, 0));
        let enemy = brute(&mut sim, near_the_monk);
        let fled = sim.run_until(4.0, |sim| {
            sim.pos(monk).x < front - gap + TILE / 2.0
                && sim.pos(monk).distance(sim.pos(enemy)) > 1.5 * TILE
        });
        assert!(fled, "monge em {}", sim.pos(monk) / TILE);
    }

    #[test]
    fn the_nearest_front_liner_rescues_the_backline_and_returns() {
        let mut sim = Sim::new();
        let (warriors, monk) = wall_with_a_monk(&mut sim);
        let near_the_monk = tile_at(sim.pos(monk), IVec2::new(2, 0));
        let enemy = brute(&mut sim, near_the_monk);
        let nearest = *warriors
            .iter()
            .min_by(|a, b| {
                let da = sim.pos(**a).distance(sim.pos(enemy));
                let db = sim.pos(**b).distance(sim.pos(enemy));
                da.total_cmp(&db)
            })
            .unwrap();
        let slot = sim.pos(nearest);
        let reach = sim.resource::<Balance>().clash.contact_reach;
        let rescued = sim.run_until(6.0, |sim| {
            sim.has::<Target>(nearest)
                && sim.get::<Target>(nearest).0 == enemy
                && sim.pos(nearest).distance(sim.pos(enemy)) <= reach
        });
        assert!(rescued, "guerreiro em {}", sim.pos(nearest) / TILE);
        assert!(sim.is_alive(monk));
        sim.world_mut().despawn(enemy);
        sim.run_secs(6.0);
        assert!(sim.pos(nearest).distance(slot) < TILE);
        assert!((sim.pos(nearest).x - rally_x()).abs() < TILE);
    }

    #[test]
    fn during_the_clash_the_monk_never_crosses_the_line_to_heal() {
        let mut sim = Sim::with_balance(|b| b.archer_combat.damage = 0.0);
        let (warriors, monk) = wall_with_a_monk(&mut sim);
        let patient = sim.spawn_player(UnitKind::Archer, IVec2::new(36, 2));
        sim.edit::<Health>(patient, |h| h.current = h.max / 2.0);
        let enemy = sim.spawn_enemy(UnitKind::Monk, IVec2::new(28, 10));
        sim.edit::<Health>(enemy, |h| *h = Health::full(1e6));
        let mut deepest = f32::NEG_INFINITY;
        let mut beyond = f32::NEG_INFINITY;
        for _ in 0..(64 * 10) {
            sim.step();
            deepest = deepest.max(sim.pos(monk).x);
            beyond = beyond.max(sim.pos(monk).x - front_x(&sim, &warriors));
        }
        assert!(beyond < 0.0, "monge passou {beyond} da linha");
        assert!(hurt(&sim, patient));
        assert!(deepest < sim.pos(enemy).x);
        sim.world_mut().despawn(enemy);
        let healed = sim.run_until(25.0, |sim| !hurt(sim, patient));
        assert!(healed, "monge em {}", sim.pos(monk) / TILE);
    }
}
