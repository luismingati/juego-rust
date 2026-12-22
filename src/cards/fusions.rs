use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::board::doctrines::{Doctrine, doctrine_home};
use crate::board::influence::UpgradeKind;
use crate::board::levels::specialization_options;
use crate::board::plans::{PlanKind, plans_of};
use crate::board::{Board, Construction, ConstructionKind, Lot, LotContent, MAX_CARD_LEVEL};
use crate::cards::decrees::{Decree, Decrees};
use crate::cards::effects::PlayerCards;
use crate::cards::hand::{CardPlayed, Hand};
use crate::cards::run_rules::{RunRules, run_rules};
use crate::cards::{CardCollection, CardDef, CardId, catalog};
use crate::core::balance::Balance;
use crate::core::rng::GameRng;
use crate::game::GameSet;
use crate::meta::loadout::RunLoadout;
use crate::meta::profile::Profile;
use crate::rounds::restart::RunSetup;

pub struct FusionsPlugin;

impl Plugin for FusionsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FusionRecord>()
            .add_systems(RunSetup, forget_fusions)
            .add_systems(FixedUpdate, record_played_fusions.in_set(GameSet::Economy))
            .add_systems(
                Update,
                discover_dealt_legendaries.run_if(resource_changed::<Hand>),
            );
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ingredient {
    Construction(ConstructionKind),
    Upgrade(UpgradeKind),
    Decree(Decree),
    Power(CardId),
    Doctrine(Doctrine),
    Plan(PlanKind),
}

impl Ingredient {
    pub fn name(self) -> &'static str {
        match self {
            Self::Construction(kind) => kind.name(),
            Self::Upgrade(kind) => kind.name(),
            Self::Decree(decree) => decree.name(),
            Self::Power(card) => card.def().name,
            Self::Doctrine(doctrine) => doctrine.name(),
            Self::Plan(plan) => plan.name(),
        }
    }

    pub fn label(self) -> String {
        match self {
            Self::Doctrine(doctrine) => match doctrine_home(doctrine) {
                Some((kind, _)) => format!("{} com {}", kind.name(), self.name()),
                None => self.name().to_string(),
            },
            Self::Plan(plan) => plan.formed_name().to_string(),
            _ => self.name().to_string(),
        }
    }

    pub fn card(self) -> Option<CardId> {
        let matches = |def: &&CardDef| match self {
            Self::Construction(kind) => def.id.building() == Some(kind),
            Self::Upgrade(kind) => def.id.upgrade() == Some(kind),
            Self::Decree(decree) => def.id == decree.card(),
            Self::Power(card) => def.id == card,
            Self::Doctrine(_) | Self::Plan(_) => false,
        };
        catalog().iter().find(matches).map(|def| def.id)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Recipe {
    pub fusion: Fusion,
    pub legendary: CardId,
    pub ingredients: &'static [Ingredient],
    pub transformed: Ingredient,
    pub key: &'static str,
}

macro_rules! fusion_catalog {
    ($($fusion:ident {
        key: $key:literal,
        transforms: $transformed:expr,
        with: [$($other:expr),+ $(,)?],
    })+) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum Fusion {
            $($fusion,)+
        }

        impl Fusion {
            pub const COUNT: usize = [$(Self::$fusion),+].len();
            pub const ALL: [Fusion; Self::COUNT] = [$(Self::$fusion),+];
        }

        static RECIPES: [Recipe; Fusion::COUNT] = [$(Recipe {
            fusion: Fusion::$fusion,
            legendary: CardId::$fusion,
            ingredients: &[$transformed, $($other),+],
            transformed: $transformed,
            key: $key,
        }),+];
    };
}

fusion_catalog! {
    MartyrLegion {
        key: "martyr_legion",
        transforms: Ingredient::Upgrade(UpgradeKind::Graveyard),
        with: [Ingredient::Decree(Decree::ExplosiveDeath)],
    }
    EternalRain {
        key: "eternal_rain",
        transforms: Ingredient::Construction(ConstructionKind::Archery),
        with: [Ingredient::Upgrade(UpgradeKind::Lighthouse)],
    }
    IronFortress {
        key: "iron_fortress",
        transforms: Ingredient::Construction(ConstructionKind::Barracks),
        with: [Ingredient::Upgrade(UpgradeKind::Wall)],
    }
    Cathedral {
        key: "cathedral",
        transforms: Ingredient::Construction(ConstructionKind::Monastery),
        with: [Ingredient::Upgrade(UpgradeKind::Altar)],
    }
    KingsTreasure {
        key: "kings_treasure",
        transforms: Ingredient::Construction(ConstructionKind::Market),
        with: [Ingredient::Upgrade(UpgradeKind::Treasury), Ingredient::Decree(Decree::Usury)],
    }
    HorizonSpears {
        key: "horizon_spears",
        transforms: Ingredient::Construction(ConstructionKind::Lancery),
        with: [Ingredient::Upgrade(UpgradeKind::Banner)],
    }
    Bastille {
        key: "bastille",
        transforms: Ingredient::Construction(ConstructionKind::Tower),
        with: [Ingredient::Upgrade(UpgradeKind::Workshop)],
    }
    Citadel {
        key: "citadel",
        transforms: Ingredient::Construction(ConstructionKind::House),
        with: [Ingredient::Decree(Decree::Recruitment)],
    }
    HolyBulwark {
        key: "holy_bulwark",
        transforms: Ingredient::Upgrade(UpgradeKind::Sanctuary),
        with: [Ingredient::Decree(Decree::Aegis), Ingredient::Decree(Decree::Retribution)],
    }
    WarDrums {
        key: "war_drums",
        transforms: Ingredient::Upgrade(UpgradeKind::Banner),
        with: [Ingredient::Power(CardId::WarCry)],
    }
    Inferno {
        key: "inferno",
        transforms: Ingredient::Doctrine(Doctrine::Furnace),
        with: [Ingredient::Power(CardId::Wildfire)],
    }
    StormEye {
        key: "storm_eye",
        transforms: Ingredient::Doctrine(Doctrine::HeatedAim),
        with: [Ingredient::Decree(Decree::Bloodthirst)],
    }
    Renegades {
        key: "renegades",
        transforms: Ingredient::Construction(ConstructionKind::Barracks),
        with: [Ingredient::Decree(Decree::Turncoat)],
    }
    WildsTower {
        key: "wilds_tower",
        transforms: Ingredient::Construction(ConstructionKind::Tower),
        with: [Ingredient::Decree(Decree::Clearing)],
    }
    BoneEngine {
        key: "bone_engine",
        transforms: Ingredient::Upgrade(UpgradeKind::Millstone),
        with: [Ingredient::Decree(Decree::BloodPact)],
    }
    RuinForge {
        key: "ruin_forge",
        transforms: Ingredient::Upgrade(UpgradeKind::Forge),
        with: [Ingredient::Decree(Decree::RuinSpoils)],
    }
    BrothersInArms {
        key: "brothers_in_arms",
        transforms: Ingredient::Plan(PlanKind::Row),
        with: [Ingredient::Decree(Decree::Vanguard)],
    }
}

impl Fusion {
    pub fn recipe(self) -> &'static Recipe {
        &RECIPES[self as usize]
    }

    pub fn card(self) -> CardId {
        self.recipe().legendary
    }

    pub fn of_card(card: CardId) -> Option<Fusion> {
        Self::ALL.into_iter().find(|fusion| fusion.card() == card)
    }

    pub fn name(self) -> &'static str {
        self.card().def().name
    }

    pub fn key(self) -> &'static str {
        self.recipe().key
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|fusion| fusion.key() == key)
    }
}

pub fn ripe_ingredient(construction: Construction) -> bool {
    let specialized = specialization_options(construction.kind).is_none()
        || construction.specialization.is_some();
    construction.level >= MAX_CARD_LEVEL && specialized
}

fn lot_holds(board: &Board, lot: Lot, ingredient: Ingredient) -> bool {
    if let Ingredient::Plan(plan) = ingredient {
        return plans_of(board, plan).any(|formed| formed.lots.contains(&lot));
    }
    match (board.content(lot), ingredient) {
        (Some(LotContent::Construction(construction)), Ingredient::Construction(kind)) => {
            construction.kind == kind && ripe_ingredient(construction)
        }
        (Some(LotContent::Construction(construction)), Ingredient::Doctrine(doctrine)) => {
            construction.doctrine == Some(doctrine)
        }
        (Some(LotContent::Upgrade(placed)), Ingredient::Upgrade(kind)) => placed.kind == kind,
        _ => false,
    }
}

pub fn ingredient_present(
    ingredient: Ingredient,
    board: &Board,
    decrees: &Decrees,
    powers: &CardCollection,
) -> bool {
    match ingredient {
        Ingredient::Decree(decree) => decrees.has(decree),
        Ingredient::Power(card) => powers.power_slot_of(card).is_some(),
        _ => board.lots().any(|lot| lot_holds(board, lot, ingredient)),
    }
}

