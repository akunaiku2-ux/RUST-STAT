use stat_math::distribution::{Continuous, Normal};
use stat_math::summation;

use crate::error::ResampleError;

/// Construction of a confidence interval from bootstrap replicates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Interval {
    /// Estimate plus or minus normal quantiles times the bootstrap standard error, optionally with
    /// the bootstrap estimate of the bias removed.
    Normal { bias_corrected: bool },
    /// Quantiles of the replicates reflected at the estimate.
    Basic,
    /// Quantiles of the replicates.
    Percentile,
    /// Percentile interval corrected for bias and skewness (Efron 1987,
    /// doi:10.1080/01621459.1987.10478410); see [`crate::acceleration`].
    Bca { acceleration: f64 },
}

/// A confidence interval.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bounds {
    pub lower: f64,
    pub upper: f64,
    /// A bound needed a quantile beyond the most extreme replicate and is that replicate instead.
    /// More replicates are necessary.
    pub limited: bool,
}

/// An estimate with its bootstrap replicates.
///
/// ```
/// use stat_resample::{Bootstrap, Interval};
///
/// let replicates = (1..=999).map(f64::from).collect();
/// let bootstrap = Bootstrap::new(500.0, replicates).unwrap();
/// let bounds = bootstrap.interval(Interval::Percentile, 0.95).unwrap();
/// assert_eq!((bounds.lower.round(), bounds.upper.round()), (25.0, 975.0));
/// ```
#[derive(Debug, Clone)]
pub struct Bootstrap {
    estimate: f64,
    sorted: Vec<f64>,
    failed: usize,
    mean: f64,
    standard_error: f64,
}

impl Bootstrap {
    /// Replicates that are not finite are left out and counted in [`Self::failed`].
    pub fn new(estimate: f64, replicates: Vec<f64>) -> Result<Self, ResampleError> {
        if !estimate.is_finite() {
            return Err(ResampleError::Invalid("the estimate is not finite"));
        }
        let count = replicates.len();
        let mut sorted = replicates;
        sorted.retain(|value| value.is_finite());
        if sorted.len() < 2 {
            return Err(ResampleError::TooFew("fewer than two replicates succeeded"));
        }
        sorted.sort_by(f64::total_cmp);
        let n = sorted.len() as f64;
        let mean = mean(&sorted);
        let deviations: Vec<f64> = sorted.iter().map(|value| value - mean).collect();
        let variance = summation::dot(&deviations, &deviations) / (n - 1.0);
        Ok(Self {
            estimate,
            failed: count - sorted.len(),
            sorted,
            mean,
            standard_error: variance.sqrt(),
        })
    }

    pub fn estimate(&self) -> f64 {
        self.estimate
    }

    /// Finite replicates in increasing order.
    pub fn replicates(&self) -> &[f64] {
        &self.sorted
    }

    /// Replicates without a finite value. If there are many, the others are a biased selection.
    pub fn failed(&self) -> usize {
        self.failed
    }

    /// Mean of the replicates minus the estimate.
    pub fn bias(&self) -> f64 {
        self.mean - self.estimate
    }

    pub fn standard_error(&self) -> f64 {
        self.standard_error
    }

