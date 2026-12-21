use bevy::prelude::*;

use crate::core::balance::Balance;
use crate::units::battle_cry::BattleCry;
use crate::units::exhaustion::{Exhaustion, ExhaustionBegan};

use super::{Demo, ScreenshotPlan};

const FIGHT_BEFORE_SECS: f32 = 2.0;
const CAPTURE_AFTER_SECS: f32 = 2.2;

pub fn run_exhaustion_demo(
    time: Res<Time<Virtual>>,
    balance: Res<Balance>,
    mut plan: ResMut<ScreenshotPlan>,
    mut cries: MessageReader<BattleCry>,
    mut began: MessageReader<ExhaustionBegan>,
    mut exhaustion: ResMut<Exhaustion>,
    mut capture_at: Local<Option<f32>>,
) {
    if plan.demo != Some(Demo::Exhaustion) {
        return;
    }
    if cries.read().count() > 0 {
        exhaustion.fought_secs = balance.exhaustion.start_secs - FIGHT_BEFORE_SECS;
    }
    if began.read().count() > 0 {
        *capture_at = Some(time.elapsed_secs() + CAPTURE_AFTER_SECS);
    }
    if capture_at.is_some_and(|at| time.elapsed_secs() >= at) && plan.capture_frame > plan.frame {
        plan.capture_frame = plan.frame + 1;
        *capture_at = None;
    }
}
