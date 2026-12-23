//! Exact results: closed forms, integer arithmetic and relations between distributions.

use std::f64::consts::{LN_2, PI};

use stat_math::distribution::{
    Beta, Binomial, Cauchy, ChiSquared, Continuous, Discrete, FisherF, Gamma, Hypergeometric,
    LogNormal, Logistic, NegativeBinomial, NoncentralChiSquared, NoncentralF, NoncentralT, Normal,
    Poisson, StudentT, StudentizedRange, Weibull,
};
use stat_math::special::{
    beta_tails, digamma, gamma_tails, ln_beta, ln_gamma, ln_normal_sf, normal_cdf, normal_pdf,
    normal_quantile, normal_sf, trigamma,
};

#[track_caller]
fn relative(value: f64, exact: f64, tolerance: f64) {
    assert!(
        (value / exact - 1.0).abs() <= tolerance,
        "{value:e} differs from {exact:e}"
    );
}

fn t(df: f64) -> StudentT {
    StudentT::new(df).unwrap()
}

#[test]
fn incomplete_gamma_with_integer_shape_is_a_poisson_sum() {
    for shape in [1_u32, 2, 7, 40, 99, 100, 101, 150] {
        for ratio in [0.2, 0.7, 0.99, 1.0, 1.01, 1.4, 3.0] {
            let x = ratio * f64::from(shape);
            let mut term = libm::exp(-x);
            let mut upper = 0.0;
            for k in 0..shape {
                upper += term;
                term *= x / f64::from(k + 1);
            }
            let mut lower = 0.0;
            let mut k = shape;
            while term > 1e-20 * lower {
                lower += term;
                k += 1;
                term *= x / f64::from(k);
            }
            let tails = gamma_tails(f64::from(shape), x);
            // exp(-x) and the recurrence contribute x and k rounding errors to the reference.
            let tolerance = 1e-13 + 4.0 * f64::EPSILON * x;
            relative(tails.lower, lower, tolerance);
            relative(tails.upper, upper, tolerance);
        }
    }
}

#[test]
fn incomplete_gamma_with_shape_one_half_is_the_error_function() {
    for x in [1e-10, 0.1, 1.0, 1.49, 1.51, 10.0, 300.0] {
        let tails = gamma_tails(0.5, x);
        relative(tails.lower, libm::erf(f64::sqrt(x)), 1e-14);
        // The square root is rounded, which changes erfc by a factor of about 2 x EPSILON.
        relative(
            tails.upper,
            libm::erfc(f64::sqrt(x)),
            1e-14 + 4.0 * x * f64::EPSILON,
        );
    }
}

/// The integral representation, checked against sums of saddle point probabilities.
#[test]
fn large_parameters_agree_with_direct_sums() {
    let poisson = Poisson::new(20_000.0).unwrap();
    for k in [19_000, 19_990, 20_000, 20_700] {
        let lower: f64 = (17_000..=k).rev().map(|i| poisson.pmf(i)).sum();
        let upper: f64 = (k + 1..23_000).map(|i| poisson.pmf(i)).sum();
        assert!(
            (lower + upper - 1.0).abs() < 1e-12,
            "{}",
            lower + upper - 1.0
        );
        relative(poisson.cdf(k), lower, 1e-12);
        relative(poisson.sf(k), upper, 1e-12);
    }
    for p in [0.3, 0.003, 0.97] {
        let binomial = Binomial::new(100_000, p).unwrap();
        let mean = binomial.mean();
        let sd = (mean * (1.0 - p)).sqrt();
        let (first, last) = (
            (mean - 14.0 * sd).max(0.0) as u64,
            (mean + 14.0 * sd) as u64,
        );
        for z in [-6.0, -1.0, 0.0, 0.5, 5.0] {
            let k = (mean + z * sd) as u64;
            let lower: f64 = (first..=k).map(|i| binomial.pmf(i)).sum();
            let upper: f64 = (k + 1..=last.min(100_000)).map(|i| binomial.pmf(i)).sum();
            assert!(
                (lower + upper - 1.0).abs() < 1e-12,
                "{}",
                lower + upper - 1.0
            );
            relative(binomial.cdf(k), lower, 1e-12);
            relative(binomial.sf(k), upper, 1e-12);
        }
    }
}

