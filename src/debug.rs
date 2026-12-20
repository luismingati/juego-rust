use bevy::camera::{ImageRenderTarget, RenderTarget};
use bevy::prelude::*;
use bevy::render::render_resource::{TextureFormat, TextureUsages};
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::window::PrimaryWindow;

use crate::board::levels::Specialization;
use crate::board::refinements::level_up;
use crate::board::{Board, Construction, ConstructionKind, Lot, lot_at};
use crate::buildings::{BuildingKind, spawn_building};
use crate::cards::decrees::{Decree, Decrees};
use crate::core::balance::Balance;
use crate::core::grid::Grid;
use crate::core::rng::GameRng;
use crate::economy::Treasury;
use crate::economy::bounty::RoundGold;
use crate::meta::council::SkipCouncilAtStart;
use crate::meta::lineage::Lineage;
use crate::meta::loadout::RunLoadout;
use crate::meta::profile::Profile;
use crate::meta::relics::RelicId;
use crate::rounds::battle_report::{BattleReport, Hit};
use crate::rounds::run_stats::{RunStats, TopDamage};
use crate::rounds::waves::{Assault, EnemySpec, enemy_modifiers, plan_wave};
use crate::rounds::{PauseState, RoundState, RunPhase, StartBattle, WaveSchedule, spawn_assault};
use crate::ui::pointer::cursor_world;
use crate::units::combat::Health;
use crate::units::{Faction, Team, Unit, UnitKind, spawn_unit};
use crate::world::camera::MainCamera;
use crate::world::map::{TILE, tile_to_world};

pub struct DebugPlugin;

impl Plugin for DebugPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (spawn_squad_at_cursor, build_at_cursor));
        let Ok(path) = std::env::var("JUEGO_SCREENSHOT") else {
            return;
        };
        let demo = match std::env::var("JUEGO_DEMO").as_deref() {
            Ok("combat") => Some(Demo::Combat),
            Ok("units") => Some(Demo::Units),
            Ok("tower") => Some(Demo::Tower),
            Ok("wave") => Some(Demo::Wave),
            Ok("battle") => Some(Demo::Battle),
            Ok("spoils") => Some(Demo::Spoils),
            Ok("victory") => Some(Demo::End(RunPhase::Victory)),
            Ok("defeat") => Some(Demo::End(RunPhase::Defeat)),
            Ok("boss") => Some(Demo::Boss),
            Ok("pause") => Some(Demo::Pause),
            Ok("chain") => Some(Demo::Chain),
            Ok("council") => Some(Demo::Council),
            Ok("tribute") => Some(Demo::End(RunPhase::Defeat)),
            Ok("wall") => Some(Demo::Wall),
            Ok("clash") => Some(Demo::Clash),
            Ok("fronts") => Some(Demo::Fronts),
            _ => None,
        };
        if std::env::var("JUEGO_DEMO").as_deref() == Ok("tribute") {
            app.insert_resource(tribute_demo_profile());
        }
        if demo == Some(Demo::Council) {
            app.insert_resource(council_demo_profile());
        } else {
            app.insert_resource(SkipCouncilAtStart);
        }
        let capture_frame = std::env::var("JUEGO_CAPTURE_FRAME")
            .ok()
            .and_then(|f| f.parse().ok())
            .unwrap_or(match demo {
                Some(Demo::Wave | Demo::Boss) => WAVE_CAPTURE_FRAME,
                Some(Demo::Battle | Demo::Fronts) => u32::MAX - EXIT_DELAY,
                Some(Demo::Chain) => CHAIN_CAPTURE_FRAME,
                Some(Demo::Wall) => WALL_CAPTURE_FRAME,
                Some(Demo::Clash) => CLASH_CAPTURE_FRAME,
                _ => DEFAULT_CAPTURE_FRAME,
            });
        let zoom = std::env::var("JUEGO_ZOOM")
            .ok()
            .and_then(|z| z.parse().ok());
        if std::env::var("JUEGO_OFFSCREEN").is_ok() {
            app.add_systems(PostStartup, render_offscreen);
        }
        app.insert_resource(ScreenshotPlan {
            path,
            demo,
            zoom,
            capture_frame,
            frame: 0,
        })
        .add_systems(
            Update,
            (
                run_screenshot_plan,
                run_tower_demo,
                run_wave_demo,
                run_end_demo,
                run_boss_demo,
                run_battle_demo,
                time_battle_capture,
                run_spoils_demo,
                run_chain_demo,
                run_fronts_demo,
            ),
        );
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Demo {
    Combat,
    Units,
    Tower,
    Wave,
    Battle,
    Spoils,
    End(RunPhase),
    Boss,
    Pause,
    Chain,
    Council,
    Wall,
    Clash,
    Fronts,
}

