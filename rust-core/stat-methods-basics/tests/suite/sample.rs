use stat_methods_basics::sample::{QuantileRule, Sample};

use crate::{PINDLING, SYSTOLIC, assert_close, assert_printed, mpg, repeated};

fn sample(values: &[f64]) -> Sample {
    Sample::new(values.to_vec(), None)
}

fn check(sample: &Sample, rule: QuantileRule, expected: &[(f64, f64)]) {
    for &(percent, value) in expected {
        let actual = sample.percentile(percent, rule);
        assert!(
            (actual - value).abs() < 1e-12 * value,
            "P{percent}: {actual}"
        );
    }
}

/// NIST StRD, univariate summary statistics.
#[test]
fn certified_means_and_standard_deviations() {
    let mavro = [
        180, 170, 180, 190, 180, 170, 150, 140, 150, 150, 170, 180, 180, 190, 190, 210, 200, 160,
        140, 130, 130, 150, 150, 160, 150, 140, 130, 140, 150, 140, 150, 160, 150, 160, 190, 200,
        200, 210, 220, 230, 240, 250, 270, 260, 260, 260, 270, 260, 250, 240,
    ];
    let mavro: Vec<f64> = mavro
        .iter()
        .map(|&x| f64::from(200_000 + x) / 1e5)
        .collect();
    let moments = sample(&mavro).moments();
    assert_close(moments.mean, 2.001856, 1e-15);
    assert_close(moments.sd, 0.000429123454003053, 1e-12);

    let michelso = [
        85, 74, 90, 107, 93, 85, 95, 98, 98, 88, 100, 98, 93, 65, 76, 81, 100, 100, 96, 96, 96, 94,
        96, 94, 88, 80, 85, 88, 90, 84, 83, 79, 81, 88, 88, 83, 80, 79, 76, 80, 88, 88, 88, 86, 72,
        72, 62, 86, 97, 95, 88, 91, 85, 87, 84, 84, 85, 84, 84, 84, 89, 81, 81, 82, 80, 77, 76, 74,
        75, 76, 91, 92, 89, 86, 88, 72, 84, 85, 85, 78, 89, 84, 78, 81, 76, 81, 79, 81, 82, 85, 87,
        87, 81, 74, 81, 94, 95, 80, 81, 87,
    ];
    assert_eq!(michelso.len(), 100);
    let michelso: Vec<f64> = michelso
        .iter()
        .map(|&x| f64::from(29_900 + x) / 100.0)
        .collect();
    let moments = sample(&michelso).moments();
    assert_close(moments.mean, 299.8524, 1e-15);
    assert_close(moments.sd, 0.0790105478190518, 1e-12);

    let moments = sample(&[10_000_001.0, 10_000_003.0, 10_000_002.0]).moments();
    assert_eq!((moments.mean, moments.sd), (10_000_002.0, 1.0));
}

/// The certified standard deviation of these sets is 0.1 for the decimal numbers. Stored as `f64`,
/// the numbers differ in the tenth digit after the point, so the certified value cannot be reached to
/// ten digits by any algorithm. The references are the exact standard deviations of the stored
/// numbers, computed with rational arithmetic; they agree with 0.1 up to that rounding.
#[test]
fn certified_values_of_constructed_data() {
    let sets = [
        ([1.2, 1.1, 1.3], 0.099_999_999_999_999_98),
        (
            [1_000_000.2, 1_000_000.1, 1_000_000.3],
            0.100_000_000_034_924_6,
        ),
        (
            [10_000_000.2, 10_000_000.1, 10_000_000.3],
            0.100_000_000_558_793_54,
        ),
    ];
    for ([mean, low, high], sd) in sets {
        let values = repeated(&[(mean, 1), (low, 500), (high, 500)]);
        let moments = sample(&values).moments();
        assert_close(moments.mean, mean, 2e-16);
        assert_close(moments.sd, sd, 1e-13);
        assert_close(moments.sd, 0.1, 1e-16 * mean / 0.1 + 1e-15);
    }
}

/// Stata manual, `summarize mpg, detail`.
#[test]
fn moments_and_percentiles_of_stata() {
    let mpg = sample(&mpg());
    let moments = mpg.moments();
    assert_eq!(moments.n, 74.0);
    assert_printed(moments.mean, "21.2973");
    assert_printed(moments.sd, "5.785503");
    assert_printed(moments.variance, "33.47205");
    assert_printed(moments.g1, "0.9487176");
    assert_printed(moments.b2, "3.975005");
    let expected = [
        (1.0, 12.0),
        (5.0, 14.0),
        (10.0, 14.0),
        (25.0, 18.0),
        (50.0, 20.0),
        (75.0, 25.0),
        (90.0, 29.0),
        (95.0, 34.0),
        (99.0, 41.0),
    ];
    check(&mpg, QuantileRule::Averaged, &expected);
}

