use crate::cards::copies::copy_strength;
use crate::cards::gale::gale_damage;
use crate::cards::{CardId, EffectValues};
use crate::core::text::compact;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PowerBalance {
    pub arrow_rain_blows: f32,
    pub wildfire_blows: f32,
    pub explosion_blows: f32,
    pub divine_heal_share: f32,
}

impl Default for PowerBalance {
    fn default() -> Self {
        Self {
            arrow_rain_blows: 3.3,
            wildfire_blows: 1.25,
            explosion_blows: 12.5,
            divine_heal_share: 0.5,
        }
    }
}

impl PowerBalance {
    pub fn blows(&self, card: CardId) -> Option<f32> {
        match card {
            CardId::ArrowRain => Some(self.arrow_rain_blows),
            CardId::Wildfire => Some(self.wildfire_blows),
            CardId::Explosion => Some(self.explosion_blows),
            _ => None,
        }
    }
}

pub fn power_values(
    card: CardId,
    blow: f32,
    strength: f32,
    balance: &PowerBalance,
) -> EffectValues {
    let floor = card.def().values;
    let followed = balance.blows(card).map_or(0.0, |blows| blows * blow);
    EffectValues {
        amount: floor.amount.max(followed),
        ..floor
    }
    .strengthened(strength)
}

pub fn healed_by_power(max_health: f32, strength: f32, balance: &PowerBalance) -> f32 {
    let floor = CardId::DivineHeal.def().values.amount;
    floor.max(max_health * balance.divine_heal_share) * strength
}

