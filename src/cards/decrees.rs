use bevy::prelude::*;

use crate::board::Squad;
use crate::cards::CardId;
use crate::cards::hand::CardPlayed;
use crate::cards::seals::{PriceShare, Seal, effect_copies};
use crate::core::balance::Balance;
use crate::game::GameSet;
use crate::meta::loadout::RunLoadout;
use crate::rounds::restart::RunSetup;
use crate::units::combat::Health;
use crate::world::map::TILE;

pub struct DecreesPlugin;

impl Plugin for DecreesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Decrees>()
            .add_systems(RunSetup, repeal_decrees)
            .add_systems(FixedUpdate, enact_decrees.in_set(GameSet::Economy));
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Decree {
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
    Pension,
    LivingWall,
    EagleEye,
    Allowance,
    Procession,
    Militia,
    Clearing,
    TenthBlow,
    SameBlade,
    Turncoat,
}

impl Decree {
    pub const COUNT: usize = 29;
    pub const ALL: [Decree; Self::COUNT] = [
        Self::BloodPact,
        Self::ExplosiveDeath,
        Self::Recruitment,
        Self::WarSpoils,
        Self::Fury,
        Self::Martyrs,
        Self::Vanguard,
        Self::Usury,
        Self::Aegis,
        Self::Retribution,
        Self::Bloodthirst,
        Self::MercyBlow,
        Self::Mercenaries,
        Self::Pay,
        Self::GreatWork,
        Self::WarChronicle,
        Self::RoyalBank,
        Self::RuinSpoils,
        Self::Foundations,
        Self::Pension,
        Self::LivingWall,
        Self::EagleEye,
        Self::Allowance,
        Self::Procession,
        Self::Militia,
        Self::Clearing,
        Self::TenthBlow,
        Self::SameBlade,
        Self::Turncoat,
    ];

    pub fn drawable() -> Vec<Decree> {
        Self::ALL
            .into_iter()
            .filter(|decree| {
                let def = decree.card().def();
                def.faction.is_none() && def.house.is_none()
            })
            .collect()
    }

    pub fn card(self) -> CardId {
        match self {
            Self::BloodPact => CardId::BloodPact,
            Self::ExplosiveDeath => CardId::ExplosiveDeath,
            Self::Recruitment => CardId::Recruitment,
            Self::WarSpoils => CardId::WarSpoils,
            Self::Fury => CardId::Fury,
            Self::Martyrs => CardId::Martyrs,
            Self::Vanguard => CardId::Vanguard,
            Self::Usury => CardId::Usury,
            Self::Aegis => CardId::Aegis,
            Self::Retribution => CardId::Retribution,
            Self::Bloodthirst => CardId::Bloodthirst,
            Self::MercyBlow => CardId::MercyBlow,
            Self::Mercenaries => CardId::Mercenaries,
            Self::Pay => CardId::Pay,
            Self::GreatWork => CardId::GreatWork,
            Self::WarChronicle => CardId::WarChronicle,
            Self::RoyalBank => CardId::RoyalBank,
            Self::RuinSpoils => CardId::RuinSpoils,
            Self::Foundations => CardId::Foundations,
            Self::Pension => CardId::Pension,
            Self::LivingWall => CardId::LivingWall,
            Self::EagleEye => CardId::EagleEye,
            Self::Allowance => CardId::Allowance,
            Self::Procession => CardId::Procession,
            Self::Militia => CardId::Militia,
            Self::Clearing => CardId::Clearing,
            Self::TenthBlow => CardId::TenthBlow,
            Self::SameBlade => CardId::SameBlade,
            Self::Turncoat => CardId::Turncoat,
        }
    }

    pub fn stacks(self) -> bool {
        self != Self::SameBlade
    }

    pub fn of_card(card: CardId) -> Option<Decree> {
        Self::ALL.into_iter().find(|decree| decree.card() == card)
    }

