use bevy::prelude::*;

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct TroopStrength(pub f32);

pub fn strength_of(strength: Option<&TroopStrength>) -> f32 {
    strength.map_or(1.0, |strength| strength.0)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Muster {
    pub size: u32,
    pub strength: f32,
}

fn below_one_troop(size: u32, pool: u32, total: u64) -> bool {
    u64::from(size) * u64::from(pool) < total
}

fn capped_sizes(requested: &[u32], cap: u32) -> Vec<u32> {
    let mut total: u64 = requested.iter().copied().map(u64::from).sum();
    if total <= u64::from(cap) {
        return requested.to_vec();
    }
    let mut sizes = vec![0; requested.len()];
    let mut pool = cap;
    let mut waiting: Vec<usize> = (0..requested.len())
        .filter(|index| requested[*index] > 0)
        .collect();
    waiting.sort_by_key(|index| requested[*index]);
    let mut lone = 0;
    while lone < waiting.len() && pool > 0 && below_one_troop(requested[waiting[lone]], pool, total)
    {
        sizes[waiting[lone]] = 1;
        pool -= 1;
        total -= u64::from(requested[waiting[lone]]);
        lone += 1;
    }
    waiting.drain(..lone);
    let mut left = pool;
    for index in &waiting {
        let share = u64::from(requested[*index]) * u64::from(pool) / total;
        sizes[*index] = share as u32;
        left -= share as u32;
    }
    let remainder = |index: usize| u64::from(requested[index]) * u64::from(pool) % total;
    waiting.sort_by_key(|index| {
        (
            std::cmp::Reverse((remainder(*index), requested[*index])),
            *index,
        )
    });
    for index in waiting.into_iter().take(left as usize) {
        sizes[index] += 1;
    }
    sizes
}

pub fn mustered(requested: &[u32], cap: u32) -> Vec<Muster> {
    capped_sizes(requested, cap)
        .into_iter()
        .zip(requested)
        .map(|(size, wanted)| Muster {
            size,
            strength: match size {
                0 => 1.0,
                _ => *wanted as f32 / size as f32,
            },
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sizes(requested: &[u32], cap: u32) -> Vec<u32> {
        mustered(requested, cap)
            .into_iter()
            .map(|squad| squad.size)
            .collect()
    }

    #[test]
    fn below_the_cap_nothing_changes() {
        for squad in mustered(&[100, 0, 150], 250) {
            assert_eq!(squad.strength, 1.0);
        }
        assert_eq!(sizes(&[100, 0, 150], 250), [100, 0, 150]);
    }

    #[test]
    fn five_hundred_troops_enter_as_half_with_twice_the_strength() {
        let squads = mustered(&[200, 100, 150, 50], 250);
        assert_eq!(squads.iter().map(|squad| squad.size).sum::<u32>(), 250);
        assert!(squads.iter().all(|squad| squad.strength == 2.0));
        assert_eq!(sizes(&[200, 100, 150, 50], 250), [100, 50, 75, 25]);
    }

    #[test]
    fn uneven_shares_fill_the_cap_and_keep_the_whole_force() {
        let requested = [101, 77, 200];
        let squads = mustered(&requested, 250);
        assert_eq!(squads.iter().map(|squad| squad.size).sum::<u32>(), 250);
        for (squad, wanted) in squads.iter().zip(requested) {
            assert!((squad.size as f32 * squad.strength - wanted as f32).abs() < 1e-2);
        }
    }

    #[test]
    fn small_squads_beside_a_huge_one_keep_at_least_one_troop() {
        let mut requested = vec![1; 24];
        requested.push(10_000);
        let shares = sizes(&requested, 250);
        assert_eq!(shares[..24], [1; 24]);
        assert_eq!(shares[24], 226);
    }

    #[test]
    fn the_order_of_the_squads_does_not_matter() {
        let requested = [7, 333, 21, 90, 4];
        let mut reversed = requested;
        reversed.reverse();
        let mut shares = sizes(&reversed, 250);
        shares.reverse();
        assert_eq!(shares, sizes(&requested, 250));
    }

    #[test]
    fn equal_squads_differ_by_a_single_troop_at_most() {
        assert_eq!(sizes(&[100, 100, 100], 250), [84, 83, 83]);
    }

    #[test]
    fn a_cap_smaller_than_the_number_of_squads_is_never_passed() {
        assert_eq!(sizes(&[5, 5, 5], 2).iter().sum::<u32>(), 2);
        assert_eq!(sizes(&[5, 5], 0), [0, 0]);
    }
}
