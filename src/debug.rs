use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};

use crate::camera::MainCamera;
use crate::economy::{ResourceKind, Source, nearest_within};
use crate::orders::{Order, OrderKind};
use crate::selection::Selected;
use crate::units::UnitKind;

pub struct DebugPlugin;

impl Plugin for DebugPlugin {
    fn build(&self, app: &mut App) {
        let Ok(path) = std::env::var("JUEGO_SCREENSHOT") else {
            return;
        };
        let demo = std::env::var("JUEGO_DEMO").is_ok();
        let zoom = std::env::var("JUEGO_ZOOM")
            .ok()
            .and_then(|z| z.parse().ok());
        let capture_frame = std::env::var("JUEGO_CAPTURE_FRAME")
            .ok()
            .and_then(|f| f.parse().ok())
            .unwrap_or(DEFAULT_CAPTURE_FRAME);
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

#[derive(Resource)]
struct ScreenshotPlan {
    path: String,
    demo: bool,
    zoom: Option<f32>,
    capture_frame: u32,
    frame: u32,
}

const DEMO_FRAME: u32 = 200;
const DEFAULT_CAPTURE_FRAME: u32 = 240;
const EXIT_DELAY: u32 = 60;
const DEMO_GATHER_ORDER: [ResourceKind; 3] =
    [ResourceKind::Gold, ResourceKind::Wood, ResourceKind::Meat];

fn run_screenshot_plan(
    mut commands: Commands,
    mut plan: ResMut<ScreenshotPlan>,
    units: Query<(Entity, &UnitKind, &Transform)>,
    mut projection: Single<&mut Projection, With<MainCamera>>,
    mut exit: MessageWriter<AppExit>,
    mut orders: MessageWriter<Order>,
    sources: Query<(Entity, &Source, &Transform)>,
) {
    plan.frame += 1;
    if let (1, Some(zoom), Projection::Orthographic(ortho)) =
        (plan.frame, plan.zoom, projection.as_mut())
    {
        ortho.scale = zoom;
    }
    match plan.frame {
        DEMO_FRAME if plan.demo => {
            let mut pawn_index = 0;
            for (entity, kind, transform) in &units {
                match kind {
                    UnitKind::Warrior => {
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
