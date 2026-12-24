use stat_math::summation;
use stat_resample::{
    Bootstrap, Interval, Jackknife, ResampleError, Scheme, Streams, acceleration, replicate,
    studentized_interval, unobserved,
};

fn mean(values: &[f64]) -> f64 {
    summation::sum(values) / values.len() as f64
}

fn without_one(values: &[f64]) -> Vec<f64> {
    (0..values.len())
        .map(|i| mean(&[&values[..i], &values[i + 1..]].concat()))
        .collect()
}

fn close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance * expected.abs(),
        "{actual} instead of {expected}"
    );
}

/// Values of R `boot` with a million replicates, as stored in the tests of SciPy (tolerance 0.5%).
#[test]
fn intervals_agree_with_r_boot() {
    let x = [
        10.0, 12.0, 12.5, 12.5, 13.9, 15.0, 21.0, 22.0, 23.0, 34.0, 50.0, 81.0, 89.0, 121.0, 134.0,
        213.0,
    ];
    let scheme = Scheme::Independent { n: x.len() };
    let replicates = replicate(1_000_000, &Streams::new(1), &unobserved, |_, random| {
        scheme.draw(random).iter().map(|&i| x[i]).sum::<f64>() / 16.0
    })
    .unwrap();
    let bootstrap = Bootstrap::new(mean(&x), replicates).unwrap();
    let acceleration = acceleration(&[&without_one(&x)]).unwrap();
    for (kind, lower, upper) in [
        (Interval::Basic, 23.77, 79.12),
        (Interval::Percentile, 28.86, 84.21),
        (Interval::Bca { acceleration }, 32.31, 91.43),
    ] {
        let bounds = bootstrap.interval(kind, 0.95).unwrap();
        close(bounds.lower, lower, 0.005);
        close(bounds.upper, upper, 0.005);
        assert!(!bounds.limited);
    }
    // The bootstrap variance of a mean is known: sum (x - mean)^2 / n^2.
    let squares: f64 = x.iter().map(|v| (v - mean(&x)).powi(2)).sum();
    close(bootstrap.standard_error(), squares.sqrt() / 16.0, 0.005);
    assert!(bootstrap.bias().abs() < 0.1);
}

/// Difference of two means, survival times of mice (SciPy).
#[test]
fn acceleration_of_two_samples() {
    let y = [10.0, 27.0, 31.0, 40.0, 46.0, 50.0, 52.0, 104.0, 146.0];
    let z = [16.0, 23.0, 38.0, 94.0, 99.0, 141.0, 197.0];
    let first: Vec<f64> = without_one(&y).iter().map(|m| mean(&z) - m).collect();
    let second: Vec<f64> = without_one(&z).iter().map(|m| m - mean(&y)).collect();
    close(
        acceleration(&[&first, &second]).unwrap(),
        0.011_008_228_344_026_734,
        1e-10,
    );
}

#[test]
fn quantiles_are_order_statistics_for_999_replicates() {
    let bootstrap = Bootstrap::new(500.0, (1..=999).rev().map(f64::from).collect()).unwrap();
    for (level, lower, upper) in [(0.9, 50.0, 950.0), (0.95, 25.0, 975.0), (0.99, 5.0, 995.0)] {
        let bounds = bootstrap.interval(Interval::Percentile, level).unwrap();
        close(bounds.lower, lower, 1e-12);
        close(bounds.upper, upper, 1e-12);
        assert!(!bounds.limited);
        // Symmetric replicates: no correction, and reflection changes nothing.
        let corrected = bootstrap
            .interval(Interval::Bca { acceleration: 0.0 }, level)
            .unwrap();
        close(corrected.lower, lower, 1e-9);
        let basic = bootstrap.interval(Interval::Basic, level).unwrap();
        close(basic.upper, upper, 1e-12);
    }
    let bounds = bootstrap.interval(Interval::Percentile, 0.9999).unwrap();
    assert!(bounds.limited);
    assert_eq!((bounds.lower, bounds.upper), (1.0, 999.0));
}

#[test]
fn normal_interval_removes_the_bias() {
    let bootstrap = Bootstrap::new(1.0, vec![1.0, 2.0, 3.0]).unwrap();
    assert_eq!((bootstrap.bias(), bootstrap.standard_error()), (1.0, 1.0));
    let z = 1.959_963_984_540_054;
    let bounds = bootstrap
        .interval(
            Interval::Normal {
                bias_corrected: true,
            },
            0.95,
        )
        .unwrap();
    close(bounds.lower, -z, 1e-12);
    close(bounds.upper, z, 1e-12);
    let bounds = bootstrap
        .interval(
            Interval::Normal {
                bias_corrected: false,
            },
            0.95,
        )
        .unwrap();
    close(bounds.upper, 1.0 + z, 1e-12);
}

#[test]
fn studentized_interval_reverses_the_quantiles() {
    let t: Vec<f64> = (1..=99).map(|i| f64::from(i) / 10.0).collect();
    let bounds = studentized_interval(10.0, 2.0, &t, 0.9).unwrap();
    close(bounds.lower, 10.0 - 2.0 * 9.5, 1e-12);
    close(bounds.upper, 10.0 - 2.0 * 0.5, 1e-12);
    assert!(studentized_interval(10.0, 0.0, &t, 0.9).is_err());
}

/// The jackknife reproduces the usual standard error of a mean, and removes the bias of the variance
/// with divisor n.
#[test]
fn jackknife_of_mean_and_variance() {
    let x = [3.0, 1.0, 4.0, 1.0, 5.0, 9.0, 2.0, 6.0];
    let squares = |v: &[f64]| v.iter().map(|a| (a - mean(v)).powi(2)).sum::<f64>();
    let jackknife = Jackknife::new(mean(&x), without_one(&x)).unwrap();
    close(
        jackknife.standard_error(),
        (squares(&x) / 56.0).sqrt(),
        1e-12,
    );
    assert!(jackknife.bias().abs() < 1e-13);

    let values = (0..8)
        .map(|i| squares(&[&x[..i], &x[i + 1..]].concat()) / 7.0)
        .collect();
    let estimate = squares(&x) / 8.0;
    let jackknife = Jackknife::new(estimate, values).unwrap();
    close(estimate - jackknife.bias(), squares(&x) / 7.0, 1e-12);
}

#[test]
fn unusable_input_is_reported() {
    let bootstrap = Bootstrap::new(9.0, vec![1.0, 2.0, f64::NAN, 3.0]).unwrap();
    assert_eq!((bootstrap.failed(), bootstrap.replicates().len()), (1, 3));
    let kind = Interval::Bca { acceleration: 0.0 };
    assert!(matches!(
        bootstrap.interval(kind, 0.95),
        Err(ResampleError::Degenerate(_))
    ));
    let bootstrap = Bootstrap::new(2.0, vec![1.0, 2.0, 3.0]).unwrap();
    let kind = Interval::Bca { acceleration: 0.9 };
    assert!(matches!(
        bootstrap.interval(kind, 0.95),
        Err(ResampleError::Degenerate(_))
    ));
    assert!(bootstrap.interval(Interval::Basic, 1.0).is_err());
    assert!(bootstrap.interval(Interval::Basic, f64::NAN).is_err());
    assert!(Bootstrap::new(f64::NAN, vec![1.0, 2.0]).is_err());
    assert!(Bootstrap::new(1.0, vec![1.0, f64::INFINITY]).is_err());
    assert!(Jackknife::new(1.0, vec![1.0, f64::NAN]).is_err());
    assert_eq!(acceleration(&[&[2.0, 2.0, 2.0]]), Ok(0.0));
}
