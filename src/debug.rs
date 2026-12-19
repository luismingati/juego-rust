use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};

use crate::camera::MainCamera;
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
        app.insert_resource(ScreenshotPlan {
            path,
            demo,
            zoom,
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
    frame: u32,
}

const DEMO_FRAME: u32 = 200;
const CAPTURE_FRAME: u32 = 240;
const EXIT_FRAME: u32 = 300;

fn run_screenshot_plan(
    mut commands: Commands,
    mut plan: ResMut<ScreenshotPlan>,
    units: Query<(Entity, &UnitKind, &Transform)>,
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
        DEMO_FRAME if plan.demo => {
            for (entity, kind, transform) in &units {
                match kind {
                    UnitKind::Warrior => {
                        commands.entity(entity).insert(Selected);
                    }
                    UnitKind::Pawn => {
                        let target = transform.translation.truncate() + Vec2::new(-400.0, 0.0);
                        orders.write(Order {
                            units: vec![entity],
                            kind: OrderKind::Move(target),
                        });
                    }
                }
            }
        }
        CAPTURE_FRAME => {
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(plan.path.clone()));
        }
        EXIT_FRAME => {
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}
