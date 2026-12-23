use stat_linalg::Matrix;
use stat_math::summation::{two_prod, two_sum};

use crate::error::ModelError;
use crate::linear::LinearModel;

/// Polynomial regression `y = b_0 + b_1 x + ... + b_d x^d`.
///
/// The powers of `x` are almost collinear, and rounding them already costs more digits than the
/// solver can recover. The model is therefore fitted in powers of `x - centre`, and the results are
/// converted with twice the working precision.
///
/// ```
/// use stat_model::PolynomialFit;
///
/// let x: Vec<f64> = (1000..1010).map(f64::from).collect();
/// let y: Vec<f64> = x.iter().map(|x| 1.0 + x * x).collect();
/// let fit = PolynomialFit::new(&x, &y, 2, None).unwrap();
/// assert!((fit.coefficients()[2] - 1.0).abs() < 1e-13);
/// ```
#[derive(Debug, Clone)]
pub struct PolynomialFit {
    model: LinearModel,
    centre: f64,
    coefficients: Vec<f64>,
}

impl PolynomialFit {
    /// Fits a polynomial of the given degree, optionally with weights as in
    /// [`LinearModel::weighted`].
    pub fn new(
        x: &[f64],
        y: &[f64],
        degree: usize,
        weights: Option<&[f64]>,
    ) -> Result<Self, ModelError> {
        if x.len() != y.len() {
            return Err(ModelError::Shape(
                "the design does not have one row per observation",
            ));
        }
        let (low, high) = (x.iter()).fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), &x| {
            (low.min(x), high.max(x))
        });
        // The middle of the range. For data far from zero the differences are exact.
        let centre = if low <= high {
            0.5 * low + 0.5 * high
        } else {
            0.0
        };
        let mut design = Matrix::from_fn(x.len(), degree + 1, |_, _| 1.0);
        for j in 1..=degree {
            for i in 0..x.len() {
                design[(i, j)] = design[(i, j - 1)] * (x[i] - centre);
            }
        }
        let model = match weights {
            Some(weights) => LinearModel::weighted(&design, y, weights)?,
            None => LinearModel::ordinary(&design, y)?,
        };
        let coefficients = shift(model.coefficients(), centre);
        Ok(Self {
            model,
            centre,
            coefficients,
        })
    }

    /// The model in powers of `x - centre`.
    pub fn model(&self) -> &LinearModel {
        &self.model
    }

    pub fn centre(&self) -> f64 {
        self.centre
    }

    /// Coefficients of the powers of `x`, starting with the constant. They are only meaningful if
    /// the model has full rank.
    pub fn coefficients(&self) -> &[f64] {
        &self.coefficients
    }

    /// Converts a covariance matrix of the coefficients of [`Self::model`] to the powers of `x`.
    pub fn covariance(&self, centred: &Matrix) -> Result<Matrix, ModelError> {
        let p = self.coefficients.len();
        if centred.rows() != p || centred.columns() != p {
            return Err(ModelError::Shape(
                "the covariance does not have one row and column per coefficient",
            ));
        }
        let half = Matrix::from_columns(
            p,
            p,
            (0..p)
                .flat_map(|j| shift(centred.column(j), self.centre))
                .collect(),
        )?
        .transpose();
        let full = Matrix::from_columns(
            p,
            p,
            (0..p)
                .flat_map(|j| shift(half.column(j), self.centre))
                .collect(),
        )?;
        Ok(Matrix::from_fn(p, p, |i, j| {
            0.5 * (full[(i, j)] + full[(j, i)])
        }))
    }
}

/// Coefficients in powers of `x` of a polynomial given in powers of `x - centre`, by repeated
/// synthetic division in double-double arithmetic.
fn shift(coefficients: &[f64], centre: f64) -> Vec<f64> {
    let mut values: Vec<(f64, f64)> = coefficients.iter().map(|&c| (c, 0.0)).collect();
    for i in 0..values.len() {
        for j in (i..values.len() - 1).rev() {
            let next = values[j + 1];
            let (product, product_error) = two_prod(-centre, next.0);
            let (sum, sum_error) = two_sum(values[j].0, product);
            let error = values[j].1 + sum_error + product_error - centre * next.1;
            values[j] = two_sum(sum, error);
        }
    }
    values.into_iter().map(|(high, low)| high + low).collect()
}
