use bevy::camera::{ImageRenderTarget, RenderTarget};
use bevy::prelude::*;
use bevy::render::render_resource::{TextureFormat, TextureUsages};
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::window::PrimaryWindow;

use crate::buildings::{Building, BuildingKind, spawn_building};
use crate::cards::CardId;
use crate::cards::effects::{CardPicked, PlayerCards};
use crate::core::balance::Balance;
use crate::core::grid::Grid;
use crate::core::orders::{Order, OrderKind};
use crate::economy::{ResourceKind, Source, Stockpile, nearest_within};
use crate::rounds::run_stats::RunStats;
use crate::rounds::waves::{EnemySpec, WaveGroup, enemy_modifiers};
use crate::rounds::{PauseState, RoundState, RunPhase, StartSiegeNow, spawn_wave_group};
use crate::ui::command_bar::{FallbackCursor, Placement};
use crate::units::combat::Health;
use crate::units::selection::{Selected, cursor_world};
use crate::units::{Faction, Team, UnitKind, spawn_unit};
use crate::world::camera::MainCamera;
use crate::world::map::{TILE, tile_to_world};

pub struct DebugPlugin;

impl Plugin for DebugPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (spawn_squad_at_cursor, unlock_everything));
        let Ok(path) = std::env::var("JUEGO_SCREENSHOT") else {
            return;
        };
        let demo = match std::env::var("JUEGO_DEMO").as_deref() {
            Ok("combat") => Some(Demo::Combat),
            Ok("units") => Some(Demo::Units),
            Ok("build") => Some(Demo::Build),
            Ok("place") => Some(Demo::Place(DEMO_FREE_SPOT)),
            Ok("place-blocked") => Some(Demo::Place(DEMO_BLOCKED_SPOT)),
            Ok("tower") => Some(Demo::Tower),
            Ok("siege") => Some(Demo::Siege),
            Ok("siege-walled") => Some(Demo::SiegeWalled),
            Ok("wave") => Some(Demo::Wave),
            Ok("victory") => Some(Demo::End(RunPhase::Victory)),
            Ok("defeat") => Some(Demo::End(RunPhase::Defeat)),
            Ok("boss") => Some(Demo::Boss),
            Ok("pause") => Some(Demo::Pause),
            Ok(_) => Some(Demo::Move),
            Err(_) => None,
        };
        let capture_frame = std::env::var("JUEGO_CAPTURE_FRAME")
            .ok()
            .and_then(|f| f.parse().ok())
            .unwrap_or(match demo {
                Some(Demo::Siege | Demo::SiegeWalled | Demo::Wave | Demo::Boss) => {
                    SIEGE_CAPTURE_FRAME
                }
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
                stage_siege_demo.after(run_screenshot_plan),
            ),
        );
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Demo {
    Move,
    Combat,
    Units,
    Build,
    Place((f32, f32)),
    Tower,
    Siege,
    SiegeWalled,
    Wave,
    End(RunPhase),
    Boss,
    Pause,
}

