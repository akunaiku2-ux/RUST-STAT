//! Noncentral chi-squared, F and t distributions.

use super::beta::f_to_beta;
use super::gamma::sample_sd_ratio;
use super::{
    Continuous, Discrete, ParameterError, Poisson, Tail, finite, non_negative, positive,
    solve_positive, solve_tail,
};
use crate::quadrature::ln_integral;
use crate::random::RandomBits;
use crate::special::{
    Tails, beta_tails_at, exp_m1_minus, gamma_tails, ln_beta_weight, ln_gamma_weight,
    ln_normal_pdf, ln_normal_sf, stirling_error,
};

/// `ln sum_{j >= 0} Poisson(j; mean) exp(ln_component(j))`.
///
/// All terms are positive, so nothing cancels. Their logarithm is concave in `j`. The sum starts at
/// the largest term and goes outwards in both directions, which works for any `mean`.
/// `component_rises` tells in which direction a component that has underflowed would reappear.
fn ln_poisson_mixture(mean: f64, component_rises: bool, ln_component: impl Fn(f64) -> f64) -> f64 {
    let ln_term = |j: f64| ln_gamma_weight(j, mean) + ln_component(j);
    let rising = |j: f64| {
        let (here, next) = (ln_term(j), ln_term(j + 1.0));
        next > here || (component_rises && here == f64::NEG_INFINITY && next == here)
    };
    // Largest term: the first j after which the terms no longer rise.
    let mut high = mean.floor();
    let mut low = -1.0;
    let mut step = 1.0;
    while high < 1e15 && rising(high) {
        low = high;
        high += step;
        step *= 2.0;
    }
    while high - low > 1.0 {
        let middle = (0.5 * (low + high)).floor();
        if rising(middle) {
            low = middle;
        } else {
            high = middle;
        }
    }
    let peak = high;
    let top = ln_term(peak);
    if !top.is_finite() {
        return top;
    }
    let mut sum = 1.0;
    for direction in [1.0, -1.0] {
        let mut j = peak + direction;
        while j >= 0.0 {
            let next = sum + libm::exp(ln_term(j) - top);
            if next == sum {
                break;
            }
            sum = next;
            j += direction;
        }
    }
    top + libm::log(sum)
}

/// Tails of a mixture of distributions that move to the right as `j` grows. `below_centre` selects
/// the tail that is computed directly.
fn mixed_tails(mean: f64, below_centre: bool, tails: impl Fn(f64) -> Tails) -> Tails {
    if below_centre {
        let ln_lower = ln_poisson_mixture(mean, false, |j| libm::log(tails(j).lower));
        let lower = libm::exp(ln_lower).min(1.0);
        Tails {
            lower,
            upper: 1.0 - lower,
        }
    } else {
        let ln_upper = ln_poisson_mixture(mean, true, |j| libm::log(tails(j).upper));
        let upper = libm::exp(ln_upper).min(1.0);
        Tails {
            lower: 1.0 - upper,
            upper,
        }
    }
}

/// Distribution of the sum of `df` squared normal variables with variance 1, whose squared means add
/// up to `noncentrality`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NoncentralChiSquared {
    df: f64,
    noncentrality: f64,
}

impl NoncentralChiSquared {
    /// Creates the noncentral chi-squared distribution with positive `df` and nonnegative `noncentrality`.
    pub fn new(df: f64, noncentrality: f64) -> Result<Self, ParameterError> {
        Ok(Self {
            df: positive("degrees of freedom", df)?,
            noncentrality: non_negative("noncentrality", noncentrality)?,
        })
    }
}

impl Continuous for NoncentralChiSquared {
    fn support(&self) -> (f64, f64) {
        (0.0, f64::INFINITY)
    }

    fn ln_pdf(&self, x: f64) -> f64 {
        if x < 0.0 {
            return f64::NEG_INFINITY;
        }
        if x == 0.0 {
            // Only the first component contributes.
            let value = -0.5 * self.noncentrality - std::f64::consts::LN_2;
            return super::ln_density_at_end(0.5 * self.df, value);
        }
        ln_poisson_mixture(0.5 * self.noncentrality, false, |j| {
            let shape = 0.5 * self.df + j;
            ln_gamma_weight(shape, 0.5 * x) + libm::log(shape)
        }) - libm::log(x)
    }