    /// Two-sided confidence interval with equal tails.
    pub fn interval(&self, kind: Interval, level: f64) -> Result<Bounds, ResampleError> {
        let tail = tail(level)?;
        let normal = Normal::standard();
        match kind {
            Interval::Normal { bias_corrected } => {
                let centre = self.estimate - if bias_corrected { self.bias() } else { 0.0 };
                let half = normal.upper_quantile(tail) * self.standard_error;
                Ok(Bounds {
                    lower: centre - half,
                    upper: centre + half,
                    limited: false,
                })
            }
            Interval::Percentile => Ok(quantiles(&self.sorted, tail, 1.0 - tail)),
            Interval::Basic => {
                let bounds = quantiles(&self.sorted, tail, 1.0 - tail);
                Ok(Bounds {
                    lower: 2.0 * self.estimate - bounds.upper,
                    upper: 2.0 * self.estimate - bounds.lower,
                    limited: bounds.limited,
                })
            }
            Interval::Bca { acceleration } => {
                let below = self.sorted.partition_point(|value| *value < self.estimate);
                let equal = self.sorted[below..].partition_point(|value| *value <= self.estimate);
                // Ties are divided between both sides. Discrete statistics need this.
                let share = (below as f64 + 0.5 * equal as f64) / self.sorted.len() as f64;
                let shift = normal.quantile(share);
                if !shift.is_finite() {
                    return Err(ResampleError::Degenerate(
                        "all replicates lie on one side of the estimate",
                    ));
                }
                let adjusted = |z: f64| {
                    let stretch = 1.0 - acceleration * (shift + z);
                    (stretch > 0.0).then(|| normal.cdf(shift + (shift + z) / stretch))
                };
                let z = normal.upper_quantile(tail);
                match (adjusted(-z), adjusted(z)) {
                    (Some(low), Some(high)) => Ok(quantiles(&self.sorted, low, high)),
                    _ => Err(ResampleError::Degenerate(
                        "the acceleration is too large for this confidence level",
                    )),
                }
            }
        }
    }
}

/// Bootstrap-t interval: `replicates` holds `(estimate* - estimate) / standard error*`. Replicates
/// that are not finite are left out.
pub fn studentized_interval(
    estimate: f64,
    standard_error: f64,
    replicates: &[f64],
    level: f64,
) -> Result<Bounds, ResampleError> {
    let tail = tail(level)?;
    if !estimate.is_finite() || !standard_error.is_finite() || standard_error <= 0.0 {
        return Err(ResampleError::Invalid(
            "the estimate and its standard error must be finite and the latter positive",
        ));
    }
    let mut sorted = replicates.to_vec();
    sorted.retain(|value| value.is_finite());
    if sorted.len() < 2 {
        return Err(ResampleError::TooFew("fewer than two replicates succeeded"));
    }
    sorted.sort_by(f64::total_cmp);
    let bounds = quantiles(&sorted, tail, 1.0 - tail);
    Ok(Bounds {
        lower: estimate - standard_error * bounds.upper,
        upper: estimate - standard_error * bounds.lower,
        limited: bounds.limited,
    })
}

fn tail(level: f64) -> Result<f64, ResampleError> {
    if level > 0.0 && level < 1.0 {
        Ok(0.5 * (1.0 - level))
    } else {
        Err(ResampleError::Invalid(
            "the confidence level is not between 0 and 1",
        ))
    }
}

/// Mean that is exact for equal values and does not overflow.
fn mean(values: &[f64]) -> f64 {
    let first = values[0];
    let shifted: Vec<f64> = values.iter().map(|value| value - first).collect();
    first + summation::sum(&shifted) / values.len() as f64
}

fn quantiles(sorted: &[f64], low: f64, high: f64) -> Bounds {
    let (lower, first) = quantile(sorted, low);
    let (upper, second) = quantile(sorted, high);
    Bounds {
        lower,
        upper,
        limited: first || second,
    }
}

/// Quantile at position `p (B + 1)`, interpolated between neighbours, and whether that position lies
/// beyond the ends. With 999 replicates the common levels need no interpolation.
fn quantile(sorted: &[f64], p: f64) -> (f64, bool) {
    let last = sorted.len();
    let position = p * (last + 1) as f64;
    // Levels such as 0.95 are not exact in binary.
    let nearest = position.round();
    let position = if (position - nearest).abs() < 1e-9 * nearest {
        nearest
    } else {
        position
    };
    if position < 1.0 {
        return (sorted[0], true);
    }
    if position >= last as f64 {
        return (sorted[last - 1], position > last as f64);
    }
    let whole = position.floor();
    let (a, b) = (sorted[whole as usize - 1], sorted[whole as usize]);
    (a + (position - whole) * (b - a), false)
}
