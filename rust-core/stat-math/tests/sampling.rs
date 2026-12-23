//! Random variates follow the distribution function that belongs to them.

use stat_math::distribution::{
    Beta, Binomial, Cauchy, ChiSquared, Continuous, Discrete, FisherF, Gamma, Hypergeometric,
    LogNormal, Logistic, NegativeBinomial, NoncentralChiSquared, NoncentralF, NoncentralT, Normal,
    Poisson, StudentT, StudentizedRange, Weibull,
};
use stat_math::random::RandomBits;

/// SplitMix64, a small generator for tests only.
struct SplitMix(u64);

impl RandomBits for SplitMix {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
}

const DRAWS: u32 = 20_000;
/// The seed is fixed, so a failure is reproducible and means a wrong sampler.
const SMALLEST_P_VALUE: f64 = 1e-4;

fn check(name: &str, observed: &[u32], expected: &[f64]) {
    let mut statistic = 0.0;
    let mut cells = 0.0;
    // Neighbouring cells are pooled until ten values are expected.
    let (mut pooled_observed, mut pooled_expected) = (0.0, 0.0);
    for (&count, &probability) in observed.iter().zip(expected) {
        pooled_observed += f64::from(count);
        pooled_expected += probability * f64::from(DRAWS);
        if pooled_expected >= 10.0 {
            let gap = pooled_observed - pooled_expected;
            statistic += gap * gap / pooled_expected;
            cells += 1.0;
            (pooled_observed, pooled_expected) = (0.0, 0.0);
        }
    }
    assert!(
        pooled_observed <= 40.0,
        "{name}: {pooled_observed} values in the last tail"
    );
    if cells > 1.0 {
        let p = ChiSquared::new(cells - 1.0).unwrap().sf(statistic);
        assert!(
            p > SMALLEST_P_VALUE,
            "{name}: chi-squared {statistic} on {cells} cells, p = {p}"
        );
    }
}

fn check_continuous<D: Continuous>(name: &str, distribution: &D) {
    let mut random = SplitMix(20_261_223);
    let mut observed = [0; 50];
    for _ in 0..DRAWS {
        let u = distribution.cdf(distribution.sample(&mut random));
        observed[((u * 50.0) as usize).min(49)] += 1;
    }
    check(name, &observed, &[0.02; 50]);
}

fn check_discrete<D: Discrete>(name: &str, distribution: &D) {
    let mut random = SplitMix(1);
    let last = distribution.upper_quantile(1e-7).unwrap();
    let first = distribution.quantile(1e-7).unwrap();
    let mut observed = vec![0; (last - first + 1) as usize];
    for _ in 0..DRAWS {
        let k = distribution.sample(&mut random).clamp(first, last);
        observed[(k - first) as usize] += 1;
    }
    let expected: Vec<f64> = (first..=last).map(|k| distribution.pmf(k)).collect();
    check(name, &observed, &expected);
}

#[test]
fn continuous_variates() {
    check_continuous("normal", &Normal::new(-3.0, 0.5).unwrap());
    check_continuous("log-normal", &LogNormal::new(0.0, 1.5).unwrap());
    check_continuous("logistic", &Logistic::new(2.0, 3.0).unwrap());
    check_continuous("Cauchy", &Cauchy::new(2.0, 3.0).unwrap());
    check_continuous("Weibull", &Weibull::new(0.6, 3.0).unwrap());
    check_continuous("gamma 0.05", &Gamma::new(0.05, 2.0).unwrap());
    check_continuous("gamma 1", &Gamma::new(1.0, 2.0).unwrap());
    check_continuous("gamma 300", &Gamma::new(300.0, 2.0).unwrap());
    check_continuous("chi-squared", &ChiSquared::new(3.0).unwrap());
    check_continuous("beta 0.3 0.2", &Beta::new(0.3, 0.2).unwrap());
    check_continuous("beta 8 3", &Beta::new(8.0, 3.0).unwrap());
    check_continuous("F", &FisherF::new(3.0, 7.0).unwrap());
    check_continuous("t", &StudentT::new(2.5).unwrap());
    check_continuous(
        "noncentral chi-squared",
        &NoncentralChiSquared::new(2.0, 9.0).unwrap(),
    );
    check_continuous("noncentral F", &NoncentralF::new(2.0, 11.0, 9.0).unwrap());
}

/// The distribution functions that need nested integrals are checked at a few points only.
#[test]
fn variates_of_the_integral_distributions() {
    fn compare<D: Continuous>(name: &str, distribution: &D) {
        let mut random = SplitMix(7);
        let cuts: Vec<f64> = (1..10)
            .map(|i| distribution.quantile(f64::from(i) / 10.0))
            .collect();
        let mut observed = [0; 10];
        for _ in 0..DRAWS {
            let x = distribution.sample(&mut random);
            observed[cuts.partition_point(|&cut| cut < x)] += 1;
        }
        check(name, &observed, &[0.1; 10]);
    }
    compare("noncentral t", &NoncentralT::new(4.0, 2.0).unwrap());
    compare("studentized range", &StudentizedRange::new(5, 8.0).unwrap());
    compare("range", &StudentizedRange::new(12, f64::INFINITY).unwrap());
}

#[test]
fn discrete_variates() {
    check_discrete("binomial", &Binomial::new(30, 0.2).unwrap());
    check_discrete("binomial, large", &Binomial::new(100_000, 0.45).unwrap());
    check_discrete("binomial, one trial", &Binomial::new(1, 0.9).unwrap());
    check_discrete("Poisson 0.1", &Poisson::new(0.1).unwrap());
    check_discrete("Poisson 25", &Poisson::new(25.0).unwrap());
    check_discrete(
        "negative binomial",
        &NegativeBinomial::new(0.7, 0.1).unwrap(),
    );
    check_discrete("hypergeometric", &Hypergeometric::new(80, 30, 25).unwrap());
    check_discrete(
        "hypergeometric, forced",
        &Hypergeometric::new(20, 18, 15).unwrap(),
    );
}

#[test]
fn degenerate_variates() {
    let mut random = SplitMix(3);
    assert_eq!(Poisson::new(0.0).unwrap().sample(&mut random), 0);
    assert_eq!(Binomial::new(9, 1.0).unwrap().sample(&mut random), 9);
    assert_eq!(Hypergeometric::new(6, 2, 6).unwrap().sample(&mut random), 2);
}

#[test]
fn uniform_values_stay_inside_the_open_interval() {
    struct Constant(u64);
    impl RandomBits for Constant {
        fn next_u64(&mut self) -> u64 {
            self.0
        }
    }
    let (smallest, largest) = (Constant(0).uniform(), Constant(u64::MAX).uniform());
    assert!(smallest > 0.0 && largest < 1.0);
    assert_eq!(1.0 - largest, smallest);
}
