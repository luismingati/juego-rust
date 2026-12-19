use std::collections::{BTreeMap, BTreeSet};

use bevy::prelude::{App, Plugin};

use crate::cards::catalog::CATALOG;
use crate::core::balance::{CardBalance, RarityWeights};
use crate::core::rng::GameRng;

pub mod catalog;
pub mod effects;
pub mod modifiers;
pub mod offer;
pub mod powers;

pub struct CardsPlugin;

impl Plugin for CardsPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            effects::CardEffectsPlugin,
            offer::CardOfferPlugin,
            modifiers::ModifiersPlugin,
            powers::PowersPlugin,
        ));
    }
}

pub struct CardsViewPlugin;

impl Plugin for CardsViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(modifiers::ModifiersViewPlugin);
    }
}

pub const OFFER_SIZE: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum CardId {
    Lancers,
    Archery,
    Monastery,
    SharpAxes,
    ReinforcedPickaxes,
    Herding,
    Taxes,
    WideHouses,
    Backpacks,
    Rations,
    Fencing,
    IronArrows,
    Blessing,
    Boots,
    Recruitment,
    Shields,
    LongSpears,
    Longbow,
    Veterans,
    Pilgrims,
    Masonry,
    Carpenters,
    Watchtowers,
    FireArrows,
    Plunder,
    ArrowRain,
    WarCry,
    Harvest,
    DivineHeal,
    Wildfire,
    Explosion,
    CastleRepair,
    WoodShipment,
    GoldChest,
    Feast,
    NewSettlers,
    Restoration,
}

impl CardId {
    pub const COUNT: usize = 37;

    pub fn def(self) -> &'static CardDef {
        card_def(self)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CardType {
    Upgrade,
    Unlock,
    Power,
    Boon,
}

impl CardType {
    pub const ALL: [CardType; 4] = [Self::Upgrade, Self::Unlock, Self::Power, Self::Boon];

