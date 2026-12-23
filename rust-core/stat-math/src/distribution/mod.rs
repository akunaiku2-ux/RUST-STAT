//! Probability distributions.
//!
//! Probabilities come as a pair of tails, of which the smaller one is computed directly. Upper
//! tails are therefore accurate far beyond the point where `1 - cdf` would round to zero.

mod beta;
mod discrete;
mod elementary;
mod gamma;
mod noncentral;
mod studentized_range;

use std::fmt;

pub use beta::{Beta, FisherF, StudentT};
pub use discrete::{Binomial, Hypergeometric, NegativeBinomial, Poisson};
pub use elementary::{Cauchy, LogNormal, Logistic, Normal, Weibull};
pub use gamma::{ChiSquared, Gamma};
pub use noncentral::{NoncentralChiSquared, NoncentralF, NoncentralT};
pub use studentized_range::StudentizedRange;

use crate::random::RandomBits;
use crate::root::find_root;
use crate::special::Tails;

/// A distribution parameter outside its valid range.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ParameterError {
    pub parameter: &'static str,
    pub requirement: &'static str,
}

impl fmt::Display for ParameterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} must be {}", self.parameter, self.requirement)
    }
}

impl std::error::Error for ParameterError {}

fn positive(parameter: &'static str, value: f64) -> Result<f64, ParameterError> {
    if value > 0.0 && value.is_finite() {
        Ok(value)
    } else {
        Err(ParameterError {
            parameter,
            requirement: "a positive finite number",
        })
    }
}

fn finite(parameter: &'static str, value: f64) -> Result<f64, ParameterError> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err(ParameterError {
            parameter,
            requirement: "a finite number",
        })
    }
}

fn non_negative(parameter: &'static str, value: f64) -> Result<f64, ParameterError> {
    if value >= 0.0 && value.is_finite() {
        Ok(value)
    } else {
        Err(ParameterError {
            parameter,
            requirement: "a finite number that is not negative",
        })
    }
}

/// The side on which a probability is measured.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tail {
    Lower,
    Upper,
}

/// A distribution with a density.
pub trait Continuous {
    /// Smallest and largest possible value.
    fn support(&self) -> (f64, f64);

    /// Logarithm of the density.
    fn ln_pdf(&self, x: f64) -> f64;

    /// `P(X <= x)` and `P(X > x)`.
    fn tails(&self, x: f64) -> Tails;

    /// The point with probability `p` in the given tail, for `0 < p <= 0.5`.
    ///
    /// Callers use [`Continuous::quantile`] and [`Continuous::upper_quantile`], which accept every
    /// probability.
    fn tail_quantile(&self, tail: Tail, p: f64) -> f64;

    fn sample<R: RandomBits + ?Sized>(&self, random: &mut R) -> f64
    where
        Self: Sized;

    fn pdf(&self, x: f64) -> f64 {
        libm::exp(self.ln_pdf(x))
    }

    /// `P(X <= x)`.
    fn cdf(&self, x: f64) -> f64 {
        self.tails(x).lower
    }

    /// `P(X > x)`.
    fn sf(&self, x: f64) -> f64 {
        self.tails(x).upper
    }

    /// The `x` with `P(X <= x) = p`; NaN for `p` outside `[0, 1]`.
    fn quantile(&self, p: f64) -> f64 {
        if !(0.0..=1.0).contains(&p) {
            f64::NAN
        } else if p == 0.0 {
            self.support().0
        } else if p == 1.0 {
            self.support().1
        } else if p <= 0.5 {
            self.tail_quantile(Tail::Lower, p)
        } else {
            // The subtraction is exact for p >= 0.5.
            self.tail_quantile(Tail::Upper, 1.0 - p)
        }
    }

    /// The `x` with `P(X > x) = q`; NaN for `q` outside `[0, 1]`.
    ///
    /// Use it for critical values: `quantile(1.0 - q)` loses the digits of a small `q`.
    fn upper_quantile(&self, q: f64) -> f64 {
        if !(0.0..=1.0).contains(&q) {
            f64::NAN
        } else if q == 0.0 {
            self.support().1
        } else if q == 1.0 {
            self.support().0
        } else if q <= 0.5 {
            self.tail_quantile(Tail::Upper, q)
        } else {
            self.tail_quantile(Tail::Lower, 1.0 - q)
        }
    }
}

/// A distribution on the non-negative integers.
pub trait Discrete {
    /// Smallest and largest possible value; `None` if there is no largest value.
    fn support(&self) -> (u64, Option<u64>);

    fn mean(&self) -> f64;

    /// Logarithm of `P(X = k)`.
    fn ln_pmf(&self, k: u64) -> f64;

    /// `P(X <= k)` and `P(X > k)`.
    fn tails(&self, k: u64) -> Tails;

    fn sample<R: RandomBits + ?Sized>(&self, random: &mut R) -> u64
    where
        Self: Sized;

