use bevy::prelude::*;

use crate::board::influence::UpgradeBoost;
use crate::core::balance::Balance;
use crate::core::rng::GameRng;
use crate::core::text::percent;
use crate::game::GameSet;
use crate::rounds::waves::WaveKind;
use crate::units::Team;
use crate::units::appearance::{Appearance, overlaid, sync_facing};
use crate::units::battle_fx::HitFlash;
use crate::units::burning::Burning;
use crate::units::combat::{Health, despawn_dead};
use crate::units::damage_guard::ArrowGuard;
use crate::units::decree_effects::{DeathTrigger, DeathTriggerQueue};
use crate::units::troops::TroopHealing;
use crate::world::map::TILE;

pub struct TraitsPlugin;

impl Plugin for TraitsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedUpdate, equip_trait_bearers.before(GameSet::Ai))
            .add_systems(FixedUpdate, profane_troop_healing.in_set(GameSet::Ai))
            .add_systems(FixedUpdate, regenerate_bearers.in_set(GameSet::Combat))
            .add_systems(
                FixedUpdate,
                queue_vengeful_blasts
                    .in_set(GameSet::Cleanup)
                    .before(despawn_dead),
            );
    }
}

pub struct TraitsViewPlugin;

impl Plugin for TraitsViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, tint_trait_bearers.after(sync_facing));
    }
}

pub const MAX_WAVE_TRAITS: usize = 5;
pub const MAX_PERMANENT_TRAITS: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WaveTrait {
    Armored,
    Vengeful,
    Regenerating,
    Swift,
    Profane,
    Miserly,
}

