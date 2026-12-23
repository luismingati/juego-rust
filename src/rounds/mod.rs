use bevy::ecs::message::Messages;
use bevy::prelude::*;

use crate::board::{Board, ConstructionKind, market_income};
use crate::buildings::destruction::CastleDestroyed;
use crate::buildings::{Building, BuildingKind};
use crate::cards::decrees::Decrees;
use crate::cards::effects::PlayerCards;
use crate::cards::growth::bank_income;
use crate::cards::powers::UsePower;
use crate::cards::seals::{Seal, sealed_in_play};
use crate::core::balance::Balance;
use crate::core::formation::formation_offsets;
use crate::core::grid::{Grid, tile_center};
use crate::core::rng::GameRng;
use crate::economy::Treasury;
use crate::economy::bounty::RoundGold;
use crate::economy::interest::round_interest;
use crate::economy::pension::{FallenTroops, pension};
use crate::game::GameSet;
use crate::meta::loadout::RunLoadout;
use crate::meta::relics::loadout_effects;
use crate::rounds::calendar::{BossHistory, CalendarDay, calendar};
use crate::rounds::decisions::Decisions;
use crate::rounds::enemy_choice::{EnemyChoice, reward_times};
use crate::rounds::reign::VictoryWon;
use crate::rounds::restart::RunSetup;
use crate::rounds::run_effects::{RunEffects, wave_of_the_day};
use crate::rounds::speed::FinalBlow;
use crate::rounds::traits::{PermanentTraits, WaveTraits};
use crate::rounds::waves::{
    EnemySpec, WaveBalance, WavePlan, enemy_faction, enemy_modifiers, enemy_points, plan_wave,
};
use crate::units::combat::{DamageScale, Health, despawn_dead};
use crate::units::flight::flee;
use crate::units::{Faction, Team, Unit, spawn_unit};
use crate::world::map::walkable_rect;

pub mod ark;
mod ark_reveal;
pub mod ark_view;
pub mod audience;
pub mod battle_report;
pub mod bosses;
pub mod calendar;
pub mod decisions;
pub mod embargo;
#[cfg(test)]
pub mod embargo_drill;
pub mod enemy_choice;
pub mod enemy_looks;
pub mod fasting;
pub mod permanent_traits_view;
pub mod prizes;
pub mod reign;
pub mod reinforcements;
pub mod restart;
pub mod run_effects;
pub mod run_stats;
pub mod second_dawn;
pub mod speed;
pub mod trait_choice;
pub mod trait_choice_view;
pub mod traits;
pub mod waves;

#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MorningStep {
    Begin,
    Today,
    Hand,
    Reward,
    FactionCard,
    Marks,
    Audience,
    Embargo,
}

#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BattleEndStep {
    Tally,
    Growth,
    Harvest,
    Aging,
}

#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SpoilsStep {
    Begin,
    Growth,
    Expiry,
    Factions,
    Fire,
    Decrees,
    Traits,
    Ark,
}

pub struct RoundsPlugin;

impl Plugin for RoundsPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<RunPhase>()
            .init_state::<PauseState>()
            .init_resource::<RoundState>()
            .init_resource::<BossHistory>()
            .init_resource::<WaveSchedule>()
            .add_message::<PlanningStarted>()
            .add_message::<BattleStarted>()
            .add_message::<BattleEnded>()
            .add_message::<StartBattle>()
            .add_message::<LeaveSpoils>()
            .add_message::<WaveArrived>()
            .add_systems(RunSetup, begin_run)
            .configure_sets(
                OnEnter(RunPhase::Planning),
                (
                    MorningStep::Begin,
                    MorningStep::Today,
                    MorningStep::Hand,
                    MorningStep::Reward,
                    MorningStep::FactionCard,
                    MorningStep::Marks,
                    MorningStep::Audience,
                    MorningStep::Embargo,
                )
                    .chain(),
            )
            .configure_sets(
                OnExit(RunPhase::Battle),
                (
                    BattleEndStep::Tally,
                    BattleEndStep::Growth,
                    BattleEndStep::Harvest,
                    BattleEndStep::Aging,
                )
                    .chain(),
            )
            .configure_sets(
                OnEnter(RunPhase::Spoils),
                (
                    SpoilsStep::Begin,
                    SpoilsStep::Growth,
                    SpoilsStep::Expiry,
                    SpoilsStep::Factions,
                    SpoilsStep::Fire,
                    SpoilsStep::Decrees,
                    SpoilsStep::Traits,
                    SpoilsStep::Ark,
                )
                    .chain(),
            )
            .add_systems(
                OnEnter(RunPhase::Planning),
                begin_planning.in_set(MorningStep::Begin),
            )
            .add_systems(OnEnter(RunPhase::Battle), begin_battle)
            .add_systems(
                OnEnter(RunPhase::Spoils),
                begin_spoils.in_set(SpoilsStep::Begin),
            )
            .add_systems(
                FixedUpdate,
                start_battle
                    .in_set(GameSet::Orders)
                    .run_if(in_state(RunPhase::Planning)),
            )
            .add_systems(
                FixedUpdate,
                reshape_wave
                    .in_set(GameSet::Economy)
                    .run_if(in_state(RunPhase::Planning))
                    .run_if(resource_changed::<RunEffects>),
            )
            .add_systems(
                FixedUpdate,
                leave_spoils
                    .in_set(GameSet::Orders)
                    .run_if(in_state(RunPhase::Spoils)),
            )
            .add_systems(
                FixedUpdate,
                release_wave
                    .in_set(GameSet::Economy)
                    .run_if(in_state(RunPhase::Battle)),
            )
            .add_systems(FixedUpdate, scale_wave_enemies.in_set(GameSet::Ai))
            .add_systems(
                FixedUpdate,
                (
                    detect_boss_defeat.run_if(not(resource_exists::<FinalBlow>)),
                    conclude_battle
                        .run_if(in_state(RunPhase::Battle))
                        .run_if(not(resource_exists::<FinalBlow>)),
                    detect_defeat,
                )
                    .chain()
                    .in_set(GameSet::Cleanup)
                    .before(despawn_dead)
                    .run_if(run_active),
            )
            .add_systems(
                PostUpdate,
                (
                    discard::<UsePower>,
                    discard::<StartBattle>,
                    discard::<LeaveSpoils>,
                )
                    .run_if(in_state(PauseState::Paused)),
            );
        app.add_plugins((
            run_effects::RunEffectsPlugin,
            audience::AudiencePlugin,
            run_stats::RunStatsPlugin,
            bosses::BossesPlugin,
            reinforcements::ReinforcementsPlugin,
            reign::ReignPlugin,
            restart::RestartPlugin,
            battle_report::BattleReportPlugin,
            enemy_choice::EnemyChoicePlugin,
            (
                embargo::EmbargoPlugin,
                fasting::FastingPlugin,
                ark::ArkPlugin,
            ),
            speed::SpeedPlugin,
            traits::TraitsPlugin,
            trait_choice::TraitChoicePlugin,
            second_dawn::SecondDawnPlugin,
        ));
    }
}