fn council_demo_profile() -> Profile {
    Profile {
        runs_played: 12,
        victories: 3,
        best_round: 15,
        relics: vec![
            RelicId::OldVault,
            RelicId::Mill,
            RelicId::ScoutMap,
            RelicId::RoyalSeal,
            RelicId::MiserPact,
            RelicId::WarHorn,
        ],
        equipped_relics: vec![RelicId::Mill, RelicId::WarHorn],
        best_crest_won: Some(2),
        last_crest: 2,
        last_lineage: Lineage::Bow,
        ..Profile::default()
    }
}

fn tribute_demo_profile() -> Profile {
    Profile {
        runs_played: 4,
        best_round: 8,
        relics: vec![RelicId::Mill],
        ..Profile::default()
    }
}

const SQUAD_KEYS: [(KeyCode, UnitKind); 4] = [
    (KeyCode::F1, UnitKind::Warrior),
    (KeyCode::F2, UnitKind::Lancer),
    (KeyCode::F3, UnitKind::Archer),
    (KeyCode::F4, UnitKind::Monk),
];
const BUILD_KEYS: [(KeyCode, ConstructionKind); 5] = [
    (KeyCode::F7, ConstructionKind::Barracks),
    (KeyCode::F8, ConstructionKind::Archery),
    (KeyCode::F9, ConstructionKind::Lancery),
    (KeyCode::F10, ConstructionKind::Monastery),
    (KeyCode::F11, ConstructionKind::Tower),
];
const UNITS_DEMO_ENEMY_TILE: (f32, f32) = (24.5, 9.5);
const UNITS_DEMO_ALLY_TILE: (f32, f32) = (21.0, 8.5);
const UNITS_DEMO_ENEMIES: [(UnitKind, Vec2); 6] = [
    (UnitKind::Lancer, Vec2::new(0.0, 0.0)),
    (UnitKind::Lancer, Vec2::new(0.0, -TILE)),
    (UnitKind::Warrior, Vec2::new(0.0, TILE)),
    (UnitKind::Archer, Vec2::new(TILE * 1.5, TILE * 0.5)),
    (UnitKind::Archer, Vec2::new(TILE * 1.5, -TILE * 0.5)),
    (UnitKind::Monk, Vec2::new(TILE * 2.5, 0.0)),
];
const UNITS_DEMO_ALLIES: [(UnitKind, Vec2); 4] = [
    (UnitKind::Lancer, Vec2::new(0.0, -TILE * 1.5)),
    (UnitKind::Archer, Vec2::new(-TILE * 1.5, 0.0)),
    (UnitKind::Archer, Vec2::new(-TILE * 1.5, -TILE)),
    (UnitKind::Monk, Vec2::new(-TILE * 2.0, TILE * 0.5)),
];
const WALL_CAPTURE_FRAME: u32 = 250;
const WALL_DEMO_ALLY_TILE: (f32, f32) = (21.0, 10.0);
const WALL_DEMO_ENEMY_TILE: (f32, f32) = (32.0, 9.0);
const WALL_DEMO_ALLIES: [(UnitKind, Vec2); 12] = [
    (UnitKind::Warrior, Vec2::new(0.0, -3.0 * TILE)),
    (UnitKind::Warrior, Vec2::new(-TILE, -TILE)),
    (UnitKind::Warrior, Vec2::new(0.0, 0.0)),
    (UnitKind::Warrior, Vec2::new(-TILE, 2.0 * TILE)),
    (UnitKind::Warrior, Vec2::new(0.0, 3.0 * TILE)),
    (UnitKind::Lancer, Vec2::new(-2.0 * TILE, -2.0 * TILE)),
    (UnitKind::Lancer, Vec2::new(-3.0 * TILE, 0.0)),
    (UnitKind::Lancer, Vec2::new(-2.0 * TILE, TILE)),
    (UnitKind::Lancer, Vec2::new(-3.0 * TILE, 3.0 * TILE)),
    (UnitKind::Archer, Vec2::new(-4.0 * TILE, -TILE)),
    (UnitKind::Archer, Vec2::new(-4.0 * TILE, TILE)),
    (UnitKind::Monk, Vec2::new(-5.0 * TILE, 0.0)),
];
const WALL_DEMO_ENEMIES: [(UnitKind, Vec2); 6] = [
    (UnitKind::Warrior, Vec2::new(0.0, -TILE)),
    (UnitKind::Warrior, Vec2::new(0.0, 0.0)),
    (UnitKind::Warrior, Vec2::new(0.0, TILE)),
    (UnitKind::Lancer, Vec2::new(TILE, -0.5 * TILE)),
    (UnitKind::Lancer, Vec2::new(TILE, 0.5 * TILE)),
    (UnitKind::Warrior, Vec2::new(0.0, 2.0 * TILE)),
];
const CLASH_CAPTURE_FRAME: u32 = 210;
const CLASH_DEMO_ALLY_TILE: (f32, f32) = (11.0, 7.0);
const CLASH_DEMO_ENEMY_TILE: (f32, f32) = (24.0, 7.0);
const CLASH_DEMO_ENEMIES: [(UnitKind, Vec2); 11] = [
    (UnitKind::Warrior, Vec2::new(0.0, -2.0 * TILE)),
    (UnitKind::Warrior, Vec2::new(0.0, -TILE)),
    (UnitKind::Warrior, Vec2::new(0.0, 0.0)),
    (UnitKind::Warrior, Vec2::new(0.0, TILE)),
    (UnitKind::Warrior, Vec2::new(0.0, 2.0 * TILE)),
    (UnitKind::Lancer, Vec2::new(TILE, -TILE)),
    (UnitKind::Lancer, Vec2::new(TILE, 0.0)),
    (UnitKind::Lancer, Vec2::new(TILE, TILE)),
    (UnitKind::Archer, Vec2::new(2.0 * TILE, -0.5 * TILE)),
    (UnitKind::Archer, Vec2::new(2.0 * TILE, 0.5 * TILE)),
    (UnitKind::Monk, Vec2::new(2.5 * TILE, 1.5 * TILE)),
];
const DEBUG_SQUAD: [Vec2; 3] = [
    Vec2::new(0.0, 0.0),
    Vec2::new(0.0, TILE),
    Vec2::new(TILE * 0.8, TILE * 0.5),
];
const COMBAT_DEMO_TILE: (f32, f32) = (23.5, 9.0);
const DEMO_TOWER_TILE: IVec2 = IVec2::new(22, 8);
const DEMO_TOWER_ENEMIES: (f32, f32) = (27.5, 9.5);
const WAVE_CAPTURE_FRAME: u32 = 420;
const BATTLE_CAPTURE_SECS: f32 = 6.5;
const SPOILS_DEMO_KILL_GOLD: u32 = 14;
const SPOILS_DEMO_LEAK: f32 = 120.0;
const SPOILS_DEMO_SAVED_GOLD: u32 = 37;
const BATTLE_DEMO_ROUND: u32 = 4;
const BATTLE_DEMO_BOARD: [(Lot, ConstructionKind, u8); 6] = [
    (Lot::new(1, 1), ConstructionKind::Barracks, 2),
    (Lot::new(1, 2), ConstructionKind::Lancery, 1),
    (Lot::new(0, 1), ConstructionKind::Archery, 2),
    (Lot::new(0, 2), ConstructionKind::Monastery, 1),
    (Lot::new(2, 0), ConstructionKind::Tower, 1),
    (Lot::new(1, 0), ConstructionKind::Barracks, 1),
];
const FRONTS_CAPTURE_SECS: f32 = 4.0;
const FRONTS_DEMO_CREST: u32 = 3;
const FRONTS_DEMO_ROUND: u32 = 1;
const FRONTS_DEMO_HEAVY: [UnitKind; 4] = [
    UnitKind::Warrior,
    UnitKind::Warrior,
    UnitKind::Warrior,
    UnitKind::Lancer,
];
const FRONTS_DEMO_LIGHT: [UnitKind; 2] = [UnitKind::Warrior, UnitKind::Warrior];
const FRONTS_DEMO_BOARD: [(Lot, ConstructionKind, u8); 4] = [
    (Lot::new(1, 1), ConstructionKind::Barracks, 2),
    (Lot::new(1, 2), ConstructionKind::Lancery, 1),
    (Lot::new(0, 1), ConstructionKind::Archery, 1),
    (Lot::new(0, 2), ConstructionKind::Monastery, 1),
];
const OFFSCREEN_SIZE: UVec2 = UVec2::new(1280, 720);
const END_DEMO_DEFEAT_ROUND: u32 = 9;
const END_DEMO_CREST: u32 = 2;
const END_DEMO_STATS: RunStats = RunStats {
    enemies_killed: 312,
    gold_earned: 1874,
    highest_level: 3,
    top_damage: Some(TopDamage {
        construction: Construction::at_level(ConstructionKind::Archery, 3),
        damage: 4820.0,
    }),
    play_secs: 1694.0,
};
const END_DEMO_DECREES: [Decree; 4] = [
    Decree::ExplosiveDeath,
    Decree::ExplosiveDeath,
    Decree::Fury,
    Decree::WarSpoils,
];
const BOSS_DEMO_POINT: usize = 0;
const BOSS_DEMO_ESCORT: [UnitKind; 5] = [
    UnitKind::Warrior,
    UnitKind::Warrior,
    UnitKind::Lancer,
    UnitKind::Archer,
    UnitKind::Archer,
];
const BOSS_DEMO_SHIFT: Vec2 = Vec2::new(-9.0 * TILE, 0.0);

