use bevy::prelude::*;

use crate::board::Lot;
use crate::ui::hand_reveal::{CardPose, FLIP_SECS, Flourish, burst_at, reveal_end, reveal_pose};

const CHEST: [Flourish; 1] = [Flourish::Legendary];

pub fn chest_pose(elapsed: f32) -> CardPose {
    reveal_pose(&CHEST, 0, elapsed)
}

pub fn gifts_start() -> f32 {
    burst_at(&CHEST, 0) + FLIP_SECS
}

pub fn gift_pose(count: usize, index: usize, elapsed: f32) -> CardPose {
    reveal_pose(
        &vec![Flourish::Golden; count],
        index,
        elapsed - gifts_start(),
    )
}

pub fn opening_secs(count: usize) -> f32 {
    gifts_start() + reveal_end(&vec![Flourish::Golden; count])
}

#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct ArkReveal {
    lots: Vec<Lot>,
    opened_at: Option<f32>,
}

impl ArkReveal {
    pub fn settled(lots: Vec<Lot>) -> Self {
        Self {
            lots,
            opened_at: None,
        }
    }

    pub fn observe(&mut self, lots: Vec<Lot>, now: f32) {
        if self.lots != lots {
            self.opened_at = (!lots.is_empty()).then_some(now);
            self.lots = lots;
        }
    }

    pub fn skip(&mut self) {
        self.opened_at = None;
    }

    fn elapsed(&self, now: f32) -> f32 {
        self.opened_at
            .map_or(f32::INFINITY, |opened_at| now - opened_at)
    }

    pub fn animating(&self, now: f32) -> bool {
        self.elapsed(now) <= opening_secs(self.lots.len())
    }

    pub fn chest_closed(&self, now: f32) -> bool {
        self.elapsed(now) < gifts_start()
    }

    pub fn chest(&self, now: f32) -> CardPose {
        if self.animating(now) {
            chest_pose(self.elapsed(now))
        } else {
            CardPose::SETTLED
        }
    }

    pub fn gift(&self, lot: Lot, now: f32) -> CardPose {
        let index = self.lots.iter().position(|shown| *shown == lot);
        match index {
            Some(index) if self.animating(now) => {
                gift_pose(self.lots.len(), index, self.elapsed(now))
            }
            _ => CardPose::SETTLED,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lots(count: usize) -> Vec<Lot> {
        (0..count as i32).map(|x| Lot::new(x, 0)).collect()
    }

    #[test]
    fn the_chest_trembles_bursts_in_a_beam_and_only_then_the_gifts_turn() {
        let burst = burst_at(&CHEST, 0);
        assert!(chest_pose(burst / 2.0).tremor > 0.0);
        assert_eq!(chest_pose(burst / 2.0).beam, 0.0);
        assert!(chest_pose(burst + 0.01).beam > 0.9);
        for count in [1, 3, 5] {
            for index in 0..count {
                assert_eq!(gift_pose(count, index, gifts_start()), CardPose::FACE_DOWN);
            }
        }
    }

    #[test]
    fn the_gifts_turn_one_at_a_time_and_more_gifts_take_longer() {
        for count in [1, 3, 5] {
            let face_up_at = |index: usize| {
                (0..1_000)
                    .map(|step| step as f32 * 0.01)
                    .find(|elapsed| gift_pose(count, index, *elapsed).face_up())
                    .expect("vira")
            };
            let turns: Vec<f32> = (0..count).map(face_up_at).collect();
            assert!(turns.is_sorted_by(|before, after| before < after));
            assert!(turns.iter().all(|turn| *turn < opening_secs(count)));
        }
        assert!(opening_secs(1) < opening_secs(3) && opening_secs(3) < opening_secs(5));
        assert!(opening_secs(5) < 6.0);
    }

    #[test]
    fn the_same_ark_does_not_open_twice_and_a_touch_skips_to_the_end() {
        let mut reveal = ArkReveal::default();
        assert!(!reveal.animating(1.0));
        reveal.observe(lots(3), 10.0);
        assert!(reveal.chest_closed(10.1) && reveal.animating(10.1));
        reveal.observe(lots(3), 12.0);
        assert!(!reveal.chest_closed(12.0));
        assert!(!reveal.gift(Lot::new(2, 0), 12.0).face_up());
        reveal.skip();
        assert!(!reveal.animating(12.0));
        assert!(reveal.gift(Lot::new(2, 0), 12.0).face_up());
        reveal.observe(Vec::new(), 13.0);
        assert!(!reveal.animating(13.0));
        reveal.observe(lots(3), 14.0);
        assert!(reveal.chest_closed(14.1));
    }
}
