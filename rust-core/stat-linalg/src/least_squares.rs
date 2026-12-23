use stat_math::summation::{self, two_prod, two_sum};

use crate::error::LinalgError;
use crate::matrix::Matrix;
use crate::qr::PivotedQr;
use crate::{kernels, tall};

/// Above this number of entries the block algorithm is used, and refinement is skipped.
const DIRECT_LIMIT: usize = 1 << 20;

const REFINEMENT_STEPS: usize = 3;

/// Solution of a linear least squares problem.
#[derive(Debug, Clone)]
pub struct LeastSquares {
    /// One coefficient per column; zero for dropped columns.
    pub coefficients: Vec<f64>,
    pub residuals: Vec<f64>,
    pub rank: usize,
    /// Columns that depend linearly on the others and were left out, in increasing order.
    pub dropped: Vec<usize>,
    /// `(X^T X)^-1` for the kept columns, with zeros in the rows and columns of dropped ones.
    pub inverse_cross_product: Matrix,
}

/// Minimises `||y - X b||`.
///
/// The design is factorised by QR and never squared. Moderately sized problems are then refined with
/// residuals in twice the working precision (Björck 1967, doi:10.1007/BF01939321), which makes the
/// coefficients accurate to nearly full precision even for badly conditioned designs.
///
/// ```
/// use stat_linalg::{Matrix, least_squares};
///
/// let x = Matrix::from_rows(3, 2, &[1.0, 0.0, 1.0, 1.0, 1.0, 2.0]).unwrap();
/// let fit = least_squares(&x, &[1.0, 3.0, 5.0]).unwrap();
/// assert!((fit.coefficients[1] - 2.0).abs() < 1e-14);
/// ```
pub fn least_squares(x: &Matrix, y: &[f64]) -> Result<LeastSquares, LinalgError> {
    let (n, p) = (x.rows(), x.columns());
    if y.len() != n {
        return Err(LinalgError::Shape(format!(
            "{} responses for {n} rows",
            y.len()
        )));
    }
    if let Some(row) = y.iter().position(|value| !value.is_finite()) {
        return Err(LinalgError::NonFinite { row, column: p });
    }
    if n * p <= DIRECT_LIMIT || n < 4 * (p + 1) {
        direct(x, y)
    } else {
        by_blocks(x, y)
    }
}

fn direct(x: &Matrix, y: &[f64]) -> Result<LeastSquares, LinalgError> {
    let qr = PivotedQr::new(x)?;
    let y_scale = kernels::power_of_two(kernels::max_abs(y));
    let y: Vec<f64> = y.iter().map(|value| value / y_scale).collect();

    let mut residuals = y.clone();
    qr.apply_q_transposed(&mut residuals);
    let mut solution = residuals[..qr.rank()].to_vec();
    qr.solve_r(&mut solution);
    residuals[..qr.rank()].fill(0.0);
    qr.apply_q(&mut residuals);

    let system = AugmentedSystem { x, y: &y, qr: &qr };
    let mut last_change = kernels::max_abs(&solution);
    for _ in 0..REFINEMENT_STEPS {
        let (solution_change, residual_change) = system.correction(&solution, &residuals);
        let change = kernels::max_abs(&solution_change);
        // A correction that does not shrink clearly means that the problem is too ill conditioned
        // for refinement, or that nothing is left to improve.
        if change.is_nan() || change > 0.25 * last_change {
            break;
        }
        kernels::axpy(1.0, &solution_change, &mut solution);
        kernels::axpy(1.0, &residual_change, &mut residuals);
        last_change = change;
    }

    residuals.iter_mut().for_each(|value| *value *= y_scale);
    let scales: Vec<f64> = (0..qr.rank()).map(|k| qr.scale(k)).collect();
    Ok(assemble(&qr, &solution, &scales, y_scale, residuals))
}