const SQUAD_KEYS: [(KeyCode, UnitKind); 4] = [
    (KeyCode::F1, UnitKind::Warrior),
    (KeyCode::F2, UnitKind::Lancer),
    (KeyCode::F3, UnitKind::Archer),
    (KeyCode::F4, UnitKind::Monk),
];
const UNITS_DEMO_ENEMY_TILE: (f32, f32) = (14.5, 9.5);
const UNITS_DEMO_ALLY_TILE: (f32, f32) = (11.0, 8.5);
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
const DEBUG_SQUAD: [Vec2; 3] = [
    Vec2::new(0.0, 0.0),
    Vec2::new(0.0, TILE),
    Vec2::new(TILE * 0.8, TILE * 0.5),
];
const COMBAT_DEMO_TILE: (f32, f32) = (13.5, 9.0);
const DEMO_HOUSE_TILE: IVec2 = IVec2::new(14, 11);
const DEMO_EXTRA_WOOD: u32 = 100;
const DEMO_FREE_SPOT: (f32, f32) = (14.0, 11.0);
const DEMO_BLOCKED_SPOT: (f32, f32) = (6.0, 10.0);
const DEMO_BARRACKS_TILE: IVec2 = IVec2::new(12, 8);
const DEMO_TOWER_TILE: IVec2 = IVec2::new(12, 8);
const DEMO_DAMAGED_HOUSE_TILE: IVec2 = IVec2::new(9, 6);
const DEMO_TOWER_ENEMIES: (f32, f32) = (17.5, 9.5);
const SIEGE_CAPTURE_FRAME: u32 = 420;
const OFFSCREEN_SIZE: UVec2 = UVec2::new(1280, 720);
const SIEGE_ENEMY_TILE: (f32, f32) = (21.0, 10.0);
const SIEGE_ENEMIES: [(UnitKind, Vec2); 6] = [
    (UnitKind::Warrior, Vec2::new(0.0, 0.0)),
    (UnitKind::Warrior, Vec2::new(0.0, TILE)),
    (UnitKind::Warrior, Vec2::new(0.0, -TILE)),
    (UnitKind::Lancer, Vec2::new(TILE, TILE * 0.5)),
    (UnitKind::Lancer, Vec2::new(TILE, -TILE * 0.5)),
    (UnitKind::Archer, Vec2::new(TILE * 2.0, 0.0)),
];
const SIEGE_HOUSES: [IVec2; 3] = [IVec2::new(14, 8), IVec2::new(14, 10), IVec2::new(14, 12)];
const SIEGE_WOUNDED_FRACTION: f32 = 0.55;
const WALLED_HOUSES: [(BuildingKind, IVec2); 10] = [
    (BuildingKind::House, IVec2::new(2, 7)),
    (BuildingKind::House, IVec2::new(2, 9)),
    (BuildingKind::House, IVec2::new(2, 11)),
    (BuildingKind::House, IVec2::new(9, 7)),
    (BuildingKind::House, IVec2::new(9, 9)),
    (BuildingKind::House, IVec2::new(9, 11)),
    (BuildingKind::House, IVec2::new(4, 7)),
    (BuildingKind::Barracks, IVec2::new(6, 7)),
    (BuildingKind::House, IVec2::new(4, 12)),
    (BuildingKind::Barracks, IVec2::new(6, 12)),
];
const WALLED_WEAK_HEALTH: f32 = 30.0;
const END_DEMO_DEFEAT_ROUND: u32 = 9;
const END_DEMO_STATS: RunStats = RunStats {
    enemies_killed: 312,
    units_lost: 27,
    units_trained: 41,
    buildings_built: 14,
    cards_chosen: 13,
    wood_gathered: 1840,
    gold_gathered: 2215,
    meat_gathered: 960,
    kill_gold: 1288,
    play_secs: 1694.0,
};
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

const UNLOCK_ALL_KEY: KeyCode = KeyCode::F5;

const UNLOCK_CARDS: [CardId; 3] = [CardId::Lancers, CardId::Archery, CardId::Monastery];

