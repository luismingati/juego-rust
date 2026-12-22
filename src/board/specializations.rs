use bevy::prelude::*;

use crate::board::archery_doctrines::{HeavyTip, Ricochet, finish_the_weak, tip_damage};
use crate::board::doctrines::equip_doctrine;
use crate::board::influence::revive_fallen_troops;
use crate::board::lancery_doctrines::{Phalanx, Trail};
use crate::board::legendaries::Inferno;
use crate::board::levels::{
    Specialization, SpecializationBalance, TroopRank, fighting_level, rank_healing,
    tower_damage_factor, troop_rank,
};
use crate::board::monastery_doctrines::{Vigil, Watched};
use crate::board::muster::{TroopStrength, strength_of};
use crate::board::refinements::Refinement;
use crate::board::squads::SquadMember;
use crate::board::{Board, BoardBuilding, sync_board_buildings};
use crate::buildings::tower::TowerGun;
use crate::cards::decrees::{DecreeBalance, Decrees, martyr_heal};
use crate::core::balance::Balance;
use crate::economy::bounty::KillGold;
use crate::game::GameSet;
use crate::rounds::WaveEnemy;
use crate::rounds::traits::WaveTraits;
use crate::units::burning::{Burning, kindle};
use crate::units::combat::{
    AttackCooldown, CombatStep, DamageScale, Health, LastAttacker, Strike, Swing, are_enemies,
    despawn_dead, in_range,
};
use crate::units::damage::{Defenses, Hit, HitLedger};
use crate::units::damage_guard::{ArrowGuard, Attackers, DamageGuard};
use crate::units::decree_effects::{DeathTrigger, DeathTriggerQueue, RicochetArrow};
use crate::units::kills::{Blow, EnemyKilled, credit_kills, kill_credit};
use crate::units::role::Role;
use crate::units::runner::RunnerHunter;
use crate::units::shield::{Shield, queue_retributions};
use crate::units::troops::{
    Healed, Projectile, TroopHealing, in_sweep, splash_victims, sweep_victims,
};
use crate::units::{Team, Unit};

pub struct SpecializationsPlugin;

