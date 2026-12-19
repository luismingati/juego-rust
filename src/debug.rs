use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::window::PrimaryWindow;

use crate::camera::MainCamera;
use crate::economy::{ResourceKind, Source, nearest_within};
use crate::map::{TILE, tile_to_world};
use crate::orders::{Order, OrderKind};
use crate::selection::{Selected, cursor_world};
use crate::units::{Faction, Team, UnitKind, spawn_unit};

pub struct DebugPlugin;

impl Plugin for DebugPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, spawn_squad_at_cursor);
        let Ok(path) = std::env::var("JUEGO_SCREENSHOT") else {
            return;
        };
        let demo = match std::env::var("JUEGO_DEMO").as_deref() {
            Ok("combat") => Some(Demo::Combat),
            Ok("units") => Some(Demo::Units),
            Ok(_) => Some(Demo::Move),
            Err(_) => None,
        };
        let capture_frame = std::env::var("JUEGO_CAPTURE_FRAME")
            .ok()
            .and_then(|f| f.parse().ok())
            .unwrap_or(DEFAULT_CAPTURE_FRAME);
        let zoom = std::env::var("JUEGO_ZOOM")
            .ok()
            .and_then(|z| z.parse().ok());
        app.insert_resource(ScreenshotPlan {
            path,
            demo,
            zoom,
            capture_frame,
            frame: 0,
        })
        .add_systems(Update, run_screenshot_plan);
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Demo {
    Move,
    Combat,
    Units,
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

fn run_screenshot_plan(
    mut commands: Commands,
    mut plan: ResMut<ScreenshotPlan>,
    units: Query<(Entity, &UnitKind, &Team, &Transform)>,
    sources: Query<(Entity, &Source, &Transform)>,
    mut projection: Single<&mut Projection, With<MainCamera>>,
    mut exit: MessageWriter<AppExit>,
    mut orders: MessageWriter<Order>,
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
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(plan.path.clone()));
        }
        frame if frame == plan.capture_frame + EXIT_DELAY => {
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}
