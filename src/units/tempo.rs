use bevy::prelude::*;

use crate::core::balance::Balance;
use crate::core::share::share_rounded_up;
use crate::economy::bounty::RoundGold;
use crate::meta::loadout::RunLoadout;
use crate::meta::omens::{Omen, OmenBalance};
use crate::rounds::waves::{WaveBalance, WavePlan, enemy_points, gold_for_kill};
use crate::rounds::{RunPhase, WaveSchedule, begin_battle};
use crate::units::combat::{AttackCooldown, CombatStep, resolve_attacks};
use crate::units::exhaustion::Exhaustion;
use crate::units::kills::hastened;
use crate::units::{Team, Unit};

pub struct TempoPlugin;

impl Plugin for TempoPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GoldRush>()
            .add_systems(
                OnEnter(RunPhase::Battle),
                open_gold_rush.after(begin_battle),
            )
            .add_systems(OnExit(RunPhase::Battle), close_gold_rush)
            .add_systems(
                FixedUpdate,
                (stoke_gold_rush, pace_troops)
                    .chain()
                    .in_set(CombatStep::Resolve)
                    .after(resolve_attacks),
            );
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TidePhase {
    pub high: bool,
    pub secs_left: f32,
}

pub fn tide_phase(fought_secs: f32, turn_secs: f32) -> TidePhase {
    let turns = (fought_secs / turn_secs).floor();
    TidePhase {
        high: (turns as u32).is_multiple_of(2),
        secs_left: turn_secs - (fought_secs - turns * turn_secs),
    }
}

pub fn tide_cadence(phase: TidePhase, balance: &OmenBalance) -> f32 {
    match phase.high {
        true => balance.high_tide_cadence,
        false => balance.low_tide_cadence,
    }
}

pub fn plain_wave_gold(plan: &WavePlan, balance: &WaveBalance) -> u32 {
    plan.units()
        .map(|spec| gold_for_kill(enemy_points(*spec, balance) * plan.empowerment, balance))
        .fold(0, u32::saturating_add)
}

pub fn rush_trigger(wave_gold: u32, share: f32) -> u32 {
    share_rounded_up(wave_gold, share).max(1)
}

#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct GoldRush {
    pub trigger: u32,
    pub fired: u32,
    pub secs_left: f32,
}

impl GoldRush {
    pub fn opening(trigger: u32) -> Self {
        Self {
            trigger,
            ..Self::default()
        }
    }

    pub fn stoke(&mut self, from_kills: u32, secs: f32) {
        let reached = from_kills.checked_div(self.trigger).unwrap_or(0);
        let fires = reached.saturating_sub(self.fired);
        self.fired += fires;
        self.secs_left += fires as f32 * secs;
    }

    pub fn cool(&mut self, dt: f32) {
        self.secs_left = (self.secs_left - dt).max(0.0);
    }

    pub fn missing(&self, from_kills: u32) -> u32 {
        self.trigger - from_kills.checked_rem(self.trigger).unwrap_or(0)
    }
}

pub fn omen_cadence(
    omen: Option<Omen>,
    fought_secs: f32,
    rush: &GoldRush,
    balance: &OmenBalance,
) -> f32 {
    match omen {
        Some(Omen::Tide) => tide_cadence(tide_phase(fought_secs, balance.tide_secs), balance),
        Some(Omen::GoldRush) if rush.secs_left > 0.0 => balance.rush_cadence,
        _ => 0.0,
    }
}

fn open_gold_rush(
    balance: Res<Balance>,
    loadout: Res<RunLoadout>,
    schedule: Res<WaveSchedule>,
    mut rush: ResMut<GoldRush>,
) {
    let plan = schedule
        .plan
        .as_ref()
        .filter(|_| loadout.has_omen(Omen::GoldRush));
    *rush = plan.map_or(GoldRush::default(), |plan| {
        let gold = plain_wave_gold(plan, &balance.waves);
        GoldRush::opening(rush_trigger(gold, balance.omens.rush_share))
    });
}