pub fn force_label(card: CardId, blow: f32, copies: u32, balance: &PowerBalance) -> Option<String> {
    let strength = copy_strength(copies);
    let amount = compact(power_values(card, blow, strength, balance).amount);
    match card {
        CardId::ArrowRain | CardId::Explosion => Some(format!("Dano {amount}")),
        CardId::Wildfire => Some(format!("Dano {amount}/s")),
        CardId::Gale => {
            gale_damage(copies, blow, balance).map(|damage| format!("Dano {}", compact(damage)))
        }
        CardId::DivineHeal => {
            let share = compact(balance.divine_heal_share * strength * 100.0);
            Some(format!("Cura {share}%"))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::{Board, Construction, ConstructionKind, Lot, STARTING_SIZE};
    use crate::cards::effects::PlayerCards;
    use crate::cards::powers::UsePower;
    use crate::core::sim::Sim;
    use crate::economy::Treasury;
    use crate::meta::loadout::RunLoadout;
    use crate::meta::trials::Trial;
    use crate::rounds::embargo_drill::{next_planning, planning_on, start_battle, win_battle};
    use crate::rounds::traits::{WaveTrait, WaveTraits};
    use crate::units::UnitKind;
    use crate::units::battle_cry::BattleStage;
    use crate::units::combat::Health;
    use crate::units::damage::{DamageDealt, DamageOrigin};
    use crate::units::troops::TroopHealing;
    use bevy::prelude::*;

    fn amount(card: CardId, blow: f32, strength: f32) -> f32 {
        power_values(card, blow, strength, &PowerBalance::default()).amount
    }

    #[test]
    fn the_damage_follows_the_blow_and_never_falls_below_the_floor() {
        for (card, blow, expected) in [
            (CardId::ArrowRain, 0.0, 40.0),
            (CardId::ArrowRain, 12.0, 40.0),
            (CardId::ArrowRain, 100.0, 330.0),
            (CardId::Explosion, 0.0, 150.0),
            (CardId::Explosion, 12.0, 150.0),
            (CardId::Explosion, 100.0, 1250.0),
            (CardId::Wildfire, 0.0, 15.0),
            (CardId::Wildfire, 12.0, 15.0),
            (CardId::Wildfire, 100.0, 125.0),
        ] {
            let found = amount(card, blow, 1.0);
            assert!((found - expected).abs() < 1e-3, "{card:?}: {found}");
        }
    }

    #[test]
    fn the_strength_of_the_copies_multiplies_the_floor_and_the_blow() {
        assert!((amount(CardId::ArrowRain, 0.0, 2.0) - 80.0).abs() < 1e-3);
        assert!((amount(CardId::ArrowRain, 900.0, 4.0) - 11_880.0).abs() < 0.1);
    }

    #[test]
    fn the_war_cry_does_not_follow_the_blow() {
        assert_eq!(amount(CardId::WarCry, 900.0, 1.0), 0.3);
    }

    #[test]
    fn the_heal_gives_half_of_the_full_health_and_never_less_than_the_floor() {
        let balance = PowerBalance::default();
        for (max_health, strength, expected) in [
            (60.0, 1.0, 60.0),
            (120.0, 1.0, 60.0),
            (1000.0, 1.0, 500.0),
            (1000.0, 1.2, 600.0),
            (60.0, 2.0, 120.0),
        ] {
            let found = healed_by_power(max_health, strength, &balance);
            assert!((found - expected).abs() < 1e-2, "{max_health}: {found}");
        }
    }

    #[test]
    fn the_panel_tells_what_the_power_does_now() {
        let label = |card, blow, copies| force_label(card, blow, copies, &PowerBalance::default());
        for (card, blow, copies, expected) in [
            (CardId::ArrowRain, 12.0, 1, "Dano 40"),
            (CardId::ArrowRain, 900.0, 20, "Dano 11,9 mil"),
            (CardId::Explosion, 1_000_000.0, 1, "Dano 12,5 mi"),
            (CardId::Wildfire, 900.0, 1, "Dano 1.125/s"),
            (CardId::DivineHeal, 900.0, 1, "Cura 50%"),
            (CardId::DivineHeal, 900.0, 108, "Cura 1.080%"),
            (CardId::Gale, 12.0, 5, "Dano 40"),
            (CardId::Gale, 900.0, 20, "Dano 11,9 mil"),
        ] {
            assert_eq!(label(card, blow, copies).as_deref(), Some(expected));
        }
        assert_eq!(label(CardId::WarCry, 900.0, 1), None);
        assert_eq!(label(CardId::Gale, 900.0, 4), None);
    }

    const TARGET: IVec2 = IVec2::new(30, 8);

    fn at_level(kind: ConstructionKind, level: u8) -> Board {
        let mut board = Board::new(STARTING_SIZE);
        let construction = Construction {
            level,
            ..Construction::new(kind)
        };
        board.place(Lot::new(0, 0), construction);
        board
    }

    fn arm(sim: &mut Sim, board: Board, power: CardId, copies: u32) {
        *sim.world_mut().resource_mut::<Board>() = board;
        for _ in 0..copies {
            let mut cards = sim.world_mut().resource_mut::<PlayerCards>();
            cards.collection.take_power(power, 4);
        }
        sim.step();
    }

    fn sturdy_enemy(sim: &mut Sim) -> Entity {
        let enemy = sim.spawn_enemy(UnitKind::Warrior, TARGET);
        sim.edit::<Health>(enemy, |health| *health = Health::full(1_000_000.0));
        enemy
    }

    fn hit_of(sim: &mut Sim, enemy: Entity) -> f32 {
        let target = Some(sim.pos(enemy));
        sim.world_mut()
            .resource_mut::<Messages<DamageDealt>>()
            .clear();
        sim.world_mut().write_message(UsePower { slot: 0, target });
        sim.step();
        let dealt = sim.world().resource::<Messages<DamageDealt>>();
        dealt
            .iter_current_update_messages()
            .filter(|hit| hit.target == enemy && hit.origin == DamageOrigin::Power)
            .map(|hit| hit.amount)
            .sum()
    }

    fn dealt_in_the_sandbox(board: Board, power: CardId) -> f32 {
        let mut sim = Sim::new();
        arm(&mut sim, board, power, 1);
        let enemy = sturdy_enemy(&mut sim);
        let hit = hit_of(&mut sim, enemy);
        if power != CardId::Wildfire {
            return hit;
        }
        sim.run_secs(1.0);
        let health = sim.get::<Health>(enemy);
        health.max - health.current
    }

    #[test]
    fn the_strongest_construction_of_the_board_gives_the_damage_of_the_powers() {
        use ConstructionKind::{Barracks, Monastery, Tower};
        for (board, rain, explosion, fire) in [
            (at_level(Barracks, 1), 40.0, 150.0, 15.0),
            (at_level(Monastery, 1), 40.0, 150.0, 15.0),
            (at_level(Barracks, 3), 51.48, 195.0, 19.5),
            (at_level(Tower, 3), 59.4, 225.0, 22.5),
        ] {
            for (power, expected) in [
                (CardId::ArrowRain, rain),
                (CardId::Explosion, explosion),
                (CardId::Wildfire, fire),
            ] {
                let dealt = dealt_in_the_sandbox(board.clone(), power);
                assert!(
                    (dealt - expected).abs() < 0.01,
                    "{power:?}: {dealt} != {expected}"
                );
            }
        }
    }

    #[test]
    fn the_blow_is_measured_at_the_cry_and_holds_until_the_battle_ends() {
        let mut sim = planning_on(3);
        let barracks = |level| at_level(ConstructionKind::Barracks, level);
        arm(&mut sim, barracks(1), CardId::ArrowRain, 5);
        sim.hold_the_line();
        start_battle(&mut sim);
        let enemy = sturdy_enemy(&mut sim);
        assert!(sim.resource::<BattleStage>().is_forming());
        assert!((hit_of(&mut sim, enemy) - 40.0).abs() < 0.01);
        *sim.world_mut().resource_mut::<Board>() = barracks(3);
        let forming = hit_of(&mut sim, enemy);
        assert!(sim.resource::<BattleStage>().is_forming());
        assert!((forming - 51.48).abs() < 0.01, "{forming}");
        let cried = sim.run_until(12.0, |sim| !sim.resource::<BattleStage>().is_forming());
        assert!(cried);
        *sim.world_mut().resource_mut::<Board>() = Board::new(STARTING_SIZE);
        let fighting = hit_of(&mut sim, enemy);
        assert!((fighting - 51.48).abs() < 0.01, "{fighting}");

        win_battle(&mut sim);
        next_planning(&mut sim);
        sim.hold_the_line();
        start_battle(&mut sim);
        let enemy = sturdy_enemy(&mut sim);
        assert!(sim.resource::<BattleStage>().is_forming());
        assert!((hit_of(&mut sim, enemy) - 40.0).abs() < 0.01);
    }

    #[test]
    fn the_weight_of_gold_limits_a_power_that_follows_the_army() {
        let mut sim = Sim::new();
        sim.world_mut().resource_mut::<RunLoadout>().trial = Some(Trial::GoldWeight);
        sim.world_mut().resource_mut::<Treasury>().gold = 170;
        let board = at_level(ConstructionKind::Barracks, 3);
        arm(&mut sim, board, CardId::Explosion, 1);
        let enemy = sturdy_enemy(&mut sim);
        assert_eq!(hit_of(&mut sim, enemy), 170.0);
    }

    fn gained(copies: u32, max_health: f32, prepare: impl FnOnce(&mut Sim)) -> f32 {
        let mut sim = Sim::new();
        let board = at_level(ConstructionKind::Barracks, 1);
        arm(&mut sim, board, CardId::DivineHeal, copies);
        let ally = sim.spawn_player(UnitKind::Warrior, TARGET);
        prepare(&mut sim);
        sim.step();
        sim.edit::<Health>(ally, |health| {
            health.max = max_health;
            health.current = 10.0;
        });
        let target = Some(sim.pos(ally));
        sim.world_mut().write_message(UsePower { slot: 0, target });
        sim.step();
        sim.get::<Health>(ally).current - 10.0
    }

    #[test]
    fn the_divine_heal_gives_a_share_of_the_health_that_grows_with_the_copies() {
        for (copies, max_health, expected) in [
            (1, 1000.0, 500.0),
            (6, 1000.0, 600.0),
            (1, 100.0, 60.0),
            (20, 1000.0, 990.0),
        ] {
            let found = gained(copies, max_health, |_| {});
            assert!((found - expected).abs() < 0.01, "{copies}: {found}");
        }
    }

    #[test]
    fn the_profane_wave_halves_the_divine_heal_and_a_halted_healing_stops_it() {
        let profane = |sim: &mut Sim| {
            let enemy = sim.spawn_enemy(UnitKind::Warrior, IVec2::new(4, 3));
            let traits = WaveTraits::one(WaveTrait::Profane);
            sim.world_mut().entity_mut(enemy).insert(traits);
        };
        assert!((gained(1, 1000.0, profane) - 250.0).abs() < 0.01);
        let exhausted = |sim: &mut Sim| {
            sim.world_mut().resource_mut::<TroopHealing>().exhausted = true;
        };
        assert_eq!(gained(1, 1000.0, exhausted), 0.0);
        let fasting = |sim: &mut Sim| {
            sim.world_mut().resource_mut::<TroopHealing>().fasting = true;
        };
        assert_eq!(gained(1, 1000.0, fasting), 0.0);
    }
}
