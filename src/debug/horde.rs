use bevy::diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin};
use bevy::prelude::*;
use bevy::window::{PresentMode, PrimaryWindow};

use crate::board::levels::Specialization;
use crate::board::{Board, Construction, ConstructionKind, Lot};
use crate::cards::fusions::Fusion;
use crate::core::balance::Balance;
use crate::core::grid::{Grid, tile_center, world_to_tile};
use crate::rounds::calendar::CalendarRound;
use crate::rounds::traits::WaveTraits;
use crate::rounds::waves::{EnemySpec, WaveBalance, WaveKind, WavePlan, empowerment, enemy_points};
use crate::rounds::{RoundState, StartBattle, WaveSchedule};
use crate::ui::kit::{CREAM, shadowed_text};
use crate::units::battle_cry::BattleCry;
use crate::units::turncoats::Turncoat;
use crate::units::{Faction, Unit, UnitKind, spawn_player_unit};
use crate::world::map::{TILE, walkable_rect};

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
const HORDE_LANCERY: Lot = Lot::new(2, 0);
const HORDE_TOWER: Lot = Lot::new(2, 1);
const PLAYER_SPACING: f32 = 0.75 * TILE;
const PLAYER_AREA_RIGHT: f32 = 2.0 * TILE;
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
                (run_horde_demo, sample_fight, show_fps, report_fps).chain(),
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

pub fn camp_positions(count: usize, area: Rect, spacing: f32) -> Vec<Vec2> {
    let columns = ((area.width() / spacing).floor() as usize).max(1);
    (0..count)
        .map(|index| {
            let column = (columns - 1 - index % columns) as f32;
            let row = (index / columns) as f32;
            let y = area.min.y + (row * spacing).rem_euclid(area.height());
            Vec2::new(area.min.x + column * spacing, y)
        })
        .collect()
}

fn player_camp() -> Rect {
    let bounds = walkable_rect();
    Rect::new(bounds.min.x, bounds.min.y, PLAYER_AREA_RIGHT, bounds.max.y)
}

fn free_spot(grid: &Grid, pos: Vec2) -> Vec2 {
    let tile = world_to_tile(pos);
    if grid.is_free(tile) {
        return pos;
    }
    grid.nearest_free(tile).map_or(pos, tile_center)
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
    grid: Res<Grid>,
    balance: Res<Balance>,
    mut board: ResMut<Board>,
    mut round: ResMut<RoundState>,
    mut schedule: ResMut<WaveSchedule>,
    mut start_battle: MessageWriter<StartBattle>,
) {
    if plan.demo != Some(Demo::Horde) || plan.frame != COMBAT_DEMO_FRAME {
        return;
    }
    raise_horde_legendaries(&mut board);
    muster_horde(&mut commands, &grid, HORDE_SIZE);
    muster_turncoats(&mut commands, &grid, balance.turncoats.slots);
    round.round = HORDE_ROUND;
    schedule.plan = Some(horde_wave(HORDE_SIZE, &balance.waves));
    start_battle.write(StartBattle);
}

pub fn raise_horde_legendaries(board: &mut Board) {
    let legendaries = [
        (
            HORDE_LANCERY,
            Construction::specialized(ConstructionKind::Lancery, Specialization::LongSpears),
            Fusion::HorizonSpears,
        ),
        (
            HORDE_TOWER,
            Construction::specialized(ConstructionKind::Tower, Specialization::RapidFire),
            Fusion::Bastille,
        ),
    ];
    for (lot, construction, fusion) in legendaries {
        board.place(
            lot,
            Construction {
                legendary: Some(fusion),
                ..construction
            },
        );
    }
}

pub fn muster_horde(commands: &mut Commands, grid: &Grid, count: usize) {
    let positions = camp_positions(count, player_camp(), PLAYER_SPACING);
    for (kind, pos) in horde_kinds(count).into_iter().zip(positions) {
        spawn_player_unit(commands, kind, free_spot(grid, pos));
    }
}

fn muster_turncoats(commands: &mut Commands, grid: &Grid, count: usize) {
    let positions = camp_positions(count, player_camp(), PLAYER_SPACING);
    for (kind, pos) in horde_kinds(count).into_iter().zip(positions) {
        let turncoat = spawn_player_unit(commands, kind, free_spot(grid, pos));
        commands
            .entity(turncoat)
            .insert(Turncoat { lot: HORDE_LANCERY });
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
    mut cries: MessageReader<BattleCry>,
    mut sample: ResMut<FightSample>,
) {
    if cries.read().count() > 0 {
        sample.started = true;
    }
    if !sample.started || sample.reported {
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
    use crate::core::sim::Sim;
    use crate::rounds::RunPhase;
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
        sim.world_mut().resource_scope(|world, grid: Mut<Grid>| {
            let mut commands = world.commands();
            muster_horde(&mut commands, &grid, HORDE_SIZE);
        });
        sim.world_mut().flush();
        raise_horde_legendaries(&mut sim.world_mut().resource_mut::<Board>());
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
        assert!(alive(&mut sim, Team::Player) >= HORDE_SIZE);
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

    #[test]
    fn the_camp_fills_from_the_front_and_stays_inside_the_area() {
        let area = Rect::new(0.0, 0.0, 300.0, 200.0);
        let spots = camp_positions(40, area, 50.0);
        assert_eq!(spots.len(), 40);
        assert_eq!(spots[0], Vec2::new(250.0, 0.0));
        for spot in spots {
            assert!(area.contains(spot), "{spot}");
        }
    }
}