pub struct RoundsViewPlugin;

impl Plugin for RoundsViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            traits::TraitsViewPlugin,
            trait_choice_view::TraitChoiceViewPlugin,
            permanent_traits_view::PermanentTraitsViewPlugin,
            ark_view::ArkViewPlugin,
            audience::view::AudienceViewPlugin,
            audience::pact_list::PactListPlugin,
            audience::marks::SeerMarksViewPlugin,
            audience::demo::AudienceDemoPlugin,
        ));
    }
}

#[derive(States, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RunPhase {
    #[default]
    Sandbox,
    Council,
    Planning,
    Battle,
    Spoils,
    Victory,
    Retired,
    Defeat,
}

impl RunPhase {
    pub fn pausable(self) -> bool {
        !matches!(
            self,
            Self::Council | Self::Victory | Self::Retired | Self::Defeat
        )
    }
}

#[derive(States, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PauseState {
    #[default]
    Running,
    Paused,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RoundBalance {
    pub round_income: u32,
    pub spoils_secs: f32,
    pub leak_per_point: f32,
    pub interest_step: u32,
    pub interest_base_cap: u32,
    pub interest_cap_per_round: u32,
    pub small_reward_gold: u32,
    pub large_reward_gold: u32,
    pub reward_repair_fraction: f32,
    pub first_trait_round: u32,
    pub two_trait_round: u32,
    pub war_traits: usize,
    pub reward_gold_per_round: u32,
    pub second_dawn_days: u32,
}

impl Default for RoundBalance {
    fn default() -> Self {
        Self {
            round_income: 40,
            spoils_secs: 6.0,
            leak_per_point: 15.0,
            interest_step: 10,
            interest_base_cap: 5,
            interest_cap_per_round: 1,
            small_reward_gold: 10,
            large_reward_gold: 20,
            reward_repair_fraction: 0.4,
            first_trait_round: 3,
            two_trait_round: 9,
            war_traits: 1,
            reward_gold_per_round: 2,
            second_dawn_days: 1,
        }
    }
}

#[derive(Resource, Clone, Debug, PartialEq)]
pub struct RoundState {
    pub round: u32,
    pub delay: u32,
    pub postponed: u32,
    pub survived: u32,
    pub spoils_left: f32,
    pub last_leak: f32,
    pub report_open: bool,
}

impl Default for RoundState {
    fn default() -> Self {
        Self {
            round: 1,
            delay: 0,
            postponed: 0,
            survived: 0,
            spoils_left: 0.0,
            last_leak: 0.0,
            report_open: false,
        }
    }
}

impl RoundState {
    pub fn today(&self) -> CalendarDay {
        CalendarDay {
            round: self.round,
            position: self.round.saturating_sub(self.delay).max(1),
            postponed: self.postponed,
        }
    }

    pub fn tomorrow(&self) -> CalendarDay {
        let mut next = self.clone();
        next.advance();
        next.today()
    }

    pub fn postpone(&mut self, days: u32) {
        self.postponed += days;
    }

    fn advance(&mut self) {
        self.round += 1;
        if self.postponed > 0 {
            self.postponed -= 1;
            self.delay += 1;
        }
    }
}

#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct WaveSchedule {
    pub plan: Option<WavePlan>,
    pub released: bool,
}

impl WaveSchedule {
    pub fn pending_specs(&self) -> impl Iterator<Item = EnemySpec> + '_ {
        self.plan
            .iter()
            .filter(|_| !self.released)
            .flat_map(|plan| plan.units().copied())
    }

    pub fn pending_units(&self) -> usize {
        self.pending_specs().count()
    }

    pub fn empowerment(&self) -> f32 {
        self.plan.as_ref().map_or(1.0, |plan| plan.empowerment)
    }

    pub fn cancel_pending(&mut self) {
        self.released = true;
    }
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlanningStarted {
    pub round: u32,
}

#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct BattleStarted {
    pub round: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BattleOutcome {
    WaveDefeated,
    TroopsDefeated,
}

#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub struct BattleEnded {
    pub round: u32,
    pub outcome: BattleOutcome,
    pub leak: f32,
}

#[derive(Message, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StartBattle;

#[derive(Message, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LeaveSpoils;

#[derive(Message, Clone, Debug, PartialEq)]
pub struct WaveArrived {
    pub faction: Faction,
    pub enemies: Vec<(Entity, Vec2)>,
}

