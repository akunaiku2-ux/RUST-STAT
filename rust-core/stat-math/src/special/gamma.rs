//! Gamma function, its derivatives and the incomplete gamma ratios.

use super::{Tails, atanh_series, ln_1p_minus};
use crate::quadrature::decaying_tail;
use crate::summation::{two_prod, two_sum};

const TWO_PI: f64 = std::f64::consts::TAU;

/// `ln |Gamma(x)|`.
pub fn ln_gamma(x: f64) -> f64 {
    libm::lgamma(x)
}

/// Digamma function for `x > 0` (DLMF 5.5.2 and 5.11.2).
///
/// ```
/// let euler = -stat_math::special::digamma(1.0);
/// assert!((euler - std::f64::consts::EULER_GAMMA).abs() < 1e-14);
/// ```
pub fn digamma(x: f64) -> f64 {
    if x.is_nan() || x <= 0.0 {
        return f64::NAN;
    }
    let mut shift = 0.0;
    let mut x = x;
    while x < 12.0 {
        shift += 1.0 / x;
        x += 1.0;
    }
    let r = 1.0 / (x * x);
    // Bernoulli numbers B_2k / 2k.
    let coefficients = [
        1.0 / 12.0,
        -1.0 / 120.0,
        1.0 / 252.0,
        -1.0 / 240.0,
        1.0 / 132.0,
        -691.0 / 32760.0,
        1.0 / 12.0,
    ];
    libm::log(x) - 0.5 / x - r * horner(&coefficients, r) - shift
}

/// Trigamma function for `x > 0` (DLMF 5.15.5 and 5.15.8).
pub fn trigamma(x: f64) -> f64 {
    if x.is_nan() || x <= 0.0 {
        return f64::NAN;
    }
    let mut shift = 0.0;
    let mut x = x;
    while x < 12.0 {
        shift += 1.0 / (x * x);
        x += 1.0;
    }
    let r = 1.0 / (x * x);
    // Bernoulli numbers B_2k.
    let coefficients = [
        1.0 / 6.0,
        -1.0 / 30.0,
        1.0 / 42.0,
        -1.0 / 30.0,
        5.0 / 66.0,
        -691.0 / 2730.0,
        7.0 / 6.0,
    ];
    shift + (1.0 + r * horner(&coefficients, r)) / x + 0.5 * r
}

fn horner(coefficients: &[f64], x: f64) -> f64 {
    coefficients.iter().rev().fold(0.0, |sum, &c| sum * x + c)
}

/// `ln Gamma(a + 1) - ln(sqrt(2 pi a) (a / e)^a)`, the error of Stirling's formula (DLMF 5.11.1).
pub(crate) fn stirling_error(a: f64) -> f64 {
    let mut a = a;
    let mut sum = 0.0;
    // error(a) - error(a + 1) = (a + 1/2) ln(1 + 1/a) - 1
    while a < 16.0 {
        sum += if a < 1.0 {
            (a + 0.5) * (libm::log(a + 1.0) - libm::log(a)) - 1.0
        } else {
            let v = 1.0 / (2.0 * a + 1.0);
            atanh_series(v * v)
        };
        a += 1.0;
    }
    let coefficients = [
        1.0 / 12.0,
        -1.0 / 360.0,
        1.0 / 1260.0,
        -1.0 / 1680.0,
        1.0 / 1188.0,
        -691.0 / 360_360.0,
        1.0 / 156.0,
    ];
    let r = 1.0 / a;
    sum + r * horner(&coefficients, r * r)
}

/// `x ln(x / mean) + mean - x` (Loader's deviance), given `difference = x - mean`.
///
/// The difference is an argument because the caller often knows it more accurately than the rounded
/// mean allows.
fn deviance(x: f64, mean: f64, difference: f64) -> f64 {
    if difference.abs() < 0.5 * (x + mean) {
        let v = difference / (x + mean);
        return difference * v + 2.0 * x * v * atanh_series(v * v);
    }
    let ratio = x / mean;
    let ln_ratio = if ratio > 0.0 && ratio.is_finite() {
        libm::log(ratio)
    } else {
        libm::log(x) - libm::log(mean)
    };
    x * ln_ratio - difference
}