fn choose(n: u64, k: u64) -> u128 {
    (0..u128::from(k)).fold(1, |product, i| product * (u128::from(n) - i) / (i + 1))
}

#[test]
fn binomial_matches_integer_arithmetic() {
    // P(X = k) = C(40, k) 3^(40 - k) / 4^40 for p = 1/4. All integers stay below 2^80.
    let n = 40;
    let binomial = Binomial::new(n, 0.25).unwrap();
    let weights: Vec<u128> = (0..=n)
        .map(|k| choose(n, k) * 3_u128.pow((n - k) as u32))
        .collect();
    let total = 4_f64.powi(40);
    for k in 0..=n {
        let i = k as usize;
        relative(binomial.pmf(k), weights[i] as f64 / total, 1e-13);
        relative(
            binomial.cdf(k),
            weights[..=i].iter().sum::<u128>() as f64 / total,
            1e-13,
        );
        if k < n {
            relative(
                binomial.sf(k),
                weights[i + 1..].iter().sum::<u128>() as f64 / total,
                1e-13,
            );
        }
    }
    assert_eq!((binomial.sf(n), binomial.pmf(n + 1)), (0.0, 0.0));
}

#[test]
fn hypergeometric_matches_integer_arithmetic() {
    for (population, marked, draws) in [
        (60, 25, 18),
        (30, 28, 20),
        (12, 4, 12),
        (9, 0, 5),
        (0, 0, 0),
    ] {
        let distribution = Hypergeometric::new(population, marked, draws).unwrap();
        let (low, high) = distribution.support();
        let high = high.unwrap();
        let weight = |k: u64| choose(marked, k) * choose(population - marked, draws - k);
        let total = choose(population, draws) as f64;
        for k in low..=high {
            relative(distribution.pmf(k), weight(k) as f64 / total, 1e-13);
            let lower: u128 = (low..=k).map(weight).sum();
            relative(distribution.cdf(k), lower as f64 / total, 1e-13);
            if k < high {
                let upper: u128 = (k + 1..=high).map(weight).sum();
                relative(distribution.sf(k), upper as f64 / total, 1e-13);
            }
        }
    }
}

#[test]
fn negative_binomial_counts_failures() {
    // Fewer than `size` successes in `size + k` trials means more than k failures.
    let waiting = NegativeBinomial::new(6.0, 0.3).unwrap();
    for k in [0, 3, 14, 60] {
        let trials = Binomial::new(6 + k, 0.3).unwrap();
        relative(waiting.sf(k), trials.cdf(5), 1e-13);
        relative(waiting.cdf(k), trials.sf(5), 1e-13);
    }
    // Size 1 is the geometric distribution.
    let geometric = NegativeBinomial::new(1.0, 0.2).unwrap();
    relative(geometric.pmf(9), 0.2 * 0.8_f64.powi(9), 1e-14);
    // For a large size and a fixed mean it approaches the Poisson distribution.
    let near_poisson = NegativeBinomial::with_mean(1e12, 3.0).unwrap();
    let poisson = Poisson::new(3.0).unwrap();
    relative(near_poisson.pmf(5), poisson.pmf(5), 1e-11);
    relative(near_poisson.sf(5), poisson.sf(5), 1e-11);
    assert_eq!(NegativeBinomial::with_mean(3.0, 0.0).unwrap().pmf(0), 1.0);
}

#[test]
fn degenerate_discrete_distributions() {
    assert_eq!(Binomial::new(5, 0.0).unwrap().cdf(0), 1.0);
    assert_eq!(Binomial::new(5, 1.0).unwrap().cdf(4), 0.0);
    assert_eq!(Binomial::new(5, 1.0).unwrap().pmf(5), 1.0);
    assert_eq!(Binomial::new(0, 0.3).unwrap().quantile(0.7), Some(0));
    assert_eq!(Poisson::new(0.0).unwrap().cdf(0), 1.0);
    assert_eq!(Poisson::new(0.0).unwrap().pmf(1), 0.0);
    assert_eq!(NegativeBinomial::new(2.5, 1.0).unwrap().cdf(0), 1.0);
}