    fn pmf(&self, k: u64) -> f64 {
        libm::exp(self.ln_pmf(k))
    }

    /// `P(X <= k)`.
    fn cdf(&self, k: u64) -> f64 {
        self.tails(k).lower
    }

    /// `P(X > k)`.
    fn sf(&self, k: u64) -> f64 {
        self.tails(k).upper
    }

    /// Smallest `k` with `P(X <= k) >= p`.
    ///
    /// `None` for `p` outside `[0, 1]` and for `p = 1` on an unbounded support.
    fn quantile(&self, p: f64) -> Option<u64> {
        if !(0.0..=1.0).contains(&p) {
            None
        } else if p == 1.0 {
            self.support().1
        } else {
            Some(first_true(self.support(), self.mean(), |k| {
                self.cdf(k) >= p
            }))
        }
    }

    /// Smallest `k` with `P(X > k) <= q`.
    ///
    /// `None` for `q` outside `[0, 1]` and for `q = 0` on an unbounded support.
    fn upper_quantile(&self, q: f64) -> Option<u64> {
        if !(0.0..=1.0).contains(&q) {
            None
        } else if q == 0.0 {
            self.support().1
        } else {
            Some(first_true(self.support(), self.mean(), |k| self.sf(k) <= q))
        }
    }
}

/// Smallest `k` in the support for which the monotone `condition` holds, searched from `start`.
fn first_true((low, high): (u64, Option<u64>), start: f64, condition: impl Fn(u64) -> bool) -> u64 {
    let high = high.unwrap_or(u64::MAX);
    let mut step = 1_u64;
    let mut yes = (start as u64).clamp(low, high);
    // Invariant below: `condition` is false for `no` and true for `yes`.
    let mut no;
    if condition(yes) {
        loop {
            if yes == low {
                return low;
            }
            no = yes.saturating_sub(step).max(low);
            if !condition(no) {
                break;
            }
            yes = no;
            step = step.saturating_mul(2);
        }
    } else {
        no = yes;
        loop {
            if no == high {
                return high;
            }
            yes = no.saturating_add(step).min(high);
            if condition(yes) {
                break;
            }
            no = yes;
            step = step.saturating_mul(2);
        }
    }
    while yes - no > 1 {
        let middle = no + (yes - no) / 2;
        if condition(middle) {
            yes = middle;
        } else {
            no = middle;
        }
    }
    yes
}

/// Coordinate `u` within `limits` at which the given tail has probability `p`.
///
/// The lower tail must be increasing in `u`. The equation is solved for the logarithm of the tail,
/// which is close to a parabola or a line far out. The search starts at `start` with steps of size `step`.
/// The limit is returned if the solution lies beyond it.
fn solve_tail(
    tail: Tail,
    p: f64,
    (start, step): (f64, f64),
    limits: (f64, f64),
    tails: impl Fn(f64) -> Tails,
) -> f64 {
    let target = libm::log(p);
    let gap = |u: f64| match tail {
        Tail::Lower => libm::log(tails(u).lower) - target,
        Tail::Upper => target - libm::log(tails(u).upper),
    };
    let floor = 1e-3 * f64::EPSILON * step;
    let mut a = start.clamp(limits.0, limits.1);
    let below = gap(a);
    if below.is_nan() {
        return f64::NAN;
    }
    let direction = if below < 0.0 { 1.0 } else { -1.0 };
    let mut step = step;
    loop {
        let b = (a + direction * step).clamp(limits.0, limits.1);
        let value = gap(b);
        if value.is_nan() {
            return f64::NAN;
        }
        if value == 0.0 || (value < 0.0) != (below < 0.0) {
            return find_root(gap, a, b, floor).unwrap_or(f64::NAN);
        }
        if b == limits.0 || b == limits.1 {
            return b;
        }
        a = b;
        step *= 2.0;
    }
}

/// [`solve_tail`] for a distribution on the positive numbers, in the coordinate `ln x`.
fn solve_positive(tail: Tail, p: f64, start: f64, tails: impl Fn(f64) -> Tails) -> f64 {
    const LIMITS: (f64, f64) = (-745.0, 709.7);
    let u = solve_tail(tail, p, (libm::log(start), 0.5), LIMITS, |u| {
        tails(libm::exp(u))
    });
    if u <= LIMITS.0 {
        0.0
    } else if u >= LIMITS.1 {
        f64::INFINITY
    } else {
        libm::exp(u)
    }
}

/// `ln` of a density at the lower end of its support, where it behaves like `x^(shape - 1)`.
fn ln_density_at_end(shape: f64, value_for_shape_one: f64) -> f64 {
    if shape < 1.0 {
        f64::INFINITY
    } else if shape == 1.0 {
        value_for_shape_one
    } else {
        f64::NEG_INFINITY
    }
}
