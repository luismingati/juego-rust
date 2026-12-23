use bevy::prelude::*;

use crate::board::squads::dismiss_troops;
use crate::buildings::{Building, BuildingKind, healed_castle};
use crate::cards::decrees::{Decrees, procession_heal, repeal_decrees};
use crate::core::balance::Balance;
use crate::meta::loadout::RunLoadout;
use crate::meta::mastery::unlocks_exclusive_card;
use crate::meta::profile::Profile;
use crate::rounds::restart::RunSetup;
use crate::rounds::{BattleEndStep, RunPhase};
use crate::units::combat::Health;
use crate::units::{Team, Unit, UnitKind};

pub struct HouseCardsPlugin;

impl Plugin for HouseCardsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(RunSetup, open_exclusive_card.before(repeal_decrees))
            .add_systems(
                OnExit(RunPhase::Battle),
                walk_the_procession
                    .in_set(BattleEndStep::Harvest)
                    .before(dismiss_troops),
            );
    }
}

fn open_exclusive_card(profile: Option<Res<Profile>>, mut loadout: ResMut<RunLoadout>) {
    let wins = profile.map_or(0, |profile| profile.house_wins.of(loadout.lineage));
    let open = unlocks_exclusive_card(wins);
    if loadout.exclusive_card != open {
        loadout.exclusive_card = open;
    }
}

