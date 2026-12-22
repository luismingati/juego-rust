use std::collections::BTreeMap;

use bevy::prelude::*;

use crate::board::{Board, Lot};
use crate::cards::decrees::{Decree, Decrees};
use crate::cards::fusions::Fusion;
use crate::core::balance::Balance;
use crate::game::GameSet;
use crate::rounds::{RunPhase, WaveEnemy, conclude_battle};
use crate::units::burst::{Burst, spawn_burst};
use crate::units::combat::{DamageScale, Health, damage_scale, despawn_dead};
use crate::units::kills::{EnemyKilled, KillCredit, credit_kills};
use crate::units::{UnitKind, spawn_player_unit};

pub struct TurncoatsPlugin;

impl Plugin for TurncoatsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SquadKills>()
            .add_message::<CoatTurned>()
            .add_systems(OnEnter(RunPhase::Battle), forget_kills)
            .add_systems(
                FixedUpdate,
                turn_the_fallen
                    .in_set(GameSet::Cleanup)
                    .after(credit_kills)
                    .before(conclude_battle)
                    .before(despawn_dead),
            );
    }
}

pub struct TurncoatsViewPlugin;

impl Plugin for TurncoatsViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (pin_badges, show_turned_coats));
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TurncoatBalance {
    pub kills_per_turn: u32,
    pub health_share: f32,
    pub slots: usize,
}

impl Default for TurncoatBalance {
    fn default() -> Self {
        Self {
            kills_per_turn: 10,
            health_share: 0.5,
            slots: 50,
        }
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Turncoat {
    pub lot: Lot,
}

#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct CoatTurned {
    pub position: Vec2,
}

#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct SquadKills {
    counts: BTreeMap<Lot, u32>,
}

impl SquadKills {
    fn add(&mut self, lot: Lot, kills: u32) -> (u32, u32) {
        let count = self.counts.entry(lot).or_default();
        let before = *count;
        *count += kills;
        (before, *count)
    }
}

pub fn kills_needed(decrees: &Decrees, balance: &TurncoatBalance) -> Option<u32> {
    let copies = decrees.count(Decree::Turncoat);
    (copies > 0).then(|| balance.kills_per_turn.div_ceil(copies).max(1))
}

pub fn crosses(before: u32, after: u32, needed: u32) -> bool {
    before / needed < after / needed
}

fn forget_kills(mut kills: ResMut<SquadKills>) {
    *kills = SquadKills::default();
}

fn turn_the_fallen(
    mut commands: Commands,
    balance: Res<Balance>,
    decrees: Res<Decrees>,
    board: Res<Board>,
    mut killed: MessageReader<EnemyKilled>,
    mut kills: ResMut<SquadKills>,
    fallen: Query<(&UnitKind, &Health, Option<&DamageScale>, Option<&WaveEnemy>)>,
    standing: Query<(), With<Turncoat>>,
    mut turned: MessageWriter<CoatTurned>,
) {
    let needed = kills_needed(&decrees, &balance.turncoats);
    if needed.is_none() && !board.has_legendary(Fusion::Renegades) {
        killed.clear();
        return;
    }
    let mut free = balance
        .turncoats
        .slots
        .saturating_sub(standing.iter().count());
    for kill in killed.read() {
        let KillCredit::Squad(lot) = kill.credit else {
            continue;
        };
        let (before, after) = kills.add(lot, kill.count);
        let struck_by_a_troop = kill
            .attacker
            .is_some_and(|attacker| !standing.contains(attacker));
        let renegade = struck_by_a_troop && board.legendary(lot) == Some(Fusion::Renegades);
        let marked = needed.is_some_and(|needed| crosses(before, after, needed));
        if free == 0 || !(renegade || marked) {
            continue;
        }
        let Ok((kind, health, scale, enemy)) = fallen.get(kill.enemy) else {
            continue;
        };
        if enemy.is_some_and(|enemy| enemy.spec.is_boss()) {
            continue;
        }
        free -= 1;
        let turncoat = spawn_player_unit(&mut commands, *kind, kill.position);
        commands.entity(turncoat).insert((
            Turncoat { lot },
            Health::full(health.max * balance.turncoats.health_share),
            DamageScale(damage_scale(scale)),
        ));
        turned.write(CoatTurned {
            position: kill.position,
        });
    }
}

const BADGE_HEIGHT: f32 = 108.0;
const BADGE_Z: f32 = 0.07;
const BADGE_SIZE: f32 = 17.0;
const BADGE_CORE: f32 = 10.0;
const BADGE_RIM: Color = Color::srgb(1.0, 0.95, 0.82);
const BADGE_INK: Color = Color::srgb(0.85, 0.16, 0.14);
const TURN_BURST: Burst = Burst {
    name: "CoatTurned",
    path: "tiny_swords/Units/Blue Units/Monk/Heal_Effect.png",
    frame: 192,
    frames: 11,
    fps: 16.0,
    scale: 1.0,
    tint: Color::srgb(1.0, 0.6, 0.55),
    lift: 8.0,
};

