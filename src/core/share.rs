const PRECISION: f64 = 10_000.0;

pub fn share_rounded_up(amount: u32, share: f32) -> u32 {
    let exact = f64::from(amount) * f64::from(share);
    ((exact * PRECISION).round() / PRECISION).ceil() as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_broken_share_rounds_up_and_a_whole_one_stays() {
        let fifth = [0, 1, 5, 40, 41, 100].map(|amount| share_rounded_up(amount, 0.2));
        assert_eq!(fifth, [0, 1, 1, 8, 9, 20]);
        let half = [100, 135, u32::MAX - 1].map(|amount| share_rounded_up(amount, 0.5));
        assert_eq!(half, [50, 68, u32::MAX / 2]);
        assert_eq!(share_rounded_up(u32::MAX, 1.0), u32::MAX);
    }
}