#[test]
fn student_t_closed_forms() {
    for x in [1e-8, 0.3, 1.0, 1.7, 12.0, 1e5, 1e20] {
        relative(t(1.0).sf(x), libm::atan2(1.0, x) / PI, 1e-14);
        let root = f64::sqrt(x * x + 2.0);
        relative(t(2.0).sf(x), 1.0 / (root * (root + x)), 1e-14);
        relative(
            t(2.0).pdf(x),
            1.0 / (root * root * root),
            1e-14 + 1e-15 * libm::log1p(x),
        );
    }
    // Abramowitz and Stegun 26.7.4 for four degrees of freedom.
    let x: f64 = 2.5;
    let sine = x / f64::sqrt(4.0 + x * x);
    relative(
        t(4.0).cdf(x),
        0.5 + 0.5 * sine * (1.0 + 0.5 * (1.0 - sine * sine)),
        1e-15,
    );
}

#[test]
fn student_t_with_many_degrees_of_freedom_approaches_the_normal() {
    // P(T > x) = P(Z > x) + phi(x) (x^3 + x) / (4 df) + O(1 / df^2)
    for df in [1e8, 1e10, 1e15] {
        for x in [0.5, 2.0, 6.0] {
            let correction = normal_pdf(x) * (x * x * x + x) / (4.0 * df);
            let tolerance = 1e-13 + 1e4 / (df * df) * 1e2;
            relative(t(df).sf(x), normal_sf(x) + correction, tolerance);
        }
    }
}

#[test]
fn f_closed_forms_and_relations() {
    for df in [1.0, 5.0, 1e3, 1e9] {
        for x in [0.01, 1.0, 4.0, 30.0] {
            let exact = libm::exp(-0.5 * df * libm::log1p(2.0 * x / df));
            relative(FisherF::new(2.0, df).unwrap().sf(x), exact, 2e-14);
            // The square of a t value has an F distribution.
            relative(
                FisherF::new(1.0, df).unwrap().sf(x),
                t(df).two_sided(f64::sqrt(x)),
                2e-14,
            );
        }
    }
    let (f, inverse) = (
        FisherF::new(7.0, 3.0).unwrap(),
        FisherF::new(3.0, 7.0).unwrap(),
    );
    relative(f.sf(9.0), inverse.cdf(1.0 / 9.0), 1e-14);
    relative(f.upper_quantile(1e-9), 1.0 / inverse.quantile(1e-9), 1e-13);
}

#[test]
fn incomplete_beta_closed_forms() {
    for b in [0.3, 2.0, 1e3, 1e7] {
        for u in [0.01, 1.0, 8.0] {
            let x = 1.0 - libm::exp(-u / b);
            let y = 1.0 - x;
            let exact = -libm::expm1(b * libm::log1p(-x));
            relative(beta_tails(1.0, b, x, y).lower, exact, 2e-14);
        }
    }
    // The arcsine distribution.
    for x in [1e-12, 0.1, 0.5, 0.9] {
        let exact = 2.0 / PI * libm::asin(f64::sqrt(x));
        relative(Beta::new(0.5, 0.5).unwrap().cdf(x), exact, 1e-14);
    }
    // I_x(a, b) = I_x(a + 1, b) + x^a y^b / (a B(a, b)) across the switch to quadrature.
    for (a, b) in [(999.5, 2000.0), (5e4, 1e3), (1e6, 1e6)] {
        for z in [-3.0, -0.2, 0.4, 3.0] {
            let mean = a / (a + b);
            let x = mean + z * f64::sqrt(mean * (1.0 - mean) / (a + b));
            let y = 1.0 - x;
            let step = libm::exp(a * libm::log(x) + b * libm::log(y) - ln_beta(a, b)) / a;
            let (here, next) = (beta_tails(a, b, x, y), beta_tails(a + 1.0, b, x, y));
            let sum = next.lower + step;
            // The reference loses digits because its logarithm is of the order of a + b.
            relative(
                here.lower,
                sum,
                1e-13 + 4.0 * (a + b) * f64::EPSILON * step / sum,
            );
        }
    }
}