    fn tails(&self, x: f64) -> Tails {
        let x = x.max(0.0);
        let below = x < self.df + self.noncentrality;
        mixed_tails(0.5 * self.noncentrality, below, |j| {
            gamma_tails(0.5 * self.df + j, 0.5 * x)
        })
    }

    fn tail_quantile(&self, tail: Tail, p: f64) -> f64 {
        solve_positive(tail, p, self.df + self.noncentrality, |x| self.tails(x))
    }

    fn sample<R: RandomBits + ?Sized>(&self, random: &mut R) -> f64 {
        2.0 * libm::exp(ln_noncentral_gamma(random, self.df, self.noncentrality))
    }
}

/// Logarithm of half a noncentral chi-squared value.
fn ln_noncentral_gamma(
    random: &mut (impl RandomBits + ?Sized),
    df: f64,
    noncentrality: f64,
) -> f64 {
    let extra = poisson_variate(random, 0.5 * noncentrality);
    random.ln_gamma_variate(0.5 * df + extra)
}

fn poisson_variate(random: &mut (impl RandomBits + ?Sized), mean: f64) -> f64 {
    // The constructor rejects only means that no realistic noncentrality reaches.
    Poisson::new(mean).map_or(mean, |poisson| poisson.sample(random) as f64)
}

/// Distribution of the F statistic when the null hypothesis is false.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NoncentralF {
    df1: f64,
    df2: f64,
    noncentrality: f64,
}

impl NoncentralF {
    /// Creates the noncentral F distribution with positive degrees of freedom and nonnegative `noncentrality`.
    pub fn new(df1: f64, df2: f64, noncentrality: f64) -> Result<Self, ParameterError> {
        Ok(Self {
            df1: positive("numerator degrees of freedom", df1)?,
            df2: positive("denominator degrees of freedom", df2)?,
            noncentrality: non_negative("noncentrality", noncentrality)?,
        })
    }

    /// Mean of the numerator, which is close to the median of the distribution.
    fn centre(&self) -> f64 {
        1.0 + self.noncentrality / self.df1
    }
}

impl Continuous for NoncentralF {
    fn support(&self) -> (f64, f64) {
        (0.0, f64::INFINITY)
    }

    fn ln_pdf(&self, x: f64) -> f64 {
        if x < 0.0 || x == f64::INFINITY {
            return f64::NEG_INFINITY;
        }
        if x == 0.0 {
            return super::ln_density_at_end(0.5 * self.df1, -0.5 * self.noncentrality);
        }
        let (part, rest, lambda) = f_to_beta(self.df1, self.df2, x);
        ln_poisson_mixture(0.5 * self.noncentrality, false, |j| {
            ln_beta_weight(
                0.5 * self.df1 + j,
                0.5 * self.df2,
                part,
                rest,
                lambda + j * rest,
            )
        }) - libm::log(x)
    }

    fn tails(&self, x: f64) -> Tails {
        let x = x.max(0.0);
        let (part, rest, lambda) = f_to_beta(self.df1, self.df2, x);
        mixed_tails(0.5 * self.noncentrality, x < self.centre(), |j| {
            beta_tails_at(
                0.5 * self.df1 + j,
                0.5 * self.df2,
                part,
                rest,
                lambda + j * rest,
            )
        })
    }

    fn tail_quantile(&self, tail: Tail, p: f64) -> f64 {
        solve_positive(tail, p, self.centre(), |x| self.tails(x))
    }

    fn sample<R: RandomBits + ?Sized>(&self, random: &mut R) -> f64 {
        let numerator = ln_noncentral_gamma(random, self.df1, self.noncentrality);
        let ratio = numerator - random.ln_gamma_variate(0.5 * self.df2);
        libm::exp(ratio + libm::log(self.df2) - libm::log(self.df1))
    }
}

