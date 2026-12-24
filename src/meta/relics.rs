use bevy::ecs::message::Messages;
use bevy::prelude::*;

use crate::board::refinements::offer_refinement;
use crate::board::{Board, Construction, Squad, set_starting_board};
use crate::cards::decrees::{Decrees, repeal_decrees};
use crate::cards::effects::PlayerCards;
use crate::cards::run_rules::run_rules;
use crate::core::balance::Balance;
use crate::core::rng::GameRng;
use crate::game::GameSet;
use crate::meta::loadout::RunLoadout;
use crate::meta::profile::Profile;
use crate::meta::trials::Trial;
use crate::meta::tribute::TributeOdds;
use crate::rounds::RunPhase;
use crate::rounds::restart::RunSetup;
use crate::ui::hand_view::CardArt;
use crate::units::combat::Health;
use crate::units::{Team, Unit};

pub const MAX_RELIC_SLOTS: usize = 3;
pub const SLOT_CREST: u32 = 3;

pub struct RelicsPlugin;

impl Plugin for RelicsPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<ToggleRelic>()
            .add_systems(OnEnter(RunPhase::Council), restore_last_equipped)
            .add_systems(
                Update,
                drop_unfit_relics.run_if(in_state(RunPhase::Council)),
            )
            .add_systems(PreUpdate, toggle_relics.run_if(on_message::<ToggleRelic>))
            .add_systems(
                RunSetup,
                (
                    grant_starting_decrees.after(repeal_decrees),
                    shape_starting_board.after(set_starting_board),
                    bless_powers,
                ),
            )
            .add_systems(FixedUpdate, fortify_new_troops.before(GameSet::Ai));
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum RelicRarity {
    Common,
    Rare,
    Legendary,
}

impl RelicRarity {
    pub fn label(self) -> &'static str {
        match self {
            Self::Common => "Comum",
            Self::Rare => "Rara",
            Self::Legendary => "Lendária",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RelicId {
    OldVault,
    ReinforcedWall,
    ScoutMap,
    OldBanner,
    Mill,
    RoyalSeal,
    FertileLands,
    Reliquary,
    UsurerPurse,
    MiserPact,
    GoldenChalice,
    Cornerstone,
    WarHorn,
}

impl RelicId {
    pub const ALL: [Self; 13] = [
        Self::OldVault,
        Self::ReinforcedWall,
        Self::ScoutMap,
        Self::OldBanner,
        Self::Mill,
        Self::RoyalSeal,
        Self::FertileLands,
        Self::Reliquary,
        Self::UsurerPurse,
        Self::MiserPact,
        Self::GoldenChalice,
        Self::Cornerstone,
        Self::WarHorn,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::OldVault => "old_vault",
            Self::ReinforcedWall => "reinforced_wall",
            Self::ScoutMap => "scout_map",
            Self::OldBanner => "old_banner",
            Self::Mill => "mill",
            Self::RoyalSeal => "royal_seal",
            Self::FertileLands => "fertile_lands",
            Self::Reliquary => "reliquary",
            Self::UsurerPurse => "usurer_purse",
            Self::MiserPact => "miser_pact",
            Self::GoldenChalice => "golden_chalice",
            Self::Cornerstone => "cornerstone",
            Self::WarHorn => "war_horn",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|relic| relic.key() == key)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::OldVault => "Cofre Antigo",
            Self::ReinforcedWall => "Muralha Reforçada",
            Self::ScoutMap => "Mapa do Batedor",
            Self::OldBanner => "Estandarte Velho",
            Self::Mill => "Moinho",
            Self::RoyalSeal => "Selo Real",
            Self::FertileLands => "Terras Férteis",
            Self::Reliquary => "Relicário",
            Self::UsurerPurse => "Bolsa do Usurário",
            Self::MiserPact => "Pacto do Avarento",
            Self::GoldenChalice => "Cálice Dourado",
            Self::Cornerstone => "Pedra Fundamental",
            Self::WarHorn => "Trombeta de Guerra",
        }
    }

    pub fn rarity(self) -> RelicRarity {
        match self {
            Self::OldVault
            | Self::ReinforcedWall
            | Self::ScoutMap
            | Self::OldBanner
            | Self::Mill => RelicRarity::Common,
            Self::RoyalSeal
            | Self::FertileLands
            | Self::Reliquary
            | Self::UsurerPurse
            | Self::MiserPact => RelicRarity::Rare,
            Self::GoldenChalice | Self::Cornerstone | Self::WarHorn => RelicRarity::Legendary,
        }
    }

