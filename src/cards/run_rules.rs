use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::board::Lot;
use crate::buildings::castle_heals;
use crate::cards::decrees::{Decree, Decrees};
use crate::cards::hand::CardPlayed;
use crate::cards::seals::{Card, Landing, PriceShare, passed_seal, sealed_price};
use crate::cards::{CardId, CardType, Refusal};
use crate::core::balance::{Balance, CardBalance};
use crate::economy::Treasury;
use crate::meta::house_rules::HouseRule;
use crate::meta::lineage::Lineage;
use crate::meta::loadout::RunLoadout;
use crate::meta::trials::Trial;
use crate::rounds::{MorningStep, RunPhase};

pub struct RunRulesPlugin;

impl Plugin for RunRulesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CardTally>().add_systems(
            OnEnter(RunPhase::Planning),
            open_card_day.in_set(MorningStep::Today),
        );
    }
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CardTally {
    pub in_run: u32,
    pub today: u32,
}

impl CardTally {
    pub fn count(&mut self) {
        self.in_run += 1;
        self.today += 1;
    }
}

fn open_card_day(mut tally: ResMut<CardTally>) {
    tally.today = 0;
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RunRules {
    pub melee_price: PriceShare,
    pub ranged_price: PriceShare,
    pub surcharge: u32,
    pub interest: bool,
    pub decrees_open: bool,
    pub exclusive_of: Option<Lineage>,
    pub allowance: PriceShare,
    pub plays_left: Option<u32>,
    pub castle_heals: bool,
}

impl RunRules {
    pub const STANDARD: Self = Self {
        melee_price: PriceShare::FULL,
        ranged_price: PriceShare::FULL,
        surcharge: 0,
        interest: true,
        decrees_open: true,
        exclusive_of: None,
        allowance: PriceShare::FULL,
        plays_left: None,
        castle_heals: true,
    };

    pub fn price(&self, card: impl Into<Card>, landing: Landing, balance: &CardBalance) -> u32 {
        let Card { id, seal } = card.into();
        let housed = self.house_share(id).of(balance.prices.of(id));
        let sealed = sealed_price(housed, passed_seal(seal, landing), &balance.seals);
        self.allowance.of(sealed) + self.surcharge
    }

    fn house_share(&self, card: CardId) -> PriceShare {
        match card {
            CardId::Barracks | CardId::Lancery => self.melee_price,
            CardId::Archery | CardId::Monastery => self.ranged_price,
            _ => PriceShare::FULL,
        }
    }

    pub fn allows(&self, card: CardId) -> bool {
        let house = card.def().house;
        if house.is_some() && house != self.exclusive_of {
            return false;
        }
        match card {
            _ if card.def().card_type() == CardType::Decree && !self.decrees_open => false,
            CardId::Usury | CardId::RoyalBank => self.interest,
            CardId::CastleRepair | CardId::Procession => self.castle_heals,
            _ => true,
        }
    }

    pub fn barred_by(&self, card: CardId) -> Option<&'static str> {
        (!self.allows(card)).then(|| match self.decrees_open {
            true => "fora desta run",
            false => Trial::Lawless.name(),
        })
    }

    pub fn refusal(&self) -> Option<Refusal> {
        (self.plays_left == Some(0)).then_some(Refusal::DayIsFull)
    }

    pub fn decrees(&self) -> Vec<Decree> {
        Decree::ALL
            .into_iter()
            .filter(|decree| decree.card().def().faction.is_none() && self.allows(decree.card()))
            .collect()
    }
}

pub fn run_rules(loadout: &RunLoadout, balance: &Balance) -> RunRules {
    let iron = loadout.rule() == HouseRule::alternative(Lineage::Iron);
    let (melee_price, ranged_price) = match iron {
        true => (
            balance.lineages.iron_melee_price,
            balance.lineages.iron_ranged_price,
        ),
        false => (PriceShare::FULL, PriceShare::FULL),
    };
    RunRules {
        melee_price,
        ranged_price,
        surcharge: 0,
        plays_left: None,
        castle_heals: castle_heals(loadout),
        interest: !loadout.rule().without_interest(),
        decrees_open: loadout.trial != Some(Trial::Lawless),
        exclusive_of: loadout.exclusive_card.then_some(loadout.lineage),
        allowance: PriceShare::FULL,
    }
}