#[derive(Component)]
struct Badged;

fn pin_badges(
    mut commands: Commands,
    unmarked: Query<Entity, (With<Turncoat>, With<Sprite>, Without<Badged>)>,
) {
    for unit in &unmarked {
        commands
            .spawn((
                Name::new("TurncoatBadge"),
                Sprite::from_color(BADGE_RIM, Vec2::splat(BADGE_SIZE)),
                Transform::from_xyz(0.0, BADGE_HEIGHT, BADGE_Z)
                    .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_4)),
                ChildOf(unit),
            ))
            .with_child((
                Sprite::from_color(BADGE_INK, Vec2::splat(BADGE_CORE)),
                Transform::from_xyz(0.0, 0.0, 0.01),
            ));
        commands.entity(unit).try_insert(Badged);
    }
}

fn show_turned_coats(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    mut turned: MessageReader<CoatTurned>,
) {
    for coat in turned.read() {
        spawn_burst(
            &mut commands,
            &asset_server,
            &mut layouts,
            TURN_BURST,
            coat.position,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::influence::UpgradeBoost;
    use crate::board::squads::SquadMember;
    use crate::core::sim::Sim;
    use crate::rounds::battle_report::BattleReport;
    use crate::rounds::bosses::Boss;
    use crate::rounds::reinforcements::Reinforcement;
    use crate::rounds::traits::{WaveTrait, WaveTraits};
    use crate::rounds::waves::EnemySpec;
    use crate::rounds::{BattleOutcome, StartBattle, battle_outcome};
    use crate::units::combat::LastAttacker;
    use crate::units::decree_effects::BloodPactTally;
    use crate::units::kills::KillClaim;
    use crate::units::role::Role;
    use crate::units::{Faction, Team, Unit};

    const LOT: Lot = Lot::new(1, 1);

    #[test]
    fn copies_split_the_kills_needed_rounding_up() {
        let balance = TurncoatBalance::default();
        let needed =
            |copies| kills_needed(&Decrees::with(&vec![Decree::Turncoat; copies]), &balance);
        assert_eq!(
            [needed(0), needed(1), needed(2), needed(3), needed(20)],
            [None, Some(10), Some(5), Some(4), Some(1)]
        );
    }

    #[test]
    fn a_doubled_kill_can_jump_over_the_mark() {
        assert!(!crosses(8, 9, 10));
        assert!(crosses(9, 10, 10));
        assert!(crosses(9, 11, 10));
        assert!(!crosses(10, 11, 10));
    }

    fn turning_sim(copies: usize) -> Sim {
        let mut sim = Sim::with_balance(|b| {
            b.detection_radius = 0.0;
        });
        sim.world_mut()
            .insert_resource(Decrees::with(&vec![Decree::Turncoat; copies]));
        sim
    }

    fn battling_sim(copies: usize) -> Sim {
        let mut sim = Sim::new_run();
        sim.step();
        sim.world_mut()
            .insert_resource(Decrees::with(&vec![Decree::Turncoat; copies]));
        sim.world_mut().write_message(StartBattle);
        sim.step();
        sim.step();
        sim
    }

    fn fell(sim: &mut Sim, enemy: Entity, credit: KillCredit) {
        sim.world_mut()
            .entity_mut(enemy)
            .insert(KillClaim::new(credit));
        sim.edit::<Health>(enemy, |health| health.current = 0.0);
        sim.step();
    }

    fn fell_many(sim: &mut Sim, count: usize, credit: KillCredit) {
        for _ in 0..count {
            let enemy = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(14, 8));
            fell(sim, enemy, credit);
        }
    }

    fn turncoats(sim: &mut Sim) -> Vec<Entity> {
        sim.world_mut()
            .query_filtered::<Entity, With<Turncoat>>()
            .iter(sim.world())
            .collect()
    }

    #[test]
    fn the_tenth_enemy_comes_back_as_an_ally_with_half_health_and_no_traits() {
        let mut sim = turning_sim(1);
        fell_many(&mut sim, 9, KillCredit::Squad(LOT));
        assert!(turncoats(&mut sim).is_empty());
        let tenth = sim.spawn_enemy(UnitKind::Lancer, IVec2::new(14, 8));
        let at = sim.pos(tenth);
        sim.world_mut().entity_mut(tenth).insert((
            DamageScale(3.0),
            Health::full(400.0),
            WaveTraits::one(WaveTrait::Armored),
            Role::Runner,
            Reinforcement,
        ));
        fell(&mut sim, tenth, KillCredit::Squad(LOT));
        let turned = turncoats(&mut sim);
        assert_eq!(turned.len(), 1);
        let ally = turned[0];
        assert_eq!(sim.get::<Turncoat>(ally).lot, LOT);
        assert_eq!(sim.get::<Team>(ally), Team::Player);
        assert_eq!(sim.get::<Faction>(ally), Faction::Blue);
        assert_eq!(sim.get::<UnitKind>(ally), UnitKind::Lancer);
        assert_eq!(sim.get::<Health>(ally), Health::full(200.0));
        assert_eq!(sim.get::<DamageScale>(ally).0, 3.0);
        assert_eq!(sim.pos(ally), at);
        assert!(!sim.has::<WaveTraits>(ally));
        assert!(!sim.has::<Role>(ally));
        assert!(!sim.has::<UpgradeBoost>(ally));
        assert!(!sim.has::<SquadMember>(ally));
    }

    #[test]
    fn only_the_kills_of_the_same_squad_count() {
        let mut sim = turning_sim(1);
        fell_many(&mut sim, 5, KillCredit::Squad(LOT));
        fell_many(&mut sim, 5, KillCredit::Squad(Lot::new(0, 0)));
        fell_many(&mut sim, 12, KillCredit::Tower(LOT));
        fell_many(&mut sim, 12, KillCredit::Castle);
        fell_many(&mut sim, 12, KillCredit::Nobody);
        assert!(turncoats(&mut sim).is_empty());
    }

    #[test]
    fn a_boss_never_turns_and_its_turn_is_lost() {
        let mut sim = turning_sim(1);
        fell_many(&mut sim, 9, KillCredit::Squad(LOT));
        let boss = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(14, 8));
        sim.world_mut().entity_mut(boss).insert(WaveEnemy {
            spec: EnemySpec::boss(Boss::Conqueror),
            position: 15,
        });
        fell(&mut sim, boss, KillCredit::Squad(LOT));
        fell_many(&mut sim, 9, KillCredit::Squad(LOT));
        assert!(turncoats(&mut sim).is_empty());
        fell_many(&mut sim, 1, KillCredit::Squad(LOT));
        assert_eq!(turncoats(&mut sim).len(), 1);
    }

    #[test]
    fn a_full_house_loses_the_turn_and_a_death_frees_the_slot() {
        let mut sim = turning_sim(10);
        sim.world_mut().resource_mut::<Balance>().turncoats.slots = 3;
        fell_many(&mut sim, 5, KillCredit::Squad(LOT));
        let turned = turncoats(&mut sim);
        assert_eq!(turned.len(), 3);
        sim.edit::<Health>(turned[0], |health| health.current = 0.0);
        sim.step();
        fell_many(&mut sim, 1, KillCredit::Squad(LOT));
        assert_eq!(turncoats(&mut sim).len(), 3);
    }

    #[test]
    fn what_a_turncoat_kills_belongs_to_the_lot_and_feeds_the_next_turn() {
        let mut sim = battling_sim(5);
        fell_many(&mut sim, 2, KillCredit::Squad(LOT));
        let ally = turncoats(&mut sim)[0];
        sim.step();
        let before = sim.resource::<BattleReport>().tally(LOT);
        for _ in 0..2 {
            let enemy = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(14, 8));
            sim.world_mut().entity_mut(enemy).insert(LastAttacker(ally));
            sim.edit::<Health>(enemy, |health| health.current = 0.0);
            sim.step();
        }
        assert_eq!(turncoats(&mut sim).len(), 2);
        let after = sim.resource::<BattleReport>().tally(LOT);
        assert_eq!(after.kills, before.kills + 2);
    }

    #[test]
    fn the_death_of_a_turncoat_feeds_the_blood_pact() {
        let mut sim = turning_sim(10);
        fell_many(&mut sim, 1, KillCredit::Squad(LOT));
        let ally = turncoats(&mut sim)[0];
        let before = sim.resource::<BloodPactTally>().allied_deaths;
        sim.edit::<Health>(ally, |health| health.current = 0.0);
        sim.step();
        sim.step();
        assert!(!sim.is_alive(ally));
        assert_eq!(sim.resource::<BloodPactTally>().allied_deaths, before + 1);
    }

    #[test]
    fn a_turncoat_born_with_the_last_troop_falling_keeps_the_battle_going() {
        assert_eq!(
            battle_outcome(0, 1, 0, false),
            Some(BattleOutcome::TroopsDefeated)
        );
        let mut sim = battling_sim(10);
        let units: Vec<(Entity, Team)> = sim
            .world_mut()
            .query_filtered::<(Entity, &Team), With<Unit>>()
            .iter(sim.world())
            .map(|(entity, team)| (entity, *team))
            .collect();
        let enemies = units.iter().filter(|(_, team)| *team == Team::Enemy);
        let doomed = enemies.map(|(entity, _)| *entity).next().expect("inimigo");
        for (entity, team) in &units {
            if *team == Team::Player {
                sim.edit::<Health>(*entity, |health| health.current = 0.0);
            }
        }
        fell(&mut sim, doomed, KillCredit::Squad(LOT));
        let phase = |sim: &Sim| *sim.world().resource::<State<RunPhase>>().get();
        sim.step();
        assert_eq!(phase(&sim), RunPhase::Battle);
        let ally = turncoats(&mut sim)[0];
        sim.edit::<Health>(ally, |health| health.current = 0.0);
        assert!(sim.run_until(2.0, |sim| phase(sim) != RunPhase::Battle));
        assert_eq!(sim.count::<Turncoat>(), 0);
    }
}