fn spawn_squad(commands: &mut Commands, kind: UnitKind, team: Team, center: Vec2) {
    let faction = match team {
        Team::Player => Faction::Blue,
        Team::Enemy => Faction::Red,
    };
    for offset in DEBUG_SQUAD {
        spawn_unit(commands, kind, team, faction, center + offset);
    }
}

fn spawn_mixed(
    commands: &mut Commands,
    team: Team,
    faction: Faction,
    center: Vec2,
    units: &[(UnitKind, Vec2)],
) {
    for (kind, offset) in units {
        spawn_unit(commands, *kind, team, faction, center + *offset);
    }
}

fn spawn_squad_at_cursor(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform), With<MainCamera>>,
) {
    let Some(kind) = SQUAD_KEYS
        .iter()
        .find(|(key, _)| keys.just_pressed(*key))
        .map(|(_, kind)| *kind)
    else {
        return;
    };
    let team = if keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]) {
        Team::Player
    } else {
        Team::Enemy
    };
    let (camera, camera_transform) = *camera;
    if let Some(center) = cursor_world(&window, camera, camera_transform) {
        spawn_squad(&mut commands, kind, team, center);
    }
}

fn build_at_cursor(
    keys: Res<ButtonInput<KeyCode>>,
    mut board: ResMut<Board>,
    mut rng: ResMut<GameRng>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &GlobalTransform), With<MainCamera>>,
) {
    let Some(kind) = BUILD_KEYS
        .iter()
        .find(|(key, _)| keys.just_pressed(*key))
        .map(|(_, kind)| *kind)
    else {
        return;
    };
    let (camera, camera_transform) = *camera;
    let Some(cursor) = cursor_world(&window, camera, camera_transform) else {
        return;
    };
    let Some(lot) = lot_at(board.size(), cursor) else {
        return;
    };
    let built = level_up(board.construction(lot), kind, &mut rng);
    board.place(lot, built);
}