/// `ln(x^a e^-x / Gamma(a + 1))`, the Poisson probability of `a` for the mean `x`.
pub(crate) fn ln_gamma_weight(a: f64, x: f64) -> f64 {
    if a == 0.0 {
        return -x;
    }
    if x == 0.0 || x == f64::INFINITY {
        return f64::NEG_INFINITY;
    }
    -stirling_error(a) - deviance(a, x, a - x) - 0.5 * libm::log(TWO_PI * a)
}

/// `ln(Gamma(n+1) / (Gamma(x+1) Gamma(y+1)) p^x q^y)` with `n = x + y`, in Loader's saddle point
/// form.
///
/// `difference` is `x q - y p`, which equals `x - n p`.
pub(crate) fn ln_binomial_weight(x: f64, y: f64, p: f64, q: f64, difference: f64) -> f64 {
    if x == 0.0 {
        return if y == 0.0 {
            0.0
        } else {
            y * ln_complement(q, p)
        };
    }
    if y == 0.0 {
        return x * ln_complement(p, q);
    }
    if p == 0.0 || q == 0.0 {
        return f64::NEG_INFINITY;
    }
    let n = x + y;
    stirling_error(n)
        - stirling_error(x)
        - stirling_error(y)
        - deviance(x, n * p, difference)
        - deviance(y, n * q, -difference)
        + 0.5 * libm::log(n / (TWO_PI * x) / y)
}

/// `ln p`, where `q = 1 - p` is known.
fn ln_complement(p: f64, q: f64) -> f64 {
    if p > 0.5 {
        libm::log1p(-q)
    } else {
        libm::log(p)
    }
}

/// `a y - b x` with a single rounding error.
pub(super) fn cross_difference(a: f64, y: f64, b: f64, x: f64) -> f64 {
    let (first, first_error) = two_prod(a, y);
    let (second, second_error) = two_prod(b, x);
    let (difference, error) = two_sum(first, -second);
    difference + (error + first_error - second_error)
}

/// Above this shape the integral representation replaces the series and the continued fraction.
const LARGE_SHAPE: f64 = 100.0;

/// Regularised incomplete gamma ratios `P(a, x)` and `Q(a, x)` for `a > 0`, `x >= 0`.
///
/// Relative accuracy holds for the smaller tail. For `a` far below 1 the upper tail can be the
/// complement of a lower tail near 1; its absolute error is then a few units of `f64::EPSILON`.
///
/// ```
/// // Q(1, x) = exp(-x)
/// let tails = stat_math::special::gamma_tails(1.0, 2.0);
/// assert!((tails.upper - (-2.0_f64).exp()).abs() < 1e-15);
/// ```
pub fn gamma_tails(a: f64, x: f64) -> Tails {
    if a.is_nan() || x.is_nan() || a <= 0.0 || a == f64::INFINITY || x < 0.0 {
        return Tails {
            lower: f64::NAN,
            upper: f64::NAN,
        };
    }
    if x == 0.0 {
        return Tails::from_lower(0.0);
    }
    if x == f64::INFINITY {
        return Tails::from_upper(0.0);
    }
    let weight = libm::exp(ln_gamma_weight(a, x));
    if a >= LARGE_SHAPE {
        let c = a - 1.0;
        let excess = (x - a) + 1.0;
        if x >= a {
            // Q(a, x) = x^a e^-x / Gamma(a) * integral of (1 + z)^(a-1) e^(-x z) over z > 0
            let integral = decaying_tail(
                |z| c * ln_1p_minus(z) - excess * z,
                (40.0 / excess).min(9.0 / c.sqrt()),
                f64::INFINITY,
            );
            Tails::from_upper(a * weight * integral)
        } else {
            // P(a, x) = x^a e^-x / Gamma(a) * integral of (1 - z)^(a-1) e^(x z) over 0 < z < 1
            let decay = (40.0 / (-excess).max(f64::MIN_POSITIVE)).min(9.0 / c.sqrt());
            let integral = decaying_tail(|z| c * ln_1p_minus(-z) + excess * z, decay.min(1.0), 1.0);
            Tails::from_lower(a * weight * integral)
        }
    } else if x < a + 1.0 {
        Tails::from_lower(weight * lower_series(a, x))
    } else {
        Tails::from_upper(a * weight * upper_fraction(a, x))
    }
}

