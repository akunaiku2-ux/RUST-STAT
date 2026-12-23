//! Eigenvalues of a general real matrix: balancing, Hessenberg reduction and the double-shift QR
//! iteration of Francis.

use crate::error::LinalgError;
use crate::matrix::Matrix;
use crate::{householder, kernels};

const MAX_ITERATIONS: usize = 60;

/// Complex number, as returned by [`eigenvalues`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Complex {
    pub re: f64,
    pub im: f64,
}

impl Complex {
    /// Absolute value.
    pub fn modulus(self) -> f64 {
        kernels::norm(&[self.re, self.im])
    }
}

/// Eigenvalues of a square matrix, by decreasing modulus. Complex eigenvalues come in exact
/// conjugate pairs, the one with positive imaginary part first.
///
/// ```
/// use stat_linalg::{Matrix, eigenvalues};
///
/// // A rotation by 90 degrees has the eigenvalues i and -i.
/// let a = Matrix::from_rows(2, 2, &[0.0, -1.0, 1.0, 0.0]).unwrap();
/// let values = eigenvalues(&a).unwrap();
/// assert_eq!((values[0].re, values[0].im), (0.0, 1.0));
/// assert_eq!((values[1].re, values[1].im), (0.0, -1.0));
/// ```
pub fn eigenvalues(matrix: &Matrix) -> Result<Vec<Complex>, LinalgError> {
    matrix.check_square()?;
    matrix.check_finite()?;
    let n = matrix.rows();
    let scale = kernels::power_of_two(matrix.max_abs());
    let mut h = Matrix::from_fn(n, n, |i, j| matrix[(i, j)] / scale);
    balance(&mut h);
    reduce_to_hessenberg(&mut h);
    let mut values = francis(&mut h)?;
    for value in &mut values {
        value.re *= scale;
        value.im *= scale;
    }
    // Conjugates have the same modulus and stay adjacent because the sort is stable.
    values.sort_by(|a, b| b.modulus().total_cmp(&a.modulus()));
    Ok(values)
}

/// Scales rows and columns by powers of two until their sums are comparable.
fn balance(a: &mut Matrix) {
    let n = a.rows();
    let mut done = false;
    while !done {
        done = true;
        for i in 0..n {
            let (mut column, mut row) = (0.0, 0.0);
            for j in (0..n).filter(|&j| j != i) {
                column += a[(j, i)].abs();
                row += a[(i, j)].abs();
            }
            if column == 0.0 || row == 0.0 {
                continue;
            }
            let total = column + row;
            let mut factor = 1.0;
            while column < row / 2.0 {
                factor *= 2.0;
                column *= 4.0;
            }
            while column >= row * 2.0 {
                factor /= 2.0;
                column /= 4.0;
            }
            if (column + row) / factor < 0.95 * total {
                done = false;
                for j in 0..n {
                    a[(i, j)] /= factor;
                }
                a.column_mut(i).iter_mut().for_each(|x| *x *= factor);
            }
        }
    }
}

fn reduce_to_hessenberg(a: &mut Matrix) {
    let n = a.rows();
    for k in 0..n.saturating_sub(2) {
        let mut v = a.column(k)[k + 1..].to_vec();
        let tau = householder::reflect(&mut v);
        if tau == 0.0 {
            continue;
        }
        let column = a.column_mut(k);
        column[k + 1] = v[0];
        column[k + 2..].fill(0.0);
        for j in k + 1..n {
            householder::apply(&v[1..], tau, &mut a.column_mut(j)[k + 1..]);
        }
        v[0] = 1.0;
        let mut product = vec![0.0; n];
        for (j, &factor) in v.iter().enumerate() {
            kernels::axpy(factor, a.column(k + 1 + j), &mut product);
        }
        for (j, &factor) in v.iter().enumerate() {
            kernels::axpy(-tau * factor, &product, a.column_mut(k + 1 + j));
        }
    }
}

