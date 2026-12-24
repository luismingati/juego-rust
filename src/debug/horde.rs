use bevy::diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin};
use bevy::prelude::*;
use bevy::window::{PresentMode, PrimaryWindow};

use crate::board::levels::Specialization;
use crate::board::{
    Board, BoardBalance, Construction, ConstructionKind, Lot, MAX_CARD_LEVEL, MAX_SIZE,
};
use crate::cards::CardId;
use crate::cards::effects::PlayerCards;
use crate::cards::fusions::Fusion;
use crate::cards::powers::UsePower;
use crate::core::balance::Balance;
use crate::core::formation::formation_offsets;
use crate::rounds::calendar::CalendarRound;
use crate::rounds::traits::WaveTraits;
use crate::rounds::waves::{EnemySpec, WaveBalance, WaveKind, WavePlan, empowerment, enemy_points};
use crate::rounds::{RoundState, RunPhase, StartBattle, WaveEnemy, WaveSchedule};
use crate::ui::kit::{CREAM, shadowed_text};
use crate::units::battle_cry::BattleCry;
use crate::units::turncoats::Turncoat;
use crate::units::{Faction, Unit, UnitKind, spawn_player_unit};
use crate::world::map::walkable_rect;

use super::{COMBAT_DEMO_FRAME, Demo, ScreenshotPlan};

pub const HORDE_SIZE: usize = 500;
pub const HORDE_CAPTURE_SECS: f32 = 24.0;
pub const HORDE_EXIT_DELAY: u32 = 2400;
const HORDE_ROUND: u32 = 5;
const HORDE_MIX: [(UnitKind, usize); 4] = [
    (UnitKind::Warrior, 4),
    (UnitKind::Lancer, 2),
    (UnitKind::Archer, 3),
    (UnitKind::Monk, 1),
];
const HORDE_MIX_EVERY: usize = 10;
const HORDE_SQUAD: u32 = 50;
const HORDE_CAMP: [(ConstructionKind, usize); 4] = [
    (ConstructionKind::Barracks, 4),
    (ConstructionKind::Lancery, 1),
    (ConstructionKind::Archery, 3),
    (ConstructionKind::Monastery, 1),
];
const HORDE_POWERS: [CardId; 2] = [CardId::Explosion, CardId::Wildfire];
const HORDE_POWER_COPIES: u32 = 20;
const HORDE_POWER_EVERY_SECS: f32 = 1.0;
const FPS_FONT: f32 = 26.0;
const FPS_MARGIN: f32 = 16.0;
const FPS_TOP: f32 = 60.0;

pub struct HordeDemoPlugin;

impl Plugin for HordeDemoPlugin {
    fn build(&self, app: &mut App) {
        if !app.is_plugin_added::<FrameTimeDiagnosticsPlugin>() {
            app.add_plugins(FrameTimeDiagnosticsPlugin::default());
        }
        app.init_resource::<FightSample>()
            .add_systems(Startup, (uncap_frame_rate, spawn_fps_label))
            .add_systems(
                Update,
                (
                    run_horde_demo,
                    sample_fight,
                    unleash_powers,
                    show_fps,
                    report_fps,
                )
                    .chain(),
            );
    }
}

#[derive(Resource, Default)]
struct FightSample {
    frames: u32,
    secs: f32,
    worst: f32,
    started: bool,
    reported: bool,
}

#[derive(Component)]
struct FpsLabel;

pub fn horde_kinds(count: usize) -> Vec<UnitKind> {
    let pattern: Vec<UnitKind> = HORDE_MIX
        .iter()
        .flat_map(|(kind, share)| std::iter::repeat_n(*kind, *share))
        .collect();
    (0..count)
        .map(|index| pattern[index % HORDE_MIX_EVERY])
        .collect()
}

fn uncap_frame_rate(mut window: Single<&mut Window, With<PrimaryWindow>>) {
    window.present_mode = PresentMode::AutoNoVsync;
}

fn spawn_fps_label(mut commands: Commands) {
    commands.spawn((
        Name::new("FpsLabel"),
        FpsLabel,
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(FPS_MARGIN),
            top: Val::Px(FPS_TOP),
            padding: UiRect::axes(Val::Px(10.0), Val::Px(4.0)),
            ..default()
        },
        BackgroundColor(Color::BLACK.with_alpha(0.6)),
        shadowed_text("", FPS_FONT, CREAM),
        GlobalZIndex(20),
    ));
}

