//! BFGS with a dense inverse Hessian and with limited memory.

use std::collections::VecDeque;

use stat_linalg::Matrix;

use crate::control::{Control, Minimum, OptimError, Reason};
use crate::line_search::{self, Point};
use crate::vector;

/// Predicted decrease, relative to the function value, below which the search ends.
pub(crate) const DECREASE_TOLERANCE: f64 = 1e-18;
/// The relative gradient must be below this limit as well, because an approximate Hessian can
/// predict too small a decrease.
pub(crate) const GRADIENT_LIMIT: f64 = 1e-6;
pub(crate) const GRADIENT_ZERO: f64 = 1e-14;
/// Predicted decrease that rounding errors can hide.
const HIDDEN_DECREASE: f64 = 1e-10;
/// Number of steps that [`lbfgs`] remembers.
const MEMORY: usize = 10;

/// Approximation of the inverse Hessian.
trait InverseHessian {
    fn is_empty(&self) -> bool;
    fn clear(&mut self);
    /// Product with a vector.
    fn apply(&self, gradient: &[f64]) -> Vec<f64>;
    /// Learns from a step `s` that changed the gradient by `y`, with `s'y > 0`.
    fn update(&mut self, s: Vec<f64>, y: Vec<f64>, sy: f64);
}

/// Minimises a smooth function with the BFGS method.
///
/// `function` returns the value at the first argument and writes the gradient to the second one.
/// Points where the value is NaN or infinite are avoided, so a function may use them to reject
/// parameters.
///
/// ```
/// use stat_optim::{Control, bfgs};
///
/// let result = bfgs(
///     |x, gradient| {
///         let (a, b) = (1.0 - x[0], x[1] - x[0] * x[0]);
///         gradient[0] = -2.0 * a - 400.0 * x[0] * b;
///         gradient[1] = 200.0 * b;
///         a * a + 100.0 * b * b
///     },
///     &[-1.2, 1.0],
///     Control::default(),
/// );
/// assert!((result.unwrap().x[1] - 1.0).abs() < 1e-10);
/// ```
pub fn bfgs(
    function: impl FnMut(&[f64], &mut [f64]) -> f64,
    start: &[f64],
    control: Control,
) -> Result<Minimum, OptimError> {
    minimise(function, start, control, Dense(None))
}

/// Minimises a smooth function with many parameters. Like [`bfgs`], with memory proportional to the
/// number of parameters (Liu and Nocedal 1989, doi:10.1007/BF01589116).
pub fn lbfgs(
    function: impl FnMut(&[f64], &mut [f64]) -> f64,
    start: &[f64],
    control: Control,
) -> Result<Minimum, OptimError> {
    minimise(function, start, control, Limited(VecDeque::new()))
}

/// A function that returns points and counts its evaluations.
pub(crate) struct Evaluator<F> {
    function: F,
    pub count: usize,
}

impl<F: FnMut(&[f64], &mut [f64]) -> f64> Evaluator<F> {
    /// Checks and evaluates the starting point.
    pub fn new(function: F, start: &[f64]) -> Result<(Self, Point), OptimError> {
        if start.is_empty() {
            return Err(OptimError::Shape("there are no parameters to estimate"));
        }
        let mut evaluator = Self { function, count: 0 };
        let point = evaluator.at(start.to_vec());
        if point.is_finite() {
            Ok((evaluator, point))
        } else {
            Err(OptimError::NonFiniteStart)
        }
    }

    pub fn at(&mut self, x: Vec<f64>) -> Point {
        self.count += 1;
        let mut gradient = vec![0.0; x.len()];
        let value = (self.function)(&x, &mut gradient);
        Point { x, value, gradient }
    }

    /// Takes the full step from a point where the function cannot show progress any more. The
    /// gradient can, and one more step brings the parameters to about full precision.
    pub fn polish(&mut self, point: Point, direction: &[f64]) -> Point {
        let size = |p: &Point| vector::relative_gradient(&p.x, p.value, &p.gradient);
        let next = self.at(vector::shifted(&point.x, 1.0, direction));
        if next.is_finite() && size(&next) < size(&point) {
            next
        } else {
            point
        }
    }

    pub fn finish(&self, point: Point, iterations: usize, reason: Reason) -> Minimum {
        Minimum {
            x: point.x,
            value: point.value,
            iterations,
            evaluations: self.count,
            reason,
        }
    }
}

/// Whether the predicted decrease `-g'p / 2` no longer matters.
pub(crate) fn decrease_is_negligible(point: &Point, slope: f64) -> bool {
    -0.5 * slope <= DECREASE_TOLERANCE * point.value.abs()
        && vector::relative_gradient(&point.x, point.value, &point.gradient) <= GRADIENT_LIMIT
}