const CHAIN_DEMO_BOARD: [(Lot, ConstructionKind, u8); 5] = [
    (Lot::new(1, 1), ConstructionKind::Barracks, 3),
    (Lot::new(1, 2), ConstructionKind::Barracks, 2),
    (Lot::new(1, 0), ConstructionKind::Lancery, 2),
    (Lot::new(0, 1), ConstructionKind::Archery, 2),
    (Lot::new(0, 2), ConstructionKind::Monastery, 2),
];
const CHAIN_DEMO_DECREES: [Decree; 7] = [
    Decree::ExplosiveDeath,
    Decree::ExplosiveDeath,
    Decree::BloodPact,
    Decree::Fury,
    Decree::Vanguard,
    Decree::Martyrs,
    Decree::Recruitment,
];
const CHAIN_DEMO_ROUND: u32 = 6;
const CHAIN_FIRST_BLAST_FRAME: u32 = 150;
const CHAIN_BLAST_EVERY: u32 = 7;
const CHAIN_BLASTS: u32 = 8;
const CHAIN_CAPTURE_FRAME: u32 = CHAIN_FIRST_BLAST_FRAME + CHAIN_BLAST_EVERY * CHAIN_BLASTS;

fn run_chain_demo(
    plan: Res<ScreenshotPlan>,
    balance: Res<Balance>,
    mut board: ResMut<Board>,
    mut decrees: ResMut<Decrees>,
    mut round: ResMut<RoundState>,
    mut schedule: ResMut<WaveSchedule>,
    mut rng: ResMut<GameRng>,
    mut start_battle: MessageWriter<StartBattle>,
    mut troops: Query<(&Team, &Transform, &mut Health), With<Unit>>,
) {
    if plan.demo != Some(Demo::Chain) {
        return;
    }
    if plan.frame == COMBAT_DEMO_FRAME {
        for (lot, kind, level) in CHAIN_DEMO_BOARD {
            board.place(lot, Construction::at_level(kind, level));
        }
        board.place(
            Lot::new(1, 1),
            Construction::specialized(ConstructionKind::Barracks, Specialization::Berserkers),
        );
        *decrees = Decrees::with(&CHAIN_DEMO_DECREES);
        round.round = CHAIN_DEMO_ROUND;
        schedule.plan = Some(plan_wave(CHAIN_DEMO_ROUND, &balance.waves, &mut rng));
        start_battle.write(StartBattle);
    }
    let since = plan.frame.saturating_sub(CHAIN_FIRST_BLAST_FRAME);
    if plan.frame < CHAIN_FIRST_BLAST_FRAME
        || !since.is_multiple_of(CHAIN_BLAST_EVERY)
        || since / CHAIN_BLAST_EVERY >= CHAIN_BLASTS
    {
        return;
    }
    let frontmost = troops
        .iter_mut()
        .filter(|(team, _, health)| **team == Team::Player && !health.is_dead())
        .max_by(|a, b| a.1.translation.x.total_cmp(&b.1.translation.x));
    if let Some((_, _, mut health)) = frontmost {
        health.current = 0.0;
    }
}

