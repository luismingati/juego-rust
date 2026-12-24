use bevy::prelude::*;
use bevy::sprite::Text2dShadow;

use crate::board::specializations::SplashShots;
use crate::cards::CardId;
use crate::cards::powers::PowerUsed;
use crate::rounds::WaveEnemy;
use crate::rounds::speed::FinalBlow;
use crate::units::combat::{EffectLifetime, Health, Strike, Swing};
use crate::units::decree_effects::{DeathTrigger, DeathTriggerFired};
use crate::units::fx_budget::{ImpactFx, MAX_POPUPS, admit, admit_impacts};
use crate::units::{Team, Unit};
use crate::world::camera_shake::CameraShake;
use crate::world::sprites::{Sheet, y_sort_z};

pub struct BattleFxPlugin;

impl Plugin for BattleFxPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                watch_new_health,
                show_damage,
                rise_popups,
                fade_hit_flashes,
                burst_area_impacts,
                shake_on_explosions,
                shake_on_powers,
                shake_on_boss_blows,
                shake_on_final_blow,
            ),
        );
    }
}

pub const MAX_IMPACTS_PER_FRAME: usize = 6;

const POPUP_SECS: f32 = 0.8;
const POPUP_JOIN_SECS: f32 = 0.3;
const POPUP_RISE: f32 = 38.0;
const POPUP_HEIGHT: f32 = 78.0;
const POPUP_SPREAD: f32 = 7.0;
const POPUP_Z: f32 = 60.0;
const POPUP_FONT: f32 = 34.0;
const POPUP_SHADOW: Vec2 = Vec2::new(2.0, -2.0);
const ENEMY_HURT_COLOR: Color = Color::srgb(1.0, 0.86, 0.25);
const ALLY_HURT_COLOR: Color = Color::srgb(1.0, 0.36, 0.3);
const FLASH_SECS: f32 = 0.1;
const FLASH_COLOR: Color = Color::linear_rgb(5.0, 1.6, 1.4);
const IMPACT_PATH: &str = "tiny_swords/Particle FX/Fire_01.png";
const IMPACT_FRAME: u32 = 64;
const IMPACT_FRAMES: usize = 8;
const IMPACT_FPS: f32 = 16.0;
const IMPACT_SCALE: f32 = 1.2;
const IMPACT_OFFSET: Vec2 = Vec2::new(0.0, 20.0);
const EXPLOSION_SHAKE: f32 = 0.3;
const POWER_EXPLOSION_SHAKE: f32 = 0.6;
const WILDFIRE_SHAKE: f32 = 0.35;
const BOSS_BLOW_SHAKE: f32 = 0.4;
const FINAL_BLOW_SHAKE: f32 = 0.7;

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct SeenHealth(pub f32);

#[derive(Component, Clone, Copy, Debug, PartialEq)]
struct RecentPopup(Entity);

#[derive(Component, Clone, Copy, Debug, PartialEq)]
struct DamagePopup {
    amount: f32,
    age: f32,
    origin: Vec2,
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct HitFlash {
    pub remaining: f32,
    pub restore: Color,
}

pub fn damage_taken(seen: f32, current: f32) -> f32 {
    (seen - current.max(0.0)).max(0.0)
}

pub fn popup_label(amount: f32) -> String {
    (amount.round() as u32).max(1).to_string()
}

pub fn popup_alpha(age: f32) -> f32 {
    let fade_from = POPUP_SECS * 0.5;
    (1.0 - (age - fade_from).max(0.0) / (POPUP_SECS - fade_from)).clamp(0.0, 1.0)
}

pub fn popup_rise(age: f32) -> f32 {
    let t = (age / POPUP_SECS).clamp(0.0, 1.0);
    POPUP_RISE * (1.0 - (1.0 - t) * (1.0 - t))
}

pub fn joins_popup(age: f32) -> bool {
    age < POPUP_JOIN_SECS
}

pub fn popup_priority(amount: f32, age: f32) -> f32 {
    amount * (1.0 - 0.5 * (age / POPUP_SECS).clamp(0.0, 1.0))
}

fn popup_spread(target: Entity) -> f32 {
    (target.index_u32() % 5) as f32 * POPUP_SPREAD - 2.0 * POPUP_SPREAD
}

fn hurt_color(team: Team) -> Color {
    match team {
        Team::Enemy => ENEMY_HURT_COLOR,
        Team::Player => ALLY_HURT_COLOR,
    }
}

fn watch_new_health(
    mut commands: Commands,
    units: Query<(Entity, &Health), (With<Unit>, Without<SeenHealth>)>,
) {
    for (entity, health) in &units {
        commands
            .entity(entity)
            .try_insert(SeenHealth(health.current));
    }
}

type HurtUnit<'a> = (
    Entity,
    &'a Health,
    &'a mut SeenHealth,
    &'a Team,
    &'a Transform,
    Option<&'a RecentPopup>,
    Option<&'a mut Sprite>,
    Option<&'a mut HitFlash>,
);

