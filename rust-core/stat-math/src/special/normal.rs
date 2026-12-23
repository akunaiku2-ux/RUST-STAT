//! Standard normal distribution.

use crate::summation::two_prod;

/// `1 / sqrt(2 pi)`.
const DENSITY_AT_ZERO: f64 = 0.398_942_280_401_432_7;
/// `ln(2 pi) / 2`.
const HALF_LN_TWO_PI: f64 = 0.918_938_533_204_672_7;
/// `1 / sqrt(2)` minus its rounded value.
const FRAC_1_SQRT_2_LOW: f64 = -4.833_646_656_726_457e-17;

/// Density of the standard normal distribution.
pub fn normal_pdf(z: f64) -> f64 {
    if z.abs() > 40.0 {
        return 0.0;
    }
    let (square, error) = two_prod(z, z);
    DENSITY_AT_ZERO * libm::exp(-0.5 * square) * (1.0 - 0.5 * error)
}

pub(crate) fn ln_normal_pdf(z: f64) -> f64 {
    -0.5 * z * z - HALF_LN_TWO_PI
}

/// `P(Z > z)` with full relative accuracy.
///
/// ```
/// let p = stat_math::special::normal_sf(1.959963984540054);
/// assert!((p - 0.025).abs() < 1e-15);
/// ```
pub fn normal_sf(z: f64) -> f64 {
    if z.abs() > 40.0 {
        return if z > 0.0 { 0.0 } else { 1.0 };
    }
    // The rounding error of z / sqrt(2) is magnified by z^2 in the tail. It is removed to first
    // order.
    let (t, error) = two_prod(z, std::f64::consts::FRAC_1_SQRT_2);
    let shift = error + z * FRAC_1_SQRT_2_LOW;
    0.5 * libm::erfc(t) - shift * std::f64::consts::SQRT_2 * normal_pdf(z)
}

/// `P(Z <= z)` with full relative accuracy.
pub fn normal_cdf(z: f64) -> f64 {
    normal_sf(-z)
}

/// `ln P(Z > z)`, also where the probability itself underflows.
pub fn ln_normal_sf(z: f64) -> f64 {
    if z < -5.0 {
        libm::log1p(-normal_sf(-z))
    } else if z < 30.0 {
        libm::log(normal_sf(z))
    } else {
        // Asymptotic expansion (DLMF 7.12.1). The first omitted term is about 2e-14.
        let r = 1.0 / (z * z);
        let series = r * (1.0 - 3.0 * r * (1.0 - 5.0 * r * (1.0 - 7.0 * r * (1.0 - 9.0 * r))));
        ln_normal_pdf(z) - libm::log(z) + libm::log1p(-series)
    }
}

/// Quantile of the standard normal distribution; NaN outside `[0, 1]`.
///
/// ```
/// assert_eq!(stat_math::special::normal_quantile(0.5), 0.0);
/// ```
pub fn normal_quantile(p: f64) -> f64 {
    if !(0.0..=1.0).contains(&p) {
        f64::NAN
    } else if p == 0.5 {
        0.0
    } else if p > 0.5 {
        -lower_quantile(1.0 - p)
    } else {
        lower_quantile(p)
    }
}

/// Halley iteration on `ln P(Z <= x) = ln p`.
///
/// `P(Z <= x) <= exp(-x^2 / 2) / 2` for `x <= 0`, so the start lies left of the solution, where the
/// iteration on this increasing concave function is monotone.
fn lower_quantile(p: f64) -> f64 {
    if p == 0.0 {
        return f64::NEG_INFINITY;
    }
    let target = libm::log(p);
    let mut x = -(-2.0 * target).sqrt();
    for _ in 0..12 {
        let ln_cdf = ln_normal_sf(-x);
        let slope = libm::exp(ln_normal_pdf(x) - ln_cdf);
        let gap = target - ln_cdf;
        let step = gap / slope / (1.0 - gap * (x + slope) / (2.0 * slope));
        x += step;
        // Convergence is cubic, so the next step would be below the rounding error.
        if step.abs() <= 1e-6 * x.abs() {
            break;
        }
    }
    x
}