fn run_spoils_demo(
    plan: Res<ScreenshotPlan>,
    mut round: ResMut<RoundState>,
    mut gold: ResMut<RoundGold>,
    mut board: ResMut<Board>,
    mut report: ResMut<BattleReport>,
    mut treasury: ResMut<Treasury>,
    mut next: ResMut<NextState<RunPhase>>,
) {
    if plan.demo != Some(Demo::Spoils) || plan.frame != COMBAT_DEMO_FRAME {
        return;
    }
    for (index, (lot, kind, level)) in BATTLE_DEMO_BOARD.into_iter().enumerate() {
        board.place(lot, Construction::at_level(kind, level));
        let hit = Hit {
            damage: 40.0 * (index as f32 + 1.5),
            killed: true,
        };
        for _ in 0..=index % 3 {
            report.record(lot, hit);
        }
    }
    treasury.gold = SPOILS_DEMO_SAVED_GOLD;
    gold.from_kills = SPOILS_DEMO_KILL_GOLD;
    round.round = BATTLE_DEMO_ROUND - 1;
    round.last_leak = SPOILS_DEMO_LEAK;
    next.set(RunPhase::Spoils);
}

fn time_battle_capture(
    time: Res<Time<Virtual>>,
    phase: Res<State<RunPhase>>,
    mut plan: ResMut<ScreenshotPlan>,
    mut battle_began: Local<Option<f32>>,
) {
    let wait = match plan.demo {
        Some(Demo::Battle) => BATTLE_CAPTURE_SECS,
        Some(Demo::Fronts) => FRONTS_CAPTURE_SECS,
        _ => return,
    };
    if *phase.get() != RunPhase::Battle {
        return;
    }
    let began = *battle_began.get_or_insert(time.elapsed_secs());
    if time.elapsed_secs() - began >= wait && plan.capture_frame > plan.frame {
        plan.capture_frame = plan.frame + 1;
    }
}

