use bevy::prelude::*;

use crate::board::Squad;
use crate::board::squads::field_squads;
use crate::cards::decrees::{Decree, Decrees};
use crate::economy::Treasury;
use crate::rounds::RunPhase;

pub struct HoardPlugin;

impl Plugin for HoardPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Hoard>().add_systems(
            OnEnter(RunPhase::Battle),
            measure_hoard.before(field_squads),
        );
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HoardBalance {
    pub mercenary_gold_step: u32,
    pub mercenary_damage_per_step: f32,
    pub mercenary_max_bonus: f32,
    pub pay_gold_step: u32,
    pub pay_max_troops: u32,
}

impl Default for HoardBalance {
    fn default() -> Self {
        Self {
            mercenary_gold_step: 10,
            mercenary_damage_per_step: 0.01,
            mercenary_max_bonus: 0.5,
            pay_gold_step: 50,
            pay_max_troops: 3,
        }
    }
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Hoard {
    pub gold: u32,
}

pub fn counted_gold(gold: u32, vaults: u32) -> u32 {
    gold.saturating_mul(1 + vaults)
}

fn gold_steps(gold: u32, vaults: u32, step: u32) -> u32 {
    counted_gold(gold, vaults).checked_div(step).unwrap_or(0)
}

pub fn mercenary_bonus(gold: u32, vaults: u32, decrees: &Decrees, balance: &HoardBalance) -> f32 {
    let stacks = decrees.count(Decree::Mercenaries) as f32;
    let steps = gold_steps(gold, vaults, balance.mercenary_gold_step) as f32;
    let bonus = steps * balance.mercenary_damage_per_step * stacks;
    bonus.min(balance.mercenary_max_bonus * stacks)
}

pub fn mercenary_factor(gold: u32, vaults: u32, decrees: &Decrees, balance: &HoardBalance) -> f32 {
    1.0 + mercenary_bonus(gold, vaults, decrees, balance)
}

pub fn pay_troops(gold: u32, vaults: u32, decrees: &Decrees, balance: &HoardBalance) -> u32 {
    let stacks = decrees.count(Decree::Pay);
    let troops = gold_steps(gold, vaults, balance.pay_gold_step).saturating_mul(stacks);
    troops.min(balance.pay_max_troops * stacks)
}

pub fn paid(squad: Squad, gold: u32, decrees: &Decrees, balance: &HoardBalance) -> Squad {
    Squad {
        size: squad.size + pay_troops(gold, squad.boost.vaults, decrees, balance),
        ..squad
    }
}

pub fn hoard_in_effect(phase: RunPhase, treasury: u32, measured: u32) -> u32 {
    match phase {
        RunPhase::Battle => measured,
        _ => treasury,
    }
}

fn measure_hoard(treasury: Res<Treasury>, mut hoard: ResMut<Hoard>) {
    hoard.gold = treasury.gold;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn balance() -> HoardBalance {
        HoardBalance::default()
    }

    #[test]
    fn mercenaries_give_one_percent_of_damage_per_ten_gold_up_to_the_cap() {
        let b = balance();
        let hired = Decrees::with(&[Decree::Mercenaries]);
        assert_eq!(mercenary_bonus(500, 0, &Decrees::default(), &b), 0.0);
        assert_eq!(mercenary_bonus(0, 0, &hired, &b), 0.0);
        assert_eq!(mercenary_bonus(9, 0, &hired, &b), 0.0);
        assert!((mercenary_bonus(10, 0, &hired, &b) - 0.01).abs() < 1e-6);
        assert!((mercenary_bonus(127, 0, &hired, &b) - 0.12).abs() < 1e-6);
        assert!((mercenary_bonus(500, 0, &hired, &b) - 0.5).abs() < 1e-6);
        assert!((mercenary_bonus(5000, 0, &hired, &b) - 0.5).abs() < 1e-6);
        assert!((mercenary_factor(200, 0, &hired, &b) - 1.2).abs() < 1e-6);
        assert_eq!(mercenary_factor(200, 0, &Decrees::default(), &b), 1.0);
    }

    #[test]
    fn pay_gives_one_troop_per_fifty_gold_up_to_the_cap() {
        let b = balance();
        let paid = Decrees::with(&[Decree::Pay]);
        assert_eq!(pay_troops(500, 0, &Decrees::default(), &b), 0);
        assert_eq!(pay_troops(49, 0, &paid, &b), 0);
        assert_eq!(pay_troops(50, 0, &paid, &b), 1);
        assert_eq!(pay_troops(120, 0, &paid, &b), 2);
        assert_eq!(pay_troops(150, 0, &paid, &b), 3);
        assert_eq!(pay_troops(9000, 0, &paid, &b), 3);
    }

    #[test]
    fn a_vault_counts_the_stored_gold_twice_but_keeps_the_caps() {
        let b = balance();
        let both = Decrees::with(&[Decree::Mercenaries, Decree::Pay]);
        assert_eq!(counted_gold(60, 0), 60);
        assert_eq!(counted_gold(60, 1), 120);
        assert_eq!(counted_gold(60, 2), 180);
        assert_eq!(counted_gold(u32::MAX, 1), u32::MAX);
        assert!((mercenary_bonus(60, 1, &both, &b) - 0.12).abs() < 1e-6);
        assert_eq!(pay_troops(60, 1, &both, &b), 2);
        assert!((mercenary_bonus(400, 1, &both, &b) - 0.5).abs() < 1e-6);
        assert_eq!(pay_troops(400, 1, &both, &b), 3);
    }

    #[test]
    fn stacked_copies_multiply_the_bonus_and_its_cap() {
        let b = balance();
        let twice = Decrees::with(&[
            Decree::Mercenaries,
            Decree::Mercenaries,
            Decree::Pay,
            Decree::Pay,
        ]);
        assert!((mercenary_bonus(100, 0, &twice, &b) - 0.2).abs() < 1e-6);
        assert!((mercenary_bonus(9000, 0, &twice, &b) - 1.0).abs() < 1e-6);
        assert_eq!(pay_troops(100, 0, &twice, &b), 4);
        assert_eq!(pay_troops(9000, 0, &twice, &b), 6);
    }

    #[test]
    fn the_hoard_in_effect_is_the_treasury_until_the_battle_freezes_it() {
        assert_eq!(hoard_in_effect(RunPhase::Planning, 120, 40), 120);
        assert_eq!(hoard_in_effect(RunPhase::Battle, 120, 40), 40);
    }

    #[test]
    fn a_zero_step_in_the_balance_gives_no_bonus() {
        let broken = HoardBalance {
            mercenary_gold_step: 0,
            pay_gold_step: 0,
            ..balance()
        };
        let both = Decrees::with(&[Decree::Mercenaries, Decree::Pay]);
        assert_eq!(mercenary_bonus(500, 0, &both, &broken), 0.0);
        assert_eq!(pay_troops(500, 0, &both, &broken), 0);
    }

    mod in_a_run {
        use std::collections::HashMap;

        use super::*;
        use crate::board::influence::UpgradeKind;
        use crate::board::squads::SquadMember;
        use crate::board::{Board, Construction, ConstructionKind, Lot};
        use crate::cards::fusions::Fusion;
        use crate::core::balance::Balance;
        use crate::core::sim::Sim;
        use crate::economy::Treasury;
        use crate::game::Scenario;
        use crate::rounds::StartBattle;
        use crate::rounds::WaveEnemy;
        use crate::rounds::enemy_choice::ChooseFaction;
        use crate::units::combat::{Health, Swing};
        use crate::units::{Team, UnitKind};

        const CENTER: Lot = Lot::new(1, 1);

        fn phase(sim: &Sim) -> RunPhase {
            *sim.world().resource::<State<RunPhase>>().get()
        }

        fn planning(
            gold: u32,
            decrees: &[Decree],
            edit: impl FnOnce(&mut Balance),
            build: impl FnOnce(&mut Board),
        ) -> Sim {
            let mut sim = Sim::build(Scenario::NewRun, edit);
            sim.step();
            build(&mut sim.world_mut().resource_mut::<Board>());
            sim.world_mut().insert_resource(Decrees::with(decrees));
            sim.world_mut().resource_mut::<Treasury>().gold = gold;
            sim.step();
            sim
        }

        fn start_battle(sim: &mut Sim) {
            sim.world_mut().write_message(StartBattle);
            sim.step();
            sim.step();
            assert_eq!(phase(sim), RunPhase::Battle);
        }

        fn squad_sizes(sim: &mut Sim) -> HashMap<Lot, usize> {
            let mut sizes = HashMap::new();
            for (member, team) in sim
                .world_mut()
                .query::<(&SquadMember, &Team)>()
                .iter(sim.world())
            {
                if *team == Team::Player {
                    *sizes.entry(member.lot).or_insert(0) += 1;
                }
            }
            sizes
        }

        fn swing_damage(sim: &mut Sim, lots: &[Lot]) -> HashMap<Lot, f32> {
            let mut cursor = sim.world().resource::<Messages<Swing>>().get_cursor();
            let mut damage: HashMap<Lot, f32> = HashMap::new();
            let swung = sim.run_until(60.0, |sim| {
                let swings: Vec<Swing> = cursor
                    .read(sim.world().resource::<Messages<Swing>>())
                    .copied()
                    .collect();
                for swing in swings {
                    if let Some(member) = sim.world().get::<SquadMember>(swing.attacker) {
                        damage.insert(member.lot, swing.damage);
                    }
                }
                lots.iter().all(|lot| damage.contains_key(lot))
            });
            assert!(swung, "{damage:?}");
            damage
        }

        fn warrior_damage(sim: &Sim) -> f32 {
            sim.resource::<Balance>().combat(UnitKind::Warrior).damage
        }

        fn win_round(sim: &mut Sim) {
            let won = sim.run_until(60.0, |sim| {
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
            assert!(won);
            sim.world_mut().write_message(ChooseFaction { option: 0 });
            assert!(sim.run_until(1.0, |sim| phase(sim) == RunPhase::Planning));
        }

        #[test]
        fn the_stored_gold_is_measured_when_the_battle_starts_and_nothing_is_spent() {
            let mut sim = planning(230, &[Decree::Mercenaries, Decree::Pay], |_| {}, |_| {});
            assert_eq!(sim.resource::<Hoard>().gold, 0);
            start_battle(&mut sim);
            assert_eq!(sim.resource::<Hoard>().gold, 230);
            assert_eq!(sim.resource::<Treasury>().gold, 230);
        }

        #[test]
        fn mercenaries_make_the_troops_hit_harder_with_stored_gold_than_without() {
            let damage_with = |gold| {
                let mut sim = planning(gold, &[Decree::Mercenaries], |_| {}, |_| {});
                start_battle(&mut sim);
                swing_damage(&mut sim, &[CENTER])[&CENTER] / warrior_damage(&sim)
            };
            assert!((damage_with(0) - 1.0).abs() < 1e-3);
            assert!((damage_with(200) - 1.2).abs() < 1e-3);
        }

        #[test]
        fn the_mercenary_bonus_stops_at_the_cap() {
            let mut sim = planning(100_000, &[Decree::Mercenaries], |_| {}, |_| {});
            start_battle(&mut sim);
            let cap = sim.resource::<Balance>().hoard.mercenary_max_bonus;
            let factor = swing_damage(&mut sim, &[CENTER])[&CENTER] / warrior_damage(&sim);
            assert!((factor - (1.0 + cap)).abs() < 1e-3, "fator {factor}");
        }

        #[test]
        fn gold_earned_during_the_battle_does_not_change_the_bonus() {
            let mut sim = planning(200, &[Decree::Mercenaries], |_| {}, |_| {});
            start_battle(&mut sim);
            sim.world_mut().resource_mut::<Treasury>().gold = 450;
            let factor = swing_damage(&mut sim, &[CENTER])[&CENTER] / warrior_damage(&sim);
            assert!((factor - 1.2).abs() < 1e-3, "fator {factor}");
            assert_eq!(sim.resource::<Hoard>().gold, 200);
        }

        #[test]
        fn pay_fields_a_bigger_squad_with_stored_gold() {
            let fielded = |gold| {
                let mut sim = planning(gold, &[Decree::Pay], |_| {}, |_| {});
                start_battle(&mut sim);
                squad_sizes(&mut sim)[&CENTER]
            };
            let base = fielded(0);
            assert_eq!(fielded(120), base + 2);
            assert_eq!(fielded(100_000), base + 3);
        }

        #[test]
        fn pay_stays_within_the_cap_of_living_troops() {
            let mut sim = planning(
                150,
                &[Decree::Pay],
                |balance| balance.limits.max_allied_troops = 4,
                |_| {},
            );
            start_battle(&mut sim);
            assert_eq!(squad_sizes(&mut sim)[&CENTER], 4);
        }

        #[test]
        fn a_vault_doubles_the_stored_gold_only_for_the_buildings_in_its_cross() {
            let vaulted = Lot::new(1, 0);
            let mut sim = planning(
                60,
                &[Decree::Mercenaries, Decree::Pay],
                |_| {},
                |board| {
                    board.place(vaulted, Construction::new(ConstructionKind::Barracks));
                    board.place_upgrade(Lot::new(0, 0), UpgradeKind::Vault);
                },
            );
            start_battle(&mut sim);
            let sizes = squad_sizes(&mut sim);
            assert_eq!(sizes[&vaulted], sizes[&CENTER] + 1);
            let damage = swing_damage(&mut sim, &[CENTER, vaulted]);
            let base = warrior_damage(&sim);
            assert!((damage[&CENTER] / base - 1.06).abs() < 1e-3, "{damage:?}");
            assert!((damage[&vaulted] / base - 1.12).abs() < 1e-3, "{damage:?}");
        }

        #[test]
        fn with_the_kings_treasure_the_uncapped_interest_grows_the_bonus_between_rounds() {
            let second_round_hoard = |treasure: bool| {
                let mut sim = planning(
                    1000,
                    &[Decree::Mercenaries],
                    |balance| balance.hoard.mercenary_max_bonus = 100.0,
                    |board| {
                        let market = Lot::new(2, 2);
                        board.place(market, Construction::at_level(ConstructionKind::Market, 3));
                        if treasure {
                            board.transform(market, Fusion::KingsTreasure);
                        }
                    },
                );
                start_battle(&mut sim);
                assert_eq!(sim.resource::<Hoard>().gold, 1000);
                win_round(&mut sim);
                start_battle(&mut sim);
                sim.resource::<Hoard>().gold
            };
            let capped = second_round_hoard(false);
            let uncapped = second_round_hoard(true);
            let balance = Balance::default();
            let bonus = |gold| {
                let hired = Decrees::with(&[Decree::Mercenaries]);
                let hoard = HoardBalance {
                    mercenary_max_bonus: 100.0,
                    ..balance.hoard
                };
                mercenary_bonus(gold, 0, &hired, &hoard)
            };
            assert!(uncapped >= 1100, "ouro {uncapped}");
            assert!(bonus(uncapped) > bonus(1000) + 0.099);
            assert!(bonus(uncapped) > bonus(capped) + 0.05);
        }
    }
}
