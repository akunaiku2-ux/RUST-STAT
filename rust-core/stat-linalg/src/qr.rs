use crate::error::LinalgError;
use crate::matrix::Matrix;
use crate::{householder, kernels, svd};

/// Householder QR factorisation with column pivoting.
///
/// Rank decisions compare the part of a column that is not explained by the earlier pivots with the
/// norm of the original column. The unit of measurement of a variable therefore has no influence.
///
/// ```
/// use stat_linalg::{Matrix, PivotedQr};
///
/// // The third column is the sum of the first two.
/// let x = Matrix::from_rows(3, 3, &[1.0, 0.0, 1.0, 1.0, 1.0, 2.0, 1.0, 2.0, 3.0]).unwrap();
/// let qr = PivotedQr::new(&x).unwrap();
/// assert_eq!(qr.rank(), 2);
/// assert_eq!(qr.dropped().len(), 1);
/// ```
#[derive(Debug, Clone)]
pub struct PivotedQr {
    /// `R` in the upper triangle, the reflections below the diagonal. Columns are in pivot order.
    packed: Matrix,
    tau: Vec<f64>,
    /// Original index of the column at each position.
    order: Vec<usize>,
    /// Power of two that divided the column at each position.
    scale: Vec<f64>,
    /// Norm of the scaled column at each position.
    norm: Vec<f64>,
    /// Relative size below which a column counts as explained.
    tolerance: f64,
    rank: usize,
}

/// How a column enters the choice of the pivot.
#[derive(Clone, Copy)]
pub(crate) enum Pivoting {
    /// Relative to the norm of the original column, down to a tolerance (regression).
    Relative { tolerance: f64 },
    /// By absolute norm, without rank decision (preparation of the SVD).
    Absolute,
}

impl PivotedQr {
    /// Factorises a matrix and determines its numerical rank.
    pub fn new(matrix: &Matrix) -> Result<Self, LinalgError> {
        Self::with_rows(matrix, matrix.rows())
    }

    /// Factorises a triangle that was reduced from a matrix with `rows` rows. The number of original
    /// rows determines the rounding error that the triangle already contains.
    pub(crate) fn with_rows(matrix: &Matrix, rows: usize) -> Result<Self, LinalgError> {
        let tolerance = rows.max(matrix.columns()) as f64 * f64::EPSILON;
        let mut qr = Self::factor(matrix, Pivoting::Relative { tolerance })?;
        qr.confirm_rank()?;
        Ok(qr)
    }

    pub(crate) fn factor(matrix: &Matrix, pivoting: Pivoting) -> Result<Self, LinalgError> {
        matrix.check_finite()?;
        let (m, n) = (matrix.rows(), matrix.columns());
        let (relative, tolerance) = match pivoting {
            Pivoting::Relative { tolerance } => (true, tolerance),
            Pivoting::Absolute => (false, 0.0),
        };
        let mut packed = matrix.clone();
        let mut scale = vec![kernels::power_of_two(matrix.max_abs()); n];
        let mut norm = vec![1.0; n];
        let mut remaining = vec![0.0; n];
        for j in 0..n {
            let column = packed.column_mut(j);
            if relative {
                scale[j] = kernels::power_of_two(kernels::max_abs(column));
            }
            column.iter_mut().for_each(|value| *value /= scale[j]);
            remaining[j] = kernels::norm(column);
            if relative && remaining[j] > 0.0 {
                norm[j] = remaining[j];
            }
        }
        let mut exact = remaining.clone();
        let mut order: Vec<usize> = (0..n).collect();
        let mut tau = Vec::with_capacity(m.min(n));

        for k in 0..m.min(n) {
            let mut pivot = k;
            for j in k + 1..n {
                if remaining[j] / norm[j] > remaining[pivot] / norm[pivot] {
                    pivot = j;
                }
            }
            if remaining[pivot] / norm[pivot] <= tolerance {
                break;
            }
            packed.swap_columns(k, pivot);
            for values in [&mut scale, &mut norm, &mut remaining, &mut exact] {
                values.swap(k, pivot);
            }
            order.swap(k, pivot);

            tau.push(householder::reflect(&mut packed.column_mut(k)[k..]));
            for j in k + 1..n {
                let (reflector, column) = packed.column_pair_mut(k, j);
                householder::apply(&reflector[k + 1..], tau[k], &mut column[k..]);
                downdate(&mut remaining[j], &mut exact[j], &column[k..]);
            }
        }
        Ok(Self {
            packed,
            rank: tau.len(),
            tau,
            order,
            scale,
            norm,
            tolerance,
        })
    }

    /// Pivoting alone can overlook a deficiency (Kahan's matrix). The inverse of `R` bounds the
    /// smallest singular value from below; only if that bound is not enough are the singular values
    /// computed.
    fn confirm_rank(&mut self) -> Result<(), LinalgError> {
        if self.rank < 2 {
            return Ok(());
        }
        let r = Matrix::from_fn(self.rank, self.rank, |i, j| {
            if i <= j {
                self.packed[(i, j)] / self.norm[j]
            } else {
                0.0
            }
        });
        let bound = 1.0 / (r.frobenius_norm() * invert_upper(&r).frobenius_norm());
        if bound > self.tolerance {
            return Ok(());
        }
        let values = svd::singular_values_of_triangle(&r)?;
        self.rank = values
            .iter()
            .filter(|&&value| value > self.tolerance * values[0])
            .count();
        Ok(())
    }