fn run_battle_demo(
    plan: Res<ScreenshotPlan>,
    balance: Res<Balance>,
    mut board: ResMut<Board>,
    mut round: ResMut<RoundState>,
    mut schedule: ResMut<WaveSchedule>,
    mut rng: ResMut<GameRng>,
    mut start_battle: MessageWriter<StartBattle>,
) {
    if plan.demo != Some(Demo::Battle) || plan.frame != COMBAT_DEMO_FRAME {
        return;
    }
    for (lot, kind, level) in BATTLE_DEMO_BOARD {
        board.place(lot, Construction::at_level(kind, level));
    }
    round.round = BATTLE_DEMO_ROUND;
    schedule.plan = Some(plan_wave(BATTLE_DEMO_ROUND, &balance.waves, &mut rng));
    start_battle.write(StartBattle);
}

fn run_fronts_demo(
    mut commands: Commands,
    plan: Res<ScreenshotPlan>,
    balance: Res<Balance>,
    grid: Res<Grid>,
    mut loadout: ResMut<RunLoadout>,
    mut board: ResMut<Board>,
    mut schedule: ResMut<WaveSchedule>,
    mut rng: ResMut<GameRng>,
    mut start_battle: MessageWriter<StartBattle>,
) {
    if plan.demo != Some(Demo::Fronts) || plan.frame != COMBAT_DEMO_FRAME {
        return;
    }
    loadout.crest = FRONTS_DEMO_CREST;
    for (lot, kind, level) in FRONTS_DEMO_BOARD {
        board.place(lot, Construction::at_level(kind, level));
    }
    let waves = loadout.crest_rules(&balance).waves(&balance.waves);
    let mut wave = plan_wave(FRONTS_DEMO_ROUND, &waves, &mut rng);
    let mut entries: Vec<usize> = wave.assaults.iter().map(|a| a.spawn_point).collect();
    entries.sort();
    entries.dedup();
    for (entry, kinds) in entries
        .into_iter()
        .zip([FRONTS_DEMO_HEAVY.as_slice(), FRONTS_DEMO_LIGHT.as_slice()])
    {
        let assault = Assault {
            spawn_point: entry,
            units: kinds.iter().copied().map(EnemySpec::regular).collect(),
        };
        spawn_assault(
            &mut commands,
            &grid,
            &balance,
            wave.faction,
            FRONTS_DEMO_ROUND,
            &assault,
        );
    }
    wave.assaults.clear();
    schedule.plan = Some(wave);
    start_battle.write(StartBattle);
}