/// Integrals over `u = ln S`, where `df S^2` has a chi-squared distribution.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct LnSampleSd {
    df: f64,
    ln_constant: f64,
}

impl LnSampleSd {
    pub(super) fn new(df: f64) -> Self {
        let a = 0.5 * df;
        let ln_constant =
            std::f64::consts::LN_2 + 0.5 * libm::log(a / std::f64::consts::TAU) - stirling_error(a);
        Self { df, ln_constant }
    }

    /// `ln` of the expected value of `exp(ln_g(u))`.
    pub(super) fn ln_expectation(&self, ln_g: impl Fn(f64) -> f64) -> f64 {
        let ln_f = |u: f64| {
            // Density of u: constant * exp(-(df / 2) (e^(2u) - 1 - 2u)).
            let ln_density = -0.5 * self.df * exp_m1_minus(2.0 * u);
            if ln_density == f64::NEG_INFINITY {
                ln_density
            } else {
                ln_density + ln_g(u)
            }
        };
        self.ln_constant + ln_integral(ln_f, 0.0, 1.0 / (self.df + 1.0).sqrt())
    }
}

/// Distribution of `(Z + delta) / S`, where `Z` is standard normal and `df S^2` is an independent
/// chi-squared variable.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NoncentralT {
    delta: f64,
    sd: LnSampleSd,
}

impl NoncentralT {
    /// Creates the noncentral t distribution with positive `df` and finite noncentrality `delta`.
    pub fn new(df: f64, delta: f64) -> Result<Self, ParameterError> {
        Ok(Self {
            delta: finite("noncentrality", delta)?,
            sd: LnSampleSd::new(positive("degrees of freedom", df)?),
        })
    }

    /// `t e^u - delta`. Near `u = 0` the difference `t - delta` is formed first, because it is exact
    /// there. For small `e^u` that form would cancel: its error is proportional to `t`, not to
    /// `t e^u`.
    fn deviation(&self, t: f64, u: f64) -> f64 {
        if u < -std::f64::consts::LN_2 {
            t * libm::exp(u) - self.delta
        } else {
            (t - self.delta) + t * libm::expm1(u)
        }
    }
}

impl Continuous for NoncentralT {
    fn support(&self) -> (f64, f64) {
        (f64::NEG_INFINITY, f64::INFINITY)
    }

    fn ln_pdf(&self, x: f64) -> f64 {
        if x.is_infinite() {
            return f64::NEG_INFINITY;
        }
        self.sd
            .ln_expectation(|u| u + ln_normal_pdf(self.deviation(x, u)))
    }

    fn tails(&self, x: f64) -> Tails {
        if x == f64::INFINITY {
            return Tails {
                lower: 1.0,
                upper: 0.0,
            };
        }
        if x == f64::NEG_INFINITY {
            return Tails {
                lower: 0.0,
                upper: 1.0,
            };
        }
        // Both tails are integrals of positive functions, so either one can be computed directly.
        if x < self.delta {
            let ln_lower = self
                .sd
                .ln_expectation(|u| ln_normal_sf(-self.deviation(x, u)));
            let lower = libm::exp(ln_lower).min(1.0);
            Tails {
                lower,
                upper: 1.0 - lower,
            }
        } else {
            let ln_upper = self
                .sd
                .ln_expectation(|u| ln_normal_sf(self.deviation(x, u)));
            let upper = libm::exp(ln_upper).min(1.0);
            Tails {
                lower: 1.0 - upper,
                upper,
            }
        }
    }

    fn tail_quantile(&self, tail: Tail, p: f64) -> f64 {
        let step = 1.0 + self.delta.abs() / (self.sd.df + 1.0).sqrt();
        solve_tail(tail, p, (self.delta, step), (-1e300, 1e300), |x| {
            self.tails(x)
        })
    }

    fn sample<R: RandomBits + ?Sized>(&self, random: &mut R) -> f64 {
        (random.normal() + self.delta) / sample_sd_ratio(random, self.sd.df)
    }
}