impl Plugin for SpecializationsPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Pierced>()
            .add_systems(
                FixedUpdate,
                (
                    equip_squad_members,
                    equip_board_towers.after(sync_board_buildings),
                )
                    .before(GameSet::Ai),
            )
            .add_systems(FixedUpdate, refresh_troop_damage.in_set(GameSet::Ai))
            .add_systems(
                FixedUpdate,
                (
                    scale_tower_arrows,
                    hasten_towers,
                    extend_spears,
                    spend_charges,
                )
                    .in_set(CombatStep::Deliver),
            )
            .add_systems(
                FixedUpdate,
                (
                    burn_around_hits,
                    pierce_behind_hits,
                    spread_heals,
                    bane_hits,
                    finish_the_weak,
                )
                    .chain()
                    .in_set(GameSet::Combat)
                    .after(CombatStep::Apply)
                    .before(queue_retributions),
            )
            .add_systems(
                FixedUpdate,
                (
                    pay_kill_bonus.after(credit_kills),
                    queue_reliquary_heals.after(revive_fallen_troops),
                )
                    .in_set(GameSet::Cleanup)
                    .before(despawn_dead),
            );
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct SplashShots {
    pub radius: f32,
    pub fraction: f32,
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct PiercingShots {
    pub reach: f32,
    pub half_width: f32,
    pub fraction: f32,
}

#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct Pierced {
    pub shooter: Entity,
    pub at: Vec2,
    pub heading: Vec2,
    pub reach: f32,
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct DamageBlock(pub f32);

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Berserk {
    pub max_bonus: f32,
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct LongSpear {
    pub reach: f32,
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct ChargeAttack {
    pub factor: f32,
    pub cooldown: f32,
    pub remaining: f32,
}

impl ChargeAttack {
    pub fn ready(balance: &SpecializationBalance) -> Self {
        Self {
            factor: balance.charge_damage,
            cooldown: balance.charge_cooldown_secs,
            remaining: 0.0,
        }
    }

    pub fn just_spent(&self) -> bool {
        self.remaining >= self.cooldown
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct AreaHeal {
    pub radius: f32,
    pub fraction: f32,
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Blessing {
    pub radius: f32,
    pub bonus: f32,
}

impl Blessing {
    pub fn given(balance: &SpecializationBalance) -> Self {
        Self {
            radius: balance.blessing_radius,
            bonus: balance.blessing_damage,
        }
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct RapidFire {
    pub interval: f32,
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct TowerRank(pub f32);

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct RoleBane {
    pub runners: f32,
    pub besiegers: f32,
}

impl RoleBane {
    pub fn factor(&self, role: Role) -> f32 {
        match role {
            Role::Common => 1.0,
            Role::Runner => self.runners,
            Role::Besieger => self.besiegers,
        }
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct KillBonus(pub u32);

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Reliquary {
    pub heal: f32,
    pub radius: f32,
}

pub fn berserk_factor(max_bonus: f32, health_fraction: f32) -> f32 {
    1.0 + max_bonus * (1.0 - health_fraction.clamp(0.0, 1.0))
}

pub fn charge_factor(charge: Option<&ChargeAttack>) -> f32 {
    match charge {
        Some(charge) if charge.remaining <= 0.0 => charge.factor,
        _ => 1.0,
    }
}

pub fn blessing_factor(pos: Vec2, team: Team, blessers: &[(Team, Vec2, Blessing)]) -> f32 {
    let bonus = blessers
        .iter()
        .filter(|(other, at, blessing)| *other == team && in_range(pos, *at, blessing.radius))
        .map(|(_, _, blessing)| blessing.bonus)
        .fold(0.0, f32::max);
    1.0 + bonus
}

pub fn bane_damage(damage: f32, bane: RoleBane, target: Role) -> f32 {
    damage * (bane.factor(target) - 1.0).max(0.0)
}

pub fn reliquary_trigger(
    at: Vec2,
    reliquary: Reliquary,
    decrees: &Decrees,
    balance: &DecreeBalance,
) -> DeathTrigger {
    let martyr = martyr_heal(decrees, balance);
    if martyr > 0.0 {
        DeathTrigger::MartyrHeal {
            at,
            amount: martyr,
            radius: balance.martyr_radius,
        }
    } else {
        DeathTrigger::MartyrHeal {
            at,
            amount: reliquary.heal,
            radius: reliquary.radius,
        }
    }
}

pub fn unblocked(damage: f32, block: Option<&DamageBlock>) -> f32 {
    damage * (1.0 - block.map_or(0.0, |block| block.0.clamp(0.0, 1.0)))
}

pub fn equip_specialization(
    troop: &mut EntityCommands,
    specialization: Specialization,
    balance: &Balance,
) {
    let s: &SpecializationBalance = &balance.constructions.specializations;
    match specialization {
        Specialization::FireArrows => {
            troop.insert(SplashShots {
                radius: s.fire_radius,
                fraction: s.fire_damage,
            });
        }
        Specialization::PiercingArrows => {
            troop.insert(PiercingShots {
                reach: s.pierce_reach,
                half_width: s.pierce_half_width,
                fraction: s.pierce_damage,
            });
        }
        Specialization::Shieldbearers => {
            troop.insert(DamageBlock(s.shield_block));
        }
        Specialization::Berserkers => {
            troop.insert(Berserk {
                max_bonus: s.berserk_max_bonus,
            });
        }
        Specialization::LongSpears => {
            troop.insert(LongSpear {
                reach: s.long_spear_reach,
            });
        }
        Specialization::Charge => {
            troop.insert(ChargeAttack::ready(s));
        }
        Specialization::AreaHeal => {
            troop.insert(AreaHeal {
                radius: s.area_heal_radius,
                fraction: s.area_heal_fraction,
            });
        }
        Specialization::Blessing => {
            troop.insert(Blessing::given(s));
        }
        Specialization::Incendiary => {
            troop.insert(SplashShots {
                radius: s.incendiary_radius,
                fraction: s.incendiary_damage,
            });
        }
        Specialization::RapidFire => {
            troop.insert(RapidFire {
                interval: balance.tower_attack.attack_interval * s.rapid_fire_interval,
            });
        }
        Specialization::RoyalGuard => {
            troop.insert(DamageGuard(s.royal_guard_reduction));
        }
        Specialization::Hunters => {
            troop.insert((
                RunnerHunter,
                RoleBane {
                    runners: s.hunter_runner_damage,
                    besiegers: 1.0,
                },
            ));
        }
        Specialization::HuntingArrows => {
            troop.insert(KillBonus(s.hunting_arrows_gold));
        }
        Specialization::Reliquary => {
            troop.insert(Reliquary {
                heal: s.reliquary_heal,
                radius: s.reliquary_radius,
            });
        }
        Specialization::Watchtower => {
            troop.insert(RoleBane {
                runners: 1.0,
                besiegers: s.watchtower_besieger_damage,
            });
        }
    }
}

pub fn equip_squad_members(
    mut commands: Commands,
    balance: Res<Balance>,
    board: Res<Board>,
    mut troops: Query<
        (Entity, &SquadMember, &mut Health, Option<&TroopStrength>),
        Added<SquadMember>,
    >,
) {
    for (entity, member, mut health, strength) in &mut troops {
        let (Some(construction), Some(level)) = (
            board.construction(member.lot),
            fighting_level(&board, member.lot, &balance.board.plans),
        ) else {
            continue;
        };
        let rank = troop_rank(level, &balance.constructions).strengthened(strength_of(strength));
        *health = Health::full(health.max * rank.health);
        let mut troop = commands.entity(entity);
        troop.insert((rank, DamageScale(rank.damage)));
        if let Some(specialization) = construction.specialization {
            equip_specialization(&mut troop, specialization, &balance);
        }
        equip_doctrine(&mut troop, construction, &balance);
        if construction.refinement.chosen() == Some(Refinement::ShieldWall) {
            troop.insert(ArrowGuard(
                balance.board.refinements.shield_wall_arrow_reduction,
            ));
        }
    }
}

fn equip_board_towers(
    mut commands: Commands,
    balance: Res<Balance>,
    board: Res<Board>,
    towers: Query<(Entity, &BoardBuilding), (Added<BoardBuilding>, With<TowerGun>)>,
) {
    for (entity, building) in &towers {
        let construction = building.construction;
        let level = fighting_level(&board, building.lot, &balance.board.plans)
            .unwrap_or(construction.level);
        let mut tower = commands.entity(entity);
        tower.try_insert(TowerRank(tower_damage_factor(
            level,
            &balance.constructions,
        )));
        if let Some(specialization) = construction.specialization {
            equip_specialization(&mut tower, specialization, &balance);
        }
        equip_doctrine(&mut tower, construction, &balance);
    }
}

type Fighter<'a> = (
    &'a TroopRank,
    &'a Team,
    &'a Transform,
    &'a Health,
    Option<&'a Berserk>,
    Option<&'a mut ChargeAttack>,
    Option<&'a Phalanx>,
    Option<&'a Trail>,
    &'a mut DamageScale,
);

pub fn refresh_troop_damage(
    time: Res<Time>,
    mut troops: Query<Fighter>,
    blessers: Query<(&Team, &Transform, &Blessing)>,
) {
    let blessers: Vec<(Team, Vec2, Blessing)> = blessers
        .iter()
        .map(|(team, t, blessing)| (*team, t.translation.truncate(), *blessing))
        .collect();
    let dt = time.delta_secs();
    for (rank, team, transform, health, berserk, mut charge, phalanx, trail, mut scale) in
        &mut troops
    {
        if let Some(charge) = charge.as_deref_mut() {
            charge.remaining = (charge.remaining - dt).max(0.0);
        }
        let rage = berserk.map_or(1.0, |b| berserk_factor(b.max_bonus, health.fraction()));
        let blessing = blessing_factor(transform.translation.truncate(), *team, &blessers);
        let doctrine = phalanx.map_or(1.0, Phalanx::factor) * trail.map_or(1.0, Trail::factor);
        let wanted = rank.damage * rage * blessing * charge_factor(charge.as_deref()) * doctrine;
        if scale.0 != wanted {
            scale.0 = wanted;
        }
    }
}

fn scale_tower_arrows(
    mut arrows: Query<&mut Projectile, Added<Projectile>>,
    towers: Query<&TowerRank>,
) {
    for mut arrow in &mut arrows {
        if let Ok(rank) = towers.get(arrow.shooter) {
            arrow.damage *= rank.0;
        }
    }
}

fn hasten_towers(mut towers: Query<(&RapidFire, &mut AttackCooldown)>) {
    for (rapid, mut cooldown) in &mut towers {
        if cooldown.0 > rapid.interval {
            cooldown.0 = rapid.interval;
        }
    }
}

fn spend_charges(mut swings: MessageReader<Swing>, mut chargers: Query<&mut ChargeAttack>) {
    for swing in swings.read() {
        if let Ok(mut charge) = chargers.get_mut(swing.attacker)
            && charge.remaining <= 0.0
        {
            charge.remaining = charge.cooldown;
        }
    }
}

fn extend_spears(
    balance: Res<Balance>,
    mut swings: MessageReader<Swing>,
    spears: Query<(&Team, &LongSpear)>,
    targets: Query<(Entity, &Team, &Transform), (With<Unit>, With<Health>)>,
    mut strikes: MessageWriter<Strike>,
) {
    let mut hits = Vec::new();
    for swing in swings.read() {
        let Ok((team, spear)) = spears.get(swing.attacker) else {
            continue;
        };
        let reach = balance.combat(swing.kind).range;
        let half_width = balance.lancer_sweep_half_width;
        let beyond = targets
            .iter()
            .filter(|(entity, other, _)| *entity != swing.target && are_enemies(*team, **other))
            .map(|(entity, _, t)| (entity, t.translation.truncate()))
            .filter(|(_, pos)| !in_sweep(swing.from, swing.to, reach, half_width, *pos));
        let victims = sweep_victims(swing.from, swing.to, spear.reach, half_width, beyond);
        hits.extend(victims.into_iter().map(|victim| Strike {
            attacker: swing.attacker,
            target: victim,
            damage: swing.damage,
        }));
    }
    strikes.write_batch(hits);
}

type Victims<'w, 's> =
    Query<'w, 's, (Entity, &'static Team, &'static Transform, Defenses), With<Unit>>;

fn living_enemies(victims: &Victims, team: Team, except: Entity) -> Vec<(Entity, Vec2)> {
    victims
        .iter()
        .filter(|(entity, other, _, defenses)| {
            *entity != except && are_enemies(team, **other) && !defenses.health.is_dead()
        })
        .map(|(entity, _, t, ..)| (entity, t.translation.truncate()))
        .collect()
}

fn wound(
    commands: &mut Commands,
    victims: &mut Victims,
    attackers: &Attackers,
    attacker: Entity,
    hits: &[(Entity, f32)],
    ledger: &mut HitLedger,
) {
    for &(victim, damage) in hits {
        if let Ok((.., mut defenses)) = victims.get_mut(victim) {
            defenses.suffer(victim, attackers.strike(attacker, damage), ledger);
            commands.entity(victim).insert(LastAttacker(attacker));
        }
    }
}

pub fn living_health_share(health: Health) -> Option<f32> {
    (!health.is_dead()).then(|| health.fraction())
}

fn target_pos(victims: &Victims, target: Entity) -> Option<Vec2> {
    victims
        .get(target)
        .ok()
        .map(|(_, _, t, ..)| t.translation.truncate())
}

fn burn_around_hits(
    mut commands: Commands,
    balance: Res<Balance>,
    mut strikes: MessageReader<Strike>,
    shooters: Query<(&Team, &SplashShots, Has<Inferno>)>,
    attackers: Attackers,
    mut victims: Victims,
    mut ledger: HitLedger,
) {
    for strike in strikes.read() {
        let Ok((team, splash, endless)) = shooters.get(strike.attacker) else {
            continue;
        };
        let Some(center) = target_pos(&victims, strike.target) else {
            continue;
        };
        let around = living_enemies(&victims, *team, strike.target);
        let hits: Vec<(Entity, f32)> = splash_victims(center, splash.radius, around)
            .into_iter()
            .map(|victim| (victim, strike.damage * splash.fraction))
            .collect();
        let mark = match endless {
            true => Burning::ENDLESS,
            false => balance.burning.mark(),
        };
        for victim in hits
            .iter()
            .map(|(victim, _)| *victim)
            .chain([strike.target])
        {
            kindle(&mut commands.entity(victim), mark);
        }
        wound(
            &mut commands,
            &mut victims,
            &attackers,
            strike.attacker,
            &hits,
            &mut ledger,
        );
    }
}

type PiercingShooter<'a> = (
    &'a Team,
    &'a Transform,
    &'a PiercingShots,
    Option<&'a HeavyTip>,
    Option<&'a Ricochet>,
    Option<&'a SquadMember>,
);

fn along_the_shot(
    hit: Vec2,
    heading: Vec2,
    pierce: &PiercingShots,
    behind: Vec<(Entity, Vec2)>,
) -> Vec<(Entity, Vec2)> {
    let mut crossed: Vec<(Entity, Vec2)> = behind
        .into_iter()
        .filter(|(_, pos)| in_sweep(hit, hit + heading, pierce.reach, pierce.half_width, *pos))
        .collect();
    crossed.sort_by(|a, b| {
        let along = |pos: Vec2| (pos - hit).dot(heading);
        along(a.1).total_cmp(&along(b.1)).then(a.0.cmp(&b.0))
    });
    crossed
}

fn pierce_behind_hits(
    mut commands: Commands,
    balance: Res<Balance>,
    mut strikes: MessageReader<Strike>,
    shooters: Query<PiercingShooter>,
    attackers: Attackers,
    mut victims: Victims,
    mut ledger: HitLedger,
    mut pierced: MessageWriter<Pierced>,
    mut queue: ResMut<DeathTriggerQueue>,
) {
    for strike in strikes.read() {
        let Ok((team, shooter, pierce, tip, ricochet, member)) = shooters.get(strike.attacker)
        else {
            continue;
        };
        let Some(hit) = target_pos(&victims, strike.target) else {
            continue;
        };
        let heading = (hit - shooter.translation.truncate()).normalize_or(Vec2::X);
        pierced.write(Pierced {
            shooter: strike.attacker,
            at: hit,
            heading,
            reach: pierce.reach,
        });
        let behind = living_enemies(&victims, *team, strike.target);
        let crossed = along_the_shot(hit, heading, pierce, behind);
        let through = strike.damage * pierce.fraction;
        let hits: Vec<(Entity, f32)> = (1..)
            .zip(&crossed)
            .map(|(crossed_before, (victim, _))| {
                (*victim, tip_damage(through, crossed_before, tip))
            })
            .collect();
        wound(
            &mut commands,
            &mut victims,
            &attackers,
            strike.attacker,
            &hits,
            &mut ledger,
        );
        if let Some(ricochet) = ricochet {
            let (last, at) = crossed.last().copied().unwrap_or((strike.target, hit));
            let arrow = RicochetArrow {
                shooter: strike.attacker,
                last,
                damage: through,
                reach: ricochet.reach,
                bounces: ricochet.bounces,
                credit: kill_credit(Blow::Troop(member.map(|member| member.lot))),
                source: attackers.source(strike.attacker),
            };
            queue.push(DeathTrigger::Ricochet { at, arrow }, &balance.limits);
        }
    }
}

type Patient<'a> = (
    Entity,
    &'a Team,
    &'a Transform,
    &'a mut Health,
    &'a mut Shield,
    Option<&'a Watched>,
);

fn spread_heals(
    mut commands: Commands,
    balance: Res<Balance>,
    mut heals: MessageReader<Healed>,
    healers: Query<(&Team, &AreaHeal, Option<&Vigil>, Option<&TroopRank>)>,
    healing: Res<TroopHealing>,
    mut patients: Query<Patient, With<Unit>>,
) {
    for heal in heals.read() {
        let Ok((team, area, vigil, rank)) = healers.get(heal.healer) else {
            continue;
        };
        let healing = healing.of(*team);
        let amount = balance.monk_heal * area.fraction * rank_healing(rank);
        for (entity, other, transform, mut health, mut shield, watched) in &mut patients {
            let near = in_range(heal.to, transform.translation.truncate(), area.radius);
            let healed = entity == heal.target || healing.reaches(*health, *shield);
            if other != team || !near || health.is_dead() {
                continue;
            }
            if entity != heal.target {
                healing.mend(&mut health, &mut shield, amount);
            }
            if let Some(vigil) = vigil.filter(|_| healed) {
                commands.entity(entity).insert(vigil.over(watched));
            }
        }
    }
}

fn bane_hits(
    mut strikes: MessageReader<Strike>,
    banes: Query<&RoleBane>,
    attackers: Attackers,
    mut targets: Query<(&Role, Defenses)>,
    mut ledger: HitLedger,
) {
    for strike in strikes.read() {
        let Ok(bane) = banes.get(strike.attacker) else {
            continue;
        };
        if let Ok((role, mut defenses)) = targets.get_mut(strike.target) {
            let extra = bane_damage(strike.damage, *bane, *role);
            let hit = Hit::piercing(extra, attackers.origin(strike.attacker));
            defenses.suffer(strike.target, hit, &mut ledger);
        }
    }
}

fn pay_kill_bonus(
    mut gold: KillGold,
    mut kills: MessageReader<EnemyKilled>,
    enemies: Query<Option<&WaveTraits>, With<WaveEnemy>>,
    hunters: Query<&KillBonus>,
) {
    for kill in kills.read() {
        let Ok(traits) = enemies.get(kill.enemy) else {
            continue;
        };
        let Some(Ok(KillBonus(bonus))) = kill.attacker.map(|hunter| hunters.get(hunter)) else {
            continue;
        };
        gold.pay(kill, *bonus, traits, KILL_BONUS_TEXT_LIFT);
    }
}

const KILL_BONUS_TEXT_LIFT: f32 = 48.0;

fn queue_reliquary_heals(
    balance: Res<Balance>,
    decrees: Res<Decrees>,
    healing: Res<TroopHealing>,
    mut queue: ResMut<DeathTriggerQueue>,
    monks: Query<(&Health, &Transform, &Reliquary, Option<&TroopRank>)>,
) {
    if healing.monks_halted {
        return;
    }
    for (health, transform, reliquary, rank) in &monks {
        if !health.is_dead() {
            continue;
        }
        let at = transform.translation.truncate();
        let ranked = Reliquary {
            heal: reliquary.heal * rank_healing(rank),
            ..*reliquary
        };
        let trigger = reliquary_trigger(at, ranked, &decrees, &balance.decrees);
        queue.push(trigger, &balance.limits);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::influence::UpgradeBoost;
    use crate::board::levels::ChooseSpecialization;
    use crate::board::{Construction, ConstructionKind, Lot, lot_center};
    use crate::cards::decrees::Decree;
    use crate::core::grid::world_to_tile;
    use crate::core::sim::Sim;
    use crate::units::UnitKind;

    fn still_sim() -> Sim {
        Sim::with_balance(|b| {
            for kind in [
                UnitKind::Warrior,
                UnitKind::Lancer,
                UnitKind::Archer,
                UnitKind::Monk,
            ] {
                b.unit_mut(kind).speed = 0.0;
            }
        })
    }

    fn enlist(sim: &mut Sim, unit: Entity, specialization: Option<Specialization>) {
        let balance = sim.resource::<Balance>();
        let rank = TroopRank::default();
        let mut commands = sim.world_mut().commands();
        let mut troop = commands.entity(unit);
        troop.insert((rank, DamageScale(rank.damage)));
        if let Some(specialization) = specialization {
            equip_specialization(&mut troop, specialization, &balance);
        }
        sim.world_mut().flush();
    }

    fn lost(sim: &Sim, unit: Entity) -> f32 {
        let health = sim.get::<Health>(unit);
        health.max - health.current
    }

    fn first_hit(sim: &mut Sim, victim: Entity) -> f32 {
        assert!(sim.run_until(5.0, |sim| lost(sim, victim) > 0.0));
        lost(sim, victim)
    }

    fn target_tile(kind: UnitKind) -> IVec2 {
        match kind {
            UnitKind::Archer => IVec2::new(14, 10),
            _ => IVec2::new(11, 10),
        }
    }

    fn bystander_hurt(kind: UnitKind, beside: IVec2, choice: Option<Specialization>) -> bool {
        let mut sim = still_sim();
        let shooter = sim.spawn_player(kind, IVec2::new(10, 10));
        enlist(&mut sim, shooter, choice);
        sim.spawn_enemy(UnitKind::Warrior, target_tile(kind));
        let bystander = sim.spawn_enemy(UnitKind::Warrior, beside);
        sim.run_secs(3.0);
        lost(&sim, bystander) > 0.0
    }

    #[test]
    fn berserk_hits_harder_when_wounded_and_charge_spikes_only_when_ready() {
        assert_eq!(berserk_factor(1.0, 1.0), 1.0);
        assert_eq!(berserk_factor(1.0, 0.25), 1.75);
        assert_eq!(berserk_factor(1.0, -3.0), 2.0);
        let mut charge = ChargeAttack {
            factor: 3.0,
            cooldown: 6.0,
            remaining: 0.0,
        };
        assert_eq!(charge_factor(Some(&charge)), 3.0);
        charge.remaining = 1.0;
        assert_eq!(charge_factor(Some(&charge)), 1.0);
        assert_eq!(charge_factor(None), 1.0);
    }

    #[test]
    fn blessing_needs_an_allied_monk_in_radius() {
        let blessing = Blessing {
            radius: 100.0,
            bonus: 0.3,
        };
        let monks = [(Team::Player, Vec2::ZERO, blessing)];
        assert!((blessing_factor(Vec2::new(50.0, 0.0), Team::Player, &monks) - 1.3).abs() < 1e-6);
        assert_eq!(
            blessing_factor(Vec2::new(150.0, 0.0), Team::Player, &monks),
            1.0
        );
        assert_eq!(blessing_factor(Vec2::ZERO, Team::Enemy, &monks), 1.0);
    }

    #[test]
    fn bane_adds_the_extra_share_only_against_its_role() {
        let bane = RoleBane {
            runners: 1.0,
            besiegers: 2.0,
        };
        assert_eq!(bane_damage(10.0, bane, Role::Besieger), 10.0);
        assert_eq!(bane_damage(10.0, bane, Role::Common), 0.0);
    }

    #[test]
    fn reliquary_repeats_the_martyrs_or_heals_a_little_without_them() {
        let balance = DecreeBalance::default();
        let reliquary = Reliquary {
            heal: 20.0,
            radius: 50.0,
        };
        assert_eq!(
            reliquary_trigger(Vec2::ZERO, reliquary, &Decrees::default(), &balance),
            DeathTrigger::MartyrHeal {
                at: Vec2::ZERO,
                amount: 20.0,
                radius: 50.0,
            }
        );
        let martyrs = Decrees::with(&[Decree::Martyrs]);
        assert_eq!(
            reliquary_trigger(Vec2::ZERO, reliquary, &martyrs, &balance),
            DeathTrigger::MartyrHeal {
                at: Vec2::ZERO,
                amount: balance.martyr_heal,
                radius: balance.martyr_radius,
            }
        );
    }

    #[test]
    fn shieldbearers_block_a_share_of_each_hit() {
        let block = DamageBlock(0.4);
        assert_eq!(unblocked(20.0, Some(&block)), 12.0);
        assert_eq!(unblocked(20.0, None), 20.0);
        assert_eq!(unblocked(20.0, Some(&DamageBlock(1.5))), 0.0);
    }

    #[test]
    fn archery_fire_arrows_burn_the_enemy_beside_the_target() {
        let beside = IVec2::new(14, 11);
        assert!(!bystander_hurt(UnitKind::Archer, beside, None));
        assert!(!bystander_hurt(
            UnitKind::Archer,
            beside,
            Some(Specialization::PiercingArrows)
        ));
        assert!(bystander_hurt(
            UnitKind::Archer,
            beside,
            Some(Specialization::FireArrows)
        ));
    }

    #[test]
    fn archery_piercing_arrows_hit_the_enemy_behind_the_target() {
        let behind = IVec2::new(16, 10);
        assert!(!bystander_hurt(UnitKind::Archer, behind, None));
        assert!(!bystander_hurt(
            UnitKind::Archer,
            behind,
            Some(Specialization::FireArrows)
        ));
        assert!(bystander_hurt(
            UnitKind::Archer,
            behind,
            Some(Specialization::PiercingArrows)
        ));
    }

    #[test]
    fn lancery_long_spears_reach_the_second_rank() {
        let second_rank = IVec2::new(13, 10);
        assert!(!bystander_hurt(UnitKind::Lancer, second_rank, None));
        assert!(!bystander_hurt(
            UnitKind::Lancer,
            second_rank,
            Some(Specialization::Charge)
        ));
        assert!(bystander_hurt(
            UnitKind::Lancer,
            second_rank,
            Some(Specialization::LongSpears)
        ));
    }

    fn opening_and_next_hit(kind: UnitKind, choice: Option<Specialization>) -> (f32, f32) {
        let mut sim = still_sim();
        let fighter = sim.spawn_player(kind, IVec2::new(10, 10));
        enlist(&mut sim, fighter, choice);
        let enemy = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(11, 10));
        sim.edit::<Health>(enemy, |h| *h = Health::full(1000.0));
        let opening = first_hit(&mut sim, enemy);
        assert!(sim.run_until(5.0, |sim| lost(sim, enemy) > opening));
        (opening, lost(&sim, enemy) - opening)
    }

    #[test]
    fn lancery_charge_triples_the_opening_blow() {
        let (plain, plain_next) = opening_and_next_hit(UnitKind::Lancer, None);
        let (charged, charged_next) =
            opening_and_next_hit(UnitKind::Lancer, Some(Specialization::Charge));
        let balance = Balance::default();
        assert!((plain - balance.lancer_combat.damage).abs() < 1e-3);
        assert!((charged - 3.0 * plain).abs() < 1e-3);
        assert!((charged_next - plain_next).abs() < 1e-3);
    }

    fn damage_taken(choice: Option<Specialization>, starting_health: f32) -> (f32, f32) {
        let mut sim = still_sim();
        let warrior = sim.spawn_player(UnitKind::Warrior, IVec2::new(10, 10));
        enlist(&mut sim, warrior, choice);
        sim.edit::<Health>(warrior, |h| *h = Health::full(1000.0));
        sim.edit::<Health>(warrior, |h| h.current = starting_health);
        let enemy = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(11, 10));
        sim.edit::<Health>(enemy, |h| *h = Health::full(1000.0));
        let dealt = first_hit(&mut sim, enemy);
        sim.run_secs(3.0);
        (dealt, 1000.0 - sim.get::<Health>(warrior).current)
    }

    #[test]
    fn barracks_shieldbearers_block_damage_and_berserkers_hit_harder_when_hurt() {
        let (plain_dealt, plain_taken) = damage_taken(None, 1000.0);
        let (_, shield_taken) = damage_taken(Some(Specialization::Shieldbearers), 1000.0);
        assert!(plain_taken > 0.0);
        assert!((shield_taken - plain_taken * 0.6).abs() < 1e-2);
        let (healthy_rage, _) = damage_taken(Some(Specialization::Berserkers), 1000.0);
        let (hurt_rage, _) = damage_taken(Some(Specialization::Berserkers), 250.0);
        assert!((healthy_rage - plain_dealt).abs() < 1e-3);
        assert!((hurt_rage - plain_dealt * 1.75).abs() < 0.1);
    }

    fn healed_patients(choice: Option<Specialization>) -> usize {
        let mut sim = still_sim();
        let monk = sim.spawn_player(UnitKind::Monk, IVec2::new(10, 10));
        enlist(&mut sim, monk, choice);
        let patients = [IVec2::new(11, 10), IVec2::new(11, 11)]
            .map(|tile| sim.spawn_player(UnitKind::Warrior, tile));
        for patient in patients {
            sim.edit::<Health>(patient, |h| h.current = 10.0);
        }
        sim.run_secs(0.5);
        patients
            .iter()
            .filter(|p| sim.get::<Health>(**p).current > 10.0)
            .count()
    }

    #[test]
    fn monastery_area_heal_mends_everyone_around_the_patient() {
        assert_eq!(healed_patients(None), 1);
        assert_eq!(healed_patients(Some(Specialization::Blessing)), 1);
        assert_eq!(healed_patients(Some(Specialization::AreaHeal)), 2);
    }

    fn blessed_hit(choice: Option<Specialization>) -> f32 {
        let mut sim = still_sim();
        let monk = sim.spawn_player(UnitKind::Monk, IVec2::new(9, 10));
        enlist(&mut sim, monk, choice);
        let warrior = sim.spawn_player(UnitKind::Warrior, IVec2::new(10, 10));
        enlist(&mut sim, warrior, None);
        let enemy = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(11, 10));
        first_hit(&mut sim, enemy)
    }

    #[test]
    fn monastery_blessing_makes_nearby_allies_hit_harder() {
        let plain = blessed_hit(None);
        assert!((blessed_hit(Some(Specialization::AreaHeal)) - plain).abs() < 1e-3);
        assert!((blessed_hit(Some(Specialization::Blessing)) - plain * 1.3).abs() < 1e-3);
    }

    fn tower_sim(construction: Construction) -> (Sim, IVec2) {
        let mut sim = still_sim();
        let lot = Lot::new(2, 1);
        sim.world_mut()
            .resource_mut::<Board>()
            .place(lot, construction);
        sim.step();
        let size = sim.resource::<Board>().size();
        let base = world_to_tile(lot_center(size, lot)) + IVec2::new(4, 0);
        (sim, base)
    }

    fn tower_splashes(construction: Construction) -> bool {
        let (mut sim, base) = tower_sim(construction);
        sim.spawn_enemy(UnitKind::Warrior, base);
        let beside = sim.spawn_enemy(UnitKind::Warrior, base + IVec2::new(0, 1));
        sim.edit::<Health>(beside, |h| *h = Health::full(1000.0));
        sim.run_secs(3.0);
        lost(&sim, beside) > 0.0
    }

    fn tower_damage_in(construction: Construction, secs: f32) -> f32 {
        let (mut sim, base) = tower_sim(construction);
        let enemy = sim.spawn_enemy(UnitKind::Warrior, base);
        sim.edit::<Health>(enemy, |h| *h = Health::full(10_000.0));
        sim.run_secs(secs);
        lost(&sim, enemy)
    }

    #[test]
    fn tower_incendiary_burns_around_and_rapid_fire_shoots_twice_as_often() {
        let tower = ConstructionKind::Tower;
        let plain = Construction::at_level(tower, 3);
        let fire = Construction::specialized(tower, Specialization::Incendiary);
        let rapid = Construction::specialized(tower, Specialization::RapidFire);
        assert!(!tower_splashes(plain));
        assert!(!tower_splashes(rapid));
        assert!(tower_splashes(fire));
        let normal = tower_damage_in(plain, 4.5);
        let fast = tower_damage_in(rapid, 4.5);
        assert!(fast >= normal * 1.6, "{fast} vs {normal}");
    }

    #[test]
    fn tower_level_raises_its_arrow_damage() {
        let tower = ConstructionKind::Tower;
        let first = tower_damage_in(Construction::new(tower), 0.6);
        let third = tower_damage_in(Construction::at_level(tower, 3), 0.6);
        let balance = Balance::default();
        assert!((first - balance.tower_attack.damage).abs() < 1e-3);
        let factor = tower_damage_factor(3, &balance.constructions);
        assert!((third - balance.tower_attack.damage * factor).abs() < 1e-3);
    }

    #[test]
    fn squads_from_specialized_level_three_buildings_carry_their_traits() {
        let mut sim = Sim::new_run();
        sim.step();
        let center = sim.resource::<Board>().center();
        let archery = Lot::new(0, 0);
        {
            let mut board = sim.world_mut().resource_mut::<Board>();
            board.place(
                center,
                Construction::at_level(ConstructionKind::Barracks, MAX),
            );
            board.place(
                archery,
                Construction::at_level(ConstructionKind::Archery, 2),
            );
        }
        sim.world_mut().write_message(ChooseSpecialization {
            lot: center,
            specialization: Specialization::Shieldbearers,
        });
        sim.step();
        sim.world_mut().write_message(crate::rounds::StartBattle);
        sim.step();
        sim.step();
        sim.step();
        let balance = sim.resource::<Balance>();
        let troops: Vec<(SquadMember, Health, TroopRank, bool)> = sim
            .world_mut()
            .query::<(&SquadMember, &Health, &TroopRank, Has<DamageBlock>)>()
            .iter(sim.world())
            .map(|(m, h, r, b)| (*m, *h, *r, b))
            .collect();
        assert!(!troops.is_empty());
        for (member, health, rank, shielded) in troops {
            let level = if member.lot == center { MAX } else { 2 };
            assert_eq!(rank, troop_rank(level, &balance.constructions));
            assert_eq!(shielded, member.lot == center);
            let (kind, lineage) = if member.lot == center {
                (UnitKind::Warrior, 1.0 + balance.lineages.iron_melee_health)
            } else {
                (UnitKind::Archer, 1.0)
            };
            let expected = balance.combat(kind).max_health * rank.health * lineage;
            assert!((health.max - expected).abs() < 1e-3);
        }
    }

    #[derive(Clone, Copy)]
    enum Guarding {
        Plain,
        RoyalGuard,
        ShieldWall,
    }

    fn health_lost_to(attacker: UnitKind, guarding: Guarding) -> f32 {
        let mut sim = still_sim();
        let warrior = sim.spawn_player(UnitKind::Warrior, IVec2::new(10, 10));
        match guarding {
            Guarding::Plain => enlist(&mut sim, warrior, None),
            Guarding::RoyalGuard => enlist(&mut sim, warrior, Some(Specialization::RoyalGuard)),
            Guarding::ShieldWall => {
                enlist(&mut sim, warrior, None);
                let reduction = sim
                    .resource::<Balance>()
                    .board
                    .refinements
                    .shield_wall_arrow_reduction;
                sim.world_mut()
                    .entity_mut(warrior)
                    .insert(ArrowGuard(reduction));
            }
        }
        sim.edit::<Health>(warrior, |h| *h = Health::full(1000.0));
        let enemy = sim.spawn_enemy(attacker, target_tile(attacker));
        sim.edit::<Health>(enemy, |h| *h = Health::full(1000.0));
        sim.run_secs(4.0);
        1000.0 - sim.get::<Health>(warrior).current
    }

    #[test]
    fn barracks_royal_guard_takes_35_percent_less_damage_from_any_blow() {
        for attacker in [UnitKind::Warrior, UnitKind::Archer] {
            let plain = health_lost_to(attacker, Guarding::Plain);
            let guarded = health_lost_to(attacker, Guarding::RoyalGuard);
            assert!(plain > 0.0);
            assert!(
                (guarded - plain * 0.65).abs() < 1e-2,
                "{attacker:?}: {guarded} vs {plain}"
            );
        }
    }

    #[test]
    fn shield_wall_halves_arrows_and_ignores_melee_blows() {
        let plain_arrows = health_lost_to(UnitKind::Archer, Guarding::Plain);
        let walled_arrows = health_lost_to(UnitKind::Archer, Guarding::ShieldWall);
        assert!(plain_arrows > 0.0);
        assert!((walled_arrows - plain_arrows * 0.5).abs() < 1e-2);
        let plain_blows = health_lost_to(UnitKind::Warrior, Guarding::Plain);
        let walled_blows = health_lost_to(UnitKind::Warrior, Guarding::ShieldWall);
        assert!(plain_blows > 0.0);
        assert_eq!(walled_blows, plain_blows);
    }

    fn runner_dies_to_lancer(choice: Option<Specialization>) -> bool {
        let mut sim = Sim::new();
        let castle = sim.spawn_castle();
        let lancer = sim.spawn_player(UnitKind::Lancer, IVec2::new(22, 10));
        enlist(&mut sim, lancer, choice);
        sim.run_secs(2.0);
        let runner = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(33, 4));
        let damage = sim.resource::<Balance>().lancer_combat.damage;
        sim.world_mut()
            .entity_mut(runner)
            .insert((Role::Runner, Health::full(damage * 5.5)));
        sim.run_until(25.0, |sim| {
            !sim.is_alive(runner) || sim.get::<Health>(castle).is_wounded()
        });
        !sim.is_alive(runner)
    }

    #[test]
    fn lancery_hunters_chase_and_kill_a_runner_before_it_reaches_the_castle() {
        assert!(!runner_dies_to_lancer(None));
        assert!(!runner_dies_to_lancer(Some(Specialization::Charge)));
        assert!(runner_dies_to_lancer(Some(Specialization::Hunters)));
    }

    fn gold_for_an_archer_kill(choice: Option<Specialization>) -> u32 {
        let mut sim = still_sim();
        let archer = sim.spawn_player(UnitKind::Archer, IVec2::new(10, 10));
        enlist(&mut sim, archer, choice);
        let balance = sim.resource::<Balance>();
        let grid = sim.resource::<crate::core::grid::Grid>();
        let mut commands = sim.world_mut().commands();
        let spawned = crate::rounds::spawn_wave_enemies(
            &mut commands,
            &grid,
            &balance,
            crate::units::Faction::Red,
            crate::rounds::traits::WaveTraits::NONE,
            1,
            &[crate::rounds::waves::EnemySpec::regular(UnitKind::Warrior)],
        );
        sim.world_mut().flush();
        let enemy = spawned.enemies[0].0;
        sim.world_mut().entity_mut(enemy).insert((
            Transform::from_translation(
                crate::core::grid::tile_center(IVec2::new(14, 10)).extend(0.0),
            ),
            Health::full(1.0),
        ));
        let before = sim.resource::<crate::economy::Treasury>().gold;
        assert!(sim.run_until(5.0, |sim| !sim.is_alive(enemy)));
        sim.resource::<crate::economy::Treasury>().gold - before
    }

    #[test]
    fn archery_hunting_arrows_earn_more_gold_per_kill() {
        let plain = gold_for_an_archer_kill(None);
        let fire = gold_for_an_archer_kill(Some(Specialization::FireArrows));
        let hunting = gold_for_an_archer_kill(Some(Specialization::HuntingArrows));
        let extra = Balance::default()
            .constructions
            .specializations
            .hunting_arrows_gold;
        assert!(plain > 0);
        assert_eq!(fire, plain);
        assert_eq!(hunting, plain + extra);
    }

    fn healed_by_a_dying_monk(choice: Option<Specialization>, decrees: &[Decree]) -> f32 {
        healed_by_a_falling_monk(choice, decrees, 0)
    }

    fn healed_by_a_falling_monk(
        choice: Option<Specialization>,
        decrees: &[Decree],
        revives: u32,
    ) -> f32 {
        let mut sim = Sim::with_balance(|b| {
            b.monk_heal = 0.0;
            b.unit_mut(UnitKind::Monk).speed = 0.0;
            b.unit_mut(UnitKind::Warrior).speed = 0.0;
        });
        sim.world_mut().insert_resource(Decrees::with(decrees));
        let monk = sim.spawn_player(UnitKind::Monk, IVec2::new(10, 10));
        enlist(&mut sim, monk, choice);
        sim.world_mut().entity_mut(monk).insert((
            SquadMember {
                lot: Lot::new(0, 0),
            },
            UpgradeBoost {
                revives,
                ..default()
            },
        ));
        let ally = sim.spawn_player(UnitKind::Warrior, IVec2::new(11, 10));
        sim.world_mut().entity_mut(ally).insert(DamageScale(0.0));
        sim.edit::<Health>(ally, |h| *h = Health::full(1000.0));
        sim.edit::<Health>(ally, |h| h.current = 100.0);
        sim.edit::<Health>(monk, |h| h.current = 0.0);
        sim.run_secs(0.2);
        sim.get::<Health>(ally).current - 100.0
    }

    #[test]
    fn monastery_reliquary_heals_around_a_dying_monk_and_doubles_the_martyrs() {
        let balance = Balance::default();
        let martyr = balance.decrees.martyr_heal;
        let relic = balance.constructions.specializations.reliquary_heal;
        let reliquary = Some(Specialization::Reliquary);
        assert_eq!(healed_by_a_dying_monk(None, &[]), 0.0);
        assert!((healed_by_a_dying_monk(reliquary, &[]) - relic).abs() < 1e-3);
        let martyrs = [Decree::Martyrs];
        assert!((healed_by_a_dying_monk(None, &martyrs) - martyr).abs() < 1e-3);
        assert!((healed_by_a_dying_monk(reliquary, &martyrs) - 2.0 * martyr).abs() < 1e-3);
    }

    #[test]
    fn reliquary_stays_quiet_when_the_monk_comes_back_from_the_graveyard() {
        let reliquary = Some(Specialization::Reliquary);
        assert_eq!(healed_by_a_falling_monk(reliquary, &[], 1), 0.0);
        assert_eq!(
            healed_by_a_falling_monk(reliquary, &[Decree::Martyrs], 1),
            0.0
        );
    }

    fn tower_damage_on(construction: Construction, role: Role, secs: f32) -> f32 {
        let (mut sim, base) = tower_sim(construction);
        let enemy = sim.spawn_enemy(UnitKind::Warrior, base);
        sim.world_mut().entity_mut(enemy).insert(role);
        sim.edit::<Health>(enemy, |h| *h = Health::full(10_000.0));
        sim.run_secs(secs);
        lost(&sim, enemy)
    }

    #[test]
    fn watchtower_deals_double_damage_to_besiegers() {
        let tower = ConstructionKind::Tower;
        let plain = Construction::at_level(tower, 3);
        let watch = Construction::specialized(tower, Specialization::Watchtower);
        let common = tower_damage_on(plain, Role::Common, 2.0);
        assert!(common > 0.0);
        assert!((tower_damage_on(watch, Role::Common, 2.0) - common).abs() < 1e-3);
        let besieged = tower_damage_on(plain, Role::Besieger, 2.0);
        let watched = tower_damage_on(watch, Role::Besieger, 2.0);
        assert!(
            (watched - 2.0 * besieged).abs() < 1e-3,
            "{watched} vs {besieged}"
        );
    }

    const MAX: u8 = crate::board::MAX_CARD_LEVEL;

    fn shield_of(sim: &Sim, unit: Entity) -> f32 {
        sim.get::<crate::units::shield::Shield>(unit).amount
    }

    #[test]
    fn with_the_aegis_the_area_heal_shields_the_full_troop_beside_the_patient() {
        let mut sim = still_sim();
        sim.world_mut()
            .insert_resource(Decrees::with(&[Decree::Aegis]));
        let monk = sim.spawn_player(UnitKind::Monk, IVec2::new(10, 10));
        enlist(&mut sim, monk, Some(Specialization::AreaHeal));
        let patient = sim.spawn_player(UnitKind::Warrior, IVec2::new(11, 10));
        let beside = sim.spawn_player(UnitKind::Warrior, IVec2::new(11, 11));
        for troop in [patient, beside] {
            sim.edit::<Health>(troop, |h| *h = Health::full(1000.0));
        }
        sim.edit::<Health>(patient, |h| h.current = 10.0);
        sim.run_secs(0.5);
        assert!(sim.get::<Health>(patient).current > 10.0);
        assert!(shield_of(&sim, beside) > 0.0);
        assert_eq!(shield_of(&sim, patient), 0.0);
    }

    #[test]
    fn with_the_aegis_the_reliquary_shields_the_full_troops_around_the_dying_monk() {
        let mut sim = still_sim();
        sim.world_mut()
            .insert_resource(Decrees::with(&[Decree::Aegis]));
        let monk = sim.spawn_player(UnitKind::Monk, IVec2::new(10, 10));
        enlist(&mut sim, monk, Some(Specialization::Reliquary));
        let ally = sim.spawn_player(UnitKind::Warrior, IVec2::new(11, 10));
        sim.edit::<Health>(ally, |h| *h = Health::full(1000.0));
        sim.step();
        sim.edit::<Health>(monk, |h| h.current = 0.0);
        sim.run_secs(0.2);
        assert!(shield_of(&sim, ally) > 0.0);
    }

    fn healed_by_a_monk_at(level: u8, specialization: Option<Specialization>) -> f32 {
        let mut sim = still_sim();
        let monk = sim.spawn_player(UnitKind::Monk, IVec2::new(10, 10));
        enlist(&mut sim, monk, specialization);
        let rank = troop_rank(level, &sim.resource::<Balance>().constructions);
        sim.edit::<TroopRank>(monk, |r| *r = rank);
        let patient = sim.spawn_player(UnitKind::Warrior, IVec2::new(11, 10));
        sim.edit::<Health>(patient, |h| {
            *h = Health::full(1000.0);
            h.current = 100.0;
        });
        if specialization == Some(Specialization::Reliquary) {
            sim.edit::<Health>(monk, |h| h.current = 0.0);
        }
        assert!(sim.run_until(2.0, |sim| sim.get::<Health>(patient).current > 100.0));
        sim.get::<Health>(patient).current - 100.0
    }

    #[test]
    fn a_paid_level_strengthens_the_monks_heal_and_the_reliquary() {
        for specialization in [None, Some(Specialization::Reliquary)] {
            let third = healed_by_a_monk_at(3, specialization);
            let fourth = healed_by_a_monk_at(4, specialization);
            assert!((fourth / third - 1.25).abs() < 1e-3, "{specialization:?}");
        }
    }

    fn blocked_blows(decrees: &[Decree], profane: bool) -> (f32, f32) {
        let mut sim = still_sim();
        sim.world_mut().insert_resource(Decrees::with(decrees));
        let warrior = sim.spawn_player(UnitKind::Warrior, IVec2::new(10, 10));
        enlist(&mut sim, warrior, Some(Specialization::Shieldbearers));
        sim.edit::<Health>(warrior, |h| *h = Health::full(1000.0));
        let enemy = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(11, 10));
        sim.edit::<Health>(enemy, |h| *h = Health::full(1000.0));
        if profane {
            sim.world_mut()
                .entity_mut(enemy)
                .insert(WaveTraits::one(crate::rounds::traits::WaveTrait::Profane));
        }
        let mut shield: f32 = 0.0;
        sim.run_until(3.0, |sim| {
            shield = shield.max(shield_of(sim, warrior));
            false
        });
        (lost(&sim, warrior), shield)
    }

    #[test]
    fn the_shieldbearers_block_is_not_healing_it_makes_no_shield_and_ignores_the_profane() {
        let (plain, _) = blocked_blows(&[], false);
        let (with_aegis, shield) = blocked_blows(&[Decree::Aegis], false);
        let (profaned, _) = blocked_blows(&[], true);
        assert!(plain > 0.0);
        assert_eq!(shield, 0.0);
        assert_eq!(with_aegis, plain);
        assert_eq!(profaned, plain);
    }

    #[test]
    fn a_specialized_tower_rebuilt_in_consecutive_steps_is_equipped() {
        let mut sim = Sim::at_council();
        sim.begin_run();
        for level in 3..9 {
            let tower = Construction {
                level,
                ..Construction::specialized(ConstructionKind::Tower, Specialization::RapidFire)
            };
            sim.world_mut()
                .resource_mut::<Board>()
                .place(Lot::new(0, 0), tower);
            sim.step();
        }
        sim.step();
        assert_eq!(sim.count::<TowerRank>(), 1);
        assert_eq!(sim.count::<RapidFire>(), 1);
    }
}
