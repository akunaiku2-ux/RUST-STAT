use stat_linalg::{Cholesky, LinalgError, Matrix, SymmetricEigen};

use crate::control::{Control, Minimum, OptimError, Reason};
use crate::line_search::{self, Point};
use crate::quasi_newton::{Evaluator, GRADIENT_ZERO, decrease_is_hidden, decrease_is_negligible};
use crate::vector;

/// Curvatures below this fraction of the largest one are raised to it in an indefinite Hessian.
const SMALLEST_CURVATURE: f64 = 1e-8;

/// Minimises a smooth function with Newton's method.
///
/// `function` is used as in [`bfgs`](crate::bfgs); `hessian` returns the symmetric matrix of second
/// derivatives. Where that matrix is not positive definite, its eigenvalues are replaced by their
/// absolute values, so the method moves away from saddle points and maxima.
///
/// A result is only returned if the Hessian there is positive definite or singular up to rounding;
/// a stationary point with a clear direction of decrease gives [`OptimError::NotAMinimum`].
///
/// ```
/// use stat_linalg::Matrix;
/// use stat_optim::{Control, newton};
///
/// // Maximum likelihood estimate of a Poisson mean on the log scale: ln(12 / 4).
/// let result = newton(
///     |x, gradient| {
///         gradient[0] = 4.0 * libm::exp(x[0]) - 12.0;
///         4.0 * libm::exp(x[0]) - 12.0 * x[0]
///     },
///     |x| Matrix::from_fn(1, 1, |_, _| 4.0 * libm::exp(x[0])),
///     &[0.0],
///     Control::default(),
/// );
/// assert!((result.unwrap().x[0] - 3.0_f64.ln()).abs() < 1e-14);
/// ```
pub fn newton(
    function: impl FnMut(&[f64], &mut [f64]) -> f64,
    mut hessian: impl FnMut(&[f64]) -> Matrix,
    start: &[f64],
    mut control: Control,
) -> Result<Minimum, OptimError> {
    let (mut evaluator, mut current) = Evaluator::new(function, start)?;
    for iteration in 1..=control.max_iterations {
        control.report(iteration, current.value)?;
        let matrix = hessian(&current.x);
        if matrix.rows() != start.len() || matrix.columns() != start.len() {
            return Err(OptimError::Shape(
                "the Hessian does not have one row and column per parameter",
            ));
        }
        let Step {
            direction,
            has_decrease,
        } = step(&matrix, &current.gradient)?;
        let slope = vector::dot(&current.gradient, &direction);
        let stationary = vector::relative_gradient(&current.x, current.value, &current.gradient)
            <= GRADIENT_ZERO
            || decrease_is_negligible(&current, slope);
        if stationary {
            return if has_decrease {
                Err(OptimError::NotAMinimum {
                    x: current.x,
                    value: current.value,
                })
            } else {
                let last = evaluator.polish(current, &direction);
                Ok(evaluator.finish(last, iteration, Reason::PredictedDecrease))
            };
        }
        let mut evaluate = |x| evaluator.at(x);
        match line_search::search(&mut evaluate, &current, &direction, 1.0) {
            Some(next) => current = next,
            None if decrease_is_hidden(&current, slope) && !has_decrease => {
                return Ok(evaluator.finish(current, iteration, Reason::Rounding));
            }
            None => {
                let Point { x, value, .. } = current;
                return Err(OptimError::NoDecrease { x, value });
            }
        }
    }
    Err(OptimError::IterationLimit {
        x: current.x,
        value: current.value,
    })
}

struct Step {
    direction: Vec<f64>,
    /// The Hessian has a clearly negative eigenvalue.
    has_decrease: bool,
}

/// Newton direction, computed after scaling the Hessian to a unit diagonal so that the units of the
/// parameters do not matter.
fn step(hessian: &Matrix, gradient: &[f64]) -> Result<Step, LinalgError> {
    let n = gradient.len();
    let scale: Vec<f64> = (0..n)
        .map(|j| hessian[(j, j)].abs().sqrt())
        .map(|s| if s > 0.0 { s } else { 1.0 })
        .collect();
    let scaled = Matrix::from_fn(n, n, |i, j| hessian[(i, j)] / scale[i] / scale[j]);
    let rhs: Vec<f64> = gradient.iter().zip(&scale).map(|(g, s)| -g / s).collect();
    let (solution, has_decrease) = match Cholesky::new(&scaled) {
        Ok(cholesky) => (cholesky.solve(&rhs)?, false),
        Err(LinalgError::NotPositiveDefinite { .. }) => {
            let eigen = SymmetricEigen::new(&scaled)?;
            let largest = eigen.values.iter().fold(0.0_f64, |max, v| max.max(v.abs()));
            let floor = (SMALLEST_CURVATURE * largest).max(f64::MIN_POSITIVE);
            let mut solution = vec![0.0; n];
            for (j, &value) in eigen.values.iter().enumerate() {
                let vector = eigen.vectors.column(j);
                let factor = vector::dot(vector, &rhs) / value.abs().max(floor);
                solution = vector::shifted(&solution, factor, vector);
            }
            let has_decrease = eigen.values.iter().any(|&value| value < -floor);
            (solution, has_decrease)
        }
        Err(error) => return Err(error),
    };
    Ok(Step {
        direction: solution.iter().zip(&scale).map(|(x, s)| x / s).collect(),
        has_decrease,
    })
}
