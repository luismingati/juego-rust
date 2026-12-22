use bevy::prelude::*;

use crate::cards::decree_choice::offer_decree_choice;
use crate::core::rng::GameRng;
use crate::game::GameSet;
use crate::rounds::calendar::BossHistory;
use crate::rounds::decisions::{PendingDecision, its_turn};
use crate::rounds::enemy_choice::offer_factions;
use crate::rounds::traits::{PermanentTraits, WaveTrait, WaveTraits, draw_traits};
use crate::rounds::{RoundState, RunPhase, WaveSchedule};

pub struct TraitChoicePlugin;

impl Plugin for TraitChoicePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PermanentTraits>()
            .init_resource::<TraitChoice>()
            .add_message::<ChooseTrait>()
            .add_systems(
                OnEnter(RunPhase::Spoils),
                offer_traits
                    .after(offer_factions)
                    .after(offer_decree_choice),
            )
            .add_systems(
                FixedUpdate,
                its_turn(PendingDecision::Trait)
                    .pipe(choose_trait)
                    .in_set(GameSet::Orders),
            );
    }
}

pub const TRAIT_OPTIONS: usize = 2;

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TraitChoice {
    pub options: Option<[WaveTrait; TRAIT_OPTIONS]>,
}

impl TraitChoice {
    pub fn offering(options: [WaveTrait; TRAIT_OPTIONS]) -> Self {
        Self {
            options: Some(options),
        }
    }

    pub fn pending(&self) -> bool {
        self.options.is_some()
    }

