use bevy::prelude::*;

#[derive(Resource, Clone, Debug)]
pub struct GameRng {
    state: u64,
}

impl GameRng {
    pub fn seeded(seed: u64) -> Self {
        Self { state: seed }
    }

    pub fn from_clock() -> Self {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0);
        Self::seeded(nanos)
    }

    pub fn branch(&self, salt: u64) -> Self {
        Self::seeded(self.state ^ salt)
    }

    pub fn forked(&self) -> Self {
        Self::seeded(!self.clone().next_u64())
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    pub fn next_f32(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }

    pub fn below(&mut self, bound: usize) -> usize {
        if bound == 0 {
            return 0;
        }
        (self.next_u64() % bound as u64) as usize
    }

    pub fn weighted_index(&mut self, weights: &[f32]) -> Option<usize> {
        let total: f32 = weights.iter().filter(|w| **w > 0.0).sum();
        if total <= 0.0 {
            return None;
        }
        let mut roll = self.next_f32() * total;
        for (i, w) in weights.iter().enumerate() {
            if *w <= 0.0 {
                continue;
            }
            if roll < *w {
                return Some(i);
            }
            roll -= w;
        }
        weights.iter().rposition(|w| *w > 0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_same_sequence() {
        let mut a = GameRng::seeded(7);
        let mut b = GameRng::seeded(7);
        let xs: Vec<u64> = (0..5).map(|_| a.next_u64()).collect();
        let ys: Vec<u64> = (0..5).map(|_| b.next_u64()).collect();
        assert_eq!(xs, ys);
    }

    #[test]
    fn a_fork_draws_its_own_sequence_and_leaves_the_source_alone() {
        let mut source = GameRng::seeded(7);
        let mut fork = source.forked();
        assert_ne!(fork.next_u64(), GameRng::seeded(7).next_u64());
        assert_eq!(source.next_u64(), GameRng::seeded(7).next_u64());
    }

    #[test]
    fn different_seeds_differ() {
        assert_ne!(GameRng::seeded(1).next_u64(), GameRng::seeded(2).next_u64());
    }

    #[test]
    fn a_branch_depends_on_the_seed_without_moving_the_main_sequence() {
        let mut main = GameRng::seeded(7);
        let mut branch = main.branch(3);
        assert_eq!(branch.next_u64(), main.branch(3).next_u64());
        assert_ne!(branch.next_u64(), GameRng::seeded(8).branch(3).next_u64());
        assert_eq!(main.next_u64(), GameRng::seeded(7).next_u64());
    }

    #[test]
    fn floats_are_in_unit_range() {
        let mut rng = GameRng::seeded(3);
        for _ in 0..1000 {
            let x = rng.next_f32();
            assert!((0.0..1.0).contains(&x));
        }
    }

    #[test]
    fn weighted_index_skips_zero_weights() {
        let mut rng = GameRng::seeded(9);
        for _ in 0..200 {
            assert_eq!(rng.weighted_index(&[0.0, 1.0, 0.0]), Some(1));
        }
        assert_eq!(rng.weighted_index(&[0.0, 0.0]), None);
    }
}
