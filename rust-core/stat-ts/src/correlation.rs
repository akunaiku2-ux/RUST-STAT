use stat_linalg::{Matrix, least_squares};
use stat_math::distribution::{ChiSquared, Continuous};
use stat_math::summation;

use crate::error::TimeSeriesError;

/// Result of [`autocorrelation`]. Position 0 belongs to lag 1.
#[derive(Debug, Clone, PartialEq)]
pub struct Autocorrelation {
    /// With divisor `n` at every lag.
    pub values: Vec<f64>,
    /// Standard errors by Bartlett's formula if the process is a moving average whose order is lower
    /// than the lag.
    pub standard_errors: Vec<f64>,
    /// Variance of the series with divisor `n`.
    pub variance: f64,
}

/// Autocorrelations of a series without missing values at the lags `1..=lags`.
///
/// ```
/// use stat_ts::autocorrelation;
///
/// let result = autocorrelation(&[1.0, 2.0, 3.0, 4.0], 1).unwrap();
/// assert!((result.values[0] - 0.25).abs() < 1e-15);
/// assert_eq!(result.standard_errors[0], 0.5);
/// ```
pub fn autocorrelation(series: &[f64], lags: usize) -> Result<Autocorrelation, TimeSeriesError> {
    let n = series.len();
    check_lags(n, lags)?;
    let centred = Centred::new(series)?;
    let values: Vec<f64> = (1..=lags)
        .map(|lag| {
            summation::dot(&centred.values[..n - lag], &centred.values[lag..]) / centred.squares
        })
        .collect();
    let mut earlier = 0.0;
    let standard_errors = (values.iter())
        .map(|r| {
            let error = ((1.0 + 2.0 * earlier) / n as f64).sqrt();
            earlier += r * r;
            error
        })
        .collect();
    Ok(Autocorrelation {
        values,
        standard_errors,
        variance: centred.squares * centred.scale * centred.scale / n as f64,
    })
}

/// Estimator of [`partial_autocorrelation`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartialMethod {
    /// Last coefficient of an autoregression with a constant, fitted by least squares.
    Regression,
    /// From the autocorrelations with the recursion of Durbin and Levinson. Not reliable for series
    /// that are nearly nonstationary.
    YuleWalker,
}

/// Partial autocorrelations at the lags `1..=lags`. Their standard error is `1 / sqrt(n)` beyond the
/// order of an autoregression.
///
/// ```
/// use stat_ts::{PartialMethod, partial_autocorrelation};
///
/// let series = [2.0, 1.0, 4.0, 3.0, 5.0, 4.0, 7.0];
/// let partial = partial_autocorrelation(&series, 2, PartialMethod::YuleWalker).unwrap();
/// assert!(partial.iter().all(|r| r.abs() <= 1.0));
/// ```
pub fn partial_autocorrelation(
    series: &[f64],
    lags: usize,
    method: PartialMethod,
) -> Result<Vec<f64>, TimeSeriesError> {
    match method {
        PartialMethod::YuleWalker => Ok(durbin_levinson(&autocorrelation(series, lags)?.values)),
        PartialMethod::Regression => {
            let n = series.len();
            check_lags(n, lags)?;
            // `n - k` observations for `k + 1` coefficients
            if n < 2 * lags + 2 {
                return Err(TimeSeriesError::TooShort(
                    "the series is too short for regressions on so many lags",
                ));
            }
            let centred = Centred::new(series)?.values;
            (1..=lags)
                .map(|k| {
                    let x = Matrix::from_fn(n - k, k + 1, |t, j| {
                        if j == k { 1.0 } else { centred[t + k - 1 - j] }
                    });
                    let fit = least_squares(&x, &centred[k..])?;
                    if fit.dropped.contains(&(k - 1)) {
                        return Err(TimeSeriesError::Invalid(
                            "the lags of the series depend on each other exactly",
                        ));
                    }
                    Ok(fit.coefficients[k - 1])
                })
                .collect()
        }
    }
}

