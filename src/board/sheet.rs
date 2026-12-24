use bevy::prelude::*;

use crate::board::doctrines::{Doctrine, has_apex};
use crate::board::granary::{granary_troops, waves_to_next_troop};
use crate::board::influence::{
    AreaShape, Multipliers, UpgradeBalance, UpgradeBoost, UpgradeKind, arena_damage, boosted,
    boosted_tower, effective_upgrade, kill_count, placed_upgrades_affecting, second_life,
    source_name, times_counted, upgrade_boost,
};
use crate::board::levels::{
    Specialization, brotherhood_of, fighting_level, tower_damage_factor, troop_rank,
};
use crate::board::millstone::millstone_damage;
use crate::board::multipliers::{
    Because, MultiplierSource, RunSources, fielded_boost, multiplier_sources, ruin_forge_damage,
};
use crate::board::plans::{PlanBalance, PlanKind, plans_of};
use crate::board::refinements::{Refinement, RefinementBalance, house_area, houses_affecting};
use crate::board::ruins::foundation_note;
use crate::board::squads::{FieldedSquad, fielded_squads};
use crate::board::stance::stance;
use crate::board::terrain::{Terrain, TerrainBalance, seen_terrain, served_by, terrain_text};
use crate::board::{
    Board, BoardBalance, Construction, ConstructionKind, Lot, PlacedUpgrade, market_lot_income,
};
use crate::cards::decrees::{
    Decree, DecreeBalance, Decrees, aegis_cap, blood_pact_factor, eagle_eye_factor,
    explosion_damage, great_work_factor, living_wall_health, martyr_heal, retribution_damage,
};
use crate::cards::faction_decrees::{clearing_boost, empty_lots_around};
use crate::cards::fusions::Fusion;
use crate::cards::growth::{chronicle_factor, ruin_factor};
use crate::cards::seals::Seal;
use crate::core::balance::Balance;
use crate::core::text::{signed_percent, times};
use crate::economy::hoard::{mercenary_bonus, pay_troops};
use crate::meta::house_rules::RuleVariant;
use crate::meta::loadout::RunLoadout;
use crate::meta::omens::Omen;
use crate::meta::relics::{RelicId, loadout_effects};
use crate::rounds::audience::visitors::Visitor;
use crate::rounds::embargo::Embargo;
use crate::units::UnitKind;
use crate::units::decree_effects::omen_troop_damage;
use crate::units::kills::{KillBalance, bloodthirst_cadence};
use crate::units::squad_blows::{blade_damage, strong_blow, strongest_blade};
use crate::units::turncoats::{TurncoatBalance, kills_needed};

#[derive(Clone, Debug, PartialEq)]
pub enum LotSheet {
    Upgrade(UpgradeSheet),
    Building(BuildingSheet),
    Terrain(TerrainSheet),
    Ruin(String, Option<TerrainSheet>),
}

impl LotSheet {
    pub fn lines(&self) -> Vec<String> {
        match self {
            Self::Upgrade(sheet) => std::iter::once(sheet.title())
                .chain(sheet.ground.as_ref().map(TerrainSheet::line))
                .chain(sheet.notes.iter().cloned())
                .chain(std::iter::once(sheet.reach()))
                .collect(),
            Self::Terrain(sheet) => [sheet.terrain.name().to_string(), sheet.effect.clone()]
                .into_iter()
                .chain(sheet.arriving.then(|| ARRIVING_TERRAIN.to_string()))
                .collect(),
            Self::Ruin(rule, ground) => std::iter::once(Decree::Foundations.name().to_string())
                .chain(ground.as_ref().map(TerrainSheet::line))
                .chain(std::iter::once(rule.clone()))
                .collect(),
            Self::Building(sheet) => {
                let effects = sheet.effect_lines();
                let effects = match effects.is_empty() {
                    true => vec!["sem efeitos recebidos".to_string()],
                    false => effects,
                };
                std::iter::once(sheet.title())
                    .chain(sheet.ground.as_ref().map(TerrainSheet::line))
                    .chain(sheet.notes.iter().cloned())
                    .chain(effects)
                    .collect()
            }
        }
    }

    pub fn layers(&self) -> Vec<SheetLayer> {
        let effects = match self {
            Self::Upgrade(sheet) => vec![SheetLayer::Sum; 1 + sheet.notes.len()],
            Self::Terrain(sheet) => vec![SheetLayer::Sum; 1 + usize::from(sheet.arriving)],
            Self::Ruin(..) => vec![SheetLayer::Sum],
            Self::Building(sheet) if sheet.effects.is_empty() => {
                vec![SheetLayer::Sum; 1 + sheet.notes.len()]
            }
            Self::Building(sheet) => std::iter::repeat_n(SheetLayer::Sum, sheet.notes.len())
                .chain(sheet.effects.iter().map(|effect| effect.attribute.layer()))
                .collect(),
        };
        std::iter::once(SheetLayer::Title)
            .chain(self.ground().map(|_| SheetLayer::Sum))
            .chain(effects)
            .collect()
    }

    fn ground(&self) -> Option<&TerrainSheet> {
        match self {
            Self::Upgrade(sheet) => sheet.ground.as_ref(),
            Self::Building(sheet) => sheet.ground.as_ref(),
            Self::Ruin(_, ground) => ground.as_ref(),
            Self::Terrain(_) => None,
        }
    }

    pub fn area(&self) -> &[Lot] {
        match self {
            Self::Upgrade(sheet) => &sheet.area,
            Self::Building(sheet) => &sheet.area,
            Self::Terrain(_) | Self::Ruin(..) => &[],
        }
    }

    pub fn marked(&self) -> &[Lot] {
        match self {
            Self::Upgrade(sheet) => &sheet.affected,
            Self::Building(sheet) => &sheet.sources,
            Self::Terrain(_) | Self::Ruin(..) => &[],
        }
    }
}

pub fn lot_sheet<'a>(
    board: &Board,
    run: impl Into<RunSources<'a>>,
    lot: Lot,
    balance: &Balance,
    loadout: &RunLoadout,
    gold: u32,
) -> Option<LotSheet> {
    battle_lot_sheet(
        board,
        run,
        lot,
        balance,
        loadout,
        gold,
        BattleTally::default(),
    )
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BattleTally {
    pub kills: u32,
    pub heat: f32,
}

pub fn battle_lot_sheet<'a>(
    board: &Board,
    run: impl Into<RunSources<'a>>,
    lot: Lot,
    balance: &Balance,
    loadout: &RunLoadout,
    gold: u32,
    tally: BattleTally,
) -> Option<LotSheet> {
    let run = run.into();
    let ground = || terrain_sheet(board, lot, &balance.board.terrains);
    upgrade_sheet(board, lot, &balance.board)
        .map(|sheet| UpgradeSheet {
            notes: seal_note(board, lot, "vale por duas", balance)
                .into_iter()
                .chain(ruin_forge_note(board, lot, run, balance))
                .chain(foundation_note(board, lot, run.decrees))
                .collect(),
            ..sheet
        })
        .map(LotSheet::Upgrade)
        .or_else(|| {
            battle_building_sheet(board, run, lot, balance, loadout, gold, tally)
                .map(LotSheet::Building)
        })
        .or_else(|| {
            foundation_note(board, lot, run.decrees).map(|rule| LotSheet::Ruin(rule, ground()))
        })
        .or_else(|| ground().map(LotSheet::Terrain))
}

#[derive(Clone, Debug, PartialEq)]
pub struct TerrainSheet {
    pub terrain: Terrain,
    pub effect: String,
    pub arriving: bool,
}

const ARRIVING_TERRAIN: &str = "Chega com a próxima expansão";

impl TerrainSheet {
    fn line(&self) -> String {
        format!("{} · {}", self.terrain.name(), self.effect)
    }
}

