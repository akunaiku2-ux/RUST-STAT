//! Adaptive integration: known integrals, difficult integrands and failures.

use std::f64::consts::{LN_2, PI};

use proptest::prelude::*;
use stat_math::distribution::{Beta, Continuous, StudentT};
use stat_math::integrate::{IntegrationError, integrate};

#[test]
fn known_integrals() {
    type Case = (&'static str, fn(f64) -> f64, f64, f64, f64);
    let cases: [Case; 11] = [
        ("polynomial", |x| 3.0 * x * x, 0.0, 2.0, 8.0),
        ("reversed", |x| 3.0 * x * x, 2.0, 0.0, -8.0),
        ("reciprocal", |x| 1.0 / x, 1.0, 2.0, LN_2),
        ("root singularity", |x| 1.0 / x.sqrt(), 0.0, 1.0, 2.0),
        ("log singularity", libm::log, 0.0, 1.0, -1.0),
        ("exponential", |x| libm::exp(-x), 0.0, f64::INFINITY, 1.0),
        (
            "left tail",
            libm::exp,
            f64::NEG_INFINITY,
            1.0,
            std::f64::consts::E,
        ),
        (
            "Cauchy",
            |x| 1.0 / (1.0 + x * x),
            f64::NEG_INFINITY,
            f64::INFINITY,
            PI,
        ),
        (
            "oscillation",
            |x| libm::sin(100.0 * x),
            0.0,
            2001.0 * PI / 200.0,
            0.01,
        ),
        ("kink", |x| (x - 0.3).abs(), 0.0, 1.0, 0.29),
        (
            "narrow peak",
            |x| 1e-4 / (1e-8 + (x - 0.3) * (x - 0.3)),
            -0.7,
            1.3,
            // 2 atan(10^4)
            PI - 2e-4 + 2e-12 / 3.0,
        ),
    ];
    for (name, f, a, b, exact) in cases {
        let result = integrate(f, a, b, 0.0, 1e-10).unwrap();
        let error = (result.value - exact).abs();
        assert!(error <= 1e-10 * exact.abs(), "{name}: {result:?}");
        // The estimate may miss rounding errors only.
        assert!(
            error <= result.error + 1e-14 * exact.abs(),
            "{name}: {result:?}"
        );
    }
}

#[test]
fn evaluations_are_counted() {
    for (a, b) in [
        (0.0, 1.0),
        (f64::NEG_INFINITY, f64::INFINITY),
        (f64::INFINITY, 2.0),
    ] {
        for relative in [1e-10, 0.0] {
            let mut count = 0;
            let f = |x: f64| {
                count += 1;
                libm::exp(-x * x)
            };
            let evaluations = match integrate(f, a, b, 0.0, relative) {
                Ok(result) | Err(IntegrationError::ToleranceNotReached(result)) => {
                    result.evaluations
                }
                Err(error) => panic!("{error}"),
            };
            assert_eq!(evaluations, count);
        }
    }
}

#[test]
fn failures_are_reported() {
    let one = |_: f64| 1.0;
    assert_eq!(
        integrate(one, f64::NAN, 1.0, 0.0, 1e-8),
        Err(IntegrationError::InvalidInput)
    );
    assert_eq!(
        integrate(one, 0.0, 1.0, -1.0, 1e-8),
        Err(IntegrationError::InvalidInput)
    );
    assert_eq!(
        integrate(|x| 1.0 / x, -1.0, 1.0, 0.0, 1e-8),
        Err(IntegrationError::NonFinite { at: 0.0 })
    );
    // Divergent integrals must not give a number.
    assert!(integrate(|x| 1.0 / x, 0.0, 1.0, 0.0, 1e-8).is_err());
    assert!(integrate(|x| 1.0 / (1.0 + x), 0.0, f64::INFINITY, 0.0, 1e-8).is_err());
    // Close to 1 there are too few numbers to resolve this singularity.
    let right = integrate(|x| 1.0 / (1.0 - x).sqrt(), 0.0, 1.0, 0.0, 1e-10);
    assert!(matches!(
        right,
        Err(IntegrationError::ToleranceNotReached(_))
    ));
    assert_eq!(integrate(one, 3.0, 3.0, 0.0, 0.0).unwrap().value, 0.0);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(20000))]
    /// The distribution functions are computed with other algorithms.
    #[test]
    fn densities_integrate_to_probabilities(
        df in 0.5_f64..50.0, a in -8.0_f64..8.0, b in -8.0_f64..8.0,
        shape in 0.3_f64..20.0, other in 0.3_f64..20.0, u in 0.0_f64..0.99,
    ) {
        let t = StudentT::new(df).unwrap();
        let value = integrate(|x| t.pdf(x), a, b, 1e-13, 1e-12).unwrap().value;
        prop_assert!((value - (t.cdf(b) - t.cdf(a))).abs() < 1e-11);

        let beta = Beta::new(shape, other).unwrap();
        let value = integrate(|x| beta.pdf(x), 0.0, u, 1e-12, 1e-10).unwrap().value;
        prop_assert!((value - beta.cdf(u)).abs() < 1e-10);
    }
}
