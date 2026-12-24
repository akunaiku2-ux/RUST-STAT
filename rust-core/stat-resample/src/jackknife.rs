use stat_math::summation;

use crate::error::ResampleError;

/// Estimates without one observation, or without one group of observations, at a time.
#[derive(Debug, Clone, PartialEq)]
pub struct Jackknife {
    estimate: f64,
    values: Vec<f64>,
    mean: f64,
}

impl Jackknife {
    /// `values[i]` is the estimate without observation `i`.
    pub fn new(estimate: f64, values: Vec<f64>) -> Result<Self, ResampleError> {
        if values.len() < 2 {
            return Err(ResampleError::TooFew(
                "the jackknife needs two observations",
            ));
        }
        if !estimate.is_finite() || values.iter().any(|value| !value.is_finite()) {
            return Err(ResampleError::Degenerate(
                "the statistic is not defined without one of the observations",
            ));
        }
        let mean = mean(&values);
        Ok(Self {
            estimate,
            values,
            mean,
        })
    }

    /// Estimate of the bias, `(n - 1) (mean - estimate)`.
    pub fn bias(&self) -> f64 {
        (self.values.len() - 1) as f64 * (self.mean - self.estimate)
    }

    /// Standard error (Tukey). It is not valid for statistics that are not smooth, such as the
    /// median.
    pub fn standard_error(&self) -> f64 {
        let n = self.values.len() as f64;
        let deviations: Vec<f64> = self.values.iter().map(|value| value - self.mean).collect();
        ((n - 1.0) / n * summation::dot(&deviations, &deviations)).sqrt()
    }
}

/// Acceleration for [`crate::Interval::Bca`] from jackknife values, one slice for each independent
/// sample. Zero if the values do not vary.
///
/// ```
/// use stat_resample::acceleration;
///
/// // Means without one observation of 1, 2, 6: a sample with a long upper tail.
/// assert!(acceleration(&[&[4.0, 3.5, 1.5]]).unwrap() > 0.0);
/// ```
pub fn acceleration(samples: &[&[f64]]) -> Result<f64, ResampleError> {
    let mut influence = Vec::new();
    for values in samples {
        if values.len() < 2 {
            return Err(ResampleError::TooFew(
                "the jackknife needs two observations",
            ));
        }
        if values.iter().any(|value| !value.is_finite()) {
            return Err(ResampleError::Degenerate(
                "the statistic is not defined without one of the observations",
            ));
        }
        let n = values.len() as f64;
        let mean = mean(values);
        influence.extend(values.iter().map(|value| (n - 1.0) / n * (mean - value)));
    }
    let largest = influence.iter().fold(0.0_f64, |max, u| max.max(u.abs()));
    if largest == 0.0 {
        return Ok(0.0);
    }
    // The ratio does not depend on the scale; without it, small powers could underflow.
    let squares: Vec<f64> = influence.iter().map(|u| (u / largest).powi(2)).collect();
    let cubes: Vec<f64> = influence.iter().map(|u| (u / largest).powi(3)).collect();
    let square = summation::sum(&squares);
    Ok(summation::sum(&cubes) / (6.0 * square * square.sqrt()))
}

fn mean(values: &[f64]) -> f64 {
    let first = values[0];
    let shifted: Vec<f64> = values.iter().map(|value| value - first).collect();
    first + summation::sum(&shifted) / values.len() as f64
}