#[test]
fn normal_tail_and_its_logarithm() {
    // Elementary bounds of the Mills ratio; at z = 38 they agree within a factor 1 + 7e-4.
    for z in [10.0, 25.0, 38.0] {
        let ratio = normal_sf(z) / normal_pdf(z);
        assert!(ratio < 1.0 / z && ratio > z / (z * z + 1.0));
    }
    // Continued fraction z + 1/(z + 2/(z + 3/(z + ...))) of the inverse ratio.
    for z in [3.0, 8.0, 29.9, 30.1, 37.0, 1e3] {
        let inverse = (1..400).rev().fold(z, |tail, k| z + f64::from(k) / tail);
        let exact = -0.5 * z * z - 0.5 * libm::log(2.0 * PI) - libm::log(inverse);
        relative(ln_normal_sf(z), exact, 1e-15);
        if z < 38.0 {
            let ratio = normal_sf(z) / normal_pdf(z);
            relative(ratio, 1.0 / inverse, 2e-15);
        }
    }
    relative(ln_normal_sf(-6.0), -normal_sf(6.0), 1e-9);
    assert_eq!((normal_cdf(-50.0), normal_cdf(50.0)), (0.0, 1.0));
}

#[test]
fn normal_quantile_inverts_every_probability() {
    for exponent in 1..=300 {
        let p = 0.5 * libm::pow(10.0, -f64::from(exponent));
        let x = normal_quantile(p);
        // A relative error of EPSILON in x changes the probability by a factor 1 + x^2 EPSILON.
        relative(normal_cdf(x), p, 4.0 * (1.0 + x * x) * f64::EPSILON);
    }
    assert!((normal_quantile(0.975) - 1.959_963_984_540_054).abs() < 1e-15);
    assert_eq!(normal_quantile(0.25), -normal_quantile(0.75));
    assert!(normal_quantile(1.5).is_nan() && normal_quantile(f64::NAN).is_nan());
    assert_eq!(
        (normal_quantile(0.0), normal_quantile(1.0)),
        (f64::NEG_INFINITY, f64::INFINITY)
    );
}

#[test]
fn gamma_function_and_derivatives() {
    let euler = std::f64::consts::EULER_GAMMA;
    assert!((digamma(0.5) + euler + 2.0 * LN_2).abs() < 1e-14);
    assert!((digamma(1.0) + euler).abs() < 1e-14);
    relative(trigamma(1.0), PI * PI / 6.0, 1e-14);
    relative(trigamma(0.5), PI * PI / 2.0, 1e-14);
    for x in [0.01, 3.7, 11.9, 12.1, 1e6] {
        assert!((digamma(x + 1.0) - digamma(x) - 1.0 / x).abs() < 1e-13 * (1.0 + 1.0 / x));
        relative(trigamma(x) - 1.0 / (x * x), trigamma(x + 1.0), 1e-9);
    }
    // B(a, 1) = 1/a, B(a, 2) = 1/(a (a + 1)), across the switch to Stirling's formula.
    for a in [1e-9_f64, 0.5, 9.0, 11.0, 1e5, 1e12] {
        assert!((ln_beta(a, 1.0) + libm::log(a)).abs() < 1e-13);
        let exact = -libm::log(a) - libm::log(a + 1.0);
        assert!((ln_beta(2.0, a) - exact).abs() < 1e-13);
    }
    relative(
        ln_beta(6.5, 14.5),
        ln_gamma(6.5) + ln_gamma(14.5) - ln_gamma(21.0),
        1e-14,
    );
}

#[test]
fn elementary_distributions() {
    let logistic = Logistic::new(1.0, 2.0).unwrap();
    relative(
        logistic.sf(81.0),
        libm::exp(-40.0) / (1.0 + libm::exp(-40.0)),
        1e-15,
    );
    relative(
        logistic.pdf(3.0),
        0.5 * logistic.cdf(3.0) * logistic.sf(3.0),
        1e-15,
    );
    relative(Cauchy::new(0.0, 1.0).unwrap().sf(1e30), 1e-30 / PI, 1e-15);
    // Shape 1 is the exponential distribution.
    let weibull = Weibull::new(1.0, 4.0).unwrap();
    relative(weibull.cdf(1e-20), 0.25e-20, 1e-15);
    relative(weibull.pdf(2.0), 0.25 * libm::exp(-0.5), 1e-15);
    let log_normal = LogNormal::new(0.5, 2.0).unwrap();
    relative(log_normal.quantile(0.5), libm::exp(0.5), 1e-15);
    relative(
        log_normal.sf(7.0),
        Normal::new(0.5, 2.0).unwrap().sf(libm::log(7.0)),
        1e-15,
    );
}

