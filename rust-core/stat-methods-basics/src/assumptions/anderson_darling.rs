//! The Anderson-Darling statistic for a normal distribution whose mean and standard deviation are
//! estimated from the sample. Specification: `docs/literature/assumptions.md`.

use stat_math::distribution::{Continuous, Normal};
use stat_math::summation::sum;

use crate::sample::Sample;

/// The fewest cases, counting weights, for which the approximations are used.
pub const FEWEST: f64 = 5.0;

/// The Anderson-Darling statistic `A2`, Stephens's adjusted form, and the approximate p-value.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AndersonDarling {
    /// The unadjusted statistic `A2`.
    pub a2: f64,
    /// `A2` times the factor `1 + 0.75/n + 2.25/n^2`, with `n` counting case weights.
    pub adjusted: f64,
    /// The p-value from the piecewise approximation of Marsaglia and Tsang.
    pub p: f64,
}

/// `ln P(Z > z)` for the standard normal `Z`, accurate far into the tail.
fn log_sf(z: f64) -> f64 {
    let upper = Normal::standard().tails(z).upper;
    if upper > 0.0 {
        libm::log(upper)
    } else {
        // Mills ratio: `P(Z > z) ~ phi(z) / z`.
        -0.5 * z * z - libm::log(z) - 0.9189385332046727
    }
}

/// The piecewise approximation of Marsaglia and Tsang to the upper tail of the adjusted statistic.
fn marsaglia_tsang(adjusted: f64) -> f64 {
    if adjusted <= 0.2 {
        1.0 - libm::exp(-13.436 + 101.14 * adjusted - 223.73 * adjusted * adjusted)
    } else if adjusted <= 0.34 {
        1.0 - libm::exp(-8.318 + 42.796 * adjusted - 59.938 * adjusted * adjusted)
    } else if adjusted <= 0.6 {
        libm::exp(0.9177 - 4.279 * adjusted - 1.38 * adjusted * adjusted)
    } else {
        // The quadratic turns upward beyond its vertex; the tail stays at its smallest value.
        let capped = adjusted.min(153.0);
        libm::exp(1.2937 - 5.709 * capped + 0.0186 * capped * capped)
    }
}

/// The Anderson-Darling test of normality of a sample, grouped by distinct values so that case
/// weights are frequencies. `None` below [`FEWEST`] cases or without variation.
pub fn anderson_darling(sample: &Sample) -> Option<AndersonDarling> {
    let moments = sample.moments();
    let n = moments.n;
    if n < FEWEST || moments.sd.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) {
        return None;
    }
    let normal = Normal::standard();
    let distinct = sample.distinct();
    let mut before = 0.0;
    let mut terms = Vec::with_capacity(distinct.len());
    for (value, weight) in &distinct {
        let z = (value - moments.mean) / moments.sd;
        let tails = normal.tails(z);
        let log_f = if z < 0.0 {
            log_sf(-z)
        } else {
            libm::log(tails.lower)
        };
        let log_sf_value = if z > 0.0 {
            log_sf(z)
        } else {
            libm::log(tails.upper)
        };
        let pair =
            (2.0 * before + weight) * log_f + (2.0 * (n - before - weight) + weight) * log_sf_value;
        terms.push(weight * pair);
        before += weight;
    }
    let a2 = (-n - sum(&terms) / n).max(0.0);
    let adjusted = a2 * (1.0 + 0.75 / n + 2.25 / (n * n));
    Some(AndersonDarling {
        a2,
        adjusted,
        p: marsaglia_tsang(adjusted),
    })
}