    pub fn art(self) -> CardArt {
        match self {
            Self::OldVault => CardArt::frame(
                "tiny_swords/Terrain/Resources/Gold/Gold Stones/Gold Stone 6.png",
                [16.0, 16.0, 112.0, 112.0],
            ),
            Self::ReinforcedWall => {
                CardArt::image("tiny_swords/Buildings/Blue Buildings/Castle.png")
            }
            Self::ScoutMap => CardArt::frame(
                "tiny_swords/Units/Blue Units/Archer/Archer_Idle.png",
                [48.0, 40.0, 144.0, 152.0],
            ),
            Self::OldBanner => {
                CardArt::image("tiny_swords/UI Elements/UI Elements/Icons/Icon_06.png")
            }
            Self::Mill => CardArt::image("tiny_swords/Buildings/Blue Buildings/House3.png"),
            Self::RoyalSeal => {
                CardArt::image("tiny_swords/UI Elements/UI Elements/Icons/Icon_04.png")
            }
            Self::FertileLands => CardArt::frame(
                "tiny_swords/Terrain/Tileset/Tilemap_color1.png",
                [0.0, 0.0, 192.0, 192.0],
            ),
            Self::Reliquary => {
                CardArt::image("tiny_swords/Buildings/Yellow Buildings/Monastery.png")
            }
            Self::UsurerPurse => {
                CardArt::image("tiny_swords/Terrain/Resources/Gold/Gold Resource/Gold_Resource.png")
            }
            Self::MiserPact => CardArt::frame(
                "tiny_swords/Terrain/Resources/Gold/Gold Stones/Gold Stone 3_Highlight.png",
                [16.0, 16.0, 112.0, 112.0],
            ),
            Self::GoldenChalice => {
                CardArt::image("tiny_swords/UI Elements/UI Elements/Icons/Icon_03.png")
            }
            Self::Cornerstone => {
                CardArt::image("tiny_swords/Buildings/Yellow Buildings/Barracks.png")
            }
            Self::WarHorn => CardArt::frame(
                "tiny_swords/Units/Yellow Units/Warrior/Warrior_Idle.png",
                [48.0, 40.0, 144.0, 152.0],
            ),
        }
    }