/// Whether a failed line search is explained by rounding errors close to the minimum.
pub(crate) fn decrease_is_hidden(point: &Point, slope: f64) -> bool {
    -slope <= HIDDEN_DECREASE * point.value.abs().max(1.0)
        && vector::relative_gradient(&point.x, point.value, &point.gradient) <= GRADIENT_LIMIT
}

fn minimise(
    function: impl FnMut(&[f64], &mut [f64]) -> f64,
    start: &[f64],
    mut control: Control,
    mut inverse: impl InverseHessian,
) -> Result<Minimum, OptimError> {
    let (mut evaluator, mut current) = Evaluator::new(function, start)?;
    for iteration in 1..=control.max_iterations {
        control.report(iteration, current.value)?;
        let gradient = &current.gradient;
        if vector::relative_gradient(&current.x, current.value, gradient) <= GRADIENT_ZERO {
            return Ok(evaluator.finish(current, iteration, Reason::Gradient));
        }
        let direction: Vec<f64> = inverse.apply(gradient).iter().map(|d| -d).collect();
        let slope = vector::dot(gradient, &direction);
        if !inverse.is_empty() && decrease_is_negligible(&current, slope) {
            let last = evaluator.polish(current, &direction);
            return Ok(evaluator.finish(last, iteration, Reason::PredictedDecrease));
        }
        let first_step = if inverse.is_empty() {
            // Without curvature, move by a tenth of the size of the parameters at most.
            let length = 0.1 * vector::norm(&current.x).max(1.0);
            (length / vector::norm(gradient)).min(1.0)
        } else {
            1.0
        };
        let next = if slope < 0.0 {
            let mut evaluate = |x| evaluator.at(x);
            line_search::search(&mut evaluate, &current, &direction, first_step)
        } else {
            None
        };
        if let Some(next) = next {
            let s = vector::difference(&next.x, &current.x);
            let y = vector::difference(&next.gradient, &current.gradient);
            let sy = vector::dot(&s, &y);
            if sy > f64::EPSILON * vector::norm(&s) * vector::norm(&y) {
                inverse.update(s, y, sy);
            }
            current = next;
        } else if decrease_is_hidden(&current, slope) {
            return Ok(evaluator.finish(current, iteration, Reason::Rounding));
        } else if inverse.is_empty() {
            return Err(OptimError::NoDecrease {
                x: current.x,
                value: current.value,
            });
        } else {
            // The approximation may have become useless: start again from the gradient.
            inverse.clear();
        }
    }
    Err(OptimError::IterationLimit {
        x: current.x,
        value: current.value,
    })
}

struct Dense(Option<Matrix>);

impl InverseHessian for Dense {
    fn is_empty(&self) -> bool {
        self.0.is_none()
    }

    fn clear(&mut self) {
        self.0 = None;
    }

    fn apply(&self, gradient: &[f64]) -> Vec<f64> {
        let Some(h) = &self.0 else {
            return gradient.to_vec();
        };
        (0..gradient.len())
            .map(|j| vector::dot(h.column(j), gradient))
            .collect()
    }

    fn update(&mut self, s: Vec<f64>, y: Vec<f64>, sy: f64) {
        let n = s.len();
        let h = self.0.get_or_insert_with(|| {
            let scale = sy / vector::dot(&y, &y);
            Matrix::from_fn(n, n, |i, j| if i == j { scale } else { 0.0 })
        });
        let hy: Vec<f64> = (0..n).map(|j| vector::dot(h.column(j), &y)).collect();
        let factor = (1.0 + vector::dot(&y, &hy) / sy) / sy;
        for j in 0..n {
            for i in 0..=j {
                let value = h[(i, j)] + factor * s[i] * s[j] - (hy[i] * s[j] + s[i] * hy[j]) / sy;
                h[(i, j)] = value;
                h[(j, i)] = value;
            }
        }
    }
}

struct Limited(VecDeque<(Vec<f64>, Vec<f64>, f64)>);

impl InverseHessian for Limited {
    fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    fn clear(&mut self) {
        self.0.clear();
    }

    /// Two-loop recursion.
    fn apply(&self, gradient: &[f64]) -> Vec<f64> {
        let mut q = gradient.to_vec();
        let mut factors = Vec::with_capacity(self.0.len());
        for (s, y, sy) in self.0.iter().rev() {
            let factor = vector::dot(s, &q) / sy;
            q = vector::shifted(&q, -factor, y);
            factors.push(factor);
        }
        if let Some((_, y, sy)) = self.0.back() {
            let scale = sy / vector::dot(y, y);
            q.iter_mut().for_each(|q| *q *= scale);
        }
        for ((s, y, sy), factor) in self.0.iter().zip(factors.iter().rev()) {
            let correction = factor - vector::dot(y, &q) / sy;
            q = vector::shifted(&q, correction, s);
        }
        q
    }

    fn update(&mut self, s: Vec<f64>, y: Vec<f64>, sy: f64) {
        if self.0.len() == MEMORY {
            self.0.pop_front();
        }
        self.0.push_back((s, y, sy));
    }
}