#[test]
fn noncentral_chi_squared_with_one_degree_of_freedom() {
    // X = (Z + d)^2, so P(X > x) = P(Z > sqrt(x) - d) + P(Z > sqrt(x) + d).
    for d in [0.0, 0.5, 3.0, 40.0, 300.0] {
        let distribution = NoncentralChiSquared::new(1.0, d * d).unwrap();
        for shift in [-6.0, -1.0, 0.7, 5.0] {
            let root: f64 = d + shift;
            if root <= 0.0 {
                continue;
            }
            let upper = normal_sf(shift) + normal_sf(root + d);
            let lower = normal_cdf(shift) - normal_cdf(-root - d);
            // The input root^2 is rounded, which moves z by root EPSILON.
            let tolerance = 1e-13 + 20.0 * root * f64::EPSILON;
            let tails = distribution.tails(root * root);
            relative(tails.upper, upper, tolerance.max(1e-15 / upper));
            relative(tails.lower, lower, tolerance.max(1e-15 / lower));
            let density = (normal_pdf(shift) + normal_pdf(root + d)) / (2.0 * root);
            relative(distribution.pdf(root * root), density, tolerance);
        }
    }
}

#[test]
fn noncentral_t_relations() {
    for df in [0.7, 1.0, 5.0, 200.0, 1e6] {
        for x in [-30.0, -1.5, 0.0, 0.4, 3.0] {
            let central = NoncentralT::new(df, 0.0).unwrap();
            relative(central.cdf(x), t(df).cdf(x), 1e-12);
            relative(central.pdf(x), t(df).pdf(x), 1e-12);
            let (plus, minus) = (
                NoncentralT::new(df, 1.3).unwrap(),
                NoncentralT::new(df, -1.3).unwrap(),
            );
            relative(plus.cdf(x), minus.sf(-x), 1e-13);
            // At zero only the sign of Z + delta matters.
            relative(plus.cdf(0.0), normal_cdf(-1.3), 1e-13);
        }
    }
}

/// Far out only small sample deviations contribute, so `t e^u` must not be formed as a difference.
#[test]
fn noncentral_t_heavy_tails() {
    for x in [1e3, 3.756_140_902_941_493_3e6, 1e9, 1e12] {
        let cauchy = NoncentralT::new(1.0, 0.0).unwrap();
        relative(cauchy.sf(x), libm::atan2(1.0, x) / PI, 1e-13);
        relative(cauchy.cdf(-x), libm::atan2(1.0, x) / PI, 1e-13);
        for (df, delta) in [(1.0, 3.0), (1.5, 15.0), (2.0, 4.0)] {
            let nct = NoncentralT::new(df, delta).unwrap();
            let ncf = NoncentralF::new(1.0, df, delta * delta).unwrap();
            relative(ncf.sf(x * x), nct.sf(x) + nct.cdf(-x), 1e-12);
        }
    }
    // The failing input of issue #31.
    let p = 8.474_386_196_386_454e-8;
    let cauchy = NoncentralT::new(1.0, 0.0).unwrap();
    relative(cauchy.quantile(p), -1.0 / libm::tan(PI * p), 1e-12);
}

/// `T^2` has a noncentral F distribution: an integral against a sum of beta ratios.
#[test]
fn noncentral_f_agrees_with_noncentral_t() {
    for (df, delta) in [(3.0, 0.5), (12.0, 2.0), (60.0, 9.0), (500.0, 30.0)] {
        let nct = NoncentralT::new(df, delta).unwrap();
        let ncf = NoncentralF::new(1.0, df, delta * delta).unwrap();
        for ratio in [0.5, 0.95, 1.2, 2.0] {
            let x = ratio * delta;
            let upper = nct.sf(x) + nct.cdf(-x);
            let lower = nct.cdf(x) - nct.cdf(-x);
            let tails = ncf.tails(x * x);
            relative(tails.upper, upper, 1e-12_f64.max(1e-15 / upper));
            relative(tails.lower, lower, 1e-12_f64.max(1e-15 / lower));
            relative(
                ncf.pdf(x * x),
                (nct.pdf(x) + nct.pdf(-x)) / (2.0 * x),
                1e-12,
            );
        }
    }
    // Without noncentrality both reduce to the central distributions.
    let (central, f) = (
        NoncentralF::new(4.0, 9.0, 0.0).unwrap(),
        FisherF::new(4.0, 9.0).unwrap(),
    );
    relative(central.sf(3.3), f.sf(3.3), 1e-15);
    let (central, chi) = (
        NoncentralChiSquared::new(4.0, 0.0).unwrap(),
        ChiSquared::new(4.0).unwrap(),
    );
    relative(central.sf(3.3), chi.sf(3.3), 1e-15);
}

