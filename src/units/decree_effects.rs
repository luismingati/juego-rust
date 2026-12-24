use std::collections::{HashMap, VecDeque};

use bevy::prelude::*;

use crate::board::Lot;
use crate::board::influence::{UpgradeBoost, fortify_new_troops};
use crate::board::specializations::{Pierced, equip_squad_members};
use crate::board::squads::{SquadMember, field_squads};
use crate::buildings::{Building, BuildingKind};
use crate::cards::decrees::{
    Decree, DecreeBalance, Decrees, blood_pact_factor, explosion_damage, fury_factor,
    living_wall_health, martyr_heal, vanguard_health,
};
use crate::cards::growth::{chronicle_factor, ruin_factor};
use crate::cards::powers::Wildfire;
use crate::core::balance::Balance;
use crate::economy::hoard::{Hoard, mercenary_factor};
use crate::game::GameSet;
use crate::meta::loadout::RunLoadout;
use crate::meta::omens::{Omen, OmenBalance};
use crate::meta::relics;
use crate::rounds::RunPhase;
use crate::units::burning::{Burning, kindle};
use crate::units::chains::{ChainId, KillChains};
use crate::units::combat::{CombatStep, EffectLifetime, Health, UnitDied, in_range};
use crate::units::damage::{DamageOrigin, Defenses, Hit, HitLedger};
use crate::units::damage_guard::DamageSource;
use crate::units::fx_budget::{ImpactFx, admit_impacts};
use crate::units::kills::{Blow, KillClaim, KillCredit, kill_credit};
use crate::units::shield::{Shield, sanctuary_factor};
use crate::units::spatial::SpatialGrid;
use crate::units::squad_blows::{blade_damage, blade_factor, strongest_blade};
use crate::units::troops::TroopHealing;
use crate::units::{Team, Unit, UnitKind};
use crate::world::sprites::{Sheet, y_sort_z};

pub struct DecreeEffectsPlugin;

impl Plugin for DecreeEffectsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<DeathTriggerQueue>()
            .init_resource::<BloodPactTally>()
            .init_resource::<DeathTriggerStats>()
            .add_message::<DeathTriggerFired>()
            .add_systems(
                OnEnter(RunPhase::Battle),
                (reset_battle_effects, crown_vanguards.after(field_squads)),
            )
            .add_systems(OnExit(RunPhase::Battle), reset_battle_effects)
            .add_systems(
                FixedUpdate,
                raise_living_walls
                    .after(equip_squad_members)
                    .after(fortify_new_troops)
                    .after(relics::fortify_new_troops)
                    .before(GameSet::Ai),
            )
            .add_systems(FixedUpdate, empower_troops.in_set(GameSet::Ai))
            .add_systems(
                FixedUpdate,
                (queue_death_triggers, fire_death_triggers)
                    .chain()
                    .in_set(GameSet::Combat)
                    .after(CombatStep::Apply),
            );
    }
}

pub struct DecreeEffectsViewPlugin;

impl Plugin for DecreeEffectsViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, show_death_triggers);
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BattleLimits {
    pub max_allied_troops: u32,
    pub max_death_triggers_per_step: usize,
    pub max_queued_death_triggers: usize,
}

