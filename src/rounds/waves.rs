use crate::core::rng::GameRng;
use crate::rounds::bosses::{Boss, BossBalance};
use crate::rounds::calendar::CalendarRound;
use crate::rounds::traits::{PermanentTraits, WaveTraits};
use crate::units::role::Role;
use crate::units::{Faction, UnitKind};

pub const ENEMY_KINDS: [UnitKind; 4] = [
    UnitKind::Warrior,
    UnitKind::Archer,
    UnitKind::Lancer,
    UnitKind::Monk,
];

const BUDGET_EPSILON: f32 = 1e-4;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EnemyKindStats {
    pub points: f32,
    pub unlock_round: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KindWeights {
    pub warrior: f32,
    pub archer: f32,
    pub lancer: f32,
    pub monk: f32,
}

impl KindWeights {
    pub fn get(&self, kind: UnitKind) -> f32 {
        match kind {
            UnitKind::Warrior => self.warrior,
            UnitKind::Archer => self.archer,
            UnitKind::Lancer => self.lancer,
            UnitKind::Monk => self.monk,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoleShares {
    pub besieger: f32,
    pub runner: f32,
}

impl RoleShares {
    pub const COMMON_ONLY: Self = Self {
        besieger: 0.0,
        runner: 0.0,
    };
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EnemyModifiers {
    pub health: f32,
    pub damage: f32,
}

impl EnemyModifiers {
    pub const NEUTRAL: Self = Self {
        health: 1.0,
        damage: 1.0,
    };

    pub fn empowered(self, empowerment: f32) -> Self {
        Self {
            health: self.health * empowerment,
            damage: self.damage * empowerment,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct WaveBalance {
    pub first_round_budget: f32,
    pub early_growth: f32,
    pub early_growth_until_round: u32,
    pub late_increment: f32,
    pub elite_rounds: Vec<u32>,
    pub elite_budget_multiplier: f32,
    pub breather_rounds: Vec<u32>,
    pub breather_budget_multiplier: f32,
    pub pre_boss_budget_multiplier: f32,
    pub boss_round: u32,
    pub boss_interval: u32,
    pub boss_escort_share: f32,
    pub boss_notice_rounds: u32,
    pub elite_notice_rounds: u32,
    pub boss_rest_rounds: u32,
    pub opening_red_rounds: u32,
    pub warrior: EnemyKindStats,
    pub archer: EnemyKindStats,
    pub lancer: EnemyKindStats,
    pub monk: EnemyKindStats,
    pub elite_points_multiplier: f32,
    pub elite_budget_share: f32,
    pub boss_points: f32,
    pub elite: EnemyModifiers,
    pub bosses: BossBalance,
    pub health_growth_per_round: f32,
    pub reign_budget_growth: f32,
    pub reign_health_growth: f32,
    pub reign_health_acceleration: f32,
    pub red_mix: KindWeights,
    pub yellow_mix: KindWeights,
    pub purple_mix: KindWeights,
    pub black_mix: KindWeights,
    pub red_roles: RoleShares,
    pub yellow_roles: RoleShares,
    pub purple_roles: RoleShares,
    pub black_roles: RoleShares,
    pub gold_per_point: f32,
    pub budget_multiplier: f32,
    pub unit_multiplier: f32,
    pub enemy_cap: usize,
}

impl Default for WaveBalance {
    fn default() -> Self {
        Self {
            first_round_budget: 9.0,
            early_growth: 1.34,
            early_growth_until_round: 7,
            late_increment: 11.0,
            elite_rounds: vec![5, 10],
            elite_budget_multiplier: 1.0,
            breather_rounds: vec![6, 11],
            breather_budget_multiplier: 0.8,
            pre_boss_budget_multiplier: 0.9,
            boss_round: 15,
            boss_interval: 5,
            boss_escort_share: 0.6,
            boss_notice_rounds: 3,
            elite_notice_rounds: 2,
            boss_rest_rounds: 3,
            opening_red_rounds: 2,
            warrior: EnemyKindStats {
                points: 2.0,
                unlock_round: 1,
            },
            archer: EnemyKindStats {
                points: 3.0,
                unlock_round: 3,
            },
            lancer: EnemyKindStats {
                points: 4.0,
                unlock_round: 5,
            },
            monk: EnemyKindStats {
                points: 4.0,
                unlock_round: 8,
            },
            elite_points_multiplier: 3.0,
            elite_budget_share: 0.5,
            boss_points: 40.0,
            elite: EnemyModifiers {
                health: 4.0,
                damage: 2.0,
            },
            bosses: BossBalance::default(),
            health_growth_per_round: 0.085,
            reign_budget_growth: 1.08,
            reign_health_growth: 1.1,
            reign_health_acceleration: 0.13,
            red_mix: KindWeights {
                warrior: 3.0,
                archer: 1.0,
                lancer: 1.0,
                monk: 0.0,
            },
            yellow_mix: KindWeights {
                warrior: 1.0,
                archer: 3.0,
                lancer: 0.5,
                monk: 0.0,
            },
            purple_mix: KindWeights {
                warrior: 0.5,
                archer: 0.0,
                lancer: 3.0,
                monk: 1.5,
            },
            black_mix: KindWeights {
                warrior: 2.0,
                archer: 1.0,
                lancer: 1.5,
                monk: 0.5,
            },
            red_roles: RoleShares::COMMON_ONLY,
            yellow_roles: RoleShares {
                besieger: 0.0,
                runner: 0.3,
            },
            purple_roles: RoleShares {
                besieger: 0.3,
                runner: 0.0,
            },
            black_roles: RoleShares {
                besieger: 0.15,
                runner: 0.15,
            },
            gold_per_point: 1.0,
            budget_multiplier: 1.0,
            unit_multiplier: 1.0,
            enemy_cap: 250,
        }
    }
}

impl WaveBalance {
    pub fn kind_stats(&self, kind: UnitKind) -> &EnemyKindStats {
        match kind {
            UnitKind::Warrior => &self.warrior,
            UnitKind::Archer => &self.archer,
            UnitKind::Lancer => &self.lancer,
            UnitKind::Monk => &self.monk,
        }
    }

    pub fn mix(&self, faction: Faction) -> &KindWeights {
        match faction {
            Faction::Red | Faction::Blue => &self.red_mix,
            Faction::Yellow => &self.yellow_mix,
            Faction::Purple => &self.purple_mix,
            Faction::Black => &self.black_mix,
        }
    }

    pub fn roles(&self, faction: Faction) -> RoleShares {
        match faction {
            Faction::Red | Faction::Blue => self.red_roles,
            Faction::Yellow => self.yellow_roles,
            Faction::Purple => self.purple_roles,
            Faction::Black => self.black_roles,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WaveKind {
    Normal,
    Elite,
    Breather,
    Boss,
    Rematch,
}

impl WaveKind {
    pub fn brings_a_boss(self) -> bool {
        matches!(self, Self::Boss | Self::Rematch)
    }

    pub fn has_fixed_faction(self) -> bool {
        matches!(self, Self::Elite | Self::Boss | Self::Rematch)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewHighlight {
    Elite,
    Boss { boss: Boss, arrives: u32 },
    BossReturns { boss: Boss, percent: u32 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnemySpec {
    pub kind: UnitKind,
    pub elite: bool,
    pub boss: Option<Boss>,
    pub role: Role,
}

impl EnemySpec {
    pub fn regular(kind: UnitKind) -> Self {
        Self {
            kind,
            elite: false,
            boss: None,
            role: Role::Common,
        }
    }

    pub fn elite(kind: UnitKind) -> Self {
        Self {
            elite: true,
            ..Self::regular(kind)
        }
    }

    pub fn boss(boss: Boss) -> Self {
        Self {
            boss: Some(boss),
            role: boss.role(),
            ..Self::regular(boss.kind())
        }
    }

    pub fn is_boss(&self) -> bool {
        self.boss.is_some()
    }

    pub fn with_role(self, role: Role) -> Self {
        Self { role, ..self }
    }

    pub fn without_role(self) -> Self {
        self.boss.map_or(self.with_role(Role::Common), Self::boss)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct WavePlan {
    pub calendar: CalendarRound,
    pub faction: Faction,
    pub enemies: Vec<EnemySpec>,
    pub total_points: f32,
    pub empowerment: f32,
    pub traits: WaveTraits,
}

impl WavePlan {
    pub fn with_traits(self, traits: WaveTraits) -> Self {
        Self { traits, ..self }
    }

    pub fn with_permanent_traits(self, permanent: PermanentTraits) -> Self {
        let traits = self.traits.with_permanent(permanent);
        self.with_traits(traits)
    }

    pub fn units(&self) -> impl Iterator<Item = &EnemySpec> {
        self.enemies.iter()
    }

    pub fn unit_count(&self) -> usize {
        self.enemies.len()
    }
}

fn reign_rounds(round: u32, balance: &WaveBalance) -> i32 {
    round.saturating_sub(balance.boss_round) as i32
}

fn base_budget(round: u32, balance: &WaveBalance) -> f32 {
    let curve_round = round.min(balance.boss_round).max(1);
    let growth_rounds = curve_round.min(balance.early_growth_until_round) - 1;
    let late_rounds = curve_round.saturating_sub(balance.early_growth_until_round);
    let base = balance.first_round_budget * balance.early_growth.powi(growth_rounds as i32)
        + balance.late_increment * late_rounds as f32;
    let reign = balance
        .reign_budget_growth
        .powi(reign_rounds(round, balance));
    base * balance.budget_multiplier * reign
}

pub fn round_budget(round: u32, kind: WaveKind, balance: &WaveBalance) -> f32 {
    match kind {
        WaveKind::Boss => {
            base_budget(round.saturating_sub(1), balance)
                * balance.pre_boss_budget_multiplier
                * balance.boss_escort_share
        }
        WaveKind::Elite => base_budget(round, balance) * balance.elite_budget_multiplier,
        WaveKind::Breather if round + 1 == balance.boss_round => {
            base_budget(round, balance) * balance.pre_boss_budget_multiplier
        }
        WaveKind::Breather => base_budget(round, balance) * balance.breather_budget_multiplier,
        WaveKind::Normal | WaveKind::Rematch => base_budget(round, balance),
    }
}

pub fn kind_available(kind: UnitKind, round: u32, balance: &WaveBalance) -> bool {
    round >= balance.kind_stats(kind).unlock_round
}

pub fn available_kinds(round: u32, balance: &WaveBalance) -> Vec<UnitKind> {
    ENEMY_KINDS
        .into_iter()
        .filter(|kind| kind_available(*kind, round, balance))
        .collect()
}

pub fn enemy_points(spec: EnemySpec, balance: &WaveBalance) -> f32 {
    if spec.is_boss() {
        return balance.boss_points;
    }
    let base = balance.kind_stats(spec.kind).points;
    if spec.elite {
        base * balance.elite_points_multiplier
    } else {
        base
    }
}

pub fn faction_for_round(calendar: CalendarRound, balance: &WaveBalance) -> Faction {
    const ROTATION: [Faction; 3] = [Faction::Yellow, Faction::Red, Faction::Purple];
    let position = calendar.position;
    match calendar.kind {
        kind if kind.has_fixed_faction() => Faction::Black,
        _ if position <= balance.opening_red_rounds => Faction::Red,
        _ => ROTATION[position as usize % ROTATION.len()],
    }
}

pub fn composition_weights(
    faction: Faction,
    round: u32,
    balance: &WaveBalance,
) -> Vec<(UnitKind, f32)> {
    let mix = balance.mix(faction);
    let weights: Vec<(UnitKind, f32)> = available_kinds(round, balance)
        .into_iter()
        .map(|kind| (kind, mix.get(kind)))
        .filter(|(_, weight)| *weight > 0.0)
        .collect();
    if weights.is_empty() {
        vec![(UnitKind::Warrior, 1.0)]
    } else {
        weights
    }
}

fn buy_enemies(
    budget: f32,
    weights: &[(UnitKind, f32)],
    elite: bool,
    balance: &WaveBalance,
    rng: &mut GameRng,
) -> Vec<EnemySpec> {
    let make = |kind| {
        if elite {
            EnemySpec::elite(kind)
        } else {
            EnemySpec::regular(kind)
        }
    };
    let mut bought = Vec::new();
    let mut remaining = budget;
    loop {
        let affordable: Vec<f32> = weights
            .iter()
            .map(|(kind, weight)| {
                if enemy_points(make(*kind), balance) <= remaining + BUDGET_EPSILON {
                    *weight
                } else {
                    0.0
                }
            })
            .collect();
        let Some(index) = rng.weighted_index(&affordable) else {
            return bought;
        };
        let spec = make(weights[index].0);
        remaining -= enemy_points(spec, balance);
        bought.push(spec);
    }
}

fn buy_wave(
    budget: f32,
    faction: Faction,
    round: u32,
    balance: &WaveBalance,
    rng: &mut GameRng,
) -> Vec<EnemySpec> {
    let weights = composition_weights(faction, round, balance);
    let mut units = Vec::new();
    let mut remaining = budget;
    if faction == Faction::Black {
        let elites = buy_enemies(
            budget * balance.elite_budget_share,
            &weights,
            true,
            balance,
            rng,
        );
        remaining -= points_of(&elites, balance);
        units.extend(elites);
    }
    units.extend(buy_enemies(remaining, &weights, false, balance, rng));
    units
}

fn points_of(units: &[EnemySpec], balance: &WaveBalance) -> f32 {
    units.iter().map(|spec| enemy_points(*spec, balance)).sum()
}

pub fn extra_unit_count(bought: usize, unit_multiplier: f32) -> usize {
    (bought as f32 * (unit_multiplier - 1.0).max(0.0)).round() as usize
}

fn add_extra_units(units: &mut Vec<EnemySpec>, unit_multiplier: f32, rng: &mut GameRng) {
    let regulars: Vec<EnemySpec> = units
        .iter()
        .copied()
        .filter(|spec| !spec.is_boss())
        .collect();
    if regulars.is_empty() {
        return;
    }
    for _ in 0..extra_unit_count(regulars.len(), unit_multiplier) {
        units.push(regulars[rng.below(regulars.len())]);
    }
}

fn highest_points(balance: &WaveBalance) -> f32 {
    let regular = ENEMY_KINDS
        .into_iter()
        .map(|kind| balance.kind_stats(kind).points)
        .fold(0.0, f32::max);
    regular * balance.elite_points_multiplier.max(1.0)
}

fn budget_that_fills_the_cap(balance: &WaveBalance) -> f32 {
    balance.enemy_cap as f32 * highest_points(balance)
}

pub fn fit_to_cap(units: Vec<EnemySpec>, cap: usize) -> Vec<EnemySpec> {
    let (mut kept, escort): (Vec<_>, Vec<_>) = units.iter().partition(|spec| spec.is_boss());
    let room = cap.saturating_sub(kept.len());
    if escort.len() <= room {
        return units;
    }
    kept.extend((0..room).map(|index| escort[index * escort.len() / room]));
    kept
}

pub fn empowerment(total_points: f32, kept_points: f32) -> f32 {
    if kept_points > 0.0 {
        (total_points / kept_points).max(1.0)
    } else {
        1.0
    }
}

fn takes_a_role(spec: &EnemySpec) -> bool {
    spec.kind != UnitKind::Monk
}

pub fn draw_roles(units: &[EnemySpec], shares: RoleShares, rng: &mut GameRng) -> Vec<Role> {
    let mut roles: Vec<Role> = units
        .iter()
        .map(|spec| {
            if spec.is_boss() {
                spec.role
            } else {
                Role::Common
            }
        })
        .collect();
    let mut candidates: Vec<usize> = (0..units.len())
        .filter(|index| !units[*index].is_boss() && takes_a_role(&units[*index]))
        .collect();
    let quota = |share: f32| (candidates.len() as f32 * share.clamp(0.0, 1.0)).round() as usize;
    let quotas = [
        (Role::Besieger, quota(shares.besieger)),
        (Role::Runner, quota(shares.runner)),
    ];
    for (role, count) in quotas {
        for _ in 0..count.min(candidates.len()) {
            let picked = candidates.swap_remove(rng.below(candidates.len()));
            roles[picked] = role;
        }
    }
    roles
}

fn assign_roles(units: &mut [EnemySpec], shares: RoleShares, rng: &mut GameRng) {
    let roles = draw_roles(units, shares, rng);
    for (spec, role) in units.iter_mut().zip(roles) {
        spec.role = role;
    }
}

pub fn plan_wave(calendar: CalendarRound, balance: &WaveBalance, rng: &mut GameRng) -> WavePlan {
    plan_wave_for(calendar, faction_for_round(calendar, balance), balance, rng)
}

pub fn plan_wave_for(
    calendar: CalendarRound,
    faction: Faction,
    balance: &WaveBalance,
    rng: &mut GameRng,
) -> WavePlan {
    let CalendarRound { position, kind, .. } = calendar;
    let mut units = Vec::new();
    let boss = calendar.boss.filter(|_| kind.brings_a_boss());
    units.extend(boss.map(EnemySpec::boss));
    let boss_points = points_of(&units, balance);
    let budget = round_budget(position, kind, balance);
    let spent = budget.min(budget_that_fills_the_cap(balance));
    units.extend(buy_wave(spent, faction, position, balance, rng));
    add_extra_units(&mut units, balance.unit_multiplier, rng);
    let escort_points = points_of(&units, balance) - boss_points;
    let total_points = boss_points + escort_points * (budget / spent.max(f32::EPSILON));
    let mut units = fit_to_cap(units, balance.enemy_cap);
    let empowerment = empowerment(total_points, points_of(&units, balance));
    assign_roles(&mut units, balance.roles(faction), rng);
    WavePlan {
        calendar,
        faction,
        enemies: units,
        total_points,
        empowerment,
        traits: WaveTraits::NONE,
    }
}

pub fn enemy_health_multiplier(round: u32, balance: &WaveBalance) -> f32 {
    let curve_rounds = round.min(balance.boss_round).saturating_sub(1);
    let reign_rounds = reign_rounds(round, balance) as f32;
    let steps = reign_rounds * (1.0 + reign_rounds * balance.reign_health_acceleration);
    let reign = balance.reign_health_growth.powf(steps);
    (1.0 + balance.health_growth_per_round * curve_rounds as f32) * reign
}

pub fn enemy_modifiers(spec: EnemySpec, round: u32, balance: &WaveBalance) -> EnemyModifiers {
    let rank = if let Some(boss) = spec.boss {
        balance.bosses.modifiers(boss)
    } else if spec.elite {
        balance.elite
    } else {
        EnemyModifiers::NEUTRAL
    };
    EnemyModifiers {
        health: rank.health * enemy_health_multiplier(round, balance),
        ..rank
    }
}

pub fn gold_for_kill(points: f32, balance: &WaveBalance) -> u32 {
    (points * balance.gold_per_point).round().max(1.0) as u32
}

pub fn preview_highlight(calendar: CalendarRound) -> Option<PreviewHighlight> {
    match (calendar.boss, calendar.survivor) {
        (Some(boss), Some(health)) => Some(PreviewHighlight::BossReturns {
            boss,
            percent: ((health.fraction() * 100.0).round() as u32).max(1),
        }),
        (Some(boss), None) => Some(PreviewHighlight::Boss {
            boss,
            arrives: calendar.boss_due,
        }),
        (None, _) => (calendar.kind == WaveKind::Elite).then_some(PreviewHighlight::Elite),
    }
}

pub fn enemy_faction(spec: EnemySpec, wave_faction: Faction) -> Faction {
    if spec.elite || spec.is_boss() {
        Faction::Black
    } else {
        wave_faction
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PreviewEntry {
    pub spec: EnemySpec,
    pub count: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WavePreview {
    pub round: u32,
    pub faction: Faction,
    pub entries: Vec<PreviewEntry>,
    pub highlight: Option<PreviewHighlight>,
    pub empowerment: f32,
    pub traits: WaveTraits,
}

impl WavePreview {
    pub fn unit_count(&self) -> usize {
        self.entries.iter().map(|entry| entry.count).sum()
    }

    pub fn count_of(&self, spec: EnemySpec) -> usize {
        let spec = spec.without_role();
        self.entries
            .iter()
            .filter(|entry| entry.spec == spec)
            .map(|entry| entry.count)
            .sum()
    }
}

fn preview_order(spec: &EnemySpec) -> (bool, bool, usize) {
    let kind = ENEMY_KINDS
        .iter()
        .position(|kind| *kind == spec.kind)
        .unwrap_or(ENEMY_KINDS.len());
    (!spec.is_boss(), !spec.elite, kind)
}

pub fn wave_preview(plan: &WavePlan) -> WavePreview {
    let mut entries: Vec<PreviewEntry> = Vec::new();
    for spec in plan.units().map(|spec| spec.without_role()) {
        match entries.iter_mut().find(|entry| entry.spec == spec) {
            Some(entry) => entry.count += 1,
            None => entries.push(PreviewEntry { spec, count: 1 }),
        }
    }
    entries.sort_by_key(|entry| preview_order(&entry.spec));
    WavePreview {
        round: plan.calendar.round,
        faction: plan.faction,
        entries,
        highlight: preview_highlight(plan.calendar),
        empowerment: plan.empowerment,
        traits: plan.traits,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rounds::calendar::{BossHistory, calendar};
    use crate::units::combat::Health;

    const LAST_ROUND: u32 = 15;

    fn first_act(round: u32, balance: &WaveBalance) -> CalendarRound {
        let mut bosses = BossHistory::default();
        bosses.announce(round, balance, &mut GameRng::seeded(1));
        calendar(round, &bosses, balance)
    }

    fn wave_kind(round: u32, balance: &WaveBalance) -> WaveKind {
        first_act(round, balance).kind
    }

    fn round_budget(round: u32, balance: &WaveBalance) -> f32 {
        super::round_budget(round, wave_kind(round, balance), balance)
    }

    fn faction_for_round(round: u32, balance: &WaveBalance) -> Faction {
        super::faction_for_round(first_act(round, balance), balance)
    }

    fn preview_highlight(round: u32, balance: &WaveBalance) -> Option<PreviewHighlight> {
        super::preview_highlight(first_act(round, balance))
    }

    fn plan_wave(round: u32, balance: &WaveBalance, rng: &mut GameRng) -> WavePlan {
        super::plan_wave(first_act(round, balance), balance, rng)
    }

    fn plan_wave_for(
        round: u32,
        faction: Faction,
        balance: &WaveBalance,
        rng: &mut GameRng,
    ) -> WavePlan {
        super::plan_wave_for(first_act(round, balance), faction, balance, rng)
    }

    fn after_the_fall(fall: u32, round: u32) -> CalendarRound {
        let mut bosses = BossHistory::default();
        bosses.record_fall(fall);
        bosses.announce(round, &balance(), &mut GameRng::seeded(1));
        calendar(round, &bosses, &balance())
    }

    fn balance() -> WaveBalance {
        WaveBalance::default()
    }

    fn assert_close(actual: f32, expected: f32) {
        assert!(
            (actual - expected).abs() < 1e-3,
            "expected {expected}, got {actual}"
        );
    }

    fn late_budget(rounds_after_seven: f32) -> f32 {
        52.10403 + rounds_after_seven * balance().late_increment
    }

    fn plan(round: u32, seed: u64) -> WavePlan {
        plan_wave(round, &balance(), &mut GameRng::seeded(seed))
    }

    #[test]
    fn budget_grows_thirty_four_percent_until_round_seven() {
        let b = balance();
        assert_close(round_budget(1, &b), 9.0);
        assert_close(round_budget(2, &b), 12.06);
        assert_close(round_budget(3, &b), 16.1604);
        assert_close(round_budget(4, &b), 21.65494);
        assert_close(round_budget(7, &b), 52.10403);
    }

    #[test]
    fn after_round_seven_the_budget_grows_by_the_late_increment() {
        let b = balance();
        for (round, steps) in [(8, 1.0), (9, 2.0), (12, 5.0), (13, 6.0)] {
            assert_close(round_budget(round, &b), late_budget(steps));
        }
    }

    #[test]
    fn elite_rounds_keep_the_base_budget() {
        let b = balance();
        assert_close(round_budget(5, &b), 29.01761);
        assert_close(round_budget(10, &b), late_budget(3.0));
        assert_eq!(wave_kind(5, &b), WaveKind::Elite);
        assert_eq!(wave_kind(10, &b), WaveKind::Elite);
    }

    #[test]
    fn breather_rounds_get_twenty_percent_less_budget() {
        let b = balance();
        assert_close(round_budget(6, &b), 38.8836 * 0.8);
        assert_close(round_budget(11, &b), late_budget(4.0) * 0.8);
        assert_eq!(wave_kind(6, &b), WaveKind::Breather);
        assert_eq!(wave_kind(11, &b), WaveKind::Breather);
    }

    #[test]
    fn round_before_boss_is_lighter() {
        let b = balance();
        assert_close(round_budget(14, &b), late_budget(7.0) * 0.9);
        assert!(round_budget(14, &b) < round_budget(13, &b));
        assert_eq!(wave_kind(14, &b), WaveKind::Breather);
    }

    #[test]
    fn boss_round_budget_is_sixty_percent_of_round_fourteen() {
        let b = balance();
        assert_close(round_budget(15, &b), round_budget(14, &b) * 0.6);
        assert_eq!(wave_kind(15, &b), WaveKind::Boss);
    }

    #[test]
    fn from_round_sixteen_the_budget_compounds_and_the_health_accelerates() {
        let b = WaveBalance {
            reign_budget_growth: 1.5,
            reign_health_growth: 2.0,
            reign_health_acceleration: 0.5,
            ..balance()
        };
        let budget = |round| super::round_budget(round, WaveKind::Normal, &b);
        let day_fifteen = late_budget(8.0);
        assert_close(budget(15), day_fifteen);
        assert_close(budget(16), day_fifteen * 1.5);
        assert_close(budget(17), day_fifteen * 2.25);
        let health = 1.0 + 14.0 * b.health_growth_per_round;
        assert_close(enemy_health_multiplier(15, &b), health);
        assert_close(enemy_health_multiplier(16, &b), health * 2.828427);
        assert_close(enemy_health_multiplier(17, &b), health * 16.0);
    }

    #[test]
    fn the_reign_curve_always_grows_between_breathers() {
        let b = balance();
        let budget = |round| super::round_budget(round, WaveKind::Normal, &b);
        for round in 15..60 {
            assert!(budget(round + 1) > budget(round), "round {round}");
            assert!(enemy_health_multiplier(round + 1, &b) > enemy_health_multiplier(round, &b));
        }
        let boss = |round| super::round_budget(round, WaveKind::Boss, &b);
        assert!(boss(20) > boss(15) && boss(25) > boss(20));
    }

    #[test]
    fn a_reign_wave_lets_the_player_choose_and_has_no_elites() {
        let b = balance();
        for round in 16..20 {
            let entry = after_the_fall(15, round);
            assert!(!entry.kind.has_fixed_faction());
            let wave = super::plan_wave(entry, &b, &mut GameRng::seeded(2));
            assert_ne!(wave.faction, Faction::Black);
            assert!(wave.units().all(|spec| !spec.elite && !spec.is_boss()));
        }
        let boss = super::plan_wave(after_the_fall(15, 20), &b, &mut GameRng::seeded(2));
        assert_eq!(boss.faction, Faction::Black);
        assert_eq!(boss.units().filter(|spec| spec.is_boss()).count(), 1);
    }

    #[test]
    fn a_rematch_is_the_full_black_wave_of_the_round_plus_the_boss() {
        let b = balance();
        let alive = BossHistory {
            current: Some(Boss::Guardian),
            survivor: Some(Health::full(500.0)),
            ..BossHistory::default()
        };
        let entry = calendar(17, &alive, &b);
        let wave = super::plan_wave(entry, &b, &mut GameRng::seeded(2));
        assert_eq!(wave.faction, Faction::Black);
        assert_eq!(wave.units().filter(|spec| spec.is_boss()).count(), 1);
        assert_eq!(
            wave_preview(&wave).highlight,
            Some(PreviewHighlight::BossReturns {
                boss: Boss::Guardian,
                percent: 100
            })
        );
        let budget = super::round_budget(17, WaveKind::Normal, &b);
        let escort = wave.total_points - b.boss_points;
        assert!(escort <= budget + 1e-3 && escort > budget - b.warrior.points);
    }

    #[test]
    fn the_preview_tells_how_much_health_the_boss_kept() {
        let b = balance();
        for (current, percent) in [(500.0, 50), (124.0, 12), (0.5, 1)] {
            let wounded = BossHistory {
                current: Some(Boss::Conqueror),
                survivor: Some(Health {
                    current,
                    max: 1000.0,
                }),
                ..BossHistory::default()
            };
            assert_eq!(
                super::preview_highlight(calendar(18, &wounded, &b)),
                Some(PreviewHighlight::BossReturns {
                    boss: Boss::Conqueror,
                    percent
                }),
                "{current}"
            );
        }
    }

    #[test]
    fn enemy_kinds_unlock_by_round() {
        let b = balance();
        assert_eq!(available_kinds(1, &b), vec![UnitKind::Warrior]);
        assert_eq!(available_kinds(2, &b), vec![UnitKind::Warrior]);
        assert_eq!(
            available_kinds(3, &b),
            vec![UnitKind::Warrior, UnitKind::Archer]
        );
        assert_eq!(
            available_kinds(5, &b),
            vec![UnitKind::Warrior, UnitKind::Archer, UnitKind::Lancer]
        );
        assert_eq!(available_kinds(8, &b), ENEMY_KINDS.to_vec());
    }

    #[test]
    fn waves_only_use_unlocked_kinds() {
        let b = balance();
        for round in 1..=LAST_ROUND {
            for seed in 0..20 {
                let wave = plan(round, seed);
                for spec in wave.units() {
                    assert!(kind_available(spec.kind, round, &b), "{spec:?} in {round}");
                }
            }
        }
    }

    #[test]
    fn black_faction_on_elite_and_boss_rounds_red_at_start() {
        let b = balance();
        assert_eq!(faction_for_round(1, &b), Faction::Red);
        assert_eq!(faction_for_round(2, &b), Faction::Red);
        for round in [5, 10, 15] {
            assert_eq!(faction_for_round(round, &b), Faction::Black);
        }
        for round in (1..=LAST_ROUND).filter(|r| ![5, 10, 15].contains(r)) {
            assert_ne!(faction_for_round(round, &b), Faction::Black);
        }
    }

    #[test]
    fn every_colored_faction_appears_in_a_run() {
        let b = balance();
        let factions: Vec<Faction> = (1..=LAST_ROUND).map(|r| faction_for_round(r, &b)).collect();
        for faction in [Faction::Red, Faction::Yellow, Faction::Purple] {
            assert!(factions.contains(&faction));
        }
    }

    #[test]
    fn composition_stays_within_budget_and_spends_most_of_it() {
        let b = balance();
        let cheapest = b.warrior.points;
        for round in 1..LAST_ROUND {
            for seed in 0..20 {
                let wave = plan(round, seed);
                let budget = round_budget(round, &b);
                assert!(wave.total_points <= budget + 1e-3, "round {round}");
                assert!(wave.total_points > budget - cheapest, "round {round}");
                assert_close(
                    wave.total_points,
                    wave.units().map(|s| enemy_points(*s, &b)).sum(),
                );
            }
        }
    }

    #[test]
    fn faction_mix_shapes_the_wave() {
        let count = |wave: &WavePlan, kind| wave.units().filter(|s| s.kind == kind).count();
        let mut yellow_archers = 0;
        let mut yellow_warriors = 0;
        let mut purple_lancers = 0;
        let mut purple_archers = 0;
        for seed in 0..30 {
            let yellow = plan(12, seed);
            assert_eq!(yellow.faction, Faction::Yellow);
            yellow_archers += count(&yellow, UnitKind::Archer);
            yellow_warriors += count(&yellow, UnitKind::Warrior);
            let purple = plan(8, seed);
            assert_eq!(purple.faction, Faction::Purple);
            purple_lancers += count(&purple, UnitKind::Lancer);
            purple_archers += count(&purple, UnitKind::Archer);
        }
        assert!(yellow_archers > yellow_warriors);
        assert!(purple_lancers > 0);
        assert_eq!(purple_archers, 0);
    }

    #[test]
    fn only_black_waves_have_elites() {
        for round in 1..=LAST_ROUND {
            let wave = plan(round, 3);
            let has_elite = wave.units().any(|s| s.elite);
            assert_eq!(has_elite, wave.faction == Faction::Black, "round {round}");
        }
    }

    #[test]
    fn elite_is_worth_much_more_than_regular() {
        let b = balance();
        let regular = enemy_points(EnemySpec::regular(UnitKind::Warrior), &b);
        let elite = enemy_points(EnemySpec::elite(UnitKind::Warrior), &b);
        assert!(elite >= regular * 2.0);
        let mods = enemy_modifiers(EnemySpec::elite(UnitKind::Warrior), 1, &b);
        assert_close(mods.health, 4.0);
        assert_close(mods.damage, 2.0);
    }

    #[test]
    fn extra_units_are_a_rounded_share_of_the_bought_ones() {
        assert_eq!(extra_unit_count(8, 1.0), 0);
        assert_eq!(extra_unit_count(8, 1.25), 2);
        assert_eq!(extra_unit_count(5, 1.25), 1);
        assert_eq!(extra_unit_count(12, 1.25), 3);
        assert_eq!(extra_unit_count(8, 0.5), 0);
    }

    #[test]
    fn unit_multiplier_adds_copies_of_the_wave_enemies() {
        let base = balance();
        let more = WaveBalance {
            unit_multiplier: 1.25,
            ..balance()
        };
        for round in 1..=LAST_ROUND {
            for seed in 0..5 {
                let plain = plan_wave(round, &base, &mut GameRng::seeded(seed));
                let crowded = plan_wave(round, &more, &mut GameRng::seeded(seed));
                let regulars = plain.units().filter(|s| !s.is_boss()).count();
                assert_eq!(
                    crowded.unit_count(),
                    plain.unit_count() + extra_unit_count(regulars, 1.25),
                    "round {round}"
                );
                assert_eq!(
                    crowded.units().filter(|s| s.is_boss()).count(),
                    plain.units().filter(|s| s.is_boss()).count()
                );
                for spec in crowded.units() {
                    assert!(
                        plain
                            .units()
                            .any(|s| s.without_role() == spec.without_role())
                    );
                }
            }
        }
    }

    fn reign_wave(round: u32, kind: WaveKind, faction: Faction, balance: &WaveBalance) -> WavePlan {
        let entry = CalendarRound {
            round,
            position: round,
            kind,
            boss_due: round,
            boss: kind.brings_a_boss().then_some(Boss::Guardian),
            survivor: None,
        };
        super::plan_wave_for(entry, faction, balance, &mut GameRng::seeded(round as u64))
    }

    const EVERY_WAVE: [(WaveKind, Faction); 5] = [
        (WaveKind::Normal, Faction::Red),
        (WaveKind::Normal, Faction::Yellow),
        (WaveKind::Normal, Faction::Purple),
        (WaveKind::Rematch, Faction::Black),
        (WaveKind::Boss, Faction::Black),
    ];

    #[test]
    fn no_wave_ever_has_more_than_250_enemies() {
        for unit_multiplier in [1.0, 1.25] {
            let b = WaveBalance {
                unit_multiplier,
                ..balance()
            };
            for round in (16..=80).chain([200, 600]) {
                for (kind, faction) in EVERY_WAVE {
                    let wave = reign_wave(round, kind, faction, &b);
                    assert!(wave.unit_count() <= 250, "round {round}, {faction:?}");
                    assert_eq!(
                        wave.units().filter(|spec| spec.is_boss()).count(),
                        usize::from(kind.brings_a_boss())
                    );
                }
            }
        }
        let late = reign_wave(80, WaveKind::Normal, Faction::Red, &balance());
        assert_eq!(late.unit_count(), 250);
    }

    fn force(wave: &WavePlan, balance: &WaveBalance) -> f32 {
        wave.units()
            .map(|spec| enemy_points(*spec, balance) * wave.empowerment)
            .sum()
    }

    #[test]
    fn the_whole_budget_survives_the_cap_as_strength() {
        let b = balance();
        for round in 30..=80 {
            for (kind, faction) in EVERY_WAVE {
                let wave = reign_wave(round, kind, faction, &b);
                let boss = if kind.brings_a_boss() {
                    b.boss_points
                } else {
                    0.0
                };
                let budget = super::round_budget(round, kind, &b) + boss;
                let missing = (budget - force(&wave, &b)) / budget;
                assert!(
                    missing.abs() < 0.01,
                    "round {round}, {faction:?}: {missing}"
                );
                assert!((wave.total_points / force(&wave, &b) - 1.0).abs() < 1e-3);
            }
        }
    }

    #[test]
    fn the_force_of_the_wave_keeps_growing_past_the_cap() {
        let b = balance();
        for (kind, faction) in EVERY_WAVE {
            for round in 20..80 {
                let now = force(&reign_wave(round, kind, faction, &b), &b);
                let next = force(&reign_wave(round + 1, kind, faction, &b), &b);
                assert!(
                    next > now * 1.05,
                    "round {round}, {faction:?}: {now} -> {next}"
                );
            }
        }
    }

    #[test]
    fn the_extra_units_of_the_crest_become_strength_past_the_cap() {
        let base = balance();
        let more = WaveBalance {
            unit_multiplier: 1.25,
            ..balance()
        };
        let plain = reign_wave(60, WaveKind::Normal, Faction::Red, &base);
        let crested = reign_wave(60, WaveKind::Normal, Faction::Red, &more);
        assert_eq!(crested.unit_count(), 250);
        let ratio = force(&crested, &more) / force(&plain, &base);
        assert!((ratio - 1.25).abs() < 0.03, "{ratio}");
    }

    #[test]
    fn below_the_cap_nothing_changes() {
        let uncapped = WaveBalance {
            enemy_cap: usize::MAX,
            ..balance()
        };
        for round in 1..=26 {
            for (kind, faction) in EVERY_WAVE {
                let wave = reign_wave(round, kind, faction, &balance());
                assert_eq!(wave.empowerment, 1.0, "round {round}, {faction:?}");
                assert_eq!(wave, reign_wave(round, kind, faction, &uncapped));
            }
        }
    }

    #[test]
    fn the_cap_keeps_the_share_of_elites() {
        let b = balance();
        let uncapped = WaveBalance {
            enemy_cap: usize::MAX,
            ..balance()
        };
        let share = |balance: &WaveBalance| {
            let wave = reign_wave(40, WaveKind::Rematch, Faction::Black, balance);
            wave.units().filter(|spec| spec.elite).count() as f32 / wave.unit_count() as f32
        };
        assert!((share(&b) - share(&uncapped)).abs() < 0.02);
    }

    #[test]
    fn same_seed_gives_same_plan() {
        for round in 1..=LAST_ROUND {
            assert_eq!(plan(round, 42), plan(round, 42));
        }
    }

    #[test]
    fn different_seeds_can_give_different_plans() {
        assert!((0..10).any(|seed| plan(12, seed) != plan(12, seed + 100)));
    }

    #[test]
    fn boss_round_has_boss_and_escort() {
        let b = balance();
        let wave = plan(15, 7);
        assert_eq!(wave.calendar.kind, WaveKind::Boss);
        assert_eq!(wave.faction, Faction::Black);
        let bosses: Vec<&EnemySpec> = wave.units().filter(|s| s.is_boss()).collect();
        assert_eq!(bosses.len(), 1);
        assert_eq!(bosses[0].boss, wave.calendar.boss);
        assert!(wave.enemies[0].is_boss());
        let escort_points = wave.total_points - b.boss_points;
        let escort_budget = round_budget(14, &b) * 0.6;
        assert!(escort_points <= escort_budget + 1e-3);
        assert!(escort_points > escort_budget - b.warrior.points);
        assert!(wave.unit_count() > 5);
    }

    #[test]
    fn boss_is_much_stronger() {
        let b = balance();
        for boss in Boss::ALL {
            let mods = enemy_modifiers(EnemySpec::boss(boss), 15, &b);
            assert!(mods.health > b.elite.health * 2.0);
            let fights = boss.kind() != UnitKind::Monk;
            assert!(mods.damage > b.elite.damage || !fights);
        }
    }

    #[test]
    fn no_boss_outside_the_final_round() {
        for round in 1..LAST_ROUND {
            assert!(!plan(round, 5).units().any(|s| s.is_boss()));
        }
    }

    #[test]
    fn health_grows_by_the_balance_per_round() {
        let b = balance();
        assert_close(enemy_health_multiplier(1, &b), 1.0);
        assert_close(
            enemy_health_multiplier(2, &b),
            1.0 + b.health_growth_per_round,
        );
        let health = 1.0 + 10.0 * b.health_growth_per_round;
        assert_close(enemy_health_multiplier(11, &b), health);
        let elite = enemy_modifiers(EnemySpec::elite(UnitKind::Warrior), 11, &b);
        assert_close(elite.health, 4.0 * health);
    }

    #[test]
    fn gold_is_proportional_to_points() {
        let b = balance();
        assert_eq!(gold_for_kill(2.0, &b), 2);
        assert_eq!(gold_for_kill(6.0, &b), 6);
        assert!(gold_for_kill(0.1, &b) >= 1);
    }

    #[test]
    fn preview_highlights_elite_and_boss() {
        let b = balance();
        assert_eq!(preview_highlight(5, &b), Some(PreviewHighlight::Elite));
        assert_eq!(preview_highlight(10, &b), Some(PreviewHighlight::Elite));
        let arrival = |highlight| match highlight {
            Some(PreviewHighlight::Boss { arrives, .. }) => Some(arrives),
            _ => None,
        };
        assert_eq!(preview_highlight(11, &b), None);
        for round in 12..=15 {
            assert_eq!(arrival(preview_highlight(round, &b)), Some(15));
        }
        let reign = |round| super::preview_highlight(after_the_fall(15, round));
        assert_eq!(reign(16), None);
        for round in 17..=20 {
            assert_eq!(arrival(reign(round)), Some(20));
        }
        assert_eq!(preview_highlight(1, &b), None);
    }

    #[test]
    fn elites_and_boss_always_wear_black() {
        let warrior = UnitKind::Warrior;
        assert_eq!(
            enemy_faction(EnemySpec::regular(warrior), Faction::Red),
            Faction::Red
        );
        assert_eq!(
            enemy_faction(EnemySpec::elite(warrior), Faction::Red),
            Faction::Black
        );
        assert_eq!(
            enemy_faction(EnemySpec::boss(Boss::Conqueror), Faction::Yellow),
            Faction::Black
        );
    }

    #[test]
    fn preview_counts_every_planned_enemy() {
        let b = balance();
        for round in 1..=LAST_ROUND {
            let wave = plan(round, 9);
            let preview = wave_preview(&wave);
            assert_eq!(preview.unit_count(), wave.unit_count());
            assert_eq!(preview.faction, wave.faction);
            for spec in wave.units() {
                let planned = wave
                    .units()
                    .filter(|s| s.without_role() == spec.without_role())
                    .count();
                assert_eq!(preview.count_of(*spec), planned);
            }
            assert_eq!(preview.highlight, preview_highlight(round, &b));
        }
    }

    fn role_share(faction: Faction, round: u32, role: Role) -> f32 {
        let (mut picked, mut total) = (0, 0);
        for seed in 0..40 {
            let wave = plan_wave_for(round, faction, &balance(), &mut GameRng::seeded(seed));
            for spec in wave
                .units()
                .filter(|s| !s.is_boss() && s.kind != UnitKind::Monk)
            {
                total += 1;
                picked += usize::from(spec.role == role);
            }
        }
        picked as f32 / total as f32
    }

    #[test]
    fn red_waves_bring_only_common_enemies() {
        for round in 1..LAST_ROUND {
            for seed in 0..10 {
                let wave =
                    plan_wave_for(round, Faction::Red, &balance(), &mut GameRng::seeded(seed));
                assert!(
                    wave.units().all(|s| s.role == Role::Common),
                    "round {round}"
                );
            }
        }
    }

    #[test]
    fn purple_waves_bring_about_thirty_percent_besiegers() {
        let share = role_share(Faction::Purple, 9, Role::Besieger);
        assert!((0.25..=0.35).contains(&share), "share {share}");
        assert_eq!(role_share(Faction::Purple, 9, Role::Runner), 0.0);
    }

    #[test]
    fn yellow_waves_bring_about_thirty_percent_runners() {
        let share = role_share(Faction::Yellow, 6, Role::Runner);
        assert!((0.25..=0.35).contains(&share), "share {share}");
        assert_eq!(role_share(Faction::Yellow, 6, Role::Besieger), 0.0);
    }

    #[test]
    fn black_waves_mix_about_fifteen_percent_of_each_role() {
        let besiegers = role_share(Faction::Black, 10, Role::Besieger);
        assert!((0.1..=0.2).contains(&besiegers), "besiegers {besiegers}");
        let runners = role_share(Faction::Black, 10, Role::Runner);
        assert!((0.1..=0.2).contains(&runners), "runners {runners}");
    }

    #[test]
    fn boss_is_always_a_besieger() {
        for seed in 0..10 {
            let wave = plan(15, seed);
            let boss = wave.units().find(|s| s.is_boss()).unwrap();
            assert_eq!(boss.role, Role::Besieger);
        }
        let units = [EnemySpec::boss(Boss::Conqueror)];
        let roles = draw_roles(&units, RoleShares::COMMON_ONLY, &mut GameRng::seeded(1));
        assert_eq!(roles, vec![Role::Besieger]);
    }

    #[test]
    fn role_draw_follows_the_share_and_skips_healers() {
        let mut units = vec![EnemySpec::regular(UnitKind::Warrior); 10];
        units.extend([EnemySpec::regular(UnitKind::Monk); 4]);
        let shares = RoleShares {
            besieger: 0.3,
            runner: 0.2,
        };
        for seed in 0..10 {
            let roles = draw_roles(&units, shares, &mut GameRng::seeded(seed));
            let with_role = |role: Role| -> Vec<usize> {
                (0..roles.len()).filter(|i| roles[*i] == role).collect()
            };
            assert_eq!(with_role(Role::Besieger).len(), 3);
            assert_eq!(with_role(Role::Runner).len(), 2);
            assert!(
                with_role(Role::Common)
                    .iter()
                    .filter(|i| units[**i].kind == UnitKind::Monk)
                    .count()
                    == 4
            );
        }
    }

    #[test]
    fn preview_merges_enemies_that_differ_only_by_role() {
        let b = balance();
        let wave = plan_wave_for(9, Faction::Purple, &b, &mut GameRng::seeded(4));
        assert!(wave.units().any(|s| s.role == Role::Besieger));
        let preview = wave_preview(&wave);
        let looks: Vec<EnemySpec> = preview.entries.iter().map(|e| e.spec).collect();
        let mut unique = looks.clone();
        unique.dedup();
        assert_eq!(looks, unique);
        assert_eq!(preview.unit_count(), wave.unit_count());
    }

    #[test]
    fn preview_puts_boss_then_elites_first() {
        let preview = wave_preview(&plan(15, 2));
        assert!(preview.entries[0].spec.is_boss());
        assert_eq!(preview.entries[0].count, 1);
        let elite = wave_preview(&plan(10, 2));
        assert!(elite.entries[0].spec.elite);
        assert_eq!(elite.highlight, Some(PreviewHighlight::Elite));
    }
}
