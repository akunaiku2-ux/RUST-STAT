//! Identities that hold for every sample.

use proptest::prelude::*;
use stat_methods_basics::sample::{QuantileRule, Sample};

const RULES: [QuantileRule; 4] = [
    QuantileRule::Averaged,
    QuantileRule::Weibull,
    QuantileRule::Linear,
    QuantileRule::MedianUnbiased,
];

/// Values on a grid, so that ties are common, with integer weights.
fn weighted() -> impl Strategy<Value = Vec<(f64, u32)>> {
    prop::collection::vec(
        ((-40..40).prop_map(|x| f64::from(x) / 8.0), 1_u32..5),
        1..40,
    )
}

fn split(cases: &[(f64, u32)]) -> (Sample, Sample) {
    let values: Vec<f64> = cases.iter().map(|case| case.0).collect();
    let weights = cases.iter().map(|case| f64::from(case.1)).collect();
    let repeated = cases
        .iter()
        .flat_map(|&(x, n)| vec![x; n as usize])
        .collect();
    (
        Sample::new(values, Some(weights)),
        Sample::new(repeated, None),
    )
}

fn close(a: f64, b: f64) -> bool {
    (a.is_nan() && b.is_nan()) || (a - b).abs() <= 1e-11 * (1.0 + b.abs())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(20_000))]
    #[test]
    fn a_weight_repeats_a_case(cases in weighted(), percent in 0.0..=100.0_f64, trim in 0.0..45.0_f64) {
        let (weighted, repeated) = split(&cases);
        for rule in RULES {
            for percent in [percent, percent.round()] {
                let (a, b) = (weighted.percentile(percent, rule), repeated.percentile(percent, rule));
                prop_assert!(close(a, b), "{:?} P{}: {} {}", rule, percent, a, b);
            }
        }
        prop_assert_eq!(weighted.hinges(), repeated.hinges());
        let (a, b) = (weighted.trimmed(trim), repeated.trimmed(trim));
        prop_assert!(close(a.mean, b.mean) && close(a.se, b.se) && close(a.df, b.df));
        let (a, b) = (weighted.moments(), repeated.moments());
        for (a, b) in [(a.mean, b.mean), (a.variance, b.variance), (a.g1, b.g1), (a.b2, b.b2)] {
            prop_assert!(close(a, b), "{} {}", a, b);
        }
    }

    #[test]
    fn statistics_follow_shifts_scales_and_reflections(
        cases in weighted(),
        percent in 0_u32..=100,
        shift in -1e3..1e3_f64,
        scale in 1e-3..1e3_f64,
    ) {
        let (sample, _) = split(&cases);
        let weights: Vec<f64> = cases.iter().map(|case| f64::from(case.1)).collect();
        let moved = |by: f64| {
            let values = cases.iter().map(|case| shift + by * case.0).collect();
            Sample::new(values, Some(weights.clone()))
        };
        let (larger, mirrored) = (moved(scale), moved(-scale));
        let percent = f64::from(percent);
        let size = shift.abs() + 5.0 * scale;
        let near = |a: f64, b: f64| (a - b).abs() <= 1e-12 * size;
        for rule in RULES {
            let expected = shift + scale * sample.percentile(percent, rule);
            prop_assert!(near(larger.percentile(percent, rule), expected));
            let expected = shift - scale * sample.percentile(100.0 - percent, rule);
            prop_assert!(near(mirrored.percentile(percent, rule), expected), "{:?}", rule);
        }
        let hinges = sample.hinges();
        prop_assert!(near(mirrored.hinges().0, shift - scale * hinges.1));
        let (plain, larger, mirrored) = (sample.moments(), larger.moments(), mirrored.moments());
        prop_assert!(near(larger.mean, shift + scale * plain.mean));
        if plain.sd > 0.0 {
            // The values themselves are rounded after the shift.
            let lost = 1e-13 * size / (scale * plain.sd) + 1e-12;
            prop_assert!((larger.sd / (scale * plain.sd) - 1.0).abs() <= 10.0 * lost);
            prop_assert!((larger.b2 - plain.b2).abs() <= 100.0 * lost * plain.b2);
            prop_assert!((mirrored.g1 + plain.g1).abs() <= 100.0 * lost * plain.b2);
            // Pearson's inequality.
            prop_assert!(plain.b2 >= plain.g1 * plain.g1 + 1.0 - 1e-12);
        }
    }

    #[test]
    fn percentiles_increase_and_the_median_is_the_same(cases in weighted()) {
        let (sample, _) = split(&cases);
        for rule in RULES {
            let values: Vec<f64> = (0..=200).map(|p| sample.percentile(f64::from(p) / 2.0, rule)).collect();
            prop_assert!(values.is_sorted(), "{:?} {:?}", rule, values);
            prop_assert_eq!((values[0], values[200]), (sample.min(), sample.max()));
            prop_assert!(close(values[100], sample.median()), "{:?}", rule);
        }
    }

    #[test]
    fn no_trimming_gives_the_mean_and_its_standard_error(cases in weighted()) {
        let (sample, _) = split(&cases);
        let (trimmed, moments) = (sample.trimmed(0.0), sample.moments());
        prop_assert!(close(trimmed.mean, moments.mean));
        prop_assert!(close(trimmed.se, moments.se()));
        // Trimming almost everything leaves the median, unless it lies between two values.
        let (low, high) = (sample.percentile(49.0, QuantileRule::Averaged), sample.percentile(51.0, QuantileRule::Averaged));
        let central = sample.trimmed(49.0).mean;
        prop_assert!(low - 1e-12 <= central && central <= high + 1e-12);
    }

    #[test]
    fn fractional_weights_do_not_break_the_order(
        cases in prop::collection::vec((-50.0..50.0_f64, 0.01..3.0_f64), 1..40),
        percent in 0.0..=100.0_f64,
    ) {
        let (values, weights): (Vec<f64>, Vec<f64>) = cases.into_iter().unzip();
        let sample = Sample::new(values, Some(weights));
        for rule in RULES {
            let value = sample.percentile(percent, rule);
            prop_assert!(sample.min() <= value && value <= sample.max());
        }
        let (lower, upper) = sample.hinges();
        prop_assert!(lower <= upper, "{} {}", lower, upper);
    }
}
