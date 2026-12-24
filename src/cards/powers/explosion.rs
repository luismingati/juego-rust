use bevy::prelude::*;

use crate::cards::powers::marks::{Mark, MarkTexts};
use crate::cards::powers::{Cast, CastField};
use crate::core::balance::Balance;
use crate::game::GameSet;
use crate::units::combat::despawn_dead;
use crate::units::decree_effects::{DeathTrigger, DeathTriggerQueue, PowerBlast};
use crate::units::kills::{Blow, EnemyKilled, KillClaim, credit_kills, kill_credit};

pub const MARKS: Option<MarkTexts> = Some([
    "Atordoa por 1,5 s",
    "Raio dobrado",
    "Quem morre nela explode",
]);

const STUN_SECS: f32 = 1.5;
const WIDER_RADIUS: f32 = 2.0;
const CHAINED_SHARE: f32 = 0.5;

pub struct ExplosionPlugin;

impl Plugin for ExplosionPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            detonate_the_fallen
                .in_set(GameSet::Cleanup)
                .after(credit_kills)
                .before(despawn_dead),
        );
    }
}

pub fn area_growth(copies: u32) -> f32 {
    if Mark::Tenth.reached(copies) {
        WIDER_RADIUS
    } else {
        1.0
    }
}

pub fn cast(cast: &Cast, field: &mut CastField) {
    let struck = field.damage_enemies(cast.center(), cast.radius(), cast.values.amount);
    if cast.reached(Mark::Fifth) {
        for survivor in struck.iter().filter(|hit| !hit.slain) {
            field.stun(survivor.enemy, STUN_SECS);
        }
    }
    if cast.reached(Mark::Twentieth) {
        let blast = PowerBlast {
            damage: cast.values.amount * CHAINED_SHARE,
            radius: cast.card.def().values.secondary,
        };
        let claim = KillClaim::new(kill_credit(Blow::Power)).linked(Some(field.chains.open()));
        for fallen in struck.iter().filter(|hit| hit.slain) {
            field.commands.entity(fallen.enemy).insert((claim, blast));
        }
    }
}