pub fn missing_ingredients(
    fusion: Fusion,
    board: &Board,
    decrees: &Decrees,
    powers: &CardCollection,
) -> Vec<Ingredient> {
    fusion
        .recipe()
        .ingredients
        .iter()
        .copied()
        .filter(|ingredient| !ingredient_present(*ingredient, board, decrees, powers))
        .collect()
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FusionProgress {
    pub complete: Vec<Fusion>,
    pub one_away: Vec<(Fusion, Ingredient)>,
}

impl FusionProgress {
    pub fn within(mut self, rules: &RunRules) -> Self {
        self.one_away
            .retain(|(fusion, _)| fusion_is_possible(*fusion, rules));
        self
    }
}

pub fn fusion_is_possible(fusion: Fusion, rules: &RunRules) -> bool {
    let mut ingredients = fusion.recipe().ingredients.iter();
    ingredients.all(|ingredient| ingredient.card().is_none_or(|card| rules.allows(card)))
}

pub fn possible_fusions(fusions: &[Fusion], rules: &RunRules) -> Vec<Fusion> {
    let possible = |fusion: &Fusion| fusion_is_possible(*fusion, rules);
    fusions.iter().copied().filter(possible).collect()
}

pub fn fusion_progress(
    board: &Board,
    decrees: &Decrees,
    powers: &CardCollection,
) -> FusionProgress {
    let mut progress = FusionProgress::default();
    for fusion in Fusion::ALL {
        match missing_ingredients(fusion, board, decrees, powers).as_slice() {
            [] => progress.complete.push(fusion),
            [missing] => progress.one_away.push((fusion, *missing)),
            _ => {}
        }
    }
    progress
}

pub fn transformable_lots(fusion: Fusion, board: &Board) -> Vec<Lot> {
    let transformed = fusion.recipe().transformed;
    board
        .lots()
        .filter(|lot| board.legendary(*lot).is_none())
        .filter(|lot| lot_holds(board, *lot, transformed))
        .collect()
}

pub fn legendary_on_board(fusion: Fusion, board: &Board) -> bool {
    board.lots().any(|lot| board.legendary(lot) == Some(fusion))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FusionStatus {
    pub offered: bool,
    pub played: bool,
}

#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct FusionRecord {
    statuses: [FusionStatus; Fusion::COUNT],
}

impl FusionRecord {
    pub fn status(&self, fusion: Fusion) -> FusionStatus {
        self.statuses[fusion as usize]
    }

    pub fn mark_offered(&mut self, fusion: Fusion) {
        self.statuses[fusion as usize].offered = true;
    }

    pub fn mark_played(&mut self, fusion: Fusion) {
        self.statuses[fusion as usize].played = true;
    }
}

pub fn legendary_offer(
    complete: &[Fusion],
    record: &FusionRecord,
    return_chance: f32,
    rng: &mut GameRng,
) -> Option<Fusion> {
    let open = |fusion: &&Fusion| !record.status(**fusion).played;
    if let Some(fresh) = complete
        .iter()
        .filter(open)
        .find(|fusion| !record.status(**fusion).offered)
    {
        return Some(*fresh);
    }
    let declined: Vec<Fusion> = complete.iter().filter(open).copied().collect();
    if declined.is_empty() || rng.next_f32() >= return_chance {
        return None;
    }
    Some(declined[rng.below(declined.len())])
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FusionHint {
    Glow,
    CombinesWith(Fusion),
}

pub fn fusion_hint(
    card: CardId,
    progress: &FusionProgress,
    discovered: &[Fusion],
    record: &FusionRecord,
) -> Option<FusionHint> {
    let is_card = |ingredient: Ingredient| ingredient.card() == Some(card);
    ingredient_hint(is_card, progress, discovered, record)
}

pub fn doctrine_hint(
    doctrine: Doctrine,
    progress: &FusionProgress,
    discovered: &[Fusion],
    record: &FusionRecord,
) -> Option<FusionHint> {
    let is_doctrine = |ingredient| ingredient == Ingredient::Doctrine(doctrine);
    ingredient_hint(is_doctrine, progress, discovered, record)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlanHint {
    pub completes: bool,
    pub known: Option<Fusion>,
}

pub fn plan_hint(
    plan: PlanKind,
    progress: &FusionProgress,
    discovered: &[Fusion],
    record: &FusionRecord,
) -> PlanHint {
    let is_plan = |ingredient| ingredient == Ingredient::Plan(plan);
    let known = match ingredient_hint(is_plan, progress, discovered, record) {
        Some(FusionHint::CombinesWith(fusion)) => Some(fusion),
        Some(FusionHint::Glow) | None => None,
    };
    let completes = progress
        .one_away
        .iter()
        .any(|(fusion, missing)| is_plan(*missing) && !record.status(*fusion).played);
    PlanHint { completes, known }
}

fn ingredient_hint(
    wanted: impl Fn(Ingredient) -> bool,
    progress: &FusionProgress,
    discovered: &[Fusion],
    record: &FusionRecord,
) -> Option<FusionHint> {
    let open = |fusion: &Fusion| !record.status(*fusion).played;
    let known = discovered
        .iter()
        .filter(|fusion| open(fusion))
        .find(|fusion| fusion.recipe().ingredients.iter().copied().any(&wanted));
    if let Some(fusion) = known {
        return Some(FusionHint::CombinesWith(*fusion));
    }
    progress
        .one_away
        .iter()
        .filter(|(fusion, _)| open(fusion) && !discovered.contains(fusion))
        .any(|(_, missing)| wanted(*missing))
        .then_some(FusionHint::Glow)
}

#[derive(SystemParam)]
pub struct FusionSight<'w> {
    decrees: Res<'w, Decrees>,
    cards: Res<'w, PlayerCards>,
    profile: Res<'w, Profile>,
    record: Res<'w, FusionRecord>,
    loadout: Res<'w, RunLoadout>,
    balance: Res<'w, Balance>,
}

impl FusionSight<'_> {
    fn known(&self, board: &Board) -> (FusionProgress, Vec<Fusion>) {
        let rules = run_rules(&self.loadout, &self.balance);
        (
            fusion_progress(board, &self.decrees, &self.cards.collection).within(&rules),
            possible_fusions(&self.profile.discovered_fusions, &rules),
        )
    }

    pub fn changed(&self) -> bool {
        self.decrees.is_changed()
            || self.cards.is_changed()
            || self.profile.is_changed()
            || self.record.is_changed()
    }

    pub fn card_hint(&self, card: CardId, board: &Board) -> Option<FusionHint> {
        let (progress, discovered) = self.known(board);
        fusion_hint(card, &progress, &discovered, &self.record)
    }

    pub fn doctrine_hint(&self, doctrine: Doctrine, board: &Board) -> Option<FusionHint> {
        let (progress, discovered) = self.known(board);
        doctrine_hint(doctrine, &progress, &discovered, &self.record)
    }

    pub fn plan_hint(&self, plan: PlanKind, board: &Board) -> PlanHint {
        let (progress, discovered) = self.known(board);
        plan_hint(plan, &progress, &discovered, &self.record)
    }
}

fn forget_fusions(mut record: ResMut<FusionRecord>) {
    *record = FusionRecord::default();
}

fn discover_dealt_legendaries(hand: Res<Hand>, mut profile: ResMut<Profile>) {
    for fusion in hand.cards().filter_map(|card| Fusion::of_card(card.id)) {
        if !profile.discovered(fusion) {
            profile.discover(fusion);
        }
    }
}

fn record_played_fusions(mut played: MessageReader<CardPlayed>, mut record: ResMut<FusionRecord>) {
    for fusion in played
        .read()
        .filter_map(|play| Fusion::of_card(play.card.id))
    {
        record.mark_played(fusion);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::levels::Specialization;
    use crate::cards::CardKind;

    fn legion_board() -> Board {
        let mut board = Board::starting();
        board.place_upgrade(Lot::new(0, 0), UpgradeKind::Graveyard);
        board
    }

    fn explosive() -> Decrees {
        Decrees::with(&[Decree::ExplosiveDeath])
    }

    fn holding(powers: &[CardId]) -> CardCollection {
        let mut collection = CardCollection::default();
        for power in powers {
            collection.take_power(*power, 4);
        }
        collection
    }

    #[test]
    fn a_power_is_an_ingredient_only_while_it_holds_a_power_slot() {
        let war_cry = Ingredient::Power(CardId::WarCry);
        let board = Board::starting();
        let decrees = Decrees::default();
        assert_eq!(war_cry.card(), Some(CardId::WarCry));
        assert_eq!(war_cry.name(), "Grito de guerra");
        assert!(!ingredient_present(
            war_cry,
            &board,
            &decrees,
            &holding(&[])
        ));
        assert!(!ingredient_present(
            war_cry,
            &board,
            &decrees,
            &holding(&[CardId::ArrowRain])
        ));
        assert!(ingredient_present(
            war_cry,
            &board,
            &decrees,
            &holding(&[CardId::ArrowRain, CardId::WarCry])
        ));
    }

    #[test]
    fn the_war_drums_miss_the_power_or_the_banner_until_both_are_held() {
        let drums = Fusion::WarDrums;
        let decrees = Decrees::default();
        let mut bannered = Board::starting();
        bannered.place_upgrade(Lot::new(0, 0), UpgradeKind::Banner);
        let banner = Ingredient::Upgrade(UpgradeKind::Banner);
        let war_cry = Ingredient::Power(CardId::WarCry);
        assert_eq!(
            missing_ingredients(drums, &Board::starting(), &decrees, &holding(&[])),
            vec![banner, war_cry]
        );
        assert_eq!(
            missing_ingredients(drums, &bannered, &decrees, &holding(&[])),
            vec![war_cry]
        );
        assert_eq!(
            missing_ingredients(
                drums,
                &Board::starting(),
                &decrees,
                &holding(&[CardId::WarCry])
            ),
            vec![banner]
        );
        let waiting = fusion_progress(&bannered, &decrees, &holding(&[CardId::Wildfire]));
        assert!(waiting.one_away.contains(&(drums, war_cry)));
        assert!(!waiting.complete.contains(&drums));
        let complete = fusion_progress(&bannered, &decrees, &holding(&[CardId::WarCry]));
        assert!(complete.complete.contains(&drums));
        assert_eq!(transformable_lots(drums, &bannered), vec![Lot::new(0, 0)]);
    }

    #[test]
    fn a_power_card_hints_at_its_fusion_like_the_other_ingredients() {
        let mut bannered = Board::starting();
        bannered.place_upgrade(Lot::new(0, 0), UpgradeKind::Banner);
        let progress = fusion_progress(&bannered, &Decrees::default(), &holding(&[]));
        let record = FusionRecord::default();
        assert_eq!(
            fusion_hint(CardId::WarCry, &progress, &[], &record),
            Some(FusionHint::Glow)
        );
        assert_eq!(fusion_hint(CardId::Wildfire, &progress, &[], &record), None);
        assert_eq!(
            fusion_hint(
                CardId::WarCry,
                &FusionProgress::default(),
                &[Fusion::WarDrums],
                &record
            ),
            Some(FusionHint::CombinesWith(Fusion::WarDrums))
        );
    }

    #[test]
    fn every_fusion_has_its_own_card_recipe_and_profile_key() {
        let mut keys = Vec::new();
        let mut cards = Vec::new();
        for fusion in Fusion::ALL {
            let recipe = fusion.recipe();
            assert_eq!(recipe.fusion, fusion);
            assert_eq!(Fusion::of_card(recipe.legendary), Some(fusion));
            assert_eq!(recipe.legendary.def().kind, CardKind::Legendary(fusion));
            assert!(recipe.ingredients.contains(&recipe.transformed));
            assert!(!fusion.name().is_empty());
            assert_eq!(Fusion::from_key(fusion.key()), Some(fusion));
            assert!(!keys.contains(&fusion.key()), "{fusion:?}");
            assert!(!cards.contains(&fusion.card()), "{fusion:?}");
            keys.push(fusion.key());
            cards.push(fusion.card());
        }
        assert_eq!(keys.len(), Fusion::COUNT);
    }

    #[test]
    fn every_recipe_needs_something_on_the_board() {
        let on_board = |ingredient: &Ingredient| {
            !matches!(ingredient, Ingredient::Decree(_) | Ingredient::Power(_))
        };
        for fusion in Fusion::ALL {
            let recipe = fusion.recipe();
            assert!(recipe.ingredients.iter().any(on_board), "{fusion:?}");
            assert!(on_board(&recipe.transformed), "{fusion:?}");
        }
    }

    #[test]
    fn the_saved_keys_keep_their_order_and_spelling() {
        let keys: Vec<&str> = Fusion::ALL.map(Fusion::key).to_vec();
        let first = [
            "martyr_legion",
            "eternal_rain",
            "iron_fortress",
            "cathedral",
            "kings_treasure",
            "horizon_spears",
            "bastille",
            "citadel",
            "holy_bulwark",
            "war_drums",
            "inferno",
            "storm_eye",
        ];
        assert!(keys.starts_with(&first));
        assert_eq!(Fusion::from_key("lixo"), None);
    }

    #[test]
    fn a_recipe_lists_the_transformed_ingredient_first() {
        assert_eq!(
            Fusion::MartyrLegion.recipe().ingredients,
            &[
                Ingredient::Upgrade(UpgradeKind::Graveyard),
                Ingredient::Decree(Decree::ExplosiveDeath)
            ]
        );
        assert_eq!(Fusion::KingsTreasure.recipe().ingredients.len(), 3);
        assert_eq!(Fusion::of_card(CardId::Graveyard), None);
    }

    #[test]
    fn the_four_new_recipes_use_ingredients_that_already_exist() {
        let recipe = |fusion: Fusion| (fusion.name(), fusion.recipe().ingredients.to_vec());
        assert_eq!(
            recipe(Fusion::HorizonSpears),
            (
                "Lanças do horizonte",
                vec![
                    Ingredient::Construction(ConstructionKind::Lancery),
                    Ingredient::Upgrade(UpgradeKind::Banner)
                ]
            )
        );
        assert_eq!(
            recipe(Fusion::Bastille),
            (
                "Bastilha",
                vec![
                    Ingredient::Construction(ConstructionKind::Tower),
                    Ingredient::Upgrade(UpgradeKind::Workshop)
                ]
            )
        );
        assert_eq!(
            recipe(Fusion::Citadel),
            (
                "Cidadela",
                vec![
                    Ingredient::Construction(ConstructionKind::House),
                    Ingredient::Decree(Decree::Recruitment)
                ]
            )
        );
        assert_eq!(
            recipe(Fusion::HolyBulwark),
            (
                "Baluarte sagrado",
                vec![
                    Ingredient::Upgrade(UpgradeKind::Sanctuary),
                    Ingredient::Decree(Decree::Aegis),
                    Ingredient::Decree(Decree::Retribution)
                ]
            )
        );
        let transformed = |fusion: Fusion| fusion.recipe().transformed;
        assert_eq!(
            transformed(Fusion::HorizonSpears),
            Ingredient::Construction(ConstructionKind::Lancery)
        );
        assert_eq!(
            transformed(Fusion::Bastille),
            Ingredient::Construction(ConstructionKind::Tower)
        );
        assert_eq!(
            transformed(Fusion::Citadel),
            Ingredient::Construction(ConstructionKind::House)
        );
        assert_eq!(
            transformed(Fusion::HolyBulwark),
            Ingredient::Upgrade(UpgradeKind::Sanctuary)
        );
    }

    #[test]
    fn a_graveyard_with_explosive_death_completes_the_martyr_legion() {
        let progress = fusion_progress(&legion_board(), &explosive(), &CardCollection::default());
        assert_eq!(progress.complete, vec![Fusion::MartyrLegion]);
        let without_decree = fusion_progress(
            &legion_board(),
            &Decrees::default(),
            &CardCollection::default(),
        );
        assert!(without_decree.complete.is_empty());
        assert!(without_decree.one_away.contains(&(
            Fusion::MartyrLegion,
            Ingredient::Decree(Decree::ExplosiveDeath)
        )));
    }

    #[test]
    fn a_building_ingredient_needs_level_three_and_any_specialization() {
        let lighthouse = |construction: Construction| {
            let mut board = Board::new(UVec2::new(3, 3));
            board.place_upgrade(Lot::new(0, 0), UpgradeKind::Lighthouse);
            board.place(Lot::new(1, 1), construction);
            fusion_progress(&board, &Decrees::default(), &CardCollection::default())
        };
        let archery = ConstructionKind::Archery;
        let rain = Fusion::EternalRain;
        let two = lighthouse(Construction::at_level(archery, 2));
        assert!(!two.complete.contains(&rain));
        assert!(
            two.one_away
                .contains(&(rain, Ingredient::Construction(archery)))
        );
        let unchosen = lighthouse(Construction::at_level(archery, MAX_CARD_LEVEL));
        assert!(!unchosen.complete.contains(&rain));
        for specialization in [Specialization::FireArrows, Specialization::PiercingArrows] {
            let chosen = lighthouse(Construction::specialized(archery, specialization));
            assert!(chosen.complete.contains(&rain), "{specialization:?}");
        }
    }

    #[test]
    fn a_market_without_specializations_only_needs_level_three() {
        let mut board = Board::new(UVec2::new(3, 3));
        board.place_upgrade(Lot::new(0, 0), UpgradeKind::Treasury);
        board.place(
            Lot::new(1, 1),
            Construction::at_level(ConstructionKind::Market, MAX_CARD_LEVEL),
        );
        let usury = Decrees::with(&[Decree::Usury]);
        assert!(
            fusion_progress(&board, &usury, &CardCollection::default())
                .complete
                .contains(&Fusion::KingsTreasure)
        );
        let progress = fusion_progress(&board, &Decrees::default(), &CardCollection::default());
        assert!(
            progress
                .one_away
                .contains(&(Fusion::KingsTreasure, Ingredient::Decree(Decree::Usury)))
        );
    }

    #[test]
    fn fusions_two_ingredients_away_are_neither_complete_nor_one_away() {
        let progress = fusion_progress(
            &Board::new(UVec2::new(3, 3)),
            &Decrees::default(),
            &CardCollection::default(),
        );
        assert!(progress.complete.is_empty());
        assert!(
            progress
                .one_away
                .iter()
                .all(|(fusion, _)| fusion.recipe().ingredients.len() == 1)
        );
    }

    #[test]
    fn a_mirror_copying_a_graveyard_is_no_ingredient_and_takes_no_legendary() {
        let mut board = legion_board();
        board.place_upgrade(Lot::new(1, 0), UpgradeKind::Mirror);
        assert_eq!(
            transformable_lots(Fusion::MartyrLegion, &board),
            vec![Lot::new(0, 0)]
        );
        board.place(
            Lot::new(0, 0),
            Construction::new(ConstructionKind::Barracks),
        );
        board.place_upgrade(Lot::new(0, 2), UpgradeKind::Graveyard);
        board.place_upgrade(Lot::new(1, 2), UpgradeKind::Mirror);
        board.place(
            Lot::new(0, 2),
            Construction::new(ConstructionKind::Barracks),
        );
        assert!(!ingredient_present(
            Ingredient::Upgrade(UpgradeKind::Graveyard),
            &board,
            &explosive(),
            &CardCollection::default()
        ));
        assert!(
            fusion_progress(&board, &explosive(), &CardCollection::default())
                .complete
                .is_empty()
        );
        assert!(transformable_lots(Fusion::MartyrLegion, &board).is_empty());
    }

    #[test]
    fn only_untransformed_graveyards_take_the_martyr_legion() {
        let mut board = legion_board();
        board.place_upgrade(Lot::new(2, 2), UpgradeKind::Forge);
        assert_eq!(
            transformable_lots(Fusion::MartyrLegion, &board),
            vec![Lot::new(0, 0)]
        );
        board.transform(Lot::new(0, 0), Fusion::MartyrLegion);
        assert!(transformable_lots(Fusion::MartyrLegion, &board).is_empty());
    }

    #[test]
    fn a_freshly_complete_fusion_is_offered_for_sure() {
        let record = FusionRecord::default();
        for seed in 0..50 {
            let mut rng = GameRng::seeded(seed);
            assert_eq!(
                legendary_offer(&[Fusion::MartyrLegion], &record, 0.0, &mut rng),
                Some(Fusion::MartyrLegion)
            );
        }
    }

    #[test]
    fn a_declined_legendary_comes_back_with_the_return_chance() {
        let mut record = FusionRecord::default();
        record.mark_offered(Fusion::MartyrLegion);
        let mut rng = GameRng::seeded(7);
        let hands = 4000;
        let returns = (0..hands)
            .filter(|_| legendary_offer(&[Fusion::MartyrLegion], &record, 0.3, &mut rng).is_some())
            .count();
        let share = returns as f32 / hands as f32;
        assert!((share - 0.3).abs() < 0.03, "{share}");
        assert_eq!(legendary_offer(&[], &record, 1.0, &mut rng), None);
    }

    #[test]
    fn a_played_legendary_is_never_offered_again() {
        let mut record = FusionRecord::default();
        record.mark_offered(Fusion::MartyrLegion);
        record.mark_played(Fusion::MartyrLegion);
        let mut rng = GameRng::seeded(3);
        for _ in 0..100 {
            assert_eq!(
                legendary_offer(&[Fusion::MartyrLegion], &record, 1.0, &mut rng),
                None
            );
        }
        let fresh = FusionRecord {
            statuses: [FusionStatus {
                offered: false,
                played: true,
            }; Fusion::COUNT],
        };
        assert_eq!(
            legendary_offer(&[Fusion::MartyrLegion], &fresh, 1.0, &mut rng),
            None
        );
    }

    #[test]
    fn two_fusions_completing_together_are_offered_one_hand_at_a_time() {
        let both = [Fusion::MartyrLegion, Fusion::IronFortress];
        let mut record = FusionRecord::default();
        let mut rng = GameRng::seeded(1);
        let first = legendary_offer(&both, &record, 0.0, &mut rng);
        assert_eq!(first, Some(Fusion::MartyrLegion));
        record.mark_offered(Fusion::MartyrLegion);
        assert_eq!(
            legendary_offer(&both, &record, 0.0, &mut rng),
            Some(Fusion::IronFortress)
        );
    }

    fn legion_one_away() -> FusionProgress {
        fusion_progress(
            &legion_board(),
            &Decrees::default(),
            &CardCollection::default(),
        )
    }

    #[test]
    fn a_fusion_whose_decree_is_out_of_the_run_gives_no_hint() {
        let record = FusionRecord::default();
        let lawless = RunRules {
            decrees_open: false,
            ..RunRules::STANDARD
        };
        let hints = |rules: &RunRules, card| {
            let known = possible_fusions(&[Fusion::MartyrLegion], rules);
            let progress = legion_one_away().within(rules);
            [
                fusion_hint(card, &progress, &[], &record),
                fusion_hint(card, &progress, &known, &record),
            ]
        };
        let legion = Some(FusionHint::CombinesWith(Fusion::MartyrLegion));
        assert_eq!(
            hints(&RunRules::STANDARD, CardId::ExplosiveDeath),
            [Some(FusionHint::Glow), legion]
        );
        for card in [CardId::ExplosiveDeath, CardId::Graveyard, CardId::Barracks] {
            assert_eq!(hints(&lawless, card), [None, None], "{card:?}");
        }
        let coin = RunRules {
            interest: false,
            ..RunRules::STANDARD
        };
        let lost = |rules: &RunRules| {
            let mut fusions = Fusion::ALL.to_vec();
            fusions.retain(|fusion| !fusion_is_possible(*fusion, rules));
            fusions
        };
        let with_a_decree = |fusion: &Fusion| {
            let mut ingredients = fusion.recipe().ingredients.iter();
            ingredients.any(|ingredient| matches!(ingredient, Ingredient::Decree(_)))
        };
        let mut decreed = Fusion::ALL.to_vec();
        decreed.retain(with_a_decree);
        assert_eq!(decreed.len(), 10);
        assert_eq!(lost(&RunRules::STANDARD), []);
        assert_eq!(lost(&coin), [Fusion::KingsTreasure]);
        assert_eq!(lost(&lawless), decreed);
    }

    #[test]
    fn the_missing_ingredient_of_an_undiscovered_fusion_glows() {
        let progress = legion_one_away();
        let record = FusionRecord::default();
        let hint = |card| fusion_hint(card, &progress, &[], &record);
        assert_eq!(hint(CardId::ExplosiveDeath), Some(FusionHint::Glow));
        assert_eq!(hint(CardId::Graveyard), None);
        assert_eq!(hint(CardId::Barracks), None);
        assert_eq!(hint(CardId::MartyrLegion), None);
    }

    #[test]
    fn nothing_glows_when_two_ingredients_are_missing() {
        let progress = fusion_progress(
            &Board::new(UVec2::new(3, 3)),
            &Decrees::default(),
            &CardCollection::default(),
        );
        let record = FusionRecord::default();
        for card in [
            CardId::ExplosiveDeath,
            CardId::Graveyard,
            CardId::Lighthouse,
        ] {
            assert_eq!(fusion_hint(card, &progress, &[], &record), None, "{card:?}");
        }
    }

    #[test]
    fn every_ingredient_of_a_discovered_fusion_names_its_legendary() {
        let progress = FusionProgress::default();
        let record = FusionRecord::default();
        let discovered = [Fusion::MartyrLegion];
        let hint = |card| fusion_hint(card, &progress, &discovered, &record);
        let legion = Some(FusionHint::CombinesWith(Fusion::MartyrLegion));
        assert_eq!(hint(CardId::Graveyard), legion);
        assert_eq!(hint(CardId::ExplosiveDeath), legion);
        assert_eq!(hint(CardId::Archery), None);
        assert_eq!(
            fusion_hint(
                CardId::ExplosiveDeath,
                &legion_one_away(),
                &discovered,
                &record
            ),
            legion
        );
    }

    #[test]
    fn a_legendary_played_in_the_run_stops_hinting() {
        let mut record = FusionRecord::default();
        record.mark_played(Fusion::MartyrLegion);
        let progress = legion_one_away();
        for discovered in [&[][..], &[Fusion::MartyrLegion][..]] {
            assert_eq!(
                fusion_hint(CardId::ExplosiveDeath, &progress, discovered, &record),
                None
            );
        }
    }

    #[test]
    fn the_ingredients_of_the_new_fusions_hint_like_the_old_ones() {
        let mut board = Board::starting();
        board.place(
            Lot::new(0, 0),
            Construction::specialized(ConstructionKind::Lancery, Specialization::Charge),
        );
        let progress = fusion_progress(&board, &Decrees::default(), &CardCollection::default());
        let record = FusionRecord::default();
        assert_eq!(
            fusion_hint(CardId::Banner, &progress, &[], &record),
            Some(FusionHint::Glow)
        );
        assert_eq!(fusion_hint(CardId::Workshop, &progress, &[], &record), None);
        let new = [
            Fusion::HorizonSpears,
            Fusion::Bastille,
            Fusion::Citadel,
            Fusion::HolyBulwark,
        ];
        for fusion in new {
            for ingredient in fusion.recipe().ingredients {
                assert_eq!(
                    fusion_hint(
                        ingredient.card().expect("a card of the catalog"),
                        &FusionProgress::default(),
                        &[fusion],
                        &record
                    ),
                    Some(FusionHint::CombinesWith(fusion)),
                    "{fusion:?} {ingredient:?}"
                );
            }
        }
    }

    #[test]
    fn a_doctrine_counts_as_ingredient_only_where_it_was_chosen() {
        use crate::board::doctrine_drill::{following, undecided};
        let furnace = following(Doctrine::Furnace, false);
        let mut board = Board::starting();
        board.place(Lot::new(0, 0), undecided(furnace));
        board.place(Lot::new(1, 0), following(Doctrine::Ember, false));
        let present = |board: &Board| {
            ingredient_present(
                Ingredient::Doctrine(Doctrine::Furnace),
                board,
                &Decrees::default(),
                &CardCollection::default(),
            )
        };
        assert!(!present(&board));
        assert!(transformable_lots(Fusion::Inferno, &board).is_empty());
        board.place(Lot::new(2, 0), furnace);
        board.place(Lot::new(2, 1), following(Doctrine::Furnace, true));
        assert!(present(&board));
        assert_eq!(
            transformable_lots(Fusion::Inferno, &board),
            vec![Lot::new(2, 0), Lot::new(2, 1)]
        );
        board.transform(Lot::new(2, 0), Fusion::EternalRain);
        assert_eq!(
            transformable_lots(Fusion::Inferno, &board),
            vec![Lot::new(2, 1)]
        );
    }

    #[test]
    fn a_doctrine_hints_at_its_fusion_before_and_after_the_discovery() {
        let mut powers = CardCollection::default();
        powers.take_power(CardId::Wildfire, 4);
        let progress = fusion_progress(&Board::starting(), &Decrees::default(), &powers);
        let record = FusionRecord::default();
        let hint = |doctrine, known: &[Fusion]| doctrine_hint(doctrine, &progress, known, &record);
        assert_eq!(hint(Doctrine::Furnace, &[]), Some(FusionHint::Glow));
        assert_eq!(hint(Doctrine::Ember, &[]), None);
        assert_eq!(hint(Doctrine::HeatedAim, &[]), None);
        assert_eq!(
            hint(Doctrine::Furnace, &[Fusion::Inferno]),
            Some(FusionHint::CombinesWith(Fusion::Inferno))
        );
        assert_eq!(Ingredient::Doctrine(Doctrine::Furnace).card(), None);
    }

    #[test]
    fn a_formed_row_is_an_ingredient_and_any_construction_of_it_may_be_transformed() {
        let row = Ingredient::Plan(PlanKind::Row);
        assert_eq!(row.label(), "Fileira formada");
        assert_eq!(row.card(), None);
        let vanguard = Decrees::with(&[Decree::Vanguard]);
        let powers = CardCollection::default();
        let brothers = Fusion::BrothersInArms;
        let mut board = Board::new(UVec2::new(3, 3));
        for x in 0..2 {
            board.place(Lot::new(x, 0), Construction::new(ConstructionKind::Lancery));
        }
        let short = fusion_progress(&board, &vanguard, &powers);
        assert!(short.one_away.contains(&(brothers, row)));
        assert!(transformable_lots(brothers, &board).is_empty());
        board.place(Lot::new(2, 0), Construction::new(ConstructionKind::Lancery));
        let formed = fusion_progress(&board, &vanguard, &powers);
        assert!(formed.complete.contains(&brothers));
        let lots = [0, 1, 2].map(|x| Lot::new(x, 0));
        assert_eq!(transformable_lots(brothers, &board), lots);
        board.transform(lots[1], Fusion::HorizonSpears);
        assert_eq!(transformable_lots(brothers, &board), [lots[0], lots[2]]);
    }

    #[test]
    fn the_row_hints_only_when_it_is_the_last_ingredient_missing() {
        let board = Board::new(UVec2::new(3, 3));
        let powers = CardCollection::default();
        let mut record = FusionRecord::default();
        let hint = |decrees: &Decrees, known: &[Fusion], record: &FusionRecord| {
            let progress = fusion_progress(&board, decrees, &powers);
            plan_hint(PlanKind::Row, &progress, known, record)
        };
        let vanguard = Decrees::with(&[Decree::Vanguard]);
        let brothers = Fusion::BrothersInArms;
        assert_eq!(
            hint(&vanguard, &[], &record),
            PlanHint {
                completes: true,
                known: None
            }
        );
        assert_eq!(hint(&Decrees::default(), &[], &record), PlanHint::default());
        assert_eq!(
            hint(&vanguard, &[brothers], &record),
            PlanHint {
                completes: true,
                known: Some(brothers)
            }
        );
        record.mark_played(brothers);
        assert_eq!(hint(&vanguard, &[brothers], &record), PlanHint::default());
    }

    mod run {
        use super::*;
        use crate::board::doctrine_drill::following;
        use crate::board::influence::UpgradeBoost;
        use crate::board::levels::{MoveConstruction, fighting_level};
        use crate::board::plans::foresee;
        use crate::board::squads::SquadMember;
        use crate::cards::effects::PlayerCards;
        use crate::cards::hand::{Hand, PlayCard, RerollHand};
        use crate::cards::powers::{ReplacePower, WarCryBuff};
        use crate::cards::run_rules::RunRules;
        use crate::cards::{HAND_SIZE, Kingdom, Refusal, lay_card, playable_somewhere};
        use crate::core::balance::Balance;
        use crate::core::sim::Sim;
        use crate::economy::Treasury;
        use crate::game::Scenario;
        use crate::rounds::enemy_choice::ChooseFaction;
        use crate::rounds::{RunPhase, StartBattle, WaveEnemy};
        use crate::units::Team;
        use crate::units::combat::Health;

        const GRAVEYARD_LOT: Lot = Lot::new(0, 0);

        fn planning(return_chance: f32) -> Sim {
            let mut sim = Sim::build(Scenario::NewRun, |balance| {
                balance.cards.legendary_return_chance = return_chance;
            });
            sim.step();
            sim.close_the_court();
            sim.world_mut().resource_mut::<Treasury>().gold = 10_000;
            sim
        }

        fn phase(sim: &Sim) -> RunPhase {
            *sim.world().resource::<State<RunPhase>>().get()
        }

        fn send<M: Message>(sim: &mut Sim, message: M) {
            sim.world_mut().write_message(message);
            sim.step();
            sim.step();
        }

        fn give_hand(sim: &mut Sim, cards: &[CardId]) {
            *sim.world_mut().resource_mut::<Hand>() = Hand::dealt(cards.to_vec());
        }

        fn play(sim: &mut Sim, slot_in_hand: usize, lot: Option<Lot>) {
            send(sim, PlayCard { slot_in_hand, lot });
        }

        fn hand(sim: &Sim) -> Hand {
            sim.resource::<Hand>()
        }

        fn complete_the_legion(sim: &mut Sim) {
            give_hand(sim, &[CardId::Graveyard, CardId::ExplosiveDeath]);
            play(sim, 0, Some(GRAVEYARD_LOT));
            play(sim, 1, None);
            assert_eq!(hand(sim).cards().count(), 0);
        }

        fn start_battle(sim: &mut Sim) {
            send(sim, StartBattle);
            assert_eq!(phase(sim), RunPhase::Battle);
        }

        fn next_planning(sim: &mut Sim) {
            reach_spoils(sim);
            sim.world_mut().write_message(ChooseFaction { option: 0 });
            assert!(sim.run_until(2.0, |sim| phase(sim) == RunPhase::Planning));
            sim.world_mut().resource_mut::<Treasury>().gold = 10_000;
        }

        fn reach_spoils(sim: &mut Sim) {
            start_battle(sim);
            let cleared = sim.run_until(120.0, |sim| {
                let enemies: Vec<Entity> = sim
                    .world_mut()
                    .query_filtered::<Entity, With<WaveEnemy>>()
                    .iter(sim.world())
                    .collect();
                for enemy in enemies {
                    sim.edit::<Health>(enemy, |health| health.current = 0.0);
                }
                phase(sim) == RunPhase::Spoils
            });
            assert!(cleared);
        }

        fn ring_troops(sim: &mut Sim) -> Vec<Entity> {
            sim.world_mut()
                .query::<(Entity, &Team, &SquadMember)>()
                .iter(sim.world())
                .filter(|(_, team, member)| **team == Team::Player && member.lot == Lot::new(1, 1))
                .map(|(entity, ..)| entity)
                .collect()
        }

        #[test]
        fn completing_the_recipe_brings_the_legendary_as_a_fourth_card() {
            let mut sim = planning(0.0);
            complete_the_legion(&mut sim);
            next_planning(&mut sim);
            let dealt = hand(&sim);
            assert_eq!(dealt.cards().count(), HAND_SIZE + 1);
            assert_eq!(dealt.card(HAND_SIZE), Some(CardId::MartyrLegion.into()));
            assert_eq!(dealt.legendary(), Some(CardId::MartyrLegion.into()));
            assert!(
                sim.resource::<FusionRecord>()
                    .status(Fusion::MartyrLegion)
                    .offered
            );
        }

        #[test]
        fn the_fusion_is_discovered_when_its_legendary_reaches_the_hand() {
            let mut sim = planning(0.0);
            complete_the_legion(&mut sim);
            sim.step();
            assert!(!sim.resource::<Profile>().discovered(Fusion::MartyrLegion));
            next_planning(&mut sim);
            sim.step();
            let profile = sim.resource::<Profile>();
            assert_eq!(profile.discovered_fusions, [Fusion::MartyrLegion]);
        }

        #[test]
        fn rerolling_keeps_the_legendary_and_the_battle_takes_it_away() {
            let mut sim = planning(0.0);
            complete_the_legion(&mut sim);
            next_planning(&mut sim);
            send(&mut sim, RerollHand);
            let rerolled = hand(&sim);
            assert_eq!(rerolled.rerolls, 1);
            assert_eq!(rerolled.cards().count(), HAND_SIZE + 1);
            assert_eq!(rerolled.legendary(), Some(CardId::MartyrLegion.into()));
            start_battle(&mut sim);
            assert_eq!(hand(&sim).legendary(), None);
        }

        #[test]
        fn a_declined_legendary_returns_and_once_played_never_comes_back() {
            let mut sim = planning(1.0);
            complete_the_legion(&mut sim);
            next_planning(&mut sim);
            next_planning(&mut sim);
            let returned = hand(&sim);
            assert_eq!(returned.legendary(), Some(CardId::MartyrLegion.into()));
            play(&mut sim, HAND_SIZE, Some(GRAVEYARD_LOT));
            assert_eq!(
                sim.resource::<Board>().legendary(GRAVEYARD_LOT),
                Some(Fusion::MartyrLegion)
            );
            assert!(
                sim.resource::<FusionRecord>()
                    .status(Fusion::MartyrLegion)
                    .played
            );
            for _ in 0..3 {
                send(&mut sim, RerollHand);
                assert_eq!(hand(&sim).legendary(), None);
            }
            next_planning(&mut sim);
            assert_eq!(hand(&sim).legendary(), None);
            assert_eq!(hand(&sim).cards().count(), HAND_SIZE);
        }

        #[test]
        fn a_legendary_played_and_rerolled_in_the_same_step_is_not_dealt_again() {
            let mut sim = planning(1.0);
            complete_the_legion(&mut sim);
            next_planning(&mut sim);
            assert_eq!(hand(&sim).legendary(), Some(CardId::MartyrLegion.into()));
            sim.world_mut().write_message(PlayCard {
                slot_in_hand: HAND_SIZE,
                lot: Some(GRAVEYARD_LOT),
            });
            send(&mut sim, RerollHand);
            assert_eq!(
                sim.resource::<Board>().legendary(GRAVEYARD_LOT),
                Some(Fusion::MartyrLegion)
            );
            assert_eq!(hand(&sim).legendary(), None);
        }

        #[test]
        fn the_legendary_is_refused_on_a_lot_without_a_graveyard() {
            let mut sim = planning(0.0);
            complete_the_legion(&mut sim);
            sim.world_mut()
                .resource_mut::<Board>()
                .place_upgrade(Lot::new(2, 2), UpgradeKind::Forge);
            give_hand(&mut sim, &[CardId::MartyrLegion]);
            let gold = sim.resource::<Treasury>().gold;
            let center = sim.resource::<Board>().center();
            for lot in [
                Some(center),
                Some(Lot::new(2, 2)),
                Some(Lot::new(0, 2)),
                None,
            ] {
                play(&mut sim, 0, lot);
                assert_eq!(
                    hand(&sim).card(0),
                    Some(CardId::MartyrLegion.into()),
                    "{lot:?}"
                );
            }
            assert_eq!(sim.resource::<Treasury>().gold, gold);
            assert_eq!(sim.resource::<Board>().legendary(GRAVEYARD_LOT), None);
            play(&mut sim, 0, Some(GRAVEYARD_LOT));
            assert_eq!(hand(&sim).card(0), None);
            let price = sim
                .resource::<crate::core::balance::Balance>()
                .cards
                .prices
                .legendary;
            assert_eq!(sim.resource::<Treasury>().gold, gold - price);
        }

        const INGREDIENT_LOT: Lot = Lot::new(0, 0);
        const HELPER_LOT: Lot = Lot::new(0, 1);
        const SPARE_LOT: Lot = Lot::new(2, 0);
        const ROW_LOTS: [Lot; 3] = [INGREDIENT_LOT, Lot::new(1, 0), SPARE_LOT];

        fn ripe(kind: ConstructionKind) -> Construction {
            match specialization_options(kind) {
                Some(options) => Construction::specialized(kind, options[0]),
                None => Construction::at_level(kind, MAX_CARD_LEVEL),
            }
        }

        fn gather(sim: &mut Sim, fusion: Fusion) {
            for ingredient in fusion.recipe().ingredients {
                let lot = match *ingredient == fusion.recipe().transformed {
                    true => INGREDIENT_LOT,
                    false => HELPER_LOT,
                };
                match *ingredient {
                    Ingredient::Construction(kind) => {
                        sim.world_mut()
                            .resource_mut::<Board>()
                            .place(lot, ripe(kind));
                    }
                    Ingredient::Doctrine(doctrine) => {
                        sim.world_mut()
                            .resource_mut::<Board>()
                            .place(lot, following(doctrine, true));
                    }
                    Ingredient::Upgrade(kind) => {
                        sim.world_mut()
                            .resource_mut::<Board>()
                            .place_upgrade(lot, kind);
                    }
                    Ingredient::Plan(plan) => {
                        assert_eq!(plan, PlanKind::Row);
                        let mut board = sim.world_mut().resource_mut::<Board>();
                        for lot in ROW_LOTS {
                            board.place(lot, Construction::new(ConstructionKind::Archery));
                        }
                    }
                    Ingredient::Decree(decree) => {
                        sim.world_mut().resource_mut::<Decrees>().enact(decree);
                    }
                    Ingredient::Power(card) => {
                        let slots = sim
                            .resource::<crate::core::balance::Balance>()
                            .cards
                            .max_power_slots;
                        sim.world_mut()
                            .resource_mut::<PlayerCards>()
                            .collection
                            .take_power(card, slots);
                    }
                }
            }
            sim.step();
        }

        fn squad_of(sim: &mut Sim, lot: Lot) -> Vec<Entity> {
            sim.world_mut()
                .query::<(Entity, &Team, &SquadMember)>()
                .iter(sim.world())
                .filter(|(_, team, member)| **team == Team::Player && member.lot == lot)
                .map(|(entity, ..)| entity)
                .collect()
        }

        const NEW_FUSIONS: [Fusion; 12] = [
            Fusion::HorizonSpears,
            Fusion::Bastille,
            Fusion::Citadel,
            Fusion::HolyBulwark,
            Fusion::WarDrums,
            Fusion::Inferno,
            Fusion::StormEye,
            Fusion::Renegades,
            Fusion::WildsTower,
            Fusion::BoneEngine,
            Fusion::RuinForge,
            Fusion::BrothersInArms,
        ];

        fn row_with_a_veteran(sim: &mut Sim) {
            let mut board = sim.world_mut().resource_mut::<Board>();
            for lot in ROW_LOTS {
                board.place(lot, Construction::new(ConstructionKind::Archery));
            }
            board.place(SPARE_LOT, ripe(ConstructionKind::Archery));
            sim.world_mut()
                .resource_mut::<Decrees>()
                .enact(Decree::Vanguard);
        }

        fn refusal(sim: &Sim) -> Option<Refusal> {
            let board = sim.resource::<Board>();
            let decrees = sim.resource::<Decrees>();
            let cards = sim.resource::<PlayerCards>();
            let kingdom = Kingdom {
                board: &board,
                collection: &cards.collection,
                decrees: &decrees,
                castle_wounded: false,
                rules: RunRules::STANDARD,
                dawn: crate::rounds::second_dawn::SecondDawn::default(),
            };
            playable_somewhere(Fusion::BrothersInArms.card(), &kingdom).err()
        }

        #[test]
        fn the_smallest_of_the_brotherhood_brings_the_squad_of_the_largest() {
            let sizes = |sim: &mut Sim| {
                start_battle(sim);
                ROW_LOTS.map(|lot| squad_of(sim, lot).len())
            };
            let mut plain = planning(0.0);
            row_with_a_veteran(&mut plain);
            let [small, _, large] = sizes(&mut plain);
            assert!(small < large);
            let mut sim = planning(0.0);
            row_with_a_veteran(&mut sim);
            give_hand(&mut sim, &[CardId::BrothersInArms]);
            play(&mut sim, 0, Some(ROW_LOTS[1]));
            let board = sim.resource::<Board>();
            assert_eq!(board.legendary(ROW_LOTS[1]), Some(Fusion::BrothersInArms));
            assert_eq!(sizes(&mut sim), [large, large, large]);
        }

        #[test]
        fn breaking_the_row_dims_the_legendary_and_redoing_it_frees_the_play() {
            let mut sim = planning(0.0);
            row_with_a_veteran(&mut sim);
            give_hand(&mut sim, &[CardId::BrothersInArms]);
            assert_eq!(refusal(&sim), None);
            let away = Lot::new(2, 2);
            let swap = |sim: &mut Sim| {
                send(
                    sim,
                    MoveConstruction {
                        from: SPARE_LOT,
                        to: away,
                    },
                );
            };
            swap(&mut sim);
            assert_eq!(refusal(&sim), Some(Refusal::NeedsRow));
            assert_eq!(Refusal::NeedsRow.label(), "Falta a Fileira");
            play(&mut sim, 0, Some(ROW_LOTS[0]));
            assert_eq!(hand(&sim).card(0), Some(CardId::BrothersInArms.into()));
            send(
                &mut sim,
                MoveConstruction {
                    from: away,
                    to: SPARE_LOT,
                },
            );
            assert_eq!(refusal(&sim), None);
            play(&mut sim, 0, Some(ROW_LOTS[0]));
            assert_eq!(hand(&sim).card(0), None);
            let level = |sim: &Sim| {
                let board = sim.resource::<Board>();
                fighting_level(&board, ROW_LOTS[1], &Balance::default().board.plans)
            };
            assert_eq!(level(&sim), Some(MAX_CARD_LEVEL));
            swap(&mut sim);
            assert_eq!(level(&sim), Some(1));
        }

        #[test]
        fn a_row_already_full_of_legendaries_says_so() {
            let mut sim = planning(0.0);
            row_with_a_veteran(&mut sim);
            for lot in ROW_LOTS {
                sim.world_mut()
                    .resource_mut::<Board>()
                    .transform(lot, Fusion::EternalRain);
            }
            assert_eq!(refusal(&sim), Some(Refusal::RowTransformed));
        }

        #[test]
        fn holding_the_card_that_completes_the_row_lights_the_hint_and_the_play_brings_it() {
            let mut sim = planning(0.0);
            sim.world_mut()
                .resource_mut::<Decrees>()
                .enact(Decree::Vanguard);
            for lot in &ROW_LOTS[..2] {
                sim.world_mut()
                    .resource_mut::<Board>()
                    .place(*lot, Construction::new(ConstructionKind::Archery));
            }
            give_hand(&mut sim, &[CardId::Archery]);
            let board = sim.resource::<Board>();
            let changes = foresee(&board, |next| lay_card(next, CardId::Archery, SPARE_LOT));
            assert_eq!(changes.formed[0].kind, PlanKind::Row);
            let progress = fusion_progress(
                &board,
                &sim.resource::<Decrees>(),
                &sim.resource::<PlayerCards>().collection,
            );
            let record = sim.resource::<FusionRecord>();
            assert!(plan_hint(PlanKind::Row, &progress, &[], &record).completes);
            play(&mut sim, 0, Some(SPARE_LOT));
            next_planning(&mut sim);
            assert_eq!(hand(&sim).legendary(), Some(CardId::BrothersInArms.into()));
        }

        #[test]
        fn each_new_recipe_brings_its_legendary_and_follows_the_old_rules() {
            for fusion in NEW_FUSIONS {
                let mut sim = planning(1.0);
                gather(&mut sim, fusion);
                assert_eq!(hand(&sim).legendary(), None, "{fusion:?}");
                next_planning(&mut sim);
                sim.step();
                let dealt = hand(&sim);
                assert_eq!(dealt.cards().count(), HAND_SIZE + 1, "{fusion:?}");
                assert_eq!(
                    dealt.card(HAND_SIZE),
                    Some(fusion.card().into()),
                    "{fusion:?}"
                );
                assert!(sim.resource::<Profile>().discovered(fusion), "{fusion:?}");
                send(&mut sim, RerollHand);
                assert_eq!(
                    hand(&sim).legendary(),
                    Some(fusion.card().into()),
                    "{fusion:?}"
                );
                next_planning(&mut sim);
                assert_eq!(
                    hand(&sim).legendary(),
                    Some(fusion.card().into()),
                    "{fusion:?}"
                );
                let board = sim.resource::<Board>();
                assert_eq!(
                    crate::ui::hand_view::valid_lots(fusion.card(), &board),
                    match fusion {
                        Fusion::BrothersInArms => ROW_LOTS.to_vec(),
                        _ => vec![INGREDIENT_LOT],
                    },
                    "{fusion:?}"
                );
                play(&mut sim, HAND_SIZE, Some(HELPER_LOT));
                assert_eq!(
                    hand(&sim).legendary(),
                    Some(fusion.card().into()),
                    "{fusion:?}"
                );
                play(&mut sim, HAND_SIZE, Some(INGREDIENT_LOT));
                let board = sim.resource::<Board>();
                assert_eq!(board.legendary(INGREDIENT_LOT), Some(fusion), "{fusion:?}");
                assert!(sim.resource::<FusionRecord>().status(fusion).played);
                next_planning(&mut sim);
                assert_eq!(hand(&sim).legendary(), None, "{fusion:?}");
            }
        }

        #[test]
        fn the_yellow_set_hints_the_wilds_tower_with_a_ripe_tower() {
            use crate::cards::faction::faction_set;
            use crate::units::Faction;
            use bevy::ecs::system::SystemState;
            let mut sim = planning(0.0);
            sim.world_mut()
                .resource_mut::<Board>()
                .place(INGREDIENT_LOT, ripe(ConstructionKind::Tower));
            let hinted = |sim: &mut Sim| {
                let mut state = SystemState::<(FusionSight, Res<Board>)>::new(sim.world_mut());
                let (sight, board) = state.get(sim.world()).expect("as dicas");
                [
                    Faction::Red,
                    Faction::Yellow,
                    Faction::Purple,
                    Faction::Black,
                ]
                .map(|faction| {
                    faction_set(faction)
                        .into_iter()
                        .filter_map(|card| Some((card, sight.card_hint(card, &board)?)))
                        .collect::<Vec<_>>()
                })
            };
            let only_yellow = |hint| [vec![], vec![(CardId::Clearing, hint)], vec![], vec![]];
            assert_eq!(hinted(&mut sim), only_yellow(FusionHint::Glow));
            sim.world_mut()
                .resource_mut::<Profile>()
                .discover(Fusion::WildsTower);
            let known = FusionHint::CombinesWith(Fusion::WildsTower);
            assert_eq!(hinted(&mut sim)[1][0], (CardId::Clearing, known));
            sim.world_mut()
                .resource_mut::<Decrees>()
                .enact(Decree::Clearing);
            give_hand(&mut sim, &[CardId::WildsTower]);
            play(&mut sim, 0, Some(INGREDIENT_LOT));
            assert!(hinted(&mut sim).iter().all(Vec::is_empty));
        }

        #[test]
        fn a_lot_with_a_legendary_refuses_another_and_still_counts_as_ingredient() {
            let mut sim = planning(0.0);
            gather(&mut sim, Fusion::HorizonSpears);
            {
                let mut board = sim.world_mut().resource_mut::<Board>();
                assert!(board.transform(INGREDIENT_LOT, Fusion::IronFortress));
                board.place(
                    SPARE_LOT,
                    Construction::at_level(ConstructionKind::Lancery, 2),
                );
            }
            let board = sim.resource::<Board>();
            let decrees = sim.resource::<Decrees>();
            assert!(
                fusion_progress(&board, &decrees, &CardCollection::default())
                    .complete
                    .contains(&Fusion::HorizonSpears)
            );
            next_planning(&mut sim);
            assert_eq!(
                hand(&sim).card(HAND_SIZE),
                Some(CardId::HorizonSpears.into())
            );
            let board = sim.resource::<Board>();
            assert!(crate::ui::hand_view::valid_lots(CardId::HorizonSpears, &board).is_empty());
            for refused in [INGREDIENT_LOT, SPARE_LOT] {
                play(&mut sim, HAND_SIZE, Some(refused));
                assert_eq!(hand(&sim).legendary(), Some(CardId::HorizonSpears.into()));
            }
            assert_eq!(
                sim.resource::<Board>().legendary(INGREDIENT_LOT),
                Some(Fusion::IronFortress)
            );
            sim.world_mut()
                .resource_mut::<Board>()
                .place(SPARE_LOT, ripe(ConstructionKind::Lancery));
            let board = sim.resource::<Board>();
            assert_eq!(
                crate::ui::hand_view::valid_lots(CardId::HorizonSpears, &board),
                vec![SPARE_LOT]
            );
            play(&mut sim, HAND_SIZE, Some(SPARE_LOT));
            let board = sim.resource::<Board>();
            assert_eq!(board.legendary(SPARE_LOT), Some(Fusion::HorizonSpears));
            assert_eq!(board.legendary(INGREDIENT_LOT), Some(Fusion::IronFortress));
        }

        fn transformed(fusion: Fusion) -> Sim {
            let mut sim = planning(0.0);
            gather(&mut sim, fusion);
            give_hand(&mut sim, &[fusion.card()]);
            play(&mut sim, 0, Some(INGREDIENT_LOT));
            assert_eq!(
                sim.resource::<Board>().legendary(INGREDIENT_LOT),
                Some(fusion)
            );
            sim
        }

        #[test]
        fn the_horizon_spears_arm_only_the_squad_of_the_transformed_lancery() {
            use crate::board::legendaries::HorizonSpear;
            let mut sim = transformed(Fusion::HorizonSpears);
            sim.world_mut()
                .resource_mut::<Board>()
                .place(SPARE_LOT, ripe(ConstructionKind::Lancery));
            start_battle(&mut sim);
            sim.step();
            let armed = squad_of(&mut sim, INGREDIENT_LOT);
            let plain = squad_of(&mut sim, SPARE_LOT);
            assert!(!armed.is_empty() && !plain.is_empty());
            assert!(armed.iter().all(|troop| sim.has::<HorizonSpear>(*troop)));
            assert!(plain.iter().all(|troop| !sim.has::<HorizonSpear>(*troop)));
        }

        #[test]
        fn the_transformed_construction_keeps_level_specialization_doctrine_and_apex() {
            for (fusion, doctrine) in [
                (Fusion::Inferno, Doctrine::Furnace),
                (Fusion::StormEye, Doctrine::HeatedAim),
            ] {
                let sim = transformed(fusion);
                let board = sim.resource::<Board>();
                assert_eq!(
                    board.construction(INGREDIENT_LOT),
                    Some(Construction {
                        legendary: Some(fusion),
                        ..following(doctrine, true)
                    })
                );
            }
        }

        #[test]
        fn the_bastille_arms_only_the_transformed_tower() {
            use crate::board::BoardBuilding;
            use crate::buildings::tower::Barrage;
            let mut sim = transformed(Fusion::Bastille);
            sim.world_mut()
                .resource_mut::<Board>()
                .place(SPARE_LOT, ripe(ConstructionKind::Tower));
            sim.step();
            sim.step();
            let towers: Vec<(Lot, bool)> = sim
                .world_mut()
                .query::<(&BoardBuilding, Has<Barrage>)>()
                .iter(sim.world())
                .filter(|(building, _)| building.construction.kind == ConstructionKind::Tower)
                .map(|(building, barrage)| (building.lot, barrage))
                .collect();
            assert_eq!(towers.len(), 2);
            for (lot, barrage) in towers {
                assert_eq!(barrage, lot == INGREDIENT_LOT, "{lot:?}");
            }
        }

        #[test]
        fn the_citadel_fields_the_squads_in_its_area_twice_over() {
            let inside = Lot::new(1, 0);
            let squad = |fusion: Option<Fusion>| {
                let mut sim = match fusion {
                    Some(fusion) => transformed(fusion),
                    None => {
                        let mut sim = planning(0.0);
                        gather(&mut sim, Fusion::Citadel);
                        sim
                    }
                };
                sim.world_mut()
                    .resource_mut::<Board>()
                    .place(inside, Construction::new(ConstructionKind::Lancery));
                start_battle(&mut sim);
                sim.step();
                let center = sim.resource::<Board>().center();
                (
                    squad_of(&mut sim, inside).len(),
                    squad_of(&mut sim, center).len(),
                )
            };
            assert_eq!(squad(None), (7, 4));
            assert_eq!(squad(Some(Fusion::Citadel)), (14, 4));
        }

        #[test]
        fn the_holy_bulwark_unbinds_the_shield_of_the_troops_in_its_column() {
            use crate::units::shield::Shield;
            let mut sim = transformed(Fusion::HolyBulwark);
            let column = Lot::new(0, 2);
            sim.world_mut()
                .resource_mut::<Board>()
                .place(column, Construction::new(ConstructionKind::Barracks));
            start_battle(&mut sim);
            sim.step();
            let center = sim.resource::<Board>().center();
            let boundless = |sim: &mut Sim, lot: Lot| -> Vec<bool> {
                squad_of(sim, lot)
                    .into_iter()
                    .map(|troop| sim.get::<Shield>(troop).boundless)
                    .collect()
            };
            let inside = boundless(&mut sim, column);
            let outside = boundless(&mut sim, center);
            assert!(!inside.is_empty() && !outside.is_empty());
            assert!(inside.into_iter().all(|free| free));
            assert!(outside.into_iter().all(|free| !free));
        }

        const ROW_LOT: Lot = Lot::new(1, 0);

        fn power_slots(sim: &Sim) -> Vec<(CardId, u32)> {
            sim.resource::<PlayerCards>()
                .collection
                .powers()
                .iter()
                .map(|slot| (slot.card, slot.uses_per_round))
                .collect()
        }

        fn drummed(sim: &mut Sim, lot: Lot) -> Vec<bool> {
            squad_of(sim, lot)
                .into_iter()
                .filter(|troop| sim.is_alive(*troop))
                .map(|troop| sim.has::<WarCryBuff>(troop))
                .collect()
        }

        fn fortify_everyone(sim: &mut Sim) {
            let units: Vec<Entity> = sim
                .world_mut()
                .query_filtered::<Entity, With<Health>>()
                .iter(sim.world())
                .collect();
            for unit in units {
                sim.edit::<Health>(unit, |health| {
                    health.max = 1_000_000.0;
                    health.current = 1_000_000.0;
                });
            }
        }

        #[test]
        fn a_banner_and_the_war_cry_in_a_power_slot_bring_the_war_drums() {
            let mut sim = planning(0.0);
            sim.world_mut()
                .resource_mut::<Board>()
                .place_upgrade(INGREDIENT_LOT, UpgradeKind::Banner);
            next_planning(&mut sim);
            assert_eq!(hand(&sim).legendary(), None);
            give_hand(&mut sim, &[CardId::WarCry, CardId::WarCry]);
            play(&mut sim, 0, None);
            play(&mut sim, 1, None);
            let slots = power_slots(&sim);
            assert_eq!(slots, [(CardId::WarCry, 2)]);
            assert_eq!(hand(&sim).legendary(), None);
            next_planning(&mut sim);
            sim.step();
            assert_eq!(hand(&sim).card(HAND_SIZE), Some(CardId::WarDrums.into()));
            assert!(sim.resource::<Profile>().discovered(Fusion::WarDrums));
            let board = sim.resource::<Board>();
            assert_eq!(
                crate::ui::hand_view::valid_lots(CardId::WarDrums, &board),
                vec![INGREDIENT_LOT]
            );
            play(&mut sim, HAND_SIZE, Some(INGREDIENT_LOT));
            assert_eq!(
                sim.resource::<Board>().legendary(INGREDIENT_LOT),
                Some(Fusion::WarDrums)
            );
            assert_eq!(power_slots(&sim), slots);
            assert!(
                sim.resource::<FusionRecord>()
                    .status(Fusion::WarDrums)
                    .played
            );
            next_planning(&mut sim);
            assert_eq!(hand(&sim).legendary(), None);
            assert_eq!(power_slots(&sim), slots);
        }

        #[test]
        fn the_offered_war_drums_wait_in_the_hand_for_the_discarded_power() {
            let mut sim = planning(0.0);
            sim.world_mut()
                .resource_mut::<Board>()
                .place_upgrade(INGREDIENT_LOT, UpgradeKind::Banner);
            let slots = sim
                .resource::<crate::core::balance::Balance>()
                .cards
                .max_power_slots;
            {
                let mut cards = sim.world_mut().resource_mut::<PlayerCards>();
                for power in [
                    CardId::WarCry,
                    CardId::ArrowRain,
                    CardId::DivineHeal,
                    CardId::Wildfire,
                ] {
                    cards.collection.take_power(power, slots);
                }
            }
            next_planning(&mut sim);
            assert_eq!(hand(&sim).card(HAND_SIZE), Some(CardId::WarDrums.into()));
            sim.world_mut().resource_mut::<Hand>().slots[0] = Some(CardId::Explosion.into());
            send(
                &mut sim,
                ReplacePower {
                    slot_in_hand: 0,
                    discard: 0,
                },
            );
            assert_eq!(power_slots(&sim)[0].0, CardId::Explosion);
            assert_eq!(hand(&sim).legendary(), Some(CardId::WarDrums.into()));
            send(&mut sim, RerollHand);
            assert_eq!(hand(&sim).legendary(), Some(CardId::WarDrums.into()));
            play(&mut sim, HAND_SIZE, Some(INGREDIENT_LOT));
            assert_eq!(sim.resource::<Board>().legendary(INGREDIENT_LOT), None);
            sim.world_mut().resource_mut::<Hand>().slots[0] = Some(CardId::WarCry.into());
            send(
                &mut sim,
                ReplacePower {
                    slot_in_hand: 0,
                    discard: 0,
                },
            );
            play(&mut sim, HAND_SIZE, Some(INGREDIENT_LOT));
            assert_eq!(
                sim.resource::<Board>().legendary(INGREDIENT_LOT),
                Some(Fusion::WarDrums)
            );
        }

        #[test]
        fn the_war_drums_are_not_offered_again_once_the_power_is_gone() {
            let mut sim = planning(1.0);
            sim.world_mut()
                .resource_mut::<Board>()
                .place_upgrade(INGREDIENT_LOT, UpgradeKind::Banner);
            let slots = sim
                .resource::<crate::core::balance::Balance>()
                .cards
                .max_power_slots;
            sim.world_mut()
                .resource_mut::<PlayerCards>()
                .collection
                .take_power(CardId::WarCry, slots);
            next_planning(&mut sim);
            assert_eq!(hand(&sim).legendary(), Some(CardId::WarDrums.into()));
            sim.world_mut()
                .resource_mut::<PlayerCards>()
                .collection
                .replace_power(0, CardId::Explosion);
            next_planning(&mut sim);
            assert_eq!(hand(&sim).legendary(), None);
        }

        #[test]
        fn the_row_of_the_war_drums_fights_under_the_war_cry_from_the_cry_to_the_end() {
            use crate::units::battle_cry::{BattleStage, HoldBattleCry};
            let mut sim = transformed(Fusion::WarDrums);
            sim.world_mut()
                .resource_mut::<Board>()
                .place(ROW_LOT, Construction::new(ConstructionKind::Barracks));
            sim.world_mut().insert_resource(HoldBattleCry);
            start_battle(&mut sim);
            sim.run_secs(1.0);
            let center = sim.resource::<Board>().center();
            let waiting = drummed(&mut sim, ROW_LOT);
            assert!(!waiting.is_empty());
            assert!(waiting.into_iter().all(|buffed| !buffed));
            sim.world_mut().remove_resource::<HoldBattleCry>();
            fortify_everyone(&mut sim);
            assert!(sim.run_until(12.0, |sim| { !sim.resource::<BattleStage>().is_forming() }));
            sim.step();
            sim.step();
            for _ in 0..13 {
                fortify_everyone(&mut sim);
                sim.run_secs(1.0);
                assert_eq!(phase(&sim), RunPhase::Battle);
                let inside = drummed(&mut sim, ROW_LOT);
                let outside = drummed(&mut sim, center);
                assert!(!inside.is_empty() && !outside.is_empty());
                assert!(inside.into_iter().all(|buffed| buffed));
                assert!(outside.into_iter().all(|buffed| !buffed));
            }
        }

        #[test]
        fn casting_the_war_cry_does_not_cut_the_drums_short() {
            use crate::cards::powers::UsePower;
            let mut sim = transformed(Fusion::WarDrums);
            sim.world_mut()
                .resource_mut::<Board>()
                .place(ROW_LOT, Construction::new(ConstructionKind::Barracks));
            start_battle(&mut sim);
            let center = sim.resource::<Board>().center();
            assert!(sim.run_until(12.0, |sim| {
                drummed(sim, ROW_LOT).into_iter().any(|buffed| buffed)
            }));
            fortify_everyone(&mut sim);
            send(
                &mut sim,
                UsePower {
                    slot: 0,
                    target: None,
                },
            );
            assert!(drummed(&mut sim, center).into_iter().all(|buffed| buffed));
            for _ in 0..12 {
                fortify_everyone(&mut sim);
                sim.run_secs(1.0);
            }
            assert_eq!(phase(&sim), RunPhase::Battle);
            let inside = drummed(&mut sim, ROW_LOT);
            let outside = drummed(&mut sim, center);
            assert!(!inside.is_empty() && !outside.is_empty());
            assert!(inside.into_iter().all(|buffed| buffed));
            assert!(outside.into_iter().all(|buffed| !buffed));
        }

        #[test]
        fn usury_stays_enacted_and_interest_passes_the_cap_after_the_kings_treasure() {
            let mut sim = planning(0.0);
            let market = Lot::new(0, 0);
            {
                let mut board = sim.world_mut().resource_mut::<Board>();
                board.place(market, Construction::at_level(ConstructionKind::Market, 3));
                board.place_upgrade(Lot::new(0, 1), UpgradeKind::Treasury);
            }
            give_hand(&mut sim, &[CardId::Usury, CardId::KingsTreasure]);
            play(&mut sim, 0, None);
            play(&mut sim, 1, Some(market));
            assert_eq!(
                sim.resource::<Board>().legendary(market),
                Some(Fusion::KingsTreasure)
            );
            assert!(sim.resource::<Decrees>().has(Decree::Usury));
            reach_spoils(&mut sim);
            let balance = sim.resource::<crate::core::balance::Balance>();
            let capped = balance.rounds.interest_base_cap
                + balance.rounds.interest_cap_per_round
                + balance.decrees.usury_interest_cap_bonus;
            let paid = sim.resource::<crate::economy::bounty::RoundGold>();
            assert!(paid.interest > capped, "{} <= {capped}", paid.interest);
            assert!(sim.resource::<Decrees>().has(Decree::Usury));
        }

        #[test]
        fn the_legion_brings_a_ring_troop_back_more_than_once() {
            let mut sim = planning(0.0);
            complete_the_legion(&mut sim);
            give_hand(&mut sim, &[CardId::MartyrLegion]);
            play(&mut sim, 0, Some(GRAVEYARD_LOT));
            start_battle(&mut sim);
            let troop = ring_troops(&mut sim)[0];
            assert_eq!(sim.get::<UpgradeBoost>(troop).revives, 3);
            for comeback in 1..=3 {
                sim.edit::<Health>(troop, |health| health.current = 0.0);
                sim.step();
                assert!(sim.is_alive(troop), "volta {comeback}");
                assert!(!sim.get::<Health>(troop).is_wounded());
            }
            sim.edit::<Health>(troop, |health| health.current = 0.0);
            sim.step();
            assert!(!sim.is_alive(troop));
        }
    }
}