impl WaveTrait {
    pub const ALL: [Self; 6] = [
        Self::Armored,
        Self::Vengeful,
        Self::Regenerating,
        Self::Swift,
        Self::Profane,
        Self::Miserly,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Armored => "Blindada",
            Self::Vengeful => "Vingativa",
            Self::Regenerating => "Regenerante",
            Self::Swift => "Veloz",
            Self::Profane => "Profana",
            Self::Miserly => "Miserável",
        }
    }

    pub fn rule(self, balance: &TraitBalance) -> String {
        match self {
            Self::Armored => format!(
                "Recebe {}% menos dano de arqueiros e Torres",
                percent(balance.armored_reduction)
            ),
            Self::Vengeful => format!(
                "Explode ao morrer: {} de dano às tropas próximas",
                balance.vengeful_damage.round()
            ),
            Self::Regenerating => format!(
                "Recupera {}% da vida por segundo",
                percent(balance.regenerating_per_sec)
            ),
            Self::Swift => format!(
                "+{}% de velocidade e de cadência",
                percent(balance.swift_bonus)
            ),
            Self::Profane => format!(
                "A cura das suas tropas vale {}%",
                percent(balance.profane_healing)
            ),
            Self::Miserly => "Abates não pagam ouro".to_string(),
        }
    }

    pub fn icon_path(self) -> &'static str {
        match self {
            Self::Armored => "tiny_swords/UI Elements/UI Elements/Icons/Icon_06.png",
            Self::Vengeful => "tiny_swords/UI Elements/UI Elements/Icons/Icon_05.png",
            Self::Regenerating => "tiny_swords/UI Elements/UI Elements/Icons/Icon_04.png",
            Self::Swift => "tiny_swords/UI Elements/UI Elements/Icons/Icon_07.png",
            Self::Profane => "tiny_swords/UI Elements/UI Elements/Icons/Icon_09.png",
            Self::Miserly => "tiny_swords/UI Elements/UI Elements/Icons/Icon_03.png",
        }
    }

    pub fn tint(self) -> Color {
        match self {
            Self::Armored => Color::srgb(0.62, 0.78, 1.0),
            Self::Vengeful => Color::srgb(1.0, 0.58, 0.35),
            Self::Regenerating => Color::srgb(0.6, 1.0, 0.6),
            Self::Swift => Color::srgb(1.0, 0.95, 0.45),
            Self::Profane => Color::srgb(0.78, 0.55, 0.95),
            Self::Miserly => Color::srgb(0.66, 0.62, 0.56),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TraitBalance {
    pub armored_reduction: f32,
    pub vengeful_damage: f32,
    pub vengeful_radius: f32,
    pub regenerating_per_sec: f32,
    pub swift_bonus: f32,
    pub profane_healing: f32,
    pub elite_traits: usize,
}

impl Default for TraitBalance {
    fn default() -> Self {
        Self {
            armored_reduction: 0.5,
            vengeful_damage: 18.0,
            vengeful_radius: 1.2 * TILE,
            regenerating_per_sec: 0.01,
            swift_bonus: 0.25,
            profane_healing: 0.5,
            elite_traits: 1,
        }
    }
}

fn fill_free_slot(slots: &mut [Option<WaveTrait>], wave_trait: WaveTrait) {
    if let Some(free) = slots.iter_mut().find(|slot| slot.is_none()) {
        *free = Some(wave_trait);
    }
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PermanentTraits([Option<WaveTrait>; MAX_PERMANENT_TRAITS]);

impl PermanentTraits {
    pub const NONE: Self = Self([None; MAX_PERMANENT_TRAITS]);

    pub fn add(&mut self, wave_trait: WaveTrait) {
        if !self.has(wave_trait) {
            fill_free_slot(&mut self.0, wave_trait);
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = WaveTrait> + '_ {
        self.0.iter().flatten().copied()
    }

    pub fn has(&self, wave_trait: WaveTrait) -> bool {
        self.iter().any(|own| own == wave_trait)
    }

    pub fn is_empty(&self) -> bool {
        self.iter().next().is_none()
    }

    pub fn is_full(&self) -> bool {
        self.0.iter().all(Option::is_some)
    }
}

#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WaveTraits {
    drawn: [Option<WaveTrait>; MAX_WAVE_TRAITS],
    permanent: PermanentTraits,
}

impl WaveTraits {
    pub const NONE: Self = Self {
        drawn: [None; MAX_WAVE_TRAITS],
        permanent: PermanentTraits::NONE,
    };

    pub fn with_permanent(self, permanent: PermanentTraits) -> Self {
        Self { permanent, ..self }
    }

    pub fn drawn(&self) -> impl Iterator<Item = WaveTrait> + '_ {
        self.drawn.iter().flatten().copied()
    }

    pub fn one(wave_trait: WaveTrait) -> Self {
        Self::NONE.with(wave_trait)
    }

    pub fn with(mut self, wave_trait: WaveTrait) -> Self {
        if !self.has(wave_trait) && self.room() > 0 {
            fill_free_slot(&mut self.drawn, wave_trait);
        }
        self
    }

    pub fn iter(&self) -> impl Iterator<Item = WaveTrait> + '_ {
        self.drawn()
            .chain(self.only_permanent())
            .take(MAX_WAVE_TRAITS)
    }

    pub fn room(&self) -> usize {
        MAX_WAVE_TRAITS - self.len()
    }

    pub fn free_traits(&self) -> Vec<WaveTrait> {
        match self.room() {
            0 => Vec::new(),
            _ => WaveTrait::ALL
                .into_iter()
                .filter(|wave_trait| !self.has(*wave_trait))
                .collect(),
        }
    }

    pub fn only_permanent(&self) -> impl Iterator<Item = WaveTrait> + '_ {
        self.permanent
            .iter()
            .filter(|wave_trait| self.drawn().all(|own| own != *wave_trait))
    }

    pub fn has(&self, wave_trait: WaveTrait) -> bool {
        self.iter().any(|own| own == wave_trait)
    }

    pub fn len(&self) -> usize {
        self.iter().count()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn tint(&self) -> Option<Color> {
        let mut tints = self.drawn().map(|wave_trait| wave_trait.tint());
        let first = tints.next()?;
        Some(tints.fold(first, |mixed, tint| mixed.mix(&tint, 0.5)))
    }
}

pub fn has_trait(traits: Option<&WaveTraits>, wave_trait: WaveTrait) -> bool {
    traits.is_some_and(|traits| traits.has(wave_trait))
}

pub fn draw_traits(count: usize, taken: WaveTraits, rng: &mut GameRng) -> WaveTraits {
    let mut pool: Vec<WaveTrait> = WaveTrait::ALL
        .into_iter()
        .filter(|wave_trait| !taken.has(*wave_trait))
        .collect();
    let mut drawn = WaveTraits::NONE;
    for _ in 0..count.min(MAX_WAVE_TRAITS).min(pool.len()) {
        drawn = drawn.with(pool.remove(rng.below(pool.len())));
    }
    drawn
}

pub fn draw_extra_traits(
    count: usize,
    mut pool: Vec<WaveTrait>,
    rng: &mut GameRng,
) -> Option<Vec<WaveTrait>> {
    (pool.len() >= count).then(|| {
        (0..count)
            .map(|_| pool.remove(rng.below(pool.len())))
            .collect()
    })
}

pub fn fixed_wave_traits(kind: WaveKind, balance: &TraitBalance, rng: &mut GameRng) -> WaveTraits {
    match kind {
        WaveKind::Elite => draw_traits(balance.elite_traits, WaveTraits::NONE, rng),
        _ => WaveTraits::NONE,
    }
}

pub fn trait_boost(traits: WaveTraits, balance: &TraitBalance) -> Option<UpgradeBoost> {
    traits.has(WaveTrait::Swift).then(|| UpgradeBoost {
        speed: balance.swift_bonus,
        cadence: balance.swift_bonus,
        ..default()
    })
}

pub fn trait_guard(traits: WaveTraits, balance: &TraitBalance) -> Option<ArrowGuard> {
    traits
        .has(WaveTrait::Armored)
        .then_some(ArrowGuard(balance.armored_reduction))
}

pub fn trait_regenerated(health: Health, per_sec: f32, dt: f32) -> Health {
    if health.is_dead() {
        return health;
    }
    Health {
        current: (health.current + health.max * per_sec * dt).min(health.max),
        max: health.max,
    }
}

pub fn vengeful_blast(at: Vec2, balance: &TraitBalance) -> DeathTrigger {
    DeathTrigger::Explosion {
        at,
        damage: balance.vengeful_damage,
        radius: balance.vengeful_radius,
        target: Team::Player,
        origin: None,
    }
}

pub fn troop_healing(profaned: bool, balance: &TraitBalance) -> TroopHealing {
    TroopHealing {
        factor: if profaned {
            balance.profane_healing
        } else {
            1.0
        },
        ..TroopHealing::default()
    }
}

pub fn resting_tint(base: Color, traits: Option<&WaveTraits>) -> Color {
    traits
        .and_then(WaveTraits::tint)
        .map_or(base, |tint| overlaid(base, tint))
}

pub fn tint_to_apply(current: Color, base: Color, traits: &WaveTraits) -> Option<Color> {
    traits
        .tint()
        .map(|tint| overlaid(base, tint))
        .filter(|tint| *tint != current)
}

fn equip_trait_bearers(
    mut commands: Commands,
    balance: Res<Balance>,
    bearers: Query<(Entity, &WaveTraits), Changed<WaveTraits>>,
) {
    for (entity, traits) in &bearers {
        let mut bearer = commands.entity(entity);
        if let Some(boost) = trait_boost(*traits, &balance.traits) {
            bearer.insert(boost);
        }
        if let Some(guard) = trait_guard(*traits, &balance.traits) {
            bearer.insert(guard);
        }
    }
}

fn profane_troop_healing(
    balance: Res<Balance>,
    bearers: Query<(&WaveTraits, &Health)>,
    mut healing: ResMut<TroopHealing>,
) {
    let profaned = bearers
        .iter()
        .any(|(traits, health)| traits.has(WaveTrait::Profane) && !health.is_dead());
    let wanted = troop_healing(profaned, &balance.traits).factor;
    if healing.factor != wanted {
        healing.factor = wanted;
    }
}

fn regenerate_bearers(
    time: Res<Time>,
    balance: Res<Balance>,
    healing: Res<TroopHealing>,
    mut bearers: Query<(&WaveTraits, &mut Health)>,
) {
    if healing.halted {
        return;
    }
    let per_sec = balance.traits.regenerating_per_sec;
    let dt = time.delta_secs();
    for (traits, mut health) in &mut bearers {
        if traits.has(WaveTrait::Regenerating) && health.is_wounded() && !health.is_dead() {
            *health = trait_regenerated(*health, per_sec, dt);
        }
    }
}

fn queue_vengeful_blasts(
    balance: Res<Balance>,
    mut queue: ResMut<DeathTriggerQueue>,
    bearers: Query<(&WaveTraits, &Health, &Transform)>,
) {
    for (traits, health, transform) in &bearers {
        if traits.has(WaveTrait::Vengeful) && health.is_dead() {
            let at = transform.translation.truncate();
            queue.push(vengeful_blast(at, &balance.traits), &balance.limits);
        }
    }
}

type Unscathed = (Without<HitFlash>, Without<Burning>);

pub fn tint_trait_bearers(mut bearers: Query<(&WaveTraits, &Appearance, &mut Sprite), Unscathed>) {
    for (traits, appearance, mut sprite) in &mut bearers {
        if let Some(tint) = tint_to_apply(sprite.color, appearance.look.tint, traits) {
            sprite.color = tint;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::specializations::{KillBonus, SplashShots};
    use crate::buildings::BuildingKind;
    use crate::cards::decrees::{Decree, Decrees};
    use crate::core::balance::Balance;
    use crate::core::sim::Sim;
    use crate::economy::Treasury;
    use crate::economy::bounty::RoundGold;
    use crate::rounds::spawn_wave_enemies;
    use crate::rounds::waves::EnemySpec;
    use crate::units::appearance::Look;
    use crate::units::combat::{DamageScale, Health, LastAttacker};
    use crate::units::decree_effects::DeathTriggerStats;
    use crate::units::{Faction, UnitKind};

    const KINDS: [UnitKind; 4] = [
        UnitKind::Warrior,
        UnitKind::Lancer,
        UnitKind::Archer,
        UnitKind::Monk,
    ];

    fn still_sim() -> Sim {
        Sim::with_balance(|b| {
            for kind in KINDS {
                b.unit_mut(kind).speed = 0.0;
            }
        })
    }

    fn bearer(sim: &mut Sim, kind: UnitKind, tile: IVec2, traits: WaveTraits) -> Entity {
        let enemy = sim.spawn_enemy(kind, tile);
        sim.world_mut().entity_mut(enemy).insert(traits);
        enemy
    }

    fn sturdy(sim: &mut Sim, unit: Entity) {
        sim.edit::<Health>(unit, |h| *h = Health::full(1000.0));
    }

    fn harmless(sim: &mut Sim, unit: Entity) {
        sim.world_mut().entity_mut(unit).insert(DamageScale(0.0));
    }

    fn lost(sim: &Sim, unit: Entity) -> f32 {
        let health = sim.get::<Health>(unit);
        health.max - health.current
    }

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-2
    }

    fn armored() -> WaveTraits {
        WaveTraits::one(WaveTrait::Armored)
    }

    fn health_lost_to_troop(attacker: UnitKind, traits: WaveTraits) -> f32 {
        let mut sim = still_sim();
        let troop = sim.spawn_player(attacker, IVec2::new(10, 10));
        sturdy(&mut sim, troop);
        let tile = match attacker {
            UnitKind::Archer => IVec2::new(14, 10),
            _ => IVec2::new(11, 10),
        };
        let enemy = bearer(&mut sim, UnitKind::Warrior, tile, traits);
        sturdy(&mut sim, enemy);
        sim.run_secs(4.0);
        lost(&sim, enemy)
    }

    fn health_lost_to_tower(traits: WaveTraits) -> f32 {
        let mut sim = still_sim();
        sim.spawn_building(BuildingKind::Tower, IVec2::new(12, 6));
        let enemy = bearer(&mut sim, UnitKind::Warrior, IVec2::new(15, 6), traits);
        sturdy(&mut sim, enemy);
        harmless(&mut sim, enemy);
        sim.run_secs(4.0);
        lost(&sim, enemy)
    }

    fn health_lost_to_fire_around(traits: WaveTraits) -> f32 {
        let mut sim = still_sim();
        let archer = sim.spawn_player(UnitKind::Archer, IVec2::new(10, 10));
        sturdy(&mut sim, archer);
        sim.world_mut().entity_mut(archer).insert(SplashShots {
            radius: 2.0 * TILE,
            fraction: 0.5,
        });
        let target = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(14, 10));
        sturdy(&mut sim, target);
        let bystander = bearer(&mut sim, UnitKind::Warrior, IVec2::new(14, 11), traits);
        sturdy(&mut sim, bystander);
        sim.run_secs(4.0);
        lost(&sim, bystander)
    }

    #[test]
    fn armored_enemies_lose_half_to_arrows_and_the_same_to_melee_blows() {
        let plain_arrows = health_lost_to_troop(UnitKind::Archer, WaveTraits::NONE);
        let armored_arrows = health_lost_to_troop(UnitKind::Archer, armored());
        assert!(plain_arrows > 0.0);
        assert!(
            close(armored_arrows, plain_arrows * 0.5),
            "{armored_arrows} vs {plain_arrows}"
        );
        let plain_blows = health_lost_to_troop(UnitKind::Warrior, WaveTraits::NONE);
        assert!(plain_blows > 0.0);
        assert_eq!(
            health_lost_to_troop(UnitKind::Warrior, armored()),
            plain_blows
        );
    }

    #[test]
    fn armored_enemies_lose_half_to_towers_and_to_the_area_damage_of_arrows() {
        let plain_tower = health_lost_to_tower(WaveTraits::NONE);
        let armored_tower = health_lost_to_tower(armored());
        assert!(plain_tower > 0.0);
        assert!(
            close(armored_tower, plain_tower * 0.5),
            "{armored_tower} vs {plain_tower}"
        );
        let plain_fire = health_lost_to_fire_around(WaveTraits::NONE);
        let armored_fire = health_lost_to_fire_around(armored());
        assert!(plain_fire > 0.0);
        assert!(
            close(armored_fire, plain_fire * 0.5),
            "{armored_fire} vs {plain_fire}"
        );
    }

    #[test]
    fn a_vengeful_enemy_hurts_the_troop_beside_it_when_it_dies() {
        let mut sim = still_sim();
        let troop = sim.spawn_player(UnitKind::Warrior, IVec2::new(10, 10));
        let far_troop = sim.spawn_player(UnitKind::Warrior, IVec2::new(15, 10));
        let vengeful = bearer(
            &mut sim,
            UnitKind::Warrior,
            IVec2::new(11, 10),
            WaveTraits::one(WaveTrait::Vengeful),
        );
        let comrade = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(11, 11));
        for unit in [troop, far_troop, vengeful, comrade] {
            harmless(&mut sim, unit);
        }
        sim.step();
        sim.edit::<Health>(vengeful, |h| h.current = 0.0);
        sim.run_secs(0.2);
        assert!(!sim.is_alive(vengeful));
        let blast = sim.resource::<Balance>().traits.vengeful_damage;
        assert!(close(lost(&sim, troop), blast), "{}", lost(&sim, troop));
        assert_eq!(lost(&sim, far_troop), 0.0);
        assert_eq!(lost(&sim, comrade), 0.0);
    }

    #[test]
    fn a_common_enemy_does_not_explode() {
        let mut sim = still_sim();
        let troop = sim.spawn_player(UnitKind::Warrior, IVec2::new(10, 10));
        let enemy = bearer(
            &mut sim,
            UnitKind::Warrior,
            IVec2::new(11, 10),
            WaveTraits::NONE,
        );
        harmless(&mut sim, troop);
        harmless(&mut sim, enemy);
        sim.step();
        sim.edit::<Health>(enemy, |h| h.current = 0.0);
        sim.run_secs(0.2);
        assert_eq!(lost(&sim, troop), 0.0);
    }

    #[test]
    fn vengeful_blasts_respect_the_chain_reaction_cap_per_step() {
        let mut sim = Sim::with_balance(|b| {
            b.limits.max_death_triggers_per_step = 2;
            for kind in KINDS {
                b.unit_mut(kind).speed = 0.0;
            }
        });
        let doomed: Vec<Entity> = (0..10)
            .map(|n| {
                bearer(
                    &mut sim,
                    UnitKind::Warrior,
                    IVec2::new(4 + n, 6),
                    WaveTraits::one(WaveTrait::Vengeful),
                )
            })
            .collect();
        sim.step();
        for unit in doomed {
            sim.edit::<Health>(unit, |h| h.current = 0.0);
        }
        sim.run_secs(0.5);
        let stats = sim.resource::<DeathTriggerStats>();
        assert_eq!(stats.fired, 10);
        assert_eq!(stats.peak_per_step, 2);
    }

    #[test]
    fn a_regenerating_enemy_recovers_a_share_of_its_health_each_second() {
        let mut sim = still_sim();
        let regenerating = bearer(
            &mut sim,
            UnitKind::Warrior,
            IVec2::new(11, 10),
            WaveTraits::one(WaveTrait::Regenerating),
        );
        let common = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(11, 14));
        for unit in [regenerating, common] {
            sim.edit::<Health>(unit, |h| {
                *h = Health {
                    current: 400.0,
                    max: 1000.0,
                }
            });
        }
        sim.run_secs(2.0);
        let per_sec = sim.resource::<Balance>().traits.regenerating_per_sec;
        let recovered = sim.get::<Health>(regenerating).current - 400.0;
        assert!(
            (recovered - 1000.0 * per_sec * 2.0).abs() < 1.0,
            "{recovered}"
        );
        assert_eq!(sim.get::<Health>(common).current, 400.0);
        sim.run_secs(60.0);
        assert_eq!(sim.get::<Health>(regenerating).current, 1000.0);
    }

    fn walked_in_two_secs(traits: WaveTraits) -> f32 {
        let mut sim = Sim::new();
        let enemy = bearer(&mut sim, UnitKind::Warrior, IVec2::new(30, 10), traits);
        sim.step();
        let start = sim.pos(enemy);
        sim.walk_to(enemy, start - Vec2::X * 20.0 * TILE);
        sim.run_secs(2.0);
        start.distance(sim.pos(enemy))
    }

    fn damage_dealt_in_ten_secs(traits: WaveTraits) -> f32 {
        let mut sim = still_sim();
        let troop = sim.spawn_player(UnitKind::Warrior, IVec2::new(10, 10));
        sturdy(&mut sim, troop);
        harmless(&mut sim, troop);
        bearer(&mut sim, UnitKind::Warrior, IVec2::new(11, 10), traits);
        sim.run_secs(10.5);
        lost(&sim, troop)
    }

    #[test]
    fn a_swift_enemy_walks_and_strikes_a_quarter_faster_than_a_common_one() {
        let swift = WaveTraits::one(WaveTrait::Swift);
        let common_walk = walked_in_two_secs(WaveTraits::NONE);
        let swift_walk = walked_in_two_secs(swift);
        assert!(common_walk > 0.0);
        assert!(
            (swift_walk - common_walk * 1.25).abs() < 2.0,
            "{swift_walk} vs {common_walk}"
        );
        let common_damage = damage_dealt_in_ten_secs(WaveTraits::NONE);
        let swift_damage = damage_dealt_in_ten_secs(swift);
        assert!(common_damage > 0.0);
        let ratio = swift_damage / common_damage;
        assert!((1.15..=1.35).contains(&ratio), "{ratio}");
    }

    fn healed_by_a_monk(traits: WaveTraits) -> f32 {
        let mut sim = still_sim();
        let troop = sim.spawn_player(UnitKind::Warrior, IVec2::new(10, 10));
        sim.spawn_player(UnitKind::Monk, IVec2::new(9, 10));
        sim.edit::<Health>(troop, |h| {
            *h = Health {
                current: 100.0,
                max: 1000.0,
            }
        });
        let enemy = bearer(&mut sim, UnitKind::Warrior, IVec2::new(30, 10), traits);
        harmless(&mut sim, enemy);
        sim.run_secs(5.0);
        sim.get::<Health>(troop).current - 100.0
    }

    #[test]
    fn against_a_profane_wave_the_same_healing_recovers_half() {
        let plain = healed_by_a_monk(WaveTraits::NONE);
        let profane = healed_by_a_monk(WaveTraits::one(WaveTrait::Profane));
        assert!(plain > 0.0);
        assert!(close(profane, plain * 0.5), "{profane} vs {plain}");
    }

    fn enemy_healed_by_its_monk(traits: WaveTraits) -> f32 {
        let mut sim = still_sim();
        let enemy = bearer(&mut sim, UnitKind::Warrior, IVec2::new(30, 10), traits);
        sim.spawn_enemy(UnitKind::Monk, IVec2::new(31, 10));
        sim.edit::<Health>(enemy, |h| {
            *h = Health {
                current: 100.0,
                max: 1000.0,
            }
        });
        sim.run_secs(5.0);
        sim.get::<Health>(enemy).current - 100.0
    }

    #[test]
    fn a_profane_wave_does_not_cut_the_healing_of_its_own_enemies() {
        let plain = enemy_healed_by_its_monk(WaveTraits::NONE);
        let profane = enemy_healed_by_its_monk(WaveTraits::one(WaveTrait::Profane));
        assert!(plain > 0.0);
        assert!(close(profane, plain), "{profane} vs {plain}");
    }

    fn shield_from_a_monk(traits: WaveTraits) -> f32 {
        let mut sim = still_sim();
        sim.world_mut()
            .insert_resource(Decrees::with(&[Decree::Aegis]));
        let troop = sim.spawn_player(UnitKind::Warrior, IVec2::new(10, 10));
        sim.spawn_player(UnitKind::Monk, IVec2::new(9, 10));
        sturdy(&mut sim, troop);
        let enemy = bearer(&mut sim, UnitKind::Warrior, IVec2::new(30, 10), traits);
        harmless(&mut sim, enemy);
        sim.run_secs(5.0);
        sim.get::<crate::units::shield::Shield>(troop).amount
    }

    #[test]
    fn against_a_profane_wave_the_same_healing_makes_half_the_shield() {
        let plain = shield_from_a_monk(WaveTraits::NONE);
        let profane = shield_from_a_monk(WaveTraits::one(WaveTrait::Profane));
        assert!(plain > 0.0);
        assert!(close(profane, plain * 0.5), "{profane} vs {plain}");
    }

    fn gold_for_a_hunted_kill(traits: WaveTraits) -> (u32, u32) {
        let mut sim = still_sim();
        sim.world_mut()
            .insert_resource(Decrees::with(&[Decree::WarSpoils]));
        let hunter = sim.spawn_player(UnitKind::Archer, IVec2::new(2, 2));
        sim.world_mut().entity_mut(hunter).insert(KillBonus(3));
        let balance = sim.resource::<Balance>();
        let grid = sim.resource::<crate::core::grid::Grid>();
        let mut commands = sim.world_mut().commands();
        let spawned = spawn_wave_enemies(
            &mut commands,
            &grid,
            &balance,
            Faction::Red,
            traits,
            1,
            &[EnemySpec::regular(UnitKind::Warrior)],
        );
        sim.world_mut().flush();
        sim.step();
        let enemy = spawned.enemies[0].0;
        sim.world_mut()
            .entity_mut(enemy)
            .insert(LastAttacker(hunter));
        let before = sim.resource::<Treasury>().gold;
        sim.edit::<Health>(enemy, |h| h.current = 0.0);
        sim.step();
        assert!(!sim.is_alive(enemy));
        (
            sim.resource::<Treasury>().gold - before,
            sim.resource::<RoundGold>().from_kills,
        )
    }

    #[test]
    fn a_kill_in_a_miserly_wave_pays_no_gold_from_any_source() {
        let (paid, from_kills) = gold_for_a_hunted_kill(WaveTraits::NONE);
        assert!(paid > 3);
        assert_eq!(from_kills, paid);
        assert_eq!(
            gold_for_a_hunted_kill(WaveTraits::one(WaveTrait::Miserly)),
            (0, 0)
        );
    }

    #[test]
    fn a_wave_carries_each_trait_only_once() {
        let none = WaveTraits::NONE;
        assert!(none.is_empty());
        assert_eq!(none.tint(), None);
        let armored = WaveTraits::one(WaveTrait::Armored);
        assert_eq!(armored.with(WaveTrait::Armored).len(), 1);
        let both = armored.with(WaveTrait::Swift);
        assert_eq!(
            both.iter().collect::<Vec<_>>(),
            vec![WaveTrait::Armored, WaveTrait::Swift]
        );
        assert!(both.has(WaveTrait::Swift));
        assert!(!both.has(WaveTrait::Profane));
    }

    fn permanent(traits: &[WaveTrait]) -> PermanentTraits {
        let mut permanent = PermanentTraits::NONE;
        for wave_trait in traits {
            permanent.add(*wave_trait);
        }
        permanent
    }

    #[test]
    fn a_wave_joins_up_to_five_traits_without_repeating() {
        use WaveTrait::{Armored, Miserly, Profane, Regenerating, Swift};
        let drawn = WaveTraits::one(Armored).with(Swift);
        let five = drawn.with_permanent(permanent(&[Profane, Miserly, Regenerating]));
        assert_eq!(
            five.iter().collect::<Vec<_>>(),
            [Armored, Swift, Profane, Miserly, Regenerating]
        );
        let repeated = drawn.with_permanent(permanent(&[Swift, Miserly]));
        assert_eq!(
            repeated.iter().collect::<Vec<_>>(),
            [Armored, Swift, Miserly]
        );
        assert_eq!(repeated.only_permanent().collect::<Vec<_>>(), [Miserly]);
    }

    #[test]
    fn a_run_keeps_up_to_three_different_permanent_traits() {
        use WaveTrait::{Armored, Profane, Swift, Vengeful};
        let two = permanent(&[Armored, Armored, Swift]);
        assert_eq!(two.iter().collect::<Vec<_>>(), [Armored, Swift]);
        assert!(!two.is_full());
        let full = permanent(&[Armored, Swift, Profane, Vengeful]);
        assert!(full.is_full());
        assert!(!full.has(Vengeful));
    }

    #[test]
    fn the_tint_only_mixes_the_drawn_traits() {
        let ever = permanent(&[WaveTrait::Vengeful]);
        let armored = WaveTraits::one(WaveTrait::Armored);
        assert_eq!(armored.with_permanent(ever).tint(), armored.tint());
        assert_eq!(WaveTraits::NONE.with_permanent(ever).tint(), None);
    }

    #[test]
    fn every_trait_has_a_name_a_one_line_rule_an_icon_from_the_pack_and_its_own_tint() {
        let balance = TraitBalance::default();
        let mut names = Vec::new();
        let mut tints = Vec::new();
        for wave_trait in WaveTrait::ALL {
            let rule = wave_trait.rule(&balance);
            assert!(!rule.is_empty() && !rule.contains('\n'), "{wave_trait:?}");
            let path = std::path::Path::new("assets").join(wave_trait.icon_path());
            assert!(path.exists(), "{wave_trait:?}: {}", wave_trait.icon_path());
            assert!(!names.contains(&wave_trait.name()));
            names.push(wave_trait.name());
            let tint = wave_trait.tint().to_srgba();
            assert_ne!(tint, Color::WHITE.to_srgba());
            assert!(!tints.contains(&tint));
            tints.push(tint);
        }
    }

    #[test]
    fn rules_quote_the_balance_numbers() {
        let balance = TraitBalance::default();
        assert_eq!(
            WaveTrait::Armored.rule(&balance),
            "Recebe 50% menos dano de arqueiros e Torres"
        );
        assert_eq!(
            WaveTrait::Swift.rule(&balance),
            "+25% de velocidade e de cadência"
        );
        assert_eq!(
            WaveTrait::Profane.rule(&balance),
            "A cura das suas tropas vale 50%"
        );
    }

    #[test]
    fn drawn_traits_are_different_and_avoid_the_taken_ones() {
        let mut seen = std::collections::HashSet::new();
        for seed in 0..200 {
            let taken = WaveTraits::one(WaveTrait::Miserly);
            let drawn = draw_traits(2, taken, &mut GameRng::seeded(seed));
            assert_eq!(drawn.len(), 2);
            assert!(!drawn.has(WaveTrait::Miserly));
            assert_eq!(drawn, draw_traits(2, taken, &mut GameRng::seeded(seed)));
            seen.extend(drawn.iter());
        }
        assert_eq!(seen.len(), WaveTrait::ALL.len() - 1);
        assert!(draw_traits(0, WaveTraits::NONE, &mut GameRng::seeded(1)).is_empty());
    }

    #[test]
    fn only_elite_rounds_get_a_fixed_trait() {
        let balance = TraitBalance::default();
        let traits = |kind| fixed_wave_traits(kind, &balance, &mut GameRng::seeded(7)).len();
        assert_eq!(traits(WaveKind::Elite), 1);
        for kind in [
            WaveKind::Normal,
            WaveKind::Breather,
            WaveKind::Boss,
            WaveKind::Rematch,
        ] {
            assert_eq!(traits(kind), 0, "{kind:?}");
        }
    }

    fn worn(tint: Color) -> Appearance {
        Appearance {
            look: Look {
                tint,
                ..Look::of_unit(UnitKind::Warrior)
            },
            colors: Faction::Red,
        }
    }

    #[test]
    fn the_trait_tint_goes_over_the_tint_of_the_appearance() {
        let mut app = App::new();
        app.add_systems(Update, tint_trait_bearers);
        let traits = WaveTraits::one(WaveTrait::Vengeful);
        let bearer = app
            .world_mut()
            .spawn((traits, worn(Color::srgb(0.5, 0.5, 1.0)), Sprite::default()))
            .id();
        app.update();
        let shown = app.world().get::<Sprite>(bearer).unwrap().color.to_srgba();
        assert!((shown.red - 0.5).abs() < 1e-6);
        assert!((shown.green - 0.29).abs() < 1e-6);
        assert!((shown.blue - 0.35).abs() < 1e-6);
    }

    fn flash() -> HitFlash {
        HitFlash {
            remaining: 0.1,
            restore: Color::WHITE,
        }
    }

    #[test]
    fn the_trait_tint_returns_after_an_animation_swap_and_after_the_hit_flash() {
        let mut app = App::new();
        app.add_systems(Update, tint_trait_bearers);
        let traits = WaveTraits::one(WaveTrait::Armored);
        let tint = WaveTrait::Armored.tint();
        let plain = worn(Color::WHITE);
        let bearer = app
            .world_mut()
            .spawn((traits, plain, Sprite::default()))
            .id();
        let common = app
            .world_mut()
            .spawn((WaveTraits::NONE, plain, Sprite::default()))
            .id();
        let color = |app: &App, entity: Entity| app.world().get::<Sprite>(entity).unwrap().color;
        app.update();
        assert_eq!(color(&app, bearer), tint);
        assert_eq!(color(&app, common), Color::WHITE);
        app.world_mut().entity_mut(bearer).insert(Sprite::default());
        app.update();
        assert_eq!(color(&app, bearer), tint);
        let flashing = Sprite::from_color(Color::BLACK, Vec2::ONE);
        app.world_mut()
            .entity_mut(bearer)
            .insert((flashing, flash()));
        app.update();
        assert_eq!(color(&app, bearer), Color::BLACK);
        app.world_mut()
            .entity_mut(bearer)
            .insert(Sprite::default())
            .remove::<HitFlash>();
        app.update();
        assert_eq!(color(&app, bearer), tint);
    }

    #[test]
    fn two_traits_blend_their_tints() {
        let both = WaveTraits::one(WaveTrait::Armored).with(WaveTrait::Vengeful);
        let blended = both.tint().unwrap();
        assert_ne!(blended, WaveTrait::Armored.tint());
        assert_ne!(blended, WaveTrait::Vengeful.tint());
        assert_eq!(tint_to_apply(blended, Color::WHITE, &both), None);
        assert_eq!(
            tint_to_apply(Color::WHITE, Color::WHITE, &both),
            Some(blended)
        );
    }
}
