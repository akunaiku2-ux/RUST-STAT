use crate::error::LinalgError;
use crate::matrix::Matrix;
use crate::svd::largest_is_negative;
use crate::{householder, kernels};

const MAX_STEPS_PER_VALUE: usize = 60;

/// Eigenvalues and eigenvectors of a symmetric matrix.
///
/// Householder reduction to tridiagonal form, followed by QR steps with Wilkinson's shift.
///
/// ```
/// use stat_linalg::{Matrix, SymmetricEigen};
///
/// let a = Matrix::from_rows(2, 2, &[2.0, 1.0, 1.0, 2.0]).unwrap();
/// let eigen = SymmetricEigen::new(&a).unwrap();
/// assert!((eigen.values[0] - 1.0).abs() < 1e-14);
/// assert!((eigen.values[1] - 3.0).abs() < 1e-14);
/// ```
#[derive(Debug, Clone)]
pub struct SymmetricEigen {
    /// In increasing order.
    pub values: Vec<f64>,
    /// Orthonormal eigenvectors in the columns. The entry with the largest absolute value in each
    /// column is positive.
    pub vectors: Matrix,
}

impl SymmetricEigen {
    pub fn new(matrix: &Matrix) -> Result<Self, LinalgError> {
        matrix.check_symmetric()?;
        let n = matrix.rows();
        let scale = kernels::power_of_two(matrix.max_abs());
        let scaled = Matrix::from_fn(n, n, |i, j| {
            0.5 * (matrix[(i, j)] / scale + matrix[(j, i)] / scale)
        });
        let (mut diagonal, mut off_diagonal, mut vectors) = tridiagonalise(scaled);
        diagonalise(&mut diagonal, &mut off_diagonal, &mut vectors)?;

        let mut order: Vec<usize> = (0..n).collect();
        order.sort_by(|&a, &b| diagonal[a].total_cmp(&diagonal[b]));
        let mut sorted = Matrix::zeros(n, n);
        for (target, &source) in order.iter().enumerate() {
            let column = vectors.column(source);
            let sign = if largest_is_negative(column) {
                -1.0
            } else {
                1.0
            };
            kernels::axpy(sign, column, sorted.column_mut(target));
        }
        Ok(Self {
            values: order.iter().map(|&j| diagonal[j] * scale).collect(),
            vectors: sorted,
        })
    }
}

/// `A = Q T Q^T`. Returns the diagonal and off-diagonal of `T`, and `Q`.
fn tridiagonalise(mut a: Matrix) -> (Vec<f64>, Vec<f64>, Matrix) {
    let n = a.rows();
    let steps = n.saturating_sub(1);
    let mut off_diagonal = vec![0.0; steps];
    let mut taus = vec![0.0; steps];
    for k in 0..steps {
        let mut v = a.column(k)[k + 1..].to_vec();
        let tau = householder::reflect(&mut v);
        off_diagonal[k] = v[0];
        taus[k] = tau;
        if tau == 0.0 {
            continue;
        }
        v[0] = 1.0;
        a.column_mut(k)[k + 1..].copy_from_slice(&v);
        // A := A - v w^T - w v^T with w = p - (tau/2)(p^T v) v and p = tau A v.
        let mut w = vec![0.0; v.len()];
        for (j, &factor) in v.iter().enumerate() {
            kernels::axpy(tau * factor, &a.column(k + 1 + j)[k + 1..], &mut w);
        }
        let overlap = 0.5 * tau * kernels::dot(&w, &v);
        kernels::axpy(-overlap, &v, &mut w);
        for j in 0..v.len() {
            let column = &mut a.column_mut(k + 1 + j)[k + 1..];
            kernels::axpy(-w[j], &v, column);
            kernels::axpy(-v[j], &w, column);
        }
    }
    let diagonal = (0..n).map(|i| a[(i, i)]).collect();
    let mut q = Matrix::identity(n);
    for k in (0..steps).rev() {
        let tail = &a.column(k)[k + 2..];
        for j in k + 1..n {
            householder::apply(tail, taus[k], &mut q.column_mut(j)[k + 1..]);
        }
    }
    (diagonal, off_diagonal, q)
}

/// Implicit QR iteration on a tridiagonal matrix. The rotations are applied to `vectors`.
fn diagonalise(d: &mut [f64], e: &mut [f64], vectors: &mut Matrix) -> Result<(), LinalgError> {
    let n = d.len();
    let mut steps = 0;
    let mut high = n.saturating_sub(1);
    while high > 0 {
        // The unreduced block that ends at `high` starts at `low`.
        let mut low = high;
        while low > 0 {
            let negligible = f64::EPSILON * (d[low - 1].abs() + d[low].abs());
            if e[low - 1].abs() <= negligible.max(f64::MIN_POSITIVE) {
                e[low - 1] = 0.0;
                break;
            }
            low -= 1;
        }
        if low == high {
            high -= 1;
            continue;
        }
        steps += 1;
        if steps > MAX_STEPS_PER_VALUE * n {
            return Err(LinalgError::NoConvergence("symmetric QR iteration"));
        }
        qr_step(d, e, vectors, low, high);
    }
    Ok(())
}

fn qr_step(d: &mut [f64], e: &mut [f64], vectors: &mut Matrix, low: usize, high: usize) {
    let half_gap = 0.5 * (d[high - 1] - d[high]);
    let last = e[high - 1];
    let root = kernels::norm(&[half_gap, last]).copysign(half_gap);
    let shift = d[high] - last / (half_gap + root) * last;
    let mut x = d[low] - shift;
    let mut z = e[low];
    for k in low..high {
        let length = kernels::norm(&[x, z]);
        let (cosine, sine) = if length == 0.0 {
            (1.0, 0.0)
        } else {
            (x / length, z / length)
        };
        if k > low {
            e[k - 1] = length;
        }
        let (first, second, off) = (d[k], d[k + 1], e[k]);
        let cross = 2.0 * cosine * sine * off;
        d[k] = cosine * cosine * first + cross + sine * sine * second;
        d[k + 1] = sine * sine * first - cross + cosine * cosine * second;
        e[k] = cosine * sine * (second - first) + (cosine * cosine - sine * sine) * off;
        if k + 1 < high {
            x = e[k];
            z = sine * e[k + 1];
            e[k + 1] *= cosine;
        }
        let (left, right) = vectors.column_pair_mut(k, k + 1);
        kernels::rotate(left, right, cosine, sine);
    }
}
