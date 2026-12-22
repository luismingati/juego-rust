use bevy::prelude::*;

use crate::cards::hand::Hand;
use crate::cards::{CardId, Rarity, card_def};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flourish {
    Plain,
    Golden,
    Legendary,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardSide {
    Back,
    Front,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CardPose {
    pub side: CardSide,
    pub flip: f32,
    pub glow: f32,
    pub tremor: f32,
    pub beam: f32,
}

impl CardPose {
    pub const FACE_DOWN: Self = Self {
        side: CardSide::Back,
        flip: 1.0,
        glow: 0.0,
        tremor: 0.0,
        beam: 0.0,
    };

    pub const SETTLED: Self = Self {
        side: CardSide::Front,
        flip: 1.0,
        glow: 1.0,
        tremor: 0.0,
        beam: 0.0,
    };

    pub fn face_up(&self) -> bool {
        self.side == CardSide::Front && self.flip >= 1.0
    }
}

pub fn is_new_hand(previous: &Hand, current: &Hand) -> bool {
    if previous.rerolls != current.rerolls {
        return true;
    }
    current.slots.iter().enumerate().any(|(index, slot)| {
        slot.is_some() && previous.slots.get(index).copied().flatten() != *slot
    })
}

pub fn flourish(card: CardId) -> Flourish {
    match card_def(card).rarity {
        Rarity::Legendary => Flourish::Legendary,
        Rarity::Rare => Flourish::Golden,
        Rarity::Common | Rarity::Uncommon => Flourish::Plain,
    }
}

pub fn hand_flourishes(hand: &Hand) -> Vec<Flourish> {
    hand.slots
        .iter()
        .map(|slot| slot.map_or(Flourish::Plain, |card| flourish(card.id)))
        .collect()
}

pub fn kept_slots(previous: &Hand, current: &Hand) -> Vec<bool> {
    let rerolled = previous.rerolls != current.rerolls;
    current
        .slots
        .iter()
        .map(|slot| {
            slot.is_some_and(|card| {
                rerolled
                    && flourish(card.id) == Flourish::Legendary
                    && previous.cards().any(|old| old == card)
            })
        })
        .collect()
}

#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct HandReveal {
    shown: Hand,
    kept: Vec<bool>,
    opened_at: Option<f32>,
}

impl HandReveal {
    pub fn settled(hand: &Hand) -> Self {
        Self {
            shown: hand.clone(),
            kept: Vec::new(),
            opened_at: None,
        }
    }

    pub fn opened(hand: &Hand, now: f32) -> Self {
        Self {
            shown: hand.clone(),
            kept: Vec::new(),
            opened_at: Some(now),
        }
    }

    pub fn observe(&mut self, hand: &Hand, now: f32) {
        if is_new_hand(&self.shown, hand) {
            self.kept = kept_slots(&self.shown, hand);
            self.opened_at = Some(now);
        }
        self.shown = hand.clone();
    }

    pub fn follow(&mut self, hand: &Hand) {
        self.shown = hand.clone();
    }

    fn is_kept(&self, index: usize) -> bool {
        self.kept.get(index).copied().unwrap_or(false)
    }

    fn revealing(&self) -> Vec<Flourish> {
        hand_flourishes(&self.shown)
            .into_iter()
            .enumerate()
            .filter(|(index, _)| !self.is_kept(*index))
            .map(|(_, flourish)| flourish)
            .collect()
    }

    fn reveal_index(&self, index: usize) -> usize {
        (0..index).filter(|earlier| !self.is_kept(*earlier)).count()
    }

    pub fn pose(&self, index: usize, now: f32) -> CardPose {
        let flourishes = self.revealing();
        let order = self.reveal_index(index);
        match self.opened_at {
            Some(opened_at) if !self.is_kept(index) && order < flourishes.len() => {
                reveal_pose(&flourishes, order, now - opened_at)
            }
            _ => CardPose::SETTLED,
        }
    }

    pub fn bursts_between(&self, before: f32, now: f32) -> bool {
        let Some(opened_at) = self.opened_at else {
            return false;
        };
        let flourishes = self.revealing();
        (0..flourishes.len())
            .filter(|index| flourishes[*index] == Flourish::Legendary)
            .map(|index| opened_at + burst_at(&flourishes, index))
            .any(|burst| before < burst && burst <= now)
    }

    pub fn animating(&self, now: f32) -> bool {
        self.opened_at
            .is_some_and(|opened_at| now - opened_at <= reveal_end(&self.revealing()))
    }
}

pub const FIRST_FLIP_AT: f32 = 0.15;
pub const FLIP_STAGGER: f32 = 0.4;
pub const FLIP_SECS: f32 = 0.45;
pub const PULSE_SECS: f32 = 0.7;
pub const PULSE_PEAK: f32 = 1.2;
pub const PULSE_BEATS: f32 = 2.0;
pub const SUSPENSE_SECS: f32 = 0.7;
pub const BEAM_SECS: f32 = 1.1;

pub fn burst_at(flourishes: &[Flourish], index: usize) -> f32 {
    flip_start(flourishes, index) + FLIP_SECS / 2.0
}

pub fn flip_start(flourishes: &[Flourish], index: usize) -> f32 {
    let legendary = flourishes[index] == Flourish::Legendary;
    let rank = flourishes[..index]
        .iter()
        .filter(|other| (**other == Flourish::Legendary) == legendary)
        .count();
    let staggered = FIRST_FLIP_AT + FLIP_STAGGER * rank as f32;
    if legendary {
        suspense_start(flourishes) + SUSPENSE_SECS + staggered - FIRST_FLIP_AT
    } else {
        staggered
    }
}

fn suspense_start(flourishes: &[Flourish]) -> f32 {
    let ordinary = flourishes
        .iter()
        .filter(|flourish| **flourish != Flourish::Legendary)
        .count();
    match ordinary {
        0 => FIRST_FLIP_AT,
        count => FIRST_FLIP_AT + FLIP_STAGGER * (count - 1) as f32 + FLIP_SECS,
    }
}

pub fn reveal_end(flourishes: &[Flourish]) -> f32 {
    (0..flourishes.len())
        .map(|index| {
            let settle = match flourishes[index] {
                Flourish::Plain => 0.0,
                Flourish::Golden => PULSE_SECS,
                Flourish::Legendary => PULSE_SECS.max(BEAM_SECS - FLIP_SECS / 2.0),
            };
            flip_start(flourishes, index) + FLIP_SECS + settle
        })
        .fold(0.0, f32::max)
}

pub fn reveal_pose(flourishes: &[Flourish], index: usize, elapsed: f32) -> CardPose {
    let flourish = flourishes[index];
    let since_flip = elapsed - flip_start(flourishes, index);
    if since_flip < 0.0 {
        return CardPose {
            tremor: suspense_tremor(flourishes, flourish, elapsed),
            ..CardPose::FACE_DOWN
        };
    }
    let half = FLIP_SECS / 2.0;
    if since_flip < half {
        return CardPose {
            flip: 1.0 - since_flip / half,
            ..CardPose::FACE_DOWN
        };
    }
    let beam = beam_strength(flourish, since_flip - half);
    if since_flip < FLIP_SECS {
        return CardPose {
            flip: (since_flip - half) / half,
            beam,
            ..CardPose::SETTLED
        };
    }
    CardPose {
        glow: settling_glow(flourish, since_flip - FLIP_SECS),
        beam,
        ..CardPose::SETTLED
    }
}

fn beam_strength(flourish: Flourish, since_burst: f32) -> f32 {
    if flourish != Flourish::Legendary || since_burst >= BEAM_SECS {
        return 0.0;
    }
    1.0 - since_burst / BEAM_SECS
}

fn suspense_tremor(flourishes: &[Flourish], flourish: Flourish, elapsed: f32) -> f32 {
    let suspense = suspense_start(flourishes);
    if flourish != Flourish::Legendary || elapsed < suspense {
        return 0.0;
    }
    ((elapsed - suspense) / SUSPENSE_SECS).min(1.0)
}

fn settling_glow(flourish: Flourish, since_face_up: f32) -> f32 {
    if flourish == Flourish::Plain || since_face_up >= PULSE_SECS {
        return 1.0;
    }
    let progress = since_face_up / PULSE_SECS;
    let beat = 0.5 - 0.5 * (std::f32::consts::TAU * PULSE_BEATS * progress).cos();
    1.0 + PULSE_PEAK * (1.0 - progress) * beat
}

const TREMOR_PX: f32 = 3.0;
const TREMOR_RATE: f32 = 55.0;

pub fn pose_transform(pose: CardPose, now: f32) -> UiTransform {
    let shake = pose.tremor * TREMOR_PX * (now * TREMOR_RATE).sin();
    UiTransform {
        translation: Val2::px(shake, 0.0),
        scale: Vec2::new(pose.flip, 1.0),
        ..default()
    }
}

pub fn back_display(pose: CardPose) -> Display {
    match pose.side {
        CardSide::Back => Display::Flex,
        CardSide::Front => Display::None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAIN_HAND: [Flourish; 3] = [Flourish::Plain; 3];

    fn hand(cards: &[CardId]) -> Hand {
        Hand::dealt(cards.to_vec())
    }

    #[test]
    fn rare_cards_get_the_golden_flourish() {
        assert_eq!(flourish(CardId::Graveyard), Flourish::Golden);
        assert_eq!(flourish(CardId::MartyrLegion), Flourish::Legendary);
        assert_eq!(flourish(CardId::Barracks), Flourish::Plain);
    }

    #[test]
    fn rebuilding_the_same_hand_keeps_the_reveal_going() {
        let dealt = hand(&[CardId::Tower, CardId::Barracks, CardId::Forge]);
        let mut reveal = HandReveal::settled(&Hand::default());
        reveal.observe(&dealt, 10.0);
        let mut played = dealt.clone();
        played.slots[0] = None;
        reveal.observe(&played, 10.3);
        reveal.observe(&played, 10.5);
        assert_eq!(reveal.pose(2, 10.5), reveal_pose(&PLAIN_HAND, 2, 0.5));
        assert!(reveal.animating(10.5));
        assert!(!reveal.animating(10.0 + reveal_end(&PLAIN_HAND) + 0.01));
        assert_eq!(reveal.pose(2, 20.0), CardPose::SETTLED);
    }

    #[test]
    fn a_settled_hand_shows_its_cards_face_up() {
        let dealt = hand(&[CardId::Tower, CardId::Barracks, CardId::Forge]);
        let mut reveal = HandReveal::settled(&dealt);
        reveal.observe(&dealt, 3.0);
        assert_eq!(reveal.pose(0, 3.0), CardPose::SETTLED);
        assert!(!reveal.animating(3.0));
    }

    #[test]
    fn a_hand_dealt_for_a_new_round_is_new() {
        let discarded = Hand::default();
        let dealt = hand(&[CardId::Tower, CardId::Barracks, CardId::Forge]);
        assert!(is_new_hand(&discarded, &dealt));
    }

    #[test]
    fn a_reroll_is_new_even_with_the_same_cards() {
        let first = hand(&[CardId::Tower, CardId::Barracks, CardId::Forge]);
        let rerolled = Hand {
            rerolls: 1,
            ..first.clone()
        };
        assert!(is_new_hand(&first, &rerolled));
        let other = hand(&[CardId::Market, CardId::Barracks, CardId::Forge]);
        assert!(is_new_hand(&first, &other));
    }

    #[test]
    fn playing_or_discarding_cards_is_not_a_new_hand() {
        let first = hand(&[CardId::Tower, CardId::Barracks, CardId::Forge]);
        let mut played = first.clone();
        played.slots[1] = None;
        assert!(!is_new_hand(&first, &played));
        assert!(!is_new_hand(&first, &first));
        let mut discarded = first.clone();
        discarded.slots.clear();
        assert!(!is_new_hand(&first, &discarded));
    }

    #[test]
    fn a_new_hand_starts_face_down_and_ends_face_up() {
        for index in 0..3 {
            assert_eq!(reveal_pose(&PLAIN_HAND, index, 0.0), CardPose::FACE_DOWN);
            assert_eq!(reveal_pose(&PLAIN_HAND, index, 10.0), CardPose::SETTLED);
        }
    }

    #[test]
    fn cards_flip_one_at_a_time_from_left_to_right() {
        let elapsed = FIRST_FLIP_AT + FLIP_STAGGER + FLIP_SECS;
        assert!(reveal_pose(&PLAIN_HAND, 0, elapsed).face_up());
        assert!(reveal_pose(&PLAIN_HAND, 1, elapsed).face_up());
        assert_eq!(reveal_pose(&PLAIN_HAND, 2, elapsed).side, CardSide::Back);
        let early = FIRST_FLIP_AT + FLIP_SECS;
        assert!(reveal_pose(&PLAIN_HAND, 0, early).face_up());
        assert_eq!(reveal_pose(&PLAIN_HAND, 1, early).side, CardSide::Back);
    }

    #[test]
    fn a_flip_shrinks_the_back_then_grows_the_front() {
        let start = flip_start(&PLAIN_HAND, 1);
        let quarter = reveal_pose(&PLAIN_HAND, 1, start + FLIP_SECS * 0.25);
        assert_eq!(quarter.side, CardSide::Back);
        assert!((quarter.flip - 0.5).abs() < 1e-4);
        let three_quarters = reveal_pose(&PLAIN_HAND, 1, start + FLIP_SECS * 0.75);
        assert_eq!(three_quarters.side, CardSide::Front);
        assert!((three_quarters.flip - 0.5).abs() < 1e-4);
        assert!(!three_quarters.face_up());
    }

    #[test]
    fn a_hand_of_three_reveals_in_about_a_second_and_a_half() {
        let end = reveal_end(&PLAIN_HAND);
        assert!((1.2..=1.7).contains(&end), "{end}");
        let with_rare = reveal_end(&[Flourish::Plain, Flourish::Plain, Flourish::Golden]);
        assert!(with_rare > end && with_rare <= 2.2, "{with_rare}");
    }

    #[test]
    fn a_golden_card_pulses_and_then_settles_on_the_normal_glow() {
        let hand = [Flourish::Plain, Flourish::Golden, Flourish::Plain];
        let face_up = flip_start(&hand, 1) + FLIP_SECS;
        assert_eq!(reveal_pose(&hand, 1, face_up).glow, 1.0);
        let peak = reveal_pose(&hand, 1, face_up + PULSE_SECS / (2.0 * PULSE_BEATS));
        assert!(peak.glow > 1.5, "{}", peak.glow);
        assert_eq!(reveal_pose(&hand, 1, face_up + PULSE_SECS).glow, 1.0);
        let plain_face_up = flip_start(&hand, 0) + FLIP_SECS;
        for step in 0..10 {
            let elapsed = plain_face_up + PULSE_SECS * step as f32 / 10.0;
            assert_eq!(reveal_pose(&hand, 0, elapsed).glow, 1.0);
        }
    }

    #[test]
    fn a_face_down_card_has_no_glow() {
        let hand = [Flourish::Golden; 3];
        assert_eq!(reveal_pose(&hand, 2, 0.0).glow, 0.0);
    }

    #[test]
    fn a_purple_beam_bursts_from_the_legendary_as_it_turns_face_up() {
        let hand = [Flourish::Plain, Flourish::Golden, Flourish::Legendary];
        let burst = burst_at(&hand, 2);
        assert_eq!(reveal_pose(&hand, 2, burst - 0.01).beam, 0.0);
        assert!(reveal_pose(&hand, 2, burst + 0.01).beam > 0.9);
        assert!(reveal_pose(&hand, 2, burst + BEAM_SECS / 2.0).beam > 0.0);
        assert_eq!(reveal_pose(&hand, 2, burst + BEAM_SECS + 0.01).beam, 0.0);
        for elapsed in [0.0, 0.5, 1.0, burst + 0.01] {
            assert_eq!(reveal_pose(&hand, 1, elapsed).beam, 0.0);
        }
        assert!(reveal_end(&hand) >= burst + BEAM_SECS);
    }

    #[test]
    fn the_camera_shakes_once_when_the_legendary_bursts() {
        let dealt = hand(&[
            CardId::Tower,
            CardId::Barracks,
            CardId::Forge,
            CardId::MartyrLegion,
        ]);
        let reveal = HandReveal::opened(&dealt, 10.0);
        let burst = 10.0 + burst_at(&hand_flourishes(&dealt), 3);
        assert!(!reveal.bursts_between(10.0, burst - 0.01));
        assert!(reveal.bursts_between(burst - 0.01, burst + 0.01));
        assert!(!reveal.bursts_between(burst + 0.01, burst + 1.0));
        let plain = HandReveal::opened(&hand(&[CardId::Tower, CardId::Forge]), 10.0);
        assert!(!plain.bursts_between(0.0, 100.0));
        assert!(!HandReveal::settled(&dealt).bursts_between(0.0, 100.0));
    }

    #[test]
    fn a_legendary_kept_through_a_reroll_stays_face_up_while_the_new_cards_flip() {
        let dealt = hand(&[
            CardId::Tower,
            CardId::Barracks,
            CardId::Forge,
            CardId::MartyrLegion,
        ]);
        let mut reveal = HandReveal::settled(&dealt);
        let rerolled = Hand {
            rerolls: 1,
            ..hand(&[
                CardId::Market,
                CardId::Archery,
                CardId::Tower,
                CardId::MartyrLegion,
            ])
        };
        reveal.observe(&rerolled, 10.0);
        assert_eq!(reveal.pose(3, 10.0), CardPose::SETTLED);
        assert_eq!(reveal.pose(0, 10.0), CardPose::FACE_DOWN);
        assert!(!reveal.bursts_between(0.0, 100.0));
        assert!(reveal.animating(10.0));
        assert!(!reveal.animating(10.0 + reveal_end(&PLAIN_HAND) + 0.01));
        assert_eq!(reveal.pose(2, 10.5), reveal_pose(&PLAIN_HAND, 2, 0.5),);
    }

    #[test]
    fn a_legendary_offered_in_a_new_round_still_bursts() {
        let mut reveal = HandReveal::settled(&Hand::default());
        let dealt = hand(&[
            CardId::Tower,
            CardId::Barracks,
            CardId::Forge,
            CardId::MartyrLegion,
        ]);
        reveal.observe(&dealt, 10.0);
        assert_eq!(reveal.pose(3, 10.0), CardPose::FACE_DOWN);
        assert!(reveal.bursts_between(0.0, 100.0));
    }

    #[test]
    fn the_legendary_flips_last_after_a_trembling_pause() {
        let hand = [
            Flourish::Plain,
            Flourish::Legendary,
            Flourish::Golden,
            Flourish::Plain,
        ];
        let last_ordinary = flip_start(&hand, 3) + FLIP_SECS;
        assert!((flip_start(&hand, 2) - (FIRST_FLIP_AT + FLIP_STAGGER)).abs() < 1e-4);
        assert!((flip_start(&hand, 1) - (last_ordinary + SUSPENSE_SECS)).abs() < 1e-4);
        assert_eq!(reveal_pose(&hand, 1, last_ordinary - 0.05).tremor, 0.0);
        let pause = reveal_pose(&hand, 1, last_ordinary + SUSPENSE_SECS / 2.0);
        assert_eq!(pause.side, CardSide::Back);
        assert!(pause.tremor > 0.0);
        assert_eq!(reveal_pose(&hand, 3, last_ordinary + 0.1).tremor, 0.0);
        let flipped = flip_start(&hand, 1) + FLIP_SECS;
        assert!(reveal_pose(&hand, 1, flipped).face_up());
        assert_eq!(reveal_pose(&hand, 1, flipped).tremor, 0.0);
        assert!(reveal_pose(&hand, 1, flipped + 0.1).glow > 1.0);
        assert!(reveal_end(&hand) >= flipped + PULSE_SECS);
    }
}