pub fn day_rules(
    loadout: &RunLoadout,
    tally: CardTally,
    decrees: &Decrees,
    balance: &Balance,
) -> RunRules {
    let allowance = match tally.today < decrees.count(Decree::Allowance) {
        true => balance.decrees.allowance_price,
        false => PriceShare::FULL,
    };
    let trials = &balance.trials;
    let surcharge = match loadout.trial {
        Some(Trial::Inflation) => tally.in_run * trials.inflation_step,
        _ => 0,
    };
    let plays_left = (loadout.trial == Some(Trial::SingleHand))
        .then(|| trials.cards_per_day.saturating_sub(tally.today));
    RunRules {
        allowance,
        surcharge,
        plays_left,
        ..run_rules(loadout, balance)
    }
}

#[derive(SystemParam)]
pub struct Checkout<'w> {
    pub treasury: ResMut<'w, Treasury>,
    balance: Res<'w, Balance>,
    loadout: Res<'w, RunLoadout>,
    tally: ResMut<'w, CardTally>,
    played: MessageWriter<'w, CardPlayed>,
}

impl Checkout<'_> {
    pub fn rules(&self, decrees: &Decrees) -> RunRules {
        day_rules(&self.loadout, *self.tally, decrees, &self.balance)
    }

    pub fn buy(
        &mut self,
        card: Card,
        landing: Landing,
        lot: Option<Lot>,
        decrees: &Decrees,
    ) -> u32 {
        let price = self
            .rules(decrees)
            .price(card, landing, &self.balance.cards);
        self.treasury.gold -= price;
        self.tally.count();
        self.played.write(CardPlayed { card, lot });
        price
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::Board;
    use crate::cards::decree_choice::decree_options;
    use crate::cards::effects::PlayerCards;
    use crate::cards::hand::{Hand, PlayCard};
    use crate::cards::powers::ReplacePower;
    use crate::cards::reserve::{CardSource, PlayReserved, Reserve};
    use crate::cards::royal_copy::CopyDecree;
    use crate::cards::seals::Seal;
    use crate::cards::{
        CardCollection, Deal, Kingdom, PityCounter, catalog, deal_hand, dealable_cards,
    };
    use crate::core::rng::GameRng;
    use crate::core::sim::Sim;

    const DEARER: RunRules = RunRules {
        surcharge: 7,
        interest: false,
        ..RunRules::STANDARD
    };

    fn hands(rules: RunRules) -> Vec<Vec<Card>> {
        let balance = Balance::default().cards;
        let board = Board::starting();
        let kingdom = Kingdom {
            board: &board,
            collection: &CardCollection::default(),
            decrees: &Decrees::default(),
            castle_wounded: true,
            dawn: Default::default(),
            rules,
        };
        (0..100)
            .map(|seed| {
                let mut pity = PityCounter::new(&balance);
                let mut rng = GameRng::seeded(seed);
                deal_hand(&mut rng, &kingdom, &mut pity, Deal { size: 5 }, &balance)
            })
            .collect()
    }

    #[test]
    fn the_standard_rules_keep_the_table_and_the_whole_catalog() {
        let balance = Balance::default().cards;
        for def in catalog() {
            let price = RunRules::STANDARD.price(def.id, Landing::Fresh, &balance);
            assert_eq!(price, balance.prices.of(def.id));
            assert_eq!(RunRules::STANDARD.allows(def.id), def.house.is_none());
        }
        assert_eq!(RunRules::STANDARD.decrees(), Decree::drawable());
        assert_eq!(
            run_rules(&RunLoadout::default(), &Balance::default()),
            RunRules::STANDARD
        );
    }

    #[test]
    fn a_rule_changes_the_price_after_the_seal() {
        let balance = Balance::default().cards;
        let plain = balance.prices.of(CardId::Forge);
        assert_eq!(
            DEARER.price(CardId::Forge, Landing::Fresh, &balance),
            plain + 7
        );
        let sealed = Card::sealed(CardId::Forge, Seal::Ephemeral);
        assert_eq!(
            DEARER.price(sealed, Landing::Fresh, &balance),
            plain.div_ceil(2) + 7
        );
    }

    #[test]
    fn a_card_closed_by_the_rules_leaves_the_hands_and_the_decrees() {
        let closed = [CardId::Usury, CardId::RoyalBank];
        let shows = |rules| {
            hands(rules)
                .iter()
                .flatten()
                .any(|c| closed.contains(&c.id))
        };
        assert!(shows(RunRules::STANDARD));
        assert!(!shows(DEARER));
        let decrees = DEARER.decrees();
        assert_eq!(
            decrees.len(),
            RunRules::STANDARD.decrees().len() - closed.len()
        );
        assert!(
            decrees
                .iter()
                .all(|decree| !closed.contains(&decree.card()))
        );
    }

    #[test]
    fn a_short_list_of_decrees_offers_what_it_has_without_repeating() {
        let balance = Balance::default().cards;
        let offer = |pool: &[Decree]| {
            let mut rng = GameRng::seeded(3);
            let owned = Default::default();
            decree_options(pool.to_vec(), owned, &balance, &mut rng)
        };
        assert!(offer(&[]).is_empty());
        assert_eq!(offer(&[Decree::Fury]), [Decree::Fury]);
        let two = offer(&[Decree::Fury, Decree::Usury]);
        assert_eq!(two.len(), 2);
        assert_ne!(two[0], two[1]);
    }

    #[test]
    fn every_way_of_playing_counts_a_bought_card() {
        let mut sim = Sim::new_run();
        sim.step();
        sim.world_mut().resource_mut::<Treasury>().gold = 10_000;
        let slots = sim.resource::<Balance>().cards.max_power_slots;
        let powers = [
            CardId::ArrowRain,
            CardId::WarCry,
            CardId::DivineHeal,
            CardId::Wildfire,
        ];
        for power in powers {
            let mut cards = sim.world_mut().resource_mut::<PlayerCards>();
            cards.collection.take_power(power, slots);
        }
        sim.world_mut()
            .insert_resource(Decrees::with(&[Decree::Fury]));
        let hand = [CardId::GoldChest, CardId::Explosion, CardId::RoyalCopy];
        sim.world_mut()
            .insert_resource(Hand::dealt(hand.map(Card::from).to_vec()));
        sim.world_mut()
            .insert_resource(Reserve::holding(&[Some(CardId::GoldChest)]));
        sim.world_mut().write_message(PlayCard {
            slot_in_hand: 0,
            lot: None,
        });
        sim.world_mut().write_message(ReplacePower {
            slot_in_hand: 1,
            discard: 0,
        });
        sim.world_mut().write_message(CopyDecree {
            source: CardSource::Hand(2),
            decree: Decree::Fury,
        });
        sim.world_mut().write_message(PlayReserved {
            space: 0,
            lot: None,
        });
        sim.step();
        sim.step();
        let bought = CardTally {
            in_run: 4,
            today: 4,
        };
        assert_eq!(sim.resource::<CardTally>(), bought);
    }

    #[test]
    fn the_pool_only_has_cards_that_the_rules_allow() {
        let board = Board::starting();
        let kingdom = Kingdom {
            board: &board,
            collection: &CardCollection::default(),
            decrees: &Decrees::default(),
            castle_wounded: true,
            dawn: Default::default(),
            rules: DEARER,
        };
        assert!(!dealable_cards(&kingdom).contains(&CardId::Usury));
    }

    fn planning_under(trial: Trial, hand: &[CardId], reserved: CardId) -> Sim {
        let mut sim = Sim::new_run();
        sim.step();
        sim.world_mut().resource_mut::<RunLoadout>().trial = Some(trial);
        sim.world_mut().resource_mut::<Treasury>().gold = 10_000;
        sim.world_mut().insert_resource(Hand::dealt(hand.to_vec()));
        sim.world_mut()
            .insert_resource(Reserve::holding(&[Some(reserved)]));
        sim
    }

    fn paid(sim: &mut Sim, order: impl Message) -> u32 {
        let before = sim.resource::<Treasury>().gold;
        sim.world_mut().write_message(order);
        sim.step();
        sim.step();
        before - sim.resource::<Treasury>().gold
    }

    fn from_hand(slot_in_hand: usize) -> PlayCard {
        PlayCard {
            slot_in_hand,
            lot: None,
        }
    }

    const RESERVED: PlayReserved = PlayReserved {
        space: 0,
        lot: None,
    };

    #[test]
    fn under_inflation_each_card_makes_the_next_ones_dearer() {
        let hand = [CardId::Fury, CardId::Martyrs];
        let mut sim = planning_under(Trial::Inflation, &hand, CardId::Aegis);
        let base = Balance::default().cards.prices.decree;
        assert_eq!(paid(&mut sim, from_hand(0)), base);
        assert_eq!(paid(&mut sim, RESERVED), base + 1);
        assert_eq!(paid(&mut sim, from_hand(1)), base + 2);
        sim.world_mut()
            .run_system_cached(open_card_day)
            .expect("novo dia");
        sim.world_mut()
            .insert_resource(Hand::dealt(vec![CardId::Fury]));
        assert_eq!(paid(&mut sim, from_hand(0)), base + 3);
    }

    #[test]
    fn a_reroll_and_a_free_decree_do_not_feed_the_inflation() {
        let mut sim = planning_under(Trial::Inflation, &[CardId::Fury], CardId::Aegis);
        sim.world_mut()
            .resource_mut::<Decrees>()
            .enact(Decree::Martyrs);
        paid(&mut sim, crate::cards::hand::RerollHand);
        assert_eq!(sim.resource::<CardTally>(), CardTally::default());
        let base = Balance::default().cards.prices.decree;
        assert_eq!(paid(&mut sim, RESERVED), base);
    }

    #[test]
    fn a_single_hand_refuses_the_third_card_of_the_day_wherever_it_comes_from() {
        let hand = [CardId::Fury, CardId::Martyrs, CardId::RoyalCopy];
        let mut sim = planning_under(Trial::SingleHand, &hand, CardId::Aegis);
        assert!(paid(&mut sim, from_hand(0)) > 0);
        assert!(paid(&mut sim, from_hand(1)) > 0);
        let copy = CopyDecree {
            source: CardSource::Hand(2),
            decree: Decree::Fury,
        };
        assert_eq!(paid(&mut sim, copy), 0);
        assert_eq!(paid(&mut sim, RESERVED), 0);
        assert_eq!(
            sim.resource::<Reserve>().card(0),
            Some(CardId::Aegis.into())
        );
        sim.world_mut()
            .run_system_cached(open_card_day)
            .expect("novo dia");
        assert!(paid(&mut sim, RESERVED) > 0);
    }

    #[test]
    fn a_full_day_says_why_the_card_is_refused() {
        let balance = Balance::default();
        let loadout = RunLoadout {
            trial: Some(Trial::SingleHand),
            ..default()
        };
        let rules = |today| {
            let tally = CardTally { in_run: 9, today };
            day_rules(&loadout, tally, &Decrees::default(), &balance)
        };
        assert_eq!(rules(0).plays_left, Some(2));
        assert_eq!(rules(1).refusal(), None);
        assert_eq!(rules(2).refusal(), Some(Refusal::DayIsFull));
        assert_eq!(rules(0).surcharge, 0);
    }
}
