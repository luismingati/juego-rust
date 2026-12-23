use std::collections::BTreeMap;

use bevy::prelude::*;

use crate::board::archery_doctrines::PrizeHunter;
use crate::board::influence::{kill_count, upgrade_boost};
use crate::board::squads::SquadMember;
use crate::board::{Board, BoardBuilding, Lot};
use crate::cards::decrees::{Decree, Decrees};
use crate::core::balance::Balance;
use crate::game::GameSet;
use crate::rounds::RunPhase;
use crate::rounds::battle_report::{BattleReport, ReportSource};
use crate::rounds::reinforcements::Reinforcement;
use crate::units::chains::{ChainId, KillChains};
use crate::units::combat::{
    AttackCooldown, CombatStep, Health, LastAttacker, despawn_dead, resolve_attacks,
};
use crate::units::damage_guard::{Attackers, DamageSource};
use crate::units::decree_effects::{DeathTrigger, DeathTriggerQueue};
use crate::units::{Team, Unit};
use crate::world::map::TILE;

pub struct KillsPlugin;

impl Plugin for KillsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Bloodthirst>()
            .add_message::<EnemyKilled>()
            .add_systems(OnEnter(RunPhase::Battle), calm_bloodthirst)
            .add_systems(OnExit(RunPhase::Battle), calm_bloodthirst)
            .add_systems(
                FixedUpdate,
                hasten_the_bloodthirsty
                    .in_set(CombatStep::Resolve)
                    .after(resolve_attacks),
            )
            .add_systems(
                FixedUpdate,
                (credit_kills, (feed_bloodthirst, queue_mercy_blows))
                    .chain()
                    .in_set(GameSet::Cleanup)
                    .before(despawn_dead),
            );
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KillBalance {
    pub bloodthirst_cadence_per_kill: f32,
    pub bloodthirst_max_cadence: f32,
    pub mercy_blow_share: f32,
    pub mercy_blow_reach: f32,
}

