use bevy::prelude::*;

pub const MAX_POPUPS: usize = 30;
pub const MAX_IMPACTS: usize = 30;
pub const DEATH_PRIORITY: f32 = 40.0;
pub const HEAL_PRIORITY: f32 = 1.0;

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct ImpactFx(pub f32);

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Admission {
    pub admitted: Vec<usize>,
    pub evicted: Vec<usize>,
}

pub fn admit(live: &[f32], candidates: &[f32], cap: usize) -> Admission {
    let mut room = cap.saturating_sub(live.len());
    let mut weakest: Vec<usize> = (0..live.len()).collect();
    weakest.sort_by(|a, b| live[*a].total_cmp(&live[*b]));
    let mut weakest = weakest.into_iter().peekable();
    let mut strongest: Vec<usize> = (0..candidates.len()).collect();
    strongest.sort_by(|a, b| candidates[*b].total_cmp(&candidates[*a]));
    let mut admission = Admission::default();
    for candidate in strongest {
        if room > 0 {
            room -= 1;
            admission.admitted.push(candidate);
            continue;
        }
        match weakest.next_if(|live_index| live[*live_index] < candidates[candidate]) {
            Some(evicted) => {
                admission.evicted.push(evicted);
                admission.admitted.push(candidate);
            }
            None => break,
        }
    }
    admission
}

pub fn admit_impacts(
    commands: &mut Commands,
    live: impl Iterator<Item = (Entity, f32)>,
    candidates: &[f32],
) -> Vec<usize> {
    let (entities, priorities): (Vec<Entity>, Vec<f32>) = live.unzip();
    let admission = admit(&priorities, candidates, MAX_IMPACTS);
    for index in admission.evicted {
        if let Ok(mut effect) = commands.get_entity(entities[index]) {
            effect.despawn();
        }
    }
    admission.admitted
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn with_room_everything_gets_in_strongest_first() {
        let admission = admit(&[5.0], &[1.0, 9.0, 4.0], 10);
        assert_eq!(admission.admitted, vec![1, 2, 0]);
        assert!(admission.evicted.is_empty());
    }

    #[test]
    fn when_full_only_the_biggest_hits_get_in() {
        let admission = admit(&[], &[3.0, 30.0, 8.0, 12.0], 2);
        assert_eq!(admission.admitted, vec![1, 3]);
        assert!(admission.evicted.is_empty());
    }

    #[test]
    fn a_bigger_hit_replaces_the_weakest_live_one() {
        let admission = admit(&[10.0, 2.0, 7.0], &[50.0, 8.0, 1.0], 3);
        assert_eq!(admission.admitted, vec![0, 1]);
        assert_eq!(admission.evicted, vec![1, 2]);
    }

    #[test]
    fn small_hits_never_push_out_bigger_ones() {
        let admission = admit(&[10.0, 20.0], &[5.0, 10.0], 2);
        assert!(admission.admitted.is_empty());
        assert!(admission.evicted.is_empty());
    }

    #[test]
    fn the_live_count_never_grows_past_the_cap() {
        let live = vec![1.0; MAX_POPUPS];
        let candidates: Vec<f32> = (0..100).map(|n| n as f32).collect();
        let admission = admit(&live, &candidates, MAX_POPUPS);
        let after = live.len() + admission.admitted.len() - admission.evicted.len();
        assert_eq!(after, MAX_POPUPS);
    }
}
