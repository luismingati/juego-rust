use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::board::{Board, Lot};
use crate::buildings::{Building, BuildingKind};
use crate::cards::archetypes::{Archetypes, owned_archetypes};
use crate::cards::decree_choice::decree_options;
use crate::cards::decrees::{Decree, Decrees};
use crate::cards::effects::PlayerCards;
use crate::cards::fusions::Fusion;
use crate::cards::{CardCollection, CardId, Kingdom, draw_power, power_pool};
use crate::core::balance::Balance;
use crate::core::rng::GameRng;
use crate::economy::Treasury;
use crate::meta::loadout::RunLoadout;
use crate::meta::omens::Omen;
use crate::rounds::audience::seer::seer_day;
use crate::rounds::audience::visitors::Pact;
use crate::rounds::enemy_choice::CHOOSABLE_FACTIONS;
use crate::rounds::run_effects::RunEffects;
use crate::rounds::second_dawn::SecondDawn;
use crate::rounds::trait_choice::trait_options;
use crate::rounds::traits::{PermanentTraits, WaveTrait, WaveTraits, draw_extra_traits};
use crate::rounds::{RoundState, WaveSchedule};
use crate::units::Faction;
use crate::units::combat::Health;

#[derive(Clone, Copy)]
pub struct Realm<'a> {
    pub gold: u32,
    pub seer_day: u32,
    pub castle: Health,
    pub board: &'a Board,
    pub collection: &'a CardCollection,
    pub decrees: &'a Decrees,
    pub effects: &'a RunEffects,
    pub permanent: PermanentTraits,
    pub wave: WaveTraits,
    pub balance: &'a Balance,
    pub omen: Option<Omen>,
}

impl Realm<'_> {
    fn archetypes(&self) -> Archetypes {
        owned_archetypes(self.board, self.decrees, self.collection)
    }

    pub fn cards(&self) -> Kingdom<'_> {
        Kingdom {
            board: self.board,
            collection: self.collection,
            decrees: self.decrees,
            castle_wounded: self.castle.is_wounded(),
            dawn: SecondDawn::default(),
        }
    }

    fn squads(&self) -> Vec<Target> {
        self.board
            .constructions()
            .filter(|(_, construction)| construction.kind.troop().is_some())
            .map(|(lot, _)| Target::Squad(lot))
            .collect()
    }
}

#[derive(SystemParam)]
pub struct Realms<'w, 's> {
    pub balance: Res<'w, Balance>,
    treasury: Res<'w, Treasury>,
    round: Res<'w, RoundState>,
    board: Res<'w, Board>,
    cards: Res<'w, PlayerCards>,
    decrees: Res<'w, Decrees>,
    effects: Res<'w, RunEffects>,
    permanent: Res<'w, PermanentTraits>,
    schedule: Res<'w, WaveSchedule>,
    loadout: Res<'w, RunLoadout>,
    buildings: Query<'w, 's, (&'static Building, &'static Health)>,
}