    pub fn name(self) -> &'static str {
        self.card().def().name
    }
}

#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct Decrees {
    counts: [u32; Decree::COUNT],
    growth: [u32; Decree::COUNT],
    sealed: Vec<SealedDecree>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SealedDecree {
    pub decree: Decree,
    pub seal: Seal,
    pub battles: u32,
}

impl Decrees {
    pub fn with(decrees: &[Decree]) -> Self {
        let mut enacted = Self::default();
        for decree in decrees {
            enacted.enact(*decree);
        }
        enacted
    }

    pub fn count(&self, decree: Decree) -> u32 {
        self.counts[decree as usize]
    }

    pub fn has(&self, decree: Decree) -> bool {
        self.count(decree) > 0
    }

    pub fn is_empty(&self) -> bool {
        self.active().next().is_none()
    }

    pub fn enact(&mut self, decree: Decree) {
        self.counts[decree as usize] += 1;
    }

    pub fn enact_sealed(&mut self, decree: Decree, seal: Option<Seal>) {
        self.counts[decree as usize] += effect_copies(seal);
        self.sealed.extend(seal.map(|seal| SealedDecree {
            decree,
            seal,
            battles: 0,
        }));
    }

    pub fn sealed(&self) -> &[SealedDecree] {
        &self.sealed
    }

    pub fn count_battle(&mut self) {
        for copy in &mut self.sealed {
            copy.battles += 1;
        }
    }

    pub fn expire(&mut self, term: u32) {
        let expired = |copy: &SealedDecree| copy.seal == Seal::Ephemeral && copy.battles >= term;
        for copy in self.sealed.extract_if(.., |copy| expired(copy)) {
            let index = copy.decree as usize;
            self.counts[index] -= 1;
            if self.counts[index] == 0 {
                self.growth[index] = 0;
            }
        }
    }

    pub fn growth(&self, decree: Decree) -> u32 {
        self.growth[decree as usize]
    }

    pub fn grow(&mut self, decree: Decree) {
        let grown = &mut self.growth[decree as usize];
        *grown = grown.saturating_add(self.counts[decree as usize]);
    }