fn detonate_the_fallen(
    balance: Res<Balance>,
    mut kills: MessageReader<EnemyKilled>,
    primed: Query<&PowerBlast>,
    mut queue: ResMut<DeathTriggerQueue>,
) {
    for kill in kills.read() {
        if let Ok(blast) = primed.get(kill.enemy) {
            let trigger = DeathTrigger::PowerBlast {
                at: kill.position,
                blast: *blast,
            };
            queue.push_linked(trigger, Some(kill.chain), &balance.limits);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::CardId;
    use crate::cards::effects::PlayerCards;
    use crate::cards::powers::drill::{holding, missing_health, sturdy, use_power};
    use crate::core::grid::tile_center;
    use crate::core::sim::Sim;
    use crate::economy::Treasury;
    use crate::meta::loadout::RunLoadout;
    use crate::meta::trials::Trial;
    use crate::rounds::WaveEnemy;
    use crate::rounds::bosses::Boss;
    use crate::rounds::embargo_drill::{planning_on, start_battle, win_battle};
    use crate::rounds::waves::EnemySpec;
    use crate::units::UnitKind;
    use crate::units::chains::KillChains;
    use crate::units::combat::Health;
    use crate::units::control::Stunned;
    use crate::units::decree_effects::DeathTriggerStats;

    const TILE: IVec2 = IVec2::new(12, 8);

    fn foe(sim: &mut Sim, east: i32) -> Entity {
        sim.spawn_enemy(UnitKind::Warrior, TILE + IVec2::X * east)
    }

    fn sturdy_foe(sim: &mut Sim, east: i32) -> Entity {
        let foe = foe(sim, east);
        sturdy(sim, foe);
        foe
    }

    fn explode(sim: &mut Sim) {
        use_power(sim, 0, Some(tile_center(TILE)));
    }

    #[test]
    fn with_five_copies_whoever_survives_is_stunned_for_a_second_and_a_half() {
        for (copies, stuns) in [(4, false), (5, true)] {
            let mut sim = holding(CardId::Explosion, copies);
            let struck = sturdy_foe(&mut sim, 0);
            let away = sturdy_foe(&mut sim, 4);
            explode(&mut sim);
            assert_eq!(sim.has::<Stunned>(struck), stuns, "{copies}");
            assert!(!sim.has::<Stunned>(away));
            sim.run_secs(1.4);
            assert_eq!(sim.has::<Stunned>(struck), stuns, "{copies}");
            sim.run_secs(0.2);
            assert!(!sim.has::<Stunned>(struck));
        }
    }

    #[test]
    fn the_boss_is_hurt_but_never_stunned() {
        let mut sim = holding(CardId::Explosion, 5);
        let boss = sturdy_foe(&mut sim, 0);
        sim.world_mut().entity_mut(boss).insert(WaveEnemy {
            spec: EnemySpec::boss(Boss::Conqueror),
            position: 15,
        });
        explode(&mut sim);
        assert!(missing_health(&sim, boss) > 0.0);
        assert!(!sim.has::<Stunned>(boss));
    }

    fn frail_foe(sim: &mut Sim, east: i32) -> Entity {
        let foe = foe(sim, east);
        sim.edit::<Health>(foe, |health| health.current = 1.0);
        foe
    }

    fn near(found: f32, expected: f32) -> bool {
        (found - expected).abs() < 1.0
    }

    #[test]
    fn with_ten_copies_the_explosion_reaches_twice_as_far() {
        for (copies, lost) in [(9, 0.0), (10, 300.0)] {
            let mut sim = holding(CardId::Explosion, copies);
            let edge = sturdy_foe(&mut sim, 2);
            let beyond = sturdy_foe(&mut sim, 3);
            sim.edit::<Transform>(edge, |place| place.translation.x -= 4.0);
            explode(&mut sim);
            let found = missing_health(&sim, edge);
            assert!(near(found, lost), "{copies}: {found}");
            assert_eq!(missing_health(&sim, beyond), 0.0);
        }
    }

    fn fuse_line(sim: &mut Sim) -> (Vec<Entity>, Entity) {
        let line = [1, 2, 3, 4].map(|east| frail_foe(sim, east)).to_vec();
        let last = sturdy_foe(sim, 5);
        for (index, foe) in line.iter().chain([&last]).enumerate() {
            let at = tile_center(TILE) + Vec2::X * 60.0 * (index + 1) as f32;
            sim.edit::<Transform>(*foe, |place| {
                place.translation = at.extend(place.translation.z);
            });
        }
        (line, last)
    }

    #[test]
    fn with_twenty_copies_whoever_dies_explodes_and_every_blast_deals_the_same_half() {
        for (copies, chained, lost) in [(19, 0, 0.0), (20, 2, 300.0)] {
            let mut sim = holding(CardId::Explosion, copies);
            let (line, last) = fuse_line(&mut sim);
            explode(&mut sim);
            sim.run_secs(0.3);
            let fallen = line.iter().filter(|foe| !sim.is_alive(**foe)).count();
            assert_eq!(fallen, 2 + chained, "{copies}");
            let found = missing_health(&sim, last);
            assert!(near(found, lost), "{copies}: {found}");
            assert!(!sim.has::<Stunned>(last));
        }
    }

    #[test]
    fn each_use_opens_its_own_chain_and_every_death_in_it_counts() {
        let mut sim = holding(CardId::Explosion, 20);
        fuse_line(&mut sim);
        explode(&mut sim);
        sim.run_secs(0.3);
        assert_eq!(sim.resource::<KillChains>().longest(), 4);
        for east in [0, 1] {
            frail_foe(&mut sim, east);
        }
        explode(&mut sim);
        sim.run_secs(0.3);
        assert_eq!(sim.resource::<KillChains>().longest(), 4);
    }

    #[test]
    fn the_chain_never_fires_more_blasts_than_the_step_allows() {
        let mut sim = holding(CardId::Explosion, 20);
        sim.world_mut()
            .resource_mut::<Balance>()
            .limits
            .max_death_triggers_per_step = 2;
        for index in 0..9 {
            sim.spawn_enemy(
                UnitKind::Warrior,
                TILE + IVec2::new(index % 3 - 1, index / 3 - 1),
            );
        }
        explode(&mut sim);
        let mut fired = vec![sim.resource::<DeathTriggerStats>().fired];
        for _ in 0..8 {
            sim.step();
            fired.push(sim.resource::<DeathTriggerStats>().fired);
        }
        let per_step: Vec<u32> = fired.windows(2).map(|pair| pair[1] - pair[0]).collect();
        assert_eq!(per_step, [2, 2, 2, 2, 1, 0, 0, 0]);
    }

    #[test]
    fn the_weight_of_gold_holds_every_blast_of_the_chain() {
        let mut sim = holding(CardId::Explosion, 20);
        sim.world_mut().resource_mut::<RunLoadout>().trial = Some(Trial::GoldWeight);
        sim.world_mut().resource_mut::<Treasury>().gold = 30;
        let (_, last) = fuse_line(&mut sim);
        explode(&mut sim);
        sim.run_secs(0.3);
        let gold = sim.resource::<Treasury>().gold as f32;
        let lost = missing_health(&sim, last);
        assert!((30.0..=gold).contains(&lost), "{lost}");
    }

    #[test]
    fn what_is_left_of_the_chain_when_the_battle_ends_never_explodes() {
        let mut sim = planning_on(3);
        for _ in 0..20 {
            let mut cards = sim.world_mut().resource_mut::<PlayerCards>();
            cards.collection.take_power(CardId::Explosion, 4);
        }
        sim.hold_the_line();
        start_battle(&mut sim);
        sim.world_mut()
            .resource_mut::<Balance>()
            .limits
            .max_death_triggers_per_step = 0;
        frail_foe(&mut sim, 0);
        explode(&mut sim);
        assert_eq!(sim.resource::<DeathTriggerQueue>().len(), 1);
        win_battle(&mut sim);
        assert!(sim.resource::<DeathTriggerQueue>().is_empty());
    }
}
