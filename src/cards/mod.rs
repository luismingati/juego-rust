use bevy::prelude::{App, Plugin};

use crate::board::demolition::{DemolishRefusal, validate_demolition};
use crate::board::influence::UpgradeKind;
use crate::board::levels::{can_level_up, has_upgradable};
use crate::board::millstone::has_tower;
use crate::board::plans::{formed_kinds, plans_of};
use crate::board::{Board, Construction, ConstructionKind, Lot, LotContent, MAX_CARD_LEVEL};
use crate::cards::archetypes::{Archetype, Archetypes, archetype_weight, owned_archetypes};
use crate::cards::catalog::CATALOG;
use crate::cards::decrees::{Decree, Decrees};
use crate::cards::faction_decrees::has_militia;
use crate::cards::fusions::{Fusion, Ingredient, missing_ingredients, transformable_lots};
use crate::cards::pyre::{burnable_lots, burns};
use crate::cards::run_rules::RunRules;
use crate::cards::seals::{Card, Landing, Seal, SealRoom, effect_copies, passed_seal, roll_seal};
use crate::core::balance::{CardBalance, RarityWeights};
use crate::core::rng::GameRng;
use crate::meta::lineage::Lineage;
use crate::rounds::second_dawn::SecondDawn;
use crate::units::Faction;

pub mod archetypes;
pub mod card_text;
pub mod catalog;
pub mod decree_choice;
pub mod decrees;
pub mod effects;
pub mod expiry;
pub mod faction;
pub mod faction_decrees;
#[cfg(test)]
mod faction_seal_drill;
pub mod fusions;
pub mod gale;
pub mod gates;
pub mod growth;
pub mod hand;
pub mod house_cards;
#[cfg(test)]
mod legendary_drill;
pub mod powers;
pub mod pyre;
pub mod reserve;
pub mod royal_copy;
pub mod royal_design;
#[cfg(test)]
mod rules_drill;
pub mod run_rules;
#[cfg(test)]
mod seal_drill;
pub mod seals;

pub struct CardsPlugin;

impl Plugin for CardsPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            effects::CardEffectsPlugin,
            hand::HandPlugin,
            (powers::PowersPlugin, gale::GalePlugin),
            growth::GrowthPlugin,
            expiry::ExpiryPlugin,
            reserve::ReservePlugin,
            royal_copy::RoyalCopyPlugin,
            run_rules::RunRulesPlugin,
            royal_design::RoyalDesignPlugin,
            pyre::PyrePlugin,
            decrees::DecreesPlugin,
            decree_choice::DecreeChoicePlugin,
            fusions::FusionsPlugin,
            house_cards::HouseCardsPlugin,
            faction::FactionCardsPlugin,
        ));
    }
}

pub const HAND_SIZE: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum CardId {
    Barracks,
    Lancery,
    Archery,
    Monastery,
    Tower,
    Market,
    House,
    Expand,
    ArrowRain,
    WarCry,
    DivineHeal,
    Wildfire,
    Explosion,
    CastleRepair,
    GoldChest,
    RoyalCopy,
    RoyalDesign,
    Pyre,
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
    BloodPact,
    ExplosiveDeath,
    Recruitment,
    WarSpoils,
    Fury,
    Martyrs,
    Vanguard,
    Usury,
    Aegis,
    Retribution,
    Bloodthirst,
    MercyBlow,
    Mercenaries,
    Pay,
    GreatWork,
    WarChronicle,
    RoyalBank,
    RuinSpoils,
    Foundations,
    Turncoat,
    Militia,
    TenthBlow,
    Pension,
    LivingWall,
    EagleEye,
    Allowance,
    Procession,
    Clearing,
    Granary,
    Millstone,
    SameBlade,
    SecondDawn,
    Gale,
    MartyrLegion,
    EternalRain,
    IronFortress,
    Cathedral,
    KingsTreasure,
    HorizonSpears,
    Bastille,
    Citadel,
    HolyBulwark,
    WarDrums,
    Inferno,
    StormEye,
    Renegades,
    WildsTower,
    BoneEngine,
    RuinForge,
    BrothersInArms,
}

impl CardId {
    pub const COUNT: usize = Self::BrothersInArms as usize + 1;

