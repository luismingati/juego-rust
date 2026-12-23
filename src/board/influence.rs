use bevy::prelude::*;

use crate::board::millstone::millstone_damage;
use crate::board::multipliers::{RunState, fielded_boost};
use crate::board::muster::{TroopStrength, strength_of};
use crate::board::plans::{PlanBalance, courtyard_at, courtyard_counts};
use crate::board::slots::LotSlot;
use crate::board::squads::SquadMember;
use crate::board::{
    Board, BoardBalance, BoardBuilding, LOT_SIZE, Lot, PlacedUpgrade, lot_center,
    sync_board_buildings,
};
use crate::cards::fusions::Fusion;
use crate::core::balance::{Balance, CombatStats, TowerStats};
use crate::economy::bounty::KillGold;
use crate::game::GameSet;
use crate::meta::loadout::RunLoadout;
use crate::meta::omens::{Omen, OmenBalance};
use crate::rounds::WaveEnemy;
use crate::rounds::traits::WaveTraits;
use crate::units::combat::{Health, despawn_dead};
use crate::units::kills::{EnemyKilled, KillCredit, credit_kills};
use crate::units::shield::Shield;
use crate::units::troops::TroopHealing;
use crate::world::sprites::Sheet;

pub struct InfluencePlugin;

impl Plugin for InfluencePlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<TroopRevived>().add_systems(
            FixedUpdate,
            (
                boost_board_buildings
                    .after(sync_board_buildings)
                    .before(GameSet::Ai),
                fortify_new_troops.before(GameSet::Ai),
                regenerate_troops.in_set(GameSet::Combat),
                (
                    pay_treasury_bounty.after(credit_kills),
                    revive_fallen_troops,
                )
                    .in_set(GameSet::Cleanup)
                    .before(despawn_dead),
            ),
        );
    }
}

pub struct InfluenceViewPlugin;

