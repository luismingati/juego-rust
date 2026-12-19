use crate::core::rng::GameRng;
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
    pub scale: f32,
}

impl EnemyModifiers {
    pub const NEUTRAL: Self = Self {
        health: 1.0,
        damage: 1.0,
        scale: 1.0,
    };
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
    pub boss_escort_share: f32,
    pub boss_announce_round: u32,
    pub opening_red_rounds: u32,
    pub warrior: EnemyKindStats,
    pub archer: EnemyKindStats,
    pub lancer: EnemyKindStats,
    pub monk: EnemyKindStats,
    pub elite_points_multiplier: f32,
    pub elite_budget_share: f32,
    pub boss_kind: UnitKind,
    pub boss_points: f32,
    pub elite: EnemyModifiers,
    pub boss: EnemyModifiers,
    pub health_growth_per_round: f32,
    pub red_mix: KindWeights,
    pub yellow_mix: KindWeights,
    pub purple_mix: KindWeights,
    pub black_mix: KindWeights,
    pub red_roles: RoleShares,
    pub yellow_roles: RoleShares,
    pub purple_roles: RoleShares,
    pub black_roles: RoleShares,
    pub spawn_point_unlock_rounds: Vec<u32>,
    pub units_per_assault: usize,
    pub assault_interval_secs: f32,
    pub max_alive_enemies: usize,
    pub gold_per_point: f32,
    pub budget_multiplier: f32,
}