fn run_horde_demo(
    mut commands: Commands,
    plan: Res<ScreenshotPlan>,
    mut balance: ResMut<Balance>,
    mut board: ResMut<Board>,
    mut round: ResMut<RoundState>,
    mut schedule: ResMut<WaveSchedule>,
    mut cards: ResMut<PlayerCards>,
    mut start_battle: MessageWriter<StartBattle>,
) {
    if plan.demo != Some(Demo::Horde) || plan.frame != COMBAT_DEMO_FRAME {
        return;
    }
    horde_squads(&mut balance.board);
    *board = horde_board();
    stock_powers(&mut cards, balance.cards.max_power_slots);
    muster_turncoats(
        &mut commands,
        balance.turncoats.slots,
        balance.formation_spacing,
    );
    round.round = HORDE_ROUND;
    schedule.plan = Some(horde_wave(HORDE_SIZE, &balance.waves));
    start_battle.write(StartBattle);
}

fn stock_powers(cards: &mut PlayerCards, slots: usize) {
    for power in HORDE_POWERS {
        for _ in 0..HORDE_POWER_COPIES {
            cards.collection.take_power(power, slots);
        }
    }
}

fn unleash_powers(
    time: Res<Time<Virtual>>,
    mut cries: MessageReader<BattleCry>,
    cards: Res<PlayerCards>,
    enemies: Query<&Transform, With<WaveEnemy>>,
    mut volleys: Local<Option<(Timer, u32)>>,
    mut orders: MessageWriter<UsePower>,
) {
    if cries.read().count() > 0 {
        let every = Timer::from_seconds(HORDE_POWER_EVERY_SECS, TimerMode::Repeating);
        *volleys = Some((every, 0));
    }
    let Some((every, fired)) = volleys.as_mut() else {
        return;
    };
    let positions: Vec<Vec2> = enemies
        .iter()
        .map(|transform| transform.translation.truncate())
        .collect();
    if !every.tick(time.delta()).just_finished() || positions.is_empty() {
        return;
    }
    let center = positions.iter().sum::<Vec2>() / positions.len() as f32;
    for (slot, power) in cards.collection.powers().iter().enumerate() {
        if *fired < power.uses() {
            orders.write(UsePower {
                slot,
                target: Some(center),
            });
        }
    }
    *fired += 1;
}

pub fn horde_board() -> Board {
    let mut board = Board::new(MAX_SIZE);
    let legendary = |kind, specialization, fusion| Construction {
        legendary: Some(fusion),
        ..Construction::specialized(kind, specialization)
    };
    let camp = HORDE_CAMP
        .into_iter()
        .flat_map(|(kind, count)| std::iter::repeat_n(Construction::new(kind), count))
        .chain([
            legendary(
                ConstructionKind::Lancery,
                Specialization::LongSpears,
                Fusion::HorizonSpears,
            ),
            legendary(
                ConstructionKind::Tower,
                Specialization::RapidFire,
                Fusion::Bastille,
            ),
        ]);
    let lots: Vec<Lot> = board.lots().step_by(2).collect();
    for (lot, construction) in lots.into_iter().zip(camp) {
        board.place(lot, construction);
    }
    board
}

pub fn horde_squads(balance: &mut BoardBalance) {
    balance.squad_sizes = [HORDE_SQUAD; MAX_CARD_LEVEL as usize];
    balance.healer_squad_sizes = [HORDE_SQUAD; MAX_CARD_LEVEL as usize];
}

fn muster_turncoats(commands: &mut Commands, count: usize, spacing: f32) {
    let field = walkable_rect();
    let offsets = formation_offsets(count, spacing);
    for (kind, offset) in horde_kinds(count).into_iter().zip(offsets) {
        let position = (field.center() + offset).clamp(field.min, field.max);
        let turncoat = spawn_player_unit(commands, kind, position);
        commands.entity(turncoat).insert(Turncoat {
            lot: Lot::new(0, 0),
        });
    }
}

pub fn horde_wave(count: usize, balance: &WaveBalance) -> WavePlan {
    let horde = |count| -> Vec<EnemySpec> {
        horde_kinds(count)
            .into_iter()
            .map(EnemySpec::regular)
            .collect()
    };
    let points = |units: &[EnemySpec]| units.iter().map(|spec| enemy_points(*spec, balance)).sum();
    let total_points = points(&horde(count));
    let enemies = horde(count.min(balance.enemy_cap));
    WavePlan {
        calendar: CalendarRound {
            round: HORDE_ROUND,
            position: HORDE_ROUND,
            kind: WaveKind::Normal,
            boss_due: 0,
            boss: None,
            survivor: None,
        },
        faction: Faction::Red,
        total_points,
        empowerment: empowerment(total_points, points(&enemies)),
        enemies,
        traits: WaveTraits::NONE,
    }
}

