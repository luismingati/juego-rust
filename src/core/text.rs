pub fn percent(fraction: f32) -> u32 {
    (fraction * 100.0).round() as u32
}

pub fn signed_percent(change: f32) -> String {
    let sign = if change < 0.0 { '−' } else { '+' };
    format!("{sign}{}%", percent(change.abs()))
}

pub fn times(factor: f32) -> String {
    let hundredths = (factor * 100.0).round() as i64;
    let whole = hundredths / 100;
    match hundredths % 100 {
        0 => format!("×{whole}"),
        cents if cents % 10 == 0 => format!("×{whole},{}", cents / 10),
        cents => format!("×{whole},{cents:02}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_reads_with_its_sign() {
        assert_eq!(signed_percent(0.1), "+10%");
        assert_eq!(signed_percent(-0.1), "−10%");
    }

    #[test]
    fn a_fraction_reads_as_a_whole_percentage() {
        assert_eq!([0.0, 0.054, 0.35, 1.5].map(percent), [0, 5, 35, 150]);
    }
}