fn walk_the_procession(
    balance: Res<Balance>,
    loadout: Res<RunLoadout>,
    decrees: Res<Decrees>,
    monks: Query<(&Team, &UnitKind, &Health), With<Unit>>,
    mut buildings: Query<(&Building, &mut Health), Without<Unit>>,
) {
    let alive = monks
        .iter()
        .filter(|(team, kind, health)| {
            **team == Team::Player && **kind == UnitKind::Monk && !health.is_dead()
        })
        .count();
    let healed = procession_heal(alive, &decrees, &balance.decrees);
    if healed <= 0.0 {
        return;
    }
    for (building, mut health) in &mut buildings {
        if building.kind == BuildingKind::Castle {
            *health = healed_castle(*health, health.max * healed, &loadout);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::{Board, Construction, ConstructionKind, Lot};
    use crate::cards::decrees::Decree;
    use crate::cards::hand::{Hand, PlayCard, deal_new_hand};
    use crate::cards::reserve::{PlayReserved, Reserve};
    use crate::cards::run_rules::{RunRules, run_rules};
    use crate::cards::seals::{Card, Landing, PriceShare, Seal};
    use crate::cards::{CardId, CardType, Rarity, catalog};
    use crate::core::sim::Sim;
    use crate::economy::Treasury;
    use crate::meta::house_rules::RuleVariant;
    use crate::meta::lineage::Lineage;
    use crate::rounds::StartBattle;

    fn reigning(lineage: Lineage, wins: u32) -> Sim {
        let mut sim = Sim::at_council();
        sim.step();
        let mut profile = Profile::default();
        *profile.house_wins.of_mut(lineage) = wins;
        sim.world_mut().insert_resource(profile);
        sim.world_mut().resource_mut::<RunLoadout>().lineage = lineage;
        sim.begin_run();
        sim
    }

    fn shown_in_many_hands(sim: &mut Sim, card: CardId) -> bool {
        (0..400).any(|_| {
            sim.world_mut().run_system_cached(deal_new_hand).unwrap();
            sim.resource::<Hand>().cards().any(|held| held.id == card)
        })
    }

    #[test]
    fn each_house_has_its_own_exclusive_decree() {
        let marked: Vec<_> = catalog()
            .iter()
            .filter_map(|def| Some((def.house?, def.id)))
            .collect();
        assert_eq!(marked.len(), Lineage::ALL.len());
        for lineage in Lineage::ALL {
            assert!(marked.contains(&(lineage, lineage.exclusive_card())));
            assert_eq!(lineage.exclusive_card().def().card_type(), CardType::Decree);
        }
        assert_eq!(CardId::LivingWall.def().rarity, Rarity::Rare);
        assert_eq!(CardId::EagleEye.def().rarity, Rarity::Rare);
        assert_eq!(CardId::Allowance.def().rarity, Rarity::Uncommon);
        assert_eq!(CardId::Procession.def().rarity, Rarity::Uncommon);
    }

    #[test]
    fn the_exclusive_card_needs_its_house_and_three_victories() {
        for lineage in Lineage::ALL {
            let card = lineage.exclusive_card();
            assert!(shown_in_many_hands(&mut reigning(lineage, 3), card));
            assert!(!shown_in_many_hands(&mut reigning(lineage, 2), card));
            let other = Lineage::ALL.into_iter().find(|l| *l != lineage).unwrap();
            assert!(!shown_in_many_hands(&mut reigning(other, 3), card));
        }
    }

    #[test]
    fn the_exclusive_card_enters_the_decree_draws_under_both_rules() {
        for variant in RuleVariant::ALL {
            let loadout = RunLoadout {
                lineage: Lineage::Coin,
                variant,
                exclusive_card: true,
                ..default()
            };
            let decrees = run_rules(&loadout, &Balance::default()).decrees();
            assert!(decrees.contains(&Decree::Allowance));
            assert!(!decrees.contains(&Decree::LivingWall));
        }
    }

    #[test]
    fn a_third_victory_during_the_run_only_counts_for_the_next_one() {
        let mut sim = reigning(Lineage::Bow, 2);
        let mut profile = sim.world_mut().resource_mut::<Profile>();
        profile.house_wins.add(Lineage::Bow);
        sim.step();
        assert!(!sim.resource::<RunLoadout>().exclusive_card);
        assert!(!shown_in_many_hands(&mut sim, CardId::EagleEye));
    }

    fn living_troop(kind: ConstructionKind, copies: usize) -> f32 {
        let mut sim = Sim::new_run();
        sim.step();
        let mut board = Board::new(UVec2::new(3, 3));
        board.place(Lot::new(1, 1), Construction::new(kind));
        sim.world_mut().insert_resource(board);
        sim.world_mut()
            .insert_resource(Decrees::with(&vec![Decree::LivingWall; copies]));
        sim.world_mut().write_message(StartBattle);
        sim.run_until(1.0, |sim| sim.count::<Unit>() > 0);
        sim.step();
        let troop = kind.troop().unwrap();
        sim.world_mut()
            .query::<(&Team, &UnitKind, &Health)>()
            .iter(sim.world())
            .find(|(team, kind, _)| **team == Team::Player && **kind == troop)
            .map(|(_, _, health)| {
                assert_eq!(health.current, health.max);
                health.max
            })
            .unwrap()
    }

    #[test]
    fn the_living_wall_lends_the_castle_health_to_those_who_fight_up_close() {
        let castle = Balance::default().castle.max_health;
        for kind in [ConstructionKind::Barracks, ConstructionKind::Lancery] {
            let plain = living_troop(kind, 0);
            assert!((living_troop(kind, 1) - plain - castle * 0.1).abs() < 0.01);
            assert!((living_troop(kind, 2) - plain - castle * 0.2).abs() < 0.01);
        }
        for kind in [ConstructionKind::Archery, ConstructionKind::Monastery] {
            assert_eq!(living_troop(kind, 1), living_troop(kind, 0));
        }
    }

    fn arrow_damage(decrees: &[Decree], tiles: i32) -> f32 {
        let mut sim = Sim::with_balance(|b| {
            for kind in [UnitKind::Archer, UnitKind::Warrior] {
                b.unit_mut(kind).speed = 0.0;
            }
        });
        sim.world_mut().insert_resource(Decrees::with(decrees));
        sim.spawn_player(UnitKind::Archer, IVec2::new(8, 10));
        let foe = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(8 + tiles, 10));
        let full = sim.get::<Health>(foe).max;
        assert!(sim.run_until(6.0, |sim| sim.get::<Health>(foe).current < full));
        full - sim.get::<Health>(foe).current
    }

    #[test]
    fn the_eagle_eye_rewards_the_distant_shot() {
        let one = [Decree::EagleEye];
        let plain = arrow_damage(&[], 4);
        let (near, far) = (arrow_damage(&one, 2), arrow_damage(&one, 4));
        assert!(plain < near && near < far, "{plain} {near} {far}");
        let two = arrow_damage(&[Decree::EagleEye; 2], 4);
        assert!((two - plain - 2.0 * (far - plain)).abs() < 0.01);
    }

    fn planning_with(decrees: &[Decree], hand: &[Card]) -> Sim {
        let mut sim = Sim::new_run();
        sim.step();
        sim.world_mut().resource_mut::<Treasury>().gold = 1_000;
        sim.world_mut().insert_resource(Decrees::with(decrees));
        sim.world_mut().insert_resource(Hand::dealt(hand.to_vec()));
        sim
    }

    fn spend(sim: &mut Sim, order: impl Message) -> u32 {
        let before = sim.resource::<Treasury>().gold;
        sim.world_mut().write_message(order);
        sim.step();
        sim.step();
        before - sim.resource::<Treasury>().gold
    }

    fn enact(slot_in_hand: usize) -> PlayCard {
        PlayCard {
            slot_in_hand,
            lot: None,
        }
    }

    #[test]
    fn the_allowance_halves_the_first_card_of_the_day() {
        let hand = [CardId::Fury, CardId::Aegis].map(Card::from);
        let mut sim = planning_with(&[Decree::Allowance], &hand);
        let full = Balance::default().cards.prices.decree;
        assert_eq!(spend(&mut sim, enact(0)), full.div_ceil(2));
        assert_eq!(spend(&mut sim, enact(1)), full);
        let mut sim = planning_with(&[Decree::Allowance; 2], &hand);
        assert_eq!(spend(&mut sim, enact(0)), full.div_ceil(2));
        assert_eq!(spend(&mut sim, enact(1)), full.div_ceil(2));
    }

    #[test]
    fn a_reserved_card_uses_the_allowance_too() {
        let mut sim = planning_with(&[Decree::Allowance], &[Card::from(CardId::Fury)]);
        sim.world_mut()
            .insert_resource(Reserve::holding(&[Some(CardId::Aegis)]));
        let full = Balance::default().cards.prices.decree;
        let reserved = PlayReserved {
            space: 0,
            lot: None,
        };
        assert_eq!(spend(&mut sim, reserved), full.div_ceil(2));
        assert_eq!(spend(&mut sim, enact(0)), full);
    }

    #[test]
    fn playing_the_allowance_itself_is_the_first_card_of_the_day() {
        let hand = [CardId::Allowance, CardId::Fury].map(Card::from);
        let mut sim = planning_with(&[], &hand);
        let full = Balance::default().cards.prices.decree;
        assert_eq!(spend(&mut sim, enact(0)), full);
        assert_eq!(spend(&mut sim, enact(1)), full);
    }

    #[test]
    fn the_allowance_comes_after_the_seal_and_before_the_surcharge() {
        let balance = Balance::default().cards;
        let rules = RunRules {
            allowance: PriceShare { parts: 1, whole: 2 },
            surcharge: 3,
            ..RunRules::STANDARD
        };
        let sealed = Card::sealed(CardId::Fury, Seal::Ephemeral);
        let expected = balance.prices.decree.div_ceil(2).div_ceil(2) + 3;
        assert_eq!(rules.price(sealed, Landing::Fresh, &balance), expected);
    }

    fn castle(sim: &mut Sim) -> Health {
        sim.world_mut()
            .query::<(&Building, &Health)>()
            .iter(sim.world())
            .find(|(building, _)| building.kind == BuildingKind::Castle)
            .map(|(_, health)| *health)
            .unwrap()
    }

    fn castle_after_battle(copies: usize, monks: i32, left: f32) -> Health {
        castle_after_losses(copies, monks, 0, left)
    }

    fn castle_after_losses(copies: usize, monks: i32, fallen: i32, left: f32) -> Health {
        let mut sim = Sim::new_run();
        sim.step();
        sim.world_mut()
            .insert_resource(Board::new(UVec2::new(3, 3)));
        sim.world_mut()
            .insert_resource(Decrees::with(&vec![Decree::Procession; copies]));
        for (building, mut health) in sim
            .world_mut()
            .query::<(&Building, &mut Health)>()
            .iter_mut(sim.world_mut())
        {
            if building.kind == BuildingKind::Castle {
                health.current = left;
            }
        }
        sim.spawn_player(UnitKind::Warrior, IVec2::new(6, 6));
        sim.world_mut()
            .resource_mut::<NextState<RunPhase>>()
            .set(RunPhase::Battle);
        sim.step();
        for y in 0..monks {
            let monk = sim.spawn_player(UnitKind::Monk, IVec2::new(8, 6 + y));
            if y < fallen {
                sim.edit::<Health>(monk, |health| health.current = 0.0);
            }
        }
        sim.world_mut()
            .resource_mut::<NextState<RunPhase>>()
            .set(RunPhase::Spoils);
        sim.step();
        castle(&mut sim)
    }

    #[test]
    fn the_procession_heals_the_castle_with_each_monk_left_alive() {
        let full = Balance::default().castle.max_health;
        let half = full / 2.0;
        let healed = |copies, monks| castle_after_battle(copies, monks, half).current - half;
        assert!((healed(1, 3) - full * 0.03).abs() < 0.01);
        assert!((healed(2, 3) - full * 0.06).abs() < 0.01);
        let without_one = castle_after_losses(1, 3, 1, half).current - half;
        assert!((without_one - full * 0.02).abs() < 0.01);
        assert_eq!(healed(1, 0), 0.0);
        assert_eq!(healed(0, 3), 0.0);
        assert_eq!(castle_after_battle(5, 3, full - 1.0).current, full);
        assert!(castle_after_battle(1, 3, 0.0).is_dead());
    }
}