    pub fn label(self) -> &'static str {
        match self {
            Self::Upgrade => "Melhoria",
            Self::Unlock => "Desbloqueio",
            Self::Power => "Poder",
            Self::Boon => "Dádiva",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Rarity {
    Common,
    Uncommon,
    Rare,
}

impl Rarity {
    pub fn label(self) -> &'static str {
        match self {
            Self::Common => "Comum",
            Self::Uncommon => "Incomum",
            Self::Rare => "Rara",
        }
    }

    fn fallback_order(self) -> [Rarity; 3] {
        match self {
            Self::Common => [Self::Common, Self::Uncommon, Self::Rare],
            Self::Uncommon => [Self::Uncommon, Self::Common, Self::Rare],
            Self::Rare => [Self::Rare, Self::Uncommon, Self::Common],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SynergyTag {
    Pawn,
    Warrior,
    Lancer,
    Archer,
    Monk,
    House,
    Barracks,
    Tower,
    Archery,
    Monastery,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TagSet(u16);

impl TagSet {
    pub fn of(tags: &[SynergyTag]) -> Self {
        tags.iter().fold(Self::default(), |set, tag| set.with(*tag))
    }

    pub fn with(self, tag: SynergyTag) -> Self {
        Self(self.0 | Self::bit(tag))
    }

    pub fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    pub fn contains(self, tag: SynergyTag) -> bool {
        self.0 & Self::bit(tag) != 0
    }

    pub fn contains_any(self, tags: &[SynergyTag]) -> bool {
        tags.iter().any(|tag| self.contains(*tag))
    }

    fn bit(tag: SynergyTag) -> u16 {
        1 << tag as u16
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

    pub const fn amount_and_secondary(amount: f32, secondary: f32) -> Self {
        Self {
            amount,
            secondary,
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
    pub card_type: CardType,
    pub rarity: Rarity,
    pub name: &'static str,
    pub text: &'static str,
    pub max_stacks: Option<u32>,
    pub prerequisite: Option<CardId>,
    pub tags: &'static [SynergyTag],
    pub values: EffectValues,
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
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PickOutcome {
    UpgradeStacked { count: u32, max: u32 },
    Unlocked,
    PowerAdded { slot: usize },
    PowerUsesIncreased { slot: usize, uses_per_round: u32 },
    BoonGranted,
    PowerSlotsFull,
    Rejected,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardStatus {
    New,
    Owned { count: u32, max: u32 },
    TakesSlot { slot: usize, slots: usize },
    MoreUses { uses_per_round: u32 },
    RequiresDiscard,
    Instant,
}

impl CardStatus {
    pub fn label(self) -> String {
        match self {
            Self::New => "Novo".to_string(),
            Self::Owned { count, max } => format!("Você tem {count} de {max}"),
            Self::TakesSlot { slot, slots } => format!("Ocupa {slot} dos {slots} espaços"),
            Self::MoreUses { uses_per_round } => {
                format!("Você tem: {uses_per_round} uso(s) por rodada")
            }
            Self::RequiresDiscard => "Espaços cheios: descarte um Poder".to_string(),
            Self::Instant => "Efeito imediato".to_string(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CardCollection {
    upgrades: BTreeMap<CardId, u32>,
    unlocks: BTreeSet<CardId>,
    powers: Vec<PowerSlot>,
}

impl CardCollection {
    pub fn upgrade_count(&self, id: CardId) -> u32 {
        self.upgrades.get(&id).copied().unwrap_or(0)
    }

    pub fn has_unlock(&self, id: CardId) -> bool {
        self.unlocks.contains(&id)
    }

    pub fn powers(&self) -> &[PowerSlot] {
        &self.powers
    }

    pub fn power_slot_of(&self, id: CardId) -> Option<usize> {
        self.powers.iter().position(|slot| slot.card == id)
    }

    pub fn owns(&self, id: CardId) -> bool {
        self.upgrade_count(id) > 0 || self.has_unlock(id) || self.power_slot_of(id).is_some()
    }

    pub fn is_maxed(&self, id: CardId) -> bool {
        let def = card_def(id);
        match def.card_type {
            CardType::Upgrade => def
                .max_stacks
                .is_some_and(|max| self.upgrade_count(id) >= max),
            CardType::Unlock => self.has_unlock(id),
            CardType::Power | CardType::Boon => false,
        }
    }

    pub fn apply_pick(&mut self, id: CardId, balance: &CardBalance) -> PickOutcome {
        if self.is_maxed(id) {
            return PickOutcome::Rejected;
        }
        let def = card_def(id);
        match def.card_type {
            CardType::Upgrade => self.stack_upgrade(def),
            CardType::Unlock => {
                self.unlocks.insert(id);
                PickOutcome::Unlocked
            }
            CardType::Power => self.add_power(def, balance.max_power_slots),
            CardType::Boon => PickOutcome::BoonGranted,
        }
    }

    pub fn replace_power(&mut self, slot: usize, id: CardId) -> Option<CardId> {
        let def = card_def(id);
        if def.card_type != CardType::Power || self.power_slot_of(id).is_some() {
            return None;
        }
        let old = self.powers.get_mut(slot)?;
        let discarded = old.card;
        *old = PowerSlot {
            card: id,
            uses_per_round: def.values.uses_per_round,
        };
        Some(discarded)
    }

    pub fn status_of(&self, id: CardId, balance: &CardBalance) -> CardStatus {
        let def = card_def(id);
        match def.card_type {
            CardType::Upgrade => match self.upgrade_count(id) {
                0 => CardStatus::New,
                count => CardStatus::Owned {
                    count,
                    max: def.max_stacks.unwrap_or(count),
                },
            },
            CardType::Unlock => CardStatus::New,
            CardType::Power => self.power_status(id, balance.max_power_slots),
            CardType::Boon => CardStatus::Instant,
        }
    }

    fn power_status(&self, id: CardId, max_slots: usize) -> CardStatus {
        if let Some(slot) = self.power_slot_of(id) {
            return CardStatus::MoreUses {
                uses_per_round: self.powers[slot].uses_per_round,
            };
        }
        if self.powers.len() < max_slots {
            return CardStatus::TakesSlot {
                slot: self.powers.len() + 1,
                slots: max_slots,
            };
        }
        CardStatus::RequiresDiscard
    }

    fn stack_upgrade(&mut self, def: &CardDef) -> PickOutcome {
        let count = self.upgrades.entry(def.id).or_insert(0);
        *count += 1;
        PickOutcome::UpgradeStacked {
            count: *count,
            max: def.max_stacks.unwrap_or(*count),
        }
    }

    fn add_power(&mut self, def: &CardDef, max_slots: usize) -> PickOutcome {
        if let Some(slot) = self.power_slot_of(def.id) {
            let power = &mut self.powers[slot];
            power.uses_per_round += def.values.uses_per_round;
            return PickOutcome::PowerUsesIncreased {
                slot,
                uses_per_round: power.uses_per_round,
            };
        }
        if self.powers.len() >= max_slots {
            return PickOutcome::PowerSlotsFull;
        }
        self.powers.push(PowerSlot {
            card: def.id,
            uses_per_round: def.values.uses_per_round,
        });
        PickOutcome::PowerAdded {
            slot: self.powers.len() - 1,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlayerContext {
    pub present: TagSet,
    pub available: TagSet,
}

impl PlayerContext {
    pub fn new_run() -> Self {
        use SynergyTag::*;
        Self {
            present: TagSet::of(&[Pawn, Warrior]),
            available: TagSet::of(&[Pawn, Warrior, House, Barracks, Tower]),
        }
    }

    pub fn reachable(&self, collection: &CardCollection) -> TagSet {
        use SynergyTag::*;
        let mut tags = self.available.union(self.present);
        if collection.has_unlock(CardId::Lancers) {
            tags = tags.with(Lancer);
        }
        if collection.has_unlock(CardId::Archery) {
            tags = tags.with(Archery).with(Archer);
        }
        if collection.has_unlock(CardId::Monastery) {
            tags = tags.with(Monastery).with(Monk);
        }
        tags
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PityCounter {
    pub points: f32,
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
            Rarity::Uncommon => {}
            Rarity::Rare => self.points = balance.pity_start,
        }
    }
}

pub fn is_offerable(id: CardId, collection: &CardCollection, context: &PlayerContext) -> bool {
    let def = card_def(id);
    let prerequisite_met = def.prerequisite.is_none_or(|req| collection.owns(req));
    let relevant = def.tags.is_empty() || context.reachable(collection).contains_any(def.tags);
    prerequisite_met && relevant && !collection.is_maxed(id)
}

pub fn offerable_cards(collection: &CardCollection, context: &PlayerContext) -> Vec<CardId> {
    catalog()
        .iter()
        .map(|def| def.id)
        .filter(|id| is_offerable(*id, collection, context))
        .collect()
}

pub fn rarity_weights(balance: &CardBalance, after_elite: bool, pity: f32) -> RarityWeights {
    let base = if after_elite {
        balance.elite_offer_rarity
    } else {
        balance.offer_rarity
    };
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

pub fn synergy_weight(def: &CardDef, context: &PlayerContext, balance: &CardBalance) -> f32 {
    if context.present.contains_any(def.tags) {
        balance.synergy_weight
    } else {
        1.0
    }
}

pub fn generate_offer(
    round: u32,
    collection: &CardCollection,
    context: &PlayerContext,
    rng: &mut GameRng,
    pity: &mut PityCounter,
    after_elite: bool,
    balance: &CardBalance,
) -> [CardId; OFFER_SIZE] {
    let pool = offerable_cards(collection, context);
    let variety_round = round <= balance.variety_rounds;
    let mut offer: Vec<CardId> = Vec::with_capacity(OFFER_SIZE);
    for variety_type in VARIETY_SLOTS {
        let rarity = roll_rarity(rarity_weights(balance, after_elite, pity.points), rng);
        let allowed = |card_type: CardType| {
            if variety_round {
                card_type == variety_type
            } else {
                type_count(&offer, card_type) < balance.max_cards_per_type
            }
        };
        let card = pick_card(&pool, &offer, allowed, rarity, context, rng, balance)
            .or_else(|| {
                pick_card(
                    &boons(),
                    &offer,
                    |t| t == CardType::Boon,
                    rarity,
                    context,
                    rng,
                    balance,
                )
            })
            .expect("six boons always fill a three-card offer");
        pity.record(card_def(card).rarity, balance);
        offer.push(card);
    }
    [offer[0], offer[1], offer[2]]
}

const VARIETY_SLOTS: [CardType; OFFER_SIZE] =
    [CardType::Upgrade, CardType::Unlock, CardType::Power];

fn boons() -> Vec<CardId> {
    catalog()
        .iter()
        .filter(|def| def.card_type == CardType::Boon)
        .map(|def| def.id)
        .collect()
}

fn type_count(offer: &[CardId], card_type: CardType) -> usize {
    offer
        .iter()
        .filter(|id| card_def(**id).card_type == card_type)
        .count()
}

fn pick_card(
    pool: &[CardId],
    offer: &[CardId],
    allowed: impl Fn(CardType) -> bool,
    rarity: Rarity,
    context: &PlayerContext,
    rng: &mut GameRng,
    balance: &CardBalance,
) -> Option<CardId> {
    rarity.fallback_order().into_iter().find_map(|tier| {
        let candidates: Vec<&CardDef> = pool
            .iter()
            .map(|id| card_def(*id))
            .filter(|def| def.rarity == tier && allowed(def.card_type) && !offer.contains(&def.id))
            .collect();
        let weights: Vec<f32> = candidates
            .iter()
            .map(|def| synergy_weight(def, context, balance))
            .collect();
        rng.weighted_index(&weights).map(|i| candidates[i].id)
    })
}

pub fn reroll_price(
    paid_rerolls_this_choice: u32,
    free_reroll_used: bool,
    balance: &CardBalance,
) -> u32 {
    if !free_reroll_used {
        return 0;
    }
    balance.reroll_base_price + balance.reroll_price_step * paid_rerolls_this_choice
}

pub fn skip_reward(balance: &CardBalance) -> u32 {
    balance.skip_gold
}

#[cfg(test)]
mod tests {
    use super::*;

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

    fn everything() -> PlayerContext {
        use SynergyTag::*;
        let all = TagSet::of(&[
            Pawn, Warrior, Lancer, Archer, Monk, House, Barracks, Tower, Archery, Monastery,
        ]);
        PlayerContext {
            present: all,
            available: all,
        }
    }

    fn offer_with_seed(
        seed: u64,
        round: u32,
        collection: &CardCollection,
        context: &PlayerContext,
    ) -> [CardId; OFFER_SIZE] {
        let b = balance();
        let mut rng = GameRng::seeded(seed);
        let mut pity = PityCounter::new(&b);
        generate_offer(round, collection, context, &mut rng, &mut pity, false, &b)
    }

    fn many_offers(
        round: u32,
        collection: &CardCollection,
        context: &PlayerContext,
        after_elite: bool,
        b: &CardBalance,
    ) -> Vec<[CardId; OFFER_SIZE]> {
        let mut rng = GameRng::seeded(42);
        let mut pity = PityCounter::new(b);
        (0..SAMPLES)
            .map(|_| {
                generate_offer(
                    round,
                    collection,
                    context,
                    &mut rng,
                    &mut pity,
                    after_elite,
                    b,
                )
            })
            .collect()
    }

    fn rarity_share(offers: &[[CardId; OFFER_SIZE]], rarity: Rarity) -> f32 {
        let hits = offers
            .iter()
            .flatten()
            .filter(|id| card_def(**id).rarity == rarity)
            .count();
        hits as f32 / (offers.len() * OFFER_SIZE) as f32
    }

    fn appearances(offers: &[[CardId; OFFER_SIZE]], id: CardId) -> usize {
        offers.iter().filter(|offer| offer.contains(&id)).count()
    }

    fn collection_with(picks: &[CardId]) -> CardCollection {
        let b = balance();
        let mut collection = CardCollection::default();
        for id in picks {
            collection.apply_pick(*id, &b);
        }
        collection
    }

    fn assert_distinct(offer: &[CardId; OFFER_SIZE]) {
        assert_ne!(offer[0], offer[1]);
        assert_ne!(offer[0], offer[2]);
        assert_ne!(offer[1], offer[2]);
    }

    #[test]
    fn catalog_has_37_cards_in_id_order() {
        assert_eq!(catalog().len(), 37);
        for (index, def) in catalog().iter().enumerate() {
            assert_eq!(def.id as usize, index);
        }
    }

    #[test]
    fn catalog_counts_match_the_gdd() {
        let count = |t| catalog().iter().filter(|d| d.card_type == t).count();
        assert_eq!(count(CardType::Upgrade), 22);
        assert_eq!(count(CardType::Unlock), 3);
        assert_eq!(count(CardType::Power), 6);
        assert_eq!(count(CardType::Boon), 6);
    }

    #[test]
    fn catalog_entries_are_consistent() {
        for def in catalog() {
            assert!(!def.name.is_empty() && !def.text.is_empty());
            match def.card_type {
                CardType::Upgrade => assert!(def.max_stacks.is_some_and(|m| m >= 1)),
                CardType::Unlock => {
                    assert_eq!(def.rarity, Rarity::Common);
                    assert_eq!(def.max_stacks, Some(1));
                }
                CardType::Power => assert!(def.values.uses_per_round >= 1),
                CardType::Boon => assert!(def.values.amount > 0.0),
            }
            if let Some(req) = def.prerequisite {
                assert_ne!(req, def.id);
            }
        }
    }

    #[test]
    fn catalog_matches_gdd_examples() {
        let fencing = card_def(CardId::Fencing);
        assert_eq!(fencing.name, "Esgrima");
        assert_eq!(fencing.max_stacks, Some(3));
        assert_eq!(fencing.values.amount, 0.15);
        let pilgrims = card_def(CardId::Pilgrims);
        assert_eq!(pilgrims.rarity, Rarity::Rare);
        assert_eq!(pilgrims.prerequisite, Some(CardId::Blessing));
        assert_eq!(
            card_def(CardId::FireArrows).prerequisite,
            Some(CardId::Watchtowers)
        );
        assert_eq!(card_def(CardId::Explosion).card_type, CardType::Power);
        assert_eq!(card_def(CardId::Restoration).rarity, Rarity::Rare);
    }

    #[test]
    fn upgrades_stack_up_to_their_max() {
        let b = balance();
        let mut collection = CardCollection::default();
        for expected in 1..=3 {
            assert_eq!(
                collection.apply_pick(CardId::Fencing, &b),
                PickOutcome::UpgradeStacked {
                    count: expected,
                    max: 3
                }
            );
        }
        assert_eq!(
            collection.apply_pick(CardId::Fencing, &b),
            PickOutcome::Rejected
        );
        assert_eq!(collection.upgrade_count(CardId::Fencing), 3);
        assert!(collection.is_maxed(CardId::Fencing));
    }

    #[test]
    fn unlock_is_marked_once() {
        let b = balance();
        let mut collection = CardCollection::default();
        assert_eq!(
            collection.apply_pick(CardId::Archery, &b),
            PickOutcome::Unlocked
        );
        assert!(collection.has_unlock(CardId::Archery));
        assert_eq!(
            collection.apply_pick(CardId::Archery, &b),
            PickOutcome::Rejected
        );
    }

    #[test]
    fn boon_changes_nothing_in_the_collection() {
        let b = balance();
        let mut collection = CardCollection::default();
        assert_eq!(
            collection.apply_pick(CardId::GoldChest, &b),
            PickOutcome::BoonGranted
        );
        assert_eq!(collection, CardCollection::default());
    }

    #[test]
    fn repeated_power_adds_uses_instead_of_slot() {
        let b = balance();
        let mut collection = CardCollection::default();
        assert_eq!(
            collection.apply_pick(CardId::ArrowRain, &b),
            PickOutcome::PowerAdded { slot: 0 }
        );
        assert_eq!(
            collection.apply_pick(CardId::ArrowRain, &b),
            PickOutcome::PowerUsesIncreased {
                slot: 0,
                uses_per_round: 2
            }
        );
        assert_eq!(collection.powers().len(), 1);
    }

    #[test]
    fn fifth_power_requires_discard() {
        let b = balance();
        let mut collection = collection_with(&[
            CardId::ArrowRain,
            CardId::WarCry,
            CardId::Harvest,
            CardId::DivineHeal,
        ]);
        let before = collection.clone();
        assert_eq!(
            collection.apply_pick(CardId::Explosion, &b),
            PickOutcome::PowerSlotsFull
        );
        assert_eq!(collection, before);
        assert_eq!(
            collection.status_of(CardId::Explosion, &b),
            CardStatus::RequiresDiscard
        );
        assert_eq!(
            collection.apply_pick(CardId::WarCry, &b),
            PickOutcome::PowerUsesIncreased {
                slot: 1,
                uses_per_round: 2
            }
        );
    }

    #[test]
    fn replacing_a_power_discards_the_old_one() {
        let mut collection = collection_with(&[
            CardId::ArrowRain,
            CardId::WarCry,
            CardId::Harvest,
            CardId::DivineHeal,
        ]);
        assert_eq!(
            collection.replace_power(1, CardId::Explosion),
            Some(CardId::WarCry)
        );
        assert_eq!(collection.power_slot_of(CardId::Explosion), Some(1));
        assert_eq!(collection.power_slot_of(CardId::WarCry), None);
        assert_eq!(collection.powers()[1].uses_per_round, 1);
    }

    #[test]
    fn replacing_rejects_invalid_targets() {
        let mut collection = collection_with(&[CardId::ArrowRain]);
        assert_eq!(collection.replace_power(3, CardId::Explosion), None);
        assert_eq!(collection.replace_power(0, CardId::Fencing), None);
        assert_eq!(collection.replace_power(0, CardId::ArrowRain), None);
    }

    #[test]
    fn status_labels_describe_the_collection() {
        let b = balance();
        let collection = collection_with(&[CardId::Fencing, CardId::ArrowRain]);
        assert_eq!(
            collection.status_of(CardId::Fencing, &b).label(),
            "Você tem 1 de 3"
        );
        assert_eq!(collection.status_of(CardId::Boots, &b).label(), "Novo");
        assert_eq!(collection.status_of(CardId::Archery, &b).label(), "Novo");
        assert_eq!(
            collection.status_of(CardId::WarCry, &b).label(),
            "Ocupa 2 dos 4 espaços"
        );
        assert_eq!(
            collection.status_of(CardId::ArrowRain, &b),
            CardStatus::MoreUses { uses_per_round: 1 }
        );
        assert_eq!(collection.status_of(CardId::Feast, &b), CardStatus::Instant);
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
            rarity_weights(&b, false, -5.0),
            RarityWeights {
                common: 70.0,
                uncommon: 30.0,
                rare: 0.0
            }
        );
        assert_eq!(
            rarity_weights(&b, false, 25.0),
            RarityWeights {
                common: 40.0,
                uncommon: 30.0,
                rare: 30.0
            }
        );
        assert_eq!(rarity_weights(&b, true, 0.0), b.elite_offer_rarity);
    }

    #[test]
    fn rarity_distribution_follows_65_30_5() {
        let offers = many_offers(
            10,
            &CardCollection::default(),
            &everything(),
            false,
            &no_pity(),
        );
        assert!((rarity_share(&offers, Rarity::Common) - 0.65).abs() < 0.015);
        assert!((rarity_share(&offers, Rarity::Uncommon) - 0.30).abs() < 0.015);
        assert!((rarity_share(&offers, Rarity::Rare) - 0.05).abs() < 0.01);
    }

    #[test]
    fn rarity_distribution_after_elite_follows_50_40_10() {
        let offers = many_offers(
            10,
            &CardCollection::default(),
            &everything(),
            true,
            &no_pity(),
        );
        assert!((rarity_share(&offers, Rarity::Common) - 0.50).abs() < 0.015);
        assert!((rarity_share(&offers, Rarity::Uncommon) - 0.40).abs() < 0.015);
        assert!((rarity_share(&offers, Rarity::Rare) - 0.10).abs() < 0.01);
    }

    #[test]
    fn pity_counter_raises_rare_frequency() {
        let without = many_offers(
            10,
            &CardCollection::default(),
            &everything(),
            false,
            &no_pity(),
        );
        let with = many_offers(
            10,
            &CardCollection::default(),
            &everything(),
            false,
            &balance(),
        );
        assert!(rarity_share(&with, Rarity::Rare) > rarity_share(&without, Rarity::Rare) + 0.01);
    }

    #[test]
    fn offer_updates_the_pity_counter() {
        let commons_only = CardBalance {
            offer_rarity: RarityWeights {
                common: 1.0,
                uncommon: 0.0,
                rare: 0.0,
            },
            ..balance()
        };
        let mut rng = GameRng::seeded(1);
        let mut pity = PityCounter { points: -100.0 };
        let collection = CardCollection::default();
        generate_offer(
            10,
            &collection,
            &everything(),
            &mut rng,
            &mut pity,
            false,
            &commons_only,
        );
        assert_eq!(pity.points, -97.0);
        let rares_only = CardBalance {
            offer_rarity: RarityWeights {
                common: 0.0,
                uncommon: 0.0,
                rare: 1.0,
            },
            ..balance()
        };
        pity.points = 20.0;
        generate_offer(
            10,
            &collection,
            &everything(),
            &mut rng,
            &mut pity,
            false,
            &rares_only,
        );
        assert!(pity.points < 0.0);
    }

    #[test]
    fn early_rounds_offer_one_upgrade_one_unlock_one_power() {
        let collection = CardCollection::default();
        let context = PlayerContext::new_run();
        for round in 1..=3 {
            for seed in 0..300 {
                let offer = offer_with_seed(seed, round, &collection, &context);
                let types: Vec<CardType> = offer.iter().map(|id| card_def(*id).card_type).collect();
                assert_eq!(types, VARIETY_SLOTS.to_vec());
            }
        }
    }

    #[test]
    fn early_rounds_fill_missing_unlock_with_boon() {
        let collection = collection_with(&[CardId::Lancers, CardId::Archery, CardId::Monastery]);
        for seed in 0..200 {
            let offer = offer_with_seed(seed, 2, &collection, &PlayerContext::new_run());
            assert_eq!(card_def(offer[0]).card_type, CardType::Upgrade);
            assert_eq!(card_def(offer[1]).card_type, CardType::Boon);
            assert_eq!(card_def(offer[2]).card_type, CardType::Power);
        }
    }

    #[test]
    fn later_rounds_have_at_most_two_cards_of_a_type() {
        let offers = many_offers(
            8,
            &CardCollection::default(),
            &everything(),
            false,
            &balance(),
        );
        for offer in &offers {
            assert_distinct(offer);
            for card_type in CardType::ALL {
                assert!(type_count(offer, card_type) <= 2);
            }
        }
        let mixed = offers
            .iter()
            .any(|offer| type_count(offer, CardType::Upgrade) == 2);
        assert!(mixed);
    }

    #[test]
    fn offers_never_repeat_a_card() {
        let collection = CardCollection::default();
        for round in [1, 4, 12] {
            for seed in 0..500 {
                assert_distinct(&offer_with_seed(seed, round, &collection, &everything()));
            }
        }
    }

    #[test]
    fn obtained_unlock_is_never_offered() {
        let collection = collection_with(&[CardId::Archery]);
        assert!(!is_offerable(
            CardId::Archery,
            &collection,
            &PlayerContext::new_run()
        ));
        let offers = many_offers(2, &collection, &PlayerContext::new_run(), false, &balance());
        assert_eq!(appearances(&offers, CardId::Archery), 0);
        assert!(appearances(&offers, CardId::Lancers) > 0);
    }

    #[test]
    fn maxed_upgrade_is_never_offered() {
        let collection = collection_with(&[CardId::Rations]);
        assert!(!is_offerable(CardId::Rations, &collection, &everything()));
        let offers = many_offers(10, &collection, &everything(), false, &balance());
        assert_eq!(appearances(&offers, CardId::Rations), 0);
    }

    #[test]
    fn prerequisite_gates_cards() {
        let context = everything();
        let empty = CardCollection::default();
        assert!(!is_offerable(CardId::Pilgrims, &empty, &context));
        assert!(!is_offerable(CardId::FireArrows, &empty, &context));
        assert!(!is_offerable(CardId::LongSpears, &empty, &context));
        let ready = collection_with(&[
            CardId::Monastery,
            CardId::Blessing,
            CardId::Watchtowers,
            CardId::Lancers,
        ]);
        assert!(is_offerable(CardId::Pilgrims, &ready, &context));
        assert!(is_offerable(CardId::FireArrows, &ready, &context));
        assert!(is_offerable(CardId::LongSpears, &ready, &context));
    }

    #[test]
    fn archer_cards_need_the_archery() {
        let context = PlayerContext::new_run();
        let empty = CardCollection::default();
        let offers = many_offers(10, &empty, &context, false, &balance());
        assert_eq!(appearances(&offers, CardId::IronArrows), 0);
        assert_eq!(appearances(&offers, CardId::Longbow), 0);
        let with_archery = collection_with(&[CardId::Archery]);
        assert!(is_offerable(CardId::IronArrows, &with_archery, &context));
        assert!(is_offerable(CardId::Longbow, &with_archery, &context));
    }

    #[test]
    fn cards_for_things_the_player_cannot_have_are_filtered() {
        let no_towers = PlayerContext {
            present: TagSet::of(&[SynergyTag::Pawn]),
            available: TagSet::of(&[SynergyTag::Pawn, SynergyTag::Warrior]),
        };
        let empty = CardCollection::default();
        assert!(!is_offerable(CardId::Watchtowers, &empty, &no_towers));
        assert!(!is_offerable(CardId::WideHouses, &empty, &no_towers));
        assert!(is_offerable(CardId::Fencing, &empty, &no_towers));
        assert!(is_offerable(CardId::Taxes, &empty, &no_towers));
        assert!(is_offerable(
            CardId::Watchtowers,
            &empty,
            &PlayerContext::new_run()
        ));
    }

    #[test]
    fn synergy_doubles_weight_of_matching_cards() {
        let b = balance();
        let def = card_def(CardId::Fencing);
        assert_eq!(synergy_weight(def, &PlayerContext::new_run(), &b), 2.0);
        let without_warriors = PlayerContext {
            present: TagSet::of(&[SynergyTag::Pawn]),
            ..PlayerContext::new_run()
        };
        assert_eq!(synergy_weight(def, &without_warriors, &b), 1.0);
    }

    #[test]
    fn synergy_makes_matching_cards_more_frequent() {
        let empty = CardCollection::default();
        let with_warriors = PlayerContext::new_run();
        let without_warriors = PlayerContext {
            present: TagSet::of(&[SynergyTag::Pawn]),
            ..with_warriors
        };
        let b = no_pity();
        let boosted = appearances(
            &many_offers(8, &empty, &with_warriors, false, &b),
            CardId::Shields,
        );
        let plain = appearances(
            &many_offers(8, &empty, &without_warriors, false, &b),
            CardId::Shields,
        );
        assert!(boosted as f32 > plain as f32 * 1.4, "{boosted} vs {plain}");
    }

    #[test]
    fn boons_fill_the_offer_when_valid_cards_run_out() {
        let collection = collection_with(&[CardId::Lancers, CardId::Archery, CardId::Monastery]);
        let barren = PlayerContext {
            present: TagSet::default(),
            available: TagSet::default(),
        };
        let mut maxed = collection;
        let b = balance();
        for def in catalog() {
            while def.card_type == CardType::Upgrade && is_offerable(def.id, &maxed, &barren) {
                maxed.apply_pick(def.id, &b);
            }
        }
        let offers = many_offers(9, &maxed, &barren, false, &b);
        let only_powers_or_boons = offers
            .iter()
            .flatten()
            .all(|id| matches!(card_def(*id).card_type, CardType::Power | CardType::Boon));
        assert!(only_powers_or_boons);
        assert!(
            offers
                .iter()
                .all(|offer| type_count(offer, CardType::Boon) >= 1)
        );
    }

    #[test]
    fn same_seed_gives_same_offers() {
        let collection = collection_with(&[CardId::Fencing]);
        let context = PlayerContext::new_run();
        for round in [1, 5, 11] {
            assert_eq!(
                offer_with_seed(77, round, &collection, &context),
                offer_with_seed(77, round, &collection, &context)
            );
        }
        let differs = (0..20).any(|seed| {
            offer_with_seed(seed, 6, &collection, &context)
                != offer_with_seed(seed + 100, 6, &collection, &context)
        });
        assert!(differs);
    }

    #[test]
    fn first_reroll_of_the_run_is_free() {
        assert_eq!(reroll_price(0, false, &balance()), 0);
    }

    #[test]
    fn reroll_price_grows_within_a_choice() {
        let b = balance();
        let prices: Vec<u32> = (0..4).map(|n| reroll_price(n, true, &b)).collect();
        assert_eq!(prices[0], b.reroll_base_price);
        assert!(prices.windows(2).all(|pair| pair[1] > pair[0]));
        assert_eq!(prices[2], b.reroll_base_price + 2 * b.reroll_price_step);
    }

    #[test]
    fn skipping_gives_gold() {
        assert!(skip_reward(&balance()) > 0);
    }
}
