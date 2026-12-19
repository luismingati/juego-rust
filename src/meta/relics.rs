use bevy::ecs::message::Messages;
use bevy::prelude::*;

use crate::core::balance::Balance;
use crate::game::GameSet;
use crate::meta::loadout::RunLoadout;
use crate::meta::profile::Profile;
use crate::rounds::RunPhase;
use crate::ui::hand_view::CardArt;
use crate::units::combat::Health;
use crate::units::{Team, Unit};

pub const BASE_RELIC_SLOTS: usize = 1;

pub struct RelicsPlugin;

impl Plugin for RelicsPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<ToggleRelic>()
            .add_systems(OnEnter(RunPhase::Council), restore_last_equipped)
            .add_systems(PreUpdate, toggle_relics.run_if(on_message::<ToggleRelic>))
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
}

impl RelicId {
    pub const ALL: [Self; 5] = [
        Self::OldVault,
        Self::ReinforcedWall,
        Self::ScoutMap,
        Self::OldBanner,
        Self::Mill,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::OldVault => "old_vault",
            Self::ReinforcedWall => "reinforced_wall",
            Self::ScoutMap => "scout_map",
            Self::OldBanner => "old_banner",
            Self::Mill => "mill",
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
        }
    }

    pub fn rarity(self) -> RelicRarity {
        match self {
            Self::OldVault
            | Self::ReinforcedWall
            | Self::ScoutMap
            | Self::OldBanner
            | Self::Mill => RelicRarity::Common,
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
                1 => "A 1ª troca de Mão de cada rodada é grátis.".to_string(),
                n => format!("As {n} primeiras trocas de Mão de cada rodada são grátis."),
            },
            Self::OldBanner => format!(
                "Suas tropas têm +{}% de vida.",
                (balance.troop_health * 100.0).round() as u32
            ),
            Self::Mill => format!("+{} de renda fixa no Espólio.", balance.round_income),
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
}

impl Default for RelicBalance {
    fn default() -> Self {
        Self {
            starting_gold: 40,
            castle_health: 500.0,
            free_rerolls: 1,
            troop_health: 0.15,
            round_income: 10,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RelicEffects {
    pub starting_gold: u32,
    pub castle_health: f32,
    pub free_rerolls: u32,
    pub troop_health: f32,
    pub round_income: u32,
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
            }
            effects
        })
}

pub fn loadout_effects(loadout: &RunLoadout, balance: &Balance) -> RelicEffects {
    relic_effects(&loadout.relics, &balance.relics)
}

pub fn relic_slots(_profile: &Profile) -> usize {
    BASE_RELIC_SLOTS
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
        equipped = toggle_equipped(&equipped, relic, &profile.relics, relic_slots(&profile));
    }
    world.resource_mut::<RunLoadout>().relics = equipped.clone();
    if profile.equipped_relics != equipped {
        profile.equipped_relics = equipped;
        world.insert_resource(profile);
    }
}

fn fortify_new_troops(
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
    use crate::buildings::{Building, BuildingKind};
    use crate::cards::hand::{Hand, RerollHand};
    use crate::core::sim::Sim;
    use crate::economy::Treasury;
    use crate::economy::bounty::RoundGold;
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
    fn the_first_relics_are_the_five_commons() {
        assert!(
            RelicId::ALL
                .iter()
                .all(|r| r.rarity() == RelicRarity::Common)
        );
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
        assert_eq!(relic_slots(&Profile::default()), 1);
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
        assert_eq!(hand.reroll_price(&balance, &loadout), 0);
        let gold = sim.resource::<Treasury>().gold;
        sim.world_mut().write_message(RerollHand);
        sim.run_secs(0.1);
        assert_eq!(sim.resource::<Treasury>().gold, gold);
        let hand = sim.resource::<Hand>();
        assert_eq!(hand.rerolls, 1);
        assert_eq!(
            hand.reroll_price(&balance, &loadout),
            run_with(&[])
                .resource::<Hand>()
                .reroll_price(&balance, &RunLoadout::default())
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

    #[test]
    fn mill_raises_the_fixed_income_of_every_spoils() {
        let mut sim = run_with(&[RelicId::Mill]);
        let balance = sim.resource::<Balance>();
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
        assert_eq!(
            sim.resource::<RoundGold>().income,
            balance.rounds.round_income + balance.relics.round_income
        );
        assert_eq!(sim.resource::<RoundState>().round, 1);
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