    pub fn copyable(&self) -> impl Iterator<Item = (Decree, u32)> + '_ {
        self.active().filter(|(decree, _)| decree.stacks())
    }

    pub fn active(&self) -> impl Iterator<Item = (Decree, u32)> + '_ {
        Decree::ALL
            .into_iter()
            .map(|decree| (decree, self.count(decree)))
            .filter(|(_, count)| *count > 0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DecreeBalance {
    pub blood_pact_damage_per_death: f32,
    pub blood_pact_max_bonus: f32,
    pub explosion_damage: f32,
    pub explosion_radius: f32,
    pub recruitment_troops: u32,
    pub war_spoils_extra_factor: u32,
    pub fury_health_threshold: f32,
    pub fury_damage_bonus: f32,
    pub martyr_heal: f32,
    pub martyr_radius: f32,
    pub vanguard_health_bonus: f32,
    pub usury_interest_cap_bonus: u32,
    pub aegis_shield_cap: f32,
    pub retribution_damage: f32,
    pub retribution_radius: f32,
    pub great_work_factor: f32,
    pub living_wall_share: f32,
    pub eagle_eye_bonus: f32,
    pub allowance_price: PriceShare,
    pub procession_heal: f32,
}

impl Default for DecreeBalance {
    fn default() -> Self {
        Self {
            blood_pact_damage_per_death: 0.03,
            blood_pact_max_bonus: 1.5,
            explosion_damage: 45.0,
            explosion_radius: 1.6 * TILE,
            recruitment_troops: 1,
            war_spoils_extra_factor: 1,
            fury_health_threshold: 0.5,
            fury_damage_bonus: 0.5,
            martyr_heal: 45.0,
            martyr_radius: 2.5 * TILE,
            vanguard_health_bonus: 1.0,
            usury_interest_cap_bonus: 5,
            aegis_shield_cap: 0.5,
            retribution_damage: 1.0,
            retribution_radius: 1.6 * TILE,
            great_work_factor: 1.5,
            living_wall_share: 0.1,
            eagle_eye_bonus: 0.5,
            allowance_price: PriceShare { parts: 1, whole: 2 },
            procession_heal: 0.01,
        }
    }
}

pub fn usury_interest_cap(decrees: &Decrees, balance: &DecreeBalance) -> u32 {
    decrees.count(Decree::Usury) * balance.usury_interest_cap_bonus
}

pub fn recruited(squad: Squad, decrees: &Decrees, balance: &DecreeBalance) -> Squad {
    Squad {
        size: squad.size + decrees.count(Decree::Recruitment) * balance.recruitment_troops,
        ..squad
    }
}

pub fn kill_gold(base: u32, decrees: &Decrees, balance: &DecreeBalance) -> u32 {
    base.saturating_mul(1 + decrees.count(Decree::WarSpoils) * balance.war_spoils_extra_factor)
}

pub fn fury_factor(health: Health, decrees: &Decrees, balance: &DecreeBalance) -> f32 {
    let furious = !health.is_dead() && health.fraction() < balance.fury_health_threshold;
    match furious {
        true => 1.0 + decrees.count(Decree::Fury) as f32 * balance.fury_damage_bonus,
        false => 1.0,
    }
}

pub fn blood_pact_factor(allied_deaths: u32, decrees: &Decrees, balance: &DecreeBalance) -> f32 {
    let stacks = decrees.count(Decree::BloodPact) as f32;
    let bonus = allied_deaths as f32 * balance.blood_pact_damage_per_death * stacks;
    1.0 + bonus.min(balance.blood_pact_max_bonus * stacks)
}

pub fn vanguard_health(max_health: f32, decrees: &Decrees, balance: &DecreeBalance) -> f32 {
    max_health * (1.0 + decrees.count(Decree::Vanguard) as f32 * balance.vanguard_health_bonus)
}

pub fn explosion_damage(decrees: &Decrees, balance: &DecreeBalance) -> f32 {
    decrees.count(Decree::ExplosiveDeath) as f32 * balance.explosion_damage
}

pub fn martyr_heal(decrees: &Decrees, balance: &DecreeBalance) -> f32 {
    decrees.count(Decree::Martyrs) as f32 * balance.martyr_heal
}

pub fn aegis_cap(decrees: &Decrees, loadout: &RunLoadout, balance: &Balance) -> f32 {
    let innate = loadout.rule().innate_aegis(&balance.lineages);
    (decrees.count(Decree::Aegis) + innate) as f32 * balance.decrees.aegis_shield_cap
}

pub fn retribution_damage(absorbed: f32, decrees: &Decrees, balance: &DecreeBalance) -> f32 {
    absorbed * decrees.count(Decree::Retribution) as f32 * balance.retribution_damage
}

pub fn great_work_factor(decrees: &Decrees, balance: &DecreeBalance) -> f32 {
    balance
        .great_work_factor
        .powi(decrees.count(Decree::GreatWork) as i32)
}

pub fn living_wall_health(castle_max: f32, decrees: &Decrees, balance: &DecreeBalance) -> f32 {
    castle_max * decrees.count(Decree::LivingWall) as f32 * balance.living_wall_share
}

pub fn eagle_eye_factor(
    distance: f32,
    range: f32,
    decrees: &Decrees,
    balance: &DecreeBalance,
) -> f32 {
    let bonus = decrees.count(Decree::EagleEye) as f32 * balance.eagle_eye_bonus;
    1.0 + bonus * (distance / range.max(1.0)).clamp(0.0, 1.0)
}

pub fn procession_heal(monks: usize, decrees: &Decrees, balance: &DecreeBalance) -> f32 {
    monks as f32 * decrees.count(Decree::Procession) as f32 * balance.procession_heal
}

pub fn decree_dealable(card: CardId) -> bool {
    Decree::of_card(card).is_some()
}

pub fn repeal_decrees(mut decrees: ResMut<Decrees>) {
    *decrees = Decrees::default();
}

pub fn enact_decrees(mut played: MessageReader<CardPlayed>, mut decrees: ResMut<Decrees>) {
    for play in played.read() {
        if let Some(decree) = Decree::of_card(play.card.id) {
            decrees.enact_sealed(decree, play.card.seal);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::influence::UpgradeBoost;
    use crate::board::squads::SquadMember;
    use crate::board::{Board, squad_for};
    use crate::cards::hand::{Hand, PlayCard};
    use crate::cards::run_rules::RunRules;
    use crate::cards::seals::Landing;
    use crate::cards::{CardCollection, CardKind, CardType, Kingdom, card_price, dealable_cards};
    use crate::core::balance::Balance;
    use crate::core::sim::Sim;
    use crate::economy::Treasury;
    use crate::rounds::waves::EnemySpec;
    use crate::rounds::{RunPhase, StartBattle, spawn_wave_enemies};
    use crate::units::{Faction, Team, UnitKind};

    fn balance() -> DecreeBalance {
        DecreeBalance::default()
    }

    #[test]
    fn every_decree_has_its_own_decree_card() {
        for decree in Decree::ALL {
            let def = decree.card().def();
            assert_eq!(def.card_type(), CardType::Decree);
            assert_eq!(def.kind, CardKind::Decree);
            assert_eq!(Decree::of_card(decree.card()), Some(decree));
        }
        assert_eq!(Decree::of_card(CardId::Barracks), None);
    }

    #[test]
    fn copies_of_the_great_work_multiply_each_other() {
        let factor = |copies: usize| {
            great_work_factor(&Decrees::with(&vec![Decree::GreatWork; copies]), &balance())
        };
        assert_eq!(factor(0), 1.0);
        assert_eq!(factor(1), 1.5);
        assert_eq!(factor(2), 2.25);
        assert!((factor(6) - 11.390625).abs() < 1e-4);
    }

    #[test]
    fn decrees_stack_and_list_only_the_active_ones() {
        let decrees = Decrees::with(&[Decree::Fury, Decree::BloodPact, Decree::Fury]);
        assert_eq!(decrees.count(Decree::Fury), 2);
        assert!(decrees.has(Decree::BloodPact));
        assert!(!decrees.has(Decree::Usury));
        assert_eq!(
            decrees.active().collect::<Vec<_>>(),
            vec![(Decree::BloodPact, 1), (Decree::Fury, 2)]
        );
    }

    #[test]
    fn each_trigger_grows_a_decree_once_per_copy_it_has_at_the_moment() {
        let mut decrees = Decrees::default();
        decrees.grow(Decree::WarChronicle);
        assert_eq!(decrees.growth(Decree::WarChronicle), 0);
        decrees.enact(Decree::WarChronicle);
        decrees.grow(Decree::WarChronicle);
        assert_eq!(decrees.growth(Decree::WarChronicle), 1);
        decrees.enact(Decree::WarChronicle);
        assert_eq!(decrees.growth(Decree::WarChronicle), 1);
        decrees.grow(Decree::WarChronicle);
        assert_eq!(decrees.growth(Decree::WarChronicle), 3);
        assert_eq!(decrees.growth(Decree::RoyalBank), 0);
    }

    #[test]
    fn usury_raises_the_interest_cap() {
        let b = balance();
        assert_eq!(usury_interest_cap(&Decrees::default(), &b), 0);
        assert_eq!(usury_interest_cap(&Decrees::with(&[Decree::Usury]), &b), 5);
        assert_eq!(
            usury_interest_cap(&Decrees::with(&[Decree::Usury, Decree::Usury]), &b),
            10
        );
    }

    #[test]
    fn recruitment_adds_a_troop_per_squad() {
        let squad = Squad {
            kind: UnitKind::Archer,
            size: 3,
            boost: UpgradeBoost::default(),
        };
        let b = balance();
        assert_eq!(recruited(squad, &Decrees::default(), &b), squad);
        let twice = Decrees::with(&[Decree::Recruitment, Decree::Recruitment]);
        assert_eq!(recruited(squad, &twice, &b).size, 5);
        assert_eq!(recruited(squad, &twice, &b).kind, UnitKind::Archer);
    }

    #[test]
    fn war_spoils_doubles_kill_gold() {
        let b = balance();
        assert_eq!(kill_gold(7, &Decrees::default(), &b), 7);
        assert_eq!(kill_gold(7, &Decrees::with(&[Decree::WarSpoils]), &b), 14);
    }

    #[test]
    fn fury_only_below_half_health() {
        let b = balance();
        let fury = Decrees::with(&[Decree::Fury]);
        let hurt = Health {
            current: 40.0,
            max: 100.0,
        };
        assert_eq!(fury_factor(hurt, &fury, &b), 1.5);
        assert_eq!(fury_factor(Health::full(100.0), &fury, &b), 1.0);
        assert_eq!(fury_factor(hurt, &Decrees::default(), &b), 1.0);
        let half = Health {
            current: 50.0,
            max: 100.0,
        };
        assert_eq!(fury_factor(half, &fury, &b), 1.0);
    }

    #[test]
    fn blood_pact_grows_with_deaths_up_to_a_cap() {
        let b = balance();
        let pact = Decrees::with(&[Decree::BloodPact]);
        assert_eq!(blood_pact_factor(0, &pact, &b), 1.0);
        assert!((blood_pact_factor(10, &pact, &b) - 1.3).abs() < 1e-5);
        assert_eq!(blood_pact_factor(10_000, &pact, &b), 2.5);
        assert_eq!(blood_pact_factor(10, &Decrees::default(), &b), 1.0);
    }

    #[test]
    fn vanguard_doubles_health_and_area_effects_scale_with_stacks() {
        let b = balance();
        let decrees = Decrees::with(&[Decree::Vanguard, Decree::ExplosiveDeath]);
        assert_eq!(vanguard_health(120.0, &decrees, &b), 240.0);
        assert_eq!(vanguard_health(120.0, &Decrees::default(), &b), 120.0);
        assert_eq!(explosion_damage(&decrees, &b), b.explosion_damage);
        assert_eq!(martyr_heal(&decrees, &b), 0.0);
    }

    #[test]
    fn every_decree_can_be_dealt() {
        assert!(decree_dealable(CardId::Fury));
        assert!(decree_dealable(CardId::Usury));
        assert!(!decree_dealable(CardId::Barracks));
    }

    fn planning_sim() -> Sim {
        let mut sim = Sim::new_run();
        sim.step();
        sim
    }

    fn play_from_hand(sim: &mut Sim, cards: &[CardId], slot_in_hand: usize) {
        *sim.world_mut().resource_mut::<Hand>() = Hand::dealt(cards.to_vec());
        sim.world_mut().write_message(PlayCard {
            slot_in_hand,
            lot: None,
        });
        sim.step();
        sim.step();
    }

    fn decrees(sim: &Sim) -> Decrees {
        sim.resource::<Decrees>()
    }

    fn fielded_warriors(sim: &mut Sim) -> usize {
        sim.world_mut()
            .query::<(&UnitKind, &Team, &SquadMember)>()
            .iter(sim.world())
            .filter(|(kind, team, _)| **kind == UnitKind::Warrior && **team == Team::Player)
            .count()
    }

    #[test]
    fn playing_a_decree_charges_gold_and_enacts_it_for_the_run() {
        let mut sim = planning_sim();
        sim.world_mut().resource_mut::<Treasury>().gold = 500;
        play_from_hand(&mut sim, &[CardId::Fury, CardId::Fury], 0);
        play_from_hand(&mut sim, &[CardId::Fury], 0);
        let price = card_price(
            CardId::Fury,
            Landing::Fresh,
            &sim.resource::<Balance>().cards,
        );
        assert_eq!(sim.resource::<Treasury>().gold, 500 - 2 * price);
        assert_eq!(decrees(&sim).count(Decree::Fury), 2);
        sim.world_mut()
            .write_message(crate::rounds::restart::RestartRun);
        sim.step();
        sim.step();
        sim.begin_run();
        assert_eq!(decrees(&sim), Decrees::default());
    }

    #[test]
    fn usury_is_dealt_and_enacted_when_played() {
        let mut sim = planning_sim();
        sim.world_mut().resource_mut::<Treasury>().gold = 500;
        play_from_hand(&mut sim, &[CardId::Usury], 0);
        sim.step();
        assert_eq!(decrees(&sim).count(Decree::Usury), 1);
        let board = Board::starting();
        let collection = CardCollection::default();
        let kingdom = Kingdom {
            board: &board,
            collection: &collection,
            decrees: &Decrees::default(),
            castle_wounded: true,
            rules: RunRules::STANDARD,
            dawn: Default::default(),
        };
        let pool = dealable_cards(&kingdom);
        for decree in Decree::ALL {
            let drawable = Decree::drawable().contains(&decree);
            assert_eq!(pool.contains(&decree.card()), drawable, "{decree:?}");
        }
    }

    #[test]
    fn usury_in_the_run_raises_the_interest_cap() {
        let mut sim = planning_sim();
        sim.world_mut()
            .insert_resource(Decrees::with(&[Decree::Usury]));
        let balance = sim.resource::<Balance>().decrees;
        assert_eq!(
            usury_interest_cap(&decrees(&sim), &balance),
            balance.usury_interest_cap_bonus
        );
    }

    #[test]
    fn recruitment_fields_one_more_troop_per_squad() {
        let mut sim = planning_sim();
        sim.world_mut().resource_mut::<Treasury>().gold = 500;
        play_from_hand(&mut sim, &[CardId::Recruitment], 0);
        sim.world_mut().write_message(StartBattle);
        sim.step();
        sim.step();
        assert_eq!(
            *sim.world().resource::<State<RunPhase>>().get(),
            RunPhase::Battle
        );
        let board = sim.resource::<Board>();
        let base = squad_for(&board, board.center(), &sim.resource::<Balance>().board)
            .unwrap()
            .size;
        assert_eq!(fielded_warriors(&mut sim), base as usize + 1);
    }

    #[test]
    fn war_spoils_pays_double_gold_per_kill() {
        let mut sim = Sim::new();
        let earned = |sim: &mut Sim| {
            let balance = sim.resource::<Balance>();
            let grid = sim.resource::<crate::core::grid::Grid>();
            let mut commands = sim.world_mut().commands();
            let spawned = spawn_wave_enemies(
                &mut commands,
                &grid,
                &balance,
                Faction::Red,
                crate::rounds::traits::WaveTraits::NONE,
                1,
                &[EnemySpec::regular(UnitKind::Warrior)],
            );
            sim.world_mut().flush();
            sim.step();
            let enemy = spawned.enemies[0].0;
            let before = sim.resource::<Treasury>().gold;
            sim.edit::<Health>(enemy, |h| h.current = 0.0);
            sim.step();
            sim.resource::<Treasury>().gold - before
        };
        let plain = earned(&mut sim);
        sim.world_mut()
            .insert_resource(Decrees::with(&[Decree::WarSpoils]));
        assert!(plain > 0);
        assert_eq!(earned(&mut sim), plain * 2);
    }
}
