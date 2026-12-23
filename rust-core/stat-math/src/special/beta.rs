//! Beta function and the incomplete beta ratio.

use super::gamma::{continued_fraction, cross_difference, ln_binomial_weight, stirling_error};
use super::{Tails, ln_1p_minus, ln_gamma};
use crate::quadrature::decaying_tail;

/// `ln B(a, b)` for `a, b > 0`.
///
/// ```
/// let value = stat_math::special::ln_beta(2.0, 3.0);
/// assert!((value - (1.0_f64 / 12.0).ln()).abs() < 1e-15);
/// ```
pub fn ln_beta(a: f64, b: f64) -> f64 {
    let (small, large) = if a < b { (a, b) } else { (b, a) };
    if small.is_nan() || large.is_nan() || small <= 0.0 {
        return f64::NAN;
    }
    if large < 10.0 {
        return ln_gamma(small) + (ln_gamma(large) - ln_gamma(small + large));
    }
    // Stirling's formula for the large argument, so that the two large logarithms do not cancel.
    let n = small + large;
    ln_gamma(small) + small - small * libm::log(n) - (large - 0.5) * libm::log1p(small / large)
        + stirling_error(large)
        - stirling_error(n)
}

/// Both shapes above this limit use the integral representation.
const LARGE_SHAPE: f64 = 1000.0;

/// Regularised incomplete beta ratio `I_x(a, b)` (lower) and its complement (upper).
///
/// `y` must be `1 - x`. It is an argument because `1 - x` loses the digits of a small `y`. Relative
/// accuracy holds for the smaller tail, except that a shape far below 1 can turn it into the
/// complement of the other tail, with an absolute error of a few units of `f64::EPSILON`.
///
/// ```
/// // I_x(1, b) = 1 - (1 - x)^b
/// let tails = stat_math::special::beta_tails(1.0, 3.0, 0.5, 0.5);
/// assert!((tails.lower - 0.875).abs() < 1e-15);
/// ```
pub fn beta_tails(a: f64, b: f64, x: f64, y: f64) -> Tails {
    beta_tails_at(a, b, x, y, cross_difference(a, y, b, x))
}

/// [`beta_tails`] for a caller that knows `lambda = a y - b x` better than `x` and `y` allow.
pub(crate) fn beta_tails_at(a: f64, b: f64, x: f64, y: f64, lambda: f64) -> Tails {
    let valid = |shape: f64| shape > 0.0 && shape.is_finite();
    if !valid(a) || !valid(b) || !(0.0..=1.0).contains(&x) || !(0.0..=1.0).contains(&y) {
        return Tails {
            lower: f64::NAN,
            upper: f64::NAN,
        };
    }
    if x == 0.0 {
        return Tails::from_lower(0.0);
    }
    if y == 0.0 {
        return Tails::from_upper(0.0);
    }
    // lambda >= 0 means that x lies at or below the mean a / (a + b).
    if lambda >= 0.0 {
        Tails::from_lower(below_mean(a, b, x, y, lambda))
    } else {
        Tails::from_upper(below_mean(b, a, y, x, -lambda))
    }
}

/// `ln(x^a y^b / B(a, b))`.
pub(crate) fn ln_beta_weight(a: f64, b: f64, x: f64, y: f64, lambda: f64) -> f64 {
    ln_binomial_weight(a, b, x, y, lambda) + libm::log(a) + libm::log(b) - libm::log(a + b)
}

fn below_mean(a: f64, b: f64, x: f64, y: f64, lambda: f64) -> f64 {
    let weight = libm::exp(ln_beta_weight(a, b, x, y, lambda));
    if a.min(b) >= LARGE_SHAPE {
        // Substituting t = x (1 - v) gives
        // I_x(a, b) = x^a y^b / B(a, b) / y * integral of (1 - v)^(a-1) (1 + v x/y)^(b-1) over
        // 0 < v < 1.
        let (c, d) = (a - 1.0, b - 1.0);
        let r = x / y;
        let slope = (lambda + x - y) / y;
        let decay = 40.0 / slope.max(f64::MIN_POSITIVE);
        let width = 9.0 / (c + d * r * r).sqrt();
        let integral = decaying_tail(
            |v| c * ln_1p_minus(-v) + d * ln_1p_minus(v * r) - slope * v,
            decay.min(width).min(1.0),
            1.0,
        );
        return weight / y * integral;
    }
    // Even part of DLMF 8.17.22, the form of Didonato and Morris (1992). The terms contain lambda
    // instead of 1 - (a + b) x / (a + 1), which cancels for a much larger than b.
    let numerator = |n: f64| {
        let s = a + 2.0 * n - 1.0;
        (a + n - 1.0) / s * ((a + b + n - 1.0) / s) * n * (b - n) * x * x
    };
    let denominator = |n: f64| {
        let middle = if n > 0.0 {
            n * (b - n) * x / (a + 2.0 * n - 1.0)
        } else {
            0.0
        };
        n + middle + (a + n) / (a + 2.0 * n + 1.0) * (lambda + 1.0 + n * (1.0 + y))
    };
    weight / continued_fraction(numerator, denominator)
}