struct FreshHit {
    unit: Entity,
    team: Team,
    origin: Vec2,
    damage: f32,
}

fn show_damage(
    mut commands: Commands,
    mut units: Query<HurtUnit, (With<Unit>, Changed<Health>)>,
    mut popups: Query<(Entity, &mut DamagePopup, &mut Text2d)>,
) {
    let mut fresh = Vec::new();
    for (entity, health, mut seen, team, transform, recent, sprite, flash) in &mut units {
        let damage = damage_taken(seen.0, health.current);
        seen.0 = health.current;
        if damage <= 0.0 {
            continue;
        }
        flash_sprite(&mut commands, entity, sprite, flash);
        let joined = recent
            .and_then(|recent| popups.get_mut(recent.0).ok())
            .filter(|(_, popup, _)| joins_popup(popup.age));
        if let Some((_, mut popup, mut text)) = joined {
            popup.amount += damage;
            text.0 = popup_label(popup.amount);
            continue;
        }
        fresh.push(FreshHit {
            unit: entity,
            team: *team,
            origin: transform.translation.truncate()
                + Vec2::new(popup_spread(entity), POPUP_HEIGHT * transform.scale.y),
            damage,
        });
    }
    if fresh.is_empty() {
        return;
    }
    let (live, priorities): (Vec<Entity>, Vec<f32>) = popups
        .iter()
        .map(|(entity, popup, _)| (entity, popup_priority(popup.amount, popup.age)))
        .unzip();
    let damages: Vec<f32> = fresh.iter().map(|hit| hit.damage).collect();
    let admission = admit(&priorities, &damages, MAX_POPUPS);
    for index in admission.evicted {
        commands.entity(live[index]).despawn();
    }
    for index in admission.admitted {
        spawn_popup(&mut commands, &fresh[index]);
    }
}

fn spawn_popup(commands: &mut Commands, hit: &FreshHit) {
    let popup = commands
        .spawn((
            Name::new("DamagePopup"),
            DamagePopup {
                amount: hit.damage,
                age: 0.0,
                origin: hit.origin,
            },
            Text2d::new(popup_label(hit.damage)),
            TextFont::from_font_size(POPUP_FONT),
            TextColor(hurt_color(hit.team)),
            Text2dShadow {
                offset: POPUP_SHADOW,
                color: Color::BLACK.with_alpha(0.9),
            },
            Transform::from_translation(hit.origin.extend(POPUP_Z)),
        ))
        .id();
    commands.entity(hit.unit).try_insert(RecentPopup(popup));
}

fn flash_sprite(
    commands: &mut Commands,
    entity: Entity,
    sprite: Option<Mut<Sprite>>,
    flash: Option<Mut<HitFlash>>,
) {
    let Some(mut sprite) = sprite else {
        return;
    };
    match flash {
        Some(mut flash) => flash.remaining = FLASH_SECS,
        None => {
            let restore = sprite.color;
            sprite.color = FLASH_COLOR;
            commands.entity(entity).try_insert(HitFlash {
                remaining: FLASH_SECS,
                restore,
            });
        }
    }
}

fn fade_hit_flashes(
    mut commands: Commands,
    time: Res<Time<Real>>,
    mut flashes: Query<(Entity, &mut HitFlash, &mut Sprite)>,
) {
    for (entity, mut flash, mut sprite) in &mut flashes {
        flash.remaining -= time.delta_secs();
        if flash.remaining <= 0.0 {
            sprite.color = flash.restore;
            commands.entity(entity).remove::<HitFlash>();
        }
    }
}

fn rise_popups(
    mut commands: Commands,
    time: Res<Time<Real>>,
    mut popups: Query<(
        Entity,
        &mut DamagePopup,
        &mut Transform,
        &mut TextColor,
        &mut Text2dShadow,
    )>,
) {
    for (entity, mut popup, mut transform, mut color, mut shadow) in &mut popups {
        popup.age += time.delta_secs();
        if popup.age >= POPUP_SECS {
            commands.entity(entity).despawn();
            continue;
        }
        let alpha = popup_alpha(popup.age);
        transform.translation.y = popup.origin.y + popup_rise(popup.age);
        color.0.set_alpha(alpha);
        shadow.color.set_alpha(alpha * 0.9);
    }
}