#[derive(Resource)]
struct ScreenshotPlan {
    path: String,
    demo: Option<Demo>,
    capture_frame: u32,
    zoom: Option<f32>,
    frame: u32,
}

const COMBAT_DEMO_FRAME: u32 = 30;
const DEFAULT_CAPTURE_FRAME: u32 = 240;
const EXIT_DELAY: u32 = 60;

fn run_tower_demo(
    mut commands: Commands,
    plan: Res<ScreenshotPlan>,
    balance: Res<Balance>,
    mut grid: ResMut<Grid>,
) {
    if plan.demo != Some(Demo::Tower) || plan.frame != COMBAT_DEMO_FRAME {
        return;
    }
    spawn_building(
        &mut commands,
        &mut grid,
        &balance,
        BuildingKind::Tower,
        DEMO_TOWER_TILE,
    );
    let enemies = tile_to_world(DEMO_TOWER_ENEMIES.0, DEMO_TOWER_ENEMIES.1);
    spawn_squad(&mut commands, UnitKind::Warrior, Team::Enemy, enemies);
}

fn run_wave_demo(
    plan: Res<ScreenshotPlan>,
    mut start_battle: MessageWriter<StartBattle>,
    mut pause: ResMut<NextState<PauseState>>,
) {
    if plan.frame != COMBAT_DEMO_FRAME {
        return;
    }
    match plan.demo {
        Some(Demo::Wave) => {
            start_battle.write(StartBattle);
        }
        Some(Demo::Pause) => pause.set(PauseState::Paused),
        _ => {}
    }
}

fn run_end_demo(
    plan: Res<ScreenshotPlan>,
    balance: Res<Balance>,
    mut stats: ResMut<RunStats>,
    mut decrees: ResMut<Decrees>,
    mut round: ResMut<RoundState>,
    mut loadout: ResMut<RunLoadout>,
    mut next: ResMut<NextState<RunPhase>>,
) {
    let Some(Demo::End(phase)) = plan.demo else {
        return;
    };
    if plan.frame != COMBAT_DEMO_FRAME {
        return;
    }
    *stats = END_DEMO_STATS;
    *decrees = Decrees::with(&END_DEMO_DECREES);
    loadout.crest = END_DEMO_CREST;
    round.round = match phase {
        RunPhase::Victory => balance.rounds.final_round,
        _ => END_DEMO_DEFEAT_ROUND,
    };
    next.set(phase);
}

fn run_boss_demo(
    mut commands: Commands,
    plan: Res<ScreenshotPlan>,
    balance: Res<Balance>,
    grid: Res<Grid>,
) {
    if plan.demo != Some(Demo::Boss) || plan.frame != COMBAT_DEMO_FRAME {
        return;
    }
    let boss = std::iter::once(EnemySpec::boss(balance.waves.boss_kind));
    let escort = BOSS_DEMO_ESCORT.into_iter().map(EnemySpec::elite);
    let assault = Assault {
        spawn_point: BOSS_DEMO_POINT,
        units: boss.chain(escort).collect(),
    };
    let round = balance.rounds.final_round;
    let spawned = spawn_assault(
        &mut commands,
        &grid,
        &balance,
        Faction::Black,
        round,
        &assault,
    );
    for ((enemy, pos), spec) in spawned.enemies.into_iter().zip(&assault.units) {
        let scale = enemy_modifiers(*spec, round, &balance.waves).scale;
        commands.entity(enemy).insert(
            Transform::from_translation((pos + BOSS_DEMO_SHIFT).extend(0.0))
                .with_scale(Vec3::splat(scale)),
        );
    }
}