#[test]
fn studentized_range_of_two_groups_is_a_t_value() {
    for df in [1.0, 2.5, 10.0, 120.0, 1e6] {
        let range = StudentizedRange::new(2, df).unwrap();
        for x in [1e-4, 0.5, 2.0, 7.0, 25.0, 1e3, 1e7] {
            let q = x * std::f64::consts::SQRT_2;
            let upper = t(df).two_sided(x);
            if upper < 1e-290 {
                assert!(range.sf(q) < 1e-280);
                continue;
            }
            relative(range.sf(q), upper, 1e-11);
            let lower = 2.0 * (t(df).cdf(x) - 0.5);
            relative(range.cdf(q), lower, 1e-11_f64.max(1e-15 / lower));
            relative(range.pdf(q), std::f64::consts::SQRT_2 * t(df).pdf(x), 1e-11);
        }
    }
}

/// With few degrees of freedom the integral over the standard deviation starts at a huge range.
#[test]
fn studentized_range_heavy_tails() {
    for df in [1.0, 1.5, 3.0] {
        let two = StudentizedRange::new(2, df).unwrap();
        for groups in [3, 37] {
            let range = StudentizedRange::new(groups, df).unwrap();
            let pairs = f64::from(groups * (groups - 1) / 2);
            for q in [1e4, 1e6, 1e8] {
                let (one_pair, any_pair) = (two.sf(q), range.sf(q));
                assert!(one_pair < any_pair && any_pair < pairs * one_pair);
                // The tail is a power of q.
                let decade = range.sf(10.0 * q) / any_pair;
                relative(decade, libm::pow(10.0, -df), 1e-6);
            }
        }
    }
    // The search for these quantiles visits q = 1e14, where the integral never ended.
    for (groups, df, p) in [
        (22, 1.033_589_134_731_859_3, 2.244_473_853_216_640_5e-8),
        (39, 1.032_035_088_266_506_4, 3.902_408_067_111_402e-8),
        (8, 1.121_919_141_975_656_2, 1.217_615_382_484_080_5e-8),
    ] {
        let range = StudentizedRange::new(groups, df).unwrap();
        relative(range.sf(range.upper_quantile(p)), p, 1e-11);
        assert_eq!(range.cdf(1e200), 1.0);
    }
}

#[test]
fn studentized_range_with_known_variance() {
    // The difference of two values has variance 2, so P(range > w) = 2 P(Z > w / sqrt 2).
    let two = StudentizedRange::new(2, f64::INFINITY).unwrap();
    relative(
        two.sf(3.0),
        2.0 * normal_sf(3.0 / std::f64::consts::SQRT_2),
        1e-13,
    );
    for groups in [3, 20, 500] {
        let limit = StudentizedRange::new(groups, f64::INFINITY).unwrap();
        // The integral meets its asymptotic form, which is used beyond w = 40.
        let w = 39.0;
        let pairs = f64::from(groups * (groups - 1));
        let z = w / std::f64::consts::SQRT_2;
        relative(limit.sf(w), pairs * normal_sf(z), 1e-11);
        relative(
            limit.pdf(w),
            pairs * normal_pdf(z) / std::f64::consts::SQRT_2,
            1e-11,
        );
        let large = StudentizedRange::new(groups, 1e13).unwrap();
        relative(large.sf(4.0), limit.sf(4.0), 1e-10);
        // At most k (k - 1) / 2 pairs can differ by more than w, and far out only one does.
        let bound = f64::from(groups * (groups - 1)) * normal_sf(20.0 / std::f64::consts::SQRT_2);
        let tail = limit.sf(20.0);
        assert!(tail < bound && tail > 0.99 * bound, "{tail:e} {bound:e}");
    }
}