fn burst_area_impacts(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    mut strikes: MessageReader<Strike>,
    splashers: Query<(), With<SplashShots>>,
    targets: Query<&Transform, With<Unit>>,
    effects: Query<(Entity, &ImpactFx)>,
) {
    let mut impacts = strikes
        .read()
        .filter(|strike| splashers.contains(strike.attacker))
        .filter_map(|strike| {
            let at = targets.get(strike.target).ok()?.translation.truncate();
            Some((at, strike.damage))
        })
        .collect::<Vec<_>>();
    if impacts.is_empty() {
        return;
    }
    impacts.sort_by(|a, b| b.1.total_cmp(&a.1));
    impacts.truncate(MAX_IMPACTS_PER_FRAME);
    let damages: Vec<f32> = impacts.iter().map(|(_, damage)| *damage).collect();
    let live = effects.iter().map(|(entity, fx)| (entity, fx.0));
    let sheet = Sheet::load(
        &asset_server,
        &mut layouts,
        IMPACT_PATH,
        UVec2::splat(IMPACT_FRAME),
        IMPACT_FRAMES,
    );
    for index in admit_impacts(&mut commands, live, &damages) {
        let (at, damage) = impacts[index];
        let position = at + IMPACT_OFFSET;
        commands.spawn((
            Name::new("AreaImpact"),
            sheet.sprite(0),
            sheet.animation(IMPACT_FPS),
            Transform::from_translation(position.extend(y_sort_z(at.y) + 0.2))
                .with_scale(Vec3::splat(IMPACT_SCALE)),
            EffectLifetime(Timer::from_seconds(
                IMPACT_FRAMES as f32 / IMPACT_FPS,
                TimerMode::Once,
            )),
            ImpactFx(damage),
        ));
    }
}

fn shake_on_explosions(
    mut fired: MessageReader<DeathTriggerFired>,
    mut shake: ResMut<CameraShake>,
) {
    let blasts = fired
        .read()
        .filter(|DeathTriggerFired(trigger)| {
            matches!(
                trigger,
                DeathTrigger::Explosion { .. } | DeathTrigger::PowerBlast { .. }
            )
        })
        .count();
    if blasts > 0 {
        shake.jolt(EXPLOSION_SHAKE);
    }
}

pub fn power_shake(card: CardId) -> f32 {
    match card {
        CardId::Explosion => POWER_EXPLOSION_SHAKE,
        CardId::Wildfire => WILDFIRE_SHAKE,
        _ => 0.0,
    }
}

fn shake_on_powers(mut used: MessageReader<PowerUsed>, mut shake: ResMut<CameraShake>) {
    for PowerUsed(cast) in used.read() {
        let amount = power_shake(cast.card);
        if amount > 0.0 {
            shake.jolt(amount);
        }
    }
}

fn shake_on_boss_blows(
    mut swings: MessageReader<Swing>,
    enemies: Query<&WaveEnemy>,
    mut shake: ResMut<CameraShake>,
) {
    let boss_swung = swings.read().any(|swing| {
        enemies
            .get(swing.attacker)
            .is_ok_and(|enemy| enemy.spec.is_boss())
    });
    if boss_swung {
        shake.jolt(BOSS_BLOW_SHAKE);
    }
}

fn shake_on_final_blow(final_blow: Option<Res<FinalBlow>>, mut shake: ResMut<CameraShake>) {
    if final_blow.is_some_and(|blow| blow.is_added()) {
        shake.jolt(FINAL_BLOW_SHAKE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_lost_health_counts_as_damage() {
        assert_eq!(damage_taken(100.0, 70.0), 30.0);
        assert_eq!(damage_taken(70.0, 90.0), 0.0);
        assert_eq!(damage_taken(20.0, -15.0), 20.0);
    }

    #[test]
    fn popups_show_whole_numbers_and_never_zero() {
        assert_eq!(popup_label(12.4), "12");
        assert_eq!(popup_label(12.6), "13");
        assert_eq!(popup_label(0.2), "1");
    }

    #[test]
    fn popups_rise_then_fade_out() {
        assert_eq!(popup_alpha(0.0), 1.0);
        assert_eq!(popup_alpha(POPUP_SECS * 0.4), 1.0);
        assert!(popup_alpha(POPUP_SECS * 0.75) < 1.0);
        assert_eq!(popup_alpha(POPUP_SECS), 0.0);
        assert_eq!(popup_rise(0.0), 0.0);
        assert!(popup_rise(POPUP_SECS * 0.5) > POPUP_RISE * 0.5);
        assert_eq!(popup_rise(POPUP_SECS * 2.0), POPUP_RISE);
    }

    #[test]
    fn quick_hits_join_the_same_popup() {
        assert!(joins_popup(0.0));
        assert!(joins_popup(POPUP_JOIN_SECS * 0.9));
        assert!(!joins_popup(POPUP_JOIN_SECS));
    }

    #[test]
    fn older_popups_yield_to_fresh_hits_of_the_same_size() {
        assert_eq!(popup_priority(20.0, 0.0), 20.0);
        assert!(popup_priority(20.0, POPUP_SECS * 0.5) < 20.0);
        assert!(popup_priority(40.0, POPUP_SECS) > popup_priority(19.0, 0.0));
    }

    #[test]
    fn only_area_powers_shake_the_camera() {
        assert!(power_shake(CardId::Explosion) > power_shake(CardId::Wildfire));
        assert!(power_shake(CardId::Wildfire) > 0.0);
        assert_eq!(power_shake(CardId::WarCry), 0.0);
    }
}
