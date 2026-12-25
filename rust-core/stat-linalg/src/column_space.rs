use crate::error::LinalgError;
use crate::matrix::Matrix;
use crate::qr::PivotedQr;
use crate::{kernels, tall};

/// Above this number of entries the block algorithm is used.
const DIRECT_LIMIT: usize = 1 << 20;

/// Orthonormal basis of the column space of a matrix `X`.
///
/// `basis = X * transform`, and `transform * basis^T` is the pseudoinverse that least squares uses.
/// Leverages and robust covariances are computed from these factors, which avoids `(X^T X)^-1`.
#[derive(Debug, Clone)]
pub struct ColumnSpace {
    /// One orthonormal column per dimension.
    pub basis: Matrix,
    /// One row per column of `X`, with zeros for dropped columns.
    pub transform: Matrix,
}

impl ColumnSpace {
    pub fn new(x: &Matrix) -> Result<Self, LinalgError> {
        if x.rows() * x.columns() <= DIRECT_LIMIT || x.rows() < 4 * (x.columns() + 1) {
            return Self::with_tolerance(x, x.rows());
        }
        x.check_finite()?;
        let outer: Vec<f64> = (0..x.columns())
            .map(|j| kernels::power_of_two(kernels::max_abs(x.column(j))))
            .collect();
        let first = from_triangle(x, &outer)?;
        // The product is orthogonal only up to the condition number of X. A second pass on this
        // well conditioned matrix restores full accuracy.
        let basis = x.multiply(&first)?;
        let second = from_triangle(&basis, &vec![1.0; basis.columns()])?;
        Ok(Self {
            basis: basis.multiply(&second)?,
            transform: first.multiply(&second)?,
        })
    }

    /// For a matrix that already contains rounding errors, such as the result of [`crate::triangle`]:
    /// columns count as dependent below `rows` units of rounding instead of one unit per row of `x`.
    pub fn with_tolerance(x: &Matrix, rows: usize) -> Result<Self, LinalgError> {
        let qr = PivotedQr::with_rows(x, rows)?;
        let transform = transform(&qr, &vec![1.0; x.columns()]);
        let q = qr.q();
        let basis = Matrix::from_fn(x.rows(), qr.rank(), |i, j| q[(i, j)]);
        Ok(Self { basis, transform })
    }
}

/// Transform of a matrix with many rows whose columns are first divided by `outer`.
fn from_triangle(x: &Matrix, outer: &[f64]) -> Result<Matrix, LinalgError> {
    let p = x.columns();
    let mut scales = outer.to_vec();
    scales.push(1.0);
    let triangle = tall::triangle(x, &vec![0.0; x.rows()], &scales);
    let square = Matrix::from_fn(p, p, |i, j| triangle[(i, j)]);
    Ok(transform(&PivotedQr::with_rows(&square, x.rows())?, outer))
}

/// `R^-1` in the original units and the original column order.
fn transform(qr: &PivotedQr, outer: &[f64]) -> Matrix {
    let inverse = qr.inverse_r();
    let mut transform = Matrix::zeros(outer.len(), qr.rank());
    for (a, &j) in qr.kept().iter().enumerate() {
        for b in 0..qr.rank() {
            transform[(j, b)] = inverse[(a, b)] / qr.scale(a) / outer[j];
        }
    }
    transform
}