impl WaveArrived {
    pub fn empower(&self, commands: &mut Commands, empowerment: f32) {
        for (enemy, _) in &self.enemies {
            commands.entity(*enemy).insert(Empowered(empowerment));
        }
    }
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct WaveEnemy {
    pub spec: EnemySpec,
    pub position: u32,
}

#[derive(Component, Clone, Copy, Debug, Default)]
pub struct UnscaledHealth;

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Empowered(pub f32);

pub fn empowerment_of(empowered: Option<&Empowered>) -> f32 {
    empowered.map_or(1.0, |empowered| empowered.0)
}

pub const ENTRY_TILE: IVec2 = IVec2::new(36, 10);

pub fn leak_damage(
    remaining: impl IntoIterator<Item = EnemySpec>,
    waves: &WaveBalance,
    per_point: f32,
) -> f32 {
    let points: f32 = remaining
        .into_iter()
        .map(|spec| enemy_points(spec, waves))
        .sum();
    points * per_point
}

pub fn battle_outcome(
    pending_enemies: usize,
    alive_enemies: usize,
    alive_troops: usize,
    towers_alone: bool,
) -> Option<BattleOutcome> {
    if pending_enemies == 0 && alive_enemies == 0 {
        Some(BattleOutcome::WaveDefeated)
    } else if alive_troops == 0 && !towers_alone {
        Some(BattleOutcome::TroopsDefeated)
    } else {
        None
    }
}

pub fn towers_stand_alone(board: &Board) -> bool {
    !board.has_troop_construction() && board.count(ConstructionKind::Tower) > 0
}

pub fn spoils_finished(secs_left: f32, continue_requested: bool) -> bool {
    continue_requested || secs_left <= 0.0
}

pub fn entry_position(grid: &Grid) -> Vec2 {
    tile_center(grid.nearest_free(ENTRY_TILE).unwrap_or(ENTRY_TILE))
}

pub fn accepting_orders(pause: Option<Res<State<PauseState>>>) -> bool {
    pause.is_none_or(|pause| *pause.get() == PauseState::Running)
}

pub fn world_running(
    phase: Option<Res<State<RunPhase>>>,
    pause: Option<Res<State<PauseState>>>,
) -> bool {
    let phase_runs = phase.is_none_or(|phase| {
        matches!(
            phase.get(),
            RunPhase::Sandbox | RunPhase::Planning | RunPhase::Battle
        )
    });
    phase_runs && accepting_orders(pause)
}

pub fn run_active(phase: Res<State<RunPhase>>) -> bool {
    matches!(
        phase.get(),
        RunPhase::Planning | RunPhase::Battle | RunPhase::Spoils
    )
}

pub fn spawn_wave_enemies(
    commands: &mut Commands,
    grid: &Grid,
    balance: &Balance,
    faction: Faction,
    traits: WaveTraits,
    position: u32,
    units: &[EnemySpec],
) -> WaveArrived {
    let center = entry_position(grid);
    let bounds = walkable_rect();
    let offsets = formation_offsets(units.len(), balance.formation_spacing);
    let enemies = units
        .iter()
        .zip(offsets)
        .map(|(spec, offset)| {
            let pos = (center + offset).clamp(bounds.min, bounds.max);
            let modifiers = enemy_modifiers(*spec, position, &balance.waves);
            let appearance = balance.looks.appearance(*spec, faction);
            let faction = enemy_faction(*spec, faction);
            let traits = if spec.is_boss() {
                WaveTraits::NONE
            } else {
                traits
            };
            let enemy = spawn_unit(commands, spec.kind, Team::Enemy, faction, pos);
            commands.entity(enemy).insert((
                spec.role,
                WaveEnemy {
                    spec: *spec,
                    position,
                },
                traits,
                UnscaledHealth,
                DamageScale(modifiers.damage),
                appearance,
            ));
            (enemy, pos)
        })
        .collect();
    WaveArrived { faction, enemies }
}

fn begin_run(mut next: ResMut<NextState<RunPhase>>) {
    next.set(RunPhase::Planning);
}

#[allow(clippy::too_many_arguments)]
pub fn begin_planning(
    balance: Res<Balance>,
    loadout: Res<RunLoadout>,
    round: Res<RoundState>,
    mut bosses: ResMut<BossHistory>,
    choice: Res<EnemyChoice>,
    permanent: Res<PermanentTraits>,
    effects: Res<RunEffects>,
    mut schedule: ResMut<WaveSchedule>,
    mut rng: ResMut<GameRng>,
    mut started: MessageWriter<PlanningStarted>,
) {
    let waves = loadout.crest_rules(&balance).waves(&balance.waves);
    bosses.announce(round.today(), &waves, &mut rng);
    let plan = match choice.chosen_for(round.round) {
        Some(option) => wave_of_the_day(&option, &waves, *permanent, &effects, &balance.effects),
        None => plan_wave(calendar(round.today(), &bosses, &waves), &waves, &mut rng)
            .with_permanent_traits(*permanent),
    };
    *schedule = WaveSchedule {
        plan: Some(plan),
        released: false,
    };
    started.write(PlanningStarted { round: round.round });
}

fn reshape_wave(
    balance: Res<Balance>,
    loadout: Res<RunLoadout>,
    round: Res<RoundState>,
    choice: Res<EnemyChoice>,
    permanent: Res<PermanentTraits>,
    effects: Res<RunEffects>,
    mut schedule: ResMut<WaveSchedule>,
) {
    let Some(option) = choice.chosen_for(round.round) else {
        return;
    };
    if effects.shape_the_wave() {
        let waves = loadout.crest_rules(&balance).waves(&balance.waves);
        let plan = wave_of_the_day(&option, &waves, *permanent, &effects, &balance.effects);
        schedule.plan = Some(plan);
    }
}

pub fn begin_battle(
    mut round: ResMut<RoundState>,
    mut schedule: ResMut<WaveSchedule>,
    mut started: MessageWriter<BattleStarted>,
) {
    round.last_leak = 0.0;
    schedule.released = false;
    started.write(BattleStarted { round: round.round });
}

#[allow(clippy::too_many_arguments)]
pub fn begin_spoils(
    balance: Res<Balance>,
    board: Res<Board>,
    choice: Res<EnemyChoice>,
    decrees: Res<Decrees>,
    cards: Res<PlayerCards>,
    loadout: Res<RunLoadout>,
    run_effects: Res<RunEffects>,
    fallen: Res<FallenTroops>,
    mut round: ResMut<RoundState>,
    mut treasury: ResMut<Treasury>,
    mut round_gold: ResMut<RoundGold>,
) {
    let rounds = &balance.rounds;
    let effects = loadout_effects(&loadout, &balance);
    let interest = round_interest(
        treasury.gold,
        round.round,
        &decrees,
        &board,
        &loadout,
        &run_effects,
        &balance,
    );
    round_gold.interest = interest.amount;
    round_gold.interest_capped = interest.reaches_cap();
    let income = rounds
        .round_income
        .saturating_add(bank_income(&decrees, &balance.growth));
    round_gold.income = effects.fixed_income(income);
    round_gold.market = market_income(&board, &balance.board);
    round_gold.reward = choice.gold_reward_for(round.round, reward_times(&loadout, &balance.omens));
    round_gold.pension = pension(*fallen, &decrees, &balance.pension);
    let in_play = |seal| sealed_in_play(&board, &decrees, &cards.collection, seal);
    round_gold.golden = in_play(Seal::Golden) * balance.cards.seals.golden_income;
    treasury.earn(round_gold.settled());
    let fee = in_play(Seal::Leased) * balance.cards.seals.leased_fee;
    round_gold.leased = treasury.pay_up_to(fee);
    round.spoils_left = rounds.spoils_secs;
    round.report_open = false;
}

fn start_battle(
    mut requests: MessageReader<StartBattle>,
    board: Res<Board>,
    decisions: Decisions,
    mut next: ResMut<NextState<RunPhase>>,
) {
    if requests.read().count() > 0 && decisions.next(&board).is_none() {
        next.set(RunPhase::Battle);
    }
}

pub fn leave_spoils(
    time: Res<Time>,
    choice: Res<EnemyChoice>,
    mut requests: MessageReader<LeaveSpoils>,
    mut round: ResMut<RoundState>,
    mut next: ResMut<NextState<RunPhase>>,
) {
    let requested = requests.read().count() > 0;
    if choice.awaiting() {
        return;
    }
    if !round.report_open {
        round.spoils_left = (round.spoils_left - time.delta_secs()).max(0.0);
    }
    if spoils_finished(round.spoils_left, requested) {
        round.advance();
        next.set(RunPhase::Planning);
    }
}

fn release_wave(
    mut commands: Commands,
    balance: Res<Balance>,
    grid: Res<Grid>,
    round: Res<RoundState>,
    mut schedule: ResMut<WaveSchedule>,
    mut arrived: MessageWriter<WaveArrived>,
) {
    if schedule.released {
        return;
    }
    schedule.released = true;
    let Some(plan) = &schedule.plan else {
        return;
    };
    let wave = spawn_wave_enemies(
        &mut commands,
        &grid,
        &balance,
        plan.faction,
        plan.traits,
        round.today().position,
        &plan.enemies,
    );
    wave.empower(&mut commands, plan.empowerment);
    arrived.write(wave);
}

pub fn scale_wave_enemies(
    mut commands: Commands,
    balance: Res<Balance>,
    loadout: Res<RunLoadout>,
    bosses: Res<BossHistory>,
    mut enemies: Query<
        (
            Entity,
            &WaveEnemy,
            Option<&Empowered>,
            &mut Health,
            &mut DamageScale,
        ),
        With<UnscaledHealth>,
    >,
) {
    let crest_health = loadout.crest_rules(&balance).enemy_health;
    for (entity, enemy, empowered, mut health, mut damage) in &mut enemies {
        let modifiers = enemy_modifiers(enemy.spec, enemy.position, &balance.waves)
            .empowered(empowerment_of(empowered));
        damage.0 = modifiers.damage;
        let fresh = Health::full(health.max * modifiers.health * crest_health);
        *health = bosses
            .survivor
            .filter(|_| enemy.spec.is_boss())
            .unwrap_or(fresh);
        commands.entity(entity).remove::<UnscaledHealth>();
    }
}

#[derive(bevy::ecs::system::SystemParam)]
pub struct Battlefield<'w, 's> {
    units: Query<
        'w,
        's,
        (
            Entity,
            &'static Team,
            &'static Health,
            Option<&'static WaveEnemy>,
        ),
        With<Unit>,
    >,
    buildings: Query<'w, 's, (&'static Building, &'static mut Health), Without<Unit>>,
    board: Res<'w, Board>,
}

impl Battlefield<'_, '_> {
    fn alive(&self, team: Team) -> impl Iterator<Item = (Entity, Option<&WaveEnemy>)> {
        self.units
            .iter()
            .filter(move |(_, other, health, _)| **other == team && !health.is_dead())
            .map(|(entity, _, _, enemy)| (entity, enemy))
    }