fn durbin_levinson(r: &[f64]) -> Vec<f64> {
    let mut phi: Vec<f64> = Vec::new();
    let mut partial = Vec::with_capacity(r.len());
    // Share of the variance that the autoregression leaves.
    let mut rest = 1.0;
    for k in 0..r.len() {
        let explained: f64 = (0..k).map(|j| phi[j] * r[k - 1 - j]).sum();
        let last = (r[k] - explained) / rest;
        phi = (0..k)
            .map(|j| phi[j] - last * phi[k - 1 - j])
            .chain([last])
            .collect();
        rest *= 1.0 - last * last;
        partial.push(last);
    }
    partial
}

/// Correlations of `x_t` and `y_{t + k}` for `k = -lags..=lags`, with divisor `n`.
pub fn cross_correlation(x: &[f64], y: &[f64], lags: usize) -> Result<Vec<f64>, TimeSeriesError> {
    let n = x.len();
    if y.len() != n {
        return Err(TimeSeriesError::Invalid("the series differ in length"));
    }
    check_lags(n, lags)?;
    let (x, y) = (Centred::new(x)?, Centred::new(y)?);
    let size = (x.squares * y.squares).sqrt();
    let product = |early: &[f64], late: &[f64], lag: usize| {
        summation::dot(&early[..n - lag], &late[lag..]) / size
    };
    let negative = (1..=lags)
        .rev()
        .map(|lag| product(&y.values, &x.values, lag));
    let positive = (0..=lags).map(|lag| product(&x.values, &y.values, lag));
    Ok(negative.chain(positive).collect())
}

/// Result of [`ljung_box`] for one number of lags.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Portmanteau {
    pub lags: usize,
    pub statistic: f64,
    pub degrees_of_freedom: usize,
    /// `None` if there are not more lags than estimated coefficients.
    pub p_value: Option<f64>,
}

/// Tests of Ljung and Box that the first `1`, `2`, ... autocorrelations are zero. For residuals of an
/// ARMA model, `estimated` is the number of its autoregressive and moving average coefficients.
pub fn ljung_box(
    autocorrelations: &[f64],
    observations: usize,
    estimated: usize,
) -> Result<Vec<Portmanteau>, TimeSeriesError> {
    check_lags(observations, autocorrelations.len())?;
    let n = observations as f64;
    let mut sum = 0.0;
    (autocorrelations.iter().enumerate())
        .map(|(j, r)| {
            let lags = j + 1;
            sum += r * r / (observations - lags) as f64;
            let statistic = n * (n + 2.0) * sum;
            let degrees_of_freedom = lags.saturating_sub(estimated);
            let p_value = ChiSquared::new(degrees_of_freedom as f64)
                .ok()
                .map(|distribution| distribution.sf(statistic));
            Ok(Portmanteau {
                lags,
                statistic,
                degrees_of_freedom,
                p_value,
            })
        })
        .collect()
}

fn check_lags(n: usize, lags: usize) -> Result<(), TimeSeriesError> {
    if lags == 0 {
        Err(TimeSeriesError::Invalid("there must be at least one lag"))
    } else if n <= lags {
        Err(TimeSeriesError::TooShort(
            "the series is not longer than the largest lag",
        ))
    } else {
        Ok(())
    }
}

/// Deviations from the mean in units of the largest value.
struct Centred {
    values: Vec<f64>,
    squares: f64,
    scale: f64,
}

impl Centred {
    fn new(series: &[f64]) -> Result<Self, TimeSeriesError> {
        if let Some(time) = series.iter().position(|x| !x.is_finite()) {
            return Err(TimeSeriesError::MissingValue { time });
        }
        let scale = series.iter().fold(0.0_f64, |max, x| max.max(x.abs()));
        if series.iter().all(|x| *x == series[0]) {
            return Err(TimeSeriesError::Constant);
        }
        let scaled: Vec<f64> = series.iter().map(|x| x / scale).collect();
        let mean = summation::sum(&scaled) / scaled.len() as f64;
        let values: Vec<f64> = scaled.iter().map(|x| x - mean).collect();
        let squares = summation::dot(&values, &values);
        if squares <= 0.0 {
            return Err(TimeSeriesError::Constant);
        }
        Ok(Self {
            values,
            squares,
            scale,
        })
    }
}
