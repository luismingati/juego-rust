use std::collections::{BTreeMap, HashMap};

use bevy::prelude::*;

use crate::board::squads::SquadMember;
use crate::board::{Board, BoardBuilding, Construction, ConstructionKind, Lot};
use crate::game::GameSet;
use crate::rounds::RunPhase;
use crate::units::Team;
use crate::units::combat::{CombatStep, Health, Strike, apply_strikes};
use crate::units::kills::{EnemyKilled, credit_kills};

pub struct BattleReportPlugin;

impl Plugin for BattleReportPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<BattleReport>()
            .add_systems(OnEnter(RunPhase::Battle), clear_tallies)
            .add_systems(
                FixedUpdate,
                (register_sources, record_strikes)
                    .chain()
                    .in_set(CombatStep::Apply)
                    .before(apply_strikes)
                    .run_if(in_state(RunPhase::Battle)),
            )
            .add_systems(
                FixedUpdate,
                record_kills
                    .in_set(GameSet::Cleanup)
                    .after(credit_kills)
                    .run_if(in_state(RunPhase::Battle)),
            );
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LotTally {
    pub damage: f32,
    pub kills: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    pub damage: f32,
    pub killed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReportLine {
    pub lot: Lot,
    pub construction: Construction,
    pub tally: LotTally,
}

#[derive(Resource, Clone, Debug, Default)]
pub struct BattleReport {
    tallies: BTreeMap<Lot, LotTally>,
    sources: HashMap<Entity, Lot>,
}

impl BattleReport {
    pub fn tally(&self, lot: Lot) -> LotTally {
        self.tallies.get(&lot).copied().unwrap_or_default()
    }

    pub fn record(&mut self, lot: Lot, hit: Hit) {
        self.record_damage(lot, hit.damage);
        if hit.killed {
            self.record_kill(lot);
        }
    }

    pub fn record_damage(&mut self, lot: Lot, damage: f32) {
        self.tallies.entry(lot).or_default().damage += damage;
    }

    pub fn record_kill(&mut self, lot: Lot) {
        self.tallies.entry(lot).or_default().kills += 1;
    }

    pub fn register(&mut self, source: Entity, lot: Lot) {
        self.sources.insert(source, lot);
    }

    pub fn source(&self, attacker: Entity) -> Option<Lot> {
        self.sources.get(&attacker).copied()
    }

    pub fn clear_tallies(&mut self) {
        self.tallies.clear();
    }
}

pub fn landed_hit(remaining: f32, damage: f32) -> Option<Hit> {
    (remaining > 0.0 && damage > 0.0).then(|| Hit {
        damage: damage.min(remaining),
        killed: damage >= remaining,
    })
}

pub fn fights(construction: Construction) -> bool {
    construction.kind.troop().is_some() || construction.kind == ConstructionKind::Tower
}

pub fn report_lines(board: &Board, report: &BattleReport) -> Vec<ReportLine> {
    let mut lines: Vec<ReportLine> = board
        .constructions()
        .filter(|(_, construction)| fights(*construction))
        .map(|(lot, construction)| ReportLine {
            lot,
            construction,
            tally: report.tally(lot),
        })
        .collect();
    lines.sort_by(|a, b| {
        b.tally
            .damage
            .total_cmp(&a.tally.damage)
            .then(b.tally.kills.cmp(&a.tally.kills))
            .then(a.lot.cmp(&b.lot))
    });
    lines
}

fn clear_tallies(mut report: ResMut<BattleReport>) {
    report.clear_tallies();
}

fn register_sources(
    mut report: ResMut<BattleReport>,
    members: Query<(Entity, &SquadMember), Added<SquadMember>>,
    buildings: Query<(Entity, &BoardBuilding), Added<BoardBuilding>>,
) {
    for (entity, member) in &members {
        report.register(entity, member.lot);
    }
    for (entity, building) in &buildings {
        report.register(entity, building.lot);
    }
}

fn record_strikes(
    mut strikes: MessageReader<Strike>,
    targets: Query<(&Health, &Team)>,
    mut report: ResMut<BattleReport>,
) {
    let mut remaining: HashMap<Entity, f32> = HashMap::new();
    for strike in strikes.read() {
        let Ok((health, team)) = targets.get(strike.target) else {
            continue;
        };
        if *team != Team::Enemy {
            continue;
        }
        let left = remaining.entry(strike.target).or_insert(health.current);
        let hit = landed_hit(*left, strike.damage);
        *left -= strike.damage;
        if let (Some(hit), Some(lot)) = (hit, report.source(strike.attacker)) {
            report.record_damage(lot, hit.damage);
        }
    }
}

fn record_kills(mut kills: MessageReader<EnemyKilled>, mut report: ResMut<BattleReport>) {
    for lot in kills.read().filter_map(|kill| kill.credit.lot()) {
        report.record_kill(lot);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::balance::Balance;
    use crate::core::sim::Sim;
    use crate::game::Scenario;
    use crate::rounds::{RoundState, StartBattle, WaveEnemy};

    #[test]
    fn a_hit_counts_only_the_health_it_took() {
        assert_eq!(
            landed_hit(30.0, 10.0),
            Some(Hit {
                damage: 10.0,
                killed: false
            })
        );
        assert_eq!(
            landed_hit(4.0, 10.0),
            Some(Hit {
                damage: 4.0,
                killed: true
            })
        );
        assert_eq!(landed_hit(0.0, 10.0), None);
        assert_eq!(landed_hit(-3.0, 10.0), None);
    }

    #[test]
    fn tallies_add_damage_and_kills_per_lot() {
        let mut report = BattleReport::default();
        let lot = Lot::new(1, 1);
        report.record_damage(lot, 6.0);
        report.record_damage(lot, 4.0);
        report.record_kill(lot);
        assert_eq!(
            report.tally(lot),
            LotTally {
                damage: 10.0,
                kills: 1
            }
        );
        assert_eq!(report.tally(Lot::new(0, 0)), LotTally::default());
    }

    #[test]
    fn report_lists_fighting_constructions_best_first() {
        let mut board = Board::starting();
        board.place(Lot::new(0, 0), Construction::new(ConstructionKind::Tower));
        board.place(Lot::new(2, 2), Construction::new(ConstructionKind::Market));
        let mut report = BattleReport::default();
        report.record_damage(Lot::new(0, 0), 50.0);
        report.record_kill(Lot::new(0, 0));
        let lines = report_lines(&board, &report);
        let kinds: Vec<ConstructionKind> = lines.iter().map(|l| l.construction.kind).collect();
        assert_eq!(
            kinds,
            vec![ConstructionKind::Tower, ConstructionKind::Barracks]
        );
        assert_eq!(lines[1].tally, LotTally::default());
    }

    fn phase(sim: &Sim) -> RunPhase {
        *sim.world().resource::<State<RunPhase>>().get()
    }

    fn wave_health(sim: &mut Sim) -> Vec<(Entity, f32)> {
        sim.world_mut()
            .query_filtered::<(Entity, &Health), With<WaveEnemy>>()
            .iter(sim.world())
            .map(|(entity, health)| (entity, health.max))
            .collect()
    }

    #[test]
    fn report_sums_the_damage_and_kills_of_each_construction() {
        let mut sim = Sim::build(Scenario::NewRun, |b: &mut Balance| {
            b.waves.first_round_budget = 4.0;
            b.tower_attack.damage = 12.0;
            b.tower_attack.range = 40.0 * crate::world::map::TILE;
        });
        sim.step();
        let barracks = Board::starting().center();
        let tower = Lot::new(2, 1);
        sim.world_mut()
            .resource_mut::<Board>()
            .place(tower, Construction::new(ConstructionKind::Tower));
        sim.step();
        sim.world_mut().write_message(StartBattle);
        let mut wave: HashMap<Entity, f32> = HashMap::new();
        let done = sim.run_until(90.0, |sim| {
            wave.extend(wave_health(sim));
            phase(sim) == RunPhase::Spoils
        });
        assert!(done);
        assert_eq!(sim.resource::<RoundState>().last_leak, 0.0);
        let report = sim.resource::<BattleReport>();
        let (from_barracks, from_tower) = (report.tally(barracks), report.tally(tower));
        assert!(from_barracks.damage > 0.0);
        assert!(from_tower.damage > 0.0);
        assert_eq!(from_barracks.kills + from_tower.kills, wave.len() as u32);
        let wave_health: f32 = wave.values().sum();
        let dealt = from_barracks.damage + from_tower.damage;
        assert!(
            (dealt - wave_health).abs() < 1e-2,
            "dealt {dealt}, wave had {wave_health}"
        );
    }

    #[test]
    fn the_report_counts_kills_by_the_same_credit_as_the_kill_effects() {
        use crate::board::squads::SquadMember;
        use crate::cards::decrees::{Decree, Decrees};
        use crate::units::combat::LastAttacker;
        use crate::units::kills::{Blow, KillClaim, kill_credit};

        let mut sim = Sim::new_run();
        sim.step();
        sim.world_mut()
            .insert_resource(Decrees::with(&[Decree::ExplosiveDeath]));
        sim.world_mut().write_message(StartBattle);
        sim.step();
        sim.step();
        let barracks = Board::starting().center();
        let troop = sim
            .world_mut()
            .query_filtered::<Entity, With<SquadMember>>()
            .iter(sim.world())
            .next()
            .unwrap();
        let wave: Vec<Entity> = wave_health(&mut sim).into_iter().map(|(e, _)| e).collect();
        assert!(wave.len() >= 3);
        let slay = |sim: &mut Sim, enemy: Entity, claim: Option<Blow>| {
            let mut victim = sim.world_mut().entity_mut(enemy);
            victim.insert(LastAttacker(troop));
            if let Some(blow) = claim {
                victim.insert(KillClaim::new(kill_credit(blow)));
            }
            sim.edit::<Health>(enemy, |h| h.current = 0.0);
            sim.step();
        };
        slay(&mut sim, wave[0], Some(Blow::Power));
        assert_eq!(sim.resource::<BattleReport>().tally(barracks).kills, 0);
        slay(&mut sim, wave[1], None);
        assert_eq!(sim.resource::<BattleReport>().tally(barracks).kills, 1);
        slay(&mut sim, wave[2], Some(Blow::Explosion(Some(barracks))));
        assert_eq!(sim.resource::<BattleReport>().tally(barracks).kills, 2);
    }
}
