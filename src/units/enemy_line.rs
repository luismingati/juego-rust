use std::collections::HashMap;

use bevy::prelude::*;

use crate::core::balance::Balance;
use crate::units::UnitKind;
use crate::units::ai::is_front_liner;
use crate::units::backline::{Battlefield, Guard, assign_rescuers, read_battlefield};
use crate::units::combat::in_range;
use crate::units::formation::{Member, Slot, charge_spot, clash_center, side_line, threat_around};
use crate::units::side::Side;

pub const ENEMY_SIDE: Side = Side::East;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fighter {
    pub entity: Entity,
    pub kind: UnitKind,
    pub pos: Vec2,
    pub target: Option<Entity>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LineGroup {
    pub front_x: Option<f32>,
    pub clashing: bool,
    pub field: Battlefield,
}

#[derive(Clone, Debug, Default)]
pub struct EnemyLines {
    pub groups: Vec<LineGroup>,
    pub group_of: HashMap<Entity, usize>,
    pub slots: HashMap<Entity, Slot>,
    pub rescues: HashMap<Entity, Entity>,
    pub pace: HashMap<Entity, f32>,
}

impl EnemyLines {
    pub fn group(&self, entity: Entity) -> Option<&LineGroup> {
        self.group_of.get(&entity).map(|index| &self.groups[*index])
    }
}

fn root(parents: &mut [usize], mut i: usize) -> usize {
    while parents[i] != i {
        parents[i] = parents[parents[i]];
        i = parents[i];
    }
    i
}

pub fn clusters(points: &[Vec2], radius: f32) -> Vec<usize> {
    let mut parents: Vec<usize> = (0..points.len()).collect();
    for i in 0..points.len() {
        for j in i + 1..points.len() {
            if in_range(points[i], points[j], radius) {
                let (a, b) = (root(&mut parents, i), root(&mut parents, j));
                parents[a.max(b)] = a.min(b);
            }
        }
    }
    let mut names: HashMap<usize, usize> = HashMap::new();
    (0..points.len())
        .map(|i| {
            let leader = root(&mut parents, i);
            let next = names.len();
            *names.entry(leader).or_insert(next)
        })
        .collect()
}

pub fn group_fronts(fighters: &[Fighter], side: Side, radius: f32) -> HashMap<Entity, f32> {
    let positions: Vec<Vec2> = fighters.iter().map(|f| f.pos).collect();
    let labels = clusters(&positions, radius);
    let mut fronts: HashMap<usize, f32> = HashMap::new();
    for (fighter, label) in fighters.iter().zip(&labels) {
        if is_front_liner(fighter.kind) {
            let x = side.view_x(fighter.pos.x);
            fronts
                .entry(*label)
                .and_modify(|front| *front = front.max(x))
                .or_insert(x);
        }
    }
    fighters
        .iter()
        .zip(&labels)
        .filter_map(|(fighter, label)| fronts.get(label).map(|x| (fighter.entity, *x)))
        .collect()
}

pub fn sees_the_wall(group: &[Fighter], wall: &[Vec2], sight: f32) -> bool {
    group
        .iter()
        .any(|m| wall.iter().any(|w| in_range(m.pos, *w, sight)))
}

pub fn bloc_pace(group: &[Fighter], balance: &Balance) -> f32 {
    group
        .iter()
        .map(|m| balance.unit(m.kind).speed)
        .fold(f32::INFINITY, f32::min)
}

pub fn plan_enemy_lines(
    enemies: &[Fighter],
    players: &[Fighter],
    balance: &Balance,
    field_y: (f32, f32),
) -> EnemyLines {
    let rules = &balance.formation;
    let positions: Vec<Vec2> = enemies.iter().map(|f| f.pos).collect();
    let labels = clusters(&positions, rules.threat_group_radius);
    let wall: Vec<Vec2> = players
        .iter()
        .filter(|p| is_front_liner(p.kind))
        .map(|p| p.pos)
        .collect();
    let mut lines = EnemyLines::default();
    let count = labels.iter().max().map_or(0, |max| max + 1);
    for label in 0..count {
        let group: Vec<Fighter> = enemies
            .iter()
            .zip(&labels)
            .filter(|(_, l)| **l == label)
            .map(|(f, _)| *f)
            .collect();
        if !sees_the_wall(&group, &wall, rules.sight) {
            let pace = bloc_pace(&group, balance);
            lines.pace.extend(group.iter().map(|m| (m.entity, pace)));
            continue;
        }
        let index = lines.groups.len();
        let facing = face_the_wall(&group, players, balance, field_y, &mut lines);
        lines.groups.push(facing);
        lines
            .group_of
            .extend(group.iter().map(|m| (m.entity, index)));
    }
    lines
}

fn face_the_wall(
    group: &[Fighter],
    players: &[Fighter],
    balance: &Balance,
    field_y: (f32, f32),
    lines: &mut EnemyLines,
) -> LineGroup {
    let side = ENEMY_SIDE;
    let rules = &balance.formation;
    let reach = balance.clash.contact_reach;
    let foes: Vec<(Entity, Vec2)> = players
        .iter()
        .map(|p| (p.entity, side.view(p.pos)))
        .collect();
    let foe_positions: Vec<Vec2> = foes.iter().map(|(_, pos)| *pos).collect();
    let touching = |pos: Vec2| foe_positions.iter().any(|foe| in_range(pos, *foe, reach));
    let (front, back): (Vec<Fighter>, Vec<Fighter>) =
        group.iter().partition(|m| is_front_liner(m.kind));
    let front_view: Vec<Vec2> = front.iter().map(|m| side.view(m.pos)).collect();
    let back_view: Vec<Vec2> = back.iter().map(|m| side.view(m.pos)).collect();
    let center = group.iter().map(|m| side.view(m.pos)).sum::<Vec2>() / group.len() as f32;
    let primary = players
        .iter()
        .filter(|p| is_front_liner(p.kind))
        .map(|p| side.view(p.pos))
        .min_by(|a, b| {
            a.distance_squared(center)
                .total_cmp(&b.distance_squared(center))
        })
        .unwrap_or(center);
    let threat = threat_around(primary, &foe_positions, rules.threat_group_radius);
    let engaged: Vec<Vec2> = front_view
        .iter()
        .copied()
        .filter(|pos| touching(*pos))
        .collect();
    let clash = clash_center(&engaged);
    let spot = charge_spot(threat, clash, rules);
    let members: Vec<Member> = front
        .iter()
        .map(|m| Member {
            kind: m.kind,
            pos: m.pos,
        })
        .collect();
    let formation = side_line(side, &members, spot, clash.is_none(), rules, field_y);
    for (member, slot) in front.iter().zip(formation.slots) {
        if let Some(slot) = slot {
            lines.slots.insert(member.entity, slot);
        }
    }
    let field = read_battlefield(
        &back_view,
        &front_view,
        &foes,
        balance.backline.threat_radius,
        reach,
    );
    let guards: Vec<Guard> = front
        .iter()
        .zip(&front_view)
        .map(|(m, pos)| Guard {
            entity: m.entity,
            pos: *pos,
            target: m.target,
            free: !touching(*pos),
        })
        .collect();
    lines
        .rescues
        .extend(assign_rescuers(&field.threats, &guards, reach));
    LineGroup {
        front_x: front_view.iter().map(|pos| pos.x).reduce(f32::max),
        clashing: clash.is_some(),
        field,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::grid::world_to_tile;
    use crate::core::sim::Sim;
    use crate::units::Team;
    use crate::units::formation::{FormationBalance, Rank};
    use crate::world::map::TILE;

    fn entity(n: u32) -> Entity {
        Entity::from_raw_u32(n).unwrap()
    }

    fn fighter(n: u32, kind: UnitKind, x: f32, y: f32) -> Fighter {
        Fighter {
            entity: entity(n),
            kind,
            pos: Vec2::new(x, y),
            target: None,
        }
    }

    const FIELD: (f32, f32) = (-600.0, 600.0);

    #[test]
    fn nearby_enemies_form_one_assault_and_far_ones_another() {
        let points = [
            Vec2::new(0.0, 0.0),
            Vec2::new(900.0, 0.0),
            Vec2::new(50.0, 0.0),
            Vec2::new(100.0, 0.0),
            Vec2::new(950.0, 0.0),
        ];
        assert_eq!(clusters(&points, 60.0), vec![0, 1, 0, 0, 1]);
        assert!(clusters(&[], 60.0).is_empty());
    }

    #[test]
    fn an_assault_marches_at_the_pace_of_its_slowest_until_it_sees_the_wall() {
        let balance = Balance::default();
        let assault = [
            fighter(1, UnitKind::Warrior, 1500.0, 0.0),
            fighter(2, UnitKind::Lancer, 1550.0, 0.0),
        ];
        let far_wall = [fighter(9, UnitKind::Warrior, 0.0, 0.0)];
        let lines = plan_enemy_lines(&assault, &far_wall, &balance, FIELD);
        assert!(lines.groups.is_empty());
        assert_eq!(lines.pace[&entity(1)], balance.unit(UnitKind::Lancer).speed);
        let near_wall = [fighter(9, UnitKind::Warrior, 1500.0 - 5.0 * TILE, 0.0)];
        let lines = plan_enemy_lines(&assault, &near_wall, &balance, FIELD);
        assert_eq!(lines.groups.len(), 1);
        assert!(lines.pace.is_empty());
    }

    #[test]
    fn in_sight_of_the_wall_the_assault_lines_up_facing_west() {
        let balance = Balance::default();
        let rules = balance.formation;
        let assault = [
            fighter(1, UnitKind::Warrior, 1000.0, 0.0),
            fighter(2, UnitKind::Warrior, 1040.0, 30.0),
            fighter(3, UnitKind::Lancer, 1080.0, 0.0),
            fighter(4, UnitKind::Archer, 1150.0, 0.0),
        ];
        let wall = [
            fighter(10, UnitKind::Warrior, 600.0, -40.0),
            fighter(11, UnitKind::Warrior, 600.0, 40.0),
        ];
        let lines = plan_enemy_lines(&assault, &wall, &balance, FIELD);
        let front = [lines.slots[&entity(1)], lines.slots[&entity(2)]];
        for slot in front {
            assert_eq!(slot.rank, Rank::Front);
            assert_eq!(slot.pos.x, 600.0 + rules.meet_gap);
        }
        assert!((front[0].pos.y - front[1].pos.y).abs() >= rules.file_spacing - 0.1);
        assert_eq!(lines.slots[&entity(3)].rank, Rank::Back);
        assert!(!lines.slots.contains_key(&entity(4)));
        let group = lines.group(entity(4)).unwrap();
        assert_eq!(group.front_x, Some(-1000.0));
        assert!(!group.clashing);
    }

    #[test]
    fn each_assault_knows_its_own_front() {
        let fighters = [
            fighter(1, UnitKind::Warrior, 1000.0, 0.0),
            fighter(2, UnitKind::Monk, 1100.0, 0.0),
            fighter(3, UnitKind::Warrior, 2000.0, 500.0),
            fighter(4, UnitKind::Archer, 2100.0, 500.0),
            fighter(5, UnitKind::Archer, 3000.0, 0.0),
        ];
        let fronts = group_fronts(&fighters, ENEMY_SIDE, 200.0);
        assert_eq!(fronts[&entity(2)], -1000.0);
        assert_eq!(fronts[&entity(4)], -2000.0);
        assert!(!fronts.contains_key(&entity(5)));
    }

    fn sturdy() -> Sim {
        Sim::with_balance(|b| {
            b.warrior_combat.max_health = 1e6;
            b.lancer_combat.max_health = 1e6;
            b.archer_combat.max_health = 1e6;
            b.monk_combat.max_health = 1e6;
        })
    }

    fn spawn_all(sim: &mut Sim, team: Team, units: &[(UnitKind, IVec2)]) -> Vec<Entity> {
        units
            .iter()
            .map(|(kind, tile)| match team {
                Team::Player => sim.spawn_player(*kind, *tile),
                Team::Enemy => sim.spawn_enemy(*kind, *tile),
            })
            .collect()
    }

    fn column(kind: UnitKind, x: i32, rows: std::ops::Range<i32>) -> Vec<(UnitKind, IVec2)> {
        rows.map(|y| (kind, IVec2::new(x, y))).collect()
    }

    fn xs(sim: &Sim, units: &[Entity]) -> Vec<f32> {
        units.iter().map(|u| sim.pos(*u).x).collect()
    }

    fn min_x(sim: &Sim, units: &[Entity]) -> f32 {
        xs(sim, units).into_iter().fold(f32::INFINITY, f32::min)
    }

    fn max_x(sim: &Sim, units: &[Entity]) -> f32 {
        xs(sim, units).into_iter().fold(f32::NEG_INFINITY, f32::max)
    }

    fn near_any(sim: &Sim, unit: Entity, others: &[Entity], radius: f32) -> bool {
        others
            .iter()
            .any(|other| in_range(sim.pos(unit), sim.pos(*other), radius))
    }

    fn spread(sim: &Sim, units: &[Entity]) -> f32 {
        let center = units.iter().map(|u| sim.pos(*u)).sum::<Vec2>() / units.len() as f32;
        units
            .iter()
            .map(|u| sim.pos(*u).distance(center))
            .fold(0.0, f32::max)
    }

    fn is_vertical_line(sim: &Sim, units: &[Entity], rules: &FormationBalance) -> bool {
        let slack = rules.slot_slack + 4.0;
        let xs = xs(sim, units);
        let (low, high) = xs
            .iter()
            .fold((f32::INFINITY, f32::NEG_INFINITY), |(l, h), x| {
                (l.min(*x), h.max(*x))
            });
        let mut ys: Vec<f32> = units.iter().map(|u| sim.pos(*u).y).collect();
        ys.sort_by(f32::total_cmp);
        high - low <= 2.0 * slack
            && ys
                .windows(2)
                .all(|pair| (pair[1] - pair[0] - rules.file_spacing).abs() <= slack)
    }

    #[test]
    fn an_assault_marches_in_a_bloc_and_lines_up_when_it_sees_the_wall() {
        let mut sim = sturdy();
        sim.spawn_castle();
        let mut wall = column(UnitKind::Warrior, 22, 9..12);
        wall.extend(column(UnitKind::Lancer, 21, 9..12));
        let wall = spawn_all(&mut sim, Team::Player, &wall);
        sim.run_secs(4.0);
        let mut assault = column(UnitKind::Warrior, 34, 9..12);
        assault.extend(column(UnitKind::Lancer, 35, 9..11));
        assault.push((UnitKind::Archer, IVec2::new(36, 10)));
        let assault = spawn_all(&mut sim, Team::Enemy, &assault);
        let warriors = &assault[..3];
        let rules = sim.resource::<Balance>().formation;
        let start = spread(&sim, &assault);
        let mut widest_march = start;
        let lined_up = sim.run_until(20.0, |sim| {
            let sighted = assault
                .iter()
                .any(|a| near_any(sim, *a, &wall, rules.sight));
            if !sighted {
                widest_march = widest_march.max(spread(sim, &assault));
            }
            sighted
                && min_x(sim, warriors) - max_x(sim, &wall) < 2.5 * TILE
                && is_vertical_line(sim, warriors, &rules)
        });
        assert!(lined_up, "inimigos em {:?}", xs(&sim, warriors));
        assert!(
            widest_march < start + 0.5 * TILE,
            "o bloco abriu de {start} para {widest_march}"
        );
    }

    #[test]
    fn enemy_archers_and_monks_stay_behind_their_line_and_back_away_when_reached() {
        let mut sim = sturdy();
        spawn_all(
            &mut sim,
            Team::Player,
            &column(UnitKind::Warrior, 22, 9..12),
        );
        let mut assault = column(UnitKind::Warrior, 30, 9..12);
        assault.push((UnitKind::Archer, IVec2::new(33, 8)));
        assault.push((UnitKind::Monk, IVec2::new(33, 12)));
        let assault = spawn_all(&mut sim, Team::Enemy, &assault);
        let (front, archer, monk) = (&assault[..3], assault[3], assault[4]);
        sim.run_secs(12.0);
        for _ in 0..(64 * 3) {
            sim.step();
            let line = max_x(&sim, front);
            for backliner in [archer, monk] {
                assert!(
                    sim.pos(backliner).x > line + 0.5 * TILE,
                    "{} à frente da linha em {}",
                    sim.pos(backliner).x / TILE,
                    line / TILE
                );
            }
        }
        let (archer_start, monk_start) = (sim.pos(archer), sim.pos(monk));
        let raiders = [
            sim.spawn_player(UnitKind::Warrior, world_to_tile(archer_start) - IVec2::X),
            sim.spawn_player(UnitKind::Warrior, world_to_tile(monk_start) - IVec2::X),
        ];
        let backed_away = sim.run_until(5.0, |sim| {
            sim.pos(archer).x - archer_start.x > 1.5 * TILE
                && sim.pos(monk).x - monk_start.x > 1.5 * TILE
                && !near_any(sim, monk, &raiders, TILE)
        });
        assert!(
            backed_away,
            "arqueiro em {} e monge em {}",
            sim.pos(archer) / TILE,
            sim.pos(monk) / TILE
        );
    }

    #[test]
    fn spare_troops_go_around_the_tip_and_reach_the_enemy_backline() {
        let mut sim = sturdy();
        sim.spawn_castle();
        let mut army = column(UnitKind::Warrior, 22, 6..11);
        army.extend(column(UnitKind::Warrior, 21, 6..10));
        let army = spawn_all(&mut sim, Team::Player, &army);
        sim.run_secs(5.0);
        let mut assault = column(UnitKind::Warrior, 30, 9..11);
        assault.push((UnitKind::Archer, IVec2::new(33, 10)));
        let assault = spawn_all(&mut sim, Team::Enemy, &assault);
        let (front, archer) = (&assault[..2], assault[2]);
        let threat = sim.resource::<Balance>().backline.threat_radius;
        let reached = sim.run_until(25.0, |sim| near_any(sim, archer, &army, threat));
        assert!(reached, "arqueiro inimigo em {}", sim.pos(archer) / TILE);
        assert!(front.iter().all(|f| sim.is_alive(*f)));
        let raider = *army
            .iter()
            .find(|a| in_range(sim.pos(**a), sim.pos(archer), threat))
            .unwrap();
        assert!(sim.pos(raider).x > min_x(&sim, front));
    }

    #[test]
    fn spare_enemies_go_around_the_tip_of_the_allied_line() {
        let mut sim = sturdy();
        sim.spawn_castle();
        let mut army = column(UnitKind::Warrior, 22, 9..12);
        army.push((UnitKind::Archer, IVec2::new(19, 10)));
        let army = spawn_all(&mut sim, Team::Player, &army);
        let (wall, archer) = (&army[..3], army[3]);
        sim.run_secs(5.0);
        let mut horde = column(UnitKind::Warrior, 31, 6..12);
        horde.extend(column(UnitKind::Warrior, 32, 7..12));
        let horde = spawn_all(&mut sim, Team::Enemy, &horde);
        let threat = sim.resource::<Balance>().backline.threat_radius;
        let reached = sim.run_until(25.0, |sim| near_any(sim, archer, &horde, threat));
        assert!(reached, "arqueiro aliado em {}", sim.pos(archer) / TILE);
        let raider = *horde
            .iter()
            .find(|h| in_range(sim.pos(**h), sim.pos(archer), threat))
            .unwrap();
        assert!(sim.pos(raider).x < max_x(&sim, wall));
    }
}
