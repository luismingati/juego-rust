use bevy::prelude::*;

pub fn formation_offsets(count: usize, spacing: f32) -> Vec<Vec2> {
    if count == 0 {
        return Vec::new();
    }
    let columns = (count as f32).sqrt().ceil() as usize;
    let rows = count.div_ceil(columns);
    let center = Vec2::new((columns - 1) as f32, (rows - 1) as f32) / 2.0;
    (0..count)
        .map(|i| {
            let cell = Vec2::new((i % columns) as f32, (i / columns) as f32);
            let offset = (cell - center) * spacing;
            Vec2::new(offset.x, -offset.y)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formation_of_zero_is_empty() {
        assert!(formation_offsets(0, 10.0).is_empty());
    }

    #[test]
    fn formation_of_one_is_on_target() {
        assert_eq!(formation_offsets(1, 10.0), vec![Vec2::ZERO]);
    }

    #[test]
    fn formation_is_centered_and_spread_out() {
        for count in [2, 4, 5, 7, 9] {
            let offsets = formation_offsets(count, 10.0);
            assert_eq!(offsets.len(), count);
            for (i, a) in offsets.iter().enumerate() {
                for b in &offsets[i + 1..] {
                    assert!(a.distance(*b) >= 10.0 - 1e-3);
                }
            }
        }
        let square: Vec2 = formation_offsets(4, 10.0).into_iter().sum();
        assert!(square.length() < 1e-4);
    }
}