impl Default for KillBalance {
    fn default() -> Self {
        Self {
            bloodthirst_cadence_per_kill: 0.04,
            bloodthirst_max_cadence: 0.6,
            mercy_blow_share: 1.0,
            mercy_blow_reach: 3.0 * TILE,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum KillCredit {
    Squad(Lot),
    Tower(Lot),
    Castle,
    Nobody,
}

impl KillCredit {
    pub fn lot(self) -> Option<Lot> {
        match self {
            Self::Squad(lot) | Self::Tower(lot) => Some(lot),
            Self::Castle | Self::Nobody => None,
        }
    }

    pub fn source(self) -> Option<ReportSource> {
        match self {
            Self::Castle => Some(ReportSource::Castle),
            _ => self.lot().map(ReportSource::Lot),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blow {
    Troop(Option<Lot>),
    Tower(Lot),
    Castle,
    Power,
    Explosion(Option<Lot>),
}

pub fn kill_credit(blow: Blow) -> KillCredit {
    match blow {
        Blow::Troop(Some(lot)) | Blow::Explosion(Some(lot)) => KillCredit::Squad(lot),
        Blow::Tower(lot) => KillCredit::Tower(lot),
        Blow::Castle => KillCredit::Castle,
        Blow::Troop(None) | Blow::Explosion(None) | Blow::Power => KillCredit::Nobody,
    }
}

pub fn resolved_credit(claim: Option<KillCredit>, striker: Option<Blow>) -> KillCredit {
    claim
        .or(striker.map(kill_credit))
        .unwrap_or(KillCredit::Nobody)
}

pub fn striking_blow(
    tower: Option<Lot>,
    squad: Option<Lot>,
    reported: Option<ReportSource>,
) -> Blow {
    match (tower, squad, reported) {
        (Some(lot), ..) => Blow::Tower(lot),
        (None, Some(lot), _) | (None, None, Some(ReportSource::Lot(lot))) => Blow::Troop(Some(lot)),
        (None, None, Some(ReportSource::Castle)) => Blow::Castle,
        (None, None, None) => Blow::Troop(None),
    }
}

pub fn kill_source(claimed: Option<DamageSource>, striker: Option<DamageSource>) -> DamageSource {
    claimed.or(striker).unwrap_or(DamageSource::Unknown)
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct KillClaim {
    pub credit: KillCredit,
    pub source: DamageSource,
    pub chain: Option<ChainId>,
}

impl KillClaim {
    pub fn new(credit: KillCredit) -> Self {
        Self::carrying(credit, DamageSource::Unknown)
    }

    pub fn carrying(credit: KillCredit, source: DamageSource) -> Self {
        Self {
            credit,
            source,
            chain: None,
        }
    }

    pub fn linked(self, chain: Option<ChainId>) -> Self {
        Self { chain, ..self }
    }
}

#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct EnemyKilled {
    pub enemy: Entity,
    pub position: Vec2,
    pub credit: KillCredit,
    pub attacker: Option<Entity>,
    pub count: u32,
    pub prize: u32,
    pub excess: f32,
    pub source: DamageSource,
    pub chain: ChainId,
}

pub fn slain(before: Health, after: Health) -> bool {
    !before.is_dead() && after.is_dead()
}

pub fn bloodthirst_cadence(kills: u32, decrees: &Decrees, balance: &KillBalance) -> f32 {
    let stacks = decrees.count(Decree::Bloodthirst) as f32;
    let earned = kills as f32 * balance.bloodthirst_cadence_per_kill;
    stacks * earned.min(balance.bloodthirst_max_cadence)
}

#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct Bloodthirst {
    kills: BTreeMap<Lot, u32>,
}

impl Bloodthirst {
    pub fn kills(&self, lot: Lot) -> u32 {
        self.kills.get(&lot).copied().unwrap_or(0)
    }

    pub fn feed(&mut self, lot: Lot, kills: u32) {
        *self.kills.entry(lot).or_default() += kills;
    }

    pub fn is_calm(&self) -> bool {
        self.kills.is_empty()
    }
}

pub fn hastened(cooldown: f32, cadence: f32, dt: f32) -> f32 {
    (cooldown - cadence * dt).max(0.0)
}

pub fn excess_damage(health: Health) -> f32 {
    (-health.current).max(0.0)
}

pub fn mercy_damage(excess: f32, decrees: &Decrees, balance: &KillBalance) -> f32 {
    excess * balance.mercy_blow_share * decrees.count(Decree::MercyBlow) as f32
}

pub fn credit_kills(
    board: Res<Board>,
    balance: Res<Balance>,
    report: Res<BattleReport>,
    fallen: Query<
        (
            Entity,
            &Team,
            &Health,
            &Transform,
            Option<&LastAttacker>,
            Option<&KillClaim>,
            Has<Reinforcement>,
        ),
        With<Unit>,
    >,
    mut prize_hunters: Query<&mut PrizeHunter>,
    members: Query<&SquadMember>,
    buildings: Query<&BoardBuilding>,
    attackers: Attackers,
    mut chains: ResMut<KillChains>,
    mut killed: MessageWriter<EnemyKilled>,
) {
    for (enemy, team, health, transform, attacker, claim, reinforcement) in &fallen {
        if *team != Team::Enemy || !health.is_dead() {
            continue;
        }
        let attacker = attacker.map(|attacker| attacker.0);
        let striker = attacker.map(|attacker| {
            striking_blow(
                buildings.get(attacker).ok().map(|building| building.lot),
                members.get(attacker).ok().map(|member| member.lot),
                report.source(attacker),
            )
        });
        let credit = resolved_credit(claim.map(|claim| claim.credit), striker);
        let source = kill_source(
            claim.map(|claim| claim.source),
            attacker.map(|attacker| attackers.source(attacker)),
        );
        let trophies = credit
            .lot()
            .map_or(0, |lot| upgrade_boost(&board, lot, &balance.board).trophies);
        let slayer = attacker.filter(|_| claim.is_none());
        let prize = slayer
            .filter(|_| !reinforcement)
            .and_then(|slayer| prize_hunters.get_mut(slayer).ok())
            .map_or(1, |mut hunter| hunter.claim());
        killed.write(EnemyKilled {
            enemy,
            position: transform.translation.truncate(),
            credit,
            attacker: slayer,
            count: kill_count(trophies, &balance.board.upgrades),
            prize,
            excess: excess_damage(*health),
            source,
            chain: chains.follow(claim.and_then(|claim| claim.chain)),
        });
    }
}

fn feed_bloodthirst(mut kills: MessageReader<EnemyKilled>, mut thirst: ResMut<Bloodthirst>) {
    for kill in kills.read() {
        if let Some(lot) = kill.credit.lot() {
            thirst.feed(lot, kill.count);
        }
    }
}

fn queue_mercy_blows(
    balance: Res<Balance>,
    decrees: Res<Decrees>,
    mut kills: MessageReader<EnemyKilled>,
    mut queue: ResMut<DeathTriggerQueue>,
) {
    for kill in kills.read() {
        let damage = mercy_damage(kill.excess, &decrees, &balance.kills);
        if damage > 0.0 {
            let blow = DeathTrigger::MercyBlow {
                at: kill.position,
                damage,
                reach: balance.kills.mercy_blow_reach,
                credit: kill.credit,
                source: kill.source,
            };
            queue.push_linked(blow, Some(kill.chain), &balance.limits);
        }
    }
}

fn calm_bloodthirst(mut thirst: ResMut<Bloodthirst>) {
    *thirst = Bloodthirst::default();
}

fn hasten_the_bloodthirsty(
    time: Res<Time>,
    balance: Res<Balance>,
    decrees: Res<Decrees>,
    thirst: Res<Bloodthirst>,
    mut troops: Query<(&SquadMember, &mut AttackCooldown)>,
    mut towers: Query<(&BoardBuilding, &mut AttackCooldown), Without<SquadMember>>,
) {
    if thirst.is_calm() || !decrees.has(Decree::Bloodthirst) {
        return;
    }
    let dt = time.delta_secs();
    let cadence = |lot| bloodthirst_cadence(thirst.kills(lot), &decrees, &balance.kills);
    let cooldowns = troops
        .iter_mut()
        .map(|(member, cooldown)| (member.lot, cooldown))
        .chain(
            towers
                .iter_mut()
                .map(|(building, cooldown)| (building.lot, cooldown)),
        );
    for (lot, mut cooldown) in cooldowns {
        if cooldown.0 > 0.0 {
            cooldown.0 = hastened(cooldown.0, cadence(lot), dt);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_kill_belongs_to_the_squad_or_tower_that_struck_and_to_nobody_from_a_power() {
        let lot = Lot::new(1, 2);
        assert_eq!(kill_credit(Blow::Troop(Some(lot))), KillCredit::Squad(lot));
        assert_eq!(kill_credit(Blow::Troop(None)), KillCredit::Nobody);
        assert_eq!(kill_credit(Blow::Tower(lot)), KillCredit::Tower(lot));
        assert_eq!(kill_credit(Blow::Power), KillCredit::Nobody);
        assert_eq!(
            kill_credit(Blow::Explosion(Some(lot))),
            KillCredit::Squad(lot)
        );
        assert_eq!(kill_credit(Blow::Explosion(None)), KillCredit::Nobody);
        assert_eq!(KillCredit::Tower(lot).lot(), Some(lot));
        assert_eq!(KillCredit::Nobody.lot(), None);
    }

    #[test]
    fn a_claimed_kill_overrides_the_last_attacker() {
        let squad = KillCredit::Squad(Lot::new(0, 0));
        let striker = Blow::Tower(Lot::new(2, 2));
        assert_eq!(resolved_credit(Some(squad), Some(striker)), squad);
        assert_eq!(
            resolved_credit(Some(KillCredit::Nobody), Some(striker)),
            KillCredit::Nobody
        );
        assert_eq!(
            resolved_credit(None, Some(striker)),
            KillCredit::Tower(Lot::new(2, 2))
        );
        assert_eq!(resolved_credit(None, None), KillCredit::Nobody);
    }

    #[test]
    fn the_blow_is_of_the_tower_or_else_of_the_squad_or_the_reported_lot_of_the_troop() {
        let (tower, squad, reported) = (Lot::new(0, 0), Lot::new(1, 1), Lot::new(2, 2));
        assert_eq!(
            striking_blow(Some(tower), Some(squad), Some(reported.into())),
            Blow::Tower(tower)
        );
        assert_eq!(
            striking_blow(None, Some(squad), Some(reported.into())),
            Blow::Troop(Some(squad))
        );
        assert_eq!(
            striking_blow(None, None, Some(reported.into())),
            Blow::Troop(Some(reported))
        );
        assert_eq!(striking_blow(None, None, None), Blow::Troop(None));
        let castle = striking_blow(None, None, Some(ReportSource::Castle));
        assert_eq!(kill_credit(castle), KillCredit::Castle);
        assert_eq!(KillCredit::Castle.source(), Some(ReportSource::Castle));
        assert_eq!(KillCredit::Castle.lot(), None);
    }

    #[test]
    fn a_claimed_kill_keeps_the_source_it_carries_over_the_last_attacker() {
        let arrow = DamageSource::Tower;
        let sword = DamageSource::Unit(crate::units::UnitKind::Warrior);
        assert_eq!(kill_source(Some(arrow), Some(sword)), arrow);
        assert_eq!(kill_source(None, Some(sword)), sword);
        assert_eq!(kill_source(None, None), DamageSource::Unknown);
    }

    #[test]
    fn only_the_blow_that_takes_the_last_health_slays() {
        let alive = Health {
            current: 5.0,
            max: 10.0,
        };
        let dead = Health {
            current: -3.0,
            max: 10.0,
        };
        assert!(slain(alive, dead));
        assert!(!slain(alive, alive));
        assert!(!slain(dead, dead));
    }

    #[test]
    fn bloodthirst_adds_cadence_per_kill_up_to_the_cap_per_stack() {
        let b = KillBalance {
            bloodthirst_cadence_per_kill: 0.04,
            bloodthirst_max_cadence: 0.6,
            ..Default::default()
        };
        let none = Decrees::default();
        let one = Decrees::with(&[Decree::Bloodthirst]);
        let two = Decrees::with(&[Decree::Bloodthirst, Decree::Bloodthirst]);
        assert_eq!(bloodthirst_cadence(5, &none, &b), 0.0);
        assert!((bloodthirst_cadence(5, &one, &b) - 0.2).abs() < 1e-6);
        assert!((bloodthirst_cadence(100, &one, &b) - 0.6).abs() < 1e-6);
        assert!((bloodthirst_cadence(5, &two, &b) - 0.4).abs() < 1e-6);
        assert!((bloodthirst_cadence(100, &two, &b) - 1.2).abs() < 1e-6);
    }

    #[test]
    fn a_hastened_cooldown_runs_down_faster_and_stops_at_zero() {
        assert!((hastened(1.0, 0.5, 0.1) - 0.95).abs() < 1e-6);
        assert_eq!(hastened(1.0, 0.0, 0.1), 1.0);
        assert_eq!(hastened(0.02, 1.0, 0.1), 0.0);
    }

    #[test]
    fn the_mercy_blow_carries_only_the_damage_past_the_kill() {
        let b = KillBalance::default();
        let none = Decrees::default();
        let one = Decrees::with(&[Decree::MercyBlow]);
        let two = Decrees::with(&[Decree::MercyBlow, Decree::MercyBlow]);
        let overkilled = Health {
            current: -7.0,
            max: 20.0,
        };
        let exact = Health {
            current: 0.0,
            max: 20.0,
        };
        let alive = Health {
            current: 3.0,
            max: 20.0,
        };
        assert_eq!(excess_damage(overkilled), 7.0);
        assert_eq!(excess_damage(exact), 0.0);
        assert_eq!(excess_damage(alive), 0.0);
        assert_eq!(mercy_damage(7.0, &none, &b), 0.0);
        assert_eq!(mercy_damage(7.0, &one, &b), 7.0);
        assert_eq!(mercy_damage(7.0, &two, &b), 14.0);
    }

    mod sim {
        use super::*;
        use crate::board::squads::SquadMember;
        use crate::board::{Construction, ConstructionKind};
        use crate::buildings::tower::TowerGun;
        use crate::cards::CardId;
        use crate::cards::card_def;
        use crate::cards::effects::PlayerCards;
        use crate::cards::powers::UsePower;
        use crate::core::balance::Balance;
        use crate::core::grid::{tile_center, world_to_tile};
        use crate::core::sim::Sim;
        use crate::units::UnitKind;
        use crate::units::combat::{DamageScale, LastAttacker, Target};
        use crate::units::damage_guard::ArrowGuard;
        use crate::units::decree_effects::DeathTriggerStats;
        use bevy::ecs::message::Messages;

        const LOT: Lot = Lot::new(1, 1);
        const OTHER: Lot = Lot::new(2, 2);

        fn squad_troop(sim: &mut Sim, lot: Lot, tile: IVec2) -> Entity {
            let troop = sim.spawn_player(UnitKind::Warrior, tile);
            sim.world_mut()
                .entity_mut(troop)
                .insert(SquadMember { lot });
            troop
        }

        fn idle_troop(sim: &mut Sim, lot: Lot, tile: IVec2) -> Entity {
            let troop = squad_troop(sim, lot, tile);
            sim.world_mut().entity_mut(troop).insert(DamageScale(0.0));
            troop
        }

        fn weak_enemy(sim: &mut Sim, tile: IVec2, health: f32) -> Entity {
            let enemy = sim.spawn_enemy(UnitKind::Warrior, tile);
            sim.world_mut().entity_mut(enemy).insert(DamageScale(0.0));
            sim.edit::<Health>(enemy, |h| h.current = health);
            enemy
        }

        fn board_tower(sim: &mut Sim, lot: Lot) -> IVec2 {
            sim.world_mut()
                .resource_mut::<Board>()
                .place(lot, Construction::new(ConstructionKind::Tower));
            sim.step();
            sim.step();
            let center = sim
                .world_mut()
                .query::<&TowerGun>()
                .single(sim.world())
                .expect("one tower")
                .center;
            world_to_tile(center)
        }

        fn kills_within(sim: &mut Sim, secs: f32) -> Vec<EnemyKilled> {
            let mut cursor = sim.world().resource::<Messages<EnemyKilled>>().get_cursor();
            let mut kills = Vec::new();
            sim.run_until(secs, |sim| {
                let messages = sim.world().resource::<Messages<EnemyKilled>>();
                kills.extend(cursor.read(messages).copied());
                false
            });
            kills
        }

        fn credits_within(sim: &mut Sim, secs: f32) -> Vec<KillCredit> {
            kills_within(sim, secs)
                .into_iter()
                .map(|kill| kill.credit)
                .collect()
        }

        #[test]
        fn a_kill_goes_to_the_squad_of_the_troop_that_struck() {
            let mut sim = Sim::new();
            let troop = squad_troop(&mut sim, LOT, IVec2::new(4, 4));
            let enemy = weak_enemy(&mut sim, IVec2::new(5, 4), 1.0);
            sim.world_mut().entity_mut(troop).insert(Target(enemy));
            assert_eq!(credits_within(&mut sim, 3.0), vec![KillCredit::Squad(LOT)]);
            assert!(!sim.is_alive(enemy));
        }

        #[test]
        fn a_kill_goes_to_the_tower_that_shot() {
            let mut sim = Sim::new();
            let tile = board_tower(&mut sim, LOT);
            weak_enemy(&mut sim, tile + IVec2::new(3, 0), 1.0);
            assert_eq!(credits_within(&mut sim, 3.0), vec![KillCredit::Tower(LOT)]);
        }

        #[test]
        fn a_kill_by_a_power_belongs_to_nobody_even_after_a_troop_struck() {
            let mut sim = Sim::new();
            let slots = sim.resource::<Balance>().cards.max_power_slots;
            sim.world_mut()
                .resource_mut::<PlayerCards>()
                .collection
                .take_power(CardId::Explosion, slots);
            let troop = idle_troop(&mut sim, LOT, IVec2::new(4, 4));
            let enemy = weak_enemy(&mut sim, IVec2::new(12, 8), 10.0);
            sim.world_mut()
                .entity_mut(enemy)
                .insert(LastAttacker(troop));
            sim.step();
            assert!(card_def(CardId::Explosion).values.amount > 10.0);
            sim.world_mut().write_message(UsePower {
                slot: 0,
                target: Some(tile_center(IVec2::new(12, 8))),
            });
            assert_eq!(credits_within(&mut sim, 0.5), vec![KillCredit::Nobody]);
        }

        #[test]
        fn the_explosive_death_gives_the_kill_to_the_squad_of_the_troop_that_exploded() {
            let mut sim = Sim::new();
            sim.world_mut()
                .insert_resource(Decrees::with(&[Decree::ExplosiveDeath]));
            let martyr = idle_troop(&mut sim, LOT, IVec2::new(10, 10));
            let striker = idle_troop(&mut sim, OTHER, IVec2::new(3, 3));
            let enemy = weak_enemy(&mut sim, IVec2::new(11, 10), 10.0);
            sim.world_mut()
                .entity_mut(enemy)
                .insert(LastAttacker(striker));
            sim.edit::<Health>(martyr, |h| h.current = 0.0);
            assert_eq!(credits_within(&mut sim, 0.5), vec![KillCredit::Squad(LOT)]);
            assert!(!sim.is_alive(enemy));
        }

        fn thirsty_sim(decrees: &[Decree]) -> Sim {
            let mut sim = Sim::with_balance(|b| {
                b.kills.bloodthirst_cadence_per_kill = 1.0;
                b.kills.bloodthirst_max_cadence = 1.0;
                b.detection_radius = 0.0;
            });
            sim.world_mut().insert_resource(Decrees::with(decrees));
            sim
        }

        fn feed_kill(sim: &mut Sim, killer: Entity) {
            let prey = weak_enemy(sim, IVec2::new(20, 16), 1.0);
            sim.world_mut()
                .entity_mut(prey)
                .insert(LastAttacker(killer));
            sim.edit::<Health>(prey, |h| h.current = 0.0);
            sim.step();
        }

        fn missing(sim: &Sim, unit: Entity) -> f32 {
            let health = sim.get::<Health>(unit);
            health.max - health.current
        }

        fn tough_enemy(sim: &mut Sim, tile: IVec2) -> Entity {
            let enemy = weak_enemy(sim, tile, 1.0);
            sim.edit::<Health>(enemy, |h| *h = Health::full(100_000.0));
            enemy
        }

        fn troop_damage_in_ten_secs(decrees: &[Decree], kills: u32) -> f32 {
            let mut sim = thirsty_sim(decrees);
            let troop = squad_troop(&mut sim, LOT, IVec2::new(4, 4));
            for _ in 0..kills {
                feed_kill(&mut sim, troop);
            }
            let dummy = tough_enemy(&mut sim, IVec2::new(5, 4));
            sim.world_mut().entity_mut(troop).insert(Target(dummy));
            sim.run_secs(10.0);
            missing(&sim, dummy)
        }

        #[test]
        fn with_bloodthirst_a_squad_attacks_faster_after_a_kill() {
            let calm = troop_damage_in_ten_secs(&[Decree::Bloodthirst], 0);
            let thirsty = troop_damage_in_ten_secs(&[Decree::Bloodthirst], 1);
            let undecreed = troop_damage_in_ten_secs(&[], 1);
            assert!(calm > 0.0);
            assert_eq!(undecreed, calm);
            assert!(thirsty >= calm * 1.8, "{thirsty} vs {calm}");
            assert!(thirsty <= calm * 2.2, "{thirsty} vs {calm}");
        }

        #[test]
        fn the_bloodthirst_of_a_squad_does_not_hasten_another() {
            let mut sim = thirsty_sim(&[Decree::Bloodthirst]);
            let killer = idle_troop(&mut sim, OTHER, IVec2::new(3, 12));
            feed_kill(&mut sim, killer);
            let troop = squad_troop(&mut sim, LOT, IVec2::new(4, 4));
            let dummy = tough_enemy(&mut sim, IVec2::new(5, 4));
            sim.world_mut().entity_mut(troop).insert(Target(dummy));
            sim.run_secs(10.0);
            let calm = troop_damage_in_ten_secs(&[Decree::Bloodthirst], 0);
            assert_eq!(missing(&sim, dummy), calm);
        }

        fn tower_damage_in_ten_secs(kills: u32) -> f32 {
            let mut sim = thirsty_sim(&[Decree::Bloodthirst]);
            let tile = board_tower(&mut sim, LOT);
            let tower = sim
                .world_mut()
                .query_filtered::<Entity, With<TowerGun>>()
                .single(sim.world())
                .expect("one tower");
            for _ in 0..kills {
                feed_kill(&mut sim, tower);
            }
            let dummy = tough_enemy(&mut sim, tile + IVec2::new(3, 0));
            sim.run_secs(10.0);
            missing(&sim, dummy)
        }

        #[test]
        fn bloodthirst_also_hastens_the_tower_that_killed() {
            let calm = tower_damage_in_ten_secs(0);
            let thirsty = tower_damage_in_ten_secs(1);
            assert!(calm > 0.0);
            assert!(thirsty >= calm * 1.7, "{thirsty} vs {calm}");
        }

        fn struck_down(sim: &mut Sim, decrees: &[Decree], bystanders: &[(IVec2, f32)]) -> Vec<f32> {
            sim.world_mut().insert_resource(Decrees::with(decrees));
            let troop = squad_troop(sim, LOT, IVec2::new(4, 4));
            sim.world_mut().entity_mut(troop).insert(DamageScale(10.0));
            let victim = weak_enemy(sim, IVec2::new(5, 4), 10.0);
            let others: Vec<Entity> = bystanders
                .iter()
                .map(|(tile, health)| weak_enemy(sim, *tile, *health))
                .collect();
            sim.world_mut().entity_mut(troop).insert(Target(victim));
            assert!(sim.run_until(3.0, |sim| !sim.is_alive(victim)));
            sim.run_secs(0.2);
            others
                .into_iter()
                .map(|enemy| match sim.is_alive(enemy) {
                    true => sim.get::<Health>(enemy).current,
                    false => 0.0,
                })
                .collect()
        }

        fn calm_sim() -> Sim {
            Sim::with_balance(|b| b.detection_radius = 0.0)
        }

        #[test]
        fn with_the_mercy_blow_a_big_hit_kills_two_weak_enemies_and_chains_on() {
            let line = [
                (IVec2::new(6, 4), 50.0),
                (IVec2::new(7, 4), 50.0),
                (IVec2::new(8, 4), 100.0),
            ];
            let mut sim = calm_sim();
            let hit = sim.resource::<Balance>().warrior_combat.damage * 10.0;
            assert_eq!(hit, 120.0);
            assert_eq!(
                struck_down(&mut sim, &[Decree::MercyBlow], &line),
                vec![0.0, 0.0, 90.0]
            );
            let mut plain = calm_sim();
            assert_eq!(struck_down(&mut plain, &[], &line), vec![50.0, 50.0, 100.0]);
        }

        #[test]
        fn the_kills_of_a_mercy_blow_go_to_whoever_made_the_first_kill() {
            let mut sim = calm_sim();
            struck_down(&mut sim, &[Decree::MercyBlow], &[(IVec2::new(6, 4), 50.0)]);
            assert_eq!(sim.resource::<Bloodthirst>().kills(LOT), 2);
        }

        #[test]
        fn the_mercy_blow_does_not_reach_a_distant_enemy() {
            let mut sim = calm_sim();
            let reach = sim.resource::<Balance>().kills.mercy_blow_reach;
            let far = IVec2::new(5 + (reach / TILE).ceil() as i32 + 2, 4);
            assert_eq!(
                struck_down(&mut sim, &[Decree::MercyBlow], &[(far, 50.0)]),
                vec![50.0]
            );
        }

        fn mercy_damage_on_a_bystander(
            striker: UnitKind,
            guard: Option<ArrowGuard>,
            between: Option<f32>,
        ) -> f32 {
            let mut sim = calm_sim();
            sim.world_mut()
                .insert_resource(Decrees::with(&[Decree::MercyBlow]));
            let troop = sim.spawn_player(striker, IVec2::new(2, 4));
            sim.world_mut()
                .entity_mut(troop)
                .insert((SquadMember { lot: LOT }, DamageScale(10.0)));
            let victim = weak_enemy(&mut sim, IVec2::new(3, 4), 10.0);
            if let Some(health) = between {
                weak_enemy(&mut sim, IVec2::new(4, 4), health);
            }
            let bystander = weak_enemy(&mut sim, IVec2::new(5, 4), 10.0);
            sim.edit::<Health>(bystander, |h| *h = Health::full(1000.0));
            if let Some(guard) = guard {
                sim.world_mut().entity_mut(bystander).insert(guard);
            }
            sim.world_mut().entity_mut(troop).insert(Target(victim));
            assert!(sim.run_until(3.0, |sim| !sim.is_alive(victim)));
            sim.run_secs(0.2);
            missing(&sim, bystander)
        }

        #[test]
        fn the_mercy_blow_of_an_arrow_is_reduced_by_the_arrow_guard_of_who_takes_it() {
            let guard = Some(ArrowGuard(0.5));
            let plain = mercy_damage_on_a_bystander(UnitKind::Archer, None, None);
            let guarded = mercy_damage_on_a_bystander(UnitKind::Archer, guard, None);
            assert!(plain > 0.0);
            assert_eq!(guarded, plain * 0.5);
            let melee = mercy_damage_on_a_bystander(UnitKind::Warrior, None, None);
            assert!(melee > 0.0);
            assert_eq!(
                mercy_damage_on_a_bystander(UnitKind::Warrior, guard, None),
                melee
            );
        }

        #[test]
        fn a_chained_mercy_blow_keeps_the_source_of_the_first_hit() {
            let guard = Some(ArrowGuard(0.5));
            let plain = mercy_damage_on_a_bystander(UnitKind::Archer, None, Some(5.0));
            let guarded = mercy_damage_on_a_bystander(UnitKind::Archer, guard, Some(5.0));
            assert!(plain > 0.0);
            assert_eq!(guarded, plain * 0.5);
        }

        #[test]
        fn mercy_blows_chain_within_the_reactions_allowed_per_step() {
            let mut sim = Sim::with_balance(|b| {
                b.detection_radius = 0.0;
                b.limits.max_death_triggers_per_step = 2;
            });
            sim.world_mut()
                .insert_resource(Decrees::with(&[Decree::MercyBlow]));
            let doomed: Vec<Entity> = (0..8)
                .map(|n| weak_enemy(&mut sim, IVec2::new(4 + n, 6), 10.0))
                .collect();
            let crowd: Vec<Entity> = (0..8)
                .map(|n| weak_enemy(&mut sim, IVec2::new(4 + n, 7), 5.0))
                .collect();
            for enemy in doomed {
                sim.edit::<Health>(enemy, |h| h.current = -20.0);
            }
            sim.step();
            sim.step();
            let dead = crowd.iter().filter(|enemy| !sim.is_alive(**enemy)).count();
            assert_eq!(dead, 2);
            sim.run_secs(1.0);
            assert!(crowd.iter().all(|enemy| !sim.is_alive(*enemy)));
            assert_eq!(sim.resource::<DeathTriggerStats>().peak_per_step, 2);
        }

        mod run {
            use super::*;
            use crate::board::influence::UpgradeKind;
            use crate::rounds::{RunPhase, StartBattle, WaveEnemy};
            use crate::units::Team;

            fn battle_with(build: impl FnOnce(&mut Board)) -> Sim {
                let mut sim = Sim::new_run();
                sim.step();
                build(&mut sim.world_mut().resource_mut::<Board>());
                sim.step();
                sim.world_mut().write_message(StartBattle);
                sim.step();
                sim.step();
                assert_eq!(phase(&sim), RunPhase::Battle);
                sim
            }

            fn phase(sim: &Sim) -> RunPhase {
                *sim.world().resource::<State<RunPhase>>().get()
            }

            fn troop_of(sim: &mut Sim, lot: Lot) -> Entity {
                sim.world_mut()
                    .query::<(Entity, &Team, &SquadMember)>()
                    .iter(sim.world())
                    .find(|(_, team, member)| **team == Team::Player && member.lot == lot)
                    .map(|(entity, ..)| entity)
                    .expect("a troop of the lot")
            }

            fn wave(sim: &mut Sim) -> Vec<Entity> {
                sim.world_mut()
                    .query_filtered::<Entity, With<WaveEnemy>>()
                    .iter(sim.world())
                    .collect()
            }

            fn kill_by(sim: &mut Sim, enemy: Entity, killer: Entity) {
                sim.world_mut()
                    .entity_mut(enemy)
                    .insert(LastAttacker(killer));
                sim.edit::<Health>(enemy, |h| h.current = 0.0);
                sim.step();
            }

            #[test]
            fn the_bloodthirst_lasts_until_the_end_of_the_battle() {
                let mut sim = battle_with(|_| {});
                let troop = troop_of(&mut sim, LOT);
                let enemies = wave(&mut sim);
                kill_by(&mut sim, enemies[0], troop);
                assert_eq!(sim.resource::<Bloodthirst>().kills(LOT), 1);
                for enemy in enemies.into_iter().skip(1) {
                    kill_by(&mut sim, enemy, troop);
                }
                assert!(sim.run_until(10.0, |sim| phase(sim) != RunPhase::Battle));
                assert_eq!(sim.resource::<Bloodthirst>().kills(LOT), 0);
            }

            #[test]
            fn with_trophies_the_same_kill_feeds_the_bloodthirst_twice() {
                let mut sim = battle_with(|board| {
                    board.place_upgrade(Lot::new(0, 1), UpgradeKind::Trophies);
                });
                let troop = troop_of(&mut sim, LOT);
                let enemy = wave(&mut sim)[0];
                kill_by(&mut sim, enemy, troop);
                assert_eq!(sim.resource::<Bloodthirst>().kills(LOT), 2);
            }
        }
    }
}