impl Plugin for InfluenceViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                draw_upgrades.run_if(resource_changed::<Board>),
                show_revivals,
            ),
        );
        if std::env::var("JUEGO_SCREENSHOT").is_ok() {
            match std::env::var("JUEGO_DEMO").as_deref() {
                Ok("upgrades") => {
                    app.add_systems(Update, run_upgrades_demo);
                }
                Ok("mirror") => {
                    app.add_systems(Update, run_mirror_demo);
                }
                _ => {}
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AreaShape {
    Cross,
    Diagonals,
    Row,
    Column,
    Ring,
    Above,
}

const CROSS: [IVec2; 4] = [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y];
const DIAGONALS: [IVec2; 4] = [
    IVec2::new(1, 1),
    IVec2::new(1, -1),
    IVec2::new(-1, 1),
    IVec2::new(-1, -1),
];
const RING: [IVec2; 8] = [
    IVec2::X,
    IVec2::NEG_X,
    IVec2::Y,
    IVec2::NEG_Y,
    IVec2::new(1, 1),
    IVec2::new(1, -1),
    IVec2::new(-1, 1),
    IVec2::new(-1, -1),
];

impl AreaShape {
    pub fn label(self) -> &'static str {
        match self {
            Self::Cross => "Cruz",
            Self::Diagonals => "Diagonais",
            Self::Row => "Linha",
            Self::Column => "Coluna",
            Self::Ring => "Anel",
            Self::Above => "Acima",
        }
    }
}

fn inside(lot: Lot, board_size: UVec2) -> bool {
    lot.x < board_size.x && lot.y < board_size.y
}

fn shifted(origin: Lot, offset: IVec2) -> Option<Lot> {
    let cell = IVec2::new(origin.x as i32, origin.y as i32) + offset;
    Some(Lot::new(
        u32::try_from(cell.x).ok()?,
        u32::try_from(cell.y).ok()?,
    ))
}

fn around(origin: Lot, offsets: &[IVec2]) -> Vec<Lot> {
    offsets
        .iter()
        .filter_map(|offset| shifted(origin, *offset))
        .collect()
}

pub fn area_lots(shape: AreaShape, origin: Lot, board_size: UVec2) -> Vec<Lot> {
    if !inside(origin, board_size) {
        return Vec::new();
    }
    let lots = match shape {
        AreaShape::Cross => around(origin, &CROSS),
        AreaShape::Diagonals => around(origin, &DIAGONALS),
        AreaShape::Ring => around(origin, &RING),
        AreaShape::Above => around(origin, &[IVec2::Y]),
        AreaShape::Row => (0..board_size.x).map(|x| Lot::new(x, origin.y)).collect(),
        AreaShape::Column => (0..board_size.y).map(|y| Lot::new(origin.x, y)).collect(),
    };
    lots.into_iter()
        .filter(|lot| *lot != origin && inside(*lot, board_size))
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UpgradeKind {
    Forge,
    Banner,
    Altar,
    Wall,
    Graveyard,
    Workshop,
    Lighthouse,
    Treasury,
    Sanctuary,
    Trophies,
    Vault,
    Arsenal,
    Mirror,
    Arena,
    Millstone,
    Granary,
}

impl UpgradeKind {
    pub const ALL: [UpgradeKind; 16] = [
        Self::Forge,
        Self::Banner,
        Self::Altar,
        Self::Wall,
        Self::Graveyard,
        Self::Workshop,
        Self::Lighthouse,
        Self::Treasury,
        Self::Sanctuary,
        Self::Trophies,
        Self::Vault,
        Self::Arsenal,
        Self::Mirror,
        Self::Arena,
        Self::Millstone,
        Self::Granary,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Forge => "Forja",
            Self::Banner => "Estandarte",
            Self::Altar => "Altar",
            Self::Wall => "Muralha",
            Self::Graveyard => "Cemitério",
            Self::Workshop => "Oficina",
            Self::Lighthouse => "Farol",
            Self::Treasury => "Tesouraria",
            Self::Sanctuary => "Santuário",
            Self::Trophies => "Troféus",
            Self::Vault => "Cofre-forte",
            Self::Arsenal => "Arsenal",
            Self::Mirror => "Espelho",
            Self::Arena => "Arena",
            Self::Millstone => "Moenda",
            Self::Granary => "Celeiro",
        }
    }

    pub fn shape(self) -> Option<AreaShape> {
        match self {
            Self::Forge
            | Self::Workshop
            | Self::Vault
            | Self::Arsenal
            | Self::Arena
            | Self::Millstone => Some(AreaShape::Cross),
            Self::Granary => Some(AreaShape::Above),
            Self::Banner | Self::Trophies => Some(AreaShape::Row),
            Self::Altar => Some(AreaShape::Diagonals),
            Self::Wall | Self::Lighthouse | Self::Sanctuary => Some(AreaShape::Column),
            Self::Graveyard | Self::Treasury => Some(AreaShape::Ring),
            Self::Mirror => None,
        }
    }

    pub fn area(self, origin: Lot, board_size: UVec2) -> Vec<Lot> {
        self.shape()
            .map_or_else(Vec::new, |shape| area_lots(shape, origin, board_size))
    }

    pub fn is_percentage(self) -> bool {
        matches!(
            self,
            Self::Forge
                | Self::Banner
                | Self::Wall
                | Self::Workshop
                | Self::Lighthouse
                | Self::Sanctuary
                | Self::Arena
                | Self::Millstone
        )
    }

    pub fn icon_path(self) -> &'static str {
        match self {
            Self::Forge => "tiny_swords/UI Elements/UI Elements/Icons/Icon_05.png",
            Self::Banner => "tiny_swords/UI Elements/UI Elements/Icons/Icon_07.png",
            Self::Altar => "tiny_swords/UI Elements/UI Elements/Icons/Icon_04.png",
            Self::Wall => "tiny_swords/UI Elements/UI Elements/Icons/Icon_06.png",
            Self::Graveyard => "tiny_swords/Terrain/Decorations/Rocks/Rock2.png",
            Self::Workshop => "tiny_swords/UI Elements/UI Elements/Icons/Icon_10.png",
            Self::Lighthouse => "tiny_swords/Units/Blue Units/Archer/Arrow.png",
            Self::Treasury => "tiny_swords/UI Elements/UI Elements/Icons/Icon_03.png",
            Self::Sanctuary => "tiny_swords/UI Elements/UI Elements/Icons/Icon_06.png",
            Self::Trophies => "tiny_swords/UI Elements/UI Elements/Icons/Icon_08.png",
            Self::Vault => "tiny_swords/Terrain/Resources/Gold/Gold Stones/Gold Stone 6.png",
            Self::Arsenal => "tiny_swords/UI Elements/UI Elements/Icons/Icon_09.png",
            Self::Mirror => "tiny_swords/UI Elements/UI Elements/Icons/Icon_11.png",
            Self::Arena => "tiny_swords/UI Elements/UI Elements/Human Avatars/Avatars_01.png",
            Self::Millstone => "tiny_swords/Terrain/Decorations/Rocks/Rock3.png",
            Self::Granary => "tiny_swords/Buildings/Yellow Buildings/House3.png",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UpgradeBalance {
    pub forge_damage: f32,
    pub banner_speed: f32,
    pub altar_regen: f32,
    pub wall_health: f32,
    pub graveyard_revives: u32,
    pub legion_revives: u32,
    pub workshop_cadence: f32,
    pub lighthouse_range: f32,
    pub treasury_bounty: u32,
    pub trophies_extra_kills: u32,
    pub revives_per_step: usize,
    pub sanctuary_damage: f32,
    pub arsenal_damage: f32,
    pub ruin_forge_step: f32,
    pub wilds_tower_damage: f32,
    pub arena_kills_per_step: u32,
    pub arena_damage_per_step: f32,
    pub millstone_damage_per_troop: f32,
    pub granary_waves_per_troop: u32,
}

impl Default for UpgradeBalance {
    fn default() -> Self {
        Self {
            forge_damage: 0.25,
            banner_speed: 0.2,
            altar_regen: 3.0,
            wall_health: 0.4,
            graveyard_revives: 1,
            legion_revives: 3,
            workshop_cadence: 0.25,
            lighthouse_range: 0.25,
            treasury_bounty: 2,
            trophies_extra_kills: 1,
            revives_per_step: 8,
            sanctuary_damage: 0.25,
            arsenal_damage: 1.5,
            ruin_forge_step: 0.1,
            wilds_tower_damage: 1.15,
            arena_kills_per_step: 10,
            arena_damage_per_step: 0.01,
            millstone_damage_per_troop: 0.02,
            granary_waves_per_troop: 3,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Multipliers {
    pub damage: f32,
    pub health: f32,
}

impl Default for Multipliers {
    fn default() -> Self {
        Self {
            damage: 1.0,
            health: 1.0,
        }
    }
}

impl Multipliers {
    pub fn times(self, other: Self) -> Self {
        Self {
            damage: self.damage * other.damage,
            health: self.health * other.health,
        }
    }
}

#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct UpgradeBoost {
    pub damage: f32,
    pub tower_damage: f32,
    pub speed: f32,
    pub regen: f32,
    pub health: f32,
    pub cadence: f32,
    pub range: f32,
    pub revives: u32,
    pub bounty: u32,
    pub heal: f32,
    pub shield_damage: f32,
    pub trophies: u32,
    pub vaults: u32,
    pub multipliers: Multipliers,
    pub boundless_shield: bool,
    pub war_drums: bool,
}

impl UpgradeBoost {
    pub fn weakened(self, strength: f32) -> Self {
        let cut = Multipliers {
            damage: strength,
            health: strength,
        };
        Self {
            multipliers: self.multipliers.times(cut),
            ..self
        }
    }

    pub fn with(mut self, kind: UpgradeKind, balance: &UpgradeBalance) -> Self {
        match kind {
            UpgradeKind::Forge => self.damage += balance.forge_damage,
            UpgradeKind::Banner => self.speed += balance.banner_speed,
            UpgradeKind::Altar => self.regen += balance.altar_regen,
            UpgradeKind::Wall => self.health += balance.wall_health,
            UpgradeKind::Graveyard => self.revives += balance.graveyard_revives,
            UpgradeKind::Workshop => self.cadence += balance.workshop_cadence,
            UpgradeKind::Lighthouse => self.range += balance.lighthouse_range,
            UpgradeKind::Treasury => self.bounty += balance.treasury_bounty,
            UpgradeKind::Sanctuary => self.shield_damage += balance.sanctuary_damage,
            UpgradeKind::Trophies => self.trophies += 1,
            UpgradeKind::Vault => self.vaults += 1,
            UpgradeKind::Arsenal
            | UpgradeKind::Mirror
            | UpgradeKind::Arena
            | UpgradeKind::Millstone
            | UpgradeKind::Granary => {}
        }
        self
    }

    pub fn with_placed(self, placed: PlacedUpgrade, balance: &UpgradeBalance) -> Self {
        match (placed.kind, placed.legendary) {
            (UpgradeKind::Graveyard, Some(Fusion::MartyrLegion)) => Self {
                revives: self.revives + balance.legion_revives,
                ..self
            },
            (UpgradeKind::Sanctuary, Some(Fusion::HolyBulwark)) => Self {
                boundless_shield: true,
                ..self.with(UpgradeKind::Sanctuary, balance)
            },
            (UpgradeKind::Banner, Some(Fusion::WarDrums)) => Self {
                war_drums: true,
                ..self.with(UpgradeKind::Banner, balance)
            },
            (UpgradeKind::Arena, _) => Self {
                damage: self.damage + arena_damage(placed.growth, balance),
                ..self
            },
            (UpgradeKind::Millstone, Some(Fusion::BoneEngine)) => Self {
                damage: self.damage + millstone_damage(placed.growth, balance),
                ..self
            },
            (UpgradeKind::Millstone, _) => Self {
                tower_damage: self.tower_damage + millstone_damage(placed.growth, balance),
                ..self
            },
            (kind, _) => self.with(kind, balance),
        }
    }

    pub fn plus(self, other: Self) -> Self {
        Self {
            damage: self.damage + other.damage,
            tower_damage: self.tower_damage + other.tower_damage,
            speed: self.speed + other.speed,
            regen: self.regen + other.regen,
            health: self.health + other.health,
            cadence: self.cadence + other.cadence,
            range: self.range + other.range,
            revives: self.revives + other.revives,
            bounty: self.bounty + other.bounty,
            heal: self.heal + other.heal,
            shield_damage: self.shield_damage + other.shield_damage,
            trophies: self.trophies + other.trophies,
            vaults: self.vaults + other.vaults,
            multipliers: self.multipliers.times(other.multipliers),
            boundless_shield: self.boundless_shield || other.boundless_shield,
            war_drums: self.war_drums || other.war_drums,
        }
    }

    pub fn amplified(self, factor: f32) -> Self {
        Self {
            damage: self.damage * factor,
            tower_damage: self.tower_damage * factor,
            speed: self.speed * factor,
            health: self.health * factor,
            cadence: self.cadence * factor,
            range: self.range * factor,
            shield_damage: self.shield_damage * factor,
            ..self
        }
    }

    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

pub fn second_life(
    boost: UpgradeBoost,
    loadout: &RunLoadout,
    balance: &OmenBalance,
) -> UpgradeBoost {
    if !loadout.has_omen(Omen::SecondLife) {
        return boost;
    }
    UpgradeBoost {
        revives: boost.revives + balance.second_life_returns,
        multipliers: Multipliers {
            health: boost.multipliers.health * balance.second_life_health,
            ..boost.multipliers
        },
        ..boost
    }
}

pub fn arena_damage(kills: u32, balance: &UpgradeBalance) -> f32 {
    let steps = kills.checked_div(balance.arena_kills_per_step).unwrap_or(0);
    steps as f32 * balance.arena_damage_per_step
}

pub fn copied_lot(board: &Board, lot: Lot) -> Option<Lot> {
    match board.upgrade(lot)? {
        UpgradeKind::Mirror => copied_lot(board, shifted(lot, IVec2::NEG_X)?),
        _ => Some(lot),
    }
}

pub fn arenas_reaching(board: &Board, lot: Lot) -> Vec<Lot> {
    upgrades_reaching(board, lot)
        .filter(|(_, placed)| placed.kind == UpgradeKind::Arena)
        .filter_map(|(origin, _)| copied_lot(board, origin))
        .collect()
}

pub fn mirrored_upgrade(board: &Board, mirror: Lot) -> Option<PlacedUpgrade> {
    effective_upgrade(board, shifted(mirror, IVec2::NEG_X)?)
}

pub fn played_upgrade(board: &Board, lot: Lot, played: UpgradeKind) -> Option<UpgradeKind> {
    match played {
        UpgradeKind::Mirror => mirrored_upgrade(board, lot).map(|placed| placed.kind),
        kind => Some(kind),
    }
}

pub fn effective_upgrade(board: &Board, lot: Lot) -> Option<PlacedUpgrade> {
    match board.placed_upgrade(lot)? {
        placed if placed.kind == UpgradeKind::Mirror => mirrored_upgrade(board, lot),
        placed => Some(placed),
    }
}

pub fn effective_upgrades(board: &Board) -> impl Iterator<Item = (Lot, PlacedUpgrade)> + '_ {
    board
        .lots()
        .filter_map(|lot| effective_upgrade(board, lot).map(|placed| (lot, placed)))
}

pub fn upgrade_copies(board: &Board, lot: Lot) -> u32 {
    let copied = match board.upgrade(lot) {
        Some(UpgradeKind::Mirror) => {
            shifted(lot, IVec2::NEG_X).map_or(1, |left| upgrade_copies(board, left))
        }
        _ => 1,
    };
    copied * board.copies(lot)
}

fn upgrades_reaching(board: &Board, lot: Lot) -> impl Iterator<Item = (Lot, PlacedUpgrade)> + '_ {
    effective_upgrades(board)
        .filter(move |(origin, placed)| placed.kind.area(*origin, board.size()).contains(&lot))
}

pub fn placed_upgrades_affecting(board: &Board, lot: Lot) -> Vec<(Lot, PlacedUpgrade)> {
    upgrades_reaching(board, lot)
        .flat_map(|(origin, placed)| {
            std::iter::repeat_n((origin, placed), upgrade_copies(board, origin) as usize)
        })
        .collect()
}

pub fn upgrade_sources(board: &Board, lot: Lot) -> Vec<(Lot, UpgradeKind)> {
    placed_upgrades_affecting(board, lot)
        .into_iter()
        .map(|(origin, placed)| (origin, placed.kind))
        .collect()
}

pub fn upgrades_affecting(board: &Board, lot: Lot) -> Vec<UpgradeKind> {
    upgrade_sources(board, lot)
        .into_iter()
        .map(|(_, kind)| kind)
        .collect()
}

pub fn times_counted(board: &Board, upgrade: Lot, balance: &PlanBalance) -> u32 {
    match courtyard_at(board, upgrade) {
        Some(_) => courtyard_counts(board, balance),
        None => 1,
    }
}

pub fn upgrade_boost(board: &Board, lot: Lot, balance: &BoardBalance) -> UpgradeBoost {
    placed_upgrades_affecting(board, lot)
        .into_iter()
        .flat_map(|(origin, placed)| {
            (0..times_counted(board, origin, &balance.plans)).map(move |_| placed)
        })
        .fold(UpgradeBoost::default(), |boost, placed| {
            boost.with_placed(placed, &balance.upgrades)
        })
}

pub fn source_name(board: &Board, origin: Lot, effective: UpgradeKind) -> &'static str {
    match board.upgrade(origin) {
        Some(UpgradeKind::Mirror) => UpgradeKind::Mirror.name(),
        _ => board
            .legendary(origin)
            .map_or(effective.name(), Fusion::name),
    }
}

pub fn kill_count(trophies: u32, balance: &UpgradeBalance) -> u32 {
    1 + trophies * balance.trophies_extra_kills
}

pub fn boosted_health(base: f32, boost: &UpgradeBoost) -> f32 {
    base * (1.0 + boost.health) * boost.multipliers.health
}

pub fn boosted(stats: CombatStats, boost: Option<&UpgradeBoost>) -> CombatStats {
    let Some(boost) = boost else {
        return stats;
    };
    CombatStats {
        max_health: boosted_health(stats.max_health, boost),
        damage: stats.damage * (1.0 + boost.damage) * boost.multipliers.damage,
        range: stats.range * (1.0 + boost.range),
        attack_interval: stats.attack_interval / (1.0 + boost.cadence),
    }
}

pub fn boosted_tower(stats: TowerStats, boost: Option<&UpgradeBoost>) -> TowerStats {
    let Some(boost) = boost else {
        return stats;
    };
    TowerStats {
        damage: stats.damage * (1.0 + boost.damage + boost.tower_damage) * boost.multipliers.damage,
        range: stats.range * (1.0 + boost.range),
        attack_interval: stats.attack_interval / (1.0 + boost.cadence),
    }
}

pub fn upgrade_speed_factor(boost: Option<&UpgradeBoost>) -> f32 {
    boost.map_or(1.0, |boost| 1.0 + boost.speed)
}

pub fn regenerated(health: Health, per_sec: f32, dt: f32) -> Health {
    if health.is_dead() {
        return health;
    }
    Health {
        current: (health.current + per_sec * dt).min(health.max),
        max: health.max,
    }
}

pub fn revived(health: Health, revives: u32) -> Option<(Health, u32)> {
    (health.is_dead() && revives > 0).then(|| (Health::full(health.max), revives - 1))
}

#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct TroopRevived {
    pub entity: Entity,
    pub position: Vec2,
}

fn boost_board_buildings(
    mut commands: Commands,
    board: Res<Board>,
    run: RunState,
    balance: Res<Balance>,
    loadout: Res<RunLoadout>,
    built: Query<(Entity, &BoardBuilding), Added<BoardBuilding>>,
    standing: Query<(Entity, &BoardBuilding)>,
) {
    let buildings: Vec<(Entity, &BoardBuilding)> = match run.changed() {
        true => standing.iter().collect(),
        false => built.iter().collect(),
    };
    for (entity, building) in buildings {
        let boost = fielded_boost(&board, building.lot, run.sources(), &balance).plus(
            loadout
                .rule()
                .construction_boost(building.construction.kind, &balance.lineages),
        );
        match boost.is_empty() {
            true => commands.entity(entity).remove::<UpgradeBoost>(),
            false => commands.entity(entity).insert(boost),
        };
    }
}

pub fn fortify_new_troops(mut troops: Query<(&UpgradeBoost, &mut Health), Added<UpgradeBoost>>) {
    for (boost, mut health) in &mut troops {
        let raised = boosted_health(health.max, boost);
        if raised != health.max {
            *health = Health::full(raised);
        }
    }
}

fn regenerate_troops(
    time: Res<Time>,
    healing: Res<TroopHealing>,
    mut troops: Query<(
        &UpgradeBoost,
        &mut Health,
        &mut Shield,
        Option<&TroopStrength>,
    )>,
) {
    let dt = time.delta_secs();
    for (boost, mut health, mut shield, strength) in &mut troops {
        if boost.regen > 0.0 && healing.reaches(*health, *shield) {
            healing.mend(
                &mut health,
                &mut shield,
                boost.regen * strength_of(strength) * dt,
            );
        }
    }
}

pub fn revive_fallen_troops(
    balance: Res<Balance>,
    mut troops: Query<
        (
            Entity,
            &mut UpgradeBoost,
            &mut Health,
            &mut Shield,
            &Transform,
        ),
        With<SquadMember>,
    >,
    mut revivals: MessageWriter<TroopRevived>,
) {
    let mut budget = balance.board.upgrades.revives_per_step;
    for (entity, mut boost, mut health, mut shield, transform) in &mut troops {
        if budget == 0 {
            break;
        }
        let Some((restored, left)) = revived(*health, boost.revives) else {
            continue;
        };
        *health = restored;
        let emptied = shield.emptied();
        shield.set_if_neq(emptied);
        boost.revives = left;
        budget -= 1;
        revivals.write(TroopRevived {
            entity,
            position: transform.translation.truncate(),
        });
    }
}

fn pay_treasury_bounty(
    board: Res<Board>,
    balance: Res<Balance>,
    mut gold: KillGold,
    mut kills: MessageReader<EnemyKilled>,
    enemies: Query<Option<&WaveTraits>, With<WaveEnemy>>,
) {
    for kill in kills.read() {
        let (Ok(traits), KillCredit::Squad(lot)) = (enemies.get(kill.enemy), kill.credit) else {
            continue;
        };
        let bounty = upgrade_boost(&board, lot, &balance.board).bounty;
        gold.pay(kill, bounty, traits, BOUNTY_TEXT_LIFT);
    }
}

const BOUNTY_TEXT_LIFT: f32 = 24.0;
const UPGRADE_Z: f32 = 3.5;
const UPGRADE_ICON_SIZE: f32 = 0.45 * LOT_SIZE;
const UPGRADE_ICON_LIFT: f32 = 0.08 * LOT_SIZE;
const UPGRADE_LABEL_SIZE: f32 = 17.0;
const UPGRADE_LABEL_COLOR: Color = Color::srgb(1.0, 0.95, 0.78);
const UPGRADE_PLATE_COLOR: Color = Color::srgba(0.24, 0.16, 0.08, 0.55);
const LEGENDARY_PLATE_COLOR: Color = Color::srgba(0.42, 0.16, 0.6, 0.8);
const MIRROR_PLATE_COLOR: Color = Color::srgba(0.3, 0.5, 0.62, 0.75);
const IDLE_MIRROR_PLATE_COLOR: Color = Color::srgba(0.2, 0.22, 0.25, 0.3);
const IDLE_MIRROR_INK: Color = Color::srgba(0.7, 0.7, 0.7, 0.4);
const COPIED_ICON_SIZE: f32 = 0.26 * LOT_SIZE;
const COPIED_ICON_OFFSET: Vec2 = Vec2::new(0.12 * LOT_SIZE, 0.12 * LOT_SIZE);
const UPGRADE_PLATE_SIZE: f32 = 0.62 * LOT_SIZE;
const REVIVE_PATH: &str = "tiny_swords/Particle FX/Dust_02.png";
const REVIVE_FRAME: u32 = 64;
const REVIVE_FRAMES: usize = 10;
const REVIVE_FPS: f32 = 14.0;
const REVIVE_SCALE: f32 = 2.2;
const REVIVE_TINT: Color = Color::srgba(0.75, 0.95, 1.0, 0.9);
const REVIVE_OFFSET: Vec2 = Vec2::new(0.0, 28.0);

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct UpgradeMarker {
    pub lot: Lot,
    pub kind: UpgradeKind,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MarkerLook {
    pub plate: Color,
    pub ink: Color,
    pub name: &'static str,
    pub copied: Option<UpgradeKind>,
}

pub fn marker_look(board: &Board, lot: Lot) -> MarkerLook {
    let lit = |plate, name| MarkerLook {
        plate,
        ink: Color::WHITE,
        name,
        copied: None,
    };
    let mirror = UpgradeKind::Mirror.name();
    match (board.placed_upgrade(lot), mirrored_upgrade(board, lot)) {
        (Some(placed), Some(copied)) if placed.kind == UpgradeKind::Mirror => MarkerLook {
            copied: Some(copied.kind),
            ..lit(MIRROR_PLATE_COLOR, mirror)
        },
        (Some(placed), None) if placed.kind == UpgradeKind::Mirror => MarkerLook {
            ink: IDLE_MIRROR_INK,
            ..lit(IDLE_MIRROR_PLATE_COLOR, mirror)
        },
        (Some(placed), _) => match placed.legendary {
            Some(fusion) => lit(LEGENDARY_PLATE_COLOR, fusion.name()),
            None => lit(UPGRADE_PLATE_COLOR, placed.kind.name()),
        },
        (None, _) => lit(UPGRADE_PLATE_COLOR, ""),
    }
}

fn draw_upgrades(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    board: Res<Board>,
    markers: Query<Entity, With<UpgradeMarker>>,
) {
    for marker in &markers {
        commands.entity(marker).despawn();
    }
    for (lot, placed) in board.placed_upgrades() {
        let kind = placed.kind;
        let center = lot_center(board.size(), lot);
        let look = marker_look(&board, lot);
        let icon_of = |kind: UpgradeKind, size: f32| {
            let mut icon = Sprite::from_image(asset_server.load(kind.icon_path()));
            icon.custom_size = Some(Vec2::splat(size));
            icon.color = look.ink;
            icon
        };
        commands
            .spawn((
                Name::new(look.name),
                UpgradeMarker { lot, kind },
                Sprite::from_color(look.plate, Vec2::splat(UPGRADE_PLATE_SIZE)),
                Transform::from_translation(center.extend(UPGRADE_Z)),
            ))
            .with_children(|marker| {
                marker.spawn((
                    icon_of(kind, UPGRADE_ICON_SIZE),
                    Transform::from_xyz(0.0, UPGRADE_ICON_LIFT, 0.01),
                ));
                if let Some(copied) = look.copied {
                    marker.spawn((
                        icon_of(copied, COPIED_ICON_SIZE),
                        Transform::from_translation(COPIED_ICON_OFFSET.extend(0.03)),
                    ));
                }
                marker.spawn((
                    Text2d::new(look.name),
                    TextFont::from_font_size(UPGRADE_LABEL_SIZE),
                    TextColor(UPGRADE_LABEL_COLOR.with_alpha(look.ink.alpha())),
                    LotSlot::Level,
                    Transform::from_translation(LotSlot::Level.center().extend(0.02)),
                ));
            });
    }
}

fn show_revivals(
    mut commands: Commands,
    mut revivals: MessageReader<TroopRevived>,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    for revival in revivals.read() {
        let sheet = Sheet::load(
            &asset_server,
            &mut layouts,
            REVIVE_PATH,
            UVec2::splat(REVIVE_FRAME),
            REVIVE_FRAMES,
        );
        let mut sprite = sheet.sprite(0);
        sprite.color = REVIVE_TINT;
        let position = revival.position + REVIVE_OFFSET;
        commands.spawn((
            Name::new("Revival"),
            sprite,
            sheet.animation(REVIVE_FPS),
            Transform::from_translation(
                position.extend(crate::world::sprites::y_sort_z(revival.position.y) + 0.1),
            )
            .with_scale(Vec3::splat(REVIVE_SCALE)),
            crate::units::combat::EffectLifetime(Timer::from_seconds(
                REVIVE_FRAMES as f32 / REVIVE_FPS,
                TimerMode::Once,
            )),
        ));
    }
}

const DEMO_FRAME: u32 = 30;
const DEMO_HAND: [crate::cards::CardId; 3] = [
    crate::cards::CardId::Forge,
    crate::cards::CardId::Graveyard,
    crate::cards::CardId::Banner,
];
const DEMO_GOLD: u32 = 120;
const DEMO_HOVERED: Lot = Lot::new(1, 2);

fn run_upgrades_demo(
    mut frame: Local<u32>,
    mut board: ResMut<Board>,
    mut hand: ResMut<crate::cards::hand::Hand>,
    mut treasury: ResMut<crate::economy::Treasury>,
    mut selection: ResMut<crate::ui::hand_view::HandSelection>,
    mut fallback: ResMut<crate::ui::pointer::FallbackCursor>,
    mut reveal: ResMut<crate::ui::hand_reveal::HandReveal>,
) {
    use crate::board::{Construction, ConstructionKind};
    *frame += 1;
    if *frame != DEMO_FRAME {
        return;
    }
    board.place(Lot::new(0, 2), Construction::new(ConstructionKind::Archery));
    board.place(Lot::new(2, 2), Construction::new(ConstructionKind::Lancery));
    board.place_upgrade(Lot::new(0, 0), UpgradeKind::Wall);
    *hand = crate::cards::hand::Hand::dealt(DEMO_HAND.to_vec());
    *reveal = crate::ui::hand_reveal::HandReveal::settled(&hand);
    treasury.gold = DEMO_GOLD;
    selection.0 = Some(crate::cards::reserve::CardSource::Hand(0));
    fallback.0 = Some(lot_center(board.size(), DEMO_HOVERED));
}

const MIRROR_DEMO_HAND: [crate::cards::CardId; 3] = [
    crate::cards::CardId::Mirror,
    crate::cards::CardId::Forge,
    crate::cards::CardId::Barracks,
];
const MIRROR_DEMO_HOVERED: Lot = Lot::new(3, 3);

fn run_mirror_demo(
    mut frame: Local<u32>,
    mut board: ResMut<Board>,
    mut hand: ResMut<crate::cards::hand::Hand>,
    mut treasury: ResMut<crate::economy::Treasury>,
    mut selection: ResMut<crate::ui::hand_view::HandSelection>,
    mut fallback: ResMut<crate::ui::pointer::FallbackCursor>,
    mut reveal: ResMut<crate::ui::hand_reveal::HandReveal>,
) {
    use crate::board::{Construction, ConstructionKind};
    *frame += 1;
    if *frame != DEMO_FRAME {
        return;
    }
    while board.expand() {}
    board.place_upgrade(Lot::new(0, 3), UpgradeKind::Banner);
    board.place_upgrade(Lot::new(1, 3), UpgradeKind::Mirror);
    board.place_upgrade(Lot::new(2, 3), UpgradeKind::Mirror);
    board.place(Lot::new(4, 3), Construction::new(ConstructionKind::Archery));
    board.place_upgrade(Lot::new(0, 2), UpgradeKind::Forge);
    board.place_upgrade(Lot::new(1, 2), UpgradeKind::Mirror);
    board.place(Lot::new(2, 2), Construction::new(ConstructionKind::Lancery));
    board.place_upgrade(Lot::new(0, 0), UpgradeKind::Mirror);
    board.place_upgrade(Lot::new(3, 4), UpgradeKind::Mirror);
    *hand = crate::cards::hand::Hand::dealt(MIRROR_DEMO_HAND.to_vec());
    *reveal = crate::ui::hand_reveal::HandReveal::settled(&hand);
    treasury.gold = DEMO_GOLD;
    selection.0 = Some(crate::cards::reserve::CardSource::Hand(0));
    fallback.0 = Some(lot_center(board.size(), MIRROR_DEMO_HOVERED));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::{Construction, ConstructionKind};
    use crate::cards::decrees::Decrees;

    #[test]
    fn the_copied_icon_stays_out_of_every_reserved_slot() {
        let icon = Rect::from_center_size(COPIED_ICON_OFFSET, Vec2::splat(COPIED_ICON_SIZE));
        for slot in LotSlot::ALL {
            assert!(slot.rect().intersect(icon).is_empty(), "{slot:?}");
        }
    }

    fn upgrade_boost(board: &Board, lot: Lot, upgrades: &UpgradeBalance) -> UpgradeBoost {
        let balance = BoardBalance {
            upgrades: *upgrades,
            ..BoardBalance::default()
        };
        super::upgrade_boost(board, lot, &balance)
    }

    fn sorted(mut lots: Vec<Lot>) -> Vec<Lot> {
        lots.sort();
        lots
    }

    fn lots(cells: &[(u32, u32)]) -> Vec<Lot> {
        sorted(cells.iter().map(|(x, y)| Lot::new(*x, *y)).collect())
    }

    const SMALL: UVec2 = UVec2::new(3, 3);
    const LARGE: UVec2 = UVec2::new(5, 5);

    #[test]
    fn cross_takes_the_four_neighbours_and_clips_at_the_edges() {
        let middle = area_lots(AreaShape::Cross, Lot::new(1, 1), SMALL);
        assert_eq!(sorted(middle), lots(&[(0, 1), (1, 0), (1, 2), (2, 1)]));
        let corner = area_lots(AreaShape::Cross, Lot::new(0, 0), SMALL);
        assert_eq!(sorted(corner), lots(&[(0, 1), (1, 0)]));
        let edge = area_lots(AreaShape::Cross, Lot::new(4, 2), LARGE);
        assert_eq!(sorted(edge), lots(&[(3, 2), (4, 1), (4, 3)]));
    }

    #[test]
    fn diagonals_take_the_four_corners_and_clip_at_the_edges() {
        let middle = area_lots(AreaShape::Diagonals, Lot::new(1, 1), SMALL);
        assert_eq!(sorted(middle), lots(&[(0, 0), (0, 2), (2, 0), (2, 2)]));
        let corner = area_lots(AreaShape::Diagonals, Lot::new(2, 2), SMALL);
        assert_eq!(corner, lots(&[(1, 1)]));
        let edge = area_lots(AreaShape::Diagonals, Lot::new(0, 3), LARGE);
        assert_eq!(sorted(edge), lots(&[(1, 2), (1, 4)]));
    }

    #[test]
    fn row_takes_the_whole_horizontal_line_but_its_own_lot() {
        let small = area_lots(AreaShape::Row, Lot::new(0, 1), SMALL);
        assert_eq!(sorted(small), lots(&[(1, 1), (2, 1)]));
        let large = area_lots(AreaShape::Row, Lot::new(2, 4), LARGE);
        assert_eq!(sorted(large), lots(&[(0, 4), (1, 4), (3, 4), (4, 4)]));
    }

    #[test]
    fn column_takes_the_whole_vertical_line_but_its_own_lot() {
        let small = area_lots(AreaShape::Column, Lot::new(2, 0), SMALL);
        assert_eq!(sorted(small), lots(&[(2, 1), (2, 2)]));
        let large = area_lots(AreaShape::Column, Lot::new(0, 2), LARGE);
        assert_eq!(sorted(large), lots(&[(0, 0), (0, 1), (0, 3), (0, 4)]));
    }

    #[test]
    fn ring_takes_the_eight_around_and_clips_at_the_edges() {
        let middle = area_lots(AreaShape::Ring, Lot::new(1, 1), SMALL);
        assert_eq!(middle.len(), 8);
        assert!(!middle.contains(&Lot::new(1, 1)));
        let corner = area_lots(AreaShape::Ring, Lot::new(0, 0), SMALL);
        assert_eq!(sorted(corner), lots(&[(0, 1), (1, 0), (1, 1)]));
        let edge = area_lots(AreaShape::Ring, Lot::new(4, 2), LARGE);
        assert_eq!(edge.len(), 5);
        let inner = area_lots(AreaShape::Ring, Lot::new(2, 2), LARGE);
        assert_eq!(inner.len(), 8);
    }

    #[test]
    fn rectangular_boards_clip_rows_and_columns_to_their_size() {
        let wide = UVec2::new(4, 3);
        assert_eq!(area_lots(AreaShape::Row, Lot::new(0, 0), wide).len(), 3);
        assert_eq!(area_lots(AreaShape::Column, Lot::new(3, 0), wide).len(), 2);
    }

    #[test]
    fn origins_outside_the_board_affect_nothing() {
        for shape in [
            AreaShape::Cross,
            AreaShape::Diagonals,
            AreaShape::Row,
            AreaShape::Column,
            AreaShape::Ring,
        ] {
            assert!(area_lots(shape, Lot::new(3, 1), SMALL).is_empty());
            assert!(!shape.label().is_empty());
        }
    }

    #[test]
    fn every_upgrade_has_a_shape_and_art_from_the_pack() {
        for kind in UpgradeKind::ALL {
            let path = std::path::Path::new("assets").join(kind.icon_path());
            assert!(path.exists(), "{kind:?}: {}", kind.icon_path());
            assert!(!kind.name().is_empty());
        }
    }

    #[test]
    fn upgrades_affect_only_the_lots_in_their_area() {
        let mut board = Board::new(SMALL);
        board.place_upgrade(Lot::new(0, 1), UpgradeKind::Forge);
        board.place_upgrade(Lot::new(2, 2), UpgradeKind::Banner);
        assert_eq!(
            upgrades_affecting(&board, Lot::new(1, 1)),
            vec![UpgradeKind::Forge]
        );
        assert_eq!(
            upgrades_affecting(&board, Lot::new(0, 2)),
            vec![UpgradeKind::Forge, UpgradeKind::Banner]
        );
        assert!(upgrades_affecting(&board, Lot::new(2, 0)).is_empty());
        assert!(upgrades_affecting(&board, Lot::new(0, 1)).is_empty());
    }

    #[test]
    fn equal_effects_add_up() {
        let balance = UpgradeBalance::default();
        let mut board = Board::new(SMALL);
        let target = Lot::new(1, 1);
        board.place_upgrade(Lot::new(0, 1), UpgradeKind::Forge);
        board.place_upgrade(Lot::new(2, 1), UpgradeKind::Forge);
        board.place_upgrade(Lot::new(1, 0), UpgradeKind::Graveyard);
        board.place_upgrade(Lot::new(0, 0), UpgradeKind::Graveyard);
        let boost = upgrade_boost(&board, target, &balance);
        assert!((boost.damage - 2.0 * balance.forge_damage).abs() < 1e-6);
        assert_eq!(boost.revives, 2 * balance.graveyard_revives);
        assert_eq!(boost.speed, 0.0);
        assert!(upgrade_boost(&board, Lot::new(1, 2), &balance).damage < 1e-6);
    }

    #[test]
    fn the_martyr_legion_raises_the_graveyard_revives_to_three() {
        let balance = UpgradeBalance::default();
        let mut board = Board::new(SMALL);
        board.place_upgrade(Lot::new(0, 0), UpgradeKind::Graveyard);
        board.transform(Lot::new(0, 0), Fusion::MartyrLegion);
        assert_eq!(upgrade_boost(&board, Lot::new(1, 1), &balance).revives, 3);
        assert_eq!(upgrade_boost(&board, Lot::new(2, 2), &balance).revives, 0);
        assert_eq!(
            upgrades_affecting(&board, Lot::new(1, 1)),
            vec![UpgradeKind::Graveyard]
        );
    }

    fn mirror_row(left: &[Option<UpgradeKind>]) -> Board {
        let mut board = Board::new(LARGE);
        for (x, kind) in left.iter().enumerate() {
            if let Some(kind) = kind {
                board.place_upgrade(Lot::new(x as u32, 2), *kind);
            }
        }
        board
    }

    #[test]
    fn a_mirror_takes_the_upgrade_of_the_lot_on_its_left() {
        let board = mirror_row(&[Some(UpgradeKind::Forge), Some(UpgradeKind::Mirror)]);
        assert_eq!(
            effective_upgrade(&board, Lot::new(1, 2)),
            Some(PlacedUpgrade::new(UpgradeKind::Forge))
        );
        assert_eq!(
            effective_upgrade(&board, Lot::new(0, 2)),
            Some(PlacedUpgrade::new(UpgradeKind::Forge))
        );
        assert_eq!(effective_upgrade(&board, Lot::new(2, 2)), None);
    }

    #[test]
    fn mirrors_in_a_row_all_repeat_the_first_upgrade_on_their_left() {
        let board = mirror_row(&[
            Some(UpgradeKind::Banner),
            Some(UpgradeKind::Mirror),
            Some(UpgradeKind::Mirror),
            Some(UpgradeKind::Mirror),
        ]);
        for x in 1..4 {
            assert_eq!(
                effective_upgrade(&board, Lot::new(x, 2)).map(|placed| placed.kind),
                Some(UpgradeKind::Banner),
                "{x}"
            );
        }
    }

    #[test]
    fn a_mirror_at_the_edge_or_beside_an_empty_lot_or_a_building_copies_nothing() {
        let edge = mirror_row(&[Some(UpgradeKind::Mirror), Some(UpgradeKind::Mirror)]);
        assert_eq!(effective_upgrade(&edge, Lot::new(0, 2)), None);
        assert_eq!(effective_upgrade(&edge, Lot::new(1, 2)), None);
        let gap = mirror_row(&[Some(UpgradeKind::Forge), None, Some(UpgradeKind::Mirror)]);
        assert_eq!(effective_upgrade(&gap, Lot::new(2, 2)), None);
        let mut built = mirror_row(&[None, Some(UpgradeKind::Mirror)]);
        built.place(
            Lot::new(0, 2),
            crate::board::Construction::new(crate::board::ConstructionKind::Barracks),
        );
        assert_eq!(effective_upgrade(&built, Lot::new(1, 2)), None);
        let above = {
            let mut board = Board::new(LARGE);
            board.place_upgrade(Lot::new(1, 1), UpgradeKind::Forge);
            board.place_upgrade(Lot::new(1, 2), UpgradeKind::Mirror);
            board
        };
        assert_eq!(effective_upgrade(&above, Lot::new(1, 2)), None);
    }

    #[test]
    fn the_copy_reaches_out_from_the_lot_of_the_mirror() {
        let balance = UpgradeBalance::default();
        let board = mirror_row(&[Some(UpgradeKind::Forge), Some(UpgradeKind::Mirror)]);
        let beside_the_mirror = Lot::new(2, 2);
        let above_the_mirror = Lot::new(1, 1);
        let above_the_forge = Lot::new(0, 1);
        for lot in [beside_the_mirror, above_the_mirror, above_the_forge] {
            assert_eq!(upgrades_affecting(&board, lot), vec![UpgradeKind::Forge]);
            assert!((upgrade_boost(&board, lot, &balance).damage - 0.25).abs() < 1e-6);
        }
        assert!(upgrades_affecting(&board, Lot::new(3, 2)).is_empty());
        assert_eq!(
            upgrade_sources(&board, beside_the_mirror),
            vec![(Lot::new(1, 2), UpgradeKind::Forge)]
        );
    }

    #[test]
    fn a_banner_with_two_mirrors_applies_three_times() {
        let balance = UpgradeBalance::default();
        let board = mirror_row(&[
            Some(UpgradeKind::Banner),
            Some(UpgradeKind::Mirror),
            Some(UpgradeKind::Mirror),
        ]);
        let boost = upgrade_boost(&board, Lot::new(4, 2), &balance);
        assert!((boost.speed - 0.6).abs() < 1e-6);
        assert_eq!(upgrade_boost(&board, Lot::new(4, 1), &balance).speed, 0.0);
    }

    #[test]
    fn a_mirror_copies_the_arsenal_and_the_martyr_legion() {
        let balance = UpgradeBalance::default();
        let mut armed = mirror_row(&[Some(UpgradeKind::Arsenal), Some(UpgradeKind::Mirror)]);
        armed.place(
            Lot::new(2, 2),
            Construction::new(ConstructionKind::Barracks),
        );
        let boost = fielded(&armed, Lot::new(2, 2));
        assert!((boost.multipliers.damage - 1.5).abs() < 1e-6);
        let mut haunted = mirror_row(&[Some(UpgradeKind::Graveyard), Some(UpgradeKind::Mirror)]);
        haunted.transform(Lot::new(0, 2), Fusion::MartyrLegion);
        assert_eq!(upgrade_boost(&haunted, Lot::new(2, 1), &balance).revives, 3);
        assert_eq!(upgrade_boost(&haunted, Lot::new(1, 1), &balance).revives, 6);
    }

    #[test]
    fn the_war_drums_keep_the_banner_speed_and_mark_the_row() {
        let balance = UpgradeBalance::default();
        let mut board = Board::new(SMALL);
        board.place_upgrade(Lot::new(0, 0), UpgradeKind::Banner);
        assert!(!upgrade_boost(&board, Lot::new(1, 0), &balance).war_drums);
        board.transform(Lot::new(0, 0), Fusion::WarDrums);
        let row = upgrade_boost(&board, Lot::new(1, 0), &balance);
        assert!(row.war_drums);
        assert!((row.speed - balance.banner_speed).abs() < 1e-6);
        assert!(!upgrade_boost(&board, Lot::new(1, 1), &balance).war_drums);
    }

    #[test]
    fn a_mirror_copies_the_war_drums() {
        let balance = UpgradeBalance::default();
        let mut board = mirror_row(&[Some(UpgradeKind::Banner), Some(UpgradeKind::Mirror)]);
        let mirror = Lot::new(1, 2);
        let copied = |board: &Board| {
            let placed = effective_upgrade(board, mirror).expect("o Espelho copia o Estandarte");
            UpgradeBoost::default().with_placed(placed, &balance)
        };
        assert!(!copied(&board).war_drums);
        board.transform(Lot::new(0, 2), Fusion::WarDrums);
        assert!(copied(&board).war_drums);
        assert_eq!(board.legendary(mirror), None);
        let row = upgrade_boost(&board, Lot::new(3, 2), &balance);
        assert!(row.war_drums);
        assert!((row.speed - 2.0 * balance.banner_speed).abs() < 1e-6);
        assert!(upgrade_boost(&board, Lot::new(0, 2), &balance).war_drums);
        assert!(!upgrade_boost(&board, Lot::new(3, 1), &balance).war_drums);
    }

    #[test]
    fn an_idle_mirror_affects_nothing() {
        let balance = UpgradeBalance::default();
        let board = mirror_row(&[None, Some(UpgradeKind::Mirror)]);
        for lot in board.lots() {
            assert!(upgrade_boost(&board, lot, &balance).is_empty(), "{lot:?}");
        }
    }

    #[test]
    fn an_idle_mirror_looks_faded_and_a_working_one_shows_what_it_copies() {
        let board = mirror_row(&[
            Some(UpgradeKind::Forge),
            Some(UpgradeKind::Mirror),
            None,
            Some(UpgradeKind::Mirror),
        ]);
        let forge = marker_look(&board, Lot::new(0, 2));
        let working = marker_look(&board, Lot::new(1, 2));
        let idle = marker_look(&board, Lot::new(3, 2));
        assert_eq!((forge.name, forge.copied), ("Forja", None));
        assert_eq!(
            (working.name, working.copied),
            ("Espelho", Some(UpgradeKind::Forge))
        );
        assert_eq!((idle.name, idle.copied), ("Espelho", None));
        assert_eq!(working.ink, forge.ink);
        assert!(idle.ink.alpha() < working.ink.alpha());
        assert!(idle.plate.alpha() < working.plate.alpha());
        let mut legion = mirror_row(&[Some(UpgradeKind::Graveyard)]);
        legion.transform(Lot::new(0, 2), Fusion::MartyrLegion);
        assert_eq!(
            marker_look(&legion, Lot::new(0, 2)).name,
            "Legião dos Mártires"
        );
        assert_eq!(
            marker_look(&legion, Lot::new(0, 2)).plate,
            LEGENDARY_PLATE_COLOR
        );
    }

    fn veteran(kind: UpgradeKind) -> PlacedUpgrade {
        PlacedUpgrade {
            growth: 100,
            ..PlacedUpgrade::new(kind)
        }
    }

    #[test]
    fn the_arena_grows_one_percent_for_every_ten_kills_without_a_cap() {
        let balance = UpgradeBalance::default();
        assert_eq!(arena_damage(9, &balance), 0.0);
        assert!((arena_damage(10, &balance) - 0.01).abs() < 1e-6);
        assert!((arena_damage(29, &balance) - 0.02).abs() < 1e-6);
        assert!((arena_damage(100_000, &balance) - 100.0).abs() < 1e-2);
    }

    #[test]
    fn a_twin_arena_in_a_courtyard_takes_each_kill_once() {
        let mut board = crate::board::plans::tests::sketch(&[".q.", "l.a", ".m."]);
        let arena = Lot::new(1, 1);
        board.place_upgrade(arena, UpgradeKind::Arena);
        board.grant_seal(arena, Some(crate::cards::seals::Seal::Twin));
        assert_eq!(times_counted(&board, arena, &PlanBalance::default()), 2);
        assert_eq!(arenas_reaching(&board, Lot::new(1, 2)), vec![arena]);
    }

    #[test]
    fn the_mirror_of_an_arena_shares_its_growth_and_feeds_it() {
        let arena = Lot::new(0, 2);
        let mut board = mirror_row(&[Some(UpgradeKind::Arena), Some(UpgradeKind::Mirror)]);
        board.feed_upgrade(arena, 50);
        let balance = UpgradeBalance::default();
        let (own, mirrored) = (Lot::new(0, 1), Lot::new(1, 1));
        for lot in [own, mirrored] {
            assert_eq!(arenas_reaching(&board, lot), vec![arena]);
            assert!((upgrade_boost(&board, lot, &balance).damage - 0.05).abs() < 1e-6);
        }
        assert!(arenas_reaching(&board, Lot::new(3, 0)).is_empty());
        assert_eq!(copied_lot(&board, Lot::new(1, 2)), Some(arena));
        assert_eq!(copied_lot(&board, own), None);
    }

    #[test]
    fn every_upgrade_changes_one_effect() {
        let balance = UpgradeBalance::default();
        for kind in UpgradeKind::ALL {
            let boost = UpgradeBoost::default().with_placed(veteran(kind), &balance);
            let elsewhere = matches!(
                kind,
                UpgradeKind::Mirror | UpgradeKind::Arsenal | UpgradeKind::Granary
            );
            assert_eq!(boost.is_empty(), elsewhere, "{kind:?}");
        }
    }

    #[test]
    fn boosts_scale_the_combat_stats() {
        let stats = CombatStats {
            max_health: 100.0,
            damage: 10.0,
            range: 50.0,
            attack_interval: 1.0,
        };
        assert_eq!(boosted(stats, None), stats);
        let boost = UpgradeBoost {
            damage: 0.5,
            health: 0.25,
            range: 0.2,
            cadence: 1.0,
            ..default()
        };
        let strong = boosted(stats, Some(&boost));
        assert!((strong.damage - 15.0).abs() < 1e-4);
        assert!((strong.max_health - 125.0).abs() < 1e-4);
        assert!((strong.range - 60.0).abs() < 1e-4);
        assert!((strong.attack_interval - 0.5).abs() < 1e-4);
        assert_eq!(upgrade_speed_factor(None), 1.0);
        let fast = UpgradeBoost {
            speed: 0.2,
            ..default()
        };
        assert!((upgrade_speed_factor(Some(&fast)) - 1.2).abs() < 1e-6);
    }

    fn swordsman() -> CombatStats {
        CombatStats {
            max_health: 100.0,
            damage: 10.0,
            range: 50.0,
            attack_interval: 1.0,
        }
    }

    fn fielded(board: &Board, lot: Lot) -> UpgradeBoost {
        fielded_boost(
            board,
            lot,
            (&Decrees::default()).into(),
            &Balance::default(),
        )
    }

    fn arsenal() -> UpgradeBoost {
        UpgradeBoost {
            multipliers: Multipliers {
                damage: UpgradeBalance::default().arsenal_damage,
                ..default()
            },
            ..default()
        }
    }

    #[test]
    fn multipliers_enter_after_the_sum_and_multiply_each_other() {
        let mut board = Board::new(SMALL);
        let target = Lot::new(1, 1);
        board.place_upgrade(Lot::new(0, 1), UpgradeKind::Arsenal);
        board.place_upgrade(Lot::new(2, 1), UpgradeKind::Arsenal);
        board.place_upgrade(Lot::new(1, 0), UpgradeKind::Forge);
        board.place_upgrade(Lot::new(1, 2), UpgradeKind::Forge);
        board.place(target, Construction::new(ConstructionKind::Barracks));
        let boost = fielded(&board, target);
        assert!((boost.damage - 0.5).abs() < 1e-6);
        assert!((boost.multipliers.damage - 2.25).abs() < 1e-6);
        let strong = boosted(swordsman(), Some(&boost));
        assert!((strong.damage - 33.75).abs() < 1e-4);
        assert_eq!(strong.max_health, 100.0);
        let tower = TowerStats {
            damage: 20.0,
            range: 300.0,
            attack_interval: 1.0,
        };
        assert!((boosted_tower(tower, Some(&boost)).damage - 67.5).abs() < 1e-4);
    }

    #[test]
    fn without_a_multiplier_the_sum_stands_alone() {
        let summed = UpgradeBoost {
            damage: 0.5,
            ..default()
        };
        assert_eq!(summed.multipliers, Multipliers::default());
        assert!((boosted(swordsman(), Some(&summed)).damage - 15.0).abs() < 1e-4);
        let joined = summed.plus(UpgradeBoost::default());
        assert_eq!(joined, summed);
    }

    #[test]
    fn joining_boosts_adds_the_sums_and_multiplies_the_multipliers() {
        let balance = UpgradeBalance::default();
        let armed = arsenal();
        let forged = UpgradeBoost::default().with(UpgradeKind::Forge, &balance);
        let joined = armed.plus(forged).plus(armed);
        assert!((joined.damage - 0.25).abs() < 1e-6);
        assert!((joined.multipliers.damage - 2.25).abs() < 1e-6);
        let many = (0..10).fold(UpgradeBoost::default(), |boost, _| boost.plus(armed));
        assert!((many.multipliers.damage - 1.5_f32.powi(10)).abs() < 1e-3);
    }

    #[test]
    fn amplifying_scales_the_percentages_and_leaves_counts_and_multipliers() {
        let boost = UpgradeBoost {
            damage: 0.25,
            tower_damage: 0.1,
            speed: 0.2,
            health: 0.4,
            cadence: 0.25,
            range: 0.25,
            shield_damage: 0.25,
            regen: 3.0,
            heal: 0.3,
            revives: 1,
            bounty: 2,
            trophies: 1,
            vaults: 1,
            multipliers: Multipliers {
                damage: 1.5,
                health: 1.5,
            },
            boundless_shield: true,
            war_drums: true,
        };
        let amplified = boost.amplified(2.0);
        assert_eq!(
            amplified,
            UpgradeBoost {
                damage: 0.5,
                tower_damage: 0.2,
                speed: 0.4,
                health: 0.8,
                cadence: 0.5,
                range: 0.5,
                shield_damage: 0.5,
                ..boost
            }
        );
        assert_eq!(boost.amplified(1.0), boost);
    }

    #[test]
    fn the_percentage_upgrades_are_the_ones_amplifying_changes() {
        let balance = UpgradeBalance::default();
        for kind in UpgradeKind::ALL {
            let boost = UpgradeBoost::default().with_placed(veteran(kind), &balance);
            assert_eq!(
                boost.amplified(2.0) != boost,
                kind.is_percentage(),
                "{kind:?}"
            );
        }
    }

    #[test]
    fn regeneration_heals_up_to_max_and_never_raises_the_dead() {
        let wounded = Health {
            current: 50.0,
            max: 60.0,
        };
        assert_eq!(regenerated(wounded, 4.0, 1.0).current, 54.0);
        assert_eq!(regenerated(wounded, 40.0, 1.0).current, 60.0);
        let dead = Health {
            current: 0.0,
            max: 60.0,
        };
        assert_eq!(regenerated(dead, 40.0, 1.0), dead);
    }

    #[test]
    fn the_fallen_come_back_once_per_revive() {
        let dead = Health {
            current: -3.0,
            max: 80.0,
        };
        assert_eq!(revived(dead, 1), Some((Health::full(80.0), 0)));
        assert_eq!(revived(dead, 0), None);
        assert_eq!(revived(Health::full(80.0), 1), None);
    }

    mod battle {
        use super::*;
        use crate::cards::decrees::Decree;
        use crate::core::sim::Sim;
        use crate::economy::Treasury;
        use crate::economy::bounty::bounty;
        use crate::rounds::traits::WaveTrait;
        use crate::rounds::{RunPhase, StartBattle};
        use crate::units::combat::LastAttacker;
        use crate::units::combat::Swing;
        use crate::units::{Team, UnitKind};
        use bevy::ecs::message::Messages;
        use std::collections::HashMap;

        fn planning_with(build: impl FnOnce(&mut Board)) -> Sim {
            let mut sim = Sim::new_run();
            sim.step();
            build(&mut sim.world_mut().resource_mut::<Board>());
            sim.step();
            sim
        }

        fn start_battle(sim: &mut Sim) {
            sim.world_mut().write_message(StartBattle);
            sim.step();
            sim.step();
            assert_eq!(
                *sim.world().resource::<State<RunPhase>>().get(),
                RunPhase::Battle
            );
        }

        fn troops_of(sim: &mut Sim, lot: Lot) -> Vec<Entity> {
            sim.world_mut()
                .query::<(Entity, &Team, &SquadMember)>()
                .iter(sim.world())
                .filter(|(_, team, member)| **team == Team::Player && member.lot == lot)
                .map(|(entity, ..)| entity)
                .collect()
        }

        fn wave_enemies(sim: &mut Sim) -> Vec<(Entity, WaveEnemy)> {
            sim.world_mut()
                .query::<(Entity, &WaveEnemy)>()
                .iter(sim.world())
                .map(|(entity, enemy)| (entity, *enemy))
                .collect()
        }

        fn kill(sim: &mut Sim, entity: Entity) {
            sim.edit::<Health>(entity, |health| health.current = 0.0);
            sim.step();
        }

        #[test]
        fn forge_raises_damage_only_of_the_buildings_in_its_cross() {
            let forged = Lot::new(1, 1);
            let plain = Lot::new(0, 2);
            let mut sim = planning_with(|board| {
                board.place_upgrade(Lot::new(1, 0), UpgradeKind::Forge);
                board.place(plain, Construction::new(ConstructionKind::Barracks));
            });
            start_battle(&mut sim);
            let mut cursor = sim.world().resource::<Messages<Swing>>().get_cursor();
            let mut damage_by_lot: HashMap<Lot, f32> = HashMap::new();
            let both_swung = sim.run_until(60.0, |sim| {
                let swings: Vec<Swing> = cursor
                    .read(sim.world().resource::<Messages<Swing>>())
                    .copied()
                    .collect();
                for swing in swings {
                    if let Some(member) = sim.world().get::<SquadMember>(swing.attacker) {
                        damage_by_lot.insert(member.lot, swing.damage);
                    }
                }
                damage_by_lot.contains_key(&forged) && damage_by_lot.contains_key(&plain)
            });
            assert!(both_swung, "{damage_by_lot:?}");
            let balance = sim.resource::<Balance>();
            let base = balance.combat(UnitKind::Warrior).damage;
            let bonus = 1.0 + balance.board.upgrades.forge_damage;
            assert!((damage_by_lot[&forged] - base * bonus).abs() < 1e-3);
            assert!((damage_by_lot[&plain] - base).abs() < 1e-3);
        }

        fn first_swings(sim: &mut Sim, lots: &[Lot]) -> HashMap<Lot, f32> {
            let mut cursor = sim.world().resource::<Messages<Swing>>().get_cursor();
            let mut damage_by_lot: HashMap<Lot, f32> = HashMap::new();
            let all_swung = sim.run_until(60.0, |sim| {
                let swings: Vec<Swing> = cursor
                    .read(sim.world().resource::<Messages<Swing>>())
                    .copied()
                    .collect();
                for swing in swings {
                    if let Some(member) = sim.world().get::<SquadMember>(swing.attacker) {
                        damage_by_lot.entry(member.lot).or_insert(swing.damage);
                    }
                }
                lots.iter().all(|lot| damage_by_lot.contains_key(lot))
            });
            assert!(all_swung, "{damage_by_lot:?}");
            damage_by_lot
        }

        fn warrior_damage(sim: &Sim) -> f32 {
            sim.resource::<Balance>().combat(UnitKind::Warrior).damage
        }

        #[test]
        fn two_arsenals_over_a_barracks_multiply_each_other() {
            let armed = Lot::new(1, 1);
            let plain = Lot::new(2, 2);
            let mut sim = planning_with(|board| {
                board.place_upgrade(Lot::new(1, 0), UpgradeKind::Arsenal);
                board.place_upgrade(Lot::new(0, 1), UpgradeKind::Arsenal);
                board.place(plain, Construction::new(ConstructionKind::Barracks));
            });
            start_battle(&mut sim);
            let damage = first_swings(&mut sim, &[armed, plain]);
            let base = warrior_damage(&sim);
            assert!((damage[&armed] - base * 2.25).abs() < 1e-3, "{damage:?}");
            assert!((damage[&plain] - base).abs() < 1e-3, "{damage:?}");
        }

        #[test]
        fn an_arsenal_multiplies_the_damage_the_forge_already_added() {
            let armed = Lot::new(1, 1);
            let mut sim = planning_with(|board| {
                board.place_upgrade(Lot::new(1, 0), UpgradeKind::Arsenal);
                board.place_upgrade(Lot::new(0, 1), UpgradeKind::Forge);
            });
            start_battle(&mut sim);
            let damage = first_swings(&mut sim, &[armed]);
            let base = warrior_damage(&sim);
            assert!((damage[&armed] - base * 1.25 * 1.5).abs() < 1e-3);
        }

        #[test]
        fn a_mirror_beside_a_forge_gives_its_damage_to_its_own_cross() {
            let mirrored = Lot::new(1, 1);
            let plain = Lot::new(2, 2);
            let mut sim = planning_with(|board| {
                board.place_upgrade(Lot::new(0, 0), UpgradeKind::Forge);
                board.place_upgrade(Lot::new(1, 0), UpgradeKind::Mirror);
                board.place(plain, Construction::new(ConstructionKind::Barracks));
            });
            start_battle(&mut sim);
            let damage = first_swings(&mut sim, &[mirrored, plain]);
            let base = warrior_damage(&sim);
            assert!((damage[&mirrored] - base * 1.25).abs() < 1e-3, "{damage:?}");
            assert!((damage[&plain] - base).abs() < 1e-3, "{damage:?}");
        }

        #[test]
        fn a_mirror_with_nothing_on_its_left_changes_nothing() {
            let beside = Lot::new(1, 1);
            let mut sim = planning_with(|board| {
                board.place_upgrade(Lot::new(1, 0), UpgradeKind::Mirror);
                board.place_upgrade(Lot::new(0, 1), UpgradeKind::Mirror);
            });
            start_battle(&mut sim);
            let damage = first_swings(&mut sim, &[beside]);
            assert!((damage[&beside] - warrior_damage(&sim)).abs() < 1e-3);
        }

        #[test]
        fn a_forge_with_two_mirrors_reaches_a_barracks_three_times_over() {
            let tripled = Lot::new(3, 1);
            let mut sim = planning_with(|board| {
                *board = Board::new(UVec2::new(5, 5));
                board.place(tripled, Construction::new(ConstructionKind::Barracks));
                board.place_upgrade(Lot::new(0, 1), UpgradeKind::Banner);
                board.place_upgrade(Lot::new(1, 1), UpgradeKind::Mirror);
                board.place_upgrade(Lot::new(2, 1), UpgradeKind::Mirror);
            });
            start_battle(&mut sim);
            let troop = troops_of(&mut sim, tripled)[0];
            assert!((sim.get::<UpgradeBoost>(troop).speed - 0.6).abs() < 1e-6);
        }

        fn building_boost(sim: &mut Sim, lot: Lot) -> UpgradeBoost {
            sim.world_mut()
                .query::<(&BoardBuilding, Option<&UpgradeBoost>)>()
                .iter(sim.world())
                .find(|(building, _)| building.lot == lot)
                .and_then(|(_, boost)| boost.copied())
                .unwrap_or_default()
        }

        fn move_building(sim: &mut Sim, from: Lot, to: Lot) {
            use crate::board::levels::MoveConstruction;
            sim.world_mut().resource_mut::<Treasury>().gold = 1_000;
            sim.world_mut().write_message(MoveConstruction { from, to });
            sim.step();
            sim.step();
        }

        #[test]
        fn swapping_the_forge_away_leaves_the_mirror_idle_and_swapping_it_back_wakes_it() {
            let tower = Lot::new(1, 1);
            let forge = Lot::new(0, 0);
            let far = Lot::new(2, 2);
            let mut sim = planning_with(|board| {
                board.place(tower, Construction::new(ConstructionKind::Tower));
                board.place(far, Construction::new(ConstructionKind::Market));
                board.place_upgrade(forge, UpgradeKind::Forge);
                board.place_upgrade(Lot::new(1, 0), UpgradeKind::Mirror);
            });
            sim.step();
            assert_eq!(building_boost(&mut sim, tower).damage, 0.25);
            move_building(&mut sim, far, forge);
            assert_eq!(
                sim.resource::<Board>().upgrade(far),
                Some(UpgradeKind::Forge)
            );
            assert_eq!(building_boost(&mut sim, tower).damage, 0.0);
            move_building(&mut sim, forge, far);
            assert_eq!(building_boost(&mut sim, tower).damage, 0.25);
        }

        #[test]
        fn playing_the_mirror_and_then_a_forge_on_its_left_wakes_the_copy() {
            use crate::cards::CardId;
            use crate::cards::hand::{Hand, PlayCard};
            let tower = Lot::new(2, 0);
            let mut sim = planning_with(|board| {
                board.place(tower, Construction::new(ConstructionKind::Tower));
                board.place_upgrade(Lot::new(2, 2), UpgradeKind::Banner);
            });
            sim.world_mut().resource_mut::<Treasury>().gold = 1_000;
            *sim.world_mut().resource_mut::<Hand>() =
                Hand::dealt(vec![CardId::Mirror, CardId::Forge]);
            let play = |sim: &mut Sim, slot_in_hand, lot| {
                sim.world_mut().write_message(PlayCard {
                    slot_in_hand,
                    lot: Some(lot),
                });
                sim.step();
                sim.step();
            };
            play(&mut sim, 0, Lot::new(1, 0));
            assert_eq!(
                sim.resource::<Board>().upgrade(Lot::new(1, 0)),
                Some(UpgradeKind::Mirror)
            );
            assert_eq!(building_boost(&mut sim, tower).damage, 0.0);
            play(&mut sim, 1, Lot::new(0, 0));
            assert_eq!(building_boost(&mut sim, tower).damage, 0.25);
        }

        #[test]
        fn a_mirror_swapped_to_another_lot_copies_what_is_on_its_new_left() {
            let tower = Lot::new(2, 0);
            let mirror = Lot::new(1, 0);
            let market = Lot::new(2, 2);
            let mut sim = planning_with(|board| {
                board.place(tower, Construction::new(ConstructionKind::Tower));
                board.place(market, Construction::new(ConstructionKind::Market));
                board.place_upgrade(Lot::new(0, 0), UpgradeKind::Forge);
                board.place_upgrade(mirror, UpgradeKind::Mirror);
                board.place_upgrade(Lot::new(1, 2), UpgradeKind::Lighthouse);
            });
            sim.step();
            let before = building_boost(&mut sim, tower);
            assert_eq!((before.damage, before.range), (0.25, 0.0));
            move_building(&mut sim, market, mirror);
            let after = building_boost(&mut sim, tower);
            assert_eq!((after.damage, after.range), (0.0, 0.25));
        }

        #[test]
        fn the_great_work_raises_the_forge_bonus_and_not_the_arsenal() {
            let forged = Lot::new(1, 1);
            let armed = Lot::new(2, 2);
            let mut sim = planning_with(|board| {
                board.place_upgrade(Lot::new(1, 0), UpgradeKind::Forge);
                board.place(armed, Construction::new(ConstructionKind::Barracks));
                board.place_upgrade(Lot::new(2, 1), UpgradeKind::Arsenal);
            });
            sim.world_mut()
                .insert_resource(Decrees::with(&[Decree::GreatWork]));
            start_battle(&mut sim);
            let damage = first_swings(&mut sim, &[forged, armed]);
            let base = warrior_damage(&sim);
            assert!(
                (damage[&forged] - base * 1.375 * 1.5).abs() < 1e-3,
                "{damage:?}"
            );
            assert!((damage[&armed] - base * 1.5).abs() < 1e-3, "{damage:?}");
        }

        #[test]
        fn a_tower_already_built_feels_a_great_work_enacted_later() {
            let tower = Lot::new(0, 0);
            let mut sim = planning_with(|board| {
                board.place(tower, Construction::new(ConstructionKind::Tower));
                board.place_upgrade(Lot::new(0, 1), UpgradeKind::Forge);
            });
            sim.step();
            let tower_damage = |sim: &mut Sim| {
                sim.world_mut()
                    .query::<(&BoardBuilding, &UpgradeBoost)>()
                    .iter(sim.world())
                    .find(|(building, _)| building.lot == tower)
                    .map(|(_, boost)| boost.damage)
            };
            assert_eq!(tower_damage(&mut sim), Some(0.25));
            sim.world_mut()
                .resource_mut::<Decrees>()
                .enact(Decree::GreatWork);
            sim.step();
            sim.step();
            assert_eq!(tower_damage(&mut sim), Some(0.375));
        }

        #[test]
        fn wall_gives_more_health_to_the_squads_in_its_column() {
            let walled = Lot::new(1, 1);
            let plain = Lot::new(0, 1);
            let mut sim = planning_with(|board| {
                board.place_upgrade(Lot::new(1, 2), UpgradeKind::Wall);
                board.place(plain, Construction::new(ConstructionKind::Barracks));
            });
            start_battle(&mut sim);
            sim.step();
            let balance = sim.resource::<Balance>();
            let iron = balance.lineages.iron_melee_health;
            let base = balance.combat(UnitKind::Warrior).max_health;
            let bonus = 1.0 + balance.board.upgrades.wall_health + iron;
            for troop in troops_of(&mut sim, walled) {
                let health = sim.get::<Health>(troop);
                assert!((health.max - base * bonus).abs() < 1e-3);
                assert!(!health.is_wounded());
            }
            for troop in troops_of(&mut sim, plain) {
                assert_eq!(sim.get::<Health>(troop).max, base * (1.0 + iron));
            }
        }

        fn mortals_with(omen: Option<Omen>, build: impl FnOnce(&mut Board)) -> (Sim, Vec<Entity>) {
            let mut sim = planning_with(build);
            sim.world_mut().resource_mut::<RunLoadout>().omen = omen;
            start_battle(&mut sim);
            let squad = troops_of(&mut sim, Lot::new(1, 1));
            (sim, squad)
        }

        fn lives(sim: &mut Sim, troop: Entity) -> u32 {
            for lives in 1..10 {
                kill(sim, troop);
                if !sim.is_alive(troop) {
                    return lives;
                }
            }
            10
        }

        #[test]
        fn with_second_life_each_troop_has_half_the_health_and_returns_once() {
            let (sim, plain) = mortals_with(None, |_| {});
            let whole = sim.get::<Health>(plain[0]).max;
            let (mut sim, squad) = mortals_with(Some(Omen::SecondLife), |_| {});
            for troop in &squad {
                assert_eq!(sim.get::<Health>(*troop), Health::full(whole / 2.0));
            }
            kill(&mut sim, squad[0]);
            assert_eq!(sim.get::<Health>(squad[0]), Health::full(whole / 2.0));
            kill(&mut sim, squad[0]);
            assert!(!sim.is_alive(squad[0]));
        }

        #[test]
        fn the_second_life_adds_to_the_graveyard_and_halves_after_the_wall() {
            let haunt = |board: &mut Board| {
                board.place_upgrade(Lot::new(0, 0), UpgradeKind::Graveyard);
                board.place_upgrade(Lot::new(1, 0), UpgradeKind::Wall);
            };
            let (mut plain, squad) = mortals_with(None, haunt);
            let whole = plain.get::<Health>(squad[0]).max;
            assert_eq!(lives(&mut plain, squad[0]), 2);
            let (mut sim, squad) = mortals_with(Some(Omen::SecondLife), haunt);
            assert_eq!(sim.get::<Health>(squad[0]).max, whole / 2.0);
            assert_eq!(lives(&mut sim, squad[0]), 3);
        }

        #[test]
        fn the_second_life_leaves_enemies_alone() {
            let enemy_health = |sim: &mut Sim| {
                sim.world_mut()
                    .query_filtered::<&Health, With<WaveEnemy>>()
                    .iter(sim.world())
                    .map(|health| health.max)
                    .fold(0.0, f32::max)
            };
            let (mut plain, _) = mortals_with(None, |_| {});
            let (mut sim, _) = mortals_with(Some(Omen::SecondLife), |_| {});
            assert_eq!(enemy_health(&mut sim), enemy_health(&mut plain));
        }

        #[test]
        fn graveyard_brings_each_troop_in_its_ring_back_once_per_battle() {
            let haunted = Lot::new(1, 1);
            let plain = Lot::new(2, 2);
            let mut sim = planning_with(|board| {
                board.place_upgrade(Lot::new(0, 0), UpgradeKind::Graveyard);
                board.place(plain, Construction::new(ConstructionKind::Barracks));
            });
            start_battle(&mut sim);
            let squad = troops_of(&mut sim, haunted);
            assert!(!squad.is_empty());
            for troop in &squad {
                assert_eq!(sim.get::<UpgradeBoost>(*troop).revives, 1);
            }
            let returning = squad[0];
            let mortal = troops_of(&mut sim, plain)[0];
            sim.edit::<Health>(mortal, |health| health.current = 0.0);
            kill(&mut sim, returning);
            assert!(!sim.is_alive(mortal));
            assert!(sim.is_alive(returning));
            assert!(!sim.get::<Health>(returning).is_wounded());
            assert_eq!(sim.get::<UpgradeBoost>(returning).revives, 0);
            kill(&mut sim, returning);
            assert!(!sim.is_alive(returning));
            let messages = sim.world().resource::<Messages<TroopRevived>>();
            assert_eq!(messages.get_cursor().read(messages).count(), 1);
        }

        #[test]
        fn treasury_pays_extra_gold_for_kills_of_the_troops_in_its_ring() {
            let rich = Lot::new(1, 1);
            let plain = Lot::new(2, 2);
            let mut sim = planning_with(|board| {
                board.place_upgrade(Lot::new(0, 0), UpgradeKind::Treasury);
                board.place(plain, Construction::new(ConstructionKind::Barracks));
            });
            start_battle(&mut sim);
            let enemies = wave_enemies(&mut sim);
            assert!(enemies.len() >= 2);
            let balance = sim.resource::<Balance>();
            let extra = balance.board.upgrades.treasury_bounty;
            let killers = [(rich, extra), (plain, 0)];
            for ((enemy, spec), (lot, bonus)) in enemies.into_iter().zip(killers) {
                let killer = troops_of(&mut sim, lot)[0];
                sim.world_mut()
                    .entity_mut(enemy)
                    .insert(LastAttacker(killer));
                let before = sim.resource::<Treasury>().gold;
                kill(&mut sim, enemy);
                let earned = sim.resource::<Treasury>().gold - before;
                assert_eq!(
                    earned,
                    bounty(&spec, None, &balance.waves) + bonus,
                    "{lot:?}"
                );
            }
        }

        fn gold_for_kill_by(sim: &mut Sim, enemy: Entity, lot: Lot) -> u32 {
            let killer = troops_of(sim, lot)[0];
            sim.world_mut()
                .entity_mut(enemy)
                .insert(LastAttacker(killer));
            let before = sim.resource::<Treasury>().gold;
            kill(sim, enemy);
            sim.resource::<Treasury>().gold - before
        }

        #[test]
        fn trophies_double_the_gold_of_the_kills_of_the_buildings_in_their_row() {
            let proud = Lot::new(1, 1);
            let plain = Lot::new(2, 2);
            let mut sim = planning_with(|board| {
                board.place_upgrade(Lot::new(0, 1), UpgradeKind::Trophies);
                board.place_upgrade(Lot::new(0, 0), UpgradeKind::Treasury);
                board.place(plain, Construction::new(ConstructionKind::Barracks));
            });
            sim.world_mut()
                .insert_resource(Decrees::with(&[Decree::WarSpoils]));
            start_battle(&mut sim);
            let enemies = wave_enemies(&mut sim);
            let balance = sim.resource::<Balance>();
            let extra = balance.board.upgrades.treasury_bounty;
            let (first, first_spec) = enemies[0];
            let (second, second_spec) = enemies[1];
            assert_eq!(
                gold_for_kill_by(&mut sim, first, proud),
                2 * (2 * bounty(&first_spec, None, &balance.waves) + extra)
            );
            assert_eq!(
                gold_for_kill_by(&mut sim, second, plain),
                2 * bounty(&second_spec, None, &balance.waves)
            );
        }

        #[test]
        fn trophies_also_double_the_kill_gold_of_the_market_refinement() {
            use crate::board::refinements::{Refinement, RefinementSlot};
            let proud = Lot::new(1, 1);
            let plain = Lot::new(2, 2);
            let mut sim = planning_with(|board| {
                board.place_upgrade(Lot::new(0, 1), UpgradeKind::Trophies);
                board.place(plain, Construction::new(ConstructionKind::Barracks));
                board.place(
                    Lot::new(2, 0),
                    Construction {
                        refinement: RefinementSlot::Chosen(Refinement::KillGold),
                        ..Construction::at_level(ConstructionKind::Market, 2)
                    },
                );
            });
            start_battle(&mut sim);
            let enemies = wave_enemies(&mut sim);
            let balance = sim.resource::<Balance>();
            let market = balance.board.refinements.kill_gold;
            assert!(market > 0);
            let (first, first_spec) = enemies[0];
            let (second, second_spec) = enemies[1];
            assert_eq!(
                gold_for_kill_by(&mut sim, first, proud),
                2 * (bounty(&first_spec, None, &balance.waves) + market)
            );
            assert_eq!(
                gold_for_kill_by(&mut sim, second, plain),
                bounty(&second_spec, None, &balance.waves) + market
            );
        }

        #[test]
        fn in_a_miserly_wave_the_trophies_bring_no_gold() {
            let proud = Lot::new(1, 1);
            let mut sim = planning_with(|board| {
                board.place_upgrade(Lot::new(0, 1), UpgradeKind::Trophies);
            });
            start_battle(&mut sim);
            let (enemy, _) = wave_enemies(&mut sim)[0];
            sim.world_mut()
                .entity_mut(enemy)
                .insert(WaveTraits::one(WaveTrait::Miserly));
            assert_eq!(gold_for_kill_by(&mut sim, enemy, proud), 0);
        }

        #[test]
        fn altar_regenerates_wounded_troops_in_its_diagonals() {
            let blessed = Lot::new(1, 1);
            let mut sim = planning_with(|board| {
                board.place_upgrade(Lot::new(0, 0), UpgradeKind::Altar);
            });
            start_battle(&mut sim);
            let troop = troops_of(&mut sim, blessed)[0];
            sim.edit::<Health>(troop, |health| health.current = health.max * 0.5);
            let wounded = sim.get::<Health>(troop).current;
            sim.run_secs(1.0);
            assert!(sim.get::<Health>(troop).current > wounded);
        }

        fn shield_of(sim: &Sim, troop: Entity) -> f32 {
            sim.get::<crate::units::shield::Shield>(troop).amount
        }

        fn enact(sim: &mut Sim, decree: crate::cards::decrees::Decree) {
            sim.world_mut()
                .resource_mut::<crate::cards::decrees::Decrees>()
                .enact(decree);
        }

        #[test]
        fn with_the_aegis_the_altar_shields_the_full_troops_in_its_diagonals() {
            let blessed = Lot::new(1, 1);
            let altar = |board: &mut Board| {
                board.place_upgrade(Lot::new(0, 0), UpgradeKind::Altar);
            };
            let mut plain = planning_with(altar);
            start_battle(&mut plain);
            let troop = troops_of(&mut plain, blessed)[0];
            plain.run_secs(1.0);
            assert_eq!(shield_of(&plain, troop), 0.0);

            let mut sim = planning_with(altar);
            enact(&mut sim, crate::cards::decrees::Decree::Aegis);
            start_battle(&mut sim);
            let troop = troops_of(&mut sim, blessed)[0];
            sim.run_secs(1.0);
            let regen = sim.resource::<Balance>().board.upgrades.altar_regen;
            assert!((shield_of(&sim, troop) - regen).abs() < 0.2);
            assert!(!sim.get::<Health>(troop).is_wounded());
        }

        #[test]
        fn a_sanctuary_marks_the_squads_of_its_column() {
            let covered = Lot::new(1, 1);
            let outside = Lot::new(0, 2);
            let mut sim = planning_with(|board| {
                board.place_upgrade(Lot::new(1, 0), UpgradeKind::Sanctuary);
                board.place(outside, Construction::new(ConstructionKind::Barracks));
            });
            start_battle(&mut sim);
            let bonus = sim.resource::<Balance>().board.upgrades.sanctuary_damage;
            let boost_of = |sim: &mut Sim, lot| {
                let troop = troops_of(sim, lot)[0];
                sim.world()
                    .get::<UpgradeBoost>(troop)
                    .map_or(0.0, |boost| boost.shield_damage)
            };
            assert_eq!(boost_of(&mut sim, covered), bonus);
            assert_eq!(boost_of(&mut sim, outside), 0.0);
        }

        #[test]
        fn a_troop_back_from_the_graveyard_comes_back_without_shield() {
            let buried = Lot::new(1, 1);
            let mut sim = planning_with(|board| {
                board.place_upgrade(Lot::new(0, 0), UpgradeKind::Graveyard);
            });
            start_battle(&mut sim);
            let troop = troops_of(&mut sim, buried)[0];
            sim.edit::<crate::units::shield::Shield>(troop, |shield| shield.amount = 30.0);
            sim.edit::<Health>(troop, |health| health.current = 0.0);
            sim.step();
            assert!(sim.is_alive(troop));
            assert!(!sim.get::<Health>(troop).is_wounded());
            assert_eq!(shield_of(&sim, troop), 0.0);
        }

        #[test]
        fn the_shield_is_gone_when_the_battle_ends() {
            let mut sim = planning_with(|_| {});
            start_battle(&mut sim);
            let troop = troops_of(&mut sim, Lot::new(1, 1))[0];
            sim.edit::<crate::units::shield::Shield>(troop, |shield| shield.amount = 30.0);
            for (enemy, _) in wave_enemies(&mut sim) {
                sim.edit::<Health>(enemy, |health| health.current = 0.0);
            }
            let over = sim.run_until(30.0, |sim| {
                *sim.world().resource::<State<RunPhase>>().get() != RunPhase::Battle
            });
            assert!(over);
            let shields = sim
                .world_mut()
                .query::<&crate::units::shield::Shield>()
                .iter(sim.world())
                .filter(|shield| shield.amount > 0.0)
                .count();
            assert_eq!(shields, 0);
        }
    }
}