    pub fn def(self) -> &'static CardDef {
        card_def(self)
    }

    pub fn building(self) -> Option<ConstructionKind> {
        match self.def().kind {
            CardKind::Construction(Construct::Building(kind)) => Some(kind),
            _ => None,
        }
    }

    pub fn upgrade(self) -> Option<UpgradeKind> {
        match self.def().kind {
            CardKind::Upgrade(kind) => Some(kind),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CardType {
    Construction,
    Upgrade,
    Decree,
    Power,
    Boon,
}

impl CardType {
    pub const ALL: [CardType; 5] = [
        Self::Construction,
        Self::Upgrade,
        Self::Decree,
        Self::Power,
        Self::Boon,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Construction => "Construção",
            Self::Upgrade => "Melhoria",
            Self::Decree => "Decreto",
            Self::Power => "Poder",
            Self::Boon => "Dádiva",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Construct {
    Building(ConstructionKind),
    Expand,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CardKind {
    Construction(Construct),
    Upgrade(UpgradeKind),
    Decree,
    Power,
    Boon,
    Legendary(Fusion),
}

impl CardKind {
    pub fn card_type(self) -> CardType {
        match self {
            Self::Construction(_) => CardType::Construction,
            Self::Upgrade(_) => CardType::Upgrade,
            Self::Decree => CardType::Decree,
            Self::Power => CardType::Power,
            Self::Boon => CardType::Boon,
            Self::Legendary(fusion) => match fusion.recipe().transformed {
                Ingredient::Construction(_) | Ingredient::Doctrine(_) | Ingredient::Plan(_) => {
                    CardType::Construction
                }
                Ingredient::Upgrade(_) => CardType::Upgrade,
                Ingredient::Decree(_) => CardType::Decree,
                Ingredient::Power(_) => CardType::Power,
            },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Rarity {
    Common,
    Uncommon,
    Rare,
    Legendary,
}

impl Rarity {
    pub fn label(self) -> &'static str {
        match self {
            Self::Common => "Comum",
            Self::Uncommon => "Incomum",
            Self::Rare => "Rara",
            Self::Legendary => "Lendária",
        }
    }

    fn fallback_order(self) -> [Rarity; 3] {
        match self {
            Self::Common => [Self::Common, Self::Uncommon, Self::Rare],
            Self::Uncommon => [Self::Uncommon, Self::Common, Self::Rare],
            Self::Rare | Self::Legendary => [Self::Rare, Self::Uncommon, Self::Common],
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EffectValues {
    pub amount: f32,
    pub secondary: f32,
    pub duration_secs: f32,
    pub uses_per_round: u32,
}

impl EffectValues {
    pub const NONE: Self = Self {
        amount: 0.0,
        secondary: 0.0,
        duration_secs: 0.0,
        uses_per_round: 0,
    };

    pub const fn amount(amount: f32) -> Self {
        Self {
            amount,
            ..Self::NONE
        }
    }

    pub const fn power(amount: f32, secondary: f32, duration_secs: f32, uses: u32) -> Self {
        Self {
            amount,
            secondary,
            duration_secs,
            uses_per_round: uses,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CardDef {
    pub id: CardId,
    pub kind: CardKind,
    pub rarity: Rarity,
    pub name: &'static str,
    pub text: &'static str,
    pub values: EffectValues,
    pub archetype: Option<Archetype>,
    pub house: Option<Lineage>,
    pub faction: Option<Faction>,
}

impl CardDef {
    pub const fn exclusive_to(self, house: Lineage) -> Self {
        Self {
            house: Some(house),
            ..self
        }
    }

    pub const fn marked(self, archetype: Archetype) -> Self {
        Self {
            archetype: Some(archetype),
            ..self
        }
    }

    pub const fn of_faction(self, faction: Faction) -> Self {
        Self {
            faction: Some(faction),
            ..self
        }
    }

    pub fn card_type(&self) -> CardType {
        self.kind.card_type()
    }

    pub fn needs_lot(&self) -> bool {
        matches!(
            self.kind,
            CardKind::Construction(Construct::Building(_))
                | CardKind::Upgrade(_)
                | CardKind::Legendary(_)
        ) || self.id == CardId::Pyre
    }
}

pub fn catalog() -> &'static [CardDef] {
    &CATALOG
}

pub fn card_def(id: CardId) -> &'static CardDef {
    &CATALOG[id as usize]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PowerSlot {
    pub card: CardId,
    pub uses_per_round: u32,
    pub seal: Option<Seal>,
    pub battles: u32,
}

impl PowerSlot {
    pub fn new(card: CardId, uses_per_round: u32) -> Self {
        Self {
            card,
            uses_per_round,
            seal: None,
            battles: 0,
        }
    }

    pub fn sealed(card: CardId, uses: u32, seal: Option<Seal>) -> Self {
        Self {
            seal,
            ..Self::new(card, uses * effect_copies(seal))
        }
    }

    fn reinforce(&mut self, uses: u32, seal: Option<Seal>) {
        let own = self.uses_per_round / effect_copies(self.seal) + uses;
        self.seal = self
            .seal
            .or_else(|| passed_seal(seal, Landing::Over(self.seal)));
        self.uses_per_round = own * effect_copies(self.seal);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PowerOutcome {
    Added { slot: usize },
    MoreUses { slot: usize, uses_per_round: u32 },
    SlotsFull,
    NotAPower,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CardCollection {
    powers: Vec<PowerSlot>,
    bonus_uses: u32,
}

impl CardCollection {
    pub fn powers(&self) -> &[PowerSlot] {
        &self.powers
    }

    pub fn has_power(&self, card: CardId) -> bool {
        self.powers.iter().any(|power| power.card == card)
    }

    pub fn set_bonus_uses(&mut self, bonus_uses: u32) {
        self.bonus_uses = bonus_uses;
    }

    fn starting_uses(&self, def: &CardDef) -> u32 {
        def.values.uses_per_round + self.bonus_uses
    }

    pub fn power_slot_of(&self, id: CardId) -> Option<usize> {
        self.powers.iter().position(|slot| slot.card == id)
    }

    pub fn can_take_power(&self, id: CardId, max_slots: usize) -> bool {
        self.power_slot_of(id).is_some() || self.powers.len() < max_slots
    }

    pub fn take_power(&mut self, card: impl Into<Card>, max_slots: usize) -> PowerOutcome {
        let Card { id, seal } = card.into();
        let def = card_def(id);
        if def.card_type() != CardType::Power {
            return PowerOutcome::NotAPower;
        }
        if let Some(slot) = self.power_slot_of(id) {
            let power = &mut self.powers[slot];
            power.reinforce(def.values.uses_per_round, seal);
            return PowerOutcome::MoreUses {
                slot,
                uses_per_round: power.uses_per_round,
            };
        }
        if self.powers.len() >= max_slots {
            return PowerOutcome::SlotsFull;
        }
        self.powers
            .push(PowerSlot::sealed(id, self.starting_uses(def), seal));
        PowerOutcome::Added {
            slot: self.powers.len() - 1,
        }
    }

    pub fn replace_power(&mut self, slot: usize, card: impl Into<Card>) -> Option<CardId> {
        let Card { id, seal } = card.into();
        let def = card_def(id);
        if def.card_type() != CardType::Power || self.power_slot_of(id).is_some() {
            return None;
        }
        let fresh = PowerSlot::sealed(id, self.starting_uses(def), seal);
        let old = self.powers.get_mut(slot)?;
        Some(std::mem::replace(old, fresh).card)
    }

    pub fn count_battle(&mut self) {
        for power in &mut self.powers {
            power.battles += 1;
        }
    }

    pub fn expire(&mut self, term: u32) {
        self.powers
            .retain(|power| power.seal != Some(Seal::Ephemeral) || power.battles < term);
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PityCounter {
    pub points: f32,
}

impl Kingdom<'_> {
    pub fn archetypes(&self) -> Archetypes {
        owned_archetypes(self.board, self.decrees, self.collection)
    }
}

impl PityCounter {
    pub fn new(balance: &CardBalance) -> Self {
        Self {
            points: balance.pity_start,
        }
    }

    pub fn record(&mut self, rarity: Rarity, balance: &CardBalance) {
        match rarity {
            Rarity::Common => {
                self.points = (self.points + balance.pity_step).min(balance.pity_cap);
            }
            Rarity::Uncommon | Rarity::Legendary => {}
            Rarity::Rare => self.points = balance.pity_start,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Kingdom<'a> {
    pub board: &'a Board,
    pub collection: &'a CardCollection,
    pub decrees: &'a Decrees,
    pub castle_wounded: bool,
    pub rules: RunRules,
    pub dawn: SecondDawn,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    NotEnoughGold,
    NeedsLot,
    OutsideBoard,
    LotOccupied,
    MaxLevel,
    NoFreeLot,
    BoardAtMaxSize,
    SingleExpansion,
    NothingToDemolish,
    CannotDemolish(DemolishRefusal),
    NeedsSecondLot,
    PowerSlotsFull,
    CastleUnhurt,
    NotYetPlayable,
    NothingToUpgrade,
    NothingToMirror,
    NeedsIngredient,
    MissingIngredient,
    NeedsRow,
    RowTransformed,
    NoActiveDecree,
    NeedsDecree,
    DayIsFull,
    ClosedGates,
    NoFormedPlan,
    NeedsPlan,
    NoMilitia,
    BladeAlreadyShared,
    NoTower,
    DawnBarredToday,
    DawnAlreadyUsed,
}

impl Refusal {
    pub fn label(self) -> &'static str {
        match self {
            Self::NotEnoughGold => "Ouro insuficiente",
            Self::NeedsLot => "Escolha um Lote",
            Self::OutsideBoard => "Fora do Tabuleiro",
            Self::LotOccupied => "Lote ocupado",
            Self::MaxLevel => "Nível máximo por carta",
            Self::NoFreeLot => "Nenhum Lote livre",
            Self::BoardAtMaxSize => "Tabuleiro no tamanho máximo",
            Self::SingleExpansion => "Só cabe mais uma expansão",
            Self::NothingToDemolish => "Nada para demolir",
            Self::CannotDemolish(refusal) => refusal.text(),
            Self::NeedsSecondLot => "Escolha dois Lotes",
            Self::PowerSlotsFull => "Espaços de Poder cheios",
            Self::CastleUnhurt => "Castelo com vida cheia",
            Self::NotYetPlayable => "Ainda não disponível",
            Self::NothingToUpgrade => "Nenhuma tropa para melhorar",
            Self::NothingToMirror => "Nenhuma Melhoria para copiar",
            Self::NeedsIngredient => "Jogue sobre o Ingrediente",
            Self::MissingIngredient => "Falta um Ingrediente",
            Self::NeedsRow => "Falta a Fileira",
            Self::RowTransformed => "A Fileira já tem Lendária",
            Self::NoActiveDecree => "Nenhum Decreto ativo",
            Self::NeedsDecree => "Escolha um Decreto",
            Self::DayIsFull => "Limite de cartas do dia",
            Self::ClosedGates => "Portões fechados: nenhuma carta hoje",
            Self::NoFormedPlan => "Nenhuma Planta formada",
            Self::NeedsPlan => "Escolha uma Planta",
            Self::NoMilitia => "Nenhuma construção de tropa no nível 1",
            Self::BladeAlreadyShared => "Mesma lâmina já ativa",
            Self::NoTower => "Nenhuma Torre no Tabuleiro",
            Self::DawnBarredToday => "Não em dia de elite ou de Chefe",
            Self::DawnAlreadyUsed => "Já usado nesta run",
        }
    }

    pub fn opens_choice(self) -> bool {
        matches!(
            self,
            Self::PowerSlotsFull | Self::NeedsDecree | Self::NeedsPlan
        )
    }
}

pub fn landing(
    card: CardId,
    lot: Option<Lot>,
    board: &Board,
    collection: &CardCollection,
) -> Landing {
    let existing = match card_def(card).kind {
        CardKind::Construction(Construct::Building(_)) => lot
            .filter(|lot| board.construction(*lot).is_some())
            .map(|lot| board.seal(lot)),
        CardKind::Power => collection
            .power_slot_of(card)
            .map(|slot| collection.powers()[slot].seal),
        _ => None,
    };
    existing.map_or(Landing::Fresh, Landing::Over)
}

#[cfg(test)]
pub fn card_price(card: impl Into<Card>, landing: Landing, balance: &CardBalance) -> u32 {
    RunRules::STANDARD.price(card, landing, balance)
}

pub fn playable_somewhere(card: CardId, kingdom: &Kingdom) -> Result<(), Refusal> {
    match card_def(card).kind {
        CardKind::Construction(Construct::Building(kind)) => {
            match kingdom.board.free_lots().next().is_some() || has_upgradable(kingdom.board, kind)
            {
                true => Ok(()),
                false => Err(Refusal::NoFreeLot),
            }
        }
        CardKind::Construction(Construct::Expand) => match kingdom.board.can_expand() {
            true => Ok(()),
            false => Err(Refusal::BoardAtMaxSize),
        },
        CardKind::Power => Ok(()),
        CardKind::Boon if card == CardId::CastleRepair && !kingdom.castle_wounded => {
            Err(Refusal::CastleUnhurt)
        }
        CardKind::Boon if card == CardId::RoyalDesign && formed_kinds(kingdom.board).is_empty() => {
            Err(Refusal::NoFormedPlan)
        }
        CardKind::Boon
            if card == CardId::RoyalCopy && kingdom.decrees.copyable().next().is_none() =>
        {
            Err(Refusal::NoActiveDecree)
        }
        CardKind::Boon if card == CardId::SecondDawn => kingdom.dawn.refusal().map_or(Ok(()), Err),
        CardKind::Boon if card == CardId::Pyre && burnable_lots(kingdom.board).next().is_none() => {
            Err(Refusal::NothingToDemolish)
        }
        CardKind::Boon => Ok(()),
        CardKind::Upgrade(UpgradeKind::Mirror) => mirror_playable(kingdom.board),
        CardKind::Upgrade(UpgradeKind::Millstone) => millstone_playable(kingdom.board),
        CardKind::Upgrade(_) => upgrade_playable(kingdom.board),
        CardKind::Decree if card == CardId::Militia && !has_militia(kingdom.board) => {
            Err(Refusal::NoMilitia)
        }
        CardKind::Decree if card == CardId::SameBlade && kingdom.decrees.has(Decree::SameBlade) => {
            Err(Refusal::BladeAlreadyShared)
        }
        CardKind::Decree if decrees::decree_dealable(card) => Ok(()),
        CardKind::Decree => Err(Refusal::NotYetPlayable),
        CardKind::Legendary(fusion) => legendary_playable(fusion, kingdom),
    }
}

fn legendary_playable(fusion: Fusion, kingdom: &Kingdom) -> Result<(), Refusal> {
    let missing = missing_ingredients(fusion, kingdom.board, kingdom.decrees, kingdom.collection);
    let closed = transformable_lots(fusion, kingdom.board)
        .is_empty()
        .then(|| closed_fusion(fusion, kingdom.board));
    match closed {
        None | Some(Refusal::NeedsIngredient) if !missing.is_empty() => {
            Err(Refusal::MissingIngredient)
        }
        Some(refusal) => Err(refusal),
        None => Ok(()),
    }
}

pub fn upgrade_playable(board: &Board) -> Result<(), Refusal> {
    if board.free_lots().next().is_none() {
        Err(Refusal::NoFreeLot)
    } else if !board.has_troop_construction() {
        Err(Refusal::NothingToUpgrade)
    } else {
        Ok(())
    }
}

pub fn millstone_playable(board: &Board) -> Result<(), Refusal> {
    upgrade_playable(board)?;
    match has_tower(board) {
        true => Ok(()),
        false => Err(Refusal::NoTower),
    }
}

pub fn mirror_playable(board: &Board) -> Result<(), Refusal> {
    upgrade_playable(board)?;
    match board
        .upgrades()
        .any(|(_, kind)| kind != UpgradeKind::Mirror)
    {
        true => Ok(()),
        false => Err(Refusal::NothingToMirror),
    }
}

pub fn lot_refusal(card: CardId, lot: Option<Lot>, board: &Board) -> Option<Refusal> {
    if !card_def(card).needs_lot() {
        return None;
    }
    match lot {
        None => Some(Refusal::NeedsLot),
        Some(lot) if !board.contains(lot) => Some(Refusal::OutsideBoard),
        Some(lot) if card == CardId::Pyre => validate_demolition(board, lot)
            .err()
            .map(Refusal::CannotDemolish),
        Some(lot) => match Fusion::of_card(card) {
            Some(fusion) => legendary_refusal(fusion, lot, board),
            None => occupied_refusal(card, board.content(lot)),
        },
    }
}

pub fn lay_card(board: &mut Board, card: CardId, lot: Lot) {
    match card_def(card).kind {
        CardKind::Construction(Construct::Building(kind)) if board.content(lot).is_none() => {
            board.place(lot, Construction::new(kind));
        }
        CardKind::Construction(Construct::Expand) => {
            board.expand();
        }
        CardKind::Upgrade(kind) => {
            board.place_upgrade(lot, kind);
        }
        _ => {}
    }
}

fn closed_fusion(fusion: Fusion, board: &Board) -> Refusal {
    match fusion.recipe().transformed {
        Ingredient::Plan(plan) if plans_of(board, plan).next().is_none() => Refusal::NeedsRow,
        Ingredient::Plan(_) => Refusal::RowTransformed,
        _ => Refusal::NeedsIngredient,
    }
}

fn legendary_refusal(fusion: Fusion, lot: Lot, board: &Board) -> Option<Refusal> {
    let open = transformable_lots(fusion, board);
    if open.contains(&lot) {
        return None;
    }
    Some(match open.is_empty() {
        true => closed_fusion(fusion, board),
        false => Refusal::NeedsIngredient,
    })
}

fn occupied_refusal(card: CardId, content: Option<LotContent>) -> Option<Refusal> {
    let current = match content {
        None => return None,
        Some(LotContent::Upgrade(_)) => return Some(Refusal::LotOccupied),
        Some(LotContent::Construction(construction)) => Some(construction),
    };
    let Some(kind) = card.building() else {
        return Some(Refusal::LotOccupied);
    };
    match current {
        None => None,
        Some(existing) if can_level_up(Some(existing), kind) => None,
        Some(existing) if existing.kind == kind && existing.level >= MAX_CARD_LEVEL => {
            Some(Refusal::MaxLevel)
        }
        Some(_) => Some(Refusal::LotOccupied),
    }
}

pub fn validate_play(
    card: impl Into<Card>,
    lot: Option<Lot>,
    gold: u32,
    kingdom: &Kingdom,
    balance: &CardBalance,
) -> Result<(), Refusal> {
    let sealed = card.into();
    let card = sealed.id;
    let landing = landing(card, lot, kingdom.board, kingdom.collection);
    if let Some(refusal) = kingdom.rules.refusal() {
        return Err(refusal);
    }
    if gold < kingdom.rules.price(sealed, landing, balance) {
        return Err(Refusal::NotEnoughGold);
    }
    playable_somewhere(card, kingdom)?;
    if card == CardId::Expand
        && sealed.seal == Some(Seal::Twin)
        && kingdom.board.expansions_left() < 2
    {
        return Err(Refusal::SingleExpansion);
    }
    if needs_discard(card, kingdom.collection, balance) {
        return Err(Refusal::PowerSlotsFull);
    }
    if card == CardId::RoyalCopy {
        return Err(Refusal::NeedsDecree);
    }
    if card == CardId::RoyalDesign {
        return Err(Refusal::NeedsPlan);
    }
    if burns(sealed, kingdom.board) > 1 {
        return Err(Refusal::NeedsSecondLot);
    }
    lot_refusal(card, lot, kingdom.board).map_or(Ok(()), Err)
}

pub fn needs_discard(card: CardId, collection: &CardCollection, balance: &CardBalance) -> bool {
    card_def(card).card_type() == CardType::Power
        && !collection.can_take_power(card, balance.max_power_slots)
}

pub fn validate_replacement(
    card: Card,
    discard: usize,
    gold: u32,
    collection: &CardCollection,
    rules: RunRules,
    balance: &CardBalance,
) -> Result<(), Refusal> {
    if let Some(refusal) = rules.refusal() {
        return Err(refusal);
    }
    if gold < rules.price(card, Landing::Fresh, balance) {
        return Err(Refusal::NotEnoughGold);
    }
    let fits = needs_discard(card.id, collection, balance) && discard < collection.powers().len();
    if fits {
        Ok(())
    } else {
        Err(Refusal::NotYetPlayable)
    }
}

pub fn rarity_weights(balance: &CardBalance, pity: f32) -> RarityWeights {
    let base = balance.offer_rarity;
    let rare = (base.rare + pity).max(0.0);
    let common = (base.common - (rare - base.rare)).max(0.0);
    RarityWeights {
        common,
        uncommon: base.uncommon,
        rare,
    }
}

pub fn roll_rarity(weights: RarityWeights, rng: &mut GameRng) -> Rarity {
    match rng.weighted_index(&[weights.common, weights.uncommon, weights.rare]) {
        Some(2) => Rarity::Rare,
        Some(1) => Rarity::Uncommon,
        _ => Rarity::Common,
    }
}

pub fn synergy_weight(card: CardId, board: &Board, balance: &CardBalance) -> f32 {
    match card.building() {
        Some(kind) if has_upgradable(board, kind) => balance.synergy_weight,
        _ => 1.0,
    }
}

pub fn card_weight(card: CardId, board: &Board, owned: Archetypes, balance: &CardBalance) -> f32 {
    synergy_weight(card, board, balance) * archetype_weight(card, owned, balance)
}

pub fn dealable_cards(kingdom: &Kingdom) -> Vec<CardId> {
    catalog()
        .iter()
        .filter(|def| def.faction.is_none())
        .map(|def| def.id)
        .filter(|id| kingdom.rules.allows(*id) && playable_somewhere(*id, kingdom).is_ok())
        .collect()
}

pub struct Deal {
    pub size: usize,
}

pub fn deal_hand(
    rng: &mut GameRng,
    kingdom: &Kingdom,
    pity: &mut PityCounter,
    deal: Deal,
    balance: &CardBalance,
) -> Vec<Card> {
    let pool = dealable_cards(kingdom);
    let owned = kingdom.archetypes();
    let weigh = |card| card_weight(card, kingdom.board, owned, balance);
    let mut hand: Vec<CardId> = Vec::with_capacity(deal.size);
    for _ in 0..deal.size {
        let rarity = roll_rarity(rarity_weights(balance, pity.points), rng);
        let Some(card) = pick_card(&pool, &hand, rarity, weigh, rng) else {
            break;
        };
        pity.record(card_def(card).rarity, balance);
        hand.push(card);
    }
    let room = SealRoom::of(kingdom.board);
    hand.into_iter()
        .map(|card| roll_seal(card, room, &balance.seals, rng))
        .collect()
}

pub fn power_pool(kingdom: &Kingdom, balance: &CardBalance) -> Vec<CardId> {
    catalog()
        .iter()
        .filter(|def| def.card_type() == CardType::Power)
        .filter(|def| def.faction.is_none() || kingdom.collection.has_power(def.id))
        .map(|def| def.id)
        .filter(|card| {
            kingdom
                .collection
                .can_take_power(*card, balance.max_power_slots)
        })
        .collect()
}

pub fn draw_power(kingdom: &Kingdom, balance: &CardBalance, rng: &mut GameRng) -> Option<CardId> {
    let owned = kingdom.archetypes();
    let rarity = roll_rarity(rarity_weights(balance, 0.0), rng);
    let weigh = |card| card_weight(card, kingdom.board, owned, balance);
    pick_card(&power_pool(kingdom, balance), &[], rarity, weigh, rng)
}

fn pick_card(
    pool: &[CardId],
    hand: &[CardId],
    rarity: Rarity,
    weigh: impl Fn(CardId) -> f32,
    rng: &mut GameRng,
) -> Option<CardId> {
    rarity.fallback_order().into_iter().find_map(|tier| {
        let candidates: Vec<CardId> = pool
            .iter()
            .copied()
            .filter(|id| card_def(*id).rarity == tier && !hand.contains(id))
            .collect();
        let weights: Vec<f32> = candidates.iter().map(|id| weigh(*id)).collect();
        rng.weighted_index(&weights).map(|i| candidates[i])
    })
}

pub fn reroll_price(rerolls_this_round: u32, balance: &CardBalance) -> u32 {
    balance.reroll_base_price + balance.reroll_price_step * rerolls_this_round
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::{Construction, MAX_SIZE};
    use bevy::math::UVec2;

    const SAMPLES: usize = 20_000;

    fn balance() -> CardBalance {
        CardBalance::default()
    }

    fn no_pity() -> CardBalance {
        CardBalance {
            pity_start: 0.0,
            pity_step: 0.0,
            pity_cap: 0.0,
            ..CardBalance::default()
        }
    }

    static NO_DECREES: std::sync::LazyLock<Decrees> = std::sync::LazyLock::new(Decrees::default);

    fn kingdom<'a>(board: &'a Board, collection: &'a CardCollection) -> Kingdom<'a> {
        Kingdom {
            board,
            collection,
            decrees: &NO_DECREES,
            castle_wounded: true,
            rules: RunRules::STANDARD,
            dawn: SecondDawn::default(),
        }
    }

    fn hand_with_seed(seed: u64, board: &Board) -> Vec<CardId> {
        let b = balance();
        let collection = CardCollection::default();
        let mut rng = GameRng::seeded(seed);
        let mut pity = PityCounter::new(&b);
        deal_hand(
            &mut rng,
            &kingdom(board, &collection),
            &mut pity,
            regular(),
            &b,
        )
        .into_iter()
        .map(|card| card.id)
        .collect()
    }

    fn regular() -> Deal {
        Deal { size: HAND_SIZE }
    }

    fn many_hands(board: &Board, b: &CardBalance) -> Vec<Vec<CardId>> {
        let collection = CardCollection::default();
        many_hands_of(&kingdom(board, &collection), b)
    }

    fn many_hands_of(kingdom: &Kingdom, b: &CardBalance) -> Vec<Vec<CardId>> {
        let mut rng = GameRng::seeded(42);
        let mut pity = PityCounter::new(b);
        (0..SAMPLES)
            .map(|_| {
                deal_hand(&mut rng, kingdom, &mut pity, regular(), b)
                    .into_iter()
                    .map(|card| card.id)
                    .collect()
            })
            .collect()
    }

    fn rarity_share(hands: &[Vec<CardId>], rarity: Rarity) -> f32 {
        let cards: Vec<&CardId> = hands.iter().flatten().collect();
        let hits = cards
            .iter()
            .filter(|id| card_def(***id).rarity == rarity)
            .count();
        hits as f32 / cards.len() as f32
    }

    fn appearances(hands: &[Vec<CardId>], id: CardId) -> usize {
        hands.iter().filter(|hand| hand.contains(&id)).count()
    }

    fn full_board(size: UVec2) -> Board {
        let mut board = Board::new(size);
        let lots: Vec<Lot> = board.lots().collect();
        for lot in lots {
            board.place(lot, Construction::new(ConstructionKind::Barracks));
        }
        board
    }

    fn powers(cards: &[CardId]) -> CardCollection {
        let mut collection = CardCollection::default();
        for card in cards {
            collection.take_power(*card, balance().max_power_slots);
        }
        collection
    }

    #[test]
    fn catalog_is_in_id_order() {
        assert_eq!(catalog().len(), CardId::COUNT);
        for (index, def) in catalog().iter().enumerate() {
            assert_eq!(def.id as usize, index);
        }
    }

    #[test]
    fn catalog_has_the_constructions_powers_boons_and_decrees() {
        let common = |d: &&CardDef| d.rarity != Rarity::Legendary && d.faction.is_none();
        let count = |t| {
            catalog()
                .iter()
                .filter(common)
                .filter(|d| d.house.is_none() && d.card_type() == t)
                .count()
        };
        assert_eq!(count(CardType::Construction), 8);
        assert_eq!(count(CardType::Power), 5);
        assert_eq!(count(CardType::Boon), 5);
        assert_eq!(count(CardType::Upgrade), 14);
        assert_eq!(count(CardType::Decree), 19);
        let legendaries = catalog()
            .iter()
            .filter(|d| d.rarity == Rarity::Legendary)
            .count();
        assert_eq!(legendaries, Fusion::COUNT);
        for kind in ConstructionKind::ALL {
            assert!(catalog().iter().any(|d| d.id.building() == Some(kind)));
        }
    }

    #[test]
    fn catalog_entries_are_consistent() {
        for def in catalog() {
            assert!(!def.name.is_empty() && !def.text.is_empty());
            match def.card_type() {
                CardType::Power => assert!(def.values.uses_per_round >= 1),
                CardType::Boon => assert!(def.values.amount >= 0.0),
                _ => {}
            }
            let placed = def.id.building().is_some()
                || def.id.upgrade().is_some()
                || Fusion::of_card(def.id).is_some()
                || def.id == CardId::Pyre;
            assert_eq!(def.needs_lot(), placed);
        }
    }

    #[test]
    fn every_card_has_a_price_and_the_first_round_affords_one_or_two() {
        let b = balance();
        let starting = crate::core::balance::Balance::default().starting_gold;
        let cheapest_build = ConstructionKind::ALL
            .iter()
            .filter_map(|kind| catalog().iter().find(|d| d.id.building() == Some(*kind)))
            .map(|def| card_price(def.id, Landing::Fresh, &b))
            .min()
            .unwrap();
        let priciest_build = catalog()
            .iter()
            .filter(|d| d.card_type() == CardType::Construction && d.rarity != Rarity::Legendary)
            .map(|def| card_price(def.id, Landing::Fresh, &b))
            .max()
            .unwrap();
        assert!(cheapest_build > 0);
        assert!(starting >= priciest_build);
        assert!(starting / cheapest_build <= 2);
    }

    #[test]
    fn the_cards_that_multiply_are_rare_and_cost_more_than_the_other_rares() {
        let b = balance();
        for card in [CardId::Arsenal, CardId::GreatWork] {
            assert_eq!(card.def().rarity, Rarity::Rare);
            assert_eq!(card_price(card, Landing::Fresh, &b), 60);
            assert!(
                card_price(card, Landing::Fresh, &b)
                    > card_price(CardId::Graveyard, Landing::Fresh, &b)
            );
            assert!(
                card_price(card, Landing::Fresh, &b) > card_price(CardId::Pay, Landing::Fresh, &b)
            );
        }
        assert_eq!(CardId::Arsenal.upgrade(), Some(UpgradeKind::Arsenal));
        assert_eq!(CardId::GreatWork.def().card_type(), CardType::Decree);
        let board = Board::starting();
        let dealable = dealable_cards(&kingdom(&board, &CardCollection::default()));
        assert!(dealable.contains(&CardId::Arsenal));
        assert!(dealable.contains(&CardId::GreatWork));
    }

    #[test]
    fn the_mirror_is_rare_and_only_dealt_with_an_upgrade_to_copy_on_the_board() {
        let b = balance();
        assert_eq!(CardId::Mirror.def().rarity, Rarity::Rare);
        assert_eq!(CardId::Mirror.upgrade(), Some(UpgradeKind::Mirror));
        assert_eq!(card_price(CardId::Mirror, Landing::Fresh, &b), 60);
        let collection = CardCollection::default();
        let mut board = Board::starting();
        let dealt =
            |board: &Board| dealable_cards(&kingdom(board, &collection)).contains(&CardId::Mirror);
        assert!(!dealt(&board));
        board.place_upgrade(Lot::new(1, 0), UpgradeKind::Mirror);
        assert!(!dealt(&board));
        board.place_upgrade(Lot::new(0, 0), UpgradeKind::Forge);
        assert!(dealt(&board));
        assert_eq!(
            playable_somewhere(CardId::Mirror, &kingdom(&Board::starting(), &collection)),
            Err(Refusal::NothingToMirror)
        );
        assert_eq!(
            lot_refusal(CardId::Mirror, Some(Lot::new(2, 2)), &Board::starting()),
            None
        );
    }

    #[test]
    fn the_royal_design_is_uncommon_and_needs_a_formed_plan() {
        let b = balance();
        let design = CardId::RoyalDesign;
        assert_eq!(design.def().rarity, Rarity::Uncommon);
        assert_eq!(card_price(design, Landing::Fresh, &b), 35);
        let collection = CardCollection::default();
        let check = |rows: &[&str]| {
            let board = crate::board::plans::tests::sketch(rows);
            let kingdom = kingdom(&board, &collection);
            let dealt = dealable_cards(&kingdom).contains(&design);
            (dealt, validate_play(design, None, 100, &kingdom, &b))
        };
        assert_eq!(check(&["qq."]), (false, Err(Refusal::NoFormedPlan)));
        assert_eq!(check(&["qqq"]), (true, Err(Refusal::NeedsPlan)));
        assert!(Refusal::NeedsPlan.opens_choice());
        assert!(!Refusal::NoFormedPlan.opens_choice());
        assert_eq!(Refusal::NoFormedPlan.label(), "Nenhuma Planta formada");
    }

    #[test]
    fn the_royal_copy_is_rare_and_needs_an_active_decree() {
        let b = balance();
        let copy = CardId::RoyalCopy;
        assert_eq!(copy.def().rarity, Rarity::Rare);
        assert_eq!(card_price(copy, Landing::Fresh, &b), 60);
        let board = Board::starting();
        let collection = CardCollection::default();
        let without = kingdom(&board, &collection);
        assert!(!dealable_cards(&without).contains(&copy));
        assert_eq!(
            validate_play(copy, None, 100, &without, &b),
            Err(Refusal::NoActiveDecree)
        );
        let decrees = Decrees::with(&[decrees::Decree::Fury]);
        let with = Kingdom {
            decrees: &decrees,
            ..without
        };
        assert!(dealable_cards(&with).contains(&copy));
        assert_eq!(
            validate_play(copy, None, 100, &with, &b),
            Err(Refusal::NeedsDecree)
        );
        assert!(Refusal::NeedsDecree.opens_choice());
        assert!(!Refusal::NoActiveDecree.opens_choice());
    }

    #[test]
    fn the_cards_that_grow_are_rare_and_cost_as_much_as_the_ones_that_multiply() {
        let b = balance();
        for card in [CardId::Arena, CardId::WarChronicle, CardId::RoyalBank] {
            assert_eq!(card.def().rarity, Rarity::Rare);
            assert_eq!(card_price(card, Landing::Fresh, &b), 60);
        }
        assert_eq!(CardId::Arena.upgrade(), Some(UpgradeKind::Arena));
        assert_eq!(CardId::WarChronicle.def().card_type(), CardType::Decree);
        assert_eq!(CardId::RoyalBank.def().card_type(), CardType::Decree);
    }

    #[test]
    fn a_legendary_costs_more_than_any_rare_card() {
        let b = balance();
        let priciest_rare = catalog()
            .iter()
            .filter(|d| d.rarity == Rarity::Rare)
            .map(|d| card_price(d.id, Landing::Fresh, &b))
            .max()
            .unwrap();
        for fusion in Fusion::ALL {
            assert!(
                card_price(fusion.card(), Landing::Fresh, &b) > priciest_rare,
                "{fusion:?}"
            );
        }
    }

    #[test]
    fn legendaries_never_come_from_the_rarity_roll() {
        let mut board = Board::starting();
        board.place_upgrade(Lot::new(0, 0), UpgradeKind::Graveyard);
        let generous = CardBalance {
            offer_rarity: RarityWeights {
                common: 0.0,
                uncommon: 0.0,
                rare: 1.0,
            },
            ..balance()
        };
        let hands = many_hands(&board, &generous);
        for fusion in Fusion::ALL {
            assert_eq!(appearances(&hands, fusion.card()), 0, "{fusion:?}");
        }
        let mut pity = PityCounter::new(&generous);
        pity.points = 7.0;
        pity.record(Rarity::Legendary, &generous);
        assert_eq!(pity.points, 7.0);
    }

    #[test]
    fn repeated_power_adds_uses_instead_of_slot() {
        let mut collection = CardCollection::default();
        let slots = balance().max_power_slots;
        assert_eq!(
            collection.take_power(CardId::ArrowRain, slots),
            PowerOutcome::Added { slot: 0 }
        );
        assert_eq!(
            collection.take_power(CardId::ArrowRain, slots),
            PowerOutcome::MoreUses {
                slot: 0,
                uses_per_round: 2
            }
        );
        assert_eq!(collection.powers().len(), 1);
        assert_eq!(
            collection.take_power(CardId::GoldChest, slots),
            PowerOutcome::NotAPower
        );
    }

    #[test]
    fn power_needs_a_free_slot() {
        let mut collection = powers(&[
            CardId::ArrowRain,
            CardId::WarCry,
            CardId::Wildfire,
            CardId::DivineHeal,
        ]);
        let slots = balance().max_power_slots;
        assert!(!collection.can_take_power(CardId::Explosion, slots));
        assert!(collection.can_take_power(CardId::WarCry, slots));
        let before = collection.clone();
        assert_eq!(
            collection.take_power(CardId::Explosion, slots),
            PowerOutcome::SlotsFull
        );
        assert_eq!(collection, before);
    }

    #[test]
    fn replacing_a_power_discards_the_old_one() {
        let mut collection = powers(&[CardId::ArrowRain, CardId::WarCry]);
        assert_eq!(
            collection.replace_power(1, CardId::Explosion),
            Some(CardId::WarCry)
        );
        assert_eq!(collection.power_slot_of(CardId::Explosion), Some(1));
        assert_eq!(collection.replace_power(3, CardId::Wildfire), None);
        assert_eq!(collection.replace_power(0, CardId::GoldChest), None);
    }

    #[test]
    fn building_needs_gold_and_a_free_lot_on_the_board() {
        let b = balance();
        let board = Board::starting();
        let collection = CardCollection::default();
        let kingdom = kingdom(&board, &collection);
        let price = card_price(CardId::Archery, Landing::Fresh, &b);
        let free = Some(Lot::new(0, 0));
        assert_eq!(
            validate_play(CardId::Archery, free, price, &kingdom, &b),
            Ok(())
        );
        assert_eq!(
            validate_play(CardId::Archery, free, price - 1, &kingdom, &b),
            Err(Refusal::NotEnoughGold)
        );
        assert_eq!(
            validate_play(CardId::Archery, None, price, &kingdom, &b),
            Err(Refusal::NeedsLot)
        );
        assert_eq!(
            validate_play(CardId::Archery, Some(board.center()), price, &kingdom, &b),
            Err(Refusal::LotOccupied)
        );
        assert_eq!(
            validate_play(CardId::Archery, Some(Lot::new(3, 0)), price, &kingdom, &b),
            Err(Refusal::OutsideBoard)
        );
    }

    #[test]
    fn upgrades_need_a_free_lot_and_a_troop_building_to_help() {
        let b = balance();
        let collection = CardCollection::default();
        let board = Board::starting();
        let free = Some(Lot::new(0, 0));
        let ready = kingdom(&board, &collection);
        assert_eq!(validate_play(CardId::Forge, free, 1000, &ready, &b), Ok(()));
        assert_eq!(
            validate_play(CardId::Forge, Some(board.center()), 1000, &ready, &b),
            Err(Refusal::LotOccupied)
        );
        assert_eq!(
            validate_play(CardId::Forge, None, 1000, &ready, &b),
            Err(Refusal::NeedsLot)
        );
        let empty = Board::new(UVec2::new(3, 3));
        assert_eq!(
            validate_play(CardId::Forge, free, 1000, &kingdom(&empty, &collection), &b),
            Err(Refusal::NothingToUpgrade)
        );
        let full = full_board(UVec2::new(3, 3));
        assert_eq!(
            validate_play(CardId::Forge, free, 1000, &kingdom(&full, &collection), &b),
            Err(Refusal::NoFreeLot)
        );
        let hands = many_hands(&empty, &b);
        assert_eq!(appearances(&hands, CardId::Graveyard), 0);
    }

    #[test]
    fn same_building_on_top_levels_up_until_the_cap() {
        let b = balance();
        let mut board = Board::starting();
        let center = board.center();
        let collection = CardCollection::default();
        let play = |card, board: &Board| {
            validate_play(card, Some(center), 1000, &kingdom(board, &collection), &b)
        };
        assert_eq!(play(CardId::Barracks, &board), Ok(()));
        assert_eq!(play(CardId::Archery, &board), Err(Refusal::LotOccupied));
        board.place(
            center,
            Construction::at_level(ConstructionKind::Barracks, MAX_CARD_LEVEL),
        );
        assert_eq!(play(CardId::Barracks, &board), Err(Refusal::MaxLevel));
    }

    #[test]
    fn a_full_board_still_takes_cards_that_level_up_its_buildings() {
        let b = balance();
        let mut board = full_board(MAX_SIZE);
        let collection = CardCollection::default();
        let corner = Lot::new(0, 0);
        assert_eq!(
            validate_play(
                CardId::Barracks,
                Some(corner),
                1000,
                &kingdom(&board, &collection),
                &b
            ),
            Ok(())
        );
        let lots: Vec<Lot> = board.lots().collect();
        for lot in lots {
            board.place(
                lot,
                Construction::at_level(ConstructionKind::Barracks, MAX_CARD_LEVEL),
            );
        }
        assert_eq!(
            validate_play(
                CardId::Barracks,
                Some(corner),
                1000,
                &kingdom(&board, &collection),
                &b
            ),
            Err(Refusal::NoFreeLot)
        );
    }

    #[test]
    fn cards_without_lot_ignore_the_lot() {
        let b = balance();
        let board = Board::starting();
        let collection = CardCollection::default();
        let kingdom = kingdom(&board, &collection);
        for card in [CardId::Expand, CardId::GoldChest, CardId::WarCry] {
            assert_eq!(validate_play(card, None, 1000, &kingdom, &b), Ok(()));
            assert_eq!(
                validate_play(card, Some(board.center()), 1000, &kingdom, &b),
                Ok(())
            );
        }
    }

    #[test]
    fn invalid_cards_are_refused_with_a_reason() {
        let b = balance();
        let biggest = full_board(MAX_SIZE);
        let full_powers = powers(&[
            CardId::ArrowRain,
            CardId::WarCry,
            CardId::Wildfire,
            CardId::DivineHeal,
        ]);
        let healthy = Kingdom {
            board: &biggest,
            collection: &full_powers,
            decrees: &NO_DECREES,
            castle_wounded: false,
            rules: RunRules::STANDARD,
            dawn: SecondDawn::default(),
        };
        let cases = [
            (CardId::Expand, Refusal::BoardAtMaxSize),
            (CardId::Tower, Refusal::NoFreeLot),
            (CardId::Explosion, Refusal::PowerSlotsFull),
            (CardId::CastleRepair, Refusal::CastleUnhurt),
        ];
        for (card, reason) in cases {
            assert_eq!(
                validate_play(card, Some(Lot::new(0, 0)), 1000, &healthy, &b),
                Err(reason),
                "{card:?}"
            );
            assert!(!Refusal::label(reason).is_empty());
        }
        assert_eq!(
            validate_play(CardId::GoldChest, None, 1000, &healthy, &b),
            Ok(())
        );
    }

    #[test]
    fn a_fifth_power_is_still_dealt_and_asks_for_a_discard() {
        let b = balance();
        let full = powers(&[
            CardId::ArrowRain,
            CardId::WarCry,
            CardId::Wildfire,
            CardId::DivineHeal,
        ]);
        let board = Board::starting();
        let realm = kingdom(&board, &full);
        assert!(dealable_cards(&realm).contains(&CardId::Explosion));
        assert!(needs_discard(CardId::Explosion, &full, &b));
        assert!(!needs_discard(CardId::WarCry, &full, &b));
        assert!(!needs_discard(CardId::Explosion, &powers(&[]), &b));
        assert_eq!(
            validate_replacement(
                CardId::Explosion.into(),
                3,
                1000,
                &full,
                RunRules::STANDARD,
                &b
            ),
            Ok(())
        );
        assert_eq!(
            validate_replacement(
                CardId::Explosion.into(),
                0,
                0,
                &full,
                RunRules::STANDARD,
                &b
            ),
            Err(Refusal::NotEnoughGold)
        );
        assert!(
            validate_replacement(
                CardId::Explosion.into(),
                4,
                1000,
                &full,
                RunRules::STANDARD,
                &b
            )
            .is_err()
        );
        assert!(
            validate_replacement(
                CardId::WarCry.into(),
                0,
                1000,
                &full,
                RunRules::STANDARD,
                &b
            )
            .is_err()
        );
        assert!(
            validate_replacement(CardId::Tower.into(), 0, 1000, &full, RunRules::STANDARD, &b)
                .is_err()
        );
    }

    #[test]
    fn pity_counter_grows_with_commons_and_resets_on_rare() {
        let b = balance();
        let mut pity = PityCounter::new(&b);
        assert_eq!(pity.points, -5.0);
        pity.record(Rarity::Common, &b);
        assert_eq!(pity.points, -4.0);
        pity.record(Rarity::Uncommon, &b);
        assert_eq!(pity.points, -4.0);
        for _ in 0..100 {
            pity.record(Rarity::Common, &b);
        }
        assert_eq!(pity.points, 25.0);
        pity.record(Rarity::Rare, &b);
        assert_eq!(pity.points, -5.0);
    }

    #[test]
    fn pity_shifts_chance_from_common_to_rare() {
        let b = balance();
        assert_eq!(
            rarity_weights(&b, -5.0),
            RarityWeights {
                common: 70.0,
                uncommon: 30.0,
                rare: 0.0
            }
        );
    }

    #[test]
    fn hand_rarity_follows_the_balance() {
        let hands = many_hands(&Board::starting(), &no_pity());
        assert!((rarity_share(&hands, Rarity::Common) - 0.65).abs() < 0.015);
        assert!((rarity_share(&hands, Rarity::Uncommon) - 0.30).abs() < 0.015);
        assert!((rarity_share(&hands, Rarity::Rare) - 0.05).abs() < 0.01);
    }

    #[test]
    fn pity_counter_raises_rare_frequency() {
        let board = Board::starting();
        let without = many_hands(&board, &no_pity());
        let with = many_hands(&board, &balance());
        assert!(rarity_share(&with, Rarity::Rare) > rarity_share(&without, Rarity::Rare) + 0.01);
    }

    #[test]
    fn hand_has_three_distinct_cards() {
        let board = Board::starting();
        for seed in 0..500 {
            let hand = hand_with_seed(seed, &board);
            assert_eq!(hand.len(), HAND_SIZE);
            assert_ne!(hand[0], hand[1]);
            assert_ne!(hand[0], hand[2]);
            assert_ne!(hand[1], hand[2]);
        }
    }

    #[test]
    fn same_seed_deals_the_same_hand() {
        let board = Board::starting();
        assert_eq!(hand_with_seed(77, &board), hand_with_seed(77, &board));
        let differs =
            (0..20).any(|seed| hand_with_seed(seed, &board) != hand_with_seed(seed + 100, &board));
        assert!(differs);
    }

    #[test]
    fn hand_never_holds_invalid_cards() {
        let mut biggest = full_board(MAX_SIZE);
        let lots: Vec<Lot> = biggest.lots().collect();
        for lot in lots {
            biggest.place(
                lot,
                Construction::at_level(ConstructionKind::Barracks, MAX_CARD_LEVEL),
            );
        }
        let hands = many_hands(&biggest, &balance());
        for card in [CardId::Expand, CardId::Barracks, CardId::Market] {
            assert_eq!(appearances(&hands, card), 0, "{card:?}");
        }
        let roomy = Board::starting();
        let hands = many_hands(&roomy, &balance());
        assert!(appearances(&hands, CardId::Expand) > 0);
    }

    #[test]
    fn buildings_already_on_the_board_come_more_often() {
        let b = no_pity();
        assert_eq!(
            synergy_weight(CardId::Barracks, &Board::starting(), &b),
            2.0
        );
        assert_eq!(synergy_weight(CardId::Archery, &Board::starting(), &b), 1.0);
        let mut maxed = Board::starting();
        maxed.place(
            maxed.center(),
            Construction::at_level(ConstructionKind::Barracks, MAX_CARD_LEVEL),
        );
        assert_eq!(synergy_weight(CardId::Barracks, &maxed, &b), 1.0);
        let boosted = appearances(&many_hands(&Board::starting(), &b), CardId::Barracks);
        let mut archery_only = Board::new(UVec2::new(3, 3));
        archery_only.place(
            archery_only.center(),
            Construction::new(ConstructionKind::Archery),
        );
        let plain = appearances(&many_hands(&archery_only, &b), CardId::Barracks);
        assert!(boosted as f32 > plain as f32 * 1.3, "{boosted} vs {plain}");
    }

    fn graveyard_board() -> Board {
        let mut board = Board::starting();
        board.place_upgrade(Lot::new(0, 0), UpgradeKind::Graveyard);
        board
    }

    const DEATH_CARDS: [CardId; 4] = [
        CardId::BloodPact,
        CardId::ExplosiveDeath,
        CardId::Martyrs,
        CardId::Graveyard,
    ];

    #[test]
    fn a_graveyard_on_the_board_brings_death_cards_more_often() {
        let b = no_pity();
        let plain = many_hands(&Board::starting(), &b);
        let deadly = many_hands(&graveyard_board(), &b);
        for card in DEATH_CARDS {
            let (before, after) = (appearances(&plain, card), appearances(&deadly, card));
            assert!(
                after as f32 > before as f32 * 1.3,
                "{card:?}: {before} → {after}"
            );
        }
    }

    #[test]
    fn an_owned_archetype_leaves_the_rarities_and_the_unmarked_cards_alone() {
        let b = no_pity();
        let plain = many_hands(&Board::starting(), &b);
        let deadly = many_hands(&graveyard_board(), &b);
        for rarity in [Rarity::Common, Rarity::Uncommon, Rarity::Rare] {
            let shift = rarity_share(&deadly, rarity) - rarity_share(&plain, rarity);
            assert!(shift.abs() < 0.01, "{rarity:?}: {shift}");
        }
        for card in [CardId::Lancery, CardId::ArrowRain, CardId::Fury] {
            let (before, after) = (appearances(&plain, card), appearances(&deadly, card));
            let ratio = after as f32 / before as f32;
            assert!((ratio - 1.0).abs() < 0.08, "{card:?}: {before} → {after}");
        }
        let unmarked = |hands: &[Vec<CardId>]| {
            appearances(hands, CardId::Wildfire) as f32 / appearances(hands, CardId::House) as f32
        };
        assert!((unmarked(&deadly) - unmarked(&plain)).abs() < 0.1);
    }

    #[test]
    fn an_active_decree_or_a_power_in_a_slot_weighs_the_hand_too() {
        let b = no_pity();
        let board = Board::starting();
        let none = CardCollection::default();
        let plain = many_hands(&board, &b);
        let usury = Decrees::with(&[decrees::Decree::Usury]);
        let lender = Kingdom {
            decrees: &usury,
            ..kingdom(&board, &none)
        };
        let golden = many_hands_of(&lender, &b);
        let market = |hands: &[Vec<CardId>]| appearances(hands, CardId::Market) as f32;
        assert!(market(&golden) > market(&plain) * 1.3);
        let healer = powers(&[CardId::DivineHeal]);
        let blessed = many_hands_of(&kingdom(&board, &healer), &b);
        let altar = |hands: &[Vec<CardId>]| appearances(hands, CardId::Altar) as f32;
        assert!(altar(&blessed) > altar(&plain) * 1.3);
    }

    #[test]
    fn the_archetype_weight_multiplies_with_the_level_up_weight() {
        let b = no_pity();
        let mut board = Board::new(UVec2::new(3, 3));
        board.place(
            board.center(),
            Construction::new(ConstructionKind::Monastery),
        );
        let collection = CardCollection::default();
        let realm = kingdom(&board, &collection);
        let owned = realm.archetypes();
        assert_eq!(card_weight(CardId::Monastery, &board, owned, &b), 4.0);
        assert_eq!(card_weight(CardId::Altar, &board, owned, &b), 2.0);
        assert_eq!(card_weight(CardId::House, &board, owned, &b), 1.0);
        let hands = many_hands(&board, &b);
        let monastery = appearances(&hands, CardId::Monastery) as f32;
        let altar = appearances(&hands, CardId::Altar) as f32;
        assert!(monastery > altar * 1.5, "{monastery} vs {altar}");
    }

    #[test]
    fn deal_updates_the_pity_counter() {
        let commons_only = CardBalance {
            offer_rarity: RarityWeights {
                common: 1.0,
                uncommon: 0.0,
                rare: 0.0,
            },
            ..balance()
        };
        let board = Board::starting();
        let collection = CardCollection::default();
        let mut rng = GameRng::seeded(1);
        let mut pity = PityCounter { points: -100.0 };
        deal_hand(
            &mut rng,
            &kingdom(&board, &collection),
            &mut pity,
            regular(),
            &commons_only,
        );
        assert_eq!(pity.points, -97.0);
    }

    #[test]
    fn reroll_price_grows_within_a_round() {
        let b = balance();
        let prices: Vec<u32> = (0..4).map(|n| reroll_price(n, &b)).collect();
        assert_eq!(prices[0], b.reroll_base_price);
        assert!(prices.windows(2).all(|pair| pair[1] > pair[0]));
        assert_eq!(prices[2], b.reroll_base_price + 2 * b.reroll_price_step);
    }
}
