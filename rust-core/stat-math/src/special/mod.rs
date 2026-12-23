//! Special functions behind the probability distributions.

mod beta;
mod gamma;
mod normal;

pub use beta::{beta_tails, ln_beta};
pub(crate) use beta::{beta_tails_at, ln_beta_weight};
pub use gamma::{digamma, gamma_tails, ln_gamma, trigamma};
pub(crate) use gamma::{ln_binomial_weight, ln_gamma_weight, stirling_error};
pub(crate) use normal::ln_normal_pdf;
pub use normal::{ln_normal_sf, normal_cdf, normal_pdf, normal_quantile, normal_sf};

/// Both tails of a distribution at one point.
///
/// The smaller tail is computed directly and has full relative accuracy. The other one is its
/// complement.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tails {
    pub lower: f64,
    pub upper: f64,
}

impl Tails {
    fn from_lower(lower: f64) -> Self {
        let lower = lower.min(1.0);
        Self {
            lower,
            upper: 1.0 - lower,
        }
    }

    fn from_upper(upper: f64) -> Self {
        Self::from_lower(upper).swapped()
    }

    fn swapped(self) -> Self {
        Self {
            lower: self.upper,
            upper: self.lower,
        }
    }
}

/// `ln(1 + x) - x` without cancellation for small `x`.
pub(crate) fn ln_1p_minus(x: f64) -> f64 {
    if x.abs() >= 0.35 {
        return libm::log1p(x) - x;
    }
    // ln(1 + x) = 2 atanh(v) with v = x / (2 + x), and 2 v - x = -x v.
    let v = x / (2.0 + x);
    2.0 * v * atanh_series(v * v) - x * v
}

/// `sum_{k >= 1} w^k / (2k + 1)`, so that `atanh(v) = v (1 + atanh_series(v^2))`.
fn atanh_series(w: f64) -> f64 {
    let mut sum = 0.0;
    let mut power = w;
    let mut odd = 3.0;
    loop {
        let term = power / odd;
        let next = sum + term;
        if next == sum {
            return sum;
        }
        sum = next;
        power *= w;
        odd += 2.0;
    }
}

/// `exp(x) - 1 - x` without cancellation for small `x`.
pub(crate) fn exp_m1_minus(x: f64) -> f64 {
    if x.abs() >= 0.5 {
        return libm::expm1(x) - x;
    }
    let mut term = 0.5 * x * x;
    let mut sum = 0.0;
    let mut k = 3.0;
    loop {
        let next = sum + term;
        if next == sum {
            return sum;
        }
        sum = next;
        term *= x / k;
        k += 1.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_differences_keep_their_leading_digits() {
        // x = 2^-30: the series are x^2/2 -+ x^3/3 and x^2/2 + x^3/6; the next term is below 2^-62.
        let x = 2.0_f64.powi(-30);
        let half = 0.5 * x * x;
        let error = (ln_1p_minus(x) / (-half * (1.0 - 2.0 * x / 3.0)) - 1.0).abs();
        assert!(error < 1e-15, "{error}");
        let error = (exp_m1_minus(x) / (half * (1.0 + x / 3.0)) - 1.0).abs();
        assert!(error < 1e-15, "{error}");
    }

    #[test]
    fn both_branches_meet() {
        for x in [0.35, -0.35] {
            let series = {
                let v = x / (2.0 + x);
                2.0 * v * atanh_series(v * v) - x * v
            };
            assert!((series - (libm::log1p(x) - x)).abs() < 1e-16);
        }
    }
}
