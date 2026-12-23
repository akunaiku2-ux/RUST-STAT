//! Values printed in public sources. Each comparison allows half a unit of the last printed digit,
//! or the accuracy the source states.

use stat_math::distribution::{
    ChiSquared, Continuous, FisherF, NoncentralChiSquared, NoncentralT, StudentT, StudentizedRange,
};

#[track_caller]
fn near(value: f64, printed: f64, tolerance: f64) {
    assert!(
        (value - printed).abs() <= tolerance,
        "{value:e} differs from {printed:e}"
    );
}

/// NIST/SEMATECH e-Handbook 1.3.6.7.3, 5% significance level.
#[test]
fn nist_f_table() {
    let table = [
        (1.0, 1.0, 161.448),
        (2.0, 2.0, 19.000),
        (5.0, 10.0, 3.326),
        (10.0, 10.0, 2.978),
        (3.0, 20.0, 3.098),
        (7.0, 33.0, 2.303),
        (10.0, 50.0, 2.026),
    ];
    for (df1, df2, printed) in table {
        near(
            FisherF::new(df1, df2).unwrap().upper_quantile(0.05),
            printed,
            5.0001e-4,
        );
    }
}

/// NIST/SEMATECH e-Handbook 1.3.6.7.2 and 1.3.6.7.4.
#[test]
fn nist_t_and_chi_squared_tables() {
    near(
        StudentT::new(10.0).unwrap().quantile(0.975),
        2.228,
        5.0001e-4,
    );
    near(
        ChiSquared::new(5.0).unwrap().quantile(0.95),
        11.070,
        5.0001e-4,
    );
}

/// NIST/SEMATECH e-Handbook 7.4.7.1 and the example in the SciPy 1.18.0 documentation.
#[test]
fn studentized_range_quantiles() {
    near(
        StudentizedRange::new(5, 10.0).unwrap().upper_quantile(0.05),
        4.65,
        5.0001e-3,
    );
    // Fifteen digits are printed. The accuracy of SciPy's own root finder is not stated, so the
    // comparison stops at the engine tolerance of 1e-10.
    near(
        StudentizedRange::new(3, 10.0).unwrap().quantile(0.999),
        7.410_580_838_022_74,
        1e-10,
    );
}

/// Witkovsky, arXiv:1306.5294: the value of `P(T <= 5)` for 100 degrees of freedom, delta = 15.
#[test]
fn noncentral_t_far_lower_tail() {
    let p = NoncentralT::new(100.0, 15.0).unwrap().cdf(5.0);
    near(p / 2.640_405_806_735_035e-21, 1.0, 1e-12);
}

/// Boost.Math issue 1524: a point where a cancelling algorithm returns a negative probability. The
/// exact value is printed with three digits.
#[test]
fn noncentral_t_negative_argument() {
    let p = NoncentralT::new(97.385_623_701_647_96, 2.0)
        .unwrap()
        .cdf(-19.55);
    near(p, 5.21e-44, 0.5001e-46);
}

/// Power of the 5% chi-squared test, Boost.Math documentation after Patnaik (1949), table 6.
#[test]
fn power_of_the_chi_squared_test() {
    let table = [
        (10.0, 10.0, 0.542, 5.0001e-4),
        (19.0, 2.0, 0.0976, 5.0001e-5),
        (20.0, 20.0, 0.775, 5.0001e-4),
    ];
    for (df, lambda, printed, tolerance) in table {
        let critical = ChiSquared::new(df).unwrap().upper_quantile(0.05);
        let power = NoncentralChiSquared::new(df, lambda).unwrap().sf(critical);
        near(power, printed, tolerance);
    }
}