/// Eigenvalues of a Hessenberg matrix. One or two values are split off at the lower end at a time.
fn francis(h: &mut Matrix) -> Result<Vec<Complex>, LinalgError> {
    let n = h.rows();
    let size = h.frobenius_norm();
    let mut values = vec![Complex { re: 0.0, im: 0.0 }; n];
    // `end` is one past the last row of the active block.
    let mut end = n;
    let mut iterations = 0;
    // Sum of the exceptional shifts that were subtracted from the diagonal.
    let mut shifted = 0.0;
    while end > 0 {
        let last = end - 1;
        let start = block_start(h, last, size);
        if start + 1 >= last {
            if start == last {
                values[last].re = h[(last, last)] + shifted;
            } else {
                (values[start], values[last]) = pair(h, last, shifted);
            }
            end = start;
            iterations = 0;
            continue;
        }
        if iterations == MAX_ITERATIONS {
            return Err(LinalgError::NoConvergence("double-shift QR iteration"));
        }
        // The two shifts are the eigenvalues of [x, w; 1, y].
        let mut x = h[(last, last)];
        let mut y = h[(last - 1, last - 1)];
        let mut w = h[(last, last - 1)] * h[(last - 1, last)];
        if iterations > 0 && iterations % 10 == 0 {
            // A cycle is broken by shifts that are unrelated to the current block.
            shifted += x;
            for i in 0..end {
                h[(i, i)] -= x;
            }
            let s = h[(last, last - 1)].abs() + h[(last - 1, last - 2)].abs();
            x = 0.75 * s;
            y = x;
            w = -0.4375 * s * s;
        }
        iterations += 1;
        double_shift_sweep(h, start, last, [x, y, w]);
    }
    Ok(values)
}

/// First row of the unreduced block that ends at `last`.
fn block_start(h: &mut Matrix, last: usize, size: f64) -> usize {
    let mut start = last;
    while start > 0 {
        let neighbours = h[(start - 1, start - 1)].abs() + h[(start, start)].abs();
        let reference = if neighbours == 0.0 { size } else { neighbours };
        if h[(start, start - 1)].abs() <= f64::EPSILON * reference {
            h[(start, start - 1)] = 0.0;
            break;
        }
        start -= 1;
    }
    start
}

/// Eigenvalues of the 2 x 2 block that ends at `last`.
fn pair(h: &Matrix, last: usize, shifted: f64) -> (Complex, Complex) {
    let corner = h[(last, last)];
    let half_gap = 0.5 * (h[(last - 1, last - 1)] - corner);
    let w = h[(last, last - 1)] * h[(last - 1, last)];
    let discriminant = half_gap * half_gap + w;
    let root = discriminant.abs().sqrt();
    let base = corner + shifted;
    if discriminant < 0.0 {
        let re = base + half_gap;
        return (Complex { re, im: root }, Complex { re, im: -root });
    }
    // The second value comes from the product of both, which avoids cancellation.
    let z = half_gap + root.copysign(half_gap);
    let first = base + z;
    let second = if z == 0.0 { base } else { base - w / z };
    (
        Complex { re: first, im: 0.0 },
        Complex {
            re: second,
            im: 0.0,
        },
    )
}

fn double_shift_sweep(h: &mut Matrix, start: usize, last: usize, [x, y, w]: [f64; 3]) {
    // Start further down if two consecutive small subdiagonal entries allow it.
    let mut m = last - 2;
    let mut reflector;
    loop {
        let z = h[(m, m)];
        let (r, s) = (x - z, y - z);
        reflector = [
            (r * s - w) / h[(m + 1, m)] + h[(m, m + 1)],
            h[(m + 1, m + 1)] - z - r - s,
            h[(m + 2, m + 1)],
        ];
        let size = kernels::max_abs(&reflector);
        if size > 0.0 {
            reflector.iter_mut().for_each(|value| *value /= size);
        }
        if m == start {
            break;
        }
        let left = h[(m, m - 1)].abs() * (reflector[1].abs() + reflector[2].abs());
        let around = h[(m - 1, m - 1)].abs() + z.abs() + h[(m + 1, m + 1)].abs();
        if left <= f64::EPSILON * reflector[0].abs() * around {
            break;
        }
        m -= 1;
    }
    for k in m..last {
        let size = if k + 1 == last { 2 } else { 3 };
        if k > m {
            for i in 0..size {
                reflector[i] = h[(k + i, k - 1)];
            }
        }
        let tau = householder::reflect(&mut reflector[..size]);
        if k > m {
            h[(k, k - 1)] = reflector[0];
            for i in 1..size {
                h[(k + i, k - 1)] = 0.0;
            }
        } else if m > start {
            // The two small entries make the other effects on this column negligible.
            h[(k, k - 1)] *= 1.0 - tau;
        }
        if tau == 0.0 {
            continue;
        }
        let tail = &reflector[1..size];
        for j in k..=last {
            householder::apply(tail, tau, &mut h.column_mut(j)[k..k + size]);
        }
        for i in start..=last.min(k + 3) {
            let mut sum = h[(i, k)];
            for (offset, factor) in tail.iter().enumerate() {
                sum += factor * h[(i, k + 1 + offset)];
            }
            sum *= tau;
            h[(i, k)] -= sum;
            for (offset, factor) in tail.iter().enumerate() {
                h[(i, k + 1 + offset)] -= sum * factor;
            }
        }
    }
}
