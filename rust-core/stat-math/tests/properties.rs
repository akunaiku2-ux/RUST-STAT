//! Properties that hold for every parameter.

use proptest::prelude::*;
use stat_math::distribution::{
    Beta, Binomial, Cauchy, ChiSquared, Continuous, Discrete, FisherF, Gamma, Hypergeometric,
    Logistic, LogNormal, NegativeBinomial, NoncentralF, NoncentralT, Normal, Poisson, StudentT,
    StudentizedRange, Weibull,
};

/// Values spread evenly over the orders of magnitude between `10^low` and `10^high`.
fn magnitude(low: f64, high: f64) -> impl Strategy<Value = f64> {
    (low..high).prop_map(|exponent| libm::pow(10.0, exponent))
}

/// Checks that both quantile functions invert the tails, with an error in `x` of at most
/// `tolerance` relative to `scale`.
fn check_inverse(
    distribution: &dyn Continuous,
    p: f64,
    scale: f64,
    tolerance: f64,
) -> Result<(), TestCaseError> {
    let sides = [
        (distribution.quantile(p), false),
        (distribution.upper_quantile(p), true),
    ];
    for (x, upper) in sides {
        let tail = if upper {
            distribution.sf(x)
        } else {
            distribution.cdf(x)
        };
        // First order: an error dx changes the tail by pdf(x) dx.
        let allowed = distribution.pdf(x) * tolerance * (x.abs() + scale) + 1e-12 * p;
        prop_assert!(
            (tail - p).abs() <= allowed,
            "x = {x:e}: {tail:e} is not {p:e}"
        );
    }
    Ok(())
}

