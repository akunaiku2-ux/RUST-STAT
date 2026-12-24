use stat_linalg::{Complex, Matrix, eigenvalues};

use crate::error::TimeSeriesError;

/// Polynomial `c_0 + c_1 L + c_2 L^2 + ...` in the lag operator `L x_t = x_{t-1}`.
///
/// ```
/// use stat_ts::LagPolynomial;
///
/// let difference = LagPolynomial::difference(1, 0, 0).unwrap();
/// assert_eq!(difference.apply(&[1.0, 4.0, 9.0]), [3.0, 5.0]);
/// // Forecasts of the differences become forecasts of the series.
/// assert_eq!(difference.undo(&[1.0, 4.0, 9.0], &[7.0, 9.0]).unwrap(), [16.0, 25.0]);
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct LagPolynomial {
    coefficients: Vec<f64>,
}

impl LagPolynomial {
    /// From the coefficients of `L^0`, `L^1`, and so on. The first one must not be zero.
    pub fn new(coefficients: Vec<f64>) -> Result<Self, TimeSeriesError> {
        if coefficients.iter().any(|c| !c.is_finite()) {
            Err(TimeSeriesError::Invalid("a coefficient is missing"))
        } else if coefficients.first().is_none_or(|c| *c == 0.0) {
            Err(TimeSeriesError::Invalid(
                "the coefficient of lag zero must not be zero",
            ))
        } else {
            Ok(Self { coefficients })
        }
    }

    /// `1 - phi_1 L - phi_2 L^2 - ...`
    pub fn autoregressive(phi: &[f64]) -> Result<Self, TimeSeriesError> {
        Self::new([1.0].into_iter().chain(phi.iter().map(|v| -v)).collect())
    }

    /// `1 + theta_1 L + theta_2 L^2 + ...`
    pub fn moving_average(theta: &[f64]) -> Result<Self, TimeSeriesError> {
        Self::new([1.0].into_iter().chain(theta.iter().copied()).collect())
    }

    /// `(1 - L)^order (1 - L^period)^seasonal_order`. The period is ignored if there are no seasonal
    /// differences.
    pub fn difference(
        order: usize,
        seasonal_order: usize,
        period: usize,
    ) -> Result<Self, TimeSeriesError> {
        if seasonal_order > 0 && period < 2 {
            return Err(TimeSeriesError::Invalid("the period must be at least 2"));
        }
        let mut result = Self {
            coefficients: vec![1.0],
        };
        for lag in (0..order)
            .map(|_| 1)
            .chain((0..seasonal_order).map(|_| period))
        {
            let mut factor = vec![0.0; lag + 1];
            factor[0] = 1.0;
            factor[lag] = -1.0;
            result = result.multiply(&Self {
                coefficients: factor,
            });
        }
        Ok(result)
    }

    pub fn coefficients(&self) -> &[f64] {
        &self.coefficients
    }

    /// Longest lag, whether or not its coefficient is zero.
    pub fn order(&self) -> usize {
        self.coefficients.len() - 1
    }

    #[must_use]
    pub fn multiply(&self, other: &Self) -> Self {
        let mut coefficients = vec![0.0; self.order() + other.order() + 1];
        for (i, a) in self.coefficients.iter().enumerate() {
            for (j, b) in other.coefficients.iter().enumerate() {
                coefficients[i + j] += a * b;
            }
        }
        Self { coefficients }
    }

    /// First `count` coefficients of the power series `self / divisor`. The moving average weights
    /// of an ARMA process are the quotient of its moving average and autoregressive polynomials.
    pub fn divide(&self, divisor: &Self, count: usize) -> Vec<f64> {
        let mut quotient: Vec<f64> = Vec::with_capacity(count);
        for j in 0..count {
            let earlier: f64 = (1..=j.min(divisor.order()))
                .map(|i| divisor.coefficients[i] * quotient[j - i])
                .sum();
            let own = self.coefficients.get(j).copied().unwrap_or(0.0);
            quotient.push((own - earlier) / divisor.coefficients[0]);
        }
        quotient
    }

    /// Filtered series, shorter by [`Self::order`]. Empty if the series is too short. Missing values
    /// (`NaN`) spread to all results that need them.
    pub fn apply(&self, series: &[f64]) -> Vec<f64> {
        (self.order()..series.len())
            .map(|t| {
                (self.coefficients.iter().enumerate())
                    .filter(|(_, c)| **c != 0.0)
                    .map(|(lag, c)| c * series[t - lag])
                    .sum()
            })
            .collect()
    }

    /// Continues `history` such that [`Self::apply`] gives `filtered` for the new values.
    pub fn undo(&self, history: &[f64], filtered: &[f64]) -> Result<Vec<f64>, TimeSeriesError> {
        let order = self.order();
        if history.len() < order {
            return Err(TimeSeriesError::TooShort(
                "the series is shorter than the longest lag",
            ));
        }
        let mut values = history[history.len() - order..].to_vec();
        for value in filtered {
            let t = values.len();
            let earlier: f64 = (1..=order)
                .map(|lag| self.coefficients[lag] * values[t - lag])
                .sum();
            values.push((value - earlier) / self.coefficients[0]);
        }
        Ok(values.split_off(order))
    }

    /// Inverses of the roots, by decreasing modulus. Coefficients of zero at the end add none.
    pub fn inverse_roots(&self) -> Result<Vec<Complex>, TimeSeriesError> {
        let order = (self.coefficients.iter())
            .rposition(|c| *c != 0.0)
            .unwrap_or(0);
        if order == 0 {
            return Ok(Vec::new());
        }
        let companion = Matrix::from_fn(order, order, |i, j| {
            if i == 0 {
                -self.coefficients[j + 1] / self.coefficients[0]
            } else {
                f64::from(u8::from(i == j + 1))
            }
        });
        Ok(eigenvalues(&companion)?)
    }

    /// Whether all roots lie outside the unit circle: an autoregression is then stationary, and a
    /// moving average invertible.
    pub fn is_stable(&self) -> Result<bool, TimeSeriesError> {
        let roots = self.inverse_roots()?;
        Ok(roots.first().is_none_or(|root| root.modulus() < 1.0))
    }
}
