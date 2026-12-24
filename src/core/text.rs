pub fn percent(fraction: f32) -> u32 {
    (fraction * 100.0).round() as u32
}

pub fn signed_percent(change: f32) -> String {
    let sign = if change < 0.0 { '−' } else { '+' };
    format!("{sign}{}%", percent(change.abs()))
}

pub fn times(factor: f32) -> String {
    format!("×{}", hundredths(factor))
}

pub fn fold(factor: f32) -> String {
    format!("{}×", hundredths(factor))
}

fn hundredths(value: f32) -> String {
    let hundredths = (value * 100.0).round() as i64;
    let whole = hundredths / 100;
    match hundredths % 100 {
        0 => whole.to_string(),
        cents if cents % 10 == 0 => format!("{whole},{}", cents / 10),
        cents => format!("{whole},{cents:02}"),
    }
}

const COMPACT_FROM: f32 = 9_999.5;
const COMPACT_UNITS: [(f32, &str); 4] = [(1e12, "tri"), (1e9, "bi"), (1e6, "mi"), (1e3, "mil")];

pub fn compact(value: f32) -> String {
    if value < COMPACT_FROM {
        return with_thousands(value.round() as u64);
    }
    let digits = 10_f32.powi(value.log10().floor() as i32 - 2);
    let rounded = (value / digits).round() * digits;
    let (unit, name) = COMPACT_UNITS
        .into_iter()
        .find(|(unit, _)| rounded >= *unit * (1.0 - f32::EPSILON))
        .unwrap_or((1.0, ""));
    let scaled = rounded / unit;
    let number = match scaled >= 1_000.0 {
        true => with_thousands(scaled.round() as u64),
        false => hundredths(scaled),
    };
    format!("{number} {name}")
}

fn with_thousands(value: u64) -> String {
    let digits = value.to_string();
    let grouped: Vec<&str> = digits
        .as_bytes()
        .rchunks(3)
        .rev()
        .filter_map(|group| std::str::from_utf8(group).ok())
        .collect();
    grouped.join(".")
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

    #[test]
    fn a_large_number_reads_in_a_few_characters() {
        for (value, text) in [
            (0.0, "0"),
            (39.6, "40"),
            (999.4, "999"),
            (999.6, "1.000"),
            (1_240.0, "1.240"),
            (9_999.7, "10 mil"),
            (12_345.0, "12,3 mil"),
            (123_456.0, "123 mil"),
            (999_960.0, "1 mi"),
            (1_234_567.0, "1,23 mi"),
            (45_600_000.0, "45,6 mi"),
            (7.0e9, "7 bi"),
            (3.5e12, "3,5 tri"),
            (2.0e15, "2.000 tri"),
        ] {
            assert_eq!(compact(value), text, "{value}");
        }
    }

    #[test]
    fn a_multiple_reads_with_the_sign_after_the_number() {
        assert_eq!(
            [3.3, 12.5, 1.25, 2.0].map(fold),
            ["3,3×", "12,5×", "1,25×", "2×"]
        );
    }
}