proptest! {
    #[test]
    fn gamma_and_chi_squared_quantiles(shape in magnitude(-0.7, 7.0), p in magnitude(-30.0, -0.01)) {
        check_inverse(&Gamma::new(shape, 1.0).unwrap(), p, 0.0, 1e-13)?;
        check_inverse(&ChiSquared::new(shape).unwrap(), p, 0.0, 1e-13)?;
    }

    #[test]
    fn beta_quantiles(a in magnitude(-0.7, 5.0), b in magnitude(-0.7, 5.0), p in magnitude(-20.0, -0.01)) {
        let beta = Beta::new(a, b).unwrap();
        let x = beta.quantile(p);
        let allowed = beta.pdf(x) * x * 1e-13 + 1e-12 * p;
        prop_assert!((beta.cdf(x) - p).abs() <= allowed, "x = {x:e}: {:e}", beta.cdf(x));
        // Close to 1 only the distance to 1 can be compared: f64 is too coarse there.
        let mirrored = 1.0 - Beta::new(b, a).unwrap().quantile(p);
        prop_assert!((beta.upper_quantile(p) - mirrored).abs() <= 2.0 * f64::EPSILON);
    }

    #[test]
    fn f_and_t_quantiles(a in magnitude(0.0, 7.0), b in magnitude(0.0, 7.0), p in magnitude(-20.0, -0.01)) {
        check_inverse(&FisherF::new(a, b).unwrap(), p, 0.0, 1e-13)?;
        check_inverse(&StudentT::new(a).unwrap(), p, 1e-3, 1e-13)?;
    }

    #[test]
    fn swapping_the_shapes_swaps_the_tails(
        a in magnitude(-2.0, 7.0), b in magnitude(-2.0, 7.0), odds in magnitude(-6.0, 6.0)
    ) {
        let (x, y) = (odds / (1.0 + odds), 1.0 / (1.0 + odds));
        let tails = stat_math::special::beta_tails(a, b, x, y);
        let swapped = stat_math::special::beta_tails(b, a, y, x);
        prop_assert!((0.0..=1.0).contains(&tails.lower) && (0.0..=1.0).contains(&tails.upper));
        prop_assert!((tails.lower - swapped.upper).abs() <= 1e-15 * tails.lower);
    }

    #[test]
    fn tails_are_monotone(shape in magnitude(-1.0, 5.0), x in magnitude(-3.0, 5.0)) {
        // Crosses the switches between series, continued fraction and quadrature.
        let gamma = Gamma::new(shape, 1.0).unwrap();
        prop_assert!(gamma.sf(x * 1.001) <= gamma.sf(x) * (1.0 + 1e-13));
        prop_assert!(gamma.cdf(x * 1.001) >= gamma.cdf(x) * (1.0 - 1e-13));
    }

    #[test]
    fn discrete_quantiles_are_minimal(
        n in 1_u64..5000, share in 0.0..1.0_f64, prob in 0.001..0.999_f64, p in 1e-12..1.0_f64
    ) {
        let marked = (share * n as f64) as u64;
        let cases: [Box<dyn Discrete>; 4] = [
            Box::new(Binomial::new(n, prob).unwrap()),
            Box::new(Poisson::new(n as f64 * prob).unwrap()),
            Box::new(NegativeBinomial::new(n as f64 * 0.01, prob).unwrap()),
            Box::new(Hypergeometric::new(n, marked, n / 3).unwrap()),
        ];
        for distribution in cases {
            let k = distribution.quantile(p).unwrap();
            prop_assert!(distribution.cdf(k) >= p);
            prop_assert!(k == distribution.support().0 || distribution.cdf(k - 1) < p);
            let k = distribution.upper_quantile(p).unwrap();
            prop_assert!(distribution.sf(k) <= p);
            prop_assert!(k == distribution.support().0 || distribution.sf(k - 1) > p);
        }
    }

    #[test]
    fn discrete_probabilities_are_differences(n in 1_u64..2000, prob in 0.01..0.99_f64) {
        let cases: [Box<dyn Discrete>; 3] = [
            Box::new(Binomial::new(n, prob).unwrap()),
            Box::new(Poisson::new(n as f64 * prob).unwrap()),
            Box::new(NegativeBinomial::new(n as f64 * 0.1, prob).unwrap()),
        ];
        for distribution in cases {
            let k = distribution.mean() as u64 + 1;
            let difference = distribution.cdf(k) - distribution.cdf(k - 1);
            prop_assert!((difference - distribution.pmf(k)).abs() < 1e-13);
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(24))]

    #[test]
    fn noncentral_quantiles(
        a in magnitude(0.0, 3.0), b in magnitude(0.0, 3.0), delta in -20.0..20.0_f64, p in magnitude(-10.0, -0.01)
    ) {
        check_inverse(&NoncentralT::new(b, delta).unwrap(), p, 1.0, 1e-12)?;
        check_inverse(&NoncentralF::new(a, b, delta * delta).unwrap(), p, 0.0, 1e-12)?;
    }

    #[test]
    fn studentized_range_quantiles(groups in 2_u32..40, df in magnitude(0.0, 4.0), p in magnitude(-8.0, -0.01)) {
        check_inverse(&StudentizedRange::new(groups, df).unwrap(), p, 0.0, 1e-11)?;
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    #[test]
    fn elementary_quantiles(
        mean in -5.0..5.0_f64,
        spread in magnitude(-2.0, 2.0),
        shape in magnitude(-1.0, 2.0),
        p in magnitude(-10.0, -0.3),
    ) {
        check_inverse(&Normal::standard(), p, 1.0, 1e-12)?;
        check_inverse(&Normal::new(mean, spread).unwrap(), p, mean.abs() + spread, 1e-12)?;
        check_inverse(
            &LogNormal::new(mean * 0.1, spread.min(10.0)).unwrap(),
            p,
            1.0,
            1e-11,
        )?;
        check_inverse(
            &Logistic::new(mean, spread).unwrap(),
            p,
            mean.abs() + spread,
            1e-12,
        )?;
        // The arctan form loses absolute precision far in the tails.
        check_inverse(
            &Cauchy::new(mean, spread).unwrap(),
            p.max(1e-4),
            mean.abs() + spread,
            1e-11,
        )?;
        check_inverse(&Weibull::new(shape, spread).unwrap(), p, spread, 1e-12)?;
    }
}
