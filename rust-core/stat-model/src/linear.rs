use stat_linalg::{Cholesky, LeastSquares, Matrix, least_squares};
use stat_math::summation;

use crate::error::ModelError;
use crate::sandwich::Sandwich;

/// A fitted linear model `y = X b + e`.
///
/// Weighted and generalised models are transformed to `W X` and `W y` with independent errors of
/// equal variance, where `W^T W` is the inverse of the error covariance up to a factor. All
/// covariance estimators work on the transformed model.
///
/// ```
/// use stat_linalg::Matrix;
/// use stat_model::LinearModel;
///
/// let x = Matrix::from_rows(4, 2, &[1.0, 0.0, 1.0, 1.0, 1.0, 2.0, 1.0, 3.0]).unwrap();
/// let model = LinearModel::ordinary(&x, &[1.0, 3.0, 2.0, 4.0]).unwrap();
/// assert!((model.coefficients()[1] - 0.8).abs() < 1e-14);
/// assert_eq!(model.degrees_of_freedom(), 2);
/// ```
#[derive(Debug, Clone)]
pub struct LinearModel {
    design: Matrix,
    response: Vec<f64>,
    /// A constant in the original model, transformed.
    constant: Vec<f64>,
    fit: LeastSquares,
    /// In the units of the response, if the model is transformed.
    residuals: Option<Vec<f64>>,
    residual_sum_of_squares: f64,
}

impl LinearModel {
    /// Ordinary least squares.
    pub fn ordinary(x: &Matrix, y: &[f64]) -> Result<Self, ModelError> {
        check_shape(x, y)?;
        Self::fit(x.clone(), y.to_vec(), vec![1.0; y.len()])
    }

    /// Weighted least squares. The variance of an observation is proportional to the inverse of its
    /// weight; the scale of the weights does not matter for the coefficients and their covariance.
    pub fn weighted(x: &Matrix, y: &[f64], weights: &[f64]) -> Result<Self, ModelError> {
        check_shape(x, y)?;
        if weights.len() != y.len() {
            return Err(ModelError::Shape("there is not one weight per observation"));
        }
        if let Some(row) = (weights.iter()).position(|w| !w.is_finite() || *w <= 0.0) {
            return Err(ModelError::InvalidWeight { row });
        }
        let roots: Vec<f64> = weights.iter().map(|w| w.sqrt()).collect();
        let design = Matrix::from_fn(x.rows(), x.columns(), |i, j| roots[i] * x[(i, j)]);
        let response = roots.iter().zip(y).map(|(root, y)| root * y).collect();
        let mut model = Self::fit(design, response, roots.clone())?;
        let residuals = model.fit.residuals.iter().zip(&roots);
        model.residuals = Some(residuals.map(|(e, root)| e / root).collect());
        Ok(model)
    }

    /// Generalised least squares for errors whose covariance matrix is proportional to
    /// `covariance`.
    pub fn generalised(x: &Matrix, y: &[f64], covariance: &Matrix) -> Result<Self, ModelError> {
        check_shape(x, y)?;
        if covariance.rows() != y.len() {
            return Err(ModelError::Shape(
                "the error covariance does not have one row per observation",
            ));
        }
        let cholesky = Cholesky::new(covariance)?;
        let lower = cholesky.l();
        let mut design = x.clone();
        for j in 0..x.columns() {
            solve_lower(lower, design.column_mut(j));
        }
        let mut response = y.to_vec();
        solve_lower(lower, &mut response);
        let mut constant = vec![1.0; y.len()];
        solve_lower(lower, &mut constant);
        let mut model = Self::fit(design, response, constant)?;
        model.residuals = Some(lower.multiply_vector(&model.fit.residuals)?);
        Ok(model)
    }

    fn fit(design: Matrix, response: Vec<f64>, constant: Vec<f64>) -> Result<Self, ModelError> {
        let fit = least_squares(&design, &response)?;
        let residual_sum_of_squares = summation::dot(&fit.residuals, &fit.residuals);
        Ok(Self {
            design,
            response,
            constant,
            fit,
            residuals: None,
            residual_sum_of_squares,
        })
    }

    /// One coefficient per column of the design; zero for dropped columns.
    pub fn coefficients(&self) -> &[f64] {
        &self.fit.coefficients
    }

    /// Columns that depend linearly on the others and were left out, in increasing order.
    pub fn dropped(&self) -> &[usize] {
        &self.fit.dropped
    }

    /// Number of estimated coefficients.
    pub fn rank(&self) -> usize {
        self.fit.rank
    }

    pub fn observations(&self) -> usize {
        self.response.len()
    }

    /// Observations minus estimated coefficients.
    pub fn degrees_of_freedom(&self) -> usize {
        self.observations() - self.rank()
    }

    /// `y - X b` in the units of the response.
    pub fn residuals(&self) -> &[f64] {
        self.residuals.as_ref().unwrap_or(&self.fit.residuals)
    }

    /// Residuals of the transformed model; equal to [`Self::residuals`] for ordinary least squares.
    pub fn transformed_residuals(&self) -> &[f64] {
        &self.fit.residuals
    }

    /// Sum of the squared transformed residuals.
    pub fn residual_sum_of_squares(&self) -> f64 {
        self.residual_sum_of_squares
    }

    /// Sum of squares of the transformed response, around its weighted mean if the model contains a
    /// constant (`centred`).
    pub fn total_sum_of_squares(&self, centred: bool) -> f64 {
        let mean = if centred {
            summation::dot(&self.constant, &self.response)
                / summation::dot(&self.constant, &self.constant)
        } else {
            0.0
        };
        let deviations: Vec<f64> = (self.response.iter().zip(&self.constant))
            .map(|(y, c)| y - mean * c)
            .collect();
        summation::dot(&deviations, &deviations)
    }

    /// Unbiased estimate of the error variance (of an observation with weight 1).
    pub fn variance(&self) -> Result<f64, ModelError> {
        match self.degrees_of_freedom() {
            0 => Err(ModelError::NoDegreesOfFreedom),
            df => Ok(self.residual_sum_of_squares / df as f64),
        }
    }

    /// Covariance of the coefficients if the error assumptions of the model hold.
    pub fn covariance(&self) -> Result<Matrix, ModelError> {
        let variance = self.variance()?;
        let inverse = &self.fit.inverse_cross_product;
        Ok(Matrix::from_fn(
            inverse.rows(),
            inverse.columns(),
            |i, j| variance * inverse[(i, j)],
        ))
    }

    /// Prepares covariance estimators that do not rely on the error assumptions of the model.
    pub fn sandwich(&self) -> Result<Sandwich, ModelError> {
        Sandwich::new(&self.design, &self.fit.residuals)
    }
}

fn check_shape(x: &Matrix, y: &[f64]) -> Result<(), ModelError> {
    if x.rows() != y.len() {
        Err(ModelError::Shape(
            "the design does not have one row per observation",
        ))
    } else if x.columns() == 0 {
        Err(ModelError::Shape("the design has no columns"))
    } else {
        Ok(())
    }
}

/// Solves `L z = b` in place.
fn solve_lower(lower: &Matrix, b: &mut [f64]) {
    for j in 0..b.len() {
        let column = lower.column(j);
        b[j] /= column[j];
        let (head, tail) = b.split_at_mut(j + 1);
        for (value, entry) in tail.iter_mut().zip(&column[j + 1..]) {
            *value -= head[j] * entry;
        }
    }
}