    pub fn description(self, balance: &RelicBalance) -> String {
        match self {
            Self::OldVault => format!("Começa a run com +{} de ouro.", balance.starting_gold),
            Self::ReinforcedWall => format!(
                "O castelo tem +{} de vida máxima.",
                balance.castle_health.round() as u32
            ),
            Self::ScoutMap => match balance.free_rerolls {
                1 => "A 1ª troca de Mão de cada dia é grátis.".to_string(),
                n => format!("As {n} primeiras trocas de Mão de cada dia são grátis."),
            },
            Self::OldBanner => format!(
                "Suas tropas têm +{}% de vida.",
                (balance.troop_health * 100.0).round() as u32
            ),
            Self::Mill => format!("+{} de renda fixa no Espólio.", balance.round_income),
            Self::RoyalSeal => match balance.starting_decrees {
                1 => "Começa a run com 1 Decreto aleatório.".to_string(),
                n => format!("Começa a run com {n} Decretos aleatórios."),
            },
            Self::FertileLands => "O Tabuleiro começa com uma coluna a mais (4×3).".to_string(),
            Self::Reliquary => format!("Cada Poder tem +{} uso por dia.", balance.power_uses),
            Self::UsurerPurse => format!("O teto de Juros sobe +{} de ouro.", balance.interest_cap),
            Self::MiserPact => format!(
                "Juros ×{} no Espólio, mas sem renda fixa.",
                balance.interest_multiplier
            ),
            Self::GoldenChalice => format!("A Mão tem +{} carta.", balance.hand_cards),
            Self::Cornerstone => format!(
                "A construção inicial começa no nível {}.",
                balance.starting_level
            ),
            Self::WarHorn => format!("Cada Esquadrão tem +{} tropa.", balance.squad_troops),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct RelicBalance {
    pub starting_gold: u32,
    pub castle_health: f32,
    pub free_rerolls: u32,
    pub troop_health: f32,
    pub round_income: u32,
    pub starting_decrees: u32,
    pub board_expansions: u32,
    pub power_uses: u32,
    pub interest_cap: u32,
    pub interest_multiplier: u32,
    pub hand_cards: usize,
    pub starting_level: u8,
    pub squad_troops: u32,
    pub tribute: TributeOdds,
}

impl Default for RelicBalance {
    fn default() -> Self {
        Self {
            starting_gold: 40,
            castle_health: 500.0,
            free_rerolls: 1,
            troop_health: 0.15,
            round_income: 10,
            starting_decrees: 1,
            board_expansions: 1,
            power_uses: 1,
            interest_cap: 5,
            interest_multiplier: 2,
            hand_cards: 1,
            starting_level: 2,
            squad_troops: 1,
            tribute: TributeOdds::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RelicEffects {
    pub starting_gold: u32,
    pub castle_health: f32,
    pub free_rerolls: u32,
    pub troop_health: f32,
    pub round_income: u32,
    pub starting_decrees: u32,
    pub board_expansions: u32,
    pub power_uses: u32,
    pub interest_cap: u32,
    pub interest_multiplier: u32,
    pub without_fixed_income: bool,
    pub hand_cards: usize,
    pub starting_level: u8,
    pub squad_troops: u32,
}

impl Default for RelicEffects {
    fn default() -> Self {
        Self {
            starting_gold: 0,
            castle_health: 0.0,
            free_rerolls: 0,
            troop_health: 0.0,
            round_income: 0,
            starting_decrees: 0,
            board_expansions: 0,
            power_uses: 0,
            interest_cap: 0,
            interest_multiplier: 1,
            without_fixed_income: false,
            hand_cards: 0,
            starting_level: 0,
            squad_troops: 0,
        }
    }
}

impl RelicEffects {
    pub fn fixed_income(&self, base: u32) -> u32 {
        match self.without_fixed_income {
            true => 0,
            false => base + self.round_income,
        }
    }

    pub fn hand_size(&self, base: usize) -> usize {
        base + self.hand_cards
    }

    pub fn reinforced(&self, squad: Squad) -> Squad {
        Squad {
            size: squad.size + self.squad_troops,
            ..squad
        }
    }

    pub fn starting_construction(&self, construction: Construction) -> Construction {
        Construction {
            level: construction.level.max(self.starting_level),
            ..construction
        }
    }
}

pub fn relic_effects(relics: &[RelicId], balance: &RelicBalance) -> RelicEffects {
    relics
        .iter()
        .fold(RelicEffects::default(), |mut effects, relic| {
            match relic {
                RelicId::OldVault => effects.starting_gold += balance.starting_gold,
                RelicId::ReinforcedWall => effects.castle_health += balance.castle_health,
                RelicId::ScoutMap => effects.free_rerolls += balance.free_rerolls,
                RelicId::OldBanner => effects.troop_health += balance.troop_health,
                RelicId::Mill => effects.round_income += balance.round_income,
                RelicId::RoyalSeal => effects.starting_decrees += balance.starting_decrees,
                RelicId::FertileLands => effects.board_expansions += balance.board_expansions,
                RelicId::Reliquary => effects.power_uses += balance.power_uses,
                RelicId::UsurerPurse => effects.interest_cap += balance.interest_cap,
                RelicId::MiserPact => {
                    effects.interest_multiplier *= balance.interest_multiplier;
                    effects.without_fixed_income = true;
                }
                RelicId::GoldenChalice => effects.hand_cards += balance.hand_cards,
                RelicId::Cornerstone => {
                    effects.starting_level = effects.starting_level.max(balance.starting_level)
                }
                RelicId::WarHorn => effects.squad_troops += balance.squad_troops,
            }
            effects
        })
}

pub fn loadout_effects(loadout: &RunLoadout, balance: &Balance) -> RelicEffects {
    relic_effects(&loadout.relics, &balance.relics)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotMilestone {
    Start,
    FirstVictory,
    CrestVictory,
}

impl SlotMilestone {
    pub const ALL: [Self; MAX_RELIC_SLOTS] = [Self::Start, Self::FirstVictory, Self::CrestVictory];

    pub fn reached(self, profile: &Profile) -> bool {
        match self {
            Self::Start => true,
            Self::FirstVictory => profile.victories > 0,
            Self::CrestVictory => profile.best_crest_won >= Some(SLOT_CREST),
        }
    }

    pub fn condition(self) -> &'static str {
        match self {
            Self::Start => "Desde o início",
            Self::FirstVictory => "Vença uma run",
            Self::CrestVictory => "Vença no Brasão III",
        }
    }
}

pub fn relic_slots(profile: &Profile) -> usize {
    SlotMilestone::ALL
        .into_iter()
        .filter(|milestone| milestone.reached(profile))
        .count()
}

pub fn equippable(wanted: &[RelicId], owned: &[RelicId], slots: usize) -> Vec<RelicId> {
    let mut equipped: Vec<RelicId> = Vec::new();
    for relic in wanted {
        if owned.contains(relic) && !equipped.contains(relic) && equipped.len() < slots {
            equipped.push(*relic);
        }
    }
    equipped
}

pub fn toggle_equipped(
    equipped: &[RelicId],
    relic: RelicId,
    owned: &[RelicId],
    slots: usize,
) -> Vec<RelicId> {
    if equipped.contains(&relic) {
        return equipped.iter().copied().filter(|r| *r != relic).collect();
    }
    if !owned.contains(&relic) || slots == 0 {
        return equipped.to_vec();
    }
    let keep = equipped.len().min(slots - 1);
    let mut next: Vec<RelicId> = equipped[equipped.len() - keep..].to_vec();
    next.push(relic);
    next
}

pub fn relic_conflict(relic: RelicId, loadout: &RunLoadout) -> Option<&'static str> {
    match relic {
        RelicId::UsurerPurse | RelicId::MiserPact if loadout.rule().without_interest() => {
            Some("esta regra da Casa não tem Juros")
        }
        RelicId::RoyalSeal if loadout.trial == Some(Trial::Lawless) => {
            Some("esta Provação não tem Decretos")
        }
        _ => None,
    }
}

fn drop_unfit_relics(mut loadout: ResMut<RunLoadout>) {
    let unfit = |relic: &RelicId| relic_conflict(*relic, &loadout).is_some();
    if loadout.relics.iter().any(unfit) {
        let chosen = loadout.clone();
        loadout
            .relics
            .retain(|relic| relic_conflict(*relic, &chosen).is_none());
    }
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ToggleRelic(pub RelicId);

fn restore_last_equipped(profile: Res<Profile>, mut loadout: ResMut<RunLoadout>) {
    let relics = equippable(
        &profile.equipped_relics,
        &profile.relics,
        relic_slots(&profile),
    );
    if loadout.relics != relics {
        loadout.relics = relics;
    }
}

fn toggle_relics(world: &mut World) {
    let toggles: Vec<ToggleRelic> = world
        .resource_mut::<Messages<ToggleRelic>>()
        .drain()
        .collect();
    if *world.resource::<State<RunPhase>>().get() != RunPhase::Council {
        return;
    }
    let mut profile = world.resource::<Profile>().clone();
    let mut equipped = world.resource::<RunLoadout>().relics.clone();
    for ToggleRelic(relic) in toggles {
        if relic_conflict(relic, world.resource::<RunLoadout>()).is_some() {
            continue;
        }
        equipped = toggle_equipped(&equipped, relic, &profile.relics, relic_slots(&profile));
    }
    world.resource_mut::<RunLoadout>().relics = equipped.clone();
    if profile.equipped_relics != equipped {
        profile.equipped_relics = equipped;
        world.insert_resource(profile);
    }
}

pub(crate) fn grant_starting_decrees(
    balance: Res<Balance>,
    loadout: Res<RunLoadout>,
    mut rng: ResMut<GameRng>,
    mut decrees: ResMut<Decrees>,
) {
    let pool = run_rules(&loadout, &balance).decrees();
    if pool.is_empty() {
        return;
    }
    for _ in 0..loadout_effects(&loadout, &balance).starting_decrees {
        decrees.enact(pool[rng.below(pool.len())]);
    }
}

pub(crate) fn shape_starting_board(
    balance: Res<Balance>,
    loadout: Res<RunLoadout>,
    mut rng: ResMut<GameRng>,
    mut board: ResMut<Board>,
) {
    let effects = loadout_effects(&loadout, &balance);
    for _ in 0..effects.board_expansions {
        board.expand();
    }
    let raised: Vec<_> = board
        .constructions()
        .map(|(lot, construction)| {
            let raised = effects.starting_construction(construction);
            (lot, offer_refinement(raised, &mut rng))
        })
        .collect();
    for (lot, construction) in raised {
        if board.construction(lot) != Some(construction) {
            board.place(lot, construction);
        }
    }
}

fn bless_powers(
    balance: Res<Balance>,
    loadout: Res<RunLoadout>,
    cards: Option<ResMut<PlayerCards>>,
) {
    if let Some(mut cards) = cards {
        cards
            .collection
            .set_bonus_uses(loadout_effects(&loadout, &balance).power_uses);
    }
}

pub fn fortify_new_troops(
    balance: Res<Balance>,
    loadout: Res<RunLoadout>,
    mut troops: Query<(&Team, &mut Health), Added<Unit>>,
) {
    let bonus = loadout_effects(&loadout, &balance).troop_health;
    if bonus <= 0.0 {
        return;
    }
    for (team, mut health) in &mut troops {
        if *team == Team::Player {
            *health = Health::full(health.max * (1.0 + bonus));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::squad_for;
    use crate::board::squads::SquadMember;
    use crate::buildings::{Building, BuildingKind};
    use crate::cards::hand::{Hand, RerollHand};
    use crate::cards::seals::{Card, Seal};
    use crate::cards::{CardId, HAND_SIZE, PowerSlot};
    use crate::core::sim::Sim;
    use crate::economy::Treasury;
    use crate::economy::bounty::RoundGold;
    use crate::meta::house_rules::RuleVariant;
    use crate::meta::lineage::Lineage;
    use crate::meta::trials::ChooseTrial;
    use crate::rounds::run_effects::RunEffects;
    use crate::rounds::{RoundState, StartBattle};
    use crate::units::UnitKind;
    use bevy::prelude::IVec2;

    const ALL_RARITIES: [RelicRarity; 3] = [
        RelicRarity::Common,
        RelicRarity::Rare,
        RelicRarity::Legendary,
    ];

    #[test]
    fn every_relic_has_a_unique_key_name_and_art() {
        let balance = RelicBalance::default();
        for relic in RelicId::ALL {
            assert_eq!(RelicId::from_key(relic.key()), Some(relic));
            assert!(!relic.name().is_empty());
            assert!(relic.art().path.starts_with("tiny_swords/"));
            assert!(!relic.description(&balance).is_empty());
            let same_name = RelicId::ALL.iter().filter(|r| r.name() == relic.name());
            assert_eq!(same_name.count(), 1);
        }
        assert_eq!(RelicId::from_key("desconhecida"), None);
    }

    #[test]
    fn the_catalog_lists_commons_then_rares_then_legendaries() {
        let rarities: Vec<RelicRarity> = RelicId::ALL.iter().map(|r| r.rarity()).collect();
        let count = |rarity| rarities.iter().filter(|r| **r == rarity).count();
        assert_eq!(count(RelicRarity::Common), 5);
        assert_eq!(count(RelicRarity::Rare), 5);
        assert_eq!(count(RelicRarity::Legendary), 3);
        assert!(rarities.is_sorted());
        let labels: Vec<&str> = ALL_RARITIES.iter().map(|r| r.label()).collect();
        assert_eq!(labels, ["Comum", "Rara", "Lendária"]);
    }

    #[test]
    fn descriptions_follow_the_balance() {
        let balance = RelicBalance {
            starting_gold: 25,
            ..RelicBalance::default()
        };
        assert!(RelicId::OldVault.description(&balance).contains("+25"));
        assert!(RelicId::OldBanner.description(&balance).contains("+15%"));
    }

    #[test]
    fn effects_add_up_from_each_equipped_relic() {
        let balance = RelicBalance::default();
        assert_eq!(relic_effects(&[], &balance), RelicEffects::default());
        let effects = relic_effects(&[RelicId::OldVault, RelicId::Mill], &balance);
        assert_eq!(
            effects,
            RelicEffects {
                starting_gold: balance.starting_gold,
                round_income: balance.round_income,
                ..RelicEffects::default()
            }
        );
    }

    #[test]
    fn toggling_equips_owned_relics_up_to_the_slots() {
        use RelicId::*;
        let owned = [OldVault, Mill, ScoutMap];
        assert_eq!(toggle_equipped(&[], Mill, &owned, 1), vec![Mill]);
        assert_eq!(toggle_equipped(&[Mill], Mill, &owned, 1), vec![]);
        assert_eq!(
            toggle_equipped(&[Mill], OldVault, &owned, 1),
            vec![OldVault]
        );
        assert_eq!(toggle_equipped(&[], OldBanner, &owned, 1), vec![]);
        assert_eq!(
            toggle_equipped(&[Mill], OldVault, &owned, 2),
            vec![Mill, OldVault]
        );
        assert_eq!(
            toggle_equipped(&[Mill, OldVault], ScoutMap, &owned, 2),
            vec![OldVault, ScoutMap]
        );
        assert_eq!(toggle_equipped(&[], Mill, &owned, 0), vec![]);
    }

    #[test]
    fn equippable_keeps_only_owned_distinct_relics_that_fit() {
        use RelicId::*;
        let owned = [OldVault, Mill];
        assert_eq!(
            equippable(&[OldBanner, Mill, Mill, OldVault], &owned, 1),
            vec![Mill]
        );
        assert_eq!(
            equippable(&[Mill, OldVault], &owned, 3),
            vec![Mill, OldVault]
        );
    }

    #[test]
    fn slots_grow_with_the_first_victory_and_the_first_crest_three_victory() {
        let rookie = Profile::default();
        let winner = Profile {
            victories: 1,
            ..Profile::default()
        };
        let crest_two = Profile {
            best_crest_won: Some(2),
            ..winner.clone()
        };
        let crest_three = Profile {
            best_crest_won: Some(SLOT_CREST),
            ..winner.clone()
        };
        let crest_five = Profile {
            best_crest_won: Some(5),
            ..winner.clone()
        };
        assert_eq!(relic_slots(&rookie), 1);
        assert_eq!(relic_slots(&winner), 2);
        assert_eq!(relic_slots(&crest_two), 2);
        assert_eq!(relic_slots(&crest_three), MAX_RELIC_SLOTS);
        assert_eq!(relic_slots(&crest_five), MAX_RELIC_SLOTS);
        let reached: Vec<bool> = SlotMilestone::ALL
            .iter()
            .map(|milestone| milestone.reached(&winner))
            .collect();
        assert_eq!(reached, [true, true, false]);
        assert!(SlotMilestone::CrestVictory.condition().contains("III"));
    }

    #[test]
    fn miser_pact_trades_the_fixed_income_for_doubled_interest() {
        let balance = RelicBalance::default();
        let plain = RelicEffects::default();
        let miser = relic_effects(&[RelicId::MiserPact, RelicId::Mill], &balance);
        assert_eq!(plain.fixed_income(40), 40);
        assert_eq!(miser.fixed_income(40), 0);
        assert_eq!(plain.interest_multiplier, 1);
        assert_eq!(miser.interest_multiplier, 2);
    }

    #[test]
    fn a_relic_that_does_not_fit_leaves_the_run_and_cannot_be_equipped() {
        let mut sim = Sim::at_council();
        let profile = Profile {
            victories: 1,
            relics: vec![RelicId::RoyalSeal, RelicId::Mill],
            equipped_relics: vec![RelicId::RoyalSeal, RelicId::Mill],
            ..Profile::default()
        };
        sim.world_mut().resource_mut::<RunLoadout>().relics = profile.equipped_relics.clone();
        sim.world_mut().insert_resource(profile);
        sim.world_mut()
            .write_message(ChooseTrial(Some(Trial::Lawless)));
        sim.step();
        assert_eq!(sim.resource::<RunLoadout>().relics, [RelicId::Mill]);
        sim.world_mut()
            .write_message(ToggleRelic(RelicId::RoyalSeal));
        sim.step();
        assert_eq!(sim.resource::<RunLoadout>().relics, [RelicId::Mill]);
        sim.begin_run();
        assert_eq!(sim.resource::<Decrees>(), Decrees::default());
    }

    #[test]
    fn relics_of_interest_do_not_fit_a_house_without_interest() {
        let mut loadout = RunLoadout {
            lineage: Lineage::Coin,
            ..RunLoadout::default()
        };
        let unfit = |loadout: &RunLoadout| {
            RelicId::ALL
                .into_iter()
                .filter(|relic| relic_conflict(*relic, loadout).is_some())
                .collect::<Vec<_>>()
        };
        assert!(unfit(&loadout).is_empty());
        loadout.variant = RuleVariant::Alternative;
        assert_eq!(unfit(&loadout), [RelicId::UsurerPurse, RelicId::MiserPact]);
    }

    fn run_with(relics: &[RelicId]) -> Sim {
        let mut sim = Sim::at_council();
        sim.step();
        sim.world_mut().resource_mut::<RunLoadout>().relics = relics.to_vec();
        sim.begin_run();
        sim
    }

    fn castle_health(sim: &mut Sim) -> Health {
        let castle = sim
            .world_mut()
            .query::<(Entity, &Building)>()
            .iter(sim.world())
            .find(|(_, building)| building.kind == BuildingKind::Castle)
            .map(|(entity, _)| entity)
            .unwrap();
        sim.get::<Health>(castle)
    }

    #[test]
    fn relic_descriptions_speak_of_days() {
        let balance = RelicBalance {
            free_rerolls: 1,
            power_uses: 1,
            ..RelicBalance::default()
        };
        assert_eq!(
            RelicId::ScoutMap.description(&balance),
            "A 1ª troca de Mão de cada dia é grátis."
        );
        assert_eq!(
            RelicId::Reliquary.description(&balance),
            "Cada Poder tem +1 uso por dia."
        );
        let two_rerolls = RelicBalance {
            free_rerolls: 2,
            ..balance
        };
        assert_eq!(
            RelicId::ScoutMap.description(&two_rerolls),
            "As 2 primeiras trocas de Mão de cada dia são grátis."
        );
    }

    #[test]
    fn old_vault_starts_the_run_with_more_gold() {
        let sim = run_with(&[RelicId::OldVault]);
        let balance = sim.resource::<Balance>();
        assert_eq!(
            sim.resource::<Treasury>().gold,
            balance.starting_gold + balance.relics.starting_gold
        );
    }

    #[test]
    fn reinforced_wall_starts_the_run_with_a_sturdier_castle() {
        let mut plain = run_with(&[]);
        let mut walled = run_with(&[RelicId::ReinforcedWall]);
        let balance = plain.resource::<Balance>();
        let wall = castle_health(&mut walled);
        assert_eq!(castle_health(&mut plain).max, balance.castle.max_health);
        assert_eq!(
            wall,
            Health::full(balance.castle.max_health + balance.relics.castle_health)
        );
    }

    #[test]
    fn scout_map_makes_the_first_reroll_of_each_round_free() {
        let mut sim = run_with(&[RelicId::ScoutMap]);
        sim.step();
        let balance = sim.resource::<Balance>();
        let loadout = sim.resource::<RunLoadout>();
        let hand = sim.resource::<Hand>();
        assert_eq!(
            hand.reroll_price(&balance, &loadout, &RunEffects::default()),
            Some(0)
        );
        let gold = sim.resource::<Treasury>().gold;
        sim.world_mut().write_message(RerollHand);
        sim.run_secs(0.1);
        assert_eq!(sim.resource::<Treasury>().gold, gold);
        let hand = sim.resource::<Hand>();
        assert_eq!(hand.rerolls, 1);
        assert_eq!(
            hand.reroll_price(&balance, &loadout, &RunEffects::default()),
            run_with(&[]).resource::<Hand>().reroll_price(
                &balance,
                &RunLoadout::default(),
                &RunEffects::default()
            )
        );
    }

    #[test]
    fn old_banner_starts_the_run_with_hardier_troops() {
        let mut sim = run_with(&[RelicId::OldBanner]);
        let balance = sim.resource::<Balance>();
        let ally = sim.spawn_player(UnitKind::Warrior, IVec2::new(14, 10));
        let enemy = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(30, 10));
        sim.run_secs(0.1);
        let base = balance.combat(UnitKind::Warrior).max_health;
        assert_eq!(
            sim.get::<Health>(ally),
            Health::full(base * (1.0 + balance.relics.troop_health))
        );
        assert_eq!(sim.get::<Health>(enemy), Health::full(base));
    }

    fn reach_spoils(sim: &mut Sim) {
        sim.world_mut().write_message(StartBattle);
        let reached = sim.run_until(60.0, |sim| {
            let enemies: Vec<Entity> = sim
                .world_mut()
                .query_filtered::<Entity, With<crate::rounds::WaveEnemy>>()
                .iter(sim.world())
                .collect();
            for enemy in enemies {
                sim.edit::<Health>(enemy, |h| h.current = 0.0);
            }
            *sim.world().resource::<State<RunPhase>>().get() == RunPhase::Spoils
        });
        assert!(reached);
    }

    #[test]
    fn mill_raises_the_fixed_income_of_every_spoils() {
        let mut sim = run_with(&[RelicId::Mill]);
        let balance = sim.resource::<Balance>();
        reach_spoils(&mut sim);
        assert_eq!(
            sim.resource::<RoundGold>().income,
            balance.rounds.round_income + balance.relics.round_income
        );
        assert_eq!(sim.resource::<RoundState>().round, 1);
    }

    fn rich_spoils(relics: &[RelicId]) -> (RoundGold, Balance) {
        let mut sim = run_with(relics);
        sim.world_mut().resource_mut::<Treasury>().gold = 1000;
        reach_spoils(&mut sim);
        (sim.resource::<RoundGold>(), sim.resource::<Balance>())
    }

    #[test]
    fn usurer_purse_raises_the_interest_cap() {
        let (plain, balance) = rich_spoils(&[]);
        let (purse, _) = rich_spoils(&[RelicId::UsurerPurse]);
        let round_cap = balance.rounds.interest_base_cap + balance.rounds.interest_cap_per_round;
        assert_eq!(plain.interest, round_cap);
        assert_eq!(purse.interest, round_cap + balance.relics.interest_cap);
        assert_eq!(purse.income, plain.income);
    }

    #[test]
    fn miser_pact_doubles_the_interest_and_drops_the_fixed_income() {
        let (plain, balance) = rich_spoils(&[]);
        let (miser, _) = rich_spoils(&[RelicId::MiserPact]);
        assert_eq!(plain.income, balance.rounds.round_income);
        assert_eq!(miser.income, 0);
        assert_eq!(
            miser.interest,
            plain.interest * balance.relics.interest_multiplier
        );
    }

    #[test]
    fn royal_seal_starts_the_run_with_a_random_decree() {
        let plain = run_with(&[]);
        assert_eq!(plain.resource::<Decrees>().active().count(), 0);
        let sealed = run_with(&[RelicId::RoyalSeal]);
        let decrees = sealed.resource::<Decrees>();
        let enacted: u32 = decrees.active().map(|(_, count)| count).sum();
        assert_eq!(
            enacted,
            sealed.resource::<Balance>().relics.starting_decrees
        );
    }

    #[test]
    fn fertile_lands_start_the_run_on_a_four_by_three_board() {
        let plain = run_with(&[]);
        let fertile = run_with(&[RelicId::FertileLands]);
        let board = fertile.resource::<Board>();
        assert_eq!(plain.resource::<Board>().size(), UVec2::new(3, 3));
        assert_eq!(board.size(), UVec2::new(4, 3));
        let starting: Vec<_> = plain.resource::<Board>().constructions().collect();
        assert_eq!(board.constructions().collect::<Vec<_>>(), starting);
    }

    #[test]
    fn reliquary_gives_every_power_an_extra_use() {
        let mut sim = run_with(&[RelicId::Reliquary]);
        let slots = sim.resource::<Balance>().cards.max_power_slots;
        let extra = sim.resource::<Balance>().relics.power_uses;
        let mut cards = sim.world_mut().resource_mut::<PlayerCards>();
        cards.collection.take_power(CardId::WarCry, slots);
        cards.collection.take_power(CardId::WarCry, slots);
        cards.collection.take_power(CardId::ArrowRain, slots);
        let uses = [0, 1].map(|slot| cards.collection.uses_per_battle(slot));
        assert_eq!(uses, [2 + extra, 1 + extra]);
        let mut plain = run_with(&[]);
        let mut cards = plain.world_mut().resource_mut::<PlayerCards>();
        cards.collection.take_power(CardId::WarCry, slots);
        assert_eq!(cards.collection.uses_per_battle(0), 1);
    }

    #[test]
    fn the_use_of_the_reliquary_comes_after_the_top_of_five_and_is_not_a_copy() {
        let mut sim = run_with(&[RelicId::Reliquary]);
        let mut cards = sim.world_mut().resource_mut::<PlayerCards>();
        for _ in 0..8 {
            cards.collection.take_power(CardId::WarCry, 4);
        }
        let twin = Card::sealed(CardId::ArrowRain, Seal::Twin);
        cards.collection.take_power(twin, 4);
        let uses = [0, 1].map(|slot| cards.collection.uses_per_battle(slot));
        assert_eq!(uses, [6, 3]);
        let copies: Vec<u32> = cards
            .collection
            .powers()
            .iter()
            .map(PowerSlot::copies)
            .collect();
        assert_eq!(copies, [8, 2]);
    }

    #[test]
    fn golden_chalice_deals_a_bigger_hand() {
        let mut sim = run_with(&[RelicId::GoldenChalice]);
        sim.step();
        let size = HAND_SIZE + sim.resource::<Balance>().relics.hand_cards;
        assert_eq!(sim.resource::<Hand>().cards().count(), size);
        sim.world_mut().resource_mut::<Treasury>().gold = 1000;
        sim.world_mut().write_message(RerollHand);
        sim.run_secs(0.1);
        assert_eq!(sim.resource::<Hand>().rerolls, 1);
        assert_eq!(sim.resource::<Hand>().cards().count(), size);
        let mut plain = run_with(&[]);
        plain.step();
        assert_eq!(plain.resource::<Hand>().cards().count(), HAND_SIZE);
    }

    #[test]
    fn cornerstone_starts_the_first_construction_at_level_two() {
        use crate::board::refinements::pending_refinement;
        let plain = run_with(&[]);
        let stone = run_with(&[RelicId::Cornerstone]);
        let levels = |sim: &Sim| -> Vec<u8> {
            sim.resource::<Board>()
                .constructions()
                .map(|(_, construction)| construction.level)
                .collect()
        };
        assert_eq!(levels(&plain), [1]);
        assert_eq!(
            levels(&stone),
            [stone.resource::<Balance>().relics.starting_level]
        );
        assert!(pending_refinement(&stone.resource::<Board>()).is_some());
        assert_eq!(pending_refinement(&plain.resource::<Board>()), None);
    }

    fn fielded_troops(relics: &[RelicId]) -> usize {
        let mut sim = run_with(relics);
        sim.world_mut().write_message(StartBattle);
        sim.step();
        sim.step();
        sim.world_mut()
            .query::<&SquadMember>()
            .iter(sim.world())
            .count()
    }

    #[test]
    fn war_horn_adds_a_troop_to_every_squad() {
        let plain = fielded_troops(&[]);
        let horn = fielded_troops(&[RelicId::WarHorn]);
        let sim = run_with(&[]);
        let board = sim.resource::<Board>();
        let balance = sim.resource::<Balance>();
        let expected = squad_for(&board, board.center(), &balance.board)
            .unwrap()
            .size;
        assert_eq!(plain, expected as usize);
        assert_eq!(horn, plain + balance.relics.squad_troops as usize);
    }

    #[test]
    fn the_council_remembers_the_last_equipped_relic() {
        let mut sim = Sim::at_council();
        sim.world_mut().resource_mut::<Profile>().relics = vec![RelicId::Mill, RelicId::OldVault];
        sim.step();
        assert!(sim.resource::<RunLoadout>().relics.is_empty());
        sim.world_mut()
            .write_message(ToggleRelic(RelicId::OldVault));
        sim.step();
        assert_eq!(sim.resource::<RunLoadout>().relics, vec![RelicId::OldVault]);
        assert_eq!(
            sim.resource::<Profile>().equipped_relics,
            vec![RelicId::OldVault]
        );
        sim.begin_run();
        let balance = sim.resource::<Balance>();
        assert_eq!(
            sim.resource::<Treasury>().gold,
            balance.starting_gold + balance.relics.starting_gold
        );
        sim.world_mut()
            .write_message(crate::rounds::restart::RestartRun);
        sim.step();
        sim.step();
        assert_eq!(sim.resource::<RunLoadout>().relics, vec![RelicId::OldVault]);
    }

    #[test]
    fn relics_cannot_be_toggled_during_a_run() {
        let mut sim = Sim::new_run();
        sim.world_mut().resource_mut::<Profile>().relics = vec![RelicId::Mill];
        sim.step();
        sim.world_mut().write_message(ToggleRelic(RelicId::Mill));
        sim.step();
        assert!(sim.resource::<RunLoadout>().relics.is_empty());
    }
}