    pub fn rank(&self) -> usize {
        self.rank
    }

    /// Original indices of the columns that carry the rank, in pivot order.
    pub fn kept(&self) -> &[usize] {
        &self.order[..self.rank]
    }

    /// Original indices of the columns that depend on the kept ones, in increasing order.
    pub fn dropped(&self) -> Vec<usize> {
        let mut dropped = self.order[self.rank..].to_vec();
        dropped.sort_unstable();
        dropped
    }

    /// Original index of the column at each position of the pivot order.
    pub fn permutation(&self) -> &[usize] {
        &self.order
    }

    /// Upper trapezoidal factor for the columns in pivot order, in the units of the input.
    pub fn r(&self) -> Matrix {
        let rows = self.packed.rows().min(self.packed.columns());
        Matrix::from_fn(rows, self.packed.columns(), |i, j| {
            // Rows beyond the last reflection hold only rounding noise of dependent columns.
            if i <= j && i < self.tau.len() {
                self.packed[(i, j)] * self.scale[j]
            } else {
                0.0
            }
        })
    }

    /// The first `min(m, n)` columns of the orthogonal factor.
    pub fn q(&self) -> Matrix {
        let m = self.packed.rows();
        let mut q = Matrix::zeros(m, m.min(self.packed.columns()));
        for j in 0..q.columns() {
            q[(j, j)] = 1.0;
            self.apply_q(q.column_mut(j));
        }
        q
    }

    /// Replaces `y` by `Q^T y`, with the full orthogonal factor.
    pub(crate) fn apply_q_transposed(&self, y: &mut [f64]) {
        for (k, &tau) in self.tau.iter().enumerate() {
            householder::apply(&self.packed.column(k)[k + 1..], tau, &mut y[k..]);
        }
    }

    /// Replaces `y` by `Q y`, with the full orthogonal factor.
    pub(crate) fn apply_q(&self, y: &mut [f64]) {
        for (k, &tau) in self.tau.iter().enumerate().rev() {
            householder::apply(&self.packed.column(k)[k + 1..], tau, &mut y[k..]);
        }
    }

    /// Scale of the kept column at a position.
    pub(crate) fn scale(&self, position: usize) -> f64 {
        self.scale[position]
    }

    /// Solves `R z = b` in place for the kept columns, in scaled units.
    pub(crate) fn solve_r(&self, b: &mut [f64]) {
        for j in (0..self.rank).rev() {
            b[j] /= self.packed[(j, j)];
            let (head, tail) = b.split_at_mut(j);
            kernels::axpy(-tail[0], &self.packed.column(j)[..j], head);
        }
    }

    /// Solves `R^T z = b` in place for the kept columns, in scaled units.
    pub(crate) fn solve_r_transposed(&self, b: &mut [f64]) {
        for j in 0..self.rank {
            let known = kernels::dot(&self.packed.column(j)[..j], &b[..j]);
            b[j] = (b[j] - known) / self.packed[(j, j)];
        }
    }

    /// Inverse of the leading triangle of `R`, in scaled units.
    pub(crate) fn inverse_r(&self) -> Matrix {
        invert_upper(&Matrix::from_fn(self.rank, self.rank, |i, j| {
            if i <= j { self.packed[(i, j)] } else { 0.0 }
        }))
    }
}

/// Updates the norm of the part of a column below the row that was just eliminated.
///
/// The plain formula loses all digits when the column is nearly explained. Once the accumulated loss
/// since the last exact norm reaches half the digits, the norm is computed again (Drmač and
/// Bujanović 2008, doi:10.1145/1377612.1377616).
fn downdate(remaining: &mut f64, exact: &mut f64, column: &[f64]) {
    if *remaining == 0.0 {
        return;
    }
    let ratio = column[0].abs() / *remaining;
    let kept = ((1.0 + ratio) * (1.0 - ratio)).max(0.0);
    let since_exact = *remaining / *exact;
    if kept * since_exact * since_exact <= f64::EPSILON.sqrt() {
        *remaining = kernels::norm(&column[1..]);
        *exact = *remaining;
    } else {
        *remaining *= kept.sqrt();
    }
}

/// Inverse of an upper triangular matrix with non-zero diagonal.
fn invert_upper(r: &Matrix) -> Matrix {
    let n = r.columns();
    let mut inverse = Matrix::zeros(n, n);
    for column in 0..n {
        let x = inverse.column_mut(column);
        x[column] = 1.0;
        for j in (0..=column).rev() {
            x[j] /= r[(j, j)];
            let (head, tail) = x.split_at_mut(j);
            kernels::axpy(-tail[0], &r.column(j)[..j], head);
        }
    }
    inverse
}
