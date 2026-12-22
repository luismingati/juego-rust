use bevy::prelude::*;

use crate::cards::CardId;
use crate::cards::effects::PlayerCards;
use crate::core::balance::Balance;
use crate::core::rng::GameRng;
use crate::rounds::bosses::Boss;
use crate::rounds::calendar::{BossHistory, calendar};
use crate::rounds::embargo::{Embargo, Embargoes};
use crate::rounds::traits::{PermanentTraits, WaveTrait, WaveTraits};
use crate::rounds::waves::plan_wave;
use crate::rounds::{RoundState, WaveSchedule};
use crate::units::combat::Health;

use super::{COMBAT_DEMO_FRAME, Demo, ScreenshotPlan};

const REMATCH_DEMO_ROUND: u32 = 16;
const BOSS_NOTICE_DEMO_ROUND: u32 = 12;
const CROWDED_REMATCH_DEMO_ROUND: u32 = 46;
const CROWDED_NOTICE_DEMO_ROUND: u32 = 43;
const CROWDED_DEMO_LAST_FALL: u32 = 41;
const CROWDED_DEMO_PERMANENT: [WaveTrait; 3] =
    [WaveTrait::Miserly, WaveTrait::Swift, WaveTrait::Profane];
const CROWDED_DEMO_DRAWN: [WaveTrait; 2] = [WaveTrait::Armored, WaveTrait::Vengeful];
const CROWDED_DEMO_POWERS: [CardId; 4] = [
    CardId::ArrowRain,
    CardId::WarCry,
    CardId::DivineHeal,
    CardId::Wildfire,
];
const EMBARGO_NOTICE_DEMO: Embargo = Embargo::OneOfEach;
const REMATCH_DEMO_HEALTH: Health = Health {
    current: 1748.0,
    max: 4600.0,
};
pub fn run_boss_preview_demo(
    plan: Res<ScreenshotPlan>,
    balance: Res<Balance>,
    mut bosses: ResMut<BossHistory>,
    mut round: ResMut<RoundState>,
    mut schedule: ResMut<WaveSchedule>,
    mut permanent: ResMut<PermanentTraits>,
    mut player: ResMut<PlayerCards>,
    mut embargoes: ResMut<Embargoes>,
    mut rng: ResMut<GameRng>,
) {
    if plan.frame != COMBAT_DEMO_FRAME {
        return;
    }
    let mut drawn = WaveTraits::NONE;
    match plan.demo {
        Some(Demo::CrowdedRematch) => {
            bosses.current = Some(Boss::Prophet);
            bosses.survivor = Some(REMATCH_DEMO_HEALTH);
            round.round = CROWDED_REMATCH_DEMO_ROUND;
        }
        Some(Demo::CrowdedNotice | Demo::EmbargoNotice) => {
            bosses.record_fall(CROWDED_DEMO_LAST_FALL);
            bosses.current = Some(Boss::Prophet);
            round.round = CROWDED_NOTICE_DEMO_ROUND;
            drawn = CROWDED_DEMO_DRAWN.into_iter().fold(drawn, WaveTraits::with);
        }
        Some(Demo::Rematch) => {
            bosses.current = Some(Boss::Conqueror);
            bosses.survivor = Some(REMATCH_DEMO_HEALTH);
            round.round = REMATCH_DEMO_ROUND;
        }
        Some(Demo::BossNotice) => {
            bosses.current = Some(Boss::Guardian);
            round.round = BOSS_NOTICE_DEMO_ROUND;
        }
        _ => return,
    }
    if plan.demo == Some(Demo::EmbargoNotice) {
        let due = calendar(round.round, &bosses, &balance.waves).boss_due;
        *embargoes = Embargoes::announced(EMBARGO_NOTICE_DEMO, due);
    }
    if !matches!(plan.demo, Some(Demo::Rematch | Demo::BossNotice)) {
        for wave_trait in CROWDED_DEMO_PERMANENT {
            permanent.add(wave_trait);
        }
        for power in CROWDED_DEMO_POWERS {
            let slots = balance.cards.max_power_slots;
            player.collection.take_power(power, slots);
        }
    }
    let entry = calendar(round.round, &bosses, &balance.waves);
    let wave = plan_wave(entry, &balance.waves, &mut rng).with_traits(drawn);
    schedule.plan = Some(wave.with_permanent_traits(*permanent));
}