fn by_blocks(x: &Matrix, y: &[f64]) -> Result<LeastSquares, LinalgError> {
    x.check_finite()?;
    let p = x.columns();
    let y_scale = kernels::power_of_two(kernels::max_abs(y));
    let mut outer: Vec<f64> = (0..p)
        .map(|j| kernels::power_of_two(kernels::max_abs(x.column(j))))
        .collect();
    outer.push(y_scale);

    let triangle = tall::triangle(x, y, &outer);
    let qr = PivotedQr::with_rows(&Matrix::from_fn(p, p, |i, j| triangle[(i, j)]), x.rows())?;
    let mut solution = triangle.column(p)[..p].to_vec();
    qr.apply_q_transposed(&mut solution);
    solution.truncate(qr.rank());
    qr.solve_r(&mut solution);

    let scales: Vec<f64> = (0..qr.rank())
        .map(|k| qr.scale(k) * outer[qr.kept()[k]])
        .collect();
    let mut fit = assemble(&qr, &solution, &scales, y_scale, y.to_vec());
    for (j, &coefficient) in fit.coefficients.iter().enumerate() {
        kernels::axpy(-coefficient, x.column(j), &mut fit.residuals);
    }
    Ok(fit)
}

/// Returns to the original units and the original column order.
fn assemble(
    qr: &PivotedQr,
    solution: &[f64],
    scales: &[f64],
    y_scale: f64,
    residuals: Vec<f64>,
) -> LeastSquares {
    let p = qr.permutation().len();
    let mut coefficients = vec![0.0; p];
    for (k, &j) in qr.kept().iter().enumerate() {
        coefficients[j] = solution[k] / scales[k] * y_scale;
    }
    let rows = qr.inverse_r().transpose();
    let mut inverse_cross_product = Matrix::zeros(p, p);
    for (a, &i) in qr.kept().iter().enumerate() {
        for (b, &j) in qr.kept().iter().enumerate() {
            inverse_cross_product[(i, j)] =
                kernels::dot(rows.column(a), rows.column(b)) / scales[a] / scales[b];
        }
    }
    LeastSquares {
        coefficients,
        residuals,
        rank: qr.rank(),
        dropped: qr.dropped(),
        inverse_cross_product,
    }
}

/// The system `[I X; X^T 0] [r; b] = [y; 0]` for the kept columns, in scaled units.
struct AugmentedSystem<'a> {
    x: &'a Matrix,
    y: &'a [f64],
    qr: &'a PivotedQr,
}

impl AugmentedSystem<'_> {
    /// Corrections for the solution and the residuals.
    fn correction(&self, solution: &[f64], residuals: &[f64]) -> (Vec<f64>, Vec<f64>) {
        let rank = self.qr.rank();
        // y - r - X b, accumulated together with its rounding errors.
        let mut high = self.y.to_vec();
        let mut low = vec![0.0; high.len()];
        for i in 0..high.len() {
            (high[i], low[i]) = two_sum(high[i], -residuals[i]);
        }
        // -X^T r
        let mut lower = vec![0.0; rank];
        for k in 0..rank {
            let scale = self.qr.scale(k);
            let source = self.x.column(self.qr.kept()[k]);
            let column: Vec<f64> = source.iter().map(|value| value / scale).collect();
            for i in 0..high.len() {
                let (product, product_error) = two_prod(column[i], solution[k]);
                let (sum, sum_error) = two_sum(high[i], -product);
                high[i] = sum;
                low[i] += sum_error - product_error;
            }
            lower[k] = -summation::dot(&column, residuals);
        }
        let mut upper: Vec<f64> = high.iter().zip(&low).map(|(h, l)| h + l).collect();

        self.qr.solve_r_transposed(&mut lower);
        self.qr.apply_q_transposed(&mut upper);
        let mut solution_change: Vec<f64> = upper.iter().zip(&lower).map(|(u, l)| u - l).collect();
        self.qr.solve_r(&mut solution_change);
        upper[..rank].copy_from_slice(&lower);
        self.qr.apply_q(&mut upper);
        (solution_change, upper)
    }
}