impl Default for WaveBalance {
    fn default() -> Self {
        Self {
            first_round_budget: 10.0,
            early_growth: 1.30,
            early_growth_until_round: 7,
            late_increment: 8.0,
            elite_rounds: vec![5, 10],
            elite_budget_multiplier: 1.2,
            breather_rounds: vec![6, 11],
            breather_budget_multiplier: 0.8,
            pre_boss_budget_multiplier: 0.9,
            boss_round: 15,
            boss_escort_share: 0.6,
            boss_announce_round: 13,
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
            boss_kind: UnitKind::Lancer,
            boss_points: 40.0,
            elite: EnemyModifiers {
                health: 4.0,
                damage: 2.0,
                scale: 1.0,
            },
            boss: EnemyModifiers {
                health: 25.0,
                damage: 3.0,
                scale: 1.6,
            },
            health_growth_per_round: 0.06,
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
            spawn_point_unlock_rounds: vec![1, 6, 11],
            units_per_assault: 6,
            assault_interval_secs: 10.0,
            max_alive_enemies: 80,
            gold_per_point: 1.0,
            budget_multiplier: 1.0,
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
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewHighlight {
    Elite,
    Boss,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnemySpec {
    pub kind: UnitKind,
    pub elite: bool,
    pub boss: bool,
    pub role: Role,
}

impl EnemySpec {
    pub fn regular(kind: UnitKind) -> Self {
        Self {
            kind,
            elite: false,
            boss: false,
            role: Role::Common,
        }
    }

    pub fn elite(kind: UnitKind) -> Self {
        Self {
            elite: true,
            ..Self::regular(kind)
        }
    }

    pub fn boss(kind: UnitKind) -> Self {
        Self {
            boss: true,
            role: Role::Besieger,
            ..Self::regular(kind)
        }
    }

    pub fn with_role(self, role: Role) -> Self {
        Self { role, ..self }
    }

    pub fn without_role(self) -> Self {
        if self.boss {
            Self::boss(self.kind)
        } else {
            self.with_role(Role::Common)
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Assault {
    pub spawn_point: usize,
    pub units: Vec<EnemySpec>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WavePlan {
    pub round: u32,
    pub faction: Faction,
    pub kind: WaveKind,
    pub assaults: Vec<Assault>,
    pub total_points: f32,
}

impl WavePlan {
    pub fn units(&self) -> impl Iterator<Item = &EnemySpec> {
        self.assaults
            .iter()
            .flat_map(|assault| assault.units.iter())
    }

    pub fn unit_count(&self) -> usize {
        self.assaults
            .iter()
            .map(|assault| assault.units.len())
            .sum()
    }
}

pub fn wave_kind(round: u32, balance: &WaveBalance) -> WaveKind {
    if round == balance.boss_round {
        WaveKind::Boss
    } else if balance.elite_rounds.contains(&round) {
        WaveKind::Elite
    } else if is_breather(round, balance) {
        WaveKind::Breather
    } else {
        WaveKind::Normal
    }
}

fn is_breather(round: u32, balance: &WaveBalance) -> bool {
    balance.breather_rounds.contains(&round) || round + 1 == balance.boss_round
}

fn base_budget(round: u32, balance: &WaveBalance) -> f32 {
    let round = round.max(1);
    let growth_rounds = round.min(balance.early_growth_until_round) - 1;
    let late_rounds = round.saturating_sub(balance.early_growth_until_round);
    let base = balance.first_round_budget * balance.early_growth.powi(growth_rounds as i32)
        + balance.late_increment * late_rounds as f32;
    base * balance.budget_multiplier
}

pub fn round_budget(round: u32, balance: &WaveBalance) -> f32 {
    if round == balance.boss_round {
        return round_budget(round - 1, balance) * balance.boss_escort_share;
    }
    let base = base_budget(round, balance);
    if balance.elite_rounds.contains(&round) {
        base * balance.elite_budget_multiplier
    } else if balance.breather_rounds.contains(&round) {
        base * balance.breather_budget_multiplier
    } else if round + 1 == balance.boss_round {
        base * balance.pre_boss_budget_multiplier
    } else {
        base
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
    if spec.boss {
        return balance.boss_points;
    }
    let base = balance.kind_stats(spec.kind).points;
    if spec.elite {
        base * balance.elite_points_multiplier
    } else {
        base
    }
}

pub fn faction_for_round(round: u32, balance: &WaveBalance) -> Faction {
    const ROTATION: [Faction; 3] = [Faction::Yellow, Faction::Red, Faction::Purple];
    match wave_kind(round, balance) {
        WaveKind::Elite | WaveKind::Boss => Faction::Black,
        _ if round <= balance.opening_red_rounds => Faction::Red,
        _ => ROTATION[round as usize % ROTATION.len()],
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

pub fn active_spawn_points(round: u32, balance: &WaveBalance) -> usize {
    balance
        .spawn_point_unlock_rounds
        .iter()
        .filter(|unlock| round >= **unlock)
        .count()
        .max(1)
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

fn split_into_assaults(
    units: Vec<EnemySpec>,
    spawn_points: usize,
    balance: &WaveBalance,
    rng: &mut GameRng,
) -> Vec<Assault> {
    if units.is_empty() {
        return Vec::new();
    }
    let spawn_points = spawn_points.max(1);
    let count = units
        .len()
        .div_ceil(balance.units_per_assault.max(1))
        .max(spawn_points.min(units.len()));
    let offset = rng.below(spawn_points);
    let mut assaults: Vec<Assault> = (0..count)
        .map(|index| Assault {
            spawn_point: (offset + index) % spawn_points,
            units: Vec::new(),
        })
        .collect();
    for (index, spec) in units.into_iter().enumerate() {
        assaults[index % count].units.push(spec);
    }
    assaults
}

fn takes_a_role(spec: &EnemySpec) -> bool {
    spec.kind != UnitKind::Monk
}

pub fn draw_roles(units: &[EnemySpec], shares: RoleShares, rng: &mut GameRng) -> Vec<Role> {
    let mut roles: Vec<Role> = units
        .iter()
        .map(|spec| {
            if spec.boss {
                Role::Besieger
            } else {
                Role::Common
            }
        })
        .collect();
    let mut candidates: Vec<usize> = (0..units.len())
        .filter(|index| !units[*index].boss && takes_a_role(&units[*index]))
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

fn assign_roles(assaults: &mut [Assault], shares: RoleShares, rng: &mut GameRng) {
    let units: Vec<EnemySpec> = assaults
        .iter()
        .flat_map(|assault| assault.units.iter().copied())
        .collect();
    let mut roles = draw_roles(&units, shares, rng).into_iter();
    for spec in assaults
        .iter_mut()
        .flat_map(|assault| assault.units.iter_mut())
    {
        spec.role = roles.next().unwrap_or_default();
    }
}

pub fn plan_wave(round: u32, balance: &WaveBalance, rng: &mut GameRng) -> WavePlan {
    plan_wave_for(round, faction_for_round(round, balance), balance, rng)
}

pub fn plan_wave_for(
    round: u32,
    faction: Faction,
    balance: &WaveBalance,
    rng: &mut GameRng,
) -> WavePlan {
    let round = round.max(1);
    let kind = wave_kind(round, balance);
    let mut units = Vec::new();
    if kind == WaveKind::Boss {
        units.push(EnemySpec::boss(balance.boss_kind));
    }
    units.extend(buy_wave(
        round_budget(round, balance),
        faction,
        round,
        balance,
        rng,
    ));
    let total_points = points_of(&units, balance);
    let mut assaults =
        split_into_assaults(units, active_spawn_points(round, balance), balance, rng);
    assign_roles(&mut assaults, balance.roles(faction), rng);
    WavePlan {
        round,
        faction,
        kind,
        assaults,
        total_points,
    }
}

pub fn assault_entry_delay(assault_index: usize, balance: &WaveBalance) -> f32 {
    assault_index as f32 * balance.assault_interval_secs
}

pub fn enemy_health_multiplier(round: u32, balance: &WaveBalance) -> f32 {
    1.0 + balance.health_growth_per_round * round.saturating_sub(1) as f32
}

pub fn enemy_modifiers(spec: EnemySpec, round: u32, balance: &WaveBalance) -> EnemyModifiers {
    let rank = if spec.boss {
        balance.boss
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

pub fn preview_highlight(round: u32, balance: &WaveBalance) -> Option<PreviewHighlight> {
    if (balance.boss_announce_round..=balance.boss_round).contains(&round) {
        Some(PreviewHighlight::Boss)
    } else if balance.elite_rounds.contains(&round) {
        Some(PreviewHighlight::Elite)
    } else {
        None
    }
}

pub fn enemy_faction(spec: EnemySpec, wave_faction: Faction) -> Faction {
    if spec.elite || spec.boss {
        Faction::Black
    } else {
        wave_faction
    }
}

pub fn room_for_enemies(alive: usize, cap: usize) -> usize {
    cap.saturating_sub(alive)
}

pub fn admit_assault(assault: &Assault, alive: usize, cap: usize) -> (Assault, Assault) {
    let entering = room_for_enemies(alive, cap).min(assault.units.len());
    let (now, later) = assault.units.split_at(entering);
    let part = |units: &[EnemySpec]| Assault {
        spawn_point: assault.spawn_point,
        units: units.to_vec(),
    };
    (part(now), part(later))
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
    pub spawn_points: Vec<usize>,
    pub highlight: Option<PreviewHighlight>,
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
    (!spec.boss, !spec.elite, kind)
}

pub fn wave_preview(plan: &WavePlan, balance: &WaveBalance) -> WavePreview {
    let mut entries: Vec<PreviewEntry> = Vec::new();
    for spec in plan.units().map(|spec| spec.without_role()) {
        match entries.iter_mut().find(|entry| entry.spec == spec) {
            Some(entry) => entry.count += 1,
            None => entries.push(PreviewEntry { spec, count: 1 }),
        }
    }
    entries.sort_by_key(|entry| preview_order(&entry.spec));
    let mut spawn_points: Vec<usize> = plan.assaults.iter().map(|g| g.spawn_point).collect();
    spawn_points.sort_unstable();
    spawn_points.dedup();
    WavePreview {
        round: plan.round,
        faction: plan.faction,
        entries,
        spawn_points,
        highlight: preview_highlight(plan.round, balance),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAST_ROUND: u32 = 15;

    fn balance() -> WaveBalance {
        WaveBalance::default()
    }

    fn assert_close(actual: f32, expected: f32) {
        assert!(
            (actual - expected).abs() < 1e-3,
            "expected {expected}, got {actual}"
        );
    }

    fn plan(round: u32, seed: u64) -> WavePlan {
        plan_wave(round, &balance(), &mut GameRng::seeded(seed))
    }

    #[test]
    fn budget_grows_thirty_percent_until_round_seven() {
        let b = balance();
        assert_close(round_budget(1, &b), 10.0);
        assert_close(round_budget(2, &b), 13.0);
        assert_close(round_budget(3, &b), 16.9);
        assert_close(round_budget(4, &b), 21.97);
        assert_close(round_budget(7, &b), 48.26809);
    }

    #[test]
    fn budget_grows_by_eight_after_round_seven() {
        let b = balance();
        assert_close(round_budget(8, &b), 56.26809);
        assert_close(round_budget(9, &b), 64.26809);
        assert_close(round_budget(12, &b), 88.26809);
        assert_close(round_budget(13, &b), 96.26809);
    }

    #[test]
    fn elite_rounds_get_twenty_percent_more_budget() {
        let b = balance();
        assert_close(round_budget(5, &b), 28.561 * 1.2);
        assert_close(round_budget(10, &b), 72.26809 * 1.2);
        assert_eq!(wave_kind(5, &b), WaveKind::Elite);
        assert_eq!(wave_kind(10, &b), WaveKind::Elite);
    }

    #[test]
    fn breather_rounds_get_twenty_percent_less_budget() {
        let b = balance();
        assert_close(round_budget(6, &b), 37.1293 * 0.8);
        assert_close(round_budget(11, &b), 80.26809 * 0.8);
        assert_eq!(wave_kind(6, &b), WaveKind::Breather);
        assert_eq!(wave_kind(11, &b), WaveKind::Breather);
    }

    #[test]
    fn round_before_boss_is_lighter() {
        let b = balance();
        assert_close(round_budget(14, &b), 104.26809 * 0.9);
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
    fn spawn_points_unlock_by_round() {
        let b = balance();
        for round in 1..=5 {
            assert_eq!(active_spawn_points(round, &b), 1);
        }
        for round in 6..=10 {
            assert_eq!(active_spawn_points(round, &b), 2);
        }
        for round in 11..=LAST_ROUND {
            assert_eq!(active_spawn_points(round, &b), 3);
        }
    }

    #[test]
    fn assaults_use_only_active_spawn_points() {
        let b = balance();
        for round in 1..=LAST_ROUND {
            for seed in 0..10 {
                let wave = plan(round, seed);
                let active = active_spawn_points(round, &b);
                for assault in &wave.assaults {
                    assert!(assault.spawn_point < active);
                    assert!(!assault.units.is_empty());
                }
                if wave.unit_count() >= active {
                    for point in 0..active {
                        assert!(wave.assaults.iter().any(|g| g.spawn_point == point));
                    }
                }
            }
        }
    }

    #[test]
    fn large_waves_are_split_into_spaced_assaults() {
        let b = balance();
        let wave = plan(13, 1);
        assert!(wave.assaults.len() > 1);
        for assault in &wave.assaults {
            assert!(assault.units.len() <= b.units_per_assault);
        }
        assert_close(assault_entry_delay(0, &b), 0.0);
        assert_close(assault_entry_delay(2, &b), 20.0);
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
        assert_eq!(wave.kind, WaveKind::Boss);
        assert_eq!(wave.faction, Faction::Black);
        let bosses: Vec<&EnemySpec> = wave.units().filter(|s| s.boss).collect();
        assert_eq!(bosses.len(), 1);
        assert_eq!(bosses[0].kind, UnitKind::Lancer);
        assert!(wave.assaults[0].units.iter().any(|s| s.boss));
        let escort_points = wave.total_points - b.boss_points;
        let escort_budget = round_budget(14, &b) * 0.6;
        assert!(escort_points <= escort_budget + 1e-3);
        assert!(escort_points > escort_budget - b.warrior.points);
        assert!(wave.unit_count() > 5);
    }

    #[test]
    fn boss_is_bigger_and_much_stronger() {
        let b = balance();
        let mods = enemy_modifiers(EnemySpec::boss(UnitKind::Lancer), 15, &b);
        assert_close(mods.scale, 1.6);
        assert!(mods.health > b.elite.health * 2.0);
        assert!(mods.damage > b.elite.damage);
    }

    #[test]
    fn no_boss_outside_the_final_round() {
        for round in 1..LAST_ROUND {
            assert!(!plan(round, 5).units().any(|s| s.boss));
        }
    }

    #[test]
    fn health_grows_six_percent_per_round() {
        let b = balance();
        assert_close(enemy_health_multiplier(1, &b), 1.0);
        assert_close(enemy_health_multiplier(2, &b), 1.06);
        assert_close(enemy_health_multiplier(11, &b), 1.6);
        let elite = enemy_modifiers(EnemySpec::elite(UnitKind::Warrior), 11, &b);
        assert_close(elite.health, 4.0 * 1.6);
    }

    #[test]
    fn gold_is_proportional_to_points() {
        let b = balance();
        assert_eq!(gold_for_kill(2.0, &b), 2);
        assert_eq!(gold_for_kill(6.0, &b), 6);
        assert!(gold_for_kill(0.1, &b) >= 1);
    }

    #[test]
    fn alive_enemy_cap_defaults_to_eighty() {
        assert_eq!(balance().max_alive_enemies, 80);
    }

    #[test]
    fn preview_highlights_elite_and_boss() {
        let b = balance();
        assert_eq!(preview_highlight(5, &b), Some(PreviewHighlight::Elite));
        assert_eq!(preview_highlight(10, &b), Some(PreviewHighlight::Elite));
        assert_eq!(preview_highlight(12, &b), None);
        for round in 13..=15 {
            assert_eq!(preview_highlight(round, &b), Some(PreviewHighlight::Boss));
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
            enemy_faction(EnemySpec::boss(UnitKind::Lancer), Faction::Yellow),
            Faction::Black
        );
    }

    #[test]
    fn assault_beyond_the_alive_cap_waits_for_room() {
        let assault = Assault {
            spawn_point: 1,
            units: vec![EnemySpec::regular(UnitKind::Warrior); 6],
        };
        let (now, later) = admit_assault(&assault, 76, 80);
        assert_eq!(now.units.len(), 4);
        assert_eq!(later.units.len(), 2);
        assert_eq!(later.spawn_point, 1);
        let (now, later) = admit_assault(&assault, 0, 80);
        assert_eq!((now.units.len(), later.units.len()), (6, 0));
        let (now, later) = admit_assault(&assault, 85, 80);
        assert_eq!((now.units.len(), later.units.len()), (0, 6));
    }

    #[test]
    fn preview_counts_every_planned_enemy() {
        let b = balance();
        for round in 1..=LAST_ROUND {
            let wave = plan(round, 9);
            let preview = wave_preview(&wave, &b);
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

    #[test]
    fn preview_lists_the_entry_points_in_use() {
        let b = balance();
        assert_eq!(wave_preview(&plan(3, 1), &b).spawn_points, vec![0]);
        assert_eq!(wave_preview(&plan(7, 1), &b).spawn_points, vec![0, 1]);
        assert_eq!(wave_preview(&plan(12, 1), &b).spawn_points, vec![0, 1, 2]);
    }

    fn role_share(faction: Faction, round: u32, role: Role) -> f32 {
        let (mut picked, mut total) = (0, 0);
        for seed in 0..40 {
            let wave = plan_wave_for(round, faction, &balance(), &mut GameRng::seeded(seed));
            for spec in wave.units().filter(|s| !s.boss && s.kind != UnitKind::Monk) {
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
            let boss = wave.units().find(|s| s.boss).unwrap();
            assert_eq!(boss.role, Role::Besieger);
        }
        let units = [EnemySpec::boss(UnitKind::Lancer)];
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
        let preview = wave_preview(&wave, &b);
        let looks: Vec<EnemySpec> = preview.entries.iter().map(|e| e.spec).collect();
        let mut unique = looks.clone();
        unique.dedup();
        assert_eq!(looks, unique);
        assert_eq!(preview.unit_count(), wave.unit_count());
    }

    #[test]
    fn preview_puts_boss_then_elites_first() {
        let b = balance();
        let preview = wave_preview(&plan(15, 2), &b);
        assert!(preview.entries[0].spec.boss);
        assert_eq!(preview.entries[0].count, 1);
        let elite = wave_preview(&plan(10, 2), &b);
        assert!(elite.entries[0].spec.elite);
        assert_eq!(elite.highlight, Some(PreviewHighlight::Elite));
    }
}