    pub fn option(&self, index: usize) -> Option<WaveTrait> {
        self.options?.get(index).copied()
    }
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChooseTrait {
    pub option: usize,
}

pub fn trait_options(
    permanent: PermanentTraits,
    rng: &mut GameRng,
) -> Option<[WaveTrait; TRAIT_OPTIONS]> {
    if permanent.is_full() {
        return None;
    }
    let taken = WaveTraits::NONE.with_permanent(permanent);
    let drawn: Vec<WaveTrait> = draw_traits(TRAIT_OPTIONS, taken, rng).iter().collect();
    drawn.try_into().ok()
}

fn offer_traits(
    round: Res<RoundState>,
    bosses: Res<BossHistory>,
    permanent: Res<PermanentTraits>,
    mut rng: ResMut<GameRng>,
    mut choice: ResMut<TraitChoice>,
) {
    if bosses.just_fell(round.round) && !choice.pending() {
        choice.options = trait_options(*permanent, &mut rng);
    }
}

fn choose_trait(
    In(its_turn): In<bool>,
    mut requests: MessageReader<ChooseTrait>,
    mut choice: ResMut<TraitChoice>,
    mut permanent: ResMut<PermanentTraits>,
    mut schedule: ResMut<WaveSchedule>,
) {
    for request in requests.read().filter(|_| its_turn) {
        let Some(chosen) = choice.option(request.option) else {
            continue;
        };
        *choice = TraitChoice::default();
        keep_trait(chosen, &mut permanent, &mut schedule);
    }
}

pub fn keep_trait(
    wave_trait: WaveTrait,
    permanent: &mut PermanentTraits,
    schedule: &mut WaveSchedule,
) {
    permanent.add(wave_trait);
    schedule.plan = schedule
        .plan
        .take()
        .map(|plan| plan.with_permanent_traits(*permanent));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::levels::{ChooseSpecialization, Specialization};
    use crate::board::{Board, Construction, ConstructionKind, Lot};
    use crate::cards::decree_choice::{ChooseDecree, DecreeChoice, DecreeOrigin};
    use crate::cards::decrees::Decrees;
    use crate::cards::hand::{Hand, RerollHand};
    use crate::core::sim::Sim;
    use crate::economy::Treasury;
    use crate::rounds::ark::Ark;
    use crate::rounds::decisions::pending_decision;
    use crate::rounds::enemy_choice::{ChooseFaction, EnemyChoice};
    use crate::rounds::reign::{EndReign, KeepReigning};
    use crate::rounds::waves::{WavePlan, wave_preview};
    use crate::rounds::{StartBattle, WaveEnemy};
    use crate::units::combat::Health;

    fn phase(sim: &Sim) -> RunPhase {
        *sim.world().resource::<State<RunPhase>>().get()
    }

    fn send<M: Message>(sim: &mut Sim, message: M) {
        sim.world_mut().write_message(message);
        sim.step();
        sim.step();
    }

    fn permanent(sim: &Sim) -> Vec<WaveTrait> {
        sim.resource::<PermanentTraits>().iter().collect()
    }

    fn offered(sim: &Sim) -> Option<[WaveTrait; TRAIT_OPTIONS]> {
        sim.resource::<TraitChoice>().options
    }

    fn plan(sim: &Sim) -> WavePlan {
        sim.resource::<WaveSchedule>().plan.expect("sem Onda")
    }

    fn pending(sim: &Sim) -> Option<PendingDecision> {
        pending_decision(sim.world())
    }

    fn bearers(sim: &mut Sim) -> Vec<(WaveEnemy, WaveTraits)> {
        sim.world_mut()
            .query::<(&WaveEnemy, &WaveTraits)>()
            .iter(sim.world())
            .map(|(enemy, traits)| (*enemy, *traits))
            .collect()
    }

    fn plan_round(sim: &mut Sim, round: u32) {
        sim.world_mut().resource_mut::<RoundState>().round = round;
        sim.start_rounds();
        sim.step();
    }

    fn begin_battle(sim: &mut Sim) -> Vec<(WaveEnemy, WaveTraits)> {
        send(sim, StartBattle);
        assert_eq!(phase(sim), RunPhase::Battle);
        assert!(sim.run_until(5.0, |sim| !bearers(sim).is_empty()));
        bearers(sim)
    }

    fn kill_the_boss(sim: &mut Sim) {
        begin_battle(sim);
        let boss = sim
            .world_mut()
            .query::<(Entity, &WaveEnemy)>()
            .iter(sim.world())
            .find(|(_, enemy)| enemy.spec.is_boss())
            .map(|(entity, _)| entity)
            .expect("Onda sem Chefe");
        sim.edit::<Health>(boss, |health| health.current = 0.0);
        assert!(sim.run_until(3.0, |sim| phase(sim) != RunPhase::Battle));
        sim.step();
    }

    fn at_the_victory_screen() -> Sim {
        let mut sim = Sim::new_run();
        sim.step();
        plan_round(&mut sim, 15);
        kill_the_boss(&mut sim);
        assert_eq!(phase(&sim), RunPhase::Victory);
        sim
    }

    fn leave_the_spoils(sim: &mut Sim) {
        assert_eq!(phase(sim), RunPhase::Spoils);
        send(sim, ChooseFaction { option: 0 });
        assert!(sim.run_until(1.0, |sim| phase(sim) == RunPhase::Planning));
    }

    fn planning_after_the_first_boss() -> Sim {
        let mut sim = at_the_victory_screen();
        send(&mut sim, KeepReigning);
        leave_the_spoils(&mut sim);
        sim
    }

    fn beat_the_boss_of(sim: &mut Sim, round: u32) {
        plan_round(sim, round);
        kill_the_boss(sim);
        leave_the_spoils(sim);
    }

    #[test]
    fn after_the_boss_come_the_trait_then_the_decree_then_the_buildings_and_only_then_the_battle() {
        let mut sim = planning_after_the_first_boss();
        let lot = Lot::new(0, 0);
        sim.world_mut()
            .resource_mut::<Board>()
            .place(lot, Construction::at_level(ConstructionKind::Archery, 3));
        assert_eq!(pending(&sim), Some(PendingDecision::Trait));
        assert_eq!(sim.resource::<DecreeChoice>().origin, DecreeOrigin::Boss);
        let decrees = sim.resource::<DecreeChoice>().options.expect("3 Decretos");
        send(&mut sim, StartBattle);
        assert_eq!(phase(&sim), RunPhase::Planning);
        send(&mut sim, ChooseDecree { option: 0 });
        assert_eq!(sim.resource::<Decrees>(), Decrees::default());

        let gold = sim.resource::<Treasury>().gold;
        send(&mut sim, ChooseTrait { option: 1 });
        assert_eq!(pending(&sim), Some(PendingDecision::Decree));
        send(&mut sim, StartBattle);
        assert_eq!(phase(&sim), RunPhase::Planning);

        send(&mut sim, ChooseDecree { option: 2 });
        assert_eq!(sim.resource::<Decrees>(), Decrees::with(&[decrees[2]]));
        assert_eq!(sim.resource::<Treasury>().gold, gold);
        assert_eq!(pending(&sim), Some(PendingDecision::Specialization));

        send(
            &mut sim,
            ChooseSpecialization {
                lot,
                specialization: Specialization::FireArrows,
            },
        );
        assert_eq!(pending(&sim), None);
        begin_battle(&mut sim);
    }

    #[test]
    fn with_the_trait_pending_a_planning_order_is_refused() {
        let mut sim = planning_after_the_first_boss();
        sim.world_mut().insert_resource(DecreeChoice::default());
        sim.world_mut().resource_mut::<Treasury>().gold = 10_000;
        let hand = sim.resource::<Hand>();
        send(&mut sim, RerollHand);
        assert_eq!(sim.resource::<Hand>(), hand);
        assert_eq!(sim.resource::<Treasury>().gold, 10_000);
        send(&mut sim, ChooseTrait { option: 0 });
        send(&mut sim, RerollHand);
        assert!(sim.resource::<Treasury>().gold < 10_000);
    }

    #[test]
    fn ending_the_run_at_the_victory_opens_no_choice() {
        let mut sim = at_the_victory_screen();
        assert_eq!(pending(&sim), None);
        send(&mut sim, EndReign);
        assert_eq!(phase(&sim), RunPhase::Retired);
        assert_eq!(pending(&sim), None);
    }

    #[test]
    fn the_options_wait_unchanged_until_a_valid_answer_in_the_planning() {
        let mut sim = at_the_victory_screen();
        send(&mut sim, KeepReigning);
        let options = offered(&sim).expect("2 Traços");
        assert_ne!(options[0], options[1]);
        send(&mut sim, ChooseTrait { option: 0 });
        assert_eq!(offered(&sim), Some(options));
        leave_the_spoils(&mut sim);
        send(
            &mut sim,
            ChooseTrait {
                option: TRAIT_OPTIONS,
            },
        );
        sim.set_paused(true);
        sim.run_secs(1.0);
        sim.set_paused(false);
        sim.run_secs(1.0);
        assert_eq!(offered(&sim), Some(options));
        assert!(permanent(&sim).is_empty());
        send(&mut sim, ChooseTrait { option: 1 });
        assert_eq!(offered(&sim), None);
        assert_eq!(permanent(&sim), [options[1]]);
    }

    #[test]
    fn the_chosen_trait_reaches_the_very_next_wave_and_its_preview() {
        let mut sim = planning_after_the_first_boss();
        let drawn = sim.resource::<EnemyChoice>().chosen_for(16).unwrap().traits;
        let chosen = offered(&sim).unwrap()[0];
        send(&mut sim, ChooseTrait { option: 0 });
        send(&mut sim, ChooseDecree { option: 0 });
        let plan = plan(&sim);
        assert!(plan.traits.has(chosen));
        assert!(drawn.iter().all(|own| plan.traits.has(own)));
        assert_eq!(wave_preview(&plan).traits, plan.traits);
        let carried = begin_battle(&mut sim);
        assert_eq!(carried.len(), plan.unit_count());
        assert!(carried.iter().all(|(_, traits)| *traits == plan.traits));
    }

    #[test]
    fn the_escort_carries_the_permanent_traits_and_the_boss_does_not() {
        let mut sim = planning_after_the_first_boss();
        let chosen = offered(&sim).unwrap()[0];
        send(&mut sim, ChooseTrait { option: 0 });
        send(&mut sim, ChooseDecree { option: 0 });
        plan_round(&mut sim, 20);
        let carried = begin_battle(&mut sim);
        type Bearers = Vec<(WaveEnemy, WaveTraits)>;
        let (bosses, escort): (Bearers, Bearers) = carried
            .into_iter()
            .partition(|(enemy, _)| enemy.spec.is_boss());
        assert_eq!(bosses.len(), 1);
        assert!(bosses[0].1.is_empty());
        assert!(!escort.is_empty());
        assert!(escort.iter().all(|(_, traits)| traits.has(chosen)));
    }

    #[test]
    fn the_rematch_wave_carries_the_permanent_traits() {
        let mut sim = Sim::new_run();
        sim.step();
        sim.world_mut()
            .resource_mut::<PermanentTraits>()
            .add(WaveTrait::Swift);
        sim.world_mut().resource_mut::<BossHistory>().survivor = Some(Health::full(500.0));
        plan_round(&mut sim, 21);
        let carried = begin_battle(&mut sim);
        assert!(carried.iter().any(|(enemy, _)| enemy.spec.is_boss()));
        for (enemy, traits) in carried {
            assert_eq!(traits.has(WaveTrait::Swift), !enemy.spec.is_boss());
        }
    }

    #[test]
    fn three_bosses_fill_the_list_and_the_fourth_only_gives_a_decree() {
        let mut sim = planning_after_the_first_boss();
        for next_boss in [20, 25, 30] {
            let options = offered(&sim).expect("2 Traços");
            assert!(options.iter().all(|own| !permanent(&sim).contains(own)));
            send(&mut sim, ChooseTrait { option: 0 });
            send(&mut sim, ChooseDecree { option: 0 });
            sim.world_mut().insert_resource(Ark::default());
            beat_the_boss_of(&mut sim, next_boss);
        }
        assert_eq!(permanent(&sim).len(), 3);
        assert_eq!(offered(&sim), None);
        assert_eq!(pending(&sim), Some(PendingDecision::Decree));
        let drawn = sim.resource::<EnemyChoice>().chosen_for(31).unwrap().traits;
        assert!(drawn.iter().all(|own| !permanent(&sim).contains(&own)));
        assert_eq!(plan(&sim).traits.len(), drawn.len() + 3);
    }

    #[test]
    fn the_same_seed_draws_the_same_two_new_traits_until_the_list_is_full() {
        let mut owned = PermanentTraits::NONE;
        for wave_trait in [WaveTrait::Armored, WaveTrait::Swift] {
            owned.add(wave_trait);
            for seed in 0..100 {
                let draw = || trait_options(owned, &mut GameRng::seeded(seed)).unwrap();
                let [first, second] = draw();
                assert_ne!(first, second);
                assert!(!owned.has(first) && !owned.has(second));
                assert_eq!(draw(), [first, second]);
            }
        }
        owned.add(WaveTrait::Miserly);
        assert_eq!(trait_options(owned, &mut GameRng::seeded(1)), None);
    }
}
