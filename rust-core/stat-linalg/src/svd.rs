use crate::error::LinalgError;
use crate::kernels;
use crate::matrix::Matrix;
use crate::qr::{PivotedQr, Pivoting};

const MAX_SWEEPS: usize = 60;

/// Column norms below this limit count as zero in a matrix whose largest entry is near 1, because
/// their squares are no longer accurate.
const NEGLIGIBLE: f64 = 1e-140;

/// Singular value decomposition `A = U S V^T`, with `min(m, n)` singular values.
///
/// One-sided Jacobi rotations on the triangular factor of a pivoted QR (Demmel and Veselić 1992,
/// doi:10.1137/0613074; Drmač and Veselić 2008, doi:10.1137/050639193).
///
/// ```
/// use stat_linalg::{Matrix, Svd};
///
/// let a = Matrix::from_rows(2, 2, &[3.0, 0.0, 0.0, -2.0]).unwrap();
/// assert_eq!(Svd::new(&a).unwrap().singular_values, vec![3.0, 2.0]);
/// ```
#[derive(Debug, Clone)]
pub struct Svd {
    pub u: Matrix,
    /// In decreasing order.
    pub singular_values: Vec<f64>,
    /// Columns are the right singular vectors. The entry with the largest absolute value in each
    /// column is positive, which fixes the signs.
    pub v: Matrix,
}

impl Svd {
    pub fn new(matrix: &Matrix) -> Result<Self, LinalgError> {
        let mut svd = if matrix.rows() >= matrix.columns() {
            Self::tall(matrix)?
        } else {
            let svd = Self::tall(&matrix.transpose())?;
            Self {
                u: svd.v,
                singular_values: svd.singular_values,
                v: svd.u,
            }
        };
        svd.fix_signs();
        Ok(svd)
    }

    /// With `A P = Q R` and `R^T = W S Z^T`, the factors are `U = Q Z` and `V = P W`.
    fn tall(matrix: &Matrix) -> Result<Self, LinalgError> {
        let (m, n) = (matrix.rows(), matrix.columns());
        let qr = PivotedQr::factor(matrix, Pivoting::Absolute)?;
        let mut work = qr.r().transpose();
        // Values close to 1, so that squared norms neither overflow nor underflow.
        let scale = kernels::power_of_two(work.max_abs());
        for j in 0..n {
            work.column_mut(j).iter_mut().for_each(|x| *x /= scale);
        }
        let mut z = Matrix::identity(n);
        orthogonalise(&mut work, Some(&mut z))?;

        let norms = column_norms(&work);
        let mut order: Vec<usize> = (0..n).collect();
        order.sort_by(|&a, &b| norms[b].total_cmp(&norms[a]));

        let mut u = Matrix::zeros(m, n);
        let mut w = Matrix::zeros(n, n);
        for (target, &source) in order.iter().enumerate() {
            u.column_mut(target)[..n].copy_from_slice(z.column(source));
            qr.apply_q(u.column_mut(target));
            if norms[source] > 0.0 {
                let column = w.column_mut(target);
                column.copy_from_slice(work.column(source));
                column.iter_mut().for_each(|x| *x /= norms[source]);
            }
        }
        complete_basis(&mut w, norms.iter().filter(|&&norm| norm > 0.0).count())?;
        let mut v = Matrix::zeros(n, n);
        for j in 0..n {
            for (position, &row) in qr.permutation().iter().enumerate() {
                v[(row, j)] = w[(position, j)];
            }
        }
        Ok(Self {
            u,
            singular_values: order.iter().map(|&j| norms[j] * scale).collect(),
            v,
        })
    }

    fn fix_signs(&mut self) {
        for j in 0..self.v.columns() {
            if largest_is_negative(self.v.column(j)) {
                for matrix in [&mut self.u, &mut self.v] {
                    matrix.column_mut(j).iter_mut().for_each(|x| *x = -*x);
                }
            }
        }
    }
}

/// Whether the entry with the largest absolute value (the first one in a tie) is negative.
pub fn largest_is_negative(x: &[f64]) -> bool {
    let mut largest = 0.0_f64;
    for &value in x {
        if value.abs() > largest.abs() {
            largest = value;
        }
    }
    largest < 0.0
}

/// Singular values of an upper triangular matrix, in decreasing order.
pub fn singular_values_of_triangle(r: &Matrix) -> Result<Vec<f64>, LinalgError> {
    let mut work = r.transpose();
    orthogonalise(&mut work, None)?;
    let mut values = column_norms(&work);
    values.sort_by(|a, b| b.total_cmp(a));
    Ok(values)
}

/// Rotates pairs of columns until all are orthogonal relative to their norms, and collects the
/// rotations.
fn orthogonalise(work: &mut Matrix, mut rotations: Option<&mut Matrix>) -> Result<(), LinalgError> {
    let n = work.columns();
    // Rounding in a dot product of short vectors already reaches a few units.
    let tolerance = f64::EPSILON * (work.rows().max(16) as f64).sqrt();
    for _ in 0..MAX_SWEEPS {
        let mut rotated = false;
        for p in 0..n {
            for q in p + 1..n {
                let (x, y) = work.column_pair_mut(p, q);
                let (a, b, c) = (kernels::dot(x, x), kernels::dot(y, y), kernels::dot(x, y));
                let (x_norm, y_norm) = (a.sqrt(), b.sqrt());
                if x_norm.min(y_norm) < NEGLIGIBLE || c.abs() <= tolerance * x_norm * y_norm {
                    continue;
                }
                rotated = true;
                // The smaller root keeps the angle within 45 degrees. `copysign` gives columns of
                // equal norm a rotation too, where a sign function would return zero.
                let zeta = (b - a) / (2.0 * c);
                let tangent = 1.0_f64.copysign(zeta) / (zeta.abs() + kernels::norm(&[1.0, zeta]));
                let cosine = 1.0 / (1.0 + tangent * tangent).sqrt();
                let sine = cosine * tangent;
                kernels::rotate(x, y, cosine, -sine);
                if let Some(matrix) = &mut rotations {
                    let (x, y) = matrix.column_pair_mut(p, q);
                    kernels::rotate(x, y, cosine, -sine);
                }
            }
        }
        if !rotated {
            return Ok(());
        }
    }
    Err(LinalgError::NoConvergence("Jacobi SVD"))
}

fn column_norms(work: &Matrix) -> Vec<f64> {
    (0..work.columns())
        .map(|j| kernels::norm(work.column(j)))
        .map(|norm| if norm < NEGLIGIBLE { 0.0 } else { norm })
        .collect()
}

/// Extends the first `known` orthonormal columns of a square matrix to a full basis.
fn complete_basis(basis: &mut Matrix, known: usize) -> Result<(), LinalgError> {
    let n = basis.rows();
    if known == n {
        return Ok(());
    }
    let first = Matrix::from_fn(n, known, |i, j| basis[(i, j)]);
    let qr = PivotedQr::factor(&first, Pivoting::Absolute)?;
    for j in known..n {
        basis[(j, j)] = 1.0;
        qr.apply_q(basis.column_mut(j));
    }
    Ok(())
}
