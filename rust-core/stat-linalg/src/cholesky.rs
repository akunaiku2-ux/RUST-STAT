use crate::error::LinalgError;
use crate::kernels;
use crate::matrix::Matrix;

/// Cholesky factorisation `A = L L^T` of a symmetric positive definite matrix.
///
/// A matrix that is singular up to rounding is rejected; nothing is added to the diagonal.
///
/// ```
/// use stat_linalg::{Cholesky, Matrix};
///
/// let a = Matrix::from_rows(2, 2, &[4.0, 2.0, 2.0, 5.0]).unwrap();
/// let cholesky = Cholesky::new(&a).unwrap();
/// assert_eq!(cholesky.solve(&[8.0, 12.0]).unwrap(), vec![1.0, 2.0]);
/// ```
#[derive(Debug, Clone)]
pub struct Cholesky {
    factor: Matrix,
}

impl Cholesky {
    pub fn new(matrix: &Matrix) -> Result<Self, LinalgError> {
        matrix.check_symmetric()?;
        let n = matrix.rows();
        let mut factor = matrix.clone();
        for j in 0..n {
            let pivot = factor[(j, j)];
            // Relative to the variable's own variance, so that units of measurement do not matter.
            let limit = n as f64 * f64::EPSILON * matrix[(j, j)].max(0.0);
            if pivot <= limit {
                return Err(LinalgError::NotPositiveDefinite { index: j });
            }
            let root = pivot.sqrt();
            let column = factor.column_mut(j);
            column[..j].fill(0.0);
            column[j] = root;
            column[j + 1..].iter_mut().for_each(|value| *value /= root);
            for k in j + 1..n {
                let (source, target) = factor.column_pair_mut(j, k);
                kernels::axpy(-source[k], &source[k..], &mut target[k..]);
            }
        }
        Ok(Self { factor })
    }

    /// Lower triangular factor.
    pub fn l(&self) -> &Matrix {
        &self.factor
    }

    /// Solves `A x = b`.
    pub fn solve(&self, b: &[f64]) -> Result<Vec<f64>, LinalgError> {
        let n = self.factor.rows();
        if b.len() != n {
            return Err(LinalgError::Shape(format!(
                "right-hand side of length {} for order {n}",
                b.len()
            )));
        }
        let mut x = b.to_vec();
        for j in 0..n {
            x[j] /= self.factor[(j, j)];
            let (head, tail) = x.split_at_mut(j + 1);
            kernels::axpy(-head[j], &self.factor.column(j)[j + 1..], tail);
        }
        for j in (0..n).rev() {
            let known = kernels::dot(&self.factor.column(j)[j + 1..], &x[j + 1..]);
            x[j] = (x[j] - known) / self.factor[(j, j)];
        }
        Ok(x)
    }

    pub fn inverse(&self) -> Result<Matrix, LinalgError> {
        let n = self.factor.rows();
        let mut inverse = Matrix::identity(n);
        for j in 0..n {
            let solution = self.solve(inverse.column(j))?;
            inverse.column_mut(j).copy_from_slice(&solution);
        }
        Ok(Matrix::from_fn(n, n, |i, j| {
            0.5 * (inverse[(i, j)] + inverse[(j, i)])
        }))
    }
}