fn unlock_everything(
    keys: Res<ButtonInput<KeyCode>>,
    cards: Res<PlayerCards>,
    mut picks: MessageWriter<CardPicked>,
) {
    if !keys.just_pressed(UNLOCK_ALL_KEY) {
        return;
    }
    let missing = UNLOCK_CARDS
        .into_iter()
        .filter(|card| !cards.collection.has_unlock(*card));
    picks.write_batch(missing.map(CardPicked));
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
const DEMO_FRAME: u32 = 200;
const DEFAULT_CAPTURE_FRAME: u32 = 240;
const EXIT_DELAY: u32 = 60;
const DEMO_GATHER_ORDER: [ResourceKind; 3] =
    [ResourceKind::Gold, ResourceKind::Wood, ResourceKind::Meat];

fn run_tower_demo(
    mut commands: Commands,
    plan: Res<ScreenshotPlan>,
    balance: Res<Balance>,
    mut grid: ResMut<Grid>,
    units: Query<(Entity, &UnitKind, &Team)>,
    mut orders: MessageWriter<Order>,
) {
    if plan.demo != Some(Demo::Tower) || plan.frame != COMBAT_DEMO_FRAME {
        return;
    }
    let tower = spawn_building(
        &mut commands,
        &mut grid,
        &balance,
        BuildingKind::Tower,
        DEMO_TOWER_TILE,
        0,
    );
    commands.entity(tower).insert(Selected);
    let house = spawn_building(
        &mut commands,
        &mut grid,
        &balance,
        BuildingKind::House,
        DEMO_DAMAGED_HOUSE_TILE,
        1,
    );
    let mut wounded = Health::full(balance.house.max_health);
    wounded.current *= 0.3;
    commands.entity(house).insert(wounded);
    let enemies = tile_to_world(DEMO_TOWER_ENEMIES.0, DEMO_TOWER_ENEMIES.1);
    spawn_squad(&mut commands, UnitKind::Warrior, Team::Enemy, enemies);
    let pawns: Vec<Entity> = units
        .iter()
        .filter(|(_, kind, team)| **kind == UnitKind::Pawn && **team == Team::Player)
        .map(|(e, ..)| e)
        .take(2)
        .collect();
    orders.write(Order {
        units: pawns,
        kind: OrderKind::Repair(house),
    });
}

fn run_wave_demo(
    plan: Res<ScreenshotPlan>,
    mut start_now: MessageWriter<StartSiegeNow>,
    mut pause: ResMut<NextState<PauseState>>,
) {
    if plan.frame != COMBAT_DEMO_FRAME {
        return;
    }
    match plan.demo {
        Some(Demo::Wave) => {
            start_now.write(StartSiegeNow);
        }
        Some(Demo::Pause) => pause.set(PauseState::Paused),
        _ => {}
    }
}

fn run_end_demo(
    plan: Res<ScreenshotPlan>,
    balance: Res<Balance>,
    mut stats: ResMut<RunStats>,
    mut round: ResMut<RoundState>,
    mut next: ResMut<NextState<RunPhase>>,
) {
    let Some(Demo::End(phase)) = plan.demo else {
        return;
    };
    if plan.frame != COMBAT_DEMO_FRAME {
        return;
    }
    *stats = END_DEMO_STATS;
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
    let group = WaveGroup {
        spawn_point: BOSS_DEMO_POINT,
        units: boss.chain(escort).collect(),
    };
    let round = balance.rounds.final_round;
    let spawned = spawn_wave_group(
        &mut commands,
        &grid,
        &balance,
        Faction::Black,
        round,
        &group,
    );
    for ((enemy, pos), spec) in spawned.enemies.into_iter().zip(&group.units) {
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
    units: Query<(Entity, &UnitKind, &Team, &Transform)>,
    sources: Query<(Entity, &Source, &Transform)>,
    mut projection: Single<&mut Projection, With<MainCamera>>,
    mut exit: MessageWriter<AppExit>,
    mut orders: MessageWriter<Order>,
    buildings: Query<(Entity, &Building)>,
    mut stockpile: ResMut<Stockpile>,
    mut placement: ResMut<Placement>,
    mut fallback: ResMut<FallbackCursor>,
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
        COMBAT_DEMO_FRAME if matches!(plan.demo, Some(Demo::Place(_))) => {
            if let Some(Demo::Place((x, y))) = plan.demo {
                fallback.0 = Some(tile_to_world(x, y));
            }
            placement.0 = Some(BuildingKind::Barracks);
            for (entity, kind, team, _) in &units {
                if *kind == UnitKind::Pawn && *team == Team::Player {
                    commands.entity(entity).insert(Selected);
                }
            }
        }
        COMBAT_DEMO_FRAME if plan.demo == Some(Demo::Build) => {
            stockpile.wood += DEMO_EXTRA_WOOD;
            let pawns: Vec<Entity> = units
                .iter()
                .filter(|(_, kind, team, _)| **kind == UnitKind::Pawn && **team == Team::Player)
                .map(|(e, ..)| e)
                .collect();
            let (first, rest) = pawns.split_at(pawns.len().min(2));
            orders.write(Order {
                units: first.to_vec(),
                kind: OrderKind::Build {
                    kind: BuildingKind::House,
                    tile: DEMO_HOUSE_TILE,
                },
            });
            orders.write(Order {
                units: rest.to_vec(),
                kind: OrderKind::Build {
                    kind: BuildingKind::Barracks,
                    tile: DEMO_BARRACKS_TILE,
                },
            });
            if let Some((castle, _)) = buildings
                .iter()
                .find(|(_, b)| b.kind == BuildingKind::Castle)
            {
                commands.entity(castle).insert(Selected);
                for _ in 0..2 {
                    orders.write(Order {
                        units: Vec::new(),
                        kind: OrderKind::Train {
                            building: castle,
                            unit: UnitKind::Pawn,
                        },
                    });
                }
                orders.write(Order {
                    units: Vec::new(),
                    kind: OrderKind::SetRallyPoint {
                        building: castle,
                        point: tile_to_world(6.0, 6.0),
                    },
                });
            }
        }
        DEMO_FRAME if plan.demo == Some(Demo::Move) => {
            let mut pawn_index = 0;
            for (entity, kind, _, transform) in units.iter().filter(|u| *u.2 == Team::Player) {
                match kind {
                    UnitKind::Warrior | UnitKind::Lancer | UnitKind::Archer | UnitKind::Monk => {
                        commands.entity(entity).insert(Selected);
                    }
                    UnitKind::Pawn => {
                        let wanted = DEMO_GATHER_ORDER[pawn_index % DEMO_GATHER_ORDER.len()];
                        pawn_index += 1;
                        let candidates = sources
                            .iter()
                            .filter(|(_, source, _)| source.kind == wanted)
                            .map(|(e, _, t)| (e, t.translation.truncate()));
                        if let Some(source) = nearest_within(
                            transform.translation.truncate(),
                            f32::INFINITY,
                            candidates,
                        ) {
                            orders.write(Order {
                                units: vec![entity],
                                kind: OrderKind::Gather(source),
                            });
                        }
                    }
                }
            }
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

fn stage_siege_demo(
    mut commands: Commands,
    plan: Res<ScreenshotPlan>,
    mut grid: ResMut<Grid>,
    balance: Res<Balance>,
    units: Query<(Entity, &Team), With<crate::units::Unit>>,
) {
    if plan.frame != COMBAT_DEMO_FRAME {
        return;
    }
    let layout: Vec<(BuildingKind, IVec2)> = match plan.demo {
        Some(Demo::Siege) => SIEGE_HOUSES
            .iter()
            .map(|tile| (BuildingKind::House, *tile))
            .collect(),
        Some(Demo::SiegeWalled) => {
            for (entity, team) in &units {
                if *team == Team::Player {
                    commands.entity(entity).despawn();
                }
            }
            WALLED_HOUSES.to_vec()
        }
        _ => return,
    };
    for (i, (kind, tile)) in layout.into_iter().enumerate() {
        let building = spawn_building(&mut commands, &mut grid, &balance, kind, tile, i);
        let max = balance.building(kind).max_health;
        let current = match (plan.demo, i) {
            (Some(Demo::Siege), 0) => max * SIEGE_WOUNDED_FRACTION,
            (Some(Demo::SiegeWalled), 4) => WALLED_WEAK_HEALTH,
            _ => max,
        };
        commands.entity(building).insert(Health { current, max });
    }
    let center = tile_to_world(SIEGE_ENEMY_TILE.0, SIEGE_ENEMY_TILE.1);
    spawn_mixed(
        &mut commands,
        Team::Enemy,
        Faction::Red,
        center,
        &SIEGE_ENEMIES,
    );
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