#[test]
fn density_is_the_derivative_of_the_distribution_function() {
    let cases: Vec<(&str, Box<dyn Continuous>, f64)> = vec![
        ("normal", Box::new(Normal::new(1.0, 2.0).unwrap()), 1.7),
        (
            "log-normal",
            Box::new(LogNormal::new(0.2, 0.7).unwrap()),
            1.1,
        ),
        ("logistic", Box::new(Logistic::new(1.0, 3.0).unwrap()), -2.0),
        ("Cauchy", Box::new(Cauchy::new(1.0, 3.0).unwrap()), 5.0),
        ("Weibull", Box::new(Weibull::new(1.7, 3.0).unwrap()), 2.0),
        ("gamma", Box::new(Gamma::new(2.3, 0.7).unwrap()), 1.3),
        (
            "large gamma",
            Box::new(Gamma::new(500.0, 1.0).unwrap()),
            510.0,
        ),
        ("chi-squared", Box::new(ChiSquared::new(7.0).unwrap()), 5.0),
        ("beta", Box::new(Beta::new(2.5, 4.0).unwrap()), 0.3),
        (
            "large beta",
            Box::new(Beta::new(2500.0, 4000.0).unwrap()),
            0.39,
        ),
        ("F", Box::new(FisherF::new(3.0, 11.0).unwrap()), 1.4),
        ("t", Box::new(t(6.0)), -1.2),
        (
            "noncentral chi-squared",
            Box::new(NoncentralChiSquared::new(4.0, 6.0).unwrap()),
            8.0,
        ),
        (
            "noncentral F",
            Box::new(NoncentralF::new(3.0, 20.0, 5.0).unwrap()),
            2.5,
        ),
        (
            "noncentral t",
            Box::new(NoncentralT::new(8.0, 1.5).unwrap()),
            2.0,
        ),
        (
            "studentized range",
            Box::new(StudentizedRange::new(4, 12.0).unwrap()),
            3.0,
        ),
    ];
    for (name, distribution, x) in cases {
        let h = 1e-4 * x.abs();
        let difference = |h: f64| (distribution.cdf(x + h) - distribution.cdf(x - h)) / (2.0 * h);
        // One Richardson step removes the error of order h^2.
        let slope = (4.0 * difference(h) - difference(2.0 * h)) / 3.0;
        let density = distribution.pdf(x);
        assert!(
            (slope / density - 1.0).abs() < 1e-9,
            "{name}: {slope} {density}"
        );
    }
}

#[test]
fn ends_of_the_support() {
    assert_eq!(ChiSquared::new(1.0).unwrap().pdf(0.0), f64::INFINITY);
    assert_eq!(ChiSquared::new(2.0).unwrap().pdf(0.0), 0.5);
    assert_eq!(ChiSquared::new(3.0).unwrap().pdf(0.0), 0.0);
    assert_eq!(FisherF::new(2.0, 5.0).unwrap().pdf(0.0), 1.0);
    relative(Beta::new(1.0, 3.0).unwrap().pdf(0.0), 3.0, 1e-15);
    relative(
        NoncentralChiSquared::new(2.0, 3.0).unwrap().pdf(0.0),
        0.5 * libm::exp(-1.5),
        1e-15,
    );
    assert_eq!(ChiSquared::new(3.0).unwrap().sf(-1.0), 1.0);
    assert_eq!(ChiSquared::new(3.0).unwrap().sf(f64::INFINITY), 0.0);
    assert_eq!(FisherF::new(3.0, 4.0).unwrap().cdf(f64::INFINITY), 1.0);
    assert_eq!(Gamma::new(3.0, 1.0).unwrap().quantile(0.0), 0.0);
    assert_eq!(t(3.0).quantile(1.0), f64::INFINITY);
    assert!(t(3.0).cdf(f64::NAN).is_nan() && t(3.0).quantile(-0.1).is_nan());
    assert!(StudentizedRange::new(3, 5.0).unwrap().sf(f64::NAN).is_nan());
}

#[test]
fn invalid_parameters_are_named() {
    assert_eq!(
        StudentT::new(-1.0).unwrap_err().to_string(),
        "degrees of freedom must be a positive finite number"
    );
    assert!(Normal::new(f64::NAN, 1.0).is_err());
    assert!(Binomial::new(3, 1.1).is_err() && Binomial::new(u64::MAX, 0.5).is_err());
    assert!(Hypergeometric::new(5, 6, 1).is_err());
    assert!(NegativeBinomial::new(1.0, 0.0).is_err());
    assert!(StudentizedRange::new(1, 5.0).is_err());
}