    fn boss_health(&self) -> Option<Health> {
        self.units
            .iter()
            .find(|(_, _, health, enemy)| {
                !health.is_dead() && enemy.is_some_and(|enemy| enemy.spec.is_boss())
            })
            .map(|(_, _, health, _)| *health)
    }

    fn hit_castle(&mut self, damage: f32) -> bool {
        let mut fallen = false;
        for (building, mut health) in &mut self.buildings {
            if building.kind == BuildingKind::Castle {
                health.current -= damage;
                fallen |= health.is_dead();
            }
        }
        fallen
    }
}

pub fn conclude_battle(
    mut commands: Commands,
    balance: Res<Balance>,
    mut round: ResMut<RoundState>,
    mut bosses: ResMut<BossHistory>,
    mut schedule: ResMut<WaveSchedule>,
    mut field: Battlefield,
    mut next: ResMut<NextState<RunPhase>>,
    mut ended: MessageWriter<BattleEnded>,
) {
    let enemies: Vec<(Entity, Option<EnemySpec>)> = field
        .alive(Team::Enemy)
        .map(|(entity, enemy)| (entity, enemy.map(|e| e.spec)))
        .collect();
    let troops = field.alive(Team::Player).count();
    let alone = towers_stand_alone(&field.board);
    let outcome = battle_outcome(schedule.pending_units(), enemies.len(), troops, alone);
    let Some(outcome) = outcome else {
        return;
    };
    let mut leak = 0.0;
    let mut castle_fell = false;
    if outcome == BattleOutcome::TroopsDefeated {
        let remaining: Vec<EnemySpec> = enemies
            .iter()
            .filter_map(|(_, spec)| *spec)
            .chain(schedule.pending_specs())
            .collect();
        bosses.survivor = field.boss_health().or(bosses.survivor);
        leak = leak_damage(remaining, &balance.waves, balance.rounds.leak_per_point)
            * schedule.empowerment();
        castle_fell = field.hit_castle(leak);
        schedule.cancel_pending();
        for (enemy, _) in enemies {
            commands.entity(enemy).despawn();
        }
    }
    round.last_leak = leak;
    ended.write(BattleEnded {
        round: round.round,
        outcome,
        leak,
    });
    next.set(if castle_fell {
        RunPhase::Defeat
    } else {
        round.survived = round.round;
        RunPhase::Spoils
    });
}

fn detect_boss_defeat(
    mut commands: Commands,
    balance: Res<Balance>,
    enemies: Query<(Entity, &WaveEnemy, &Health, &Transform)>,
    mut round: ResMut<RoundState>,
    mut bosses: ResMut<BossHistory>,
    mut victory: MessageWriter<VictoryWon>,
) {
    let boss_fell = enemies
        .iter()
        .any(|(_, enemy, health, _)| enemy.spec.is_boss() && health.is_dead());
    if !boss_fell {
        return;
    }
    if !bosses.won() {
        victory.write(VictoryWon);
    }
    bosses.record_fall(round.today());
    round.survived = round.round;
    let field = walkable_rect();
    for (enemy, _, health, transform) in &enemies {
        if !health.is_dead() {
            flee(
                &mut commands.entity(enemy),
                transform.translation.truncate(),
                field,
                balance.waves.bosses.escort_flight_boost,
            );
        }
    }
    commands.insert_resource(FinalBlow {
        remaining: balance.speed.final_blow_game_secs(),
    });
}

pub fn detect_defeat(
    mut commands: Commands,
    mut fallen: MessageReader<CastleDestroyed>,
    mut next: ResMut<NextState<RunPhase>>,
) {
    if fallen.read().count() > 0 {
        commands.remove_resource::<FinalBlow>();
        next.set(RunPhase::Defeat);
    }
}

fn discard<M: Message>(mut messages: ResMut<Messages<M>>) {
    messages.clear();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::{Construction, Lot};
    use crate::core::sim::Sim;
    use crate::rounds::bosses::Boss;
    use crate::rounds::enemy_choice::ChooseFaction;
    use crate::rounds::waves::WaveKind;
    use crate::units::UnitKind;
    use crate::units::appearance::Appearance;
    use crate::world::map::TILE;

    #[test]
    fn leak_is_the_points_left_times_the_factor() {
        let waves = WaveBalance::default();
        let remaining = [
            EnemySpec::regular(UnitKind::Warrior),
            EnemySpec::regular(UnitKind::Lancer),
            EnemySpec::elite(UnitKind::Warrior),
        ];
        let points = waves.warrior.points
            + waves.lancer.points
            + waves.warrior.points * waves.elite_points_multiplier;
        let leak = leak_damage(remaining, &waves, 15.0);
        assert!((leak - points * 15.0).abs() < 1e-3);
        assert_eq!(leak_damage([], &waves, 15.0), 0.0);
    }

    #[test]
    fn battle_ends_when_one_side_is_gone() {
        assert_eq!(battle_outcome(3, 0, 4, false), None);
        assert_eq!(battle_outcome(0, 2, 4, false), None);
        assert_eq!(
            battle_outcome(0, 0, 4, false),
            Some(BattleOutcome::WaveDefeated)
        );
        assert_eq!(
            battle_outcome(0, 0, 0, false),
            Some(BattleOutcome::WaveDefeated)
        );
        assert_eq!(
            battle_outcome(0, 2, 0, false),
            Some(BattleOutcome::TroopsDefeated)
        );
        assert_eq!(
            battle_outcome(5, 0, 0, false),
            Some(BattleOutcome::TroopsDefeated)
        );
        assert_eq!(battle_outcome(5, 2, 0, true), None);
        assert_eq!(
            battle_outcome(0, 0, 0, true),
            Some(BattleOutcome::WaveDefeated)
        );
    }

    #[test]
    fn only_a_board_of_towers_without_squads_fights_alone() {
        let mut board = Board::starting_with(ConstructionKind::Tower);
        assert!(towers_stand_alone(&board));
        board.place(
            Lot::new(0, 0),
            Construction::new(ConstructionKind::Barracks),
        );
        assert!(!towers_stand_alone(&board));
        assert!(!towers_stand_alone(&Board::starting_with(
            ConstructionKind::Market
        )));
    }

    #[test]
    fn spoils_end_on_request_or_when_time_runs_out() {
        assert!(!spoils_finished(2.0, false));
        assert!(spoils_finished(2.0, true));
        assert!(spoils_finished(0.0, false));
    }

    #[test]
    fn the_entry_is_on_the_east_far_from_the_castle() {
        let castle = tile_center(crate::world::map::CASTLE_TILE);
        assert!(tile_center(ENTRY_TILE).distance(castle) > 25.0 * TILE);
    }

    fn rounds_sim() -> Sim {
        rounds_sim_with(|_| {})
    }

    fn rounds_sim_with(edit: impl FnOnce(&mut Balance)) -> Sim {
        let mut sim = Sim::with_balance(edit);
        sim.spawn_castle();
        sim.start_rounds();
        sim
    }

    fn phase(sim: &Sim) -> RunPhase {
        *sim.world().resource::<State<RunPhase>>().get()
    }

    fn round(sim: &Sim) -> RoundState {
        sim.resource::<RoundState>()
    }

    fn gold(sim: &Sim) -> u32 {
        sim.resource::<Treasury>().gold
    }

    fn enemies(sim: &mut Sim) -> Vec<Entity> {
        sim.world_mut()
            .query_filtered::<(Entity, &Team), With<Unit>>()
            .iter(sim.world())
            .filter(|(_, team)| **team == Team::Enemy)
            .map(|(entity, _)| entity)
            .collect()
    }

    fn kill_enemies(sim: &mut Sim) {
        for enemy in enemies(sim) {
            sim.edit::<Health>(enemy, |h| h.current = 0.0);
        }
    }

    fn castle(sim: &mut Sim) -> Entity {
        sim.world_mut()
            .query::<(Entity, &Building)>()
            .iter(sim.world())
            .find(|(_, b)| b.kind == BuildingKind::Castle)
            .map(|(e, _)| e)
            .unwrap()
    }

    fn battle(sim: &mut Sim) {
        sim.world_mut().write_message(StartBattle);
        sim.step();
        sim.step();
        assert_eq!(phase(sim), RunPhase::Battle);
    }

    #[test]
    fn battle_waits_for_a_pending_specialization() {
        use crate::board::levels::{ChooseSpecialization, Specialization};
        let mut sim = Sim::new_run();
        sim.step();
        let lot = Lot::new(0, 0);
        sim.world_mut()
            .resource_mut::<Board>()
            .place(lot, Construction::at_level(ConstructionKind::Archery, 3));
        sim.world_mut().write_message(StartBattle);
        sim.step();
        sim.step();
        assert_eq!(phase(&sim), RunPhase::Planning);
        sim.world_mut().write_message(ChooseSpecialization {
            lot,
            specialization: Specialization::FireArrows,
        });
        sim.step();
        battle(&mut sim);
    }

    fn clear_round(sim: &mut Sim) {
        sim.run_until(60.0, |sim| !enemies(sim).is_empty());
        sim.run_until(60.0, |sim| {
            if sim.resource::<WaveSchedule>().pending_units() == 0 {
                kill_enemies(sim);
            }
            phase(sim) != RunPhase::Battle
        });
    }

    #[test]
    fn blank_sandbox_never_starts_rounds() {
        let mut sim = Sim::new();
        sim.run_secs(2.0);
        assert_eq!(phase(&sim), RunPhase::Sandbox);
    }

    #[test]
    fn new_run_starts_in_planning_of_round_one() {
        let mut sim = Sim::new_run();
        sim.step();
        assert_eq!(phase(&sim), RunPhase::Planning);
        assert_eq!(round(&sim).round, 1);
        assert!(sim.resource::<WaveSchedule>().plan.is_some());
    }

    #[test]
    fn planning_has_no_clock_and_waits_for_the_battle_order() {
        let mut sim = rounds_sim();
        sim.run_secs(200.0);
        assert_eq!(phase(&sim), RunPhase::Planning);
        battle(&mut sim);
    }

    #[test]
    fn wave_enemies_come_ashore_together_at_the_entry() {
        let mut sim = rounds_sim();
        sim.hold_the_line();
        battle(&mut sim);
        sim.run_until(1.0, |sim| !enemies(sim).is_empty());
        let wave = enemies(&mut sim);
        let planned = sim.resource::<WaveSchedule>().plan.unwrap().unit_count();
        assert_eq!(wave.len(), planned);
        assert_eq!(sim.resource::<WaveSchedule>().pending_units(), 0);
        let entry = tile_center(ENTRY_TILE);
        for enemy in wave {
            assert!(sim.has::<WaveEnemy>(enemy));
            assert!(sim.pos(enemy).distance(entry) < 3.0 * TILE);
        }
    }

    #[test]
    fn a_large_wave_enters_whole_at_once() {
        let mut sim = rounds_sim();
        sim.world_mut().resource_mut::<RoundState>().round = 14;
        sim.world_mut()
            .resource_mut::<NextState<RunPhase>>()
            .set(RunPhase::Planning);
        sim.step();
        sim.hold_the_line();
        battle(&mut sim);
        sim.run_until(1.0, |sim| !enemies(sim).is_empty());
        let planned = sim.resource::<WaveSchedule>().plan.unwrap().unit_count();
        assert!(planned > 20);
        assert_eq!(enemies(&mut sim).len(), planned);
        assert_eq!(sim.resource::<WaveSchedule>().pending_units(), 0);
    }

    #[test]
    fn elite_enemies_get_more_health() {
        let mut sim = rounds_sim();
        let mut commands = sim.world_mut().commands();
        let balance = Balance::default();
        let spawned = spawn_wave_enemies(
            &mut commands,
            &Grid::default(),
            &balance,
            Faction::Black,
            crate::rounds::traits::WaveTraits::NONE,
            1,
            &[EnemySpec::elite(UnitKind::Warrior)],
        );
        sim.world_mut().flush();
        sim.step();
        let health = sim.get::<Health>(spawned.enemies[0].0);
        assert_eq!(health.max, balance.warrior_combat.max_health * 4.0);
        assert_eq!(health.current, health.max);
    }

    #[test]
    fn cleared_battle_pays_income_in_the_spoils_then_plans_the_next_round() {
        let mut sim = rounds_sim();
        sim.hold_the_line();
        battle(&mut sim);
        let before = gold(&sim);
        clear_round(&mut sim);
        sim.step();
        assert_eq!(phase(&sim), RunPhase::Spoils);
        let paid = sim.resource::<RoundGold>();
        assert_eq!(paid.income, 40);
        assert_eq!(paid.interest, ((before + paid.from_kills) / 10).min(6));
        assert_eq!(gold(&sim), before + paid.total());
        sim.world_mut().write_message(ChooseFaction { option: 0 });
        sim.run_until(1.0, |sim| phase(sim) == RunPhase::Planning);
        assert_eq!(phase(&sim), RunPhase::Planning);
        assert_eq!(round(&sim).round, 2);
        assert_eq!(
            sim.resource::<WaveSchedule>().plan.unwrap().calendar.round,
            2
        );
    }

    #[test]
    fn a_postponed_day_repeats_the_position_and_keeps_the_real_round() {
        let mut state = RoundState {
            round: 9,
            ..RoundState::default()
        };
        state.postpone(2);
        assert_eq!(state.today().position, 9);
        assert_eq!(state.today().round_of(10), 12);
        let days: Vec<(u32, u32)> = (0..4)
            .map(|_| {
                state.advance();
                (state.today().round, state.today().position)
            })
            .collect();
        assert_eq!(days, [(10, 9), (11, 9), (12, 10), (13, 11)]);
    }

    #[test]
    fn the_day_after_a_postponement_has_the_same_wave_strength_and_real_interest() {
        let mut sim = rounds_sim_with(|b| b.castle.max_health = 1e6);
        sim.world_mut().resource_mut::<RoundState>().round = 9;
        sim.world_mut().resource_mut::<RoundState>().postpone(1);
        battle(&mut sim);
        sim.step();
        let options = sim.resource::<EnemyChoice>().options;
        assert_eq!(options.len(), 3, "a elite do dia 10 foi para o 11");
        sim.world_mut().write_message(ChooseFaction { option: 0 });
        sim.run_until(1.0, |sim| phase(sim) == RunPhase::Planning);
        let calendar = sim.resource::<WaveSchedule>().plan.unwrap().calendar;
        assert_eq!((calendar.round, calendar.position), (10, 9));
        assert_eq!(calendar.boss_due, 16);
        sim.world_mut().resource_mut::<Treasury>().gold = 10_000;
        sim.hold_the_line();
        battle(&mut sim);
        sim.step();
        let enemy = enemies(&mut sim)[0];
        assert_eq!(sim.get::<WaveEnemy>(enemy).position, 9);
        clear_round(&mut sim);
        sim.step();
        assert_eq!(sim.resource::<RoundGold>().interest, 5 + 10);
        let next = sim.resource::<EnemyChoice>().chosen.unwrap().calendar;
        assert_eq!((next.round, next.kind), (11, WaveKind::Elite));
    }

    #[test]
    fn continue_leaves_the_spoils_at_once_when_the_next_enemy_is_fixed() {
        let mut sim = rounds_sim();
        sim.world_mut().resource_mut::<RoundState>().round = 4;
        sim.hold_the_line();
        battle(&mut sim);
        clear_round(&mut sim);
        sim.step();
        assert_eq!(phase(&sim), RunPhase::Spoils);
        sim.world_mut().write_message(LeaveSpoils);
        sim.step();
        sim.step();
        assert_eq!(phase(&sim), RunPhase::Planning);
        assert_eq!(round(&sim).round, 5);
    }

    #[test]
    fn the_countdown_waits_while_the_report_is_open() {
        let mut sim = rounds_sim();
        sim.world_mut().resource_mut::<RoundState>().round = 4;
        sim.hold_the_line();
        battle(&mut sim);
        clear_round(&mut sim);
        sim.step();
        sim.world_mut().resource_mut::<RoundState>().report_open = true;
        let left = round(&sim).spoils_left;
        sim.run_secs(left + 2.0);
        assert_eq!(phase(&sim), RunPhase::Spoils);
        assert_eq!(round(&sim).spoils_left, left);
        sim.world_mut().resource_mut::<RoundState>().report_open = false;
        assert!(sim.run_until(left + 1.0, |sim| phase(sim) == RunPhase::Planning));
        assert!(!round(&sim).report_open);
    }

    #[test]
    fn wave_marches_from_the_shore_and_hits_the_castle() {
        let mut sim = rounds_sim();
        sim.hold_the_line();
        battle(&mut sim);
        let castle = castle(&mut sim);
        let hit = sim.run_until(60.0, |sim| sim.get::<Health>(castle).is_wounded());
        assert!(hit);
    }

    #[test]
    fn without_troops_the_wave_leaks_into_the_castle_and_the_round_ends() {
        let mut sim = rounds_sim();
        let castle = castle(&mut sim);
        let plan = sim.resource::<WaveSchedule>().plan.unwrap();
        let balance = sim.resource::<Balance>();
        let expected = leak_damage(
            plan.units().copied(),
            &balance.waves,
            balance.rounds.leak_per_point,
        );
        assert!(expected > 0.0);
        battle(&mut sim);
        sim.step();
        assert_eq!(phase(&sim), RunPhase::Spoils);
        assert!(enemies(&mut sim).is_empty());
        assert_eq!(sim.resource::<WaveSchedule>().pending_units(), 0);
        let health = sim.get::<Health>(castle);
        assert!((health.max - health.current - expected).abs() < 1e-3);
        assert!((round(&sim).last_leak - expected).abs() < 1e-3);
        sim.world_mut().write_message(ChooseFaction { option: 0 });
        sim.run_until(1.0, |sim| phase(sim) == RunPhase::Planning);
        assert_eq!(round(&sim).round, 2);
    }

    fn capped_battle() -> (Sim, WavePlan) {
        let mut sim = Sim::with_balance(|b| {
            b.waves.first_round_budget = 1000.0;
            b.castle.max_health = 1e6;
        });
        sim.spawn_castle();
        sim.start_rounds();
        let plan = sim.resource::<WaveSchedule>().plan.unwrap();
        (sim, plan)
    }

    #[test]
    fn a_wave_past_the_cap_fights_with_250_stronger_enemies() {
        let (mut sim, plan) = capped_battle();
        sim.hold_the_line();
        battle(&mut sim);
        sim.step();
        sim.step();
        let wave = enemies(&mut sim);
        assert_eq!(wave.len(), 250);
        assert!((plan.empowerment - 2.0).abs() < 1e-3);
        let warrior = sim.resource::<Balance>().warrior_combat.max_health;
        for enemy in wave {
            assert!((sim.get::<Health>(enemy).max - warrior * 2.0).abs() < 1e-2);
            assert!((sim.get::<DamageScale>(enemy).0 - 2.0).abs() < 1e-3);
        }
    }

    #[test]
    fn a_wave_past_the_cap_leaks_its_whole_force() {
        let (mut sim, _) = capped_battle();
        battle(&mut sim);
        sim.step();
        let per_point = sim.resource::<Balance>().rounds.leak_per_point;
        assert!((round(&sim).last_leak - 1000.0 * per_point).abs() < 1.0);
    }

    #[test]
    fn an_enemy_past_the_cap_pays_for_the_force_it_carries() {
        let (mut sim, _) = capped_battle();
        sim.hold_the_line();
        battle(&mut sim);
        sim.step();
        let wave = enemies(&mut sim);
        for enemy in &wave[..10] {
            sim.edit::<Health>(*enemy, |h| h.current = 0.0);
        }
        sim.step();
        assert_eq!(sim.resource::<RoundGold>().from_kills, 10 * 4);
    }

    #[test]
    fn a_leak_that_empties_the_castle_is_defeat() {
        let mut sim = rounds_sim();
        let castle = castle(&mut sim);
        sim.edit::<Health>(castle, |h| h.current = 1.0);
        battle(&mut sim);
        sim.run_until(1.0, |sim| phase(sim) == RunPhase::Defeat);
        assert_eq!(phase(&sim), RunPhase::Defeat);
    }

    #[test]
    fn castle_at_zero_is_defeat() {
        let mut sim = rounds_sim();
        let castle = castle(&mut sim);
        sim.edit::<Health>(castle, |h| h.current = 0.0);
        sim.step();
        sim.step();
        assert_eq!(phase(&sim), RunPhase::Defeat);
    }

    #[test]
    fn clearing_the_boss_wave_at_once_is_victory() {
        let mut sim = rounds_sim_with(|b| b.waves.boss_round = 1);
        sim.hold_the_line();
        battle(&mut sim);
        clear_round(&mut sim);
        assert_eq!(phase(&sim), RunPhase::Victory);
    }

    #[test]
    fn paused_game_ignores_the_battle_order() {
        let mut sim = rounds_sim();
        sim.set_paused(true);
        sim.world_mut().write_message(StartBattle);
        sim.run_secs(1.0);
        assert_eq!(phase(&sim), RunPhase::Planning);
        sim.set_paused(false);
        sim.run_secs(1.0);
        assert_eq!(phase(&sim), RunPhase::Planning);
    }

    fn spawn_enemies_of(
        sim: &mut Sim,
        faction: Faction,
        round: u32,
        units: Vec<EnemySpec>,
    ) -> Vec<Entity> {
        let balance = sim.resource::<Balance>();
        let mut commands = sim.world_mut().commands();
        let spawned = spawn_wave_enemies(
            &mut commands,
            &Grid::default(),
            &balance,
            faction,
            crate::rounds::traits::WaveTraits::NONE,
            round,
            &units,
        );
        sim.world_mut().flush();
        sim.step();
        spawned.enemies.into_iter().map(|(e, _)| e).collect()
    }

    #[test]
    fn elites_and_boss_wear_black_and_boss_is_bigger() {
        let mut sim = rounds_sim();
        let spawned = spawn_enemies_of(
            &mut sim,
            Faction::Red,
            15,
            vec![
                EnemySpec::regular(UnitKind::Warrior),
                EnemySpec::elite(UnitKind::Warrior),
                EnemySpec::boss(Boss::Conqueror),
            ],
        );
        assert_eq!(sim.get::<Faction>(spawned[0]), Faction::Red);
        assert_eq!(sim.get::<Faction>(spawned[1]), Faction::Black);
        assert_eq!(sim.get::<Faction>(spawned[2]), Faction::Black);
        assert_eq!(sim.get::<Appearance>(spawned[1]).colors, Faction::Black);
        assert_eq!(sim.get::<Appearance>(spawned[2]).look.scale, 1.6);
        assert_eq!(sim.get::<Appearance>(spawned[0]).look.scale, 1.0);
        let balance = sim.resource::<Balance>();
        let growth = crate::rounds::waves::enemy_health_multiplier(15, &balance.waves);
        let boss_health = sim.get::<Health>(spawned[2]).max;
        let expected = balance.combat(UnitKind::Lancer).max_health * 18.0 * growth;
        assert!((boss_health - expected).abs() < 1e-2);
    }

    fn first_hit(sim: &mut Sim, spec: EnemySpec, tile: IVec2) -> f32 {
        let target = sim.spawn_player(UnitKind::Warrior, tile);
        let max = sim.get::<Health>(target).max;
        let enemy = spawn_enemies_of(sim, Faction::Red, 1, vec![spec])[0];
        let near = tile_center(tile) + Vec2::new(TILE * 0.5, 0.0);
        sim.edit::<Transform>(enemy, |t| t.translation = near.extend(0.0));
        let hit = sim.run_until(5.0, |sim| sim.get::<Health>(target).current < max);
        assert!(hit);
        let damage = max - sim.get::<Health>(target).current;
        sim.world_mut().entity_mut(target).despawn();
        sim.world_mut().entity_mut(enemy).despawn();
        damage
    }

    #[test]
    fn elite_enemies_hit_harder() {
        let mut sim = rounds_sim();
        let regular = first_hit(
            &mut sim,
            EnemySpec::regular(UnitKind::Warrior),
            IVec2::new(26, 4),
        );
        let elite = first_hit(
            &mut sim,
            EnemySpec::elite(UnitKind::Warrior),
            IVec2::new(26, 14),
        );
        let base = sim.resource::<Balance>().warrior_combat.damage;
        assert!((regular - base).abs() < 1e-3, "regular hit {regular}");
        assert!((elite - base * 2.0).abs() < 1e-3, "elite hit {elite}");
    }

    fn boss_round_sim(edit: impl FnOnce(&mut Balance)) -> Sim {
        let mut sim = Sim::with_balance(edit);
        sim.spawn_castle();
        sim.world_mut().resource_mut::<RoundState>().round = 15;
        sim.start_rounds();
        sim
    }

    fn wave_enemies(sim: &mut Sim) -> Vec<(Entity, WaveEnemy)> {
        sim.world_mut()
            .query::<(Entity, &WaveEnemy)>()
            .iter(sim.world())
            .map(|(entity, enemy)| (entity, *enemy))
            .collect()
    }

    fn the_boss(sim: &mut Sim) -> Option<Entity> {
        wave_enemies(sim)
            .into_iter()
            .find(|(_, enemy)| enemy.spec.is_boss())
            .map(|(entity, _)| entity)
    }

    #[test]
    fn final_wave_brings_the_boss_and_its_escort() {
        let mut sim = boss_round_sim(|_| {});
        let plan = sim.resource::<WaveSchedule>().plan.unwrap();
        sim.hold_the_line();
        battle(&mut sim);
        let all_in = sim.run_until(10.0, |sim| {
            sim.resource::<WaveSchedule>().pending_units() == 0 && !enemies(sim).is_empty()
        });
        assert!(all_in);
        let wave = wave_enemies(&mut sim);
        assert_eq!(wave.len(), plan.unit_count());
        let bosses: Vec<Entity> = wave
            .iter()
            .filter(|(_, enemy)| enemy.spec.is_boss())
            .map(|(entity, _)| *entity)
            .collect();
        assert_eq!(bosses.len(), 1);
        let boss = bosses[0];
        let announced = plan.calendar.boss.unwrap();
        assert_eq!(sim.get::<UnitKind>(boss), announced.kind());
        assert_eq!(sim.get::<Faction>(boss), Faction::Black);
        assert!(sim.get::<Appearance>(boss).look.scale > 1.5);
        assert_eq!(
            sim.get::<crate::units::role::Role>(boss),
            crate::units::role::Role::Besieger
        );

        let balance = sim.resource::<Balance>().waves;
        let escort_points: f32 = wave
            .iter()
            .filter(|(_, enemy)| !enemy.spec.is_boss())
            .map(|(_, enemy)| enemy_points(enemy.spec, &balance))
            .sum();
        let escort_budget = crate::rounds::waves::round_budget(
            14,
            crate::rounds::waves::WaveKind::Breather,
            &balance,
        ) * balance.boss_escort_share;
        assert!(wave.len() > 10, "escort of {} units", wave.len() - 1);
        assert!(escort_points <= escort_budget + 1e-3);
        assert!(
            escort_points > escort_budget * 0.8,
            "escort worth {escort_points}"
        );
        assert!(
            wave.iter()
                .all(|(entity, _)| sim.get::<Faction>(*entity) == Faction::Black)
        );
    }

    #[test]
    fn killing_the_boss_wins_after_a_brief_slow_motion_without_spoils() {
        let mut sim = boss_round_sim(|_| {});
        sim.hold_the_line();
        battle(&mut sim);
        let arrived = sim.run_until(5.0, |sim| the_boss(sim).is_some());
        assert!(arrived);
        sim.run_secs(0.5);
        let boss = the_boss(&mut sim).unwrap();
        sim.edit::<Health>(boss, |h| h.current = 0.0);
        let mut phases = Vec::new();
        let mut slowed = 0;
        sim.run_until(2.0, |sim| {
            phases.push(phase(sim));
            if sim.world().resource::<Time<Virtual>>().relative_speed() < 1.0 {
                slowed += 1;
            }
            phase(sim) == RunPhase::Victory
        });
        assert_eq!(phase(&sim), RunPhase::Victory);
        assert!(!phases.contains(&RunPhase::Spoils));
        let real_secs = slowed as f32 / crate::core::sim::STEPS_PER_SEC;
        assert!(
            (real_secs - 1.0).abs() < 0.1,
            "slow motion for {real_secs} s"
        );
        assert!(enemies(&mut sim).is_empty());
        sim.run_secs(2.0);
        assert_eq!(phase(&sim), RunPhase::Victory);
    }
}
