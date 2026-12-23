use stat_linalg::{Matrix, SymmetricEigen};

use crate::error::ModelError;

/// Result of [`wald`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wald {
    /// Follows a chi-squared distribution in large samples. Divided by `hypotheses` it is the F
    /// statistic.
    pub chi_squared: f64,
    pub hypotheses: usize,
}

/// Tests `restrictions * coefficients = values` with any estimate of the covariance matrix.
///
/// ```
/// use stat_linalg::Matrix;
/// use stat_model::wald;
///
/// // Two independent estimates with variance 1: the statistic is the sum of their squares.
/// let test = wald(&[1.0, 2.0], &Matrix::identity(2), &Matrix::identity(2), &[0.0, 0.0]).unwrap();
/// assert!((test.chi_squared - 5.0).abs() < 1e-14);
/// ```
pub fn wald(
    coefficients: &[f64],
    covariance: &Matrix,
    restrictions: &Matrix,
    values: &[f64],
) -> Result<Wald, ModelError> {
    let count = restrictions.rows();
    if count == 0 || values.len() != count {
        return Err(ModelError::Shape("there is not one value per hypothesis"));
    }
    let mut difference = restrictions.multiply_vector(coefficients)?;
    for (difference, value) in difference.iter_mut().zip(values) {
        *difference -= value;
    }
    let variance = restrictions
        .multiply(covariance)?
        .multiply(&restrictions.transpose())?;
    // In units of standard errors, so that the check below does not depend on the units.
    let errors: Vec<f64> = (0..count).map(|j| variance[(j, j)].sqrt()).collect();
    if errors.iter().any(|error| error.is_nan() || *error <= 0.0) {
        return Err(ModelError::SingularHypotheses);
    }
    let correlation = Matrix::from_fn(count, count, |i, j| {
        0.5 * (variance[(i, j)] + variance[(j, i)]) / errors[i] / errors[j]
    });
    let eigen = SymmetricEigen::new(&correlation)?;
    let mut chi_squared = 0.0;
    for (j, &value) in eigen.values.iter().enumerate() {
        if value <= 1e-12 * count as f64 {
            return Err(ModelError::SingularHypotheses);
        }
        let part: f64 = (0..count)
            .map(|i| eigen.vectors[(i, j)] * difference[i] / errors[i])
            .sum();
        chi_squared += part * part / value;
    }
    Ok(Wald {
        chi_squared,
        hypotheses: count,
    })
}