/// `sum_{k >= 0} x^k / ((a + 1) ... (a + k))` (DLMF 8.7.1).
fn lower_series(a: f64, x: f64) -> f64 {
    let mut term = 1.0;
    let mut sum = 1.0;
    let mut k = 1.0;
    loop {
        term *= x / (a + k);
        let next = sum + term;
        if next == sum {
            return sum;
        }
        sum = next;
        k += 1.0;
    }
}

/// Even part of the continued fraction DLMF 8.9.2, by the modified Lentz algorithm.
fn upper_fraction(a: f64, x: f64) -> f64 {
    let numerator = |k: f64| -k * (k - a);
    let denominator = |k: f64| x - a + 2.0 * k + 1.0;
    1.0 / continued_fraction(numerator, denominator)
}

/// `b(0) + a(1) / (b(1) + a(2) / (b(2) + ...))` by the modified Lentz algorithm.
pub(super) fn continued_fraction(a: impl Fn(f64) -> f64, b: impl Fn(f64) -> f64) -> f64 {
    const TINY: f64 = 1e-300;
    let away_from_zero = |x: f64| if x == 0.0 { TINY } else { x };
    let mut value = away_from_zero(b(0.0));
    let mut c = value;
    let mut d = 0.0;
    let mut k = 1.0;
    // The limit is far above the number of terms the callers need. It only ends a NaN iteration.
    while k < 1e6 {
        let numerator = a(k);
        let denominator = b(k);
        d = 1.0 / away_from_zero(denominator + numerator * d);
        c = away_from_zero(denominator + numerator / c);
        let factor = c * d;
        value *= factor;
        if (factor - 1.0).abs() <= f64::EPSILON {
            break;
        }
        k += 1.0;
    }
    value
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stirling_error_matches_factorials() {
        // n! is exact in f64 up to 22!.
        let mut factorial = 1.0;
        for n in 1..=22 {
            let n = f64::from(n);
            factorial *= n;
            let stirling = 0.5 * libm::log(TWO_PI * n) + n * libm::log(n) - n;
            let expected = libm::log(factorial) - stirling;
            assert!((stirling_error(n) - expected).abs() < 5e-14, "n = {n}");
        }
    }

    #[test]
    fn stirling_error_near_zero_and_one_half() {
        // Gamma(3/2) = sqrt(pi) / 2 gives error(1/2) = (1 - ln 2) / 2.
        let expected = 0.5 - 0.5 * std::f64::consts::LN_2;
        assert!((stirling_error(0.5) - expected).abs() < 1e-15);
        // Gamma(1) = 1 at a = 0, where the error is -ln(2 pi a) / 2.
        let a = 1e-20;
        assert!((stirling_error(a) + 0.5 * libm::log(TWO_PI * a)).abs() < 1e-14);
    }

    #[test]
    fn deviance_branches_meet() {
        for ratio in [3.0, 1.0 / 3.0] {
            let (x, mean) = (7.0 * ratio, 7.0);
            let direct = x * libm::log(ratio) - (x - mean);
            let v = (x - mean) / (x + mean);
            let series = (x - mean) * v + 2.0 * x * v * atanh_series(v * v);
            assert!((direct / series - 1.0).abs() < 1e-14);
        }
    }
}