fn close_gold_rush(mut rush: ResMut<GoldRush>) {
    *rush = GoldRush::default();
}

fn stoke_gold_rush(balance: Res<Balance>, gold: Res<RoundGold>, mut rush: ResMut<GoldRush>) {
    if rush.trigger > 0 {
        rush.stoke(gold.from_kills, balance.omens.rush_secs);
    }
}

fn pace_troops(
    time: Res<Time>,
    balance: Res<Balance>,
    loadout: Res<RunLoadout>,
    exhaustion: Res<Exhaustion>,
    mut rush: ResMut<GoldRush>,
    mut troops: Query<(&Team, &mut AttackCooldown), With<Unit>>,
) {
    let cadence = omen_cadence(loadout.omen, exhaustion.fought_secs, &rush, &balance.omens);
    if cadence == 0.0 {
        return;
    }
    let dt = time.delta_secs();
    for (_, mut cooldown) in troops
        .iter_mut()
        .filter(|(team, cooldown)| **team == Team::Player && cooldown.0 > 0.0)
    {
        cooldown.0 = hastened(cooldown.0, cadence, dt);
    }
    if rush.secs_left > 0.0 {
        rush.cool(dt);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::squads::SquadMember;
    use crate::board::{Board, Construction, ConstructionKind, Lot};
    use crate::buildings::tower::TowerGun;
    use crate::cards::decrees::{Decree, Decrees};
    use crate::core::sim::Sim;
    use crate::economy::bounty::KillGoldEarned;
    use crate::rounds::traits::{WaveTrait, WaveTraits};
    use crate::rounds::{StartBattle, WaveEnemy};
    use crate::units::combat::Health;
    use bevy::ecs::message::Messages;

    #[test]
    fn the_tide_rises_for_ten_seconds_and_ebbs_for_ten() {
        let high_at = |secs| tide_phase(secs, 10.0).high;
        assert_eq!(
            [0.0, 9.9, 10.0, 19.9, 20.0, 30.0].map(high_at),
            [true, true, false, false, true, false]
        );
        assert!((tide_phase(13.0, 10.0).secs_left - 7.0).abs() < 1e-3);
        assert_eq!(tide_phase(20.0, 10.0).secs_left, 10.0);
    }

    #[test]
    fn the_cadence_only_changes_with_the_two_omens_of_tempo() {
        let balance = OmenBalance::default();
        let calm = GoldRush::opening(10);
        let hot = GoldRush {
            secs_left: 1.0,
            ..calm
        };
        let cadence = |omen, secs, rush| omen_cadence(omen, secs, rush, &balance);
        assert_eq!(cadence(None, 0.0, &hot), 0.0);
        assert_eq!(cadence(Some(Omen::Storm), 0.0, &hot), 0.0);
        assert_eq!(
            cadence(Some(Omen::Tide), 0.0, &calm),
            balance.high_tide_cadence
        );
        assert_eq!(
            cadence(Some(Omen::Tide), 12.0, &calm),
            balance.low_tide_cadence
        );
        assert_eq!(cadence(Some(Omen::GoldRush), 0.0, &calm), 0.0);
        assert_eq!(
            cadence(Some(Omen::GoldRush), 0.0, &hot),
            balance.rush_cadence
        );
    }

    #[test]
    fn the_trigger_is_a_fifth_rounded_up_and_never_zero() {
        assert_eq!(
            [0, 1, 5, 40, 41, 100].map(|gold| rush_trigger(gold, 0.2)),
            [1, 1, 1, 8, 9, 20]
        );
    }

    #[test]
    fn the_times_add_up_and_the_change_is_kept_for_the_next_one() {
        let mut rush = GoldRush::opening(10);
        rush.stoke(9, 5.0);
        assert_eq!((rush.secs_left, rush.missing(9)), (0.0, 1));
        rush.stoke(12, 5.0);
        assert_eq!((rush.secs_left, rush.missing(12)), (5.0, 8));
        rush.cool(2.0);
        rush.stoke(20, 5.0);
        assert_eq!(rush.secs_left, 8.0);
        rush.stoke(55, 5.0);
        assert_eq!((rush.secs_left, rush.missing(55)), (23.0, 5));
        rush.cool(100.0);
        assert_eq!(rush.secs_left, 0.0);
    }

    const LOT: Lot = Lot::new(1, 1);

    fn battle(omen: Option<Omen>, kind: ConstructionKind) -> Sim {
        let edit = |balance: &mut Balance| {
            balance.formation_max_secs = 0.0;
            balance.detection_radius = 0.0;
        };
        let mut sim = match omen {
            Some(omen) => Sim::build_with(omen, edit),
            None => Sim::build(crate::game::Scenario::NewRun, edit),
        };
        sim.step();
        sim.world_mut()
            .resource_mut::<Board>()
            .place(LOT, Construction::new(kind));
        sim.hold_the_line();
        sim.step();
        start_battle(&mut sim);
        sim
    }

    fn start_battle(sim: &mut Sim) {
        sim.world_mut().write_message(StartBattle);
        let fighting = |sim: &mut Sim| sim.resource::<Exhaustion>().fought_secs > 0.0;
        assert!(sim.run_until(10.0, fighting));
    }

    fn troop(sim: &mut Sim) -> Entity {
        sim.world_mut()
            .query_filtered::<Entity, With<SquadMember>>()
            .iter(sim.world())
            .next()
            .expect("tropa")
    }

    fn tower(sim: &mut Sim) -> Entity {
        sim.world_mut()
            .query_filtered::<Entity, With<TowerGun>>()
            .iter(sim.world())
            .next()
            .expect("torre")
    }

    fn recovered_in_a_second(sim: &mut Sim, fighter: Entity) -> f32 {
        const FAR: f32 = 1_000.0;
        sim.edit::<AttackCooldown>(fighter, |cooldown| cooldown.0 = FAR);
        sim.run_secs(1.0);
        FAR - sim.get::<AttackCooldown>(fighter).0
    }

    fn fought_for(sim: &mut Sim, secs: f32) {
        sim.world_mut().resource_mut::<Exhaustion>().fought_secs = secs;
    }

    #[track_caller]
    fn assert_near(found: f32, expected: f32) {
        assert!((found - expected).abs() < 0.03, "{found} != {expected}");
    }

    #[test]
    fn troops_recover_faster_in_the_high_tide_and_slower_in_the_low_one() {
        let mut calm = battle(None, ConstructionKind::Barracks);
        let warrior = troop(&mut calm);
        assert_near(recovered_in_a_second(&mut calm, warrior), 1.0);
        let mut sim = battle(Some(Omen::Tide), ConstructionKind::Barracks);
        let warrior = troop(&mut sim);
        let omens = sim.resource::<Balance>().omens.clone();
        assert_near(
            recovered_in_a_second(&mut sim, warrior),
            1.0 + omens.high_tide_cadence,
        );
        fought_for(&mut sim, 12.0);
        assert_near(
            recovered_in_a_second(&mut sim, warrior),
            1.0 + omens.low_tide_cadence,
        );
    }

    #[test]
    fn the_low_tide_does_not_hold_a_blow_that_is_ready() {
        let mut sim = battle(Some(Omen::Tide), ConstructionKind::Barracks);
        let warrior = troop(&mut sim);
        fought_for(&mut sim, 12.0);
        sim.edit::<AttackCooldown>(warrior, |cooldown| cooldown.0 = 0.0);
        sim.run_secs(0.5);
        assert_eq!(sim.get::<AttackCooldown>(warrior).0, 0.0);
    }

    #[test]
    fn the_tide_leaves_towers_and_enemies_alone() {
        let mut sim = battle(Some(Omen::Tide), ConstructionKind::Tower);
        let tower = tower(&mut sim);
        assert_near(recovered_in_a_second(&mut sim, tower), 1.0);
        let enemy = enemies(&mut sim)[0];
        assert_near(recovered_in_a_second(&mut sim, enemy), 1.0);
    }

    #[test]
    fn the_tide_waits_for_the_cry() {
        let mut sim = Sim::new_run_with(Omen::Tide);
        sim.step();
        sim.world_mut().write_message(StartBattle);
        sim.run_secs(0.5);
        assert_eq!(sim.resource::<Exhaustion>().fought_secs, 0.0);
    }

    fn enemies(sim: &mut Sim) -> Vec<Entity> {
        sim.world_mut()
            .query_filtered::<Entity, With<WaveEnemy>>()
            .iter(sim.world())
            .collect()
    }

    fn slay(sim: &mut Sim, enemy: Entity) {
        sim.edit::<Health>(enemy, |health| health.current = 0.0);
        sim.step();
        sim.step();
    }

    fn slay_until_the_rush(sim: &mut Sim) -> usize {
        for (slain, enemy) in enemies(sim).into_iter().enumerate() {
            if sim.resource::<GoldRush>().fired > 0 {
                return slain;
            }
            slay(sim, enemy);
        }
        usize::MAX
    }

    fn rush_battle(decrees: &[Decree], traits: WaveTraits) -> Sim {
        let mut sim = Sim::build_with(Omen::GoldRush, |balance| {
            balance.formation_max_secs = 0.0;
            balance.detection_radius = 0.0;
            balance.waves.first_round_budget = 60.0;
        });
        sim.step();
        sim.world_mut().insert_resource(Decrees::with(decrees));
        let mut schedule = sim.world_mut().resource_mut::<WaveSchedule>();
        schedule.plan = schedule.plan.take().map(|plan| plan.with_traits(traits));
        start_battle(&mut sim);
        sim
    }

    #[test]
    fn the_gold_of_the_kills_quickens_the_cadence_for_a_while() {
        let mut sim = rush_battle(&[], WaveTraits::NONE);
        let warrior = troop(&mut sim);
        sim.edit::<Health>(warrior, |health| *health = Health::full(1_000_000.0));
        assert_near(recovered_in_a_second(&mut sim, warrior), 1.0);
        assert!(slay_until_the_rush(&mut sim) < usize::MAX);
        let rush_cadence = sim.resource::<Balance>().omens.rush_cadence;
        assert_near(recovered_in_a_second(&mut sim, warrior), 1.0 + rush_cadence);
        let secs_left = sim.resource::<GoldRush>().secs_left;
        assert!(secs_left > 3.0 && secs_left < 5.0, "{secs_left}");
        sim.run_secs(4.5);
        assert_near(recovered_in_a_second(&mut sim, warrior), 1.0);
    }

    #[test]
    fn bonus_gold_fires_sooner_without_moving_the_trigger() {
        let mut plain = rush_battle(&[], WaveTraits::NONE);
        let mut rich = rush_battle(&[Decree::WarSpoils], WaveTraits::NONE);
        assert_eq!(
            plain.resource::<GoldRush>().trigger,
            rich.resource::<GoldRush>().trigger
        );
        assert!(slay_until_the_rush(&mut rich) < slay_until_the_rush(&mut plain));
    }

    #[test]
    fn a_miserly_wave_never_starts_a_rush() {
        let mut sim = rush_battle(&[], WaveTraits::one(WaveTrait::Miserly));
        let half = enemies(&mut sim).len() / 2;
        for enemy in enemies(&mut sim).into_iter().take(half) {
            slay(&mut sim, enemy);
        }
        let earned = sim.world().resource::<Messages<KillGoldEarned>>();
        assert!(earned.is_empty());
        assert_eq!(sim.resource::<GoldRush>().fired, 0);
    }

    #[test]
    fn the_rush_ends_with_the_battle() {
        let mut sim = rush_battle(&[], WaveTraits::NONE);
        slay_until_the_rush(&mut sim);
        for enemy in enemies(&mut sim) {
            slay(&mut sim, enemy);
        }
        assert!(sim.run_until(5.0, |sim| {
            *sim.world().resource::<State<RunPhase>>().get() != RunPhase::Battle
        }));
        assert_eq!(sim.resource::<GoldRush>(), GoldRush::default());
    }
}
