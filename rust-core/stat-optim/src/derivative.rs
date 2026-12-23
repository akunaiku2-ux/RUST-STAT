//! Numerical derivatives by central differences with Richardson extrapolation.
//!
//! Prefer exact derivatives where a formula exists. The step for a parameter is a fraction of
//! `max(|x|, 1)`, so parameters should not be many orders of magnitude below 1.

use stat_linalg::Matrix;

/// Fractions of the parameter size, chosen so that truncation and rounding errors are similar.
const FIRST_STEP: f64 = 6e-3;
const SECOND_STEP: f64 = 1.2e-2;

/// Combines estimates with the steps `h`, `h/2` and `h/4`, whose errors are series in `h^2`.
fn extrapolate(estimate: impl Fn(usize) -> f64) -> f64 {
    let (a, b, c) = (estimate(0), estimate(1), estimate(2));
    let (ab, bc) = (b + (b - a) / 3.0, c + (c - b) / 3.0);
    bc + (bc - ab) / 15.0
}

/// A step that is represented exactly in `x + step`.
fn step(x: f64, fraction: f64) -> f64 {
    let step = fraction * x.abs().max(1.0);
    (x + step) - x
}

/// Gradient of a function. Uses six evaluations per parameter; the relative error is about `1e-12`
/// for well-scaled smooth functions.
///
/// ```
/// let gradient = stat_optim::derivative::gradient(|x| x[0] * x[0] * x[1], &[3.0, 2.0]);
/// assert!((gradient[0] - 12.0).abs() < 1e-10 && (gradient[1] - 9.0).abs() < 1e-10);
/// ```
pub fn gradient(mut f: impl FnMut(&[f64]) -> f64, x: &[f64]) -> Vec<f64> {
    let jacobian = jacobian(|x, out| out[0] = f(x), x, 1);
    (0..x.len()).map(|j| jacobian[(0, j)]).collect()
}

/// Matrix of the derivatives of `outputs` functions, one row per function. `f` writes the values at
/// its first argument to the second one.
pub fn jacobian(mut f: impl FnMut(&[f64], &mut [f64]), x: &[f64], outputs: usize) -> Matrix {
    let mut result = Matrix::zeros(outputs, x.len());
    let mut point = x.to_vec();
    let mut differences = [
        vec![0.0; outputs],
        vec![0.0; outputs],
        vec![0.0; outputs],
    ];
    let (mut above, mut below) = (vec![0.0; outputs], vec![0.0; outputs]);
    for j in 0..x.len() {
        let mut h = step(x[j], FIRST_STEP);
        for difference in &mut differences {
            point[j] = x[j] + h;
            f(&point, &mut above);
            point[j] = x[j] - h;
            f(&point, &mut below);
            for i in 0..outputs {
                difference[i] = (above[i] - below[i]) / (2.0 * h);
            }
            h *= 0.5;
        }
        point[j] = x[j];
        for i in 0..outputs {
            result[(i, j)] = extrapolate(|level| differences[level][i]);
        }
    }
    result
}

/// Hessian from an exact gradient, which `f` writes to its second argument. The result is
/// symmetric.
pub fn hessian_from_gradient(f: impl FnMut(&[f64], &mut [f64]), x: &[f64]) -> Matrix {
    let n = x.len();
    let raw = jacobian(f, x, n);
    Matrix::from_fn(n, n, |i, j| 0.5 * (raw[(i, j)] + raw[(j, i)]))
}

/// Hessian from function values only. The relative error is about `1e-9` for well-scaled smooth
/// functions, so use [`hessian_from_gradient`] where a gradient exists.
pub fn hessian(mut f: impl FnMut(&[f64]) -> f64, x: &[f64]) -> Matrix {
    let n = x.len();
    let centre = f(x);
    let mut result = Matrix::zeros(n, n);
    let mut point = x.to_vec();
    for i in 0..n {
        for j in 0..=i {
            let (hi, hj) = (step(x[i], SECOND_STEP), step(x[j], SECOND_STEP));
            let mut levels = [0.0; 3];
            for (level, estimate) in levels.iter_mut().enumerate() {
                let scale = [1.0, 0.5, 0.25][level];
                let (hi, hj) = (scale * hi, scale * hj);
                let mut at = |si: f64, sj: f64| {
                    point.copy_from_slice(x);
                    point[i] += si * hi;
                    point[j] += sj * hj;
                    f(&point)
                };
                *estimate = if i == j {
                    // Two half shifts of the same parameter add up to one step.
                    (at(0.5, 0.5) - 2.0 * centre + at(-0.5, -0.5)) / (hi * hi)
                } else {
                    (at(1.0, 1.0) - at(1.0, -1.0) - at(-1.0, 1.0) + at(-1.0, -1.0))
                        / (4.0 * hi * hj)
                };
            }
            let value = extrapolate(|level| levels[level]);
            result[(i, j)] = value;
            result[(j, i)] = value;
        }
    }
    result
}