fn sample_fight(
    time: Res<Time<Real>>,
    phase: Res<State<RunPhase>>,
    mut cries: MessageReader<BattleCry>,
    mut sample: ResMut<FightSample>,
) {
    if cries.read().count() > 0 {
        sample.started = true;
    }
    if !sample.started || sample.reported || *phase.get() != RunPhase::Battle {
        return;
    }
    let delta = time.delta_secs();
    sample.frames += 1;
    sample.secs += delta;
    sample.worst = sample.worst.max(delta);
}

fn show_fps(
    diagnostics: Res<DiagnosticsStore>,
    units: Query<(), With<Unit>>,
    mut label: Single<&mut Text, With<FpsLabel>>,
) {
    let fps = diagnostics
        .get(&FrameTimeDiagnosticsPlugin::FPS)
        .and_then(|fps| fps.smoothed())
        .unwrap_or(0.0);
    label.0 = format!("{fps:.0} fps · {} unidades", units.iter().count());
}

fn report_fps(plan: Res<ScreenshotPlan>, mut sample: ResMut<FightSample>) {
    if sample.reported || plan.frame < plan.capture_frame || sample.frames == 0 {
        return;
    }
    sample.reported = true;
    info!(
        "horde: {:.1} fps de média em {:.1} s de luta ({} quadros, pior quadro {:.1} ms)",
        sample.frames as f32 / sample.secs,
        sample.secs,
        sample.frames,
        sample.worst * 1000.0
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::muster::TroopStrength;
    use crate::core::sim::Sim;
    use crate::units::Team;

    const HORDE_BATTLE_LIMIT_SECS: f32 = 120.0;

    fn alive(sim: &mut Sim, team: Team) -> usize {
        sim.world_mut()
            .query::<&Team>()
            .iter(sim.world())
            .filter(|other| **other == team)
            .count()
    }

    #[test]
    fn a_battle_of_500_against_a_capped_horde_ends_in_reasonable_game_time() {
        let mut sim = Sim::new_run();
        sim.step();
        horde_squads(&mut sim.world_mut().resource_mut::<Balance>().board);
        sim.world_mut().insert_resource(horde_board());
        assert!(sim.resource::<Board>().has_legendary(Fusion::Bastille));
        assert!(sim.resource::<Board>().has_legendary(Fusion::HorizonSpears));
        sim.world_mut().resource_mut::<RoundState>().round = HORDE_ROUND;
        let wave = horde_wave(HORDE_SIZE, &sim.resource::<Balance>().waves);
        assert_eq!(wave.unit_count(), 250);
        assert_eq!(wave.empowerment, 2.0);
        sim.world_mut().resource_mut::<WaveSchedule>().plan = Some(wave);
        sim.world_mut().write_message(StartBattle);
        sim.step();
        sim.step();
        let strengths: Vec<f32> = sim
            .world_mut()
            .query::<&TroopStrength>()
            .iter(sim.world())
            .map(|strength| strength.0)
            .collect();
        assert_eq!(strengths, vec![2.0; 250]);
        let mut fought_secs = 0.0;
        let over = sim.run_until(HORDE_BATTLE_LIMIT_SECS, |sim| {
            fought_secs += 1.0 / 64.0;
            *sim.world().resource::<State<RunPhase>>().get() != RunPhase::Battle
        });
        let (allies, enemies) = (alive(&mut sim, Team::Player), alive(&mut sim, Team::Enemy));
        assert!(
            over,
            "{allies} aliados e {enemies} inimigos depois de {fought_secs:.0} s"
        );
    }

    #[test]
    fn the_horde_mixes_every_troop_kind() {
        let kinds = horde_kinds(HORDE_SIZE);
        assert_eq!(kinds.len(), HORDE_SIZE);
        let count = |kind| kinds.iter().filter(|other| **other == kind).count();
        assert_eq!(count(UnitKind::Warrior), 200);
        assert_eq!(count(UnitKind::Lancer), 100);
        assert_eq!(count(UnitKind::Archer), 150);
        assert_eq!(count(UnitKind::Monk), 50);
    }
}