impl Realms<'_, '_> {
    pub fn realm(&self) -> Realm<'_> {
        let castle = self
            .buildings
            .iter()
            .find(|(building, _)| building.kind == BuildingKind::Castle)
            .map_or(Health::full(0.0), |(_, health)| *health);
        Realm {
            gold: self.treasury.gold,
            seer_day: seer_day(self.balance.pacts.seer_position, &self.round),
            castle,
            board: &self.board,
            collection: &self.cards.collection,
            decrees: &self.decrees,
            effects: &self.effects,
            permanent: *self.permanent,
            wave: self
                .schedule
                .plan
                .as_ref()
                .map_or(WaveTraits::NONE, |plan| plan.traits),
            balance: &self.balance,
            omen: self.loadout.omen,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Drawn {
    Nothing,
    Traits(Vec<WaveTrait>),
    Power(CardId),
    Lots(Vec<Lot>),
    Omen {
        traits: Vec<WaveTrait>,
        decrees: Vec<Decree>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PactOffer {
    pub pact: Pact,
    pub drawn: Drawn,
}

impl PactOffer {
    pub fn traits(&self) -> &[WaveTrait] {
        match &self.drawn {
            Drawn::Traits(traits) => traits,
            _ => &[],
        }
    }

    pub fn lots(&self) -> &[Lot] {
        match &self.drawn {
            Drawn::Lots(lots) => lots,
            _ => &[],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Squad(Lot),
    Faction(Faction),
    Trait(WaveTrait),
    Decree(Decree),
}

impl Target {
    pub fn lot(self) -> Option<Lot> {
        match self {
            Self::Squad(lot) => Some(lot),
            Self::Faction(_) | Self::Trait(_) | Self::Decree(_) => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    pub title: &'static str,
    pub targets: Vec<Target>,
}

impl Step {
    fn new(title: &'static str, targets: impl IntoIterator<Item = Target>) -> Self {
        Self {
            title,
            targets: targets.into_iter().collect(),
        }
    }

    pub fn on_the_board(&self) -> bool {
        self.targets.iter().any(|target| target.lot().is_some())
    }
}

pub fn fits(pact: Pact, realm: &Realm) -> bool {
    let pacts = &realm.balance.pacts;
    match pact {
        Pact::QuickSale => realm.omen != Some(Omen::NoReturn),
        Pact::Loan | Pact::MarkedLevels | Pact::MarkedSquad | Pact::HotTemper => true,
        Pact::WildDecree => !realm.wave.free_traits().is_empty(),
        Pact::RareShipment => realm.gold >= pacts.shipment_price,
        Pact::InterestDeed => {
            realm.gold >= pacts.deed_minimum && !realm.board.has_legendary(Fusion::KingsTreasure)
        }
        Pact::LandGrant => realm.board.can_expand(),
        Pact::SwornTroops => !realm.squads().is_empty(),
        Pact::StolenPower => !power_pool(&realm.cards(), &realm.balance.cards).is_empty(),
        Pact::Convalescence => realm.castle.is_wounded(),
        Pact::ProfaneAegis => realm.wave.free_traits().contains(&WaveTrait::Profane),
        Pact::Challenge => {
            !realm.wave.has(WaveTrait::Miserly)
                && realm.wave.room() >= pacts.challenge_traits
                && challenge_pool(realm.wave).len() >= pacts.challenge_traits
        }
        Pact::LastingOmen => !realm.permanent.is_full(),
        Pact::Peace => realm.effects.at_peace().next().is_none(),
    }
}

fn challenge_pool(wave: WaveTraits) -> Vec<WaveTrait> {
    wave.free_traits()
        .into_iter()
        .filter(|wave_trait| *wave_trait != WaveTrait::Miserly)
        .collect()
}

pub fn draw_offer(pact: Pact, realm: &Realm, rng: &mut GameRng) -> Option<PactOffer> {
    if !fits(pact, realm) {
        return None;
    }
    let pacts = &realm.balance.pacts;
    let drawn = match pact {
        Pact::WildDecree => Drawn::Traits(draw_extra_traits(1, realm.wave.free_traits(), rng)?),
        Pact::ProfaneAegis => Drawn::Traits(vec![WaveTrait::Profane]),
        Pact::Challenge => Drawn::Traits(draw_extra_traits(
            pacts.challenge_traits,
            challenge_pool(realm.wave),
            rng,
        )?),
        Pact::StolenPower => Drawn::Power(draw_power(&realm.cards(), &realm.balance.cards, rng)?),
        Pact::MarkedLevels => Drawn::Lots(draw_lots(pacts.seer_level_lots, realm.board, rng)),
        Pact::MarkedSquad => Drawn::Lots(draw_lots(1, realm.board, rng)),
        Pact::LastingOmen => Drawn::Omen {
            traits: trait_options(realm.permanent, rng)?.to_vec(),
            decrees: decree_options(realm.archetypes(), &realm.balance.cards, rng).to_vec(),
        },
        Pact::RareShipment
        | Pact::QuickSale
        | Pact::Loan
        | Pact::InterestDeed
        | Pact::LandGrant
        | Pact::SwornTroops
        | Pact::Convalescence
        | Pact::Peace
        | Pact::HotTemper => Drawn::Nothing,
    };
    Some(PactOffer { pact, drawn })
}

fn draw_lots(count: usize, board: &Board, rng: &mut GameRng) -> Vec<Lot> {
    let mut lots: Vec<Lot> = board.lots().collect();
    (0..count.min(lots.len()))
        .map(|_| lots.swap_remove(rng.below(lots.len())))
        .collect()
}

pub fn next_step(offer: &PactOffer, chosen: &[Target], realm: &Realm) -> Option<Step> {
    match (offer.pact, chosen.len(), &offer.drawn) {
        (Pact::SwornTroops, 0, _) => Some(Step::new(
            "Escolha o Esquadrão que recebe as tropas",
            realm.squads(),
        )),
        (Pact::Peace, 0, _) => Some(Step::new(
            "Escolha a Facção que fica em Paz",
            CHOOSABLE_FACTIONS.map(Target::Faction),
        )),
        (Pact::LastingOmen, 0, Drawn::Omen { traits, .. }) => Some(Step::new(
            "Escolha o Traço permanente",
            traits.iter().copied().map(Target::Trait),
        )),
        (Pact::LastingOmen, 1, Drawn::Omen { decrees, .. }) => Some(Step::new(
            "Escolha o Decreto",
            decrees.iter().copied().map(Target::Decree),
        )),
        _ => None,
    }
}

pub fn accepts(offer: &PactOffer, targets: &[Target], realm: &Realm) -> bool {
    let every_step = targets.iter().enumerate().all(|(index, target)| {
        next_step(offer, &targets[..index], realm).is_some_and(|step| step.targets.contains(target))
    });
    every_step && next_step(offer, targets, realm).is_none()
}

pub fn draw_targets(offer: &PactOffer, realm: &Realm, rng: &mut GameRng) -> Vec<Target> {
    let mut targets = Vec::new();
    while let Some(step) = next_step(offer, &targets, realm) {
        let Some(target) = step.targets.get(rng.below(step.targets.len())) else {
            break;
        };
        targets.push(*target);
    }
    targets
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::board::{Construction, ConstructionKind, MAX_SIZE};
    use crate::cards::CardType;
    use crate::rounds::audience::Visit;
    use crate::rounds::run_effects::{RunEffect, Term};

    pub struct Court {
        pub gold: u32,
        pub castle: Health,
        pub board: Board,
        pub collection: CardCollection,
        pub decrees: Decrees,
        pub effects: RunEffects,
        pub permanent: PermanentTraits,
        pub wave: WaveTraits,
        pub balance: Balance,
        pub omen: Option<Omen>,
    }

    impl Default for Court {
        fn default() -> Self {
            Self {
                gold: 200,
                castle: Health::full(100.0),
                board: Board::starting(),
                collection: CardCollection::default(),
                decrees: Decrees::default(),
                effects: RunEffects::default(),
                permanent: PermanentTraits::NONE,
                wave: WaveTraits::NONE,
                balance: Balance::default(),
                omen: None,
            }
        }
    }

    impl Court {
        pub fn realm(&self) -> Realm<'_> {
            Realm {
                gold: self.gold,
                seer_day: 10,
                castle: self.castle,
                board: &self.board,
                collection: &self.collection,
                decrees: &self.decrees,
                effects: &self.effects,
                permanent: self.permanent,
                wave: self.wave,
                balance: &self.balance,
                omen: self.omen,
            }
        }

        pub fn visit(&self, pacts: &[Pact]) -> Visit {
            let mut rng = GameRng::seeded(3);
            Visit {
                visitor: pacts[0].visitor(),
                offers: pacts
                    .iter()
                    .map(|pact| draw_offer(*pact, &self.realm(), &mut rng).expect("pacto possível"))
                    .collect(),
            }
        }

        fn fits(&self, pact: Pact) -> bool {
            fits(pact, &self.realm())
        }

        fn wave_of(traits: &[WaveTrait], permanent: usize) -> Self {
            let mut owned = PermanentTraits::NONE;
            for wave_trait in WaveTrait::ALL.into_iter().rev().take(permanent) {
                owned.add(wave_trait);
            }
            let drawn = traits
                .iter()
                .copied()
                .fold(WaveTraits::NONE, WaveTraits::with);
            Self {
                permanent: owned,
                wave: drawn.with_permanent(owned),
                ..Self::default()
            }
        }
    }

    #[test]
    fn the_rare_shipment_needs_its_price_and_the_deed_needs_fifty() {
        let holding = |gold, pact| {
            let court = Court {
                gold,
                ..Court::default()
            };
            court.fits(pact)
        };
        assert!(!holding(59, Pact::RareShipment));
        assert!(holding(60, Pact::RareShipment));
        assert!(!holding(49, Pact::InterestDeed));
        assert!(holding(50, Pact::InterestDeed));
    }

    #[test]
    fn the_deed_is_useless_with_the_kings_treasure() {
        let mut court = Court::default();
        let lot = Lot::new(0, 0);
        court
            .board
            .place(lot, Construction::at_level(ConstructionKind::Market, 3));
        court.board.transform(lot, Fusion::KingsTreasure);
        assert!(!court.fits(Pact::InterestDeed));
    }

    #[test]
    fn the_land_needs_a_board_that_still_grows() {
        let mut court = Court::default();
        assert!(court.fits(Pact::LandGrant));
        court.board = Board::new(MAX_SIZE);
        assert!(!court.fits(Pact::LandGrant));
        assert!(!court.fits(Pact::SwornTroops));
    }

    #[test]
    fn a_small_realm_never_hears_of_free_land() {
        let mut court = Court::default();
        court.board.close_borders();
        assert!(!court.fits(Pact::LandGrant));
    }

    #[test]
    fn without_rerolls_the_quick_sale_would_cost_nothing_and_stays_out() {
        let court = |omen| Court {
            omen,
            ..Court::default()
        };
        assert!(!court(Some(Omen::NoReturn)).fits(Pact::QuickSale));
        assert!(court(Some(Omen::NoReturn)).fits(Pact::RareShipment));
        assert!(court(None).fits(Pact::QuickSale));
    }

    #[test]
    fn the_vigil_needs_a_wounded_castle() {
        let mut court = Court::default();
        assert!(!court.fits(Pact::Convalescence));
        court.castle.current = 99.0;
        assert!(court.fits(Pact::Convalescence));
    }

    #[test]
    fn the_profane_aegis_needs_a_wave_that_can_still_become_profane() {
        assert!(Court::default().fits(Pact::ProfaneAegis));
        assert!(!Court::wave_of(&[WaveTrait::Profane], 0).fits(Pact::ProfaneAegis));
        let crowded = [WaveTrait::Armored, WaveTrait::Vengeful];
        assert!(!Court::wave_of(&crowded, 3).fits(Pact::ProfaneAegis));
        assert!(!Court::wave_of(&crowded, 3).fits(Pact::WildDecree));
    }

    #[test]
    fn the_challenge_needs_room_for_both_traits_and_a_wave_that_pays() {
        use WaveTrait::{Armored, Miserly, Vengeful};
        let challenge = |traits: &[WaveTrait], permanent: PermanentTraits| {
            let wave = traits
                .iter()
                .copied()
                .fold(WaveTraits::NONE, WaveTraits::with)
                .with_permanent(permanent);
            let court = Court {
                permanent,
                wave,
                ..Court::default()
            };
            court.fits(Pact::Challenge)
        };
        let owned = |count: usize| {
            let mut permanent = PermanentTraits::NONE;
            for wave_trait in [
                WaveTrait::Swift,
                WaveTrait::Profane,
                WaveTrait::Regenerating,
            ]
            .into_iter()
            .take(count)
            {
                permanent.add(wave_trait);
            }
            permanent
        };
        let by_permanent =
            |traits: &[WaveTrait]| [0, 1, 2, 3].map(|count| challenge(traits, owned(count)));
        assert_eq!(by_permanent(&[]), [true, true, true, true]);
        assert_eq!(by_permanent(&[Armored]), [true, true, true, false]);
        assert_eq!(
            by_permanent(&[Armored, Vengeful]),
            [true, true, false, false]
        );
        assert!(!challenge(&[Miserly], owned(0)));
    }

    #[test]
    fn the_challenge_never_draws_the_miserly() {
        let court = Court::default();
        for seed in 0..200 {
            let mut rng = GameRng::seeded(seed);
            let offer = draw_offer(Pact::Challenge, &court.realm(), &mut rng).expect("desafio");
            let [first, second] = offer.traits() else {
                panic!("{:?}", offer.traits());
            };
            assert_ne!(first, second);
            assert!(!offer.traits().contains(&WaveTrait::Miserly));
        }
    }

    #[test]
    fn the_lasting_omen_fits_below_three_permanent_traits() {
        let fits = [0, 1, 2, 3].map(|count| Court::wave_of(&[], count).fits(Pact::LastingOmen));
        assert_eq!(fits, [true, true, true, false]);
        let court = Court::wave_of(&[], 2);
        for seed in 0..50 {
            let mut rng = GameRng::seeded(seed);
            let offer = draw_offer(Pact::LastingOmen, &court.realm(), &mut rng).expect("traço");
            let step = next_step(&offer, &[], &court.realm()).expect("passo do Traço");
            assert_eq!(step.targets.len(), 2);
            for target in step.targets {
                let Target::Trait(wave_trait) = target else {
                    panic!("{target:?}");
                };
                assert!(!court.permanent.has(wave_trait));
            }
        }
    }

    #[test]
    fn with_full_slots_the_stolen_power_is_one_already_owned() {
        let mut court = Court::default();
        let slots = court.balance.cards.max_power_slots;
        let owned = [
            CardId::ArrowRain,
            CardId::DivineHeal,
            CardId::WarCry,
            CardId::Wildfire,
        ];
        let drawn = |court: &Court, seed| {
            let mut rng = GameRng::seeded(seed);
            match draw_offer(Pact::StolenPower, &court.realm(), &mut rng)
                .expect("poder")
                .drawn
            {
                Drawn::Power(card) => card,
                other => panic!("{other:?}"),
            }
        };
        assert!((0..100).any(|seed| !owned.contains(&drawn(&court, seed))));
        for card in &owned[..slots] {
            court.collection.take_power(*card, slots);
        }
        for seed in 0..200 {
            let card = drawn(&court, seed);
            assert!(owned.contains(&card), "{card:?}");
            assert_eq!(card.def().card_type(), CardType::Power);
        }
    }

    #[test]
    fn peace_is_offered_only_while_no_faction_is_at_peace() {
        let mut court = Court::default();
        let step = next_step(&court.visit(&[Pact::Peace]).offers[0], &[], &court.realm());
        assert_eq!(step.expect("passo").targets.len(), 3);
        court
            .effects
            .grant(RunEffect::Peace(Faction::Red), Term::Forever);
        assert!(!court.fits(Pact::Peace));
    }

    #[test]
    fn the_deal_only_accepts_offered_targets_and_every_step() {
        let court = Court::default();
        let realm = court.realm();
        let offer = &court.visit(&[Pact::SwornTroops]).offers[0];
        let center = Target::Squad(court.board.center());
        assert!(accepts(offer, &[center], &realm));
        assert!(!accepts(offer, &[], &realm));
        assert!(!accepts(offer, &[center, center], &realm));
        assert!(!accepts(offer, &[Target::Squad(Lot::new(0, 0))], &realm));
        let sale = &court.visit(&[Pact::QuickSale]).offers[0];
        assert!(accepts(sale, &[], &realm));
        assert!(!accepts(sale, &[center], &realm));
    }

    #[test]
    fn drawn_targets_are_always_accepted() {
        let court = Court::default();
        for pact in Pact::ALL.into_iter().filter(|pact| court.fits(*pact)) {
            for seed in 0..20 {
                let mut rng = GameRng::seeded(seed);
                let offer = draw_offer(pact, &court.realm(), &mut rng).expect("oferta");
                let targets = draw_targets(&offer, &court.realm(), &mut rng);
                assert!(accepts(&offer, &targets, &court.realm()), "{pact:?}");
            }
        }
    }
}