pub fn terrain_sheet(board: &Board, lot: Lot, balance: &TerrainBalance) -> Option<TerrainSheet> {
    let terrain = seen_terrain(board, lot)?;
    Some(TerrainSheet {
        terrain,
        effect: terrain_text(terrain, balance),
        arriving: !board.contains(lot),
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SheetLayer {
    Title,
    Sum,
    Multiplier,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SheetAttribute {
    FightingLevel,
    Troops,
    Damage,
    HoardDamage,
    GrownDamage,
    Health,
    Speed,
    LastingWarCry,
    Cadence,
    Range,
    Regen,
    Revives,
    Bounty,
    KillGold,
    Income,
    KillCount,
    ArrowDamage,
    Healing,
    LeaderHealth,
    WoundedDamage,
    DamagePerLoss,
    DeathBlast,
    DeathHeal,
    ShieldedDamage,
    ShieldCap,
    ShieldBlast,
    CadencePerKill,
    KillCadence,
    HeatedAim,
    TenthBlow,
    SharedBlade,
    TurnedFoes,
    HoardWeight,
    DamageMultiplier,
    HealthMultiplier,
    UpgradeMultiplier,
    SquadSize,
    CastleHealth,
    FarDamage,
}

impl SheetAttribute {
    pub fn layer(self) -> SheetLayer {
        match self {
            Self::DamageMultiplier
            | Self::HealthMultiplier
            | Self::UpgradeMultiplier
            | Self::SquadSize => SheetLayer::Multiplier,
            _ => SheetLayer::Sum,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::FightingLevel => "Nível de luta",
            Self::Troops => "Tropas",
            Self::Damage => "Dano",
            Self::Health => "Vida",
            Self::Speed => "Velocidade",
            Self::LastingWarCry => "Grito de guerra",
            Self::Cadence => "Cadência",
            Self::Range => "Alcance",
            Self::Regen => "Regeneração",
            Self::Revives => "Retornos",
            Self::Bounty => "Ouro por abate",
            Self::KillGold => "Ouro dos abates",
            Self::Income => "Renda",
            Self::KillCount => "Abates",
            Self::ArrowDamage => "Dano de flechas",
            Self::Healing => "Cura",
            Self::LeaderHealth => "Vida do líder",
            Self::WoundedDamage => "Dano ferido",
            Self::DamagePerLoss => "Dano por baixa",
            Self::DeathBlast => "Explosão na morte",
            Self::DeathHeal => "Cura na morte",
            Self::ShieldedDamage => "Dano com Escudo",
            Self::ShieldCap => "Escudo da cura que sobra",
            Self::ShieldBlast => "Explosão do Escudo que quebra",
            Self::CadencePerKill => "Cadência por abate",
            Self::KillCadence => "Cadência acumulada",
            Self::HeatedAim => "Dano no mesmo alvo",
            Self::TenthBlow => "A cada 10 ataques",
            Self::SharedBlade => "Dano de cada golpe",
            Self::TurnedFoes => "Convertidos",
            Self::HoardDamage => "Dano do ouro guardado",
            Self::GrownDamage => "Dano acumulado",
            Self::HoardWeight => "Ouro guardado",
            Self::DamageMultiplier => "Multiplicador de dano",
            Self::HealthMultiplier => "Multiplicador de vida",
            Self::UpgradeMultiplier => "Multiplicador das Melhorias",
            Self::SquadSize => "Total de tropas",
            Self::CastleHealth => "Vida somada",
            Self::FarDamage => "Dano de longe",
        }
    }

    pub fn amount(self, total: f32) -> String {
        match self {
            Self::Damage
            | Self::Health
            | Self::Speed
            | Self::Cadence
            | Self::Range
            | Self::KillGold
            | Self::Income
            | Self::Healing
            | Self::LeaderHealth
            | Self::WoundedDamage
            | Self::DamagePerLoss
            | Self::ShieldedDamage
            | Self::CadencePerKill
            | Self::KillCadence
            | Self::HeatedAim
            | Self::HoardDamage
            | Self::GrownDamage => signed_percent(total),
            Self::LastingWarCry => "a Batalha inteira".to_string(),
            Self::ShieldCap if total.is_infinite() => "sem limite".to_string(),
            Self::ShieldCap => format!("até {}% da vida", (total * 100.0).round() as i32),
            Self::ShieldBlast => format!("{}% do absorvido", (total * 100.0).round() as i32),
            Self::KillCount | Self::HoardWeight => format!("×{}", total.round() as i32),
            Self::DamageMultiplier | Self::HealthMultiplier | Self::UpgradeMultiplier => {
                times(total)
            }
            Self::SquadSize | Self::SharedBlade => format!("{}", total.round() as i32),
            Self::CastleHealth => {
                format!("{}% da vida do castelo", (total * 100.0).round() as i32)
            }
            Self::FarDamage => format!("até {}", signed_percent(total)),
            Self::TenthBlow => format!("{} de dano", times(total)),
            Self::TurnedFoes if total <= 1.0 => "todo abate".to_string(),
            Self::TurnedFoes => format!("1 a cada {} abates", total.round() as u32),
            Self::Regen => format!("+{}/s", total.round() as i32),
            Self::ArrowDamage => format!("−{}%", (total * 100.0).round() as i32),
            Self::DeathBlast | Self::DeathHeal => format!("{}", total.round() as i32),
            Self::FightingLevel | Self::Troops | Self::Revives | Self::Bounty => {
                format!("+{}", total.round() as i32)
            }
        }
    }
}

fn upgrade_attribute(kind: UpgradeKind) -> Option<SheetAttribute> {
    Some(match kind {
        UpgradeKind::Mirror | UpgradeKind::Arsenal => return None,
        UpgradeKind::Forge | UpgradeKind::Arena | UpgradeKind::Millstone => SheetAttribute::Damage,
        UpgradeKind::Granary => SheetAttribute::Troops,
        UpgradeKind::Banner => SheetAttribute::Speed,
        UpgradeKind::Altar => SheetAttribute::Regen,
        UpgradeKind::Wall => SheetAttribute::Health,
        UpgradeKind::Graveyard => SheetAttribute::Revives,
        UpgradeKind::Workshop => SheetAttribute::Cadence,
        UpgradeKind::Lighthouse => SheetAttribute::Range,
        UpgradeKind::Treasury => SheetAttribute::Bounty,
        UpgradeKind::Sanctuary => SheetAttribute::ShieldedDamage,
        UpgradeKind::Trophies => SheetAttribute::KillCount,
        UpgradeKind::Vault => SheetAttribute::HoardWeight,
    })
}

#[derive(Clone, Debug, PartialEq)]
pub struct EffectSource {
    pub name: &'static str,
    pub count: u32,
    pub lots: Vec<Lot>,
    pub note: Option<String>,
}

impl EffectSource {
    fn label(&self) -> String {
        let counted = match self.count {
            1 => self.name.to_string(),
            count => format!("{} ×{count}", self.name),
        };
        match &self.note {
            Some(note) => format!("{counted} ({note})"),
            None => counted,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReceivedEffect {
    pub attribute: SheetAttribute,
    pub total: f32,
    pub sources: Vec<EffectSource>,
}

impl ReceivedEffect {
    pub fn line(&self) -> String {
        let sources: Vec<String> = self.sources.iter().map(EffectSource::label).collect();
        format!(
            "{} {} {}",
            self.attribute.label(),
            self.attribute.amount(self.total),
            sources.join(", ")
        )
    }

    fn add_source(&mut self, added: EffectSource) {
        let index = match self
            .sources
            .iter()
            .position(|source| source.name == added.name)
        {
            Some(index) => index,
            None => {
                self.sources.push(added);
                return;
            }
        };
        let source = &mut self.sources[index];
        source.count += added.count;
        source.lots.extend(added.lots);
        source.note = source.note.take().or(added.note);
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct BuildingSheet {
    pub kind: ConstructionKind,
    pub level: u8,
    pub fighting_level: u8,
    pub specialization: Option<Specialization>,
    pub doctrine: Option<Doctrine>,
    pub apex: bool,
    pub refinement: Option<&'static str>,
    pub legendary: Option<&'static str>,
    pub notes: Vec<String>,
    pub effects: Vec<ReceivedEffect>,
    pub sources: Vec<Lot>,
    pub area: Vec<Lot>,
    pub ground: Option<TerrainSheet>,
}

impl BuildingSheet {
    pub fn title(&self) -> String {
        let level = match self.fighting_level == self.level {
            true => format!("Nível {}", self.level),
            false => format!("Nível {} · luta no {}", self.level, self.fighting_level),
        };
        let parts = [self.legendary, Some(self.kind.name())]
            .into_iter()
            .flatten()
            .map(str::to_string)
            .chain(std::iter::once(level))
            .chain(self.refinement.map(str::to_string))
            .chain(self.specialization.map(|choice| choice.name().to_string()))
            .chain(self.doctrine.map(|choice| choice.name().to_string()))
            .chain(self.apex_line());
        parts.collect::<Vec<_>>().join(" · ")
    }

    fn apex_line(&self) -> Option<String> {
        self.doctrine
            .filter(|_| self.apex)
            .map(|choice| format!("Ápice: {}", choice.apex_text()))
    }

    pub fn effect_lines(&self) -> Vec<String> {
        self.effects.iter().map(ReceivedEffect::line).collect()
    }

    pub fn source_lots(&self) -> Vec<Lot> {
        self.sources.clone()
    }

    pub fn total(&self, attribute: SheetAttribute) -> f32 {
        self.effects
            .iter()
            .find(|effect| effect.attribute == attribute)
            .map_or(0.0, |effect| effect.total)
    }
}

#[derive(Default)]
struct EffectList {
    effects: Vec<ReceivedEffect>,
}

impl EffectList {
    fn entry(&mut self, attribute: SheetAttribute) -> &mut ReceivedEffect {
        let index = match self.effects.iter().position(|e| e.attribute == attribute) {
            Some(index) => index,
            None => {
                self.effects.push(ReceivedEffect {
                    attribute,
                    total: 0.0,
                    sources: Vec::new(),
                });
                self.effects.len() - 1
            }
        };
        &mut self.effects[index]
    }

    fn add(&mut self, attribute: SheetAttribute, name: &'static str, lot: Option<Lot>) {
        self.add_drawn(attribute, name, lot.into_iter().collect());
    }

    fn add_drawn(&mut self, attribute: SheetAttribute, name: &'static str, lots: Vec<Lot>) {
        self.add_counted(
            attribute,
            EffectSource {
                name,
                count: 1,
                lots,
                note: None,
            },
        );
    }

    fn add_counted(&mut self, attribute: SheetAttribute, source: EffectSource) {
        self.entry(attribute).add_source(source);
    }

    fn set_total(&mut self, attribute: SheetAttribute, total: f32) {
        if let Some(effect) = self.effects.iter_mut().find(|e| e.attribute == attribute) {
            effect.total = total;
        }
    }

    fn finish(mut self) -> Vec<ReceivedEffect> {
        self.effects.sort_by_key(|effect| effect.attribute as u8);
        self.effects
    }
}

fn add_housing(list: &mut EffectList, board: &Board, lot: Lot) {
    for (origin, house) in houses_affecting(board, lot) {
        let name = house.legendary.map_or(house.kind.name(), Fusion::name);
        list.add(SheetAttribute::Troops, name, Some(origin));
        if house.refinement.chosen() == Some(Refinement::Infirmary) {
            list.add(
                SheetAttribute::Health,
                Refinement::Infirmary.name(),
                Some(origin),
            );
        }
    }
}

fn add_pacts(list: &mut EffectList, construction: Construction) {
    if construction.sworn_troops > 0 {
        list.add(SheetAttribute::Troops, Visitor::Deserter.short_name(), None);
    }
    if construction.doubled {
        list.add(SheetAttribute::Troops, Visitor::Seer.short_name(), None);
    }
}

fn terrain_attribute(terrain: Terrain, kind: ConstructionKind) -> SheetAttribute {
    match terrain {
        Terrain::Grove => SheetAttribute::Range,
        Terrain::GoldVein if kind == ConstructionKind::Market => SheetAttribute::Income,
        Terrain::GoldVein => SheetAttribute::KillGold,
        Terrain::Pasture => SheetAttribute::Troops,
    }
}

fn add_terrain(
    list: &mut EffectList,
    board: &Board,
    lot: Lot,
    kind: ConstructionKind,
    balance: &TerrainBalance,
) {
    if let Some(terrain) = served_by(board, lot) {
        list.add(terrain_attribute(terrain, kind), terrain.name(), None);
        list.set_total(SheetAttribute::KillGold, balance.vein_gold);
        list.set_total(SheetAttribute::Income, balance.vein_gold);
    }
}

fn plan_attribute(plan: PlanKind, kind: ConstructionKind) -> Option<SheetAttribute> {
    match (plan, kind) {
        (_, ConstructionKind::Market | ConstructionKind::House) => None,
        (PlanKind::Row, ConstructionKind::Monastery) => Some(SheetAttribute::Healing),
        (PlanKind::Row, _) | (PlanKind::Square, ConstructionKind::Tower) => {
            Some(SheetAttribute::Damage)
        }
        (PlanKind::Square, _) => Some(SheetAttribute::Health),
        (PlanKind::Garrison | PlanKind::Courtyard, _) => None,
    }
}

fn drawn_around(board: &Board, plan: PlanKind, lot: Lot) -> Vec<Lot> {
    plans_of(board, plan)
        .filter(|formed| formed.gains.contains(&lot))
        .flat_map(|formed| formed.lots)
        .filter(|other| *other != lot)
        .collect()
}

fn add_plans(list: &mut EffectList, board: &Board, lot: Lot, kind: ConstructionKind) {
    for plan in PlanKind::ALL {
        let around = drawn_around(board, plan, lot);
        if let Some(attribute) = plan_attribute(plan, kind).filter(|_| !around.is_empty()) {
            list.add_drawn(attribute, plan.name(), around);
        }
    }
}

fn add_fighting_level(
    list: &mut EffectList,
    board: &Board,
    lot: Lot,
    level: u8,
    fighting_level: u8,
) {
    let extra = fighting_level.saturating_sub(level);
    if extra > 0 {
        let brotherhood =
            brotherhood_of(board, lot).filter(|brotherhood| brotherhood.level >= fighting_level);
        let (name, lots) = match brotherhood {
            Some(brotherhood) => (Fusion::BrothersInArms.name(), vec![brotherhood.home]),
            None => {
                let garrison = PlanKind::Garrison;
                (garrison.name(), drawn_around(board, garrison, lot))
            }
        };
        list.add_drawn(SheetAttribute::FightingLevel, name, lots);
        list.set_total(SheetAttribute::FightingLevel, f32::from(extra));
    }
}

fn add_upgrades(
    list: &mut EffectList,
    board: &Board,
    lot: Lot,
    kind: ConstructionKind,
    balance: &PlanBalance,
) {
    for (origin, placed) in placed_upgrades_affecting(board, lot) {
        let upgrade = placed.kind;
        let (true, Some(attribute)) = (gains_from(kind, placed), upgrade_attribute(upgrade)) else {
            continue;
        };
        let name = source_name(board, origin, upgrade);
        let count = times_counted(board, origin, balance);
        list.add_counted(
            attribute,
            EffectSource {
                name,
                count,
                lots: vec![origin],
                note: courtyard_note(count).map(str::to_string),
            },
        );
        match effective_upgrade(board, origin).and_then(|placed| placed.legendary) {
            Some(Fusion::HolyBulwark) => list.add(SheetAttribute::ShieldCap, name, Some(origin)),
            Some(Fusion::WarDrums) => list.add(SheetAttribute::LastingWarCry, name, Some(origin)),
            _ => {}
        }
    }
}

fn add_clearing(
    list: &mut EffectList,
    board: &Board,
    decrees: &Decrees,
    lot: Lot,
    balance: &Balance,
) {
    let boost = clearing_boost(board, lot, decrees, &balance.cards.faction_decrees);
    for (attribute, bonus) in [
        (SheetAttribute::Damage, boost.damage),
        (SheetAttribute::Health, boost.health),
    ] {
        if bonus <= 0.0 {
            continue;
        }
        for empty in empty_lots_around(board, lot) {
            list.add(attribute, Decree::Clearing.name(), Some(empty));
        }
    }
}

fn courtyard_note(count: u32) -> Option<&'static str> {
    (count > 1).then_some(PlanKind::Courtyard.name())
}

pub fn demolitions_label(demolitions: u32) -> String {
    match demolitions {
        1 => "1 Demolição".to_string(),
        demolitions => format!("{demolitions} Demolições"),
    }
}

fn multiplier_note(source: MultiplierSource) -> Option<String> {
    let courtyard = source.lot.and_then(|_| courtyard_note(source.count));
    let parts: Vec<String> = source
        .because
        .map(|because| match because {
            Because::Demolitions(demolitions) => demolitions_label(demolitions),
            Because::EmptyLots => "Lotes vazios".to_string(),
        })
        .into_iter()
        .chain(courtyard.map(str::to_string))
        .collect();
    (!parts.is_empty()).then(|| parts.join(", "))
}

fn ruin_forge_note(board: &Board, lot: Lot, run: RunSources, balance: &Balance) -> Option<String> {
    let placed = effective_upgrade(board, lot)?;
    (placed.legendary == Some(Fusion::RuinForge)).then(|| {
        format!(
            "Multiplicador de dano hoje: {} ({})",
            times(ruin_forge_damage(run.demolitions, &balance.board.upgrades)),
            demolitions_label(run.demolitions)
        )
    })
}

fn add_multipliers(
    list: &mut EffectList,
    board: &Board,
    lot: Lot,
    run: RunSources,
    balance: &Balance,
) {
    for source in multiplier_sources(board, lot, run, balance) {
        let shown = EffectSource {
            name: source.name,
            count: source.count,
            lots: source.lot.into_iter().collect(),
            note: multiplier_note(source),
        };
        if source.gives.damage != Multipliers::default().damage {
            list.add_counted(SheetAttribute::DamageMultiplier, shown.clone());
        }
        if source.gives.health != Multipliers::default().health {
            list.add_counted(SheetAttribute::HealthMultiplier, shown);
        }
    }
}

fn add_great_work(
    list: &mut EffectList,
    board: &Board,
    decrees: &Decrees,
    lot: Lot,
    kind: ConstructionKind,
) {
    let amplifies = placed_upgrades_affecting(board, lot)
        .into_iter()
        .any(|(_, placed)| placed.kind.is_percentage() && gains_from(kind, placed));
    if !amplifies {
        return;
    }
    for _ in 0..decrees.count(Decree::GreatWork) {
        list.add(
            SheetAttribute::UpgradeMultiplier,
            Decree::GreatWork.name(),
            None,
        );
    }
}

fn refinement_attribute(refinement: Refinement) -> Option<SheetAttribute> {
    match refinement {
        Refinement::ExtraTroop => Some(SheetAttribute::Troops),
        Refinement::Health => Some(SheetAttribute::Health),
        Refinement::ShieldWall => Some(SheetAttribute::ArrowDamage),
        Refinement::Damage => Some(SheetAttribute::Damage),
        Refinement::Cadence => Some(SheetAttribute::Cadence),
        Refinement::Reach => Some(SheetAttribute::Range),
        Refinement::Healing => Some(SheetAttribute::Healing),
        Refinement::Income
        | Refinement::InterestCap
        | Refinement::KillGold
        | Refinement::Bunks
        | Refinement::RingArea
        | Refinement::Infirmary => None,
    }
}

fn add_refinement(list: &mut EffectList, refinement: Option<Refinement>) {
    if let Some((refinement, attribute)) =
        refinement.and_then(|chosen| Some((chosen, refinement_attribute(chosen)?)))
    {
        list.add(attribute, refinement.name(), None);
    }
}

fn add_tower_doctrine(list: &mut EffectList, doctrine: Option<Doctrine>, heat: f32) {
    match doctrine {
        Some(Doctrine::Lookout) => {
            list.add(SheetAttribute::Range, Doctrine::Lookout.name(), None);
        }
        Some(Doctrine::HeatedAim) if heat > 0.0 => {
            list.add(SheetAttribute::HeatedAim, Doctrine::HeatedAim.name(), None);
            list.set_total(SheetAttribute::HeatedAim, heat);
        }
        _ => {}
    }
}

fn squad_decrees(troop: UnitKind) -> Vec<(Decree, SheetAttribute)> {
    let mut decrees = vec![
        (Decree::Recruitment, SheetAttribute::Troops),
        (Decree::Vanguard, SheetAttribute::LeaderHealth),
        (Decree::Fury, SheetAttribute::WoundedDamage),
        (Decree::BloodPact, SheetAttribute::DamagePerLoss),
        (Decree::ExplosiveDeath, SheetAttribute::DeathBlast),
        (Decree::Aegis, SheetAttribute::ShieldCap),
        (Decree::Retribution, SheetAttribute::ShieldBlast),
    ];
    match troop {
        UnitKind::Monk => decrees.push((Decree::Martyrs, SheetAttribute::DeathHeal)),
        UnitKind::Archer => decrees.push((Decree::EagleEye, SheetAttribute::FarDamage)),
        UnitKind::Warrior | UnitKind::Lancer => {
            decrees.push((Decree::LivingWall, SheetAttribute::CastleHealth));
        }
    }
    decrees
}

fn add_decrees(list: &mut EffectList, decrees: &Decrees, troop: UnitKind) {
    for (decree, attribute) in squad_decrees(troop) {
        for _ in 0..decrees.count(decree) {
            list.add(attribute, decree.name(), None);
        }
    }
}

fn kills_enemies(kind: ConstructionKind) -> bool {
    kind == ConstructionKind::Tower || kind.troop().is_some_and(|troop| troop != UnitKind::Monk)
}

fn add_bloodthirst(list: &mut EffectList, decrees: &Decrees, kills: u32, balance: &KillBalance) {
    let name = Decree::Bloodthirst.name();
    for _ in 0..decrees.count(Decree::Bloodthirst) {
        list.add(SheetAttribute::CadencePerKill, name, None);
    }
    list.set_total(
        SheetAttribute::CadencePerKill,
        bloodthirst_cadence(1, decrees, balance),
    );
    let built_up = bloodthirst_cadence(kills, decrees, balance);
    if built_up > 0.0 {
        list.add(SheetAttribute::KillCadence, name, None);
        list.set_total(SheetAttribute::KillCadence, built_up);
    }
}

fn add_hoard(list: &mut EffectList, decrees: &Decrees, vaults: u32, gold: u32, balance: &Balance) {
    for _ in 0..decrees.count(Decree::Mercenaries) {
        list.add(
            SheetAttribute::HoardDamage,
            Decree::Mercenaries.name(),
            None,
        );
    }
    for decree in [Decree::WarChronicle, Decree::RuinSpoils] {
        for _ in 0..decrees.count(decree) {
            list.add(SheetAttribute::GrownDamage, decree.name(), None);
        }
    }
    if pay_troops(gold, vaults, decrees, &balance.hoard) > 0 {
        for _ in 0..decrees.count(Decree::Pay) {
            list.add(SheetAttribute::Troops, Decree::Pay.name(), None);
        }
    }
}

fn add_faction_blows(
    list: &mut EffectList,
    board: &Board,
    run: RunSources,
    lot: Lot,
    balance: &Balance,
    loadout: &RunLoadout,
    gold: u32,
) {
    let copies = run.decrees.count(Decree::TenthBlow);
    for _ in 0..copies {
        list.add(SheetAttribute::TenthBlow, Decree::TenthBlow.name(), None);
    }
    list.set_total(
        SheetAttribute::TenthBlow,
        strong_blow(copies, &balance.squad_blows),
    );
    if !run.decrees.has(Decree::SameBlade) {
        return;
    }
    let blades = fielded_squads(board, run, loadout, gold, balance, None)
        .into_iter()
        .filter(|fielded| fielded.squad.size > 0)
        .map(|FieldedSquad { lot, squad, .. }| {
            (lot, blade_damage(squad.kind, Some(&squad.boost), balance))
        });
    if let Some((origin, damage)) = strongest_blade(blades).filter(|(origin, _)| *origin != lot) {
        list.add(
            SheetAttribute::SharedBlade,
            Decree::SameBlade.name(),
            Some(origin),
        );
        list.set_total(SheetAttribute::SharedBlade, damage);
    }
}

fn add_turncoats(
    list: &mut EffectList,
    legendary: Option<Fusion>,
    decrees: &Decrees,
    balance: &TurncoatBalance,
) {
    let renegades = legendary == Some(Fusion::Renegades);
    let needed = match renegades {
        true => Some(1),
        false => kills_needed(decrees, balance),
    };
    let Some(needed) = needed else {
        return;
    };
    if renegades {
        list.add(SheetAttribute::TurnedFoes, Fusion::Renegades.name(), None);
    }
    for _ in 0..decrees.count(Decree::Turncoat) {
        list.add(SheetAttribute::TurnedFoes, Decree::Turncoat.name(), None);
    }
    list.set_total(SheetAttribute::TurnedFoes, needed as f32);
}

fn add_relics(list: &mut EffectList, loadout: &RunLoadout, balance: &Balance) {
    if loadout_effects(loadout, balance).squad_troops > 0 {
        list.add(SheetAttribute::Troops, RelicId::WarHorn.name(), None);
    }
}

fn add_omen(list: &mut EffectList, loadout: &RunLoadout) {
    let Some(omen) = loadout.omen else {
        return;
    };
    let attributes: &[SheetAttribute] = match omen {
        Omen::Firstborn => &[SheetAttribute::SquadSize],
        Omen::SecondLife => &[SheetAttribute::Revives, SheetAttribute::HealthMultiplier],
        Omen::Storm => &[SheetAttribute::DamageMultiplier],
        _ => &[],
    };
    for attribute in attributes {
        list.add(*attribute, omen.name(), None);
    }
}

fn fielded_troops(
    board: &Board,
    run: RunSources,
    lot: Lot,
    balance: &Balance,
    loadout: &RunLoadout,
    gold: u32,
) -> u32 {
    fielded_squads(board, run, loadout, gold, balance, None)
        .into_iter()
        .find(|fielded| fielded.lot == lot)
        .map_or(0, |fielded| fielded.squad.size)
}

fn extra_troops(
    board: &Board,
    run: RunSources,
    lot: Lot,
    balance: &Balance,
    loadout: &RunLoadout,
    gold: u32,
) -> u32 {
    let base = board
        .construction(lot)
        .and_then(|construction| {
            Some((
                construction.kind.troop()?,
                fighting_level(board, lot, &balance.board.plans)?,
            ))
        })
        .map_or(0, |(troop, level)| balance.board.squad_size(troop, level));
    let plain = RunLoadout {
        omen: loadout.omen.filter(|omen| *omen != Omen::Firstborn),
        ..loadout.clone()
    };
    fielded_troops(board, run, lot, balance, &plain, gold).saturating_sub(base)
}

fn decree_total(attribute: SheetAttribute, decrees: &Decrees, balance: &DecreeBalance) -> f32 {
    let stacks = |decree| decrees.count(decree) as f32;
    match attribute {
        SheetAttribute::LeaderHealth => stacks(Decree::Vanguard) * balance.vanguard_health_bonus,
        SheetAttribute::WoundedDamage => stacks(Decree::Fury) * balance.fury_damage_bonus,
        SheetAttribute::DamagePerLoss => blood_pact_factor(1, decrees, balance) - 1.0,
        SheetAttribute::DeathBlast => explosion_damage(decrees, balance),
        SheetAttribute::CastleHealth => living_wall_health(1.0, decrees, balance),
        SheetAttribute::FarDamage => eagle_eye_factor(1.0, 1.0, decrees, balance) - 1.0,
        SheetAttribute::DeathHeal => martyr_heal(decrees, balance),
        SheetAttribute::ShieldBlast => retribution_damage(1.0, decrees, balance),
        _ => 0.0,
    }
}

fn fill_totals(
    list: &mut EffectList,
    board: &Board,
    run: RunSources,
    lot: Lot,
    balance: &Balance,
    loadout: &RunLoadout,
    gold: u32,
) {
    let decrees = run.decrees;
    let works = great_work_factor(decrees, &balance.decrees);
    let house = board
        .construction(lot)
        .map(|construction| house_boost(construction.kind, loadout, balance))
        .unwrap_or_default();
    let boost = second_life(
        fielded_boost(board, lot, run, balance).plus(house),
        loadout,
        &balance.omens,
    );
    let squad = fielded_troops(board, run, lot, balance, loadout, gold);
    let troops = extra_troops(board, run, lot, balance, loadout, gold);
    let is_tower = board
        .construction(lot)
        .is_some_and(|construction| construction.kind == ConstructionKind::Tower);
    let summed_damage = match is_tower {
        true => boost.damage + boost.tower_damage,
        false => boost.damage,
    };
    let totals = [
        (SheetAttribute::Troops, troops as f32),
        (SheetAttribute::Damage, summed_damage),
        (
            SheetAttribute::HoardDamage,
            mercenary_bonus(gold, boost.vaults, decrees, &balance.hoard),
        ),
        (
            SheetAttribute::GrownDamage,
            chronicle_factor(decrees, &balance.growth) * ruin_factor(decrees, &balance.growth)
                - 1.0,
        ),
        (SheetAttribute::HoardWeight, (1 + boost.vaults) as f32),
        (SheetAttribute::Health, boost.health),
        (SheetAttribute::Speed, boost.speed),
        (SheetAttribute::Cadence, boost.cadence),
        (SheetAttribute::Range, boost.range),
        (SheetAttribute::Regen, boost.regen),
        (SheetAttribute::Revives, boost.revives as f32),
        (SheetAttribute::Bounty, boost.bounty as f32),
        (
            SheetAttribute::KillCount,
            kill_count(boost.trophies, &balance.board.upgrades) as f32,
        ),
        (
            SheetAttribute::ArrowDamage,
            arrow_reduction(board, lot, &balance.board.refinements),
        ),
        (SheetAttribute::Healing, boost.heal),
        (SheetAttribute::ShieldedDamage, boost.shield_damage),
        (
            SheetAttribute::ShieldCap,
            aegis_cap(decrees, loadout, balance),
        ),
        (
            SheetAttribute::DamageMultiplier,
            boost.multipliers.damage * omen_troop_damage(loadout, &balance.omens),
        ),
        (SheetAttribute::HealthMultiplier, boost.multipliers.health),
        (SheetAttribute::SquadSize, squad as f32),
        (SheetAttribute::UpgradeMultiplier, works),
    ];
    for (attribute, total) in totals {
        list.set_total(attribute, total);
    }
    for attribute in [
        SheetAttribute::LeaderHealth,
        SheetAttribute::WoundedDamage,
        SheetAttribute::DamagePerLoss,
        SheetAttribute::DeathBlast,
        SheetAttribute::DeathHeal,
        SheetAttribute::ShieldBlast,
        SheetAttribute::CastleHealth,
        SheetAttribute::FarDamage,
    ] {
        list.set_total(
            attribute,
            decree_total(attribute, decrees, &balance.decrees),
        );
    }
    if boost.boundless_shield {
        list.set_total(SheetAttribute::ShieldCap, f32::INFINITY);
    }
}

fn house_boost(kind: ConstructionKind, loadout: &RunLoadout, balance: &Balance) -> UpgradeBoost {
    let rule = loadout.rule();
    if rule.variant == RuleVariant::Original {
        return UpgradeBoost::default();
    }
    let own = rule.construction_boost(kind, &balance.lineages);
    kind.troop().map_or(own, |troop| {
        own.plus(rule.troop_boost(troop, &balance.lineages))
    })
}

fn add_house_rule(
    list: &mut EffectList,
    kind: ConstructionKind,
    loadout: &RunLoadout,
    balance: &Balance,
) {
    let boost = house_boost(kind, loadout, balance);
    let shielded = kind.troop().is_some() && loadout.rule().innate_aegis(&balance.lineages) > 0;
    let given = [
        (SheetAttribute::Range, boost.range != 0.0),
        (SheetAttribute::Healing, boost.heal != 0.0),
        (SheetAttribute::ShieldCap, shielded),
    ];
    for (attribute, _) in given.into_iter().filter(|(_, given)| *given) {
        list.add(attribute, loadout.lineage.name(), None);
    }
}

fn arrow_reduction(board: &Board, lot: Lot, balance: &RefinementBalance) -> f32 {
    let walled = board.construction(lot).is_some_and(|construction| {
        construction.refinement.chosen() == Some(Refinement::ShieldWall)
    });
    match walled {
        true => balance.shield_wall_arrow_reduction,
        false => 0.0,
    }
}

fn origin_lots(effects: &[ReceivedEffect]) -> Vec<Lot> {
    let mut lots: Vec<Lot> = effects
        .iter()
        .flat_map(|effect| effect.sources.iter())
        .flat_map(|source| source.lots.iter().copied())
        .collect();
    lots.sort();
    lots.dedup();
    lots
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FightingFigures {
    pub health: Option<f32>,
    pub damage: Option<f32>,
}

impl FightingFigures {
    pub fn text(&self) -> String {
        let health = self.health.map(|health| format!("vida {}", health.round()));
        let damage = self.damage.map(|damage| format!("dano {}", damage.round()));
        let figures: Vec<String> = health.into_iter().chain(damage).collect();
        figures.join(" e ")
    }
}

pub fn fighting_figures<'a>(
    board: &Board,
    run: impl Into<RunSources<'a>>,
    lot: Lot,
    balance: &Balance,
    loadout: &RunLoadout,
    gold: u32,
    embargo: Option<Embargo>,
) -> Option<FightingFigures> {
    let run = run.into();
    if board.construction(lot)?.kind == ConstructionKind::Tower {
        let shot = tower_shot(board, run, lot, balance, embargo)?;
        return Some(FightingFigures {
            health: None,
            damage: Some(shot),
        });
    }
    let fielded = fielded_squads(board, run, loadout, gold, balance, embargo)
        .into_iter()
        .find(|fielded| fielded.lot == lot)?;
    squad_figures(board, &fielded, balance)
}

pub fn tower_shot(
    board: &Board,
    run: RunSources,
    lot: Lot,
    balance: &Balance,
    embargo: Option<Embargo>,
) -> Option<f32> {
    let level = fighting_level(board, lot, &balance.board.plans)?;
    let boost = fielded_boost(board, lot, run, balance);
    let shot = boosted_tower(balance.tower_attack, Some(&boost)).damage;
    let rank = tower_damage_factor(level, &balance.constructions);
    let strength = stance(board, lot, embargo).strength(&balance.embargoes);
    Some(shot * rank * strength)
}

pub fn squad_figures(
    board: &Board,
    fielded: &FieldedSquad,
    balance: &Balance,
) -> Option<FightingFigures> {
    let level = fighting_level(board, fielded.lot, &balance.board.plans)?;
    let stats = boosted(
        *balance.combat(fielded.squad.kind),
        Some(&fielded.squad.boost),
    );
    let rank = troop_rank(level, &balance.constructions).strengthened(fielded.strength);
    Some(FightingFigures {
        health: Some(stats.max_health * rank.health),
        damage: (fielded.squad.kind != UnitKind::Monk).then_some(stats.damage * rank.damage),
    })
}

fn seal_note(board: &Board, lot: Lot, effect: &str, balance: &Balance) -> Option<String> {
    let record = board.record(lot);
    let seal = record.seal?;
    let rule = match seal {
        Seal::Twin => effect.to_string(),
        seal => seal.note(record.battles, &balance.cards.seals),
    };
    Some(format!("{}: {rule}", seal.name()))
}

fn building_seal_note(
    board: &Board,
    lot: Lot,
    construction: Construction,
    balance: &Balance,
) -> Option<String> {
    let effect = match construction.kind {
        ConstructionKind::Tower => "duas flechas por disparo".to_string(),
        ConstructionKind::House => "o dobro de tropas nos vizinhos".to_string(),
        ConstructionKind::Market => {
            let income = market_lot_income(board, lot, &balance.board).unwrap_or_default();
            format!("renda em dobro, +{income} por dia")
        }
        _ => "dois Esquadrões".to_string(),
    };
    seal_note(board, lot, &effect, balance)
}

fn force_notes(squad: &FieldedSquad) -> Vec<String> {
    if squad.requested <= squad.squad.size {
        return Vec::new();
    }
    let boost = squad.squad.boost;
    let total = |own: f32| times(own * squad.strength);
    vec![
        format!(
            "Tropas pedidas {}, entram {} · Força extra {}",
            squad.requested,
            squad.squad.size,
            signed_percent(squad.strength - 1.0)
        ),
        format!(
            "Com ela: vida {}, dano {}, cura {}",
            total((1.0 + boost.health) * boost.multipliers.health),
            total((1.0 + boost.damage) * boost.multipliers.damage),
            total(1.0 + boost.heal)
        ),
    ]
}

pub fn building_sheet<'a>(
    board: &Board,
    run: impl Into<RunSources<'a>>,
    lot: Lot,
    balance: &Balance,
    loadout: &RunLoadout,
    gold: u32,
) -> Option<BuildingSheet> {
    battle_building_sheet(
        board,
        run,
        lot,
        balance,
        loadout,
        gold,
        BattleTally::default(),
    )
}

pub fn battle_building_sheet<'a>(
    board: &Board,
    run: impl Into<RunSources<'a>>,
    lot: Lot,
    balance: &Balance,
    loadout: &RunLoadout,
    gold: u32,
    tally: BattleTally,
) -> Option<BuildingSheet> {
    let run = run.into();
    let decrees = run.decrees;
    let construction = board.construction(lot)?;
    let mut list = EffectList::default();
    if let Some(troop) = construction.kind.troop() {
        let vaults = upgrade_boost(board, lot, &balance.board).vaults;
        add_housing(&mut list, board, lot);
        add_decrees(&mut list, decrees, troop);
        add_hoard(&mut list, decrees, vaults, gold, balance);
        add_relics(&mut list, loadout, balance);
        if troop != UnitKind::Monk {
            add_faction_blows(&mut list, board, run, lot, balance, loadout, gold);
            add_turncoats(
                &mut list,
                construction.legendary,
                decrees,
                &balance.turncoats,
            );
        }
        add_pacts(&mut list, construction);
        add_omen(&mut list, loadout);
    }
    if kills_enemies(construction.kind) {
        add_bloodthirst(&mut list, decrees, tally.kills, &balance.kills);
    }
    let fighting_level =
        fighting_level(board, lot, &balance.board.plans).unwrap_or(construction.level);
    add_fighting_level(&mut list, board, lot, construction.level, fighting_level);
    add_upgrades(
        &mut list,
        board,
        lot,
        construction.kind,
        &balance.board.plans,
    );
    add_plans(&mut list, board, lot, construction.kind);
    add_terrain(
        &mut list,
        board,
        lot,
        construction.kind,
        &balance.board.terrains,
    );
    add_clearing(&mut list, board, decrees, lot, balance);
    add_multipliers(&mut list, board, lot, run, balance);
    add_great_work(&mut list, board, decrees, lot, construction.kind);
    add_refinement(&mut list, construction.refinement.chosen());
    add_tower_doctrine(&mut list, construction.doctrine, tally.heat);
    add_house_rule(&mut list, construction.kind, loadout, balance);
    fill_totals(&mut list, board, run, lot, balance, loadout, gold);
    let effects = list.finish();
    let squad = fielded_squads(board, run, loadout, gold, balance, None)
        .into_iter()
        .find(|fielded| fielded.lot == lot);
    let notes = building_seal_note(board, lot, construction, balance)
        .into_iter()
        .chain(squad.map_or_else(Vec::new, |squad| force_notes(&squad)))
        .chain(foundation_note(board, lot, decrees))
        .collect();
    Some(BuildingSheet {
        notes,
        kind: construction.kind,
        level: construction.level,
        fighting_level,
        specialization: construction.specialization,
        doctrine: construction.doctrine,
        apex: has_apex(construction),
        refinement: construction.refinement.chosen().map(Refinement::name),
        legendary: construction.legendary.map(Fusion::name),
        sources: origin_lots(&effects),
        effects,
        area: house_area(board, lot),
        ground: terrain_sheet(board, lot, &balance.board.terrains),
    })
}

#[derive(Clone, Debug, PartialEq)]
pub struct UpgradeSheet {
    pub kind: UpgradeKind,
    pub effective: Option<PlacedUpgrade>,
    pub effect: String,
    pub notes: Vec<String>,
    pub counts: u32,
    pub area: Vec<Lot>,
    pub affected: Vec<Lot>,
    pub ground: Option<TerrainSheet>,
}

pub const IDLE_MIRROR: &str = "sem Melhoria à esquerda para copiar";

impl UpgradeSheet {
    pub fn shape(&self) -> Option<AreaShape> {
        self.effective.and_then(|placed| placed.kind.shape())
    }

    pub fn title(&self) -> String {
        let mirror = (self.kind == UpgradeKind::Mirror).then_some(self.kind.name());
        let effective = self
            .effective
            .map(|placed| placed.legendary.map_or(placed.kind.name(), Fusion::name));
        let shape = self.shape().map(AreaShape::label);
        let counts =
            courtyard_note(self.counts).map(|plan| format!("conta {} vezes ({plan})", self.counts));
        let effect = Some(self.effect.as_str());
        let parts: Vec<&str> = [mirror, effective, shape, effect, counts.as_deref()]
            .into_iter()
            .flatten()
            .collect();
        parts.join(" · ")
    }

    pub fn reach(&self) -> String {
        match self.affected.len() {
            0 => "sem construções afetadas".to_string(),
            1 => "afetando 1 construção".to_string(),
            count => format!("afetando {count} construções"),
        }
    }
}

pub fn upgrade_effect(kind: UpgradeKind, balance: &UpgradeBalance) -> String {
    match kind {
        UpgradeKind::Forge => format!("{} de dano", signed_percent(balance.forge_damage)),
        UpgradeKind::Banner => format!("{} de velocidade", signed_percent(balance.banner_speed)),
        UpgradeKind::Altar => format!("regenera {} de vida/s", balance.altar_regen),
        UpgradeKind::Wall => format!("{} de vida", signed_percent(balance.wall_health)),
        UpgradeKind::Graveyard => revives_effect(balance.graveyard_revives),
        UpgradeKind::Workshop => {
            format!("{} de cadência", signed_percent(balance.workshop_cadence))
        }
        UpgradeKind::Lighthouse => {
            format!("{} de alcance", signed_percent(balance.lighthouse_range))
        }
        UpgradeKind::Treasury => format!("+{} de ouro por abate", balance.treasury_bounty),
        UpgradeKind::Sanctuary => {
            format!(
                "{} de dano com Escudo",
                signed_percent(balance.sanctuary_damage)
            )
        }
        UpgradeKind::Trophies => match kill_count(1, balance) {
            2 => "abates contam em dobro".to_string(),
            count => format!("abates contam {count} vezes"),
        },
        UpgradeKind::Vault => "ouro guardado conta em dobro".to_string(),
        UpgradeKind::Arsenal => format!("{} de dano", times(balance.arsenal_damage)),
        UpgradeKind::Arena => format!(
            "{} de dano a cada {} abates",
            signed_percent(balance.arena_damage_per_step),
            balance.arena_kills_per_step
        ),
        UpgradeKind::Millstone => format!(
            "{} de dano das Torres por tropa sacrificada",
            signed_percent(balance.millstone_damage_per_troop)
        ),
        UpgradeKind::Granary => format!(
            "+1 tropa a cada {} Ondas eliminadas",
            balance.granary_waves_per_troop
        ),
        UpgradeKind::Mirror => "repete a Melhoria à esquerda".to_string(),
    }
}

fn kills_label(kills: u32) -> String {
    match kills {
        1 => "1 abate acumulado".to_string(),
        kills => format!("{kills} abates acumulados"),
    }
}

fn ground_label(troops: u32) -> String {
    match troops {
        1 => "1 tropa sacrificada".to_string(),
        troops => format!("{troops} tropas sacrificadas"),
    }
}

fn troops_label(troops: u32) -> String {
    match troops {
        1 => "1 tropa".to_string(),
        troops => format!("{troops} tropas"),
    }
}

fn waves_label(waves: u32) -> String {
    match waves {
        1 => "falta 1 Onda para a próxima".to_string(),
        waves => format!("faltam {waves} Ondas para a próxima"),
    }
}

fn revives_effect(revives: u32) -> String {
    match revives {
        1 => "tropas voltam 1 vez".to_string(),
        revives => format!("tropas voltam {revives} vezes"),
    }
}

pub fn placed_upgrade_effect(placed: PlacedUpgrade, balance: &UpgradeBalance) -> String {
    match (placed.kind, placed.legendary) {
        (UpgradeKind::Graveyard, Some(Fusion::MartyrLegion)) => {
            revives_effect(balance.legion_revives)
        }
        (UpgradeKind::Sanctuary, Some(Fusion::HolyBulwark)) => format!(
            "{}, Escudo sem limite",
            upgrade_effect(UpgradeKind::Sanctuary, balance)
        ),
        (UpgradeKind::Banner, Some(Fusion::WarDrums)) => format!(
            "{}, Grito de guerra a Batalha inteira",
            upgrade_effect(UpgradeKind::Banner, balance)
        ),
        (UpgradeKind::Arena, _) => format!(
            "{} de dano, {}",
            signed_percent(arena_damage(placed.growth, balance)),
            kills_label(placed.growth)
        ),
        (UpgradeKind::Millstone, Some(Fusion::BoneEngine)) => format!(
            "{} de dano, {}",
            signed_percent(millstone_damage(placed.growth, balance)),
            ground_label(placed.growth)
        ),
        (UpgradeKind::Millstone, _) => format!(
            "{} de dano das Torres, {}",
            signed_percent(millstone_damage(placed.growth, balance)),
            ground_label(placed.growth)
        ),
        (UpgradeKind::Granary, _) => format!(
            "+{}, {}",
            troops_label(granary_troops(placed.growth, balance)),
            waves_label(waves_to_next_troop(placed.growth, balance))
        ),
        (kind, _) => upgrade_effect(kind, balance),
    }
}

pub fn benefits_from(construction: ConstructionKind, upgrade: UpgradeKind) -> bool {
    match construction {
        ConstructionKind::Tower => matches!(
            upgrade,
            UpgradeKind::Forge
                | UpgradeKind::Workshop
                | UpgradeKind::Lighthouse
                | UpgradeKind::Trophies
                | UpgradeKind::Arsenal
                | UpgradeKind::Arena
                | UpgradeKind::Millstone
        ),
        kind => kind.troop().is_some() && upgrade != UpgradeKind::Millstone,
    }
}

pub fn gains_from(construction: ConstructionKind, placed: PlacedUpgrade) -> bool {
    let feeds_troops = placed.legendary == Some(Fusion::BoneEngine);
    benefits_from(construction, placed.kind) || (feeds_troops && construction.troop().is_some())
}

pub fn upgrade_sheet(board: &Board, lot: Lot, balance: &BoardBalance) -> Option<UpgradeSheet> {
    let kind = board.upgrade(lot)?;
    let effective = effective_upgrade(board, lot);
    let area = effective.map_or_else(Vec::new, |placed| placed.kind.area(lot, board.size()));
    let affected = area
        .iter()
        .copied()
        .filter(|lot| {
            board.construction(*lot).is_some_and(|construction| {
                effective.is_some_and(|placed| gains_from(construction.kind, placed))
            })
        })
        .collect();
    Some(UpgradeSheet {
        kind,
        effective,
        effect: effective.map_or_else(
            || IDLE_MIRROR.to_string(),
            |placed| placed_upgrade_effect(placed, &balance.upgrades),
        ),
        notes: Vec::new(),
        counts: times_counted(board, lot, &balance.plans),
        area,
        affected,
        ground: terrain_sheet(board, lot, &balance.terrains),
    })
}

#[cfg(test)]
mod omen_tests {
    use super::*;
    use crate::board::Construction;
    use crate::board::firstborns::firstborn_size;

    const ELDEST: Lot = Lot::new(1, 1);
    const YOUNGER: Lot = Lot::new(0, 0);

    fn lines(omen: Omen, lot: Lot) -> Vec<String> {
        let mut board = Board::default();
        board.place(
            ELDEST,
            Construction::at_level(ConstructionKind::Barracks, 3),
        );
        board.place(YOUNGER, Construction::new(ConstructionKind::Barracks));
        let loadout = RunLoadout {
            omen: Some(omen),
            ..RunLoadout::default()
        };
        let decrees = Decrees::default();
        building_sheet(&board, &decrees, lot, &Balance::default(), &loadout, 0)
            .expect("Ficha")
            .effect_lines()
    }

    #[test]
    fn the_sheet_shows_the_whole_squad_of_the_firstborns() {
        let balance = Balance::default();
        let sizes = balance.board.squad_sizes;
        let squad = |size, eldest| {
            let whole = firstborn_size(size, eldest, &balance.omens);
            [format!("Total de tropas {whole} Primogênitos")]
        };
        assert_eq!(lines(Omen::Firstborn, ELDEST), squad(sizes[2], true));
        assert_eq!(lines(Omen::Firstborn, YOUNGER), squad(sizes[0], false));
    }

    #[test]
    fn the_sheet_shows_the_second_life_and_the_storm() {
        assert_eq!(
            lines(Omen::SecondLife, ELDEST),
            [
                "Retornos +1 Segunda vida",
                "Multiplicador de vida ×0,5 Segunda vida"
            ]
        );
        assert_eq!(
            lines(Omen::Storm, ELDEST),
            ["Multiplicador de dano ×0,8 Tempestade"]
        );
        assert!(lines(Omen::Tide, ELDEST).is_empty());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::levels::Specialization;
    use crate::board::refinements::{Refinement, RefinementSlot};
    use crate::board::squads::mustered_squad;
    use crate::board::{Construction, ConstructionKind, squad_for};
    use crate::buildings::works::{Work, Works};
    use crate::cards::decrees::{Decree, recruited};
    use crate::units::UnitKind;

    fn decreed(decrees: &[Decree]) -> Decrees {
        Decrees::with(decrees)
    }

    fn barracks_between_two_forges() -> Board {
        let mut board = Board::new(UVec2::new(3, 3));
        board.place(
            Lot::new(1, 1),
            Construction::at_level(ConstructionKind::Barracks, 2),
        );
        board.place_upgrade(Lot::new(0, 1), UpgradeKind::Forge);
        board.place_upgrade(Lot::new(2, 1), UpgradeKind::Forge);
        board
    }

    #[test]
    fn building_sheet_names_the_building_and_sums_repeated_upgrades() {
        let sheet = building_sheet(
            &barracks_between_two_forges(),
            &Decrees::default(),
            Lot::new(1, 1),
            &Balance::default(),
            &RunLoadout::default(),
            0,
        )
        .expect("barracks sheet");
        assert_eq!(sheet.title(), "Quartel · Nível 2");
        assert_eq!(sheet.effect_lines(), vec!["Dano +50% Forja ×2"]);
        let mut sources = sheet.source_lots();
        sources.sort();
        assert_eq!(sources, vec![Lot::new(0, 1), Lot::new(2, 1)]);
    }

    fn barracks_with_a_forge_and_two_arsenals() -> Board {
        let mut board = Board::new(UVec2::new(3, 3));
        board.place(
            Lot::new(1, 1),
            Construction::new(ConstructionKind::Barracks),
        );
        board.place_upgrade(Lot::new(1, 0), UpgradeKind::Forge);
        board.place_upgrade(Lot::new(0, 1), UpgradeKind::Arsenal);
        board.place_upgrade(Lot::new(2, 1), UpgradeKind::Arsenal);
        board
    }

    fn sheet_under(board: &Board, decrees: &[Decree], lot: Lot) -> BuildingSheet {
        building_sheet(
            board,
            &decreed(decrees),
            lot,
            &Balance::default(),
            &RunLoadout::default(),
            0,
        )
        .expect("sheet")
    }

    #[test]
    fn the_sheet_lists_the_multipliers_apart_from_the_summed_bonuses() {
        let board = barracks_with_a_forge_and_two_arsenals();
        let sheet = sheet_under(&board, &[], Lot::new(1, 1));
        assert_eq!(
            sheet.effect_lines(),
            vec!["Dano +25% Forja", "Multiplicador de dano ×2,25 Arsenal ×2"]
        );
        assert_eq!(
            sheet.source_lots(),
            vec![Lot::new(0, 1), Lot::new(1, 0), Lot::new(2, 1)]
        );
    }

    #[test]
    fn the_sheet_names_the_brotherhood_that_lends_the_fighting_level() {
        let mut board = Board::new(UVec2::new(3, 3));
        for (x, level) in [(0, 1), (1, 3), (2, 1)] {
            board.place(
                Lot::new(x, 1),
                Construction::at_level(ConstructionKind::Barracks, level),
            );
        }
        board.transform(Lot::new(2, 1), Fusion::BrothersInArms);
        let sheet = sheet_under(&board, &[], Lot::new(0, 1));
        assert_eq!(sheet.title(), "Quartel · Nível 1 · luta no 3");
        let lent = sheet
            .effect_lines()
            .into_iter()
            .find(|line| line.contains("Irmandade de armas"));
        assert!(lent.is_some());
        assert!(sheet.source_lots().contains(&Lot::new(2, 1)));
        let largest = sheet_under(&board, &[], Lot::new(1, 1));
        assert!(
            !largest
                .effect_lines()
                .iter()
                .any(|line| line.contains("Irmandade"))
        );
    }

    #[test]
    fn the_sheet_names_the_visitors_behind_the_extra_troops() {
        let mut board = Board::starting();
        let center = board.center();
        let base = crate::board::squad_for(&board, center, &Balance::default().board)
            .expect("quartel")
            .size as f32;
        board.swear_troops(center, 2);
        board.double_squad(center);
        let sheet = sheet_under(&board, &[], center);
        assert_eq!(sheet.total(SheetAttribute::Troops), base + 4.0);
        let troops = sheet.effect_lines().join("");
        assert!(
            troops.contains("Desertor") && troops.contains("Vidente"),
            "{troops}"
        );
    }

    #[test]
    fn the_works_of_the_reign_multiply_health_and_damage_in_the_sheet() {
        let board = barracks_with_a_forge_and_two_arsenals();
        let decrees = Decrees::default();
        let works = Works::owning(&[(Work::Battlements, 2), (Work::Armory, 1)]);
        let run = RunSources {
            works: &works,
            ..(&decrees).into()
        };
        let sheet = building_sheet(
            &board,
            run,
            Lot::new(1, 1),
            &Balance::default(),
            &RunLoadout::default(),
            0,
        )
        .expect("ficha do Quartel");
        assert_eq!(
            sheet.effect_lines(),
            vec![
                "Dano +25% Forja",
                "Multiplicador de dano ×2,48 Arsenal ×2, Armaria",
                "Multiplicador de vida ×1,21 Ameias ×2",
            ]
        );
        assert_eq!(
            SheetAttribute::HealthMultiplier.layer(),
            SheetAttribute::DamageMultiplier.layer()
        );
    }

    #[test]
    fn the_ruin_forge_tells_its_multiplier_and_the_demolitions_behind_it() {
        let mut board = Board::new(UVec2::new(3, 3));
        board.place(
            Lot::new(1, 1),
            Construction::new(ConstructionKind::Barracks),
        );
        board.place_upgrade(Lot::new(0, 1), UpgradeKind::Forge);
        board.transform(Lot::new(0, 1), Fusion::RuinForge);
        let decrees = Decrees::default();
        let balance = Balance::default();
        let lines = |lot, demolitions| {
            let run = RunSources {
                demolitions,
                ..(&decrees).into()
            };
            lot_sheet(&board, run, lot, &balance, &RunLoadout::default(), 0)
                .expect("ficha")
                .lines()
                .join("\n")
        };
        let barracks = lines(Lot::new(1, 1), 7);
        assert!(
            barracks.contains("Dano +25% Forja das ruínas"),
            "{barracks}"
        );
        assert!(
            barracks.contains("Multiplicador de dano ×1,7 Forja das ruínas (7 Demolições)"),
            "{barracks}"
        );
        let forge = lines(Lot::new(0, 1), 1);
        assert!(
            forge.contains("Multiplicador de dano hoje: ×1,1 (1 Demolição)"),
            "{forge}"
        );
        assert!(!lines(Lot::new(1, 1), 0).contains("Multiplicador"));
    }

    #[test]
    fn every_line_of_the_sheet_knows_its_layer_and_multipliers_come_last() {
        let board = barracks_with_a_forge_and_two_arsenals();
        let works = [Decree::GreatWork, Decree::Fury];
        let sheet = LotSheet::Building(sheet_under(&board, &works, Lot::new(1, 1)));
        assert_eq!(sheet.lines().len(), sheet.layers().len());
        assert_eq!(
            sheet.layers(),
            vec![
                SheetLayer::Title,
                SheetLayer::Sum,
                SheetLayer::Sum,
                SheetLayer::Multiplier,
                SheetLayer::Multiplier,
            ]
        );
        let bare = LotSheet::Building(sheet_under(&Board::starting(), &[], Lot::new(1, 1)));
        assert_eq!(bare.layers(), vec![SheetLayer::Title, SheetLayer::Sum]);
        let arsenal = lot_sheet(
            &board,
            &Decrees::default(),
            Lot::new(0, 1),
            &Balance::default(),
            &RunLoadout::default(),
            0,
        )
        .expect("arsenal sheet");
        assert_eq!(arsenal.layers(), vec![SheetLayer::Title, SheetLayer::Sum]);
    }

    #[test]
    fn the_sheet_shows_the_great_work_as_a_multiplier_of_the_upgrades() {
        let board = barracks_with_a_forge_and_two_arsenals();
        let works = [Decree::GreatWork, Decree::GreatWork];
        let sheet = sheet_under(&board, &works, Lot::new(1, 1));
        assert_eq!(
            sheet.effect_lines(),
            vec![
                "Dano +56% Forja",
                "Multiplicador de dano ×2,25 Arsenal ×2",
                "Multiplicador das Melhorias ×2,25 Grande obra ×2",
            ]
        );
    }

    #[test]
    fn the_arena_shows_what_it_gathered_and_the_damage_it_gives() {
        let arena = Lot::new(0, 1);
        let mut board = Board::starting();
        board.place_upgrade(arena, UpgradeKind::Arena);
        board.feed_upgrade(arena, 237);
        let balance = Balance::default();
        let effect = upgrade_sheet(&board, arena, &balance.board).map(|sheet| sheet.effect);
        assert_eq!(
            effect.as_deref(),
            Some("+23% de dano, 237 abates acumulados")
        );
        let decrees = Decrees::default();
        let lines = sheet_lines(&board, &decrees, Lot::new(1, 1));
        assert!(lines.contains(&"Dano +23% Arena".to_string()), "{lines:?}");
    }

    #[test]
    fn the_troops_show_the_damage_of_the_war_chronicle() {
        let mut decrees = Decrees::with(&[Decree::WarChronicle, Decree::WarChronicle]);
        decrees.grow(Decree::WarChronicle);
        let lines = sheet_lines(&Board::starting(), &decrees, Lot::new(1, 1));
        let line = "Dano acumulado +2% Crônica de guerra ×2".to_string();
        assert!(lines.contains(&line), "{lines:?}");
    }

    #[test]
    fn the_great_work_stays_off_the_sheet_without_a_percentage_upgrade() {
        let mut board = Board::new(UVec2::new(3, 3));
        board.place(
            Lot::new(1, 1),
            Construction::new(ConstructionKind::Barracks),
        );
        board.place_upgrade(Lot::new(0, 1), UpgradeKind::Arsenal);
        board.place_upgrade(Lot::new(0, 0), UpgradeKind::Graveyard);
        board.place_upgrade(Lot::new(2, 2), UpgradeKind::Altar);
        let sheet = sheet_under(&board, &[Decree::GreatWork], Lot::new(1, 1));
        assert_eq!(
            sheet.effect_lines(),
            vec![
                "Regeneração +3/s Altar",
                "Retornos +1 Cemitério",
                "Multiplicador de dano ×1,5 Arsenal",
            ]
        );
    }

    #[test]
    fn the_damage_of_the_sheet_matches_what_the_squad_takes_to_battle() {
        let board = barracks_with_a_forge_and_two_arsenals();
        let decrees = decreed(&[Decree::GreatWork]);
        let balance = Balance::default();
        let loadout = RunLoadout::default();
        let lot = Lot::new(1, 1);
        let sheet = sheet_under(&board, &[Decree::GreatWork], lot);
        let squad = mustered_squad(&board, lot, &decrees, &loadout, 0, &balance).expect("squad");
        assert!((sheet.total(SheetAttribute::Damage) - squad.boost.damage).abs() < 1e-6);
        assert!((squad.boost.damage - 0.375).abs() < 1e-6);
        assert_eq!(
            sheet.total(SheetAttribute::DamageMultiplier),
            squad.boost.multipliers.damage
        );
    }

    #[test]
    fn multipliers_are_written_with_a_comma_and_no_trailing_zeros() {
        assert_eq!(times(1.5), "×1,5");
        assert_eq!(times(2.25), "×2,25");
        assert_eq!(times(3.0), "×3");
        assert_eq!(times(3.375), "×3,38");
        assert_eq!(times(1.05), "×1,05");
        assert_eq!(times(57.665), "×57,67");
    }

    #[test]
    fn arsenal_sheet_states_its_shape_effect_and_reach() {
        let mut board = barracks_with_a_forge_and_two_arsenals();
        board.place(Lot::new(0, 0), Construction::new(ConstructionKind::Tower));
        board.place(Lot::new(0, 2), Construction::new(ConstructionKind::Market));
        let sheet = lot_sheet(
            &board,
            &Decrees::default(),
            Lot::new(0, 1),
            &Balance::default(),
            &RunLoadout::default(),
            0,
        )
        .expect("arsenal sheet");
        assert_eq!(
            sheet.lines(),
            vec!["Arsenal · Cruz · ×1,5 de dano", "afetando 2 construções"]
        );
        let mut marked = sheet.marked().to_vec();
        marked.sort();
        assert_eq!(marked, vec![Lot::new(0, 0), Lot::new(1, 1)]);
    }

    #[test]
    fn specialization_shows_up_in_the_title() {
        let mut board = Board::new(UVec2::new(3, 3));
        board.place(
            Lot::new(0, 0),
            Construction::specialized(ConstructionKind::Archery, Specialization::FireArrows),
        );
        let sheet = building_sheet(
            &board,
            &Decrees::default(),
            Lot::new(0, 0),
            &Balance::default(),
            &RunLoadout::default(),
            0,
        )
        .expect("archery sheet");
        assert_eq!(sheet.title(), "Arquearia · Nível 3 · Flechas de fogo");
        assert!(sheet.effects.is_empty());
    }

    #[test]
    fn the_doctrine_shows_up_in_the_title_and_the_apex_from_level_8() {
        let title = |level| {
            let mut board = Board::new(UVec2::new(3, 3));
            let archery = Construction {
                specialization: Some(Specialization::FireArrows),
                doctrine: Some(Doctrine::Ember),
                ..Construction::at_level(ConstructionKind::Archery, level)
            };
            board.place(Lot::new(0, 0), archery);
            building_sheet(
                &board,
                &Decrees::default(),
                Lot::new(0, 0),
                &Balance::default(),
                &RunLoadout::default(),
                0,
            )
            .expect("archery sheet")
            .title()
        };
        let plain = title(7);
        assert_eq!(plain, "Arquearia · Nível 7 · Flechas de fogo · Brasa");
        let apex = title(8);
        assert!(apex.starts_with("Arquearia · Nível 8 · Flechas de fogo · Brasa · Ápice: "));
        assert!(apex.ends_with(Doctrine::Ember.apex_text()));
    }

    #[test]
    fn the_sheet_of_the_tower_shows_the_lookout_and_the_heat_of_the_battle() {
        let lines = |specialization, doctrine, heat| {
            let mut board = Board::new(UVec2::new(3, 3));
            let tower = Construction {
                level: 5,
                doctrine: Some(doctrine),
                ..Construction::specialized(ConstructionKind::Tower, specialization)
            };
            board.place(Lot::new(0, 0), tower);
            battle_building_sheet(
                &board,
                &Decrees::default(),
                Lot::new(0, 0),
                &Balance::default(),
                &RunLoadout::default(),
                0,
                BattleTally { kills: 0, heat },
            )
            .expect("tower sheet")
            .effect_lines()
        };
        let watch = Specialization::Watchtower;
        assert_eq!(
            lines(watch, Doctrine::Lookout, 0.0),
            vec!["Alcance +50% Sentinela"]
        );
        let rapid = Specialization::RapidFire;
        assert!(lines(rapid, Doctrine::HeatedAim, 0.0).is_empty());
        assert_eq!(
            lines(rapid, Doctrine::HeatedAim, 0.45),
            vec!["Dano no mesmo alvo +45% Aquecimento"]
        );
    }

    #[test]
    fn third_specializations_show_up_in_the_title() {
        let mut board = Board::new(UVec2::new(3, 3));
        let lot = Lot::new(0, 0);
        let decrees = Decrees::default();
        let balance = Balance::default();
        for (kind, choice, title) in [
            (
                ConstructionKind::Barracks,
                Specialization::RoyalGuard,
                "Quartel · Nível 3 · Guarda real",
            ),
            (
                ConstructionKind::Tower,
                Specialization::Watchtower,
                "Torre · Nível 3 · Torre de vigia",
            ),
        ] {
            board.place(lot, Construction::specialized(kind, choice));
            let sheet = building_sheet(&board, &decrees, lot, &balance, &RunLoadout::default(), 0)
                .expect("sheet");
            assert_eq!(sheet.title(), title);
        }
    }

    #[test]
    fn houses_and_recruitment_add_up_as_troops() {
        let mut board = Board::new(UVec2::new(3, 3));
        board.place(Lot::new(1, 1), Construction::new(ConstructionKind::Lancery));
        board.place(Lot::new(1, 0), Construction::new(ConstructionKind::House));
        let decrees = decreed(&[Decree::Recruitment]);
        let sheet = building_sheet(
            &board,
            &decrees,
            Lot::new(1, 1),
            &Balance::default(),
            &RunLoadout::default(),
            0,
        )
        .expect("lancery sheet");
        assert_eq!(
            sheet.effect_lines(),
            vec!["Tropas +2 Alojamento, Recrutamento"]
        );
        assert_eq!(sheet.source_lots(), vec![Lot::new(1, 0)]);
    }

    #[test]
    fn a_ring_house_with_infirmary_shows_on_the_diagonal_squad_and_its_own_area() {
        let mut board = Board::new(UVec2::new(3, 3));
        let corner = Lot::new(0, 0);
        let house = Lot::new(1, 1);
        board.place(corner, Construction::new(ConstructionKind::Archery));
        let ring = Construction {
            refinement: RefinementSlot::Chosen(Refinement::RingArea),
            ..Construction::at_level(ConstructionKind::House, 2)
        };
        board.place(house, ring);
        board.place(
            Lot::new(1, 0),
            Construction {
                refinement: RefinementSlot::Chosen(Refinement::Infirmary),
                ..Construction::at_level(ConstructionKind::House, 2)
            },
        );
        let balance = Balance::default();
        let decrees = Decrees::default();
        let sheet = building_sheet(
            &board,
            &decrees,
            corner,
            &balance,
            &RunLoadout::default(),
            0,
        )
        .expect("archery sheet");
        assert_eq!(
            sheet.effect_lines(),
            vec!["Tropas +4 Alojamento ×2", "Vida +10% Enfermaria"]
        );
        assert_eq!(sheet.source_lots(), vec![Lot::new(1, 0), house]);
        let squad = squad_for(&board, corner, &balance.board).expect("squad");
        assert!((squad.boost.health - 0.1).abs() < 1e-6);
        let house_sheet = lot_sheet(&board, &decrees, house, &balance, &RunLoadout::default(), 0)
            .expect("house sheet");
        assert_eq!(house_sheet.area().len(), 8);
        let cross_sheet = lot_sheet(
            &board,
            &decrees,
            Lot::new(1, 0),
            &balance,
            &RunLoadout::default(),
            0,
        )
        .expect("cross sheet");
        assert_eq!(cross_sheet.area().len(), 3);
        assert!(
            lot_sheet(
                &board,
                &decrees,
                corner,
                &balance,
                &RunLoadout::default(),
                0
            )
            .unwrap()
            .area()
            .is_empty()
        );
    }

    #[test]
    fn sheet_totals_match_what_the_squad_receives() {
        let mut board = barracks_between_two_forges();
        board.place(
            Lot::new(1, 0),
            Construction::at_level(ConstructionKind::House, 2),
        );
        board.place_upgrade(Lot::new(0, 0), UpgradeKind::Altar);
        board.place_upgrade(Lot::new(1, 2), UpgradeKind::Wall);
        let decrees = decreed(&[Decree::Recruitment, Decree::Recruitment]);
        let balance = Balance::default();
        let lot = Lot::new(1, 1);
        let sheet = building_sheet(&board, &decrees, lot, &balance, &RunLoadout::default(), 0)
            .expect("sheet");
        let boost = upgrade_boost(&board, lot, &balance.board);
        let squad = squad_for(&board, lot, &balance.board).expect("squad");
        let fielded = recruited(squad, &decrees, &balance.decrees);
        let base = balance.board.squad_size(UnitKind::Warrior, 2);
        assert_eq!(sheet.total(SheetAttribute::Damage), boost.damage);
        assert_eq!(sheet.total(SheetAttribute::Regen), boost.regen);
        assert_eq!(sheet.total(SheetAttribute::Health), boost.health);
        assert_eq!(
            sheet.total(SheetAttribute::Troops),
            (fielded.size - base) as f32
        );
        assert_eq!(
            sheet.effect_lines(),
            vec![
                "Tropas +4 Alojamento, Recrutamento ×2",
                "Dano +50% Forja ×2",
                "Vida +40% Muralha",
                "Regeneração +3/s Altar",
            ]
        );
    }

    fn refined(kind: ConstructionKind, refinement: Refinement) -> Construction {
        Construction {
            refinement: RefinementSlot::Chosen(refinement),
            ..Construction::at_level(kind, 2)
        }
    }

    #[test]
    fn a_transformed_building_shows_its_legendary_in_the_title() {
        let mut board = Board::new(UVec2::new(3, 3));
        let lot = Lot::new(1, 1);
        board.place(
            lot,
            Construction {
                refinement: RefinementSlot::Chosen(Refinement::Reach),
                ..Construction::specialized(ConstructionKind::Archery, Specialization::FireArrows)
            },
        );
        board.transform(lot, Fusion::EternalRain);
        let balance = Balance::default();
        let sheet = building_sheet(
            &board,
            &Decrees::default(),
            lot,
            &balance,
            &RunLoadout::default(),
            0,
        )
        .expect("sheet");
        assert_eq!(
            sheet.title(),
            "Chuva eterna · Arquearia · Nível 3 · Alcance longo · Flechas de fogo"
        );
    }

    #[test]
    fn the_refinement_shows_in_the_title_and_adds_to_its_attribute_line() {
        let mut board = barracks_between_two_forges();
        board.place(
            Lot::new(1, 1),
            refined(ConstructionKind::Barracks, Refinement::Health),
        );
        board.place_upgrade(Lot::new(1, 2), UpgradeKind::Wall);
        let balance = Balance::default();
        let lot = Lot::new(1, 1);
        let sheet = building_sheet(
            &board,
            &Decrees::default(),
            lot,
            &balance,
            &RunLoadout::default(),
            0,
        )
        .expect("sheet");
        assert_eq!(sheet.title(), "Quartel · Nível 2 · Armadura");
        assert_eq!(
            sheet.effect_lines(),
            vec!["Dano +50% Forja ×2", "Vida +60% Muralha, Armadura"]
        );
        let squad = squad_for(&board, lot, &balance.board).expect("squad");
        assert_eq!(sheet.total(SheetAttribute::Health), squad.boost.health);
        board.place(
            lot,
            refined(ConstructionKind::Barracks, Refinement::ExtraTroop),
        );
        let sheet = building_sheet(
            &board,
            &Decrees::default(),
            lot,
            &balance,
            &RunLoadout::default(),
            0,
        )
        .expect("sheet");
        assert_eq!(sheet.effect_lines()[0], "Tropas +1 Reforço");
        board.place(
            lot,
            refined(ConstructionKind::Barracks, Refinement::ShieldWall),
        );
        let sheet = building_sheet(
            &board,
            &Decrees::default(),
            lot,
            &balance,
            &RunLoadout::default(),
            0,
        )
        .expect("sheet");
        assert!(
            sheet
                .effect_lines()
                .contains(&"Dano de flechas −50% Muralha de escudos".to_string())
        );
    }

    #[test]
    fn a_refined_tower_shows_its_bonus() {
        let mut board = Board::new(UVec2::new(3, 3));
        let lot = Lot::new(0, 0);
        board.place(lot, refined(ConstructionKind::Tower, Refinement::Reach));
        let sheet = building_sheet(
            &board,
            &Decrees::default(),
            lot,
            &Balance::default(),
            &RunLoadout::default(),
            0,
        )
        .expect("sheet");
        assert_eq!(sheet.effect_lines(), vec!["Alcance +20% Alcance longo"]);
    }

    #[test]
    fn economy_decrees_stay_off_the_sheet() {
        let decrees = decreed(&[Decree::WarSpoils, Decree::Usury]);
        let sheet = building_sheet(
            &Board::starting(),
            &decrees,
            Lot::new(1, 1),
            &Balance::default(),
            &RunLoadout::default(),
            0,
        )
        .expect("sheet");
        assert!(sheet.effects.is_empty());
    }

    #[test]
    fn squad_decrees_show_their_battle_numbers() {
        let mut board = Board::new(UVec2::new(3, 3));
        board.place(
            Lot::new(0, 0),
            Construction::new(ConstructionKind::Monastery),
        );
        board.place(
            Lot::new(2, 2),
            Construction::new(ConstructionKind::Barracks),
        );
        let decrees = decreed(&[
            Decree::Vanguard,
            Decree::Fury,
            Decree::Fury,
            Decree::BloodPact,
            Decree::ExplosiveDeath,
            Decree::Martyrs,
        ]);
        let balance = Balance::default();
        let monastery = building_sheet(
            &board,
            &decrees,
            Lot::new(0, 0),
            &balance,
            &RunLoadout::default(),
            0,
        )
        .expect("monastery");
        assert_eq!(
            monastery.effect_lines(),
            vec![
                "Vida do líder +100% Vanguarda",
                "Dano ferido +100% Fúria ×2",
                "Dano por baixa +3% Pacto de sangue",
                "Explosão na morte 45 Morte explosiva",
                "Cura na morte 45 Mártires",
            ]
        );
        let barracks = building_sheet(
            &board,
            &decrees,
            Lot::new(2, 2),
            &balance,
            &RunLoadout::default(),
            0,
        )
        .expect("barracks");
        assert_eq!(barracks.effects.len(), 4);
    }

    fn kill_board() -> Board {
        let mut board = Board::new(UVec2::new(3, 3));
        board.place(
            Lot::new(0, 0),
            Construction::new(ConstructionKind::Barracks),
        );
        board.place(Lot::new(1, 0), Construction::new(ConstructionKind::Tower));
        board.place(
            Lot::new(2, 2),
            Construction::new(ConstructionKind::Monastery),
        );
        board
    }

    #[test]
    fn bloodthirst_shows_its_cadence_per_kill_on_squads_that_fight_and_on_towers() {
        let board = kill_board();
        let decrees = decreed(&[Decree::Bloodthirst, Decree::Bloodthirst]);
        let balance = Balance::default();
        let lines = |lot| {
            building_sheet(&board, &decrees, lot, &balance, &RunLoadout::default(), 0)
                .expect("sheet")
                .effect_lines()
        };
        let thirst = vec!["Cadência por abate +8% Sede de sangue ×2"];
        assert_eq!(lines(Lot::new(0, 0)), thirst);
        assert_eq!(lines(Lot::new(1, 0)), thirst);
        assert!(lines(Lot::new(2, 2)).is_empty());
    }

    #[test]
    fn trophies_show_the_doubled_kills_with_their_origin() {
        let mut board = kill_board();
        board.place_upgrade(Lot::new(2, 0), UpgradeKind::Trophies);
        let balance = Balance::default();
        for lot in [Lot::new(0, 0), Lot::new(1, 0)] {
            let sheet = building_sheet(
                &board,
                &Decrees::default(),
                lot,
                &balance,
                &RunLoadout::default(),
                0,
            )
            .expect("sheet");
            assert_eq!(sheet.effect_lines(), vec!["Abates ×2 Troféus"]);
            assert_eq!(sheet.source_lots(), vec![Lot::new(2, 0)]);
        }
    }

    #[test]
    fn in_battle_the_sheet_shows_the_cadence_the_bloodthirst_has_built_up() {
        let board = kill_board();
        let balance = Balance::default();
        let thirsty = decreed(&[Decree::Bloodthirst]);
        let lot = Lot::new(0, 0);
        let lines = |decrees: &Decrees, kills| {
            battle_lot_sheet(
                &board,
                decrees,
                lot,
                &balance,
                &RunLoadout::default(),
                0,
                BattleTally {
                    kills,
                    ..BattleTally::default()
                },
            )
            .expect("sheet")
            .lines()
        };
        assert_eq!(
            lines(&thirsty, 5),
            vec![
                "Quartel · Nível 1",
                "Cadência por abate +4% Sede de sangue",
                "Cadência acumulada +20% Sede de sangue",
            ]
        );
        assert_eq!(
            lines(&thirsty, 100)[2],
            "Cadência acumulada +60% Sede de sangue"
        );
        assert_eq!(lines(&thirsty, 0).len(), 2);
        assert_eq!(
            lines(&Decrees::default(), 5),
            vec!["Quartel · Nível 1", "sem efeitos recebidos"]
        );
        assert_eq!(
            lot_sheet(&board, &thirsty, lot, &balance, &RunLoadout::default(), 0)
                .expect("sheet")
                .lines(),
            lines(&thirsty, 0)
        );
    }

    #[test]
    fn the_shield_cards_show_on_the_sheet_with_their_source() {
        let mut board = Board::new(UVec2::new(3, 3));
        let barracks = Lot::new(1, 1);
        board.place(barracks, Construction::new(ConstructionKind::Barracks));
        board.place(Lot::new(0, 1), Construction::new(ConstructionKind::Tower));
        board.place_upgrade(Lot::new(1, 0), UpgradeKind::Sanctuary);
        board.place_upgrade(Lot::new(0, 0), UpgradeKind::Sanctuary);
        let decrees = decreed(&[Decree::Aegis, Decree::Retribution]);
        let balance = Balance::default();
        let sheet = building_sheet(
            &board,
            &decrees,
            barracks,
            &balance,
            &RunLoadout::default(),
            0,
        )
        .expect("barracks");
        assert_eq!(
            sheet.effect_lines(),
            vec![
                "Dano com Escudo +25% Santuário",
                "Escudo da cura que sobra até 50% da vida Égide",
                "Explosão do Escudo que quebra 100% do absorvido Retribuição",
            ]
        );
        assert_eq!(sheet.source_lots(), vec![Lot::new(1, 0)]);
        let tower = building_sheet(
            &board,
            &decrees,
            Lot::new(0, 1),
            &balance,
            &RunLoadout::default(),
            0,
        )
        .expect("tower");
        assert!(tower.effects.is_empty());
    }

    #[test]
    fn the_tower_only_lists_attack_upgrades_and_no_decrees() {
        let mut board = Board::new(UVec2::new(3, 3));
        board.place(Lot::new(1, 1), Construction::new(ConstructionKind::Tower));
        board.place_upgrade(Lot::new(1, 0), UpgradeKind::Forge);
        board.place_upgrade(Lot::new(0, 1), UpgradeKind::Banner);
        let decrees = decreed(&[Decree::Fury]);
        let sheet = building_sheet(
            &board,
            &decrees,
            Lot::new(1, 1),
            &Balance::default(),
            &RunLoadout::default(),
            0,
        )
        .expect("tower sheet");
        assert_eq!(sheet.effect_lines(), vec!["Dano +25% Forja"]);
        assert_eq!(sheet.source_lots(), vec![Lot::new(1, 0)]);
    }

    #[test]
    fn lot_sheet_of_a_building_marks_where_its_effects_come_from() {
        let board = barracks_between_two_forges();
        let sheet = lot_sheet(
            &board,
            &Decrees::default(),
            Lot::new(1, 1),
            &Balance::default(),
            &RunLoadout::default(),
            0,
        )
        .expect("lot sheet");
        assert_eq!(
            sheet.lines(),
            vec!["Quartel · Nível 2", "Dano +50% Forja ×2"]
        );
        assert!(sheet.area().is_empty());
        let mut marked = sheet.marked().to_vec();
        marked.sort();
        assert_eq!(marked, vec![Lot::new(0, 1), Lot::new(2, 1)]);
    }

    #[test]
    fn a_building_without_effects_says_so() {
        let sheet = building_sheet(
            &Board::starting(),
            &Decrees::default(),
            Lot::new(1, 1),
            &Balance::default(),
            &RunLoadout::default(),
            0,
        )
        .expect("sheet");
        assert_eq!(
            LotSheet::Building(sheet).lines(),
            vec!["Quartel · Nível 1", "sem efeitos recebidos"]
        );
    }

    fn board_with_forge() -> Board {
        let mut board = Board::new(UVec2::new(3, 3));
        board.place_upgrade(Lot::new(1, 1), UpgradeKind::Forge);
        board.place(
            Lot::new(0, 1),
            Construction::new(ConstructionKind::Barracks),
        );
        board.place(Lot::new(1, 0), Construction::new(ConstructionKind::Archery));
        board.place(Lot::new(0, 0), Construction::new(ConstructionKind::Lancery));
        board
    }

    fn sheet_lines(board: &Board, decrees: &Decrees, lot: Lot) -> Vec<String> {
        lot_sheet(
            board,
            decrees,
            lot,
            &Balance::default(),
            &RunLoadout::default(),
            0,
        )
        .expect("sheet")
        .lines()
    }

    fn forge_mirror_and_barracks() -> Board {
        let mut board = Board::new(UVec2::new(3, 3));
        board.place_upgrade(Lot::new(0, 1), UpgradeKind::Forge);
        board.place_upgrade(Lot::new(1, 1), UpgradeKind::Mirror);
        board.place(
            Lot::new(2, 1),
            Construction::new(ConstructionKind::Barracks),
        );
        board.place(Lot::new(1, 0), Construction::new(ConstructionKind::Tower));
        board.place(Lot::new(1, 2), Construction::new(ConstructionKind::Market));
        board
    }

    #[test]
    fn the_mirror_sheet_names_the_copy_its_shape_effect_and_reach() {
        let board = forge_mirror_and_barracks();
        let sheet = lot_sheet(
            &board,
            &Decrees::default(),
            Lot::new(1, 1),
            &Balance::default(),
            &RunLoadout::default(),
            0,
        )
        .expect("mirror sheet");
        assert_eq!(
            sheet.lines(),
            vec![
                "Espelho · Forja · Cruz · +25% de dano",
                "afetando 2 construções"
            ]
        );
        let mut area = sheet.area().to_vec();
        area.sort();
        assert_eq!(
            area,
            vec![
                Lot::new(0, 1),
                Lot::new(1, 0),
                Lot::new(1, 2),
                Lot::new(2, 1)
            ]
        );
        let mut marked = sheet.marked().to_vec();
        marked.sort();
        assert_eq!(marked, vec![Lot::new(1, 0), Lot::new(2, 1)]);
    }

    #[test]
    fn an_idle_mirror_says_why_it_does_nothing() {
        let mut board = Board::new(UVec2::new(3, 3));
        board.place_upgrade(Lot::new(0, 0), UpgradeKind::Mirror);
        board.place_upgrade(Lot::new(2, 2), UpgradeKind::Mirror);
        board.place(
            Lot::new(1, 2),
            Construction::new(ConstructionKind::Barracks),
        );
        for lot in [Lot::new(0, 0), Lot::new(2, 2)] {
            let sheet = lot_sheet(
                &board,
                &Decrees::default(),
                lot,
                &Balance::default(),
                &RunLoadout::default(),
                0,
            )
            .expect("mirror sheet");
            assert_eq!(
                sheet.lines(),
                vec![
                    "Espelho · sem Melhoria à esquerda para copiar",
                    "sem construções afetadas"
                ]
            );
            assert!(sheet.area().is_empty());
        }
    }

    #[test]
    fn a_mirror_of_the_martyr_legion_states_the_legendary_effect() {
        let mut board = Board::new(UVec2::new(3, 3));
        board.place_upgrade(Lot::new(0, 0), UpgradeKind::Graveyard);
        board.transform(Lot::new(0, 0), Fusion::MartyrLegion);
        board.place_upgrade(Lot::new(1, 0), UpgradeKind::Mirror);
        board.place(
            Lot::new(1, 1),
            Construction::new(ConstructionKind::Barracks),
        );
        assert_eq!(
            sheet_lines(&board, &Decrees::default(), Lot::new(1, 0)),
            vec![
                "Espelho · Legião dos Mártires · Anel · tropas voltam 3 vezes",
                "afetando 1 construção"
            ]
        );
        assert_eq!(
            sheet_lines(&board, &Decrees::default(), Lot::new(1, 1))[1],
            "Retornos +6 Legião dos Mártires, Espelho"
        );
    }

    #[test]
    fn the_building_sheet_names_the_mirror_as_the_origin_of_the_copy() {
        let board = forge_mirror_and_barracks();
        let lines = sheet_lines(&board, &Decrees::default(), Lot::new(2, 1));
        assert_eq!(lines[1..], ["Dano +25% Espelho"]);
        let sheet = lot_sheet(
            &board,
            &Decrees::default(),
            Lot::new(2, 1),
            &Balance::default(),
            &RunLoadout::default(),
            0,
        )
        .expect("barracks");
        assert_eq!(sheet.marked(), [Lot::new(1, 1)]);
        let mut row = Board::new(UVec2::new(5, 5));
        row.place_upgrade(Lot::new(0, 2), UpgradeKind::Banner);
        row.place_upgrade(Lot::new(1, 2), UpgradeKind::Mirror);
        row.place_upgrade(Lot::new(2, 2), UpgradeKind::Mirror);
        row.place(
            Lot::new(4, 2),
            Construction::new(ConstructionKind::Barracks),
        );
        assert_eq!(
            sheet_lines(&row, &Decrees::default(), Lot::new(4, 2))[1..],
            ["Velocidade +60% Estandarte, Espelho ×2"]
        );
    }

    #[test]
    fn the_great_work_amplifies_a_mirrored_forge_and_shows_on_the_sheet() {
        let board = forge_mirror_and_barracks();
        let lines = sheet_lines(&board, &decreed(&[Decree::GreatWork]), Lot::new(2, 1));
        assert_eq!(
            lines[1..],
            [
                "Dano +38% Espelho",
                "Multiplicador das Melhorias ×1,5 Grande obra"
            ]
        );
    }

    #[test]
    fn forge_sheet_lists_its_cross_and_the_buildings_inside_it() {
        let sheet = upgrade_sheet(
            &board_with_forge(),
            Lot::new(1, 1),
            &BoardBalance::default(),
        )
        .expect("forge sheet");
        assert_eq!(sheet.kind, UpgradeKind::Forge);
        assert_eq!(sheet.shape(), Some(AreaShape::Cross));
        assert_eq!(sheet.effect, "+25% de dano");
        let mut area = sheet.area.clone();
        area.sort();
        assert_eq!(
            area,
            vec![
                Lot::new(0, 1),
                Lot::new(1, 0),
                Lot::new(1, 2),
                Lot::new(2, 1)
            ]
        );
        let mut affected = sheet.affected.clone();
        affected.sort();
        assert_eq!(affected, vec![Lot::new(0, 1), Lot::new(1, 0)]);
    }

    #[test]
    fn lot_sheet_of_an_upgrade_highlights_its_area_and_marks_the_affected() {
        let sheet = lot_sheet(
            &board_with_forge(),
            &Decrees::default(),
            Lot::new(1, 1),
            &Balance::default(),
            &RunLoadout::default(),
            0,
        )
        .expect("lot sheet");
        assert_eq!(
            sheet.lines(),
            vec!["Forja · Cruz · +25% de dano", "afetando 2 construções"]
        );
        assert_eq!(sheet.area().len(), 4);
        assert_eq!(sheet.marked().len(), 2);
        assert_eq!(
            lot_sheet(
                &board_with_forge(),
                &Decrees::default(),
                Lot::new(2, 2),
                &Balance::default(),
                &RunLoadout::default(),
                0
            ),
            None
        );
    }

    #[test]
    fn the_citadel_signs_the_troops_it_doubles() {
        let mut board = Board::new(UVec2::new(3, 3));
        board.place(Lot::new(1, 1), Construction::new(ConstructionKind::Lancery));
        board.place(Lot::new(1, 0), Construction::new(ConstructionKind::House));
        board.transform(Lot::new(1, 0), Fusion::Citadel);
        let sheet = building_sheet(
            &board,
            &decreed(&[Decree::Recruitment]),
            Lot::new(1, 1),
            &Balance::default(),
            &RunLoadout::default(),
            0,
        )
        .expect("lancery sheet");
        assert_eq!(
            sheet.effect_lines(),
            vec!["Tropas +7 Cidadela, Recrutamento"]
        );
    }

    #[test]
    fn the_war_drums_show_the_lasting_war_cry_on_the_row_and_through_a_mirror() {
        let mut board = Board::new(UVec2::new(3, 3));
        board.place_upgrade(Lot::new(0, 0), UpgradeKind::Banner);
        board.place(
            Lot::new(2, 0),
            Construction::new(ConstructionKind::Barracks),
        );
        board.place(
            Lot::new(2, 1),
            Construction::new(ConstructionKind::Barracks),
        );
        board.transform(Lot::new(0, 0), Fusion::WarDrums);
        let balance = Balance::default();
        let decrees = Decrees::default();
        let lines = |board: &Board, lot: Lot| {
            lot_sheet(board, &decrees, lot, &balance, &RunLoadout::default(), 0)
                .expect("sheet")
                .lines()
        };
        assert_eq!(
            lines(&board, Lot::new(0, 0)),
            vec![
                "Tambores de guerra · Linha · +20% de velocidade, Grito de guerra a Batalha inteira",
                "afetando 1 construção"
            ]
        );
        let war_cry = |board: &Board, lot: Lot| {
            lines(board, lot)
                .into_iter()
                .find(|line| line.starts_with("Grito de guerra"))
        };
        assert_eq!(
            war_cry(&board, Lot::new(2, 0)).as_deref(),
            Some("Grito de guerra a Batalha inteira Tambores de guerra")
        );
        assert_eq!(war_cry(&board, Lot::new(2, 1)), None);
        board.place_upgrade(Lot::new(1, 0), UpgradeKind::Mirror);
        assert_eq!(
            war_cry(&board, Lot::new(2, 0)).as_deref(),
            Some("Grito de guerra a Batalha inteira Tambores de guerra, Espelho")
        );
    }

    #[test]
    fn the_holy_bulwark_shows_the_shield_without_a_limit() {
        let mut board = Board::new(UVec2::new(3, 3));
        board.place_upgrade(Lot::new(0, 0), UpgradeKind::Sanctuary);
        board.place(
            Lot::new(0, 1),
            Construction::new(ConstructionKind::Barracks),
        );
        board.place(
            Lot::new(1, 1),
            Construction::new(ConstructionKind::Barracks),
        );
        board.transform(Lot::new(0, 0), Fusion::HolyBulwark);
        let balance = Balance::default();
        let decrees = decreed(&[Decree::Aegis]);
        let lines = |lot: Lot| {
            lot_sheet(&board, &decrees, lot, &balance, &RunLoadout::default(), 0)
                .expect("sheet")
                .lines()
        };
        assert_eq!(
            lines(Lot::new(0, 0)),
            vec![
                "Baluarte sagrado · Coluna · +25% de dano com Escudo, Escudo sem limite",
                "afetando 1 construção"
            ]
        );
        let cap = |lot: Lot| {
            lines(lot)
                .into_iter()
                .find(|line| line.starts_with("Escudo da cura que sobra"))
        };
        assert_eq!(
            cap(Lot::new(0, 1)).as_deref(),
            Some("Escudo da cura que sobra sem limite Égide, Baluarte sagrado")
        );
        assert_eq!(
            cap(Lot::new(1, 1)).as_deref(),
            Some("Escudo da cura que sobra até 50% da vida Égide")
        );
    }

    #[test]
    fn a_transformed_graveyard_shows_its_legendary_and_its_stronger_effect() {
        let mut board = Board::new(UVec2::new(3, 3));
        board.place_upgrade(Lot::new(0, 0), UpgradeKind::Graveyard);
        board.place(
            Lot::new(1, 1),
            Construction::new(ConstructionKind::Barracks),
        );
        board.transform(Lot::new(0, 0), Fusion::MartyrLegion);
        let balance = Balance::default();
        let decrees = Decrees::default();
        let sheet = lot_sheet(
            &board,
            &decrees,
            Lot::new(0, 0),
            &balance,
            &RunLoadout::default(),
            0,
        )
        .expect("legion sheet");
        assert_eq!(
            sheet.lines(),
            vec![
                "Legião dos Mártires · Anel · tropas voltam 3 vezes",
                "afetando 1 construção"
            ]
        );
        let barracks = lot_sheet(
            &board,
            &decrees,
            Lot::new(1, 1),
            &balance,
            &RunLoadout::default(),
            0,
        )
        .expect("barracks");
        let revives = barracks
            .lines()
            .into_iter()
            .find(|line| line.starts_with("Retornos"))
            .expect("linha de Retornos");
        assert!(revives.contains("Legião dos Mártires"), "{revives}");
        assert!(revives.contains('3'), "{revives}");
    }

    #[test]
    fn the_kings_treasure_names_the_market_in_the_sheet() {
        let mut board = Board::new(UVec2::new(3, 3));
        let lot = Lot::new(1, 1);
        board.place(lot, Construction::at_level(ConstructionKind::Market, 3));
        board.transform(lot, Fusion::KingsTreasure);
        let sheet = building_sheet(
            &board,
            &Decrees::default(),
            lot,
            &Balance::default(),
            &RunLoadout::default(),
            0,
        )
        .expect("market sheet");
        assert_eq!(sheet.title(), "Tesouro do Rei · Mercado · Nível 3");
    }

    #[test]
    fn sheet_reads_like_the_card_and_counts_affected_buildings() {
        let sheet = upgrade_sheet(
            &board_with_forge(),
            Lot::new(1, 1),
            &BoardBalance::default(),
        )
        .expect("forge sheet");
        assert_eq!(sheet.title(), "Forja · Cruz · +25% de dano");
        assert_eq!(sheet.reach(), "afetando 2 construções");
    }

    #[test]
    fn only_upgrade_lots_have_an_upgrade_sheet() {
        let board = board_with_forge();
        let balance = BoardBalance::default();
        assert_eq!(upgrade_sheet(&board, Lot::new(0, 1), &balance), None);
        assert_eq!(upgrade_sheet(&board, Lot::new(2, 2), &balance), None);
    }

    #[test]
    fn buildings_that_ignore_the_effect_are_not_counted() {
        let mut board = Board::new(UVec2::new(3, 3));
        board.place_upgrade(Lot::new(1, 1), UpgradeKind::Banner);
        board.place(Lot::new(0, 1), Construction::new(ConstructionKind::Tower));
        board.place(Lot::new(2, 1), Construction::new(ConstructionKind::Market));
        let sheet =
            upgrade_sheet(&board, Lot::new(1, 1), &BoardBalance::default()).expect("banner sheet");
        assert!(sheet.affected.is_empty());
        assert_eq!(sheet.reach(), "sem construções afetadas");
        board.place_upgrade(Lot::new(1, 0), UpgradeKind::Lighthouse);
        board.place(
            Lot::new(1, 2),
            Construction::new(ConstructionKind::Monastery),
        );
        let lighthouse = upgrade_sheet(&board, Lot::new(1, 0), &BoardBalance::default())
            .expect("lighthouse sheet");
        assert_eq!(lighthouse.affected, vec![Lot::new(1, 2)]);
        assert_eq!(lighthouse.reach(), "afetando 1 construção");
    }

    #[test]
    fn every_upgrade_states_its_effect_from_the_balance() {
        let balance = UpgradeBalance::default();
        let effects: Vec<String> = UpgradeKind::ALL
            .iter()
            .map(|kind| upgrade_effect(*kind, &balance))
            .collect();
        assert_eq!(
            effects,
            vec![
                "+25% de dano",
                "+20% de velocidade",
                "regenera 3 de vida/s",
                "+40% de vida",
                "tropas voltam 1 vez",
                "+25% de cadência",
                "+25% de alcance",
                "+2 de ouro por abate",
                "+25% de dano com Escudo",
                "abates contam em dobro",
                "ouro guardado conta em dobro",
                "×1,5 de dano",
                "repete a Melhoria à esquerda",
                "+1% de dano a cada 10 abates",
                "+2% de dano das Torres por tropa sacrificada",
                "+1 tropa a cada 3 Ondas eliminadas",
            ]
        );
    }

    #[test]
    fn the_tower_only_takes_attack_upgrades() {
        let tower_upgrades: Vec<UpgradeKind> = UpgradeKind::ALL
            .into_iter()
            .filter(|kind| benefits_from(ConstructionKind::Tower, *kind))
            .collect();
        assert_eq!(
            tower_upgrades,
            vec![
                UpgradeKind::Forge,
                UpgradeKind::Workshop,
                UpgradeKind::Lighthouse,
                UpgradeKind::Trophies,
                UpgradeKind::Arsenal,
                UpgradeKind::Arena,
                UpgradeKind::Millstone,
            ]
        );
        assert!(!benefits_from(ConstructionKind::House, UpgradeKind::Forge));
        assert!(benefits_from(
            ConstructionKind::Barracks,
            UpgradeKind::Treasury
        ));
    }

    fn barracks_under_a_vault() -> Board {
        let mut board = Board::new(UVec2::new(3, 3));
        board.place(
            Lot::new(1, 1),
            Construction::new(ConstructionKind::Barracks),
        );
        board.place_upgrade(Lot::new(1, 0), UpgradeKind::Vault);
        board
    }

    #[test]
    fn the_sheet_shows_what_the_stored_gold_gives_now_with_its_origin() {
        let board = barracks_under_a_vault();
        let decrees = decreed(&[Decree::Mercenaries, Decree::Pay]);
        let balance = Balance::default();
        let loadout = RunLoadout::default();
        let lot = Lot::new(1, 1);
        let sheet_with =
            |gold| building_sheet(&board, &decrees, lot, &balance, &loadout, gold).expect("sheet");
        assert_eq!(
            sheet_with(60).effect_lines(),
            vec![
                "Tropas +2 Soldo",
                "Dano do ouro guardado +12% Mercenários",
                "Ouro guardado ×2 Cofre-forte",
            ]
        );
        assert_eq!(sheet_with(60).source_lots(), vec![Lot::new(1, 0)]);
        assert_eq!(
            sheet_with(0).effect_lines(),
            vec![
                "Dano do ouro guardado +0% Mercenários",
                "Ouro guardado ×2 Cofre-forte",
            ]
        );
        assert_eq!(
            sheet_with(100_000).effect_lines(),
            vec![
                "Tropas +3 Soldo",
                "Dano do ouro guardado +50% Mercenários",
                "Ouro guardado ×2 Cofre-forte",
            ]
        );
    }

    #[test]
    fn a_building_outside_the_vault_counts_the_stored_gold_once() {
        let mut board = barracks_under_a_vault();
        let outside = Lot::new(0, 2);
        board.place(outside, Construction::new(ConstructionKind::Archery));
        let decrees = decreed(&[Decree::Mercenaries, Decree::Pay]);
        let sheet = building_sheet(
            &board,
            &decrees,
            outside,
            &Balance::default(),
            &RunLoadout::default(),
            60,
        )
        .expect("sheet");
        assert_eq!(
            sheet.effect_lines(),
            vec!["Tropas +1 Soldo", "Dano do ouro guardado +6% Mercenários"]
        );
    }

    #[test]
    fn a_tower_takes_nothing_from_the_stored_gold() {
        let mut board = Board::new(UVec2::new(3, 3));
        board.place(Lot::new(1, 1), Construction::new(ConstructionKind::Tower));
        board.place_upgrade(Lot::new(1, 0), UpgradeKind::Vault);
        let decrees = decreed(&[Decree::Mercenaries, Decree::Pay]);
        let sheet = building_sheet(
            &board,
            &decrees,
            Lot::new(1, 1),
            &Balance::default(),
            &RunLoadout::default(),
            500,
        )
        .expect("sheet");
        assert!(sheet.effect_lines().is_empty());
    }

    #[test]
    fn the_troop_total_counts_the_relic_and_stops_at_the_cap_of_living_troops() {
        let board = barracks_under_a_vault();
        let decrees = decreed(&[Decree::Recruitment]);
        let horn = RunLoadout {
            relics: vec![RelicId::WarHorn],
            ..default()
        };
        let lot = Lot::new(1, 1);
        let balance = Balance::default();
        let sheet = building_sheet(&board, &decrees, lot, &balance, &horn, 0).expect("sheet");
        assert_eq!(
            sheet.effect_lines()[0],
            "Tropas +2 Recrutamento, Trombeta de Guerra"
        );
        let mut tight = Balance::default();
        tight.limits.max_allied_troops = 4;
        let capped = building_sheet(&board, &decrees, lot, &tight, &horn, 0).expect("sheet");
        assert_eq!(capped.total(SheetAttribute::Troops), 1.0);
    }

    mod in_a_run {
        use super::*;
        use crate::board::squads::SquadMember;
        use crate::core::sim::Sim;
        use crate::economy::Treasury;
        use crate::economy::hoard::Hoard;
        use crate::rounds::StartBattle;
        use crate::units::Team;

        fn fielded(sim: &mut Sim, lot: Lot) -> u32 {
            sim.world_mut()
                .query::<(&SquadMember, &Team)>()
                .iter(sim.world())
                .filter(|(member, team)| member.lot == lot && **team == Team::Player)
                .count() as u32
        }

        #[test]
        fn the_troop_total_of_the_sheet_matches_the_squad_that_leaves() {
            let mut sim = Sim::at_council();
            sim.step();
            sim.world_mut().resource_mut::<RunLoadout>().relics = vec![RelicId::WarHorn];
            sim.begin_run();
            sim.step();
            let lot = sim.resource::<Board>().center();
            {
                let mut board = sim.world_mut().resource_mut::<Board>();
                board.place(
                    Lot::new(lot.x, lot.y - 1),
                    Construction::at_level(ConstructionKind::House, 2),
                );
                board.place_upgrade(Lot::new(lot.x - 1, lot.y), UpgradeKind::Vault);
            }
            sim.world_mut()
                .insert_resource(decreed(&[Decree::Recruitment, Decree::Pay]));
            sim.world_mut().resource_mut::<Treasury>().gold = 60;
            sim.step();
            let sheet_now = |sim: &Sim, gold: u32| {
                building_sheet(
                    &sim.resource::<Board>(),
                    &sim.resource::<Decrees>(),
                    lot,
                    &sim.resource::<Balance>(),
                    &sim.resource::<RunLoadout>(),
                    gold,
                )
                .expect("sheet")
            };
            let planned = sheet_now(&sim, sim.resource::<Treasury>().gold);
            assert_eq!(
                planned.effect_lines()[0],
                "Tropas +6 Alojamento, Recrutamento, Soldo, Trombeta de Guerra"
            );
            sim.world_mut().write_message(StartBattle);
            sim.step();
            sim.step();
            let balance = sim.resource::<Balance>();
            let base = balance.board.squad_size(UnitKind::Warrior, 1);
            let total = planned.total(SheetAttribute::Troops) as u32;
            assert_eq!(fielded(&mut sim, lot), base + total);
            sim.world_mut().resource_mut::<Treasury>().gold = 900;
            let fighting = sheet_now(&sim, sim.resource::<Hoard>().gold);
            assert_eq!(fighting.total(SheetAttribute::Troops), total as f32);
        }
    }

    fn faction_yard() -> Board {
        let mut board = Board::new(UVec2::new(3, 3));
        board.place(
            Lot::new(0, 1),
            Construction::new(ConstructionKind::Barracks),
        );
        board.place(
            Lot::new(1, 2),
            Construction::at_level(ConstructionKind::Barracks, 3),
        );
        board.place(Lot::new(2, 1), Construction::new(ConstructionKind::Tower));
        board.place_upgrade(Lot::new(1, 1), UpgradeKind::Millstone);
        board.feed_upgrade(Lot::new(1, 1), 7);
        board.place_upgrade(Lot::new(2, 2), UpgradeKind::Forge);
        board.place_upgrade(Lot::new(0, 0), UpgradeKind::Granary);
        board.feed_upgrade(Lot::new(0, 0), 7);
        board
    }

    fn faction_lines(lot: Lot, decrees: &[Decree]) -> Vec<String> {
        building_sheet(
            &faction_yard(),
            &decreed(decrees),
            lot,
            &Balance::default(),
            &RunLoadout::default(),
            0,
        )
        .expect("Ficha")
        .effect_lines()
    }

    #[test]
    fn the_faction_decrees_show_their_rule_and_the_lot_of_the_shared_blade() {
        let weak = Lot::new(0, 1);
        let decrees = [
            Decree::TenthBlow,
            Decree::TenthBlow,
            Decree::SameBlade,
            Decree::Turncoat,
        ];
        let lines = faction_lines(weak, &decrees).join("\n");
        assert!(lines.contains("A cada 10 ataques ×10 de dano"), "{lines}");
        assert!(lines.contains("Convertidos 1 a cada 10 abates"), "{lines}");
        assert!(lines.contains("Dano de cada golpe"), "{lines}");
        let sheet = building_sheet(
            &faction_yard(),
            &decreed(&decrees),
            weak,
            &Balance::default(),
            &RunLoadout::default(),
            0,
        )
        .expect("Ficha");
        assert!(sheet.source_lots().contains(&Lot::new(1, 2)));
        let strongest = faction_lines(Lot::new(1, 2), &decrees).join("\n");
        assert!(!strongest.contains("Dano de cada golpe"), "{strongest}");
    }

    #[test]
    fn the_bone_engine_shows_the_millstone_damage_to_the_troops_too() {
        let mill = Lot::new(1, 1);
        let mut board = faction_yard();
        board.transform(mill, Fusion::BoneEngine);
        let lines = |lot| {
            building_sheet(
                &board,
                &decreed(&[]),
                lot,
                &Balance::default(),
                &RunLoadout::default(),
                0,
            )
            .expect("Ficha")
            .effect_lines()
            .join("\n")
        };
        let troop = lines(Lot::new(0, 1));
        assert!(troop.contains("Dano +14% Engenho de ossos"), "{troop}");
        let tower = lines(Lot::new(2, 1));
        assert!(
            tower.contains("Dano +39% Engenho de ossos, Forja"),
            "{tower}"
        );
        let sheet = upgrade_sheet(&board, mill, &BoardBalance::default()).expect("Melhoria");
        assert_eq!(
            sheet.title(),
            "Engenho de ossos · Cruz · +14% de dano, 7 tropas sacrificadas"
        );
        assert_eq!(sheet.affected.len(), 3);
    }

    #[test]
    fn the_renegades_and_the_wilds_tower_explain_themselves() {
        let mut board = faction_yard();
        let (barracks, tower) = (Lot::new(1, 2), Lot::new(2, 1));
        board.transform(barracks, Fusion::Renegades);
        board.transform(tower, Fusion::WildsTower);
        let lines = |lot, decrees: &[Decree]| {
            building_sheet(
                &board,
                &decreed(decrees),
                lot,
                &Balance::default(),
                &RunLoadout::default(),
                0,
            )
            .expect("Ficha")
            .effect_lines()
            .join("\n")
        };
        let turned = lines(barracks, &[]);
        assert!(
            turned.contains("Convertidos todo abate Renegados"),
            "{turned}"
        );
        let wild = lines(tower, &[]);
        assert!(
            wild.contains("Multiplicador de dano ×1,52 Torre do ermo ×3 (Lotes vazios)"),
            "{wild}"
        );
    }

    #[test]
    fn the_millstone_and_the_granary_show_what_they_gathered_and_whom_they_reach() {
        let tower = faction_lines(Lot::new(2, 1), &[]).join("\n");
        assert!(tower.contains("Moenda"), "{tower}");
        assert!(tower.contains("Dano +39% Moenda, Forja"), "{tower}");
        let above = faction_lines(Lot::new(0, 1), &[]).join("\n");
        assert!(above.contains("Celeiro"), "{above}");
        assert!(above.contains("Tropas +2"), "{above}");
        assert!(!above.contains("Moenda"), "{above}");
        let balance = BoardBalance::default();
        let placed = |lot| upgrade_sheet(&faction_yard(), lot, &balance).expect("Melhoria");
        let millstone = placed(Lot::new(1, 1));
        assert_eq!(
            millstone.title(),
            "Moenda · Cruz · +14% de dano das Torres, 7 tropas sacrificadas"
        );
        assert_eq!(millstone.affected, [Lot::new(2, 1)]);
        let granary = placed(Lot::new(0, 0));
        assert_eq!(
            granary.title(),
            "Celeiro · Acima · +2 tropas, faltam 2 Ondas para a próxima"
        );
        assert_eq!(granary.area, [Lot::new(0, 1)]);
    }

    #[test]
    fn the_figures_of_a_repeated_construction_come_already_halved() {
        let mut board = Board::starting();
        let balance = Balance::default();
        let kinds = [
            ConstructionKind::Archery,
            ConstructionKind::Tower,
            ConstructionKind::Monastery,
        ];
        for (y, kind) in (0..).zip(kinds) {
            for x in 0..2 {
                board.place(Lot::new(x, y), Construction::new(kind));
            }
        }
        let figures = |lot, embargo| {
            let (decrees, loadout) = (Decrees::default(), RunLoadout::default());
            fighting_figures(&board, &decrees, lot, &balance, &loadout, 0, embargo).unwrap()
        };
        for y in 0..3 {
            let lot = Lot::new(1, y);
            let whole = figures(lot, None);
            let cut = figures(lot, Some(Embargo::OneOfEach));
            assert_eq!(cut.health, whole.health.map(|health| health * 0.5));
            assert_eq!(cut.damage, whole.damage.map(|damage| damage * 0.5));
        }
        let monks = figures(Lot::new(1, 2), None);
        assert!(monks.damage.is_none() && monks.health.is_some());
        let text = FightingFigures {
            health: Some(35.0),
            damage: Some(4.2),
        }
        .text();
        assert_eq!(text, "vida 35 e dano 4");
    }

    fn lay(cells: &[(u32, u32, ConstructionKind)]) -> Board {
        let mut board = Board::new(UVec2::new(3, 3));
        for (x, y, kind) in cells {
            board.place(Lot::new(*x, *y), Construction::new(*kind));
        }
        board
    }

    #[test]
    fn the_sheet_names_the_row_and_the_square_and_outlines_their_lots() {
        use ConstructionKind::{Archery, Barracks, Lancery, Monastery, Tower};
        let board = lay(&[
            (0, 0, Barracks),
            (1, 0, Barracks),
            (2, 0, Barracks),
            (0, 1, Tower),
            (1, 1, Monastery),
        ]);
        let sheet = sheet_under(&board, &[], Lot::new(0, 0));
        assert_eq!(sheet.effect_lines(), vec!["Dano +40% Fileira"]);
        assert_eq!(sheet.source_lots(), vec![Lot::new(1, 0), Lot::new(2, 0)]);
        let board = lay(&[
            (0, 0, Archery),
            (1, 0, Lancery),
            (0, 1, Tower),
            (1, 1, Monastery),
        ]);
        let sheet = sheet_under(&board, &[], Lot::new(1, 1));
        assert_eq!(sheet.effect_lines(), vec!["Vida +40% Praça"]);
        assert_eq!(sheet.source_lots().len(), 3);
        let tower = sheet_under(&board, &[], Lot::new(0, 1));
        assert_eq!(tower.effect_lines(), vec!["Dano +40% Praça"]);
    }

    #[test]
    fn the_great_work_leaves_the_plans_alone() {
        use ConstructionKind::Barracks;
        let mut board = lay(&[(0, 0, Barracks), (1, 0, Barracks), (2, 0, Barracks)]);
        board.place_upgrade(Lot::new(0, 1), UpgradeKind::Forge);
        let sheet = sheet_under(&board, &[Decree::GreatWork], Lot::new(0, 0));
        assert!((sheet.total(SheetAttribute::Damage) - 0.775).abs() < 1e-6);
    }

    #[test]
    fn the_sheet_shows_both_levels_of_a_guarded_building() {
        use ConstructionKind::{Barracks, Market};
        let mut board = lay(&[
            (1, 0, Barracks),
            (0, 1, Barracks),
            (2, 1, Barracks),
            (1, 2, Barracks),
        ]);
        let middle = Lot::new(1, 1);
        board.place(middle, Construction::at_level(Market, 3));
        let sheet = sheet_under(&board, &[], middle);
        assert_eq!(sheet.title(), "Mercado · Nível 3 · luta no 5");
        assert_eq!(sheet.effect_lines(), vec!["Nível de luta +2 Guarnição"]);
        assert_eq!(sheet.source_lots().len(), 4);
        board.place(middle, Construction::at_level(ConstructionKind::House, 3));
        let house = sheet_under(&board, &[], middle);
        assert_eq!(house.title(), "Alojamento · Nível 3");
        assert!(house.effect_lines().is_empty());
    }

    #[test]
    fn the_sheet_marks_the_upgrade_a_courtyard_counts_twice() {
        use ConstructionKind::{Archery, Barracks, Lancery, Tower};
        let mut board = lay(&[
            (1, 0, Barracks),
            (0, 1, Archery),
            (2, 1, Lancery),
            (1, 2, Tower),
        ]);
        board.place_upgrade(Lot::new(1, 1), UpgradeKind::Forge);
        let sheet = sheet_under(&board, &[], Lot::new(1, 0));
        assert_eq!(sheet.effect_lines(), vec!["Dano +50% Forja ×2 (Pátio)"]);
        assert_eq!(sheet.source_lots(), vec![Lot::new(1, 1)]);
        let forge = upgrade_sheet(&board, Lot::new(1, 1), &BoardBalance::default()).expect("forja");
        assert_eq!(
            LotSheet::Upgrade(forge).lines()[0],
            "Forja · Cruz · +25% de dano · conta 2 vezes (Pátio)"
        );
    }

    #[test]
    fn only_the_building_that_uses_the_terrain_shows_its_bonus() {
        let lines = |terrain, kind| {
            let mut board = Board::new(UVec2::new(5, 5));
            let lot = Lot::new(3, 3);
            board.set_terrains([(lot, terrain)].into());
            board.place(lot, Construction::new(kind));
            sheet_under(&board, &[], lot).effect_lines()
        };
        use ConstructionKind::{Archery, Barracks, Market, Tower};
        for kind in [Archery, Tower] {
            assert_eq!(lines(Terrain::Grove, kind), vec!["Alcance +20% Bosque"]);
        }
        assert!(lines(Terrain::Grove, Barracks).is_empty());
        let vein = Terrain::GoldVein;
        assert_eq!(
            lines(vein, Barracks),
            vec!["Ouro dos abates +50% Veio de ouro"]
        );
        assert_eq!(lines(vein, Market), vec!["Renda +50% Veio de ouro"]);
        assert!(lines(vein, ConstructionKind::House).is_empty());
        assert!(lines(Terrain::Pasture, Tower).is_empty());
    }
}
