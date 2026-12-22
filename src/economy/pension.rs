use bevy::prelude::*;

use crate::cards::decrees::{Decree, Decrees};
use crate::game::GameSet;
use crate::rounds::RunPhase;
use crate::units::Team;
use crate::units::combat::{UnitDied, despawn_dead};

pub struct PensionPlugin;

impl Plugin for PensionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FallenTroops>()
            .add_systems(OnEnter(RunPhase::Battle), forget_the_fallen)
            .add_systems(
                FixedUpdate,
                count_the_fallen
                    .in_set(GameSet::Cleanup)
                    .after(despawn_dead)
                    .run_if(in_state(RunPhase::Battle)),
            );
    }
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FallenTroops(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PensionBalance {
    pub deaths_per_payment: u32,
    pub gold: u32,
}

impl Default for PensionBalance {
    fn default() -> Self {
        Self {
            deaths_per_payment: 5,
            gold: 1,
        }
    }
}

pub fn pension(fallen: FallenTroops, decrees: &Decrees, balance: &PensionBalance) -> u32 {
    let payments = fallen.0 / balance.deaths_per_payment.max(1);
    payments * balance.gold * decrees.count(Decree::Pension)
}

fn forget_the_fallen(mut fallen: ResMut<FallenTroops>) {
    *fallen = FallenTroops::default();
}

fn count_the_fallen(mut deaths: MessageReader<UnitDied>, mut fallen: ResMut<FallenTroops>) {
    let troops = deaths.read().filter(|death| death.team == Team::Player);
    fallen.0 += troops.count() as u32;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::sim::Sim;
    use crate::economy::bounty::RoundGold;
    use crate::rounds::StartBattle;
    use crate::units::UnitKind;
    use crate::units::combat::Health;
    use crate::units::exhaustion::Exhaustion;

    #[test]
    fn every_five_deaths_pay_one_gold_per_copy() {
        let balance = PensionBalance::default();
        let paid = |deaths, copies| {
            let decrees = Decrees::with(&vec![Decree::Pension; copies]);
            pension(FallenTroops(deaths), &decrees, &balance)
        };
        assert_eq!([paid(4, 1), paid(5, 1), paid(14, 1)], [0, 1, 2]);
        assert_eq!([paid(10, 0), paid(10, 2)], [0, 4]);
    }

    fn fight_losing(kill: impl FnOnce(&mut Sim, &[Entity])) -> RoundGold {
        let mut sim = Sim::with_balance(|b| b.castle.max_health = 1e6);
        sim.spawn_castle();
        sim.start_rounds();
        sim.world_mut()
            .insert_resource(Decrees::with(&[Decree::Pension]));
        let troops: Vec<Entity> = (0..10)
            .map(|row| sim.spawn_player(UnitKind::Warrior, IVec2::new(12, 5 + row)))
            .collect();
        sim.world_mut().write_message(StartBattle);
        sim.step();
        sim.step();
        kill(&mut sim, &troops);
        let phase = |sim: &mut Sim| *sim.world().resource::<State<RunPhase>>().get();
        assert!(sim.run_until(5.0, |sim| phase(sim) == RunPhase::Spoils));
        sim.resource::<RoundGold>()
    }

    #[test]
    fn ten_deaths_in_the_battle_pay_two_gold_in_the_spoils() {
        let gold = fight_losing(|sim, troops| {
            for troop in troops {
                sim.edit::<Health>(*troop, |h| h.current = 0.0);
            }
        });
        assert_eq!(gold.pension, 2);
        let without = RoundGold { pension: 0, ..gold };
        assert_eq!(gold.total(), without.total() + 2);
    }

    #[test]
    fn exhaustion_deaths_pay_nothing() {
        let gold = fight_losing(|sim, troops| {
            sim.run_until(12.0, |sim| {
                !sim.resource::<crate::units::battle_cry::BattleStage>()
                    .is_forming()
            });
            let start = sim
                .resource::<crate::core::balance::Balance>()
                .exhaustion
                .start_secs;
            for troop in troops {
                sim.edit::<Health>(*troop, |h| h.current = 1e-3);
            }
            sim.world_mut().resource_mut::<Exhaustion>().fought_secs = start + 0.99;
        });
        assert_eq!(gold.pension, 0);
    }
}
