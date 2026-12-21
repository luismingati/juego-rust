pub fn percent(fraction: f32) -> u32 {
    (fraction * 100.0).round() as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fraction_reads_as_a_whole_percentage() {
        assert_eq!([0.0, 0.054, 0.35, 1.5].map(percent), [0, 5, 35, 150]);
    }
}