/// SAS UNIVARIATE examples 4.1 and 4.11. "Definition 5" of SAS is type 2.
#[test]
fn trimmed_means_and_percentiles_of_sas() {
    let systolic = sample(&SYSTOLIC);
    let expected = [
        (1.0, 96.0),
        (5.0, 100.0),
        (10.0, 108.0),
        (25.0, 112.0),
        (50.0, 120.0),
        (75.0, 125.0),
        (90.0, 134.0),
        (95.0, 140.0),
        (99.0, 165.0),
    ];
    check(&systolic, QuantileRule::Averaged, &expected);
    let moments = systolic.moments();
    assert_printed(moments.mean, "121.2727");
    assert_printed(moments.sd, "14.28346");
    assert_printed(moments.variance, "204.01732");
    for (cut, mean, se, df) in [
        (1.0, "120.3500", "2.573536", 19.0),
        (3.0, "120.3125", "2.395387", 15.0),
    ] {
        let trimmed = systolic.trimmed(100.0 * cut / 22.0);
        assert_printed(trimmed.mean, mean);
        assert_printed(trimmed.se, se);
        assert_close(trimmed.df, df, 1e-14);
    }
}

/// SPSS Explore: weighted average percentiles, hinges and a trimmed mean with half cases.
#[test]
fn percentiles_and_hinges_of_spss() {
    let scores = sample(&PINDLING);
    let expected = [
        (5.0, 82.0),
        (10.0, 82.1),
        (25.0, 83.75),
        (50.0, 85.5),
        (75.0, 87.5),
        (90.0, 89.9),
    ];
    check(&scores, QuantileRule::Weibull, &expected);
    assert_eq!(scores.hinges(), (84.0, 87.0));
    assert_eq!(scores.median(), 85.5);
    assert_printed(scores.trimmed(5.0).mean, "85.6667");
}

/// The first quartile of 1 to 20 lies at another position under each rule.
#[test]
fn the_rules_differ_as_defined() {
    let values: Vec<f64> = (1..=20).map(f64::from).collect();
    let values = sample(&values);
    let quartile = |rule| values.percentile(25.0, rule);
    assert_eq!(quartile(QuantileRule::Averaged), 5.5);
    assert_eq!(quartile(QuantileRule::Weibull), 5.25);
    assert_eq!(quartile(QuantileRule::Linear), 5.75);
    assert_close(
        quartile(QuantileRule::MedianUnbiased),
        5.0 + 5.0 / 12.0,
        1e-15,
    );
}

/// `(n + 1) p` in floating point misses the integer in some of these cases.
#[test]
fn a_position_on_a_case_gives_that_case() {
    for n in 1..=2000_u32 {
        let values: Vec<f64> = (1..=n).map(|x| f64::from(x) / 7.0).collect();
        let values = sample(&values);
        for percent in 1..100 {
            let product = (n + 1) * percent;
            if product.is_multiple_of(100) {
                let expected = f64::from(product / 100) / 7.0;
                let actual = values.percentile(f64::from(percent), QuantileRule::Weibull);
                assert_eq!(actual, expected, "P{percent} of {n}");
            }
        }
    }
}

#[test]
fn undefined_statistics_are_nan() {
    let empty = sample(&[]);
    assert!(empty.median().is_nan());
    assert!(empty.hinges().0.is_nan());
    assert!(empty.trimmed(5.0).mean.is_nan());
    assert!(empty.moments().mean.is_nan());
    let one = sample(&[4.0]).moments();
    assert_eq!(one.mean, 4.0);
    assert!(one.sd.is_nan() && one.g1.is_nan());
    let constant = sample(&[0.1; 7]).moments();
    assert_eq!((constant.mean, constant.variance), (0.1, 0.0));
    assert!(constant.g1.is_nan());
    let two = sample(&[1.0, 3.0]).moments();
    assert!(two.skewness().is_nan());
    let three = sample(&[1.0, 3.0, 4.0]).moments();
    assert!(three.skewness().is_finite() && three.excess_kurtosis().is_nan());
}

#[test]
fn extreme_scales_neither_overflow_nor_underflow() {
    let base = [1.0, 2.0, 4.0, 8.0, 9.0];
    let plain = sample(&base).moments();
    for exponent in [-1000, -400, 400, 1000] {
        let scaled = base.map(|x| libm::ldexp(x, exponent));
        let moments = sample(&scaled).moments();
        assert_close(moments.sd, libm::ldexp(plain.sd, exponent), 1e-15);
        assert_eq!((moments.g1, moments.b2), (plain.g1, plain.b2));
    }
}