impl Default for BattleLimits {
    fn default() -> Self {
        Self {
            max_allied_troops: 250,
            max_death_triggers_per_step: 6,
            max_queued_death_triggers: 256,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DeathTrigger {
    Explosion {
        at: Vec2,
        damage: f32,
        radius: f32,
        target: Team,
        origin: Option<Lot>,
    },
    MartyrHeal {
        at: Vec2,
        amount: f32,
        radius: f32,
    },
    MercyBlow {
        at: Vec2,
        damage: f32,
        reach: f32,
        credit: KillCredit,
        source: DamageSource,
    },
    Ember {
        at: Vec2,
        ember: Ember,
    },
    Ricochet {
        at: Vec2,
        arrow: RicochetArrow,
    },
    FireBlast {
        at: Vec2,
        blast: FireBlast,
    },
    PowerBlast {
        at: Vec2,
        blast: PowerBlast,
    },
    SpreadFire {
        at: Vec2,
        fire: Wildfire,
    },
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct PowerBlast {
    pub damage: f32,
    pub radius: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FireBlast {
    pub damage: f32,
    pub radius: f32,
    pub credit: KillCredit,
    pub source: DamageSource,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ember {
    pub damage: f32,
    pub reach: f32,
    pub targets: usize,
    pub credit: KillCredit,
    pub source: DamageSource,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RicochetArrow {
    pub shooter: Entity,
    pub last: Entity,
    pub damage: f32,
    pub reach: f32,
    pub bounces: u32,
    pub credit: KillCredit,
    pub source: DamageSource,
}

pub fn death_triggers(
    kind: UnitKind,
    at: Vec2,
    origin: Option<Lot>,
    decrees: &Decrees,
    balance: &DecreeBalance,
) -> Vec<DeathTrigger> {
    let mut triggers = Vec::new();
    let damage = explosion_damage(decrees, balance);
    if damage > 0.0 {
        triggers.push(DeathTrigger::Explosion {
            at,
            damage,
            radius: balance.explosion_radius,
            target: Team::Enemy,
            origin,
        });
    }
    let amount = martyr_heal(decrees, balance);
    if kind == UnitKind::Monk && amount > 0.0 {
        triggers.push(DeathTrigger::MartyrHeal {
            at,
            amount,
            radius: balance.martyr_radius,
        });
    }
    triggers
}

pub fn nearest_victims(
    from: Vec2,
    reach: f32,
    count: usize,
    enemies: impl IntoIterator<Item = (Entity, Vec2)>,
) -> Vec<(Entity, Vec2)> {
    let mut near: Vec<(Entity, Vec2)> = enemies
        .into_iter()
        .filter(|(_, pos)| in_range(from, *pos, reach))
        .collect();
    near.sort_by(|a, b| {
        a.1.distance_squared(from)
            .total_cmp(&b.1.distance_squared(from))
            .then(a.0.cmp(&b.0))
    });
    near.truncate(count);
    near
}

pub fn mercy_victim(
    from: Vec2,
    reach: f32,
    enemies: impl IntoIterator<Item = (Entity, Vec2)>,
) -> Option<(Entity, Vec2)> {
    nearest_victims(from, reach, 1, enemies).pop()
}

pub fn trigger_area(trigger: DeathTrigger) -> (Vec2, f32) {
    match trigger {
        DeathTrigger::Explosion { at, radius, .. }
        | DeathTrigger::MartyrHeal { at, radius, .. } => (at, radius),
        DeathTrigger::MercyBlow { at, reach, .. } => (at, reach),
        DeathTrigger::Ember { at, ember } => (at, ember.reach),
        DeathTrigger::Ricochet { at, arrow } => (at, arrow.reach),
        DeathTrigger::FireBlast { at, blast } => (at, blast.radius),
        DeathTrigger::PowerBlast { at, blast } => (at, blast.radius),
        DeathTrigger::SpreadFire { at, fire } => (at, fire.radius),
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LinkedTrigger {
    pub trigger: DeathTrigger,
    pub chain: Option<ChainId>,
}

#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct DeathTriggerQueue {
    pending: VecDeque<LinkedTrigger>,
    pub dropped: u32,
}

impl DeathTriggerQueue {
    pub fn push(&mut self, trigger: DeathTrigger, limits: &BattleLimits) {
        self.push_linked(trigger, None, limits);
    }

    pub fn push_linked(
        &mut self,
        trigger: DeathTrigger,
        chain: Option<ChainId>,
        limits: &BattleLimits,
    ) {
        if self.pending.len() >= limits.max_queued_death_triggers {
            self.dropped += 1;
            return;
        }
        self.pending.push_back(LinkedTrigger { trigger, chain });
    }

    pub fn take(&mut self, limits: &BattleLimits) -> Vec<LinkedTrigger> {
        let count = self.pending.len().min(limits.max_death_triggers_per_step);
        self.pending.drain(..count).collect()
    }

    pub fn len(&self) -> usize {
        self.pending.len()
    }

    pub fn is_empty(&self) -> bool {
        self.pending.is_empty()
    }
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BloodPactTally {
    pub allied_deaths: u32,
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DeathTriggerStats {
    pub fired: u32,
    pub peak_per_step: usize,
    pub peak_queued: usize,
}

#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct DeathTriggerFired(pub DeathTrigger);

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct DecreeDamage(pub f32);

pub fn decree_damage(bonus: Option<&DecreeDamage>) -> f32 {
    bonus.map_or(1.0, |bonus| bonus.0)
}

#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Vanguard;

pub fn squad_leaders(troops: impl IntoIterator<Item = (Entity, SquadMember, Vec2)>) -> Vec<Entity> {
    let mut leaders: HashMap<SquadMember, (Entity, Vec2)> = HashMap::new();
    for (entity, member, pos) in troops {
        let leader = leaders.entry(member).or_insert((entity, pos));
        if (pos.x, entity) > (leader.1.x, leader.0) {
            *leader = (entity, pos);
        }
    }
    let mut chosen: Vec<Entity> = leaders.into_values().map(|(entity, _)| entity).collect();
    chosen.sort();
    chosen
}

fn reset_battle_effects(
    mut queue: ResMut<DeathTriggerQueue>,
    mut tally: ResMut<BloodPactTally>,
    mut stats: ResMut<DeathTriggerStats>,
) {
    *queue = DeathTriggerQueue::default();
    *tally = BloodPactTally::default();
    *stats = DeathTriggerStats::default();
}

fn crown_vanguards(
    mut commands: Commands,
    balance: Res<Balance>,
    decrees: Res<Decrees>,
    mut troops: Query<(Entity, &SquadMember, &Transform, &mut Health)>,
) {
    if decrees.count(Decree::Vanguard) == 0 {
        return;
    }
    let leaders =
        squad_leaders(troops.iter().map(|(entity, member, transform, _)| {
            (entity, *member, transform.translation.truncate())
        }));
    for leader in leaders {
        let Ok((_, _, _, mut health)) = troops.get_mut(leader) else {
            continue;
        };
        *health = Health::full(vanguard_health(health.max, &decrees, &balance.decrees));
        commands.entity(leader).insert(Vanguard);
    }
}

pub fn omen_troop_damage(loadout: &RunLoadout, balance: &OmenBalance) -> f32 {
    match loadout.has_omen(Omen::Storm) {
        true => 1.0 + balance.storm_troop_damage,
        false => 1.0,
    }
}

pub fn raise_living_walls(
    balance: Res<Balance>,
    decrees: Res<Decrees>,
    castles: Query<(&Building, &Health), Without<SquadMember>>,
    mut troops: Query<(&UnitKind, &mut Health), Added<SquadMember>>,
) {
    let castle = castles
        .iter()
        .find(|(building, _)| building.kind == BuildingKind::Castle)
        .map_or(0.0, |(_, health)| health.max);
    let extra = living_wall_health(castle, &decrees, &balance.decrees);
    if extra <= 0.0 {
        return;
    }
    for (kind, mut health) in &mut troops {
        if matches!(kind, UnitKind::Warrior | UnitKind::Lancer) {
            *health = health.raised(extra);
        }
    }
}

fn empower_troops(
    mut commands: Commands,
    balance: Res<Balance>,
    decrees: Res<Decrees>,
    tally: Res<BloodPactTally>,
    hoard: Res<Hoard>,
    loadout: Res<RunLoadout>,
    squads: Query<(&UnitKind, Option<&UpgradeBoost>, &Health), With<SquadMember>>,
    mut troops: Query<
        (
            Entity,
            &Team,
            &UnitKind,
            &Health,
            &Shield,
            Option<&UpgradeBoost>,
            Option<&SquadMember>,
            Option<&mut DecreeDamage>,
        ),
        With<Unit>,
    >,
) {
    let pact = blood_pact_factor(tally.allied_deaths, &decrees, &balance.decrees);
    let chronicle = chronicle_factor(&decrees, &balance.growth);
    let omen = omen_troop_damage(&loadout, &balance.omens);
    let ruins = ruin_factor(&decrees, &balance.growth);
    let own_blade =
        |kind: &UnitKind, boost: Option<&UpgradeBoost>| blade_damage(*kind, boost, &balance);
    let standing = squads
        .iter()
        .filter(|(_, _, health)| decrees.has(Decree::SameBlade) && !health.is_dead())
        .map(|(kind, boost, _)| ((), own_blade(kind, boost)));
    let strongest = strongest_blade(standing).map(|(_, damage)| damage);
    for (entity, team, kind, health, shield, boost, member, bonus) in &mut troops {
        if *team != Team::Player {
            continue;
        }
        let vaults = boost.map_or(0, |boost| boost.vaults);
        let factor = pact
            * chronicle
            * omen
            * member.map_or(1.0, |_| blade_factor(own_blade(kind, boost), strongest))
            * ruins
            * fury_factor(*health, &decrees, &balance.decrees)
            * sanctuary_factor(*shield, boost)
            * mercenary_factor(hoard.gold, vaults, &decrees, &balance.hoard);
        match bonus {
            Some(mut bonus) if bonus.0 != factor => bonus.0 = factor,
            Some(_) => {}
            None if factor != 1.0 => {
                commands.entity(entity).insert(DecreeDamage(factor));
            }
            None => {}
        }
    }
}

fn queue_death_triggers(
    balance: Res<Balance>,
    decrees: Res<Decrees>,
    mut deaths: MessageReader<UnitDied>,
    mut chains: ResMut<KillChains>,
    mut queue: ResMut<DeathTriggerQueue>,
    mut tally: ResMut<BloodPactTally>,
) {
    for death in deaths.read().filter(|death| death.team == Team::Player) {
        tally.allied_deaths += 1;
        let triggers = death_triggers(
            death.kind,
            death.position,
            death.lot,
            &decrees,
            &balance.decrees,
        );
        if triggers.is_empty() {
            continue;
        }
        let chain = chains.open();
        for trigger in triggers {
            queue.push_linked(trigger, Some(chain), &balance.limits);
        }
    }
}

type TriggerUnits<'w, 's> =
    Query<'w, 's, (&'static Team, &'static Transform, Defenses), With<Unit>>;

fn living_foes(
    spatial: &SpatialGrid,
    units: &TriggerUnits,
    center: Vec2,
    reach: f32,
) -> Vec<(Entity, Vec2)> {
    spatial
        .candidates(center, reach)
        .into_iter()
        .filter_map(|near| Some((near.entity, units.get(near.entity).ok()?)))
        .filter(|(_, (team, _, defenses))| **team == Team::Enemy && !defenses.health.is_dead())
        .map(|(entity, (_, transform, ..))| (entity, transform.translation.truncate()))
        .collect()
}

fn land_hit(
    commands: &mut Commands,
    units: &mut TriggerUnits,
    ledger: &mut HitLedger,
    victim: Entity,
    hit: Hit,
    claim: impl Bundle,
) {
    if let Ok((_, _, mut defenses)) = units.get_mut(victim) {
        defenses.suffer(victim, hit, ledger);
        if defenses.health.is_dead() {
            commands.entity(victim).insert(claim);
        }
    }
}

fn blast_foes(
    commands: &mut Commands,
    center: Vec2,
    radius: f32,
    hit: Hit,
    claim: impl Bundle + Copy,
    spatial: &SpatialGrid,
    units: &mut TriggerUnits,
    ledger: &mut HitLedger,
) {
    for (victim, pos) in living_foes(spatial, units, center, radius) {
        if in_range(center, pos, radius) {
            land_hit(commands, units, ledger, victim, hit, claim);
        }
    }
}

fn strike_mercy_blow(
    commands: &mut Commands,
    LinkedTrigger { trigger, chain }: LinkedTrigger,
    spatial: &SpatialGrid,
    units: &mut TriggerUnits,
    ledger: &mut HitLedger,
) -> Option<DeathTrigger> {
    let DeathTrigger::MercyBlow {
        at: center,
        damage,
        reach,
        credit,
        source,
    } = trigger
    else {
        return None;
    };
    let living = living_foes(spatial, units, center, reach);
    let (victim, at) = mercy_victim(center, reach, living)?;
    let hit = Hit::mercy_blow(damage, source);
    let claim = KillClaim::carrying(credit, source).linked(chain);
    land_hit(commands, units, ledger, victim, hit, claim);
    Some(DeathTrigger::MercyBlow {
        at,
        damage,
        reach: MERCY_FX_RADIUS,
        credit,
        source,
    })
}

fn spread_ember(
    commands: &mut Commands,
    center: Vec2,
    ember: Ember,
    chain: Option<ChainId>,
    flames: Burning,
    spatial: &SpatialGrid,
    units: &mut TriggerUnits,
    ledger: &mut HitLedger,
) -> Vec<DeathTrigger> {
    let living = living_foes(spatial, units, center, ember.reach);
    let victims = nearest_victims(center, ember.reach, ember.targets, living);
    let hit = Hit::strike(ember.damage, DamageOrigin::Reaction, ember.source);
    let claim = KillClaim::carrying(ember.credit, ember.source).linked(chain);
    victims
        .into_iter()
        .map(|(victim, at)| {
            kindle(&mut commands.entity(victim), flames);
            land_hit(commands, units, ledger, victim, hit, claim);
            DeathTrigger::Ember { at, ember }
        })
        .collect()
}

fn bounce_arrow(
    commands: &mut Commands,
    start: Vec2,
    arrow: RicochetArrow,
    spatial: &SpatialGrid,
    units: &mut TriggerUnits,
    ledger: &mut HitLedger,
) -> Vec<Pierced> {
    let hit = Hit::strike(arrow.damage, DamageOrigin::Troop, arrow.source);
    let claim = KillClaim::carrying(arrow.credit, arrow.source);
    let (mut from, mut last) = (start, arrow.last);
    let mut flights = Vec::new();
    for _ in 0..arrow.bounces {
        let mut foes = living_foes(spatial, units, from, arrow.reach);
        foes.retain(|(foe, _)| *foe != last);
        let Some((victim, at)) = nearest_victims(from, arrow.reach, 1, foes).pop() else {
            break;
        };
        land_hit(commands, units, ledger, victim, hit, claim);
        flights.push(Pierced {
            shooter: arrow.shooter,
            at: from,
            heading: (at - from).normalize_or(Vec2::X),
            reach: from.distance(at),
        });
        (from, last) = (at, victim);
    }
    flights
}

pub fn fire_death_triggers(
    mut commands: Commands,
    balance: Res<Balance>,
    mut queue: ResMut<DeathTriggerQueue>,
    mut stats: ResMut<DeathTriggerStats>,
    spatial: Res<SpatialGrid>,
    healing: Res<TroopHealing>,
    mut units: TriggerUnits,
    mut fired: MessageWriter<DeathTriggerFired>,
    mut pierced: MessageWriter<Pierced>,
    mut ledger: HitLedger,
) {
    stats.peak_queued = stats.peak_queued.max(queue.len());
    let batch = queue.take(&balance.limits);
    stats.peak_per_step = stats.peak_per_step.max(batch.len());
    stats.fired += batch.len() as u32;
    for linked in batch {
        let LinkedTrigger { trigger, chain } = linked;
        let (center, radius) = trigger_area(trigger);
        match trigger {
            DeathTrigger::MercyBlow { .. } => {
                let struck =
                    strike_mercy_blow(&mut commands, linked, &spatial, &mut units, &mut ledger);
                fired.write_batch(struck.map(DeathTriggerFired));
                continue;
            }
            DeathTrigger::Ember { at, ember } => {
                let landed = spread_ember(
                    &mut commands,
                    at,
                    ember,
                    chain,
                    balance.burning.mark(),
                    &spatial,
                    &mut units,
                    &mut ledger,
                );
                fired.write_batch(landed.into_iter().map(DeathTriggerFired));
                continue;
            }
            DeathTrigger::Ricochet { at, arrow } => {
                let flights =
                    bounce_arrow(&mut commands, at, arrow, &spatial, &mut units, &mut ledger);
                pierced.write_batch(flights);
                continue;
            }
            DeathTrigger::FireBlast { at, blast } => {
                let hit = Hit::strike(blast.damage, DamageOrigin::Reaction, blast.source);
                let claim = KillClaim::carrying(blast.credit, blast.source).linked(chain);
                blast_foes(
                    &mut commands,
                    at,
                    blast.radius,
                    hit,
                    claim,
                    &spatial,
                    &mut units,
                    &mut ledger,
                );
                fired.write(DeathTriggerFired(trigger));
                continue;
            }
            DeathTrigger::PowerBlast { at, blast } => {
                let claim = KillClaim::new(kill_credit(Blow::Power)).linked(chain);
                blast_foes(
                    &mut commands,
                    at,
                    blast.radius,
                    Hit::power(blast.damage),
                    (claim, blast),
                    &spatial,
                    &mut units,
                    &mut ledger,
                );
                fired.write(DeathTriggerFired(trigger));
                continue;
            }
            DeathTrigger::SpreadFire { .. } => {
                fired.write(DeathTriggerFired(trigger));
                continue;
            }
            DeathTrigger::Explosion { .. } | DeathTrigger::MartyrHeal { .. } => {}
        }
        for near in spatial.candidates(center, radius) {
            let Ok((team, transform, mut defenses)) = units.get_mut(near.entity) else {
                continue;
            };
            if defenses.health.is_dead() {
                continue;
            }
            let pos = transform.translation.truncate();
            match trigger {
                DeathTrigger::Explosion {
                    at,
                    damage,
                    radius,
                    target,
                    origin,
                } if *team == target && in_range(at, pos, radius) => {
                    defenses.suffer(near.entity, Hit::blast(damage, target), &mut ledger);
                    if defenses.health.is_dead() {
                        let credit = kill_credit(Blow::Explosion(origin));
                        commands
                            .entity(near.entity)
                            .insert(KillClaim::new(credit).linked(chain));
                    }
                }
                DeathTrigger::MartyrHeal { at, amount, radius }
                    if *team == Team::Player && in_range(at, pos, radius) =>
                {
                    if let Some(shield) = defenses.shield.as_mut() {
                        healing.mend(&mut defenses.health, shield, amount);
                    }
                }
                _ => {}
            }
        }
        fired.write(DeathTriggerFired(trigger));
    }
}

const EXPLOSION_PATH: &str = "tiny_swords/Particle FX/Explosion_01.png";
const EXPLOSION_FRAME: u32 = 192;
const EXPLOSION_FRAMES: usize = 8;
const EXPLOSION_FPS: f32 = 14.0;
const EXPLOSION_CONTENT: f32 = 72.0;
const MARTYR_PATH: &str = "tiny_swords/Units/Blue Units/Monk/Heal_Effect.png";
const MARTYR_FRAME: u32 = 192;
const MARTYR_FRAMES: usize = 11;
const MARTYR_FPS: f32 = 14.0;
const MARTYR_CONTENT: f32 = 128.0;
const EFFECT_Z_OFFSET: f32 = 0.5;
const MERCY_FX_RADIUS: f32 = 0.5 * crate::world::map::TILE;

struct EffectSheet {
    path: &'static str,
    frame: u32,
    frames: usize,
    fps: f32,
    content: f32,
}

const EXPLOSION_SHEET: EffectSheet = EffectSheet {
    path: EXPLOSION_PATH,
    frame: EXPLOSION_FRAME,
    frames: EXPLOSION_FRAMES,
    fps: EXPLOSION_FPS,
    content: EXPLOSION_CONTENT,
};

const MARTYR_SHEET: EffectSheet = EffectSheet {
    path: MARTYR_PATH,
    frame: MARTYR_FRAME,
    frames: MARTYR_FRAMES,
    fps: MARTYR_FPS,
    content: MARTYR_CONTENT,
};

const EMBER_SHEET: EffectSheet = EffectSheet {
    path: "tiny_swords/Particle FX/Fire_01.png",
    frame: 64,
    frames: 8,
    fps: 16.0,
    content: 40.0,
};

pub fn effect_scale(radius: f32, content: f32) -> f32 {
    2.0 * radius / content
}

pub fn trigger_priority(trigger: DeathTrigger) -> f32 {
    match trigger {
        DeathTrigger::Explosion { damage, .. } => damage,
        DeathTrigger::MartyrHeal { amount, .. } => amount,
        DeathTrigger::MercyBlow { damage, .. } => damage,
        DeathTrigger::Ember { ember, .. } => ember.damage,
        DeathTrigger::Ricochet { arrow, .. } => arrow.damage,
        DeathTrigger::FireBlast { blast, .. } => blast.damage,
        DeathTrigger::PowerBlast { blast, .. } => blast.damage,
        DeathTrigger::SpreadFire { fire, .. } => fire.damage_per_sec,
    }
}

fn show_death_triggers(
    mut commands: Commands,
    mut fired: MessageReader<DeathTriggerFired>,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    effects: Query<(Entity, &ImpactFx)>,
) {
    let triggers: Vec<DeathTrigger> = fired
        .read()
        .map(|fired| fired.0)
        .filter(|trigger| !matches!(trigger, DeathTrigger::SpreadFire { .. }))
        .collect();
    if triggers.is_empty() {
        return;
    }
    let priorities: Vec<f32> = triggers.iter().copied().map(trigger_priority).collect();
    let live = effects.iter().map(|(entity, fx)| (entity, fx.0));
    for index in admit_impacts(&mut commands, live, &priorities) {
        let (effect, at, radius) = match triggers[index] {
            DeathTrigger::Explosion { at, radius, .. } => (&EXPLOSION_SHEET, at, radius),
            DeathTrigger::FireBlast { at, blast } => (&EXPLOSION_SHEET, at, blast.radius),
            DeathTrigger::PowerBlast { at, blast } => (&EXPLOSION_SHEET, at, blast.radius),
            DeathTrigger::MartyrHeal { at, radius, .. } => (&MARTYR_SHEET, at, radius),
            DeathTrigger::MercyBlow { at, reach, .. } => (&EXPLOSION_SHEET, at, reach),
            DeathTrigger::Ember { at, .. } => (&EMBER_SHEET, at, MERCY_FX_RADIUS),
            DeathTrigger::Ricochet { .. } | DeathTrigger::SpreadFire { .. } => continue,
        };
        let sheet = Sheet::load(
            &asset_server,
            &mut layouts,
            effect.path,
            UVec2::splat(effect.frame),
            effect.frames,
        );
        commands.spawn((
            Name::new("DeathTrigger"),
            sheet.sprite(0),
            sheet.animation(effect.fps),
            Transform::from_translation(at.extend(y_sort_z(at.y) + EFFECT_Z_OFFSET))
                .with_scale(Vec3::splat(effect_scale(radius, effect.content))),
            EffectLifetime(Timer::from_seconds(
                effect.frames as f32 / effect.fps,
                TimerMode::Once,
            )),
            ImpactFx(priorities[index]),
        ));
    }
}

#[cfg(test)]
mod storm_tests {
    use super::*;
    use crate::board::{Board, BoardBuilding, Construction, ConstructionKind};
    use crate::core::sim::Sim;
    use crate::units::combat::Swing;
    use bevy::ecs::message::Messages;

    fn first_blow(omen: Option<Omen>) -> f32 {
        let mut sim = Sim::new();
        sim.world_mut().resource_mut::<RunLoadout>().omen = omen;
        let tile = IVec2::new(12, 8);
        let troop = sim.spawn_player(UnitKind::Warrior, tile);
        sim.spawn_enemy(UnitKind::Warrior, tile + IVec2::X);
        let mut cursor = sim.world().resource::<Messages<Swing>>().get_cursor();
        let mut damage = None;
        sim.run_until(5.0, |sim| {
            let swings = sim.world().resource::<Messages<Swing>>();
            damage = cursor
                .read(swings)
                .find(|swing| swing.attacker == troop)
                .map(|swing| swing.damage);
            damage.is_some()
        });
        damage.expect("um golpe")
    }

    #[test]
    fn under_the_storm_a_troop_deals_four_fifths_of_the_damage() {
        let share = first_blow(Some(Omen::Storm)) / first_blow(None);
        assert!((share - 0.8).abs() < 1e-3, "{share}");
    }

    fn tower_damage(omen: Option<Omen>) -> f32 {
        let mut sim = Sim::new();
        sim.world_mut().resource_mut::<RunLoadout>().omen = omen;
        let lot = Lot::new(1, 1);
        sim.world_mut()
            .resource_mut::<Board>()
            .place(lot, Construction::new(ConstructionKind::Tower));
        sim.step();
        sim.step();
        let base = sim
            .world_mut()
            .query_filtered::<&Transform, With<BoardBuilding>>()
            .single(sim.world())
            .expect("uma torre")
            .translation
            .truncate();
        let foe = sim.spawn_enemy(
            UnitKind::Warrior,
            crate::core::grid::world_to_tile(base) + IVec2::new(3, 0),
        );
        sim.edit::<Health>(foe, |health| *health = Health::full(100_000.0));
        sim.run_secs(5.0);
        100_000.0 - sim.get::<Health>(foe).current
    }

    #[test]
    fn the_storm_leaves_the_tower_whole() {
        let calm = tower_damage(None);
        assert!(calm > 0.0);
        assert_eq!(tower_damage(Some(Omen::Storm)), calm);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::Board;
    use crate::core::sim::Sim;
    use crate::game::Scenario;
    use crate::rounds::StartBattle;
    use crate::units::combat::{DamageScale, despawn_dead};
    use crate::units::spawn_player_unit;

    fn entity(n: u32) -> Entity {
        Entity::from_raw_u32(n).unwrap()
    }

    #[test]
    fn deaths_trigger_only_the_enacted_decrees() {
        let b = DecreeBalance::default();
        let at = Vec2::new(5.0, 7.0);
        assert!(death_triggers(UnitKind::Monk, at, None, &Decrees::default(), &b).is_empty());
        let both = Decrees::with(&[Decree::ExplosiveDeath, Decree::Martyrs]);
        assert_eq!(
            death_triggers(UnitKind::Warrior, at, None, &both, &b).len(),
            1
        );
        let monk = death_triggers(UnitKind::Monk, at, None, &both, &b);
        assert_eq!(monk.len(), 2);
        assert!(
            matches!(monk[1], DeathTrigger::MartyrHeal { amount, .. } if amount == b.martyr_heal)
        );
    }

    #[test]
    fn queue_releases_a_capped_batch_per_step_and_drops_overflow() {
        let limits = BattleLimits {
            max_allied_troops: 10,
            max_death_triggers_per_step: 3,
            max_queued_death_triggers: 7,
        };
        let mut queue = DeathTriggerQueue::default();
        let boom = DeathTrigger::Explosion {
            at: Vec2::ZERO,
            damage: 1.0,
            radius: 1.0,
            target: Team::Enemy,
            origin: None,
        };
        for _ in 0..10 {
            queue.push(boom, &limits);
        }
        assert_eq!(queue.len(), 7);
        assert_eq!(queue.dropped, 3);
        let batches: Vec<usize> = (0..4).map(|_| queue.take(&limits).len()).collect();
        assert_eq!(batches, vec![3, 3, 1, 0]);
        assert!(queue.is_empty());
    }

    #[test]
    fn the_frontmost_troop_leads_each_squad() {
        let left = SquadMember {
            lot: Lot::new(0, 0),
        };
        let right = SquadMember {
            lot: Lot::new(1, 0),
        };
        let leaders = squad_leaders([
            (entity(1), left, Vec2::new(10.0, 0.0)),
            (entity(2), left, Vec2::new(30.0, 5.0)),
            (entity(3), left, Vec2::new(20.0, 0.0)),
            (entity(4), right, Vec2::new(5.0, 0.0)),
        ]);
        let mut expected = vec![entity(2), entity(4)];
        expected.sort();
        assert_eq!(leaders, expected);
    }

    #[test]
    fn the_mercy_blow_falls_on_the_nearest_enemy_within_reach() {
        let enemies = [
            (entity(1), Vec2::new(90.0, 0.0)),
            (entity(2), Vec2::new(30.0, 0.0)),
            (entity(3), Vec2::new(0.0, 60.0)),
        ];
        assert_eq!(
            mercy_victim(Vec2::ZERO, 100.0, enemies),
            Some((entity(2), Vec2::new(30.0, 0.0)))
        );
        assert_eq!(mercy_victim(Vec2::ZERO, 20.0, enemies), None);
    }

    #[test]
    fn effect_covers_the_trigger_radius() {
        assert_eq!(effect_scale(96.0, 192.0), 1.0);
    }

    fn decreed(sim: &mut Sim, decrees: &[Decree]) {
        sim.world_mut().insert_resource(Decrees::with(decrees));
    }

    fn harmless_enemy(sim: &mut Sim, tile: IVec2) -> Entity {
        let enemy = sim.spawn_enemy(UnitKind::Warrior, tile);
        sim.world_mut().entity_mut(enemy).insert(DamageScale(0.0));
        enemy
    }

    fn kill(sim: &mut Sim, unit: Entity) {
        sim.edit::<Health>(unit, |h| h.current = 0.0);
    }

    fn missing(sim: &Sim, unit: Entity) -> f32 {
        let health = sim.get::<Health>(unit);
        health.max - health.current
    }

    fn first_hit(sim: &mut Sim, ally: Entity) -> f32 {
        let target = harmless_enemy(sim, IVec2::new(5, 4));
        sim.world_mut()
            .entity_mut(ally)
            .insert(crate::units::combat::Target(target));
        assert!(sim.run_until(5.0, |sim| sim.get::<Health>(target).is_wounded()));
        missing(sim, target)
    }

    fn sacrifice(sim: &mut Sim, count: i32) {
        for n in 0..count {
            let doomed = sim.spawn_player(UnitKind::Warrior, IVec2::new(2 + n, 16));
            kill(sim, doomed);
        }
        sim.run_secs(0.1);
    }

    fn alive_allies(sim: &mut Sim) -> u32 {
        sim.world_mut()
            .query_filtered::<(&Team, &Health), With<Unit>>()
            .iter(sim.world())
            .filter(|(team, health)| **team == Team::Player && !health.is_dead())
            .count() as u32
    }

    fn start_battle(sim: &mut Sim) {
        sim.world_mut().write_message(StartBattle);
        sim.step();
        sim.step();
    }

    fn phase(sim: &Sim) -> RunPhase {
        *sim.world().resource::<State<RunPhase>>().get()
    }

    #[test]
    fn blood_pact_makes_every_allied_death_strengthen_the_survivors() {
        let mut sim = Sim::new();
        decreed(&mut sim, &[Decree::BloodPact]);
        sacrifice(&mut sim, 10);
        assert_eq!(sim.resource::<BloodPactTally>().allied_deaths, 10);
        let ally = sim.spawn_player(UnitKind::Warrior, IVec2::new(4, 4));
        let damage = sim.resource::<Balance>().warrior_combat.damage;
        assert!((first_hit(&mut sim, ally) - damage * 1.3).abs() < 1e-3);
    }

    #[test]
    fn without_blood_pact_deaths_change_nothing() {
        let mut sim = Sim::new();
        sacrifice(&mut sim, 10);
        let ally = sim.spawn_player(UnitKind::Warrior, IVec2::new(4, 4));
        let damage = sim.resource::<Balance>().warrior_combat.damage;
        assert!((first_hit(&mut sim, ally) - damage).abs() < 1e-3);
        assert!(!sim.has::<DecreeDamage>(ally));
    }

    #[test]
    fn fury_makes_wounded_troops_hit_harder() {
        let mut sim = Sim::new();
        decreed(&mut sim, &[Decree::Fury]);
        let ally = sim.spawn_player(UnitKind::Warrior, IVec2::new(4, 4));
        sim.edit::<Health>(ally, |h| h.current = h.max * 0.4);
        let damage = sim.resource::<Balance>().warrior_combat.damage;
        assert!((first_hit(&mut sim, ally) - damage * 1.5).abs() < 1e-3);
    }

    #[test]
    fn explosive_death_damages_only_nearby_enemies() {
        let mut sim = Sim::new();
        decreed(&mut sim, &[Decree::ExplosiveDeath]);
        let ally = sim.spawn_player(UnitKind::Warrior, IVec2::new(10, 10));
        let bystander = sim.spawn_player(UnitKind::Warrior, IVec2::new(9, 10));
        sim.world_mut()
            .entity_mut(bystander)
            .insert(DamageScale(0.0));
        let near = harmless_enemy(&mut sim, IVec2::new(11, 10));
        let diagonal = harmless_enemy(&mut sim, IVec2::new(11, 11));
        let far = harmless_enemy(&mut sim, IVec2::new(16, 10));
        sim.world_mut().entity_mut(ally).insert(DamageScale(0.0));
        kill(&mut sim, ally);
        sim.run_secs(0.1);
        let boom = sim.resource::<Balance>().decrees.explosion_damage;
        assert!((missing(&sim, near) - boom).abs() < 1e-3);
        assert!((missing(&sim, diagonal) - boom).abs() < 1e-3);
        assert!(!sim.get::<Health>(far).is_wounded());
        assert!(!sim.get::<Health>(bystander).is_wounded());
        assert_eq!(sim.resource::<DeathTriggerStats>().fired, 1);
    }

    #[test]
    fn explosions_can_finish_off_enemies() {
        let mut sim = Sim::new();
        decreed(&mut sim, &[Decree::ExplosiveDeath, Decree::ExplosiveDeath]);
        let ally = sim.spawn_player(UnitKind::Warrior, IVec2::new(10, 10));
        let enemy = harmless_enemy(&mut sim, IVec2::new(11, 10));
        sim.edit::<Health>(enemy, |h| h.current = 80.0);
        kill(&mut sim, ally);
        sim.run_secs(0.1);
        assert!(!sim.is_alive(enemy));
    }

    #[test]
    fn mass_deaths_detonate_in_capped_batches_per_step() {
        let mut sim = Sim::with_balance(|b| b.limits.max_death_triggers_per_step = 2);
        decreed(&mut sim, &[Decree::ExplosiveDeath]);
        let doomed: Vec<Entity> = (0..10)
            .map(|n| sim.spawn_player(UnitKind::Warrior, IVec2::new(4 + n, 6)))
            .collect();
        for unit in doomed {
            kill(&mut sim, unit);
        }
        sim.step();
        sim.step();
        let early = sim.resource::<DeathTriggerStats>();
        assert_eq!(early.peak_per_step, 2);
        assert!(early.fired <= 2);
        sim.run_secs(0.5);
        let stats = sim.resource::<DeathTriggerStats>();
        assert_eq!(stats.fired, 10);
        assert_eq!(stats.peak_per_step, 2);
        assert!(sim.resource::<DeathTriggerQueue>().is_empty());
    }

    #[test]
    fn a_dying_monk_heals_allies_around_it_as_a_martyr() {
        let mut sim = Sim::new();
        decreed(&mut sim, &[Decree::Martyrs]);
        let monk = sim.spawn_player(UnitKind::Monk, IVec2::new(10, 10));
        let ally = sim.spawn_player(UnitKind::Warrior, IVec2::new(11, 10));
        let far_ally = sim.spawn_player(UnitKind::Warrior, IVec2::new(16, 10));
        let enemy = harmless_enemy(&mut sim, IVec2::new(10, 12));
        for unit in [ally, far_ally] {
            sim.world_mut().entity_mut(unit).insert(DamageScale(0.0));
            sim.edit::<Health>(unit, |h| h.current = 20.0);
        }
        sim.edit::<Health>(enemy, |h| h.current = 20.0);
        kill(&mut sim, monk);
        sim.run_secs(0.1);
        let heal = sim.resource::<Balance>().decrees.martyr_heal;
        assert!(sim.get::<Health>(ally).current >= 20.0 + heal);
        assert_eq!(sim.get::<Health>(far_ally).current, 20.0);
        assert_eq!(sim.get::<Health>(enemy).current, 20.0);
    }

    #[test]
    fn vanguard_doubles_the_health_of_the_frontmost_troop_of_each_squad() {
        let mut sim = Sim::new_run();
        sim.step();
        decreed(&mut sim, &[Decree::Vanguard]);
        let mut board = sim.resource::<Board>();
        board.place(
            Lot::new(0, 0),
            crate::board::Construction::new(crate::board::ConstructionKind::Archery),
        );
        sim.world_mut().insert_resource(board);
        start_battle(&mut sim);
        let troops: Vec<(Entity, SquadMember, f32, f32, bool)> = sim
            .world_mut()
            .query::<(Entity, &SquadMember, &Transform, &Health, Has<Vanguard>)>()
            .iter(sim.world())
            .map(|(e, m, t, h, v)| (e, *m, t.translation.x, h.max, v))
            .collect();
        let balance = sim.resource::<Balance>();
        for lot in [Lot::new(1, 1), Lot::new(0, 0)] {
            let squad: Vec<_> = troops.iter().filter(|t| t.1.lot == lot).collect();
            let leaders: Vec<_> = squad.iter().filter(|t| t.4).collect();
            assert_eq!(leaders.len(), 1, "{lot:?}");
            let leader = leaders[0];
            let (kind, lineage) = if lot == Lot::new(0, 0) {
                (UnitKind::Archer, 1.0)
            } else {
                (UnitKind::Warrior, 1.0 + balance.lineages.iron_melee_health)
            };
            let troop_health = balance.combat(kind).max_health * lineage;
            assert!((leader.3 - troop_health * 2.0).abs() < 1e-3);
            assert_eq!(sim.get::<Health>(leader.0).current, leader.3);
            assert!(squad.iter().all(|t| t.2 <= leader.2));
            assert!(
                squad
                    .iter()
                    .filter(|t| !t.4)
                    .all(|t| (t.3 - troop_health).abs() < 1e-3)
            );
        }
    }

    #[test]
    fn squads_never_exceed_the_allied_troop_cap() {
        let mut sim = Sim::build(Scenario::NewRun, |b| {
            b.board.squad_sizes = [30; 3];
            b.limits.max_allied_troops = 40;
        });
        sim.step();
        let mut board = sim.resource::<Board>();
        board.place(
            Lot::new(0, 0),
            crate::board::Construction::new(crate::board::ConstructionKind::Barracks),
        );
        sim.world_mut().insert_resource(board);
        start_battle(&mut sim);
        assert_eq!(alive_allies(&mut sim), 40);
    }

    #[derive(Component)]
    struct PendingResurrection;

    #[derive(Resource, Default)]
    struct Graves(Vec<(UnitKind, Vec2, SquadMember)>);

    fn mark_for_resurrection(
        mut commands: Commands,
        fresh: Query<Entity, (Added<SquadMember>, Without<Resurrected>)>,
    ) {
        for troop in &fresh {
            commands.entity(troop).insert(PendingResurrection);
        }
    }

    #[derive(Component)]
    struct Resurrected;

    fn dig_graves(
        mut graves: ResMut<Graves>,
        fallen: Query<(&Health, &UnitKind, &Transform, &SquadMember), With<PendingResurrection>>,
    ) {
        for (health, kind, transform, member) in &fallen {
            if health.is_dead() {
                graves
                    .0
                    .push((*kind, transform.translation.truncate(), *member));
            }
        }
    }

    fn raise_the_dead(
        mut commands: Commands,
        balance: Res<Balance>,
        mut graves: ResMut<Graves>,
        allies: Query<(&Team, &Health), With<Unit>>,
    ) {
        let mut alive = allies
            .iter()
            .filter(|(team, health)| **team == Team::Player && !health.is_dead())
            .count() as u32;
        for (kind, pos, member) in graves.0.drain(..) {
            if alive >= balance.limits.max_allied_troops {
                continue;
            }
            alive += 1;
            let troop = spawn_player_unit(&mut commands, kind, pos);
            commands.entity(troop).insert((member, Resurrected));
        }
    }

    #[test]
    fn explosive_death_graveyard_and_blood_pact_with_fifty_troops_end_the_battle_within_caps() {
        let mut sim = Sim::build(Scenario::NewRun, |b| {
            b.board.squad_sizes = [50; 3];
            b.limits.max_allied_troops = 50;
            b.limits.max_death_triggers_per_step = 1;
            b.waves.first_round_budget = 1500.0;
        });
        sim.app.init_resource::<Graves>().add_systems(
            FixedUpdate,
            (
                mark_for_resurrection.in_set(GameSet::Ai),
                dig_graves.in_set(GameSet::Cleanup).before(despawn_dead),
                raise_the_dead.in_set(GameSet::Cleanup).after(despawn_dead),
            ),
        );
        sim.step();
        decreed(
            &mut sim,
            &[Decree::ExplosiveDeath, Decree::BloodPact, Decree::BloodPact],
        );
        start_battle(&mut sim);
        assert_eq!(alive_allies(&mut sim), 50);
        let mut peak_allies = 0;
        let mut resurrected = 0;
        let mut seen = DeathTriggerStats::default();
        let ended = sim.run_until(240.0, |sim| {
            peak_allies = peak_allies.max(alive_allies(sim));
            resurrected = resurrected.max(sim.count::<Resurrected>());
            let stats = sim.resource::<DeathTriggerStats>();
            seen.fired = seen.fired.max(stats.fired);
            seen.peak_per_step = seen.peak_per_step.max(stats.peak_per_step);
            seen.peak_queued = seen.peak_queued.max(stats.peak_queued);
            phase(sim) != RunPhase::Battle
        });
        assert!(ended, "a Batalha não terminou");
        let limits = sim.resource::<Balance>().limits;
        assert!(peak_allies <= limits.max_allied_troops, "{peak_allies}");
        assert!(resurrected > 0);
        assert!(seen.fired >= 50, "{seen:?}");
        assert!(seen.peak_per_step <= limits.max_death_triggers_per_step);
        assert!(seen.peak_queued <= limits.max_queued_death_triggers);
        assert!(sim.resource::<BloodPactTally>().allied_deaths == 0);
        assert!(sim.resource::<DeathTriggerQueue>().is_empty());
    }

    #[test]
    fn with_the_aegis_the_martyr_heal_shields_the_full_troops() {
        let mut sim = Sim::with_balance(|b| b.monk_heal = 0.0);
        decreed(&mut sim, &[Decree::Martyrs, Decree::Aegis]);
        let monk = sim.spawn_player(UnitKind::Monk, IVec2::new(10, 10));
        let ally = sim.spawn_player(UnitKind::Warrior, IVec2::new(11, 10));
        sim.edit::<Health>(ally, |h| *h = Health::full(1000.0));
        sim.step();
        kill(&mut sim, monk);
        sim.run_secs(0.1);
        let heal = sim.resource::<Balance>().decrees.martyr_heal;
        assert_eq!(sim.get::<crate::units::shield::Shield>(ally).amount, heal);
    }
}
