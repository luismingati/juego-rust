use bevy::math::Vec2;

use crate::cards::power_force::healed_by_power;
use crate::cards::powers::marks::{Mark, MarkTexts};
use crate::cards::powers::{Cast, CastField, in_area};
use crate::units::Team;

pub const MARKS: MarkTexts = [
    "O que sobra vira Escudo",
    "Cura o campo, sem alvo",
    "Revive quem caiu",
];

const SHIELD_SHARE: f32 = 0.5;

pub fn covers_the_field(copies: u32) -> bool {
    Mark::Tenth.reached(copies)
}

pub fn heals_at(cast: &Cast, point: Vec2) -> bool {
    cast.radius()
        .is_none_or(|radius| in_area(cast.center(), radius, point))
}

pub fn cast(cast: &Cast, field: &mut CastField) {
    let mut healing = *field.healing;
    if cast.reached(Mark::Fifth) {
        healing.shield_cap += healing.received(SHIELD_SHARE);
    }
    for (_, team, transform, mut defenses) in field.units.iter_mut() {
        let inside = heals_at(cast, transform.translation.truncate());
        let Some(shield) = defenses.shield.as_mut() else {
            continue;
        };
        if *team == Team::Player && inside && healing.reaches(*defenses.health, **shield) {
            let amount = healed_by_power(
                defenses.health.max,
                cast.strength,
                &field.balance.cards.powers,
            );
            healing.mend(&mut defenses.health, shield, amount);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::board::archery_doctrines::PrizeHunter;
    use crate::board::doctrine_drill::{self, drill, following};
    use crate::board::doctrines::{Doctrine, doctrine_home};
    use crate::board::influence::UpgradeBoost;
    use crate::board::lancery_doctrines::Trail;
    use crate::board::muster::TroopStrength;
    use crate::board::specializations::ChargeAttack;
    use crate::board::squads::SquadMember;
    use crate::board::{Board, Construction, ConstructionKind, Lot};
    use crate::cards::CardId;
    use crate::cards::decrees::{Decree, Decrees};
    use crate::cards::powers::drill::{holding, missing_health, take_copies, use_power};
    use crate::core::balance::Balance;
    use crate::core::grid::tile_center;
    use crate::core::sim::Sim;
    use crate::rounds::embargo_drill::{next_planning, planning_on, start_battle, win_battle};
    use crate::rounds::traits::{WaveTrait, WaveTraits};
    use crate::units::UnitKind;
    use crate::units::combat::{DamageScale, Health};
    use crate::units::shield::Shield;
    use crate::units::troops::TroopHealing;
    use bevy::prelude::*;

    const HERE: IVec2 = IVec2::new(10, 10);
    const FAR: IVec2 = IVec2::new(24, 10);

    fn troop(sim: &mut Sim, tile: IVec2, health: Health) -> Entity {
        let troop = sim.spawn_player(UnitKind::Warrior, tile);
        sim.step();
        sim.edit::<Health>(troop, |current| *current = health);
        troop
    }

    fn heal_at(sim: &mut Sim, troop: Entity) {
        let target = Some(sim.pos(troop));
        use_power(sim, 0, target);
    }

    fn shield_of(sim: &Sim, troop: Entity) -> f32 {
        sim.get::<Shield>(troop).amount
    }

    fn shield_after(copies: u32, prepare: impl FnOnce(&mut Sim)) -> f32 {
        let mut sim = holding(CardId::DivineHeal, copies);
        let ally = troop(&mut sim, HERE, Health::full(1000.0));
        prepare(&mut sim);
        sim.step();
        heal_at(&mut sim, ally);
        heal_at(&mut sim, ally);
        shield_of(&sim, ally)
    }

    #[test]
    fn from_the_fifth_copy_the_leftover_heal_becomes_a_shield_up_to_half_of_the_health() {
        assert_eq!(shield_after(4, |_| {}), 0.0);
        assert_eq!(shield_after(5, |_| {}), 500.0);
        let mut sim = holding(CardId::DivineHeal, 5);
        let wounded = Health {
            current: 700.0,
            max: 1000.0,
        };
        let ally = troop(&mut sim, HERE, wounded);
        heal_at(&mut sim, ally);
        assert_eq!(missing_health(&sim, ally), 0.0);
        assert_eq!(shield_of(&sim, ally), 200.0);
    }

    #[test]
    fn the_shield_of_the_fifth_copy_adds_to_the_limit_of_each_aegis() {
        let aegis = |sim: &mut Sim| {
            sim.world_mut()
                .insert_resource(Decrees::with(&[Decree::Aegis]));
        };
        assert_eq!(shield_after(4, aegis), 500.0);
        assert_eq!(shield_after(5, aegis), 1000.0);
    }

    fn profane(sim: &mut Sim) {
        let enemy = sim.spawn_enemy(UnitKind::Warrior, FAR);
        let traits = WaveTraits::one(WaveTrait::Profane);
        sim.world_mut().entity_mut(enemy).insert(traits);
    }

    #[test]
    fn the_profane_wave_halves_the_limit_of_the_shield_but_not_the_part_of_the_aegis() {
        for (decrees, limit) in [(vec![], 250.0), (vec![Decree::Aegis], 750.0)] {
            let mut sim = holding(CardId::DivineHeal, 10);
            let ally = troop(&mut sim, HERE, Health::full(1000.0));
            sim.world_mut().insert_resource(Decrees::with(&decrees));
            profane(&mut sim);
            sim.step();
            for _ in 0..3 {
                heal_at(&mut sim, ally);
            }
            assert_eq!(shield_of(&sim, ally), limit);
        }
    }

    #[test]
    fn the_profane_wave_halves_the_shield_of_the_heal() {
        let mut sim = holding(CardId::DivineHeal, 5);
        let ally = troop(&mut sim, HERE, Health::full(1000.0));
        profane(&mut sim);
        sim.step();
        heal_at(&mut sim, ally);
        assert_eq!(shield_of(&sim, ally), 250.0);
    }

    #[test]
    fn from_the_tenth_copy_the_heal_reaches_the_whole_field_without_a_target() {
        for (copies, healed) in [(9, 0.0), (10, 1000.0)] {
            let mut sim = holding(CardId::DivineHeal, copies);
            let wounded = Health {
                current: 1.0,
                max: 1001.0,
            };
            let troops = [HERE, FAR].map(|tile| troop(&mut sim, tile, wounded));
            use_power(&mut sim, 0, None);
            for troop in troops {
                let gained = 1000.0 - missing_health(&sim, troop);
                assert_eq!(gained, healed, "{copies}");
            }
        }
    }

    const LOT: Lot = Lot::new(0, 0);

    fn recruit(sim: &mut Sim, tile: IVec2, boost: UpgradeBoost) -> Entity {
        let troop = sim.spawn_player(UnitKind::Lancer, tile);
        sim.world_mut()
            .entity_mut(troop)
            .insert((SquadMember { lot: LOT }, boost));
        sim.step();
        troop
    }

    fn fall(sim: &mut Sim, troop: Entity) {
        sim.edit::<Health>(troop, |health| health.current = 0.0);
        sim.step();
    }

    fn squad(sim: &mut Sim) -> Vec<Entity> {
        sim.world_mut()
            .query_filtered::<Entity, With<SquadMember>>()
            .iter(sim.world())
            .collect()
    }

    fn call_back(sim: &mut Sim) -> Vec<Entity> {
        use_power(sim, 0, None);
        sim.step();
        squad(sim)
    }

    fn after_a_fall(copies: u32) -> Sim {
        let mut sim = holding(CardId::DivineHeal, copies);
        sim.spawn_player(UnitKind::Warrior, FAR);
        let boost = UpgradeBoost {
            health: 0.5,
            ..default()
        };
        let troop = recruit(&mut sim, HERE, boost);
        fall(&mut sim, troop);
        assert!(squad(&mut sim).is_empty());
        sim
    }

    #[test]
    fn from_the_twentieth_copy_the_fallen_come_back_where_they_fell_with_half_of_the_health() {
        assert!(call_back(&mut after_a_fall(19)).is_empty());
        let mut sim = after_a_fall(20);
        let back = call_back(&mut sim);
        assert_eq!(back.len(), 1);
        assert_eq!(sim.get::<UnitKind>(back[0]), UnitKind::Lancer);
        assert!(sim.pos(back[0]).distance(tile_center(HERE)) < 1.0);
        let health = sim.get::<Health>(back[0]);
        assert_eq!((health.current, health.max), (75.0, 150.0));
    }

    #[test]
    fn a_second_heal_does_not_bring_the_same_troop_back_again() {
        let mut sim = after_a_fall(20);
        let back = call_back(&mut sim);
        assert_eq!(back.len(), 1);
        fall(&mut sim, back[0]);
        assert!(call_back(&mut sim).is_empty());
    }

    fn following_with_twenty(doctrine: Doctrine) -> (Sim, Entity) {
        let mut sim = drill(following(doctrine, false));
        take_copies(&mut sim, CardId::DivineHeal, 20);
        sim.spawn_player(UnitKind::Warrior, FAR);
        let (kind, _) = doctrine_home(doctrine).expect("a casa da Doutrina");
        let kind = kind.troop().expect("a tropa da Doutrina");
        let troop = doctrine_drill::recruit(&mut sim, kind, HERE);
        sim.step();
        (sim, troop)
    }

    #[test]
    fn what_the_troop_already_spent_in_the_battle_stays_spent_when_it_comes_back() {
        for kills_left in [0, 1] {
            let (mut sim, archer) = following_with_twenty(Doctrine::PrizeHunt);
            sim.edit::<PrizeHunter>(archer, |hunter| hunter.kills_left = kills_left);
            fall(&mut sim, archer);
            let back = call_back(&mut sim)[0];
            assert_eq!(sim.get::<PrizeHunter>(back).kills_left, kills_left);
        }
        let (mut sim, lancer) = following_with_twenty(Doctrine::Impact);
        sim.edit::<ChargeAttack>(lancer, |charge| charge.remaining = 5.0);
        fall(&mut sim, lancer);
        let back = call_back(&mut sim)[0];
        let waiting = sim.get::<ChargeAttack>(back).remaining;
        assert!((4.8..=5.0).contains(&waiting), "{waiting}");
    }

    #[test]
    fn the_hunter_comes_back_with_the_trail_it_had_gathered() {
        let (mut sim, hunter) = following_with_twenty(Doctrine::Trail);
        sim.edit::<Trail>(hunter, |trail| trail.runners = 3);
        fall(&mut sim, hunter);
        let back = call_back(&mut sim)[0];
        assert_eq!(sim.get::<Trail>(back).runners, 3);
    }

    #[test]
    fn who_already_held_its_last_breath_does_not_hold_another_when_it_comes_back() {
        let (mut sim, warrior) = following_with_twenty(Doctrine::LastBreath);
        fall(&mut sim, warrior);
        assert_eq!(squad(&mut sim), [warrior]);
        sim.run_secs(3.1);
        assert!(squad(&mut sim).is_empty());
        let back = call_back(&mut sim);
        assert_eq!(back.len(), 1);
        fall(&mut sim, back[0]);
        assert!(squad(&mut sim).is_empty());
    }

    #[test]
    fn a_troop_saved_by_the_graveyard_still_comes_back_by_the_heal() {
        let mut sim = holding(CardId::DivineHeal, 20);
        sim.spawn_player(UnitKind::Warrior, FAR);
        let buried_once = UpgradeBoost {
            revives: 1,
            ..default()
        };
        let troop = recruit(&mut sim, HERE, buried_once);
        fall(&mut sim, troop);
        assert_eq!(squad(&mut sim), [troop]);
        fall(&mut sim, troop);
        let back = call_back(&mut sim);
        assert_eq!(back.len(), 1);
        fall(&mut sim, back[0]);
        assert!(squad(&mut sim).is_empty());
    }

    #[test]
    fn the_returning_troops_respect_the_allied_troop_cap() {
        let mut sim = holding(CardId::DivineHeal, 20);
        sim.spawn_player(UnitKind::Warrior, FAR);
        let troops: Vec<Entity> = (0..3)
            .map(|step| recruit(&mut sim, HERE + IVec2::X * step, UpgradeBoost::default()))
            .collect();
        for troop in troops {
            fall(&mut sim, troop);
        }
        let mut balance = sim.world_mut().resource_mut::<Balance>();
        balance.limits.max_allied_troops = 3;
        assert_eq!(call_back(&mut sim).len(), 2);
        assert_eq!(call_back(&mut sim).len(), 2);
        let returned = squad(&mut sim)[0];
        fall(&mut sim, returned);
        assert_eq!(call_back(&mut sim).len(), 2);
    }

    #[test]
    fn nobody_comes_back_while_the_healing_is_halted() {
        let halts: [fn(&mut TroopHealing); 2] = [
            |healing| healing.fasting = true,
            |healing| healing.exhausted = true,
        ];
        for halt in halts {
            let mut sim = after_a_fall(20);
            halt(&mut sim.world_mut().resource_mut::<TroopHealing>());
            assert!(call_back(&mut sim).is_empty());
        }
    }

    fn figures(sim: &Sim, troop: Entity) -> (Lot, f32, DamageScale, TroopStrength) {
        (
            sim.get::<SquadMember>(troop).lot,
            sim.get::<Health>(troop).max,
            sim.get::<DamageScale>(troop),
            sim.get::<TroopStrength>(troop),
        )
    }

    #[test]
    fn in_a_battle_the_troop_comes_back_with_the_same_figures_and_the_next_battle_forgets_it() {
        let mut sim = planning_on(3);
        take_copies(&mut sim, CardId::DivineHeal, 20);
        let barracks = Construction {
            level: 2,
            ..Construction::new(ConstructionKind::Barracks)
        };
        sim.world_mut().resource_mut::<Board>().place(LOT, barracks);
        let mut balance = sim.world_mut().resource_mut::<Balance>();
        balance.limits.max_allied_troops = 2;
        sim.hold_the_line();
        start_battle(&mut sim);
        let troops = squad(&mut sim);
        assert_eq!(troops.len(), 2);
        let before = figures(&sim, troops[0]);
        assert!(before.3.0 > 1.0);
        let mut balance = sim.world_mut().resource_mut::<Balance>();
        balance.limits.max_allied_troops = 20;
        fall(&mut sim, troops[0]);
        let back = call_back(&mut sim);
        assert_eq!(back.len(), 2);
        let returned = *back.iter().find(|troop| **troop != troops[1]).unwrap();
        assert_eq!(figures(&sim, returned), before);
        let health = sim.get::<Health>(returned);
        assert_eq!(health.current, health.max / 2.0);

        fall(&mut sim, troops[1]);
        win_battle(&mut sim);
        next_planning(&mut sim);
        start_battle(&mut sim);
        let fresh = squad(&mut sim).len();
        assert_eq!(call_back(&mut sim).len(), fresh);
    }
}