fn run_screenshot_plan(
    mut commands: Commands,
    mut plan: ResMut<ScreenshotPlan>,
    mut projection: Single<&mut Projection, With<MainCamera>>,
    mut exit: MessageWriter<AppExit>,
    offscreen: Option<Res<OffscreenTarget>>,
) {
    plan.frame += 1;
    if let (1, Some(zoom), Projection::Orthographic(ortho)) =
        (plan.frame, plan.zoom, projection.as_mut())
    {
        ortho.scale = zoom;
    }
    match plan.frame {
        COMBAT_DEMO_FRAME if plan.demo == Some(Demo::Combat) => {
            let center = tile_to_world(COMBAT_DEMO_TILE.0, COMBAT_DEMO_TILE.1);
            spawn_squad(&mut commands, UnitKind::Warrior, Team::Enemy, center);
        }
        COMBAT_DEMO_FRAME if plan.demo == Some(Demo::Units) => {
            let enemies = tile_to_world(UNITS_DEMO_ENEMY_TILE.0, UNITS_DEMO_ENEMY_TILE.1);
            let allies = tile_to_world(UNITS_DEMO_ALLY_TILE.0, UNITS_DEMO_ALLY_TILE.1);
            spawn_mixed(
                &mut commands,
                Team::Enemy,
                Faction::Purple,
                enemies,
                &UNITS_DEMO_ENEMIES,
            );
            spawn_mixed(
                &mut commands,
                Team::Player,
                Faction::Blue,
                allies,
                &UNITS_DEMO_ALLIES,
            );
        }
        COMBAT_DEMO_FRAME if plan.demo == Some(Demo::Wall) => {
            let allies = tile_to_world(WALL_DEMO_ALLY_TILE.0, WALL_DEMO_ALLY_TILE.1);
            let enemies = tile_to_world(WALL_DEMO_ENEMY_TILE.0, WALL_DEMO_ENEMY_TILE.1);
            spawn_mixed(
                &mut commands,
                Team::Player,
                Faction::Blue,
                allies,
                &WALL_DEMO_ALLIES,
            );
            spawn_mixed(
                &mut commands,
                Team::Enemy,
                Faction::Red,
                enemies,
                &WALL_DEMO_ENEMIES,
            );
        }
        COMBAT_DEMO_FRAME if plan.demo == Some(Demo::Clash) => {
            let allies = tile_to_world(CLASH_DEMO_ALLY_TILE.0, CLASH_DEMO_ALLY_TILE.1);
            let enemies = tile_to_world(CLASH_DEMO_ENEMY_TILE.0, CLASH_DEMO_ENEMY_TILE.1);
            spawn_mixed(
                &mut commands,
                Team::Player,
                Faction::Blue,
                allies,
                &WALL_DEMO_ALLIES,
            );
            spawn_mixed(
                &mut commands,
                Team::Enemy,
                Faction::Red,
                enemies,
                &CLASH_DEMO_ENEMIES,
            );
        }
        frame if frame == plan.capture_frame => {
            let shot = match offscreen {
                Some(target) => Screenshot::image(target.0.clone()),
                None => Screenshot::primary_window(),
            };
            commands
                .spawn(shot)
                .observe(save_to_disk(plan.path.clone()));
        }
        frame if frame == plan.capture_frame + EXIT_DELAY => {
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}

#[derive(Resource)]
struct OffscreenTarget(Handle<Image>);

fn render_offscreen(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    camera: Single<Entity, With<MainCamera>>,
) {
    let mut image = Image::new_target_texture(
        OFFSCREEN_SIZE.x,
        OFFSCREEN_SIZE.y,
        TextureFormat::Rgba8UnormSrgb,
        None,
    );
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let handle = images.add(image);
    commands.entity(*camera).insert((
        RenderTarget::Image(ImageRenderTarget::from(handle.clone())),
        IsDefaultUiCamera,
    ));
    commands.insert_resource(OffscreenTarget(handle));
}
