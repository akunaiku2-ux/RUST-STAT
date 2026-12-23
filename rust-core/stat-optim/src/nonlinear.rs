use stat_linalg::{Matrix, Svd, triangle};

use crate::control::{Control, OptimError, Reason};
use crate::vector;

/// Relative offset (see [`NonlinearFit::offset`]) at which the search ends.
const OFFSET: f64 = 1e-11;
/// Relative size of a Gauss-Newton step at which the search ends; for models that fit exactly.
const STEP: f64 = 1e-14;
/// Predicted relative decrease of the sum of squares that comparisons cannot resolve.
const UNRESOLVED: f64 = 1e-13;
/// Offset below which Gauss-Newton steps are tried although no step decreases the sum of squares. The
/// noise in that sum is larger if the residuals are small differences of large numbers.
const NEARLY_STATIONARY: f64 = 1e-5;
/// Relative increase of the sum of squares that such a step may cause.
const INCREASE: f64 = 1e-6;
/// Steps without improvement that are tolerated in that range. Convergence can be slow, but not
/// that slow, if the residuals are large.
const STALLED_STEPS: usize = 4;
/// Relative parameter error that is still accepted if rounding stops the search earlier.
const ACCEPTED: f64 = 1e-9;
/// Cosine of the angle between the residuals and the columns of the Jacobian at which a point counts
/// as stationary if no shorter step decreases the sum of squares.
const COSINE: f64 = 1e-6;
/// First trust radius relative to the scaled parameters.
const FIRST_RADIUS: f64 = 1.0;

/// Result of [`nonlinear_least_squares`].
#[derive(Debug, Clone)]
pub struct NonlinearFit {
    pub x: Vec<f64>,
    pub residuals: Vec<f64>,
    pub residual_sum_of_squares: f64,
    /// Number of parameter directions that the data determine. If it is smaller than the number of
    /// parameters, the estimates are not unique and must not be reported as such.
    pub rank: usize,
    /// `(J'J)^-1` at the solution, for full rank.
    pub inverse_cross_product: Option<Matrix>,
    /// Length of the projection of the residuals on the tangent plane, relative to all residuals.
    /// Values far above `1e-6` mean that the parameters are poorly determined, because the search
    /// ended at a flat minimum or the model has as many parameters as observations.
    pub offset: f64,
    pub iterations: usize,
    /// Evaluations of the residuals; the Jacobian is evaluated once per iteration.
    pub evaluations: usize,
    pub reason: Reason,
}

/// Minimises a sum of squared residuals by the Levenberg-Marquardt method with the scaling and trust
/// region of Moré (1978, doi:10.1007/BFb0067700).
///
/// `model(x, residuals, jacobian)` writes the residuals at `x`. If the third argument is given, it
/// also writes their derivatives, one row per observation and one column per parameter. Points with
/// residuals that are not finite are avoided.
///
/// ```
/// use stat_optim::{Control, nonlinear_least_squares};
///
/// // y = exp(-b t), observed without error for b = 0.5.
/// let t = [0.0_f64, 1.0, 2.0, 3.0];
/// let fit = nonlinear_least_squares(
///     |b, residuals, mut jacobian| {
///         for (i, &t) in t.iter().enumerate() {
///             residuals[i] = libm::exp(-b[0] * t) - libm::exp(-0.5 * t);
///             if let Some(j) = &mut jacobian {
///                 j[(i, 0)] = -t * libm::exp(-b[0] * t);
///             }
///         }
///     },
///     t.len(),
///     &[2.0],
///     Control::default(),
/// );
/// assert!((fit.unwrap().x[0] - 0.5).abs() < 1e-14);
/// ```
pub fn nonlinear_least_squares(
    mut model: impl FnMut(&[f64], &mut [f64], Option<&mut Matrix>),
    observations: usize,
    start: &[f64],
    mut control: Control,
) -> Result<NonlinearFit, OptimError> {
    let p = start.len();
    if p == 0 {
        return Err(OptimError::Shape("there are no parameters to estimate"));
    }
    if observations < p {
        return Err(OptimError::Shape(
            "there are fewer observations than parameters",
        ));
    }
    let mut evaluations = 1;
    let mut current = State::at(start.to_vec(), vec![0.0; observations], &mut model);
    if !current.is_finite() {
        return Err(OptimError::NonFiniteStart);
    }
    let mut jacobian = Matrix::zeros(observations, p);
    let mut scratch = vec![0.0; observations];
    let mut scale = vec![0.0_f64; p];
    let mut radius = None;
    let mut nearly_converged: Option<Solution> = None;
    let mut stalled = 0;
    let mut sums_are_noise = false;
    for iteration in 1..=control.max_iterations {
        control.report(iteration, current.sum)?;
        model(&current.x, &mut scratch, Some(&mut jacobian));
        for j in 0..p {
            let norm = vector::norm(jacobian.column(j));
            if !norm.is_finite() {
                return Err(if iteration == 1 {
                    OptimError::NonFiniteStart
                } else {
                    OptimError::NoDecrease {
                        x: current.x,
                        value: current.sum,
                    }
                });
            }
            // The scale never decreases, which keeps the region bounded in every direction.
            scale[j] = scale[j].max(norm);
        }
        let units: Vec<f64> = scale
            .iter()
            .map(|&s| if s > 0.0 { s } else { 1.0 })
            .collect();
        let linear = Linearisation::new(&jacobian, &current.residuals, &units)?;
        let size = vector::norm(&scaled(&current.x, &units));
        let gauss_newton = linear.step(0.0);
        let gauss_newton_length = vector::norm(&gauss_newton);
        let offset = if current.sum > 0.0 {
            vector::norm(&linear.projection) / current.sum.sqrt()
        } else {
            0.0
        };

        let here = |state: &State| Solution {
            state: state.clone(),
            offset,
            rank: linear.rank(),
            inverse: linear.inverse_cross_product(&units),
        };
        let reason = if offset <= OFFSET {
            Some(Reason::PredictedDecrease)
        } else if gauss_newton_length <= STEP * size {
            Some(Reason::Step)
        } else {
            None
        };
        if let Some(reason) = reason {
            return Ok(here(&current).fit(iteration, evaluations, reason));
        }

        if sums_are_noise || offset * offset < UNRESOLVED {
            // Sums of squares are equal up to rounding here, so only the offset can compare points.
            // Further away it cannot: it is 1 everywhere if there are no degrees of freedom.
            let best = match nearly_converged.take() {
                Some(best) if best.offset <= offset => {
                    stalled += 1;
                    best
                }
                _ => {
                    stalled = 0;
                    here(&current)
                }
            };
            let x = linear.move_from(&current.x, &gauss_newton, &units);
            let next = State::at(x, scratch.clone(), &mut model);
            evaluations += 1;
            let is_close = next.is_finite() && next.sum <= current.sum * (1.0 + INCREASE);
            if stalled >= STALLED_STEPS || !is_close {
                return Ok(best.fit(iteration, evaluations, Reason::Rounding));
            }
            nearly_converged = Some(best);
            current = next;
            continue;
        }
        nearly_converged = None;

        let mut region: f64 = match radius {
            Some(radius) => radius,
            None => {
                let first = if size > 0.0 { FIRST_RADIUS * size } else { 1.0 };
                first.min(gauss_newton_length)
            }
        };
        loop {
            let (damping, step) = if gauss_newton_length <= 1.1 * region {
                (0.0, gauss_newton.clone())
            } else {
                linear.damped_step(region)
            };
            let length = vector::norm(&step);
            let x = linear.move_from(&current.x, &step, &units);
            let next = State::at(x, scratch.clone(), &mut model);
            evaluations += 1;

            // Both reductions are relative to the current sum of squares.
            let explained = linear.explained(&step) / current.sum;
            let penalty = damping * length * length / current.sum;
            let predicted = explained + 2.0 * penalty;
            let actual = if next.is_finite() {
                current.decrease_to(&next) / current.sum
            } else {
                f64::NEG_INFINITY
            };
            let ratio = actual / predicted;
            if ratio <= 0.25 {
                let slope = -(explained + penalty);
                let factor = if actual >= 0.0 {
                    0.5
                } else if actual.is_finite() {
                    (0.5 * slope / (slope + 0.5 * actual)).max(0.1)
                } else {
                    0.1
                };
                region = factor * region.min(10.0 * length);
            } else if damping == 0.0 {
                region = 2.0 * length;
            } else if ratio >= 0.75 {
                region = region.max(2.0 * length);
            }
            if ratio >= 1e-4 {
                current = next;
                break;
            }
            if region <= f64::EPSILON * size || region < f64::MIN_POSITIVE {
                if offset <= NEARLY_STATIONARY {
                    sums_are_noise = true;
                    break;
                }
                let is_stationary = gauss_newton_length <= ACCEPTED * size
                    || vector::norm(&linear.gradient()) <= COSINE * current.sum.sqrt();
                return if is_stationary {
                    Ok(here(&current).fit(iteration, evaluations, Reason::Rounding))
                } else {
                    Err(OptimError::NoDecrease {
                        x: current.x,
                        value: current.sum,
                    })
                };
            }
        }
        radius = Some(region);
    }
    Err(OptimError::IterationLimit {
        x: current.x,
        value: current.sum,
    })
}

#[derive(Debug, Clone)]
struct State {
    x: Vec<f64>,
    residuals: Vec<f64>,
    sum: f64,
}

impl State {
    fn at(
        x: Vec<f64>,
        mut residuals: Vec<f64>,
        model: &mut impl FnMut(&[f64], &mut [f64], Option<&mut Matrix>),
    ) -> Self {
        model(&x, &mut residuals, None);
        let sum = vector::dot(&residuals, &residuals);
        Self { x, residuals, sum }
    }

    fn is_finite(&self) -> bool {
        self.sum.is_finite() && vector::all_finite(&self.residuals)
    }

    /// Difference of the sums of squares without cancellation.
    fn decrease_to(&self, next: &Self) -> f64 {
        (self.residuals.iter().zip(&next.residuals))
            .map(|(old, new)| (old - new) * (old + new))
            .sum()
    }
}

struct Solution {
    state: State,
    offset: f64,
    rank: usize,
    inverse: Option<Matrix>,
}

impl Solution {
    fn fit(self, iterations: usize, evaluations: usize, reason: Reason) -> NonlinearFit {
        NonlinearFit {
            x: self.state.x,
            residuals: self.state.residuals,
            residual_sum_of_squares: self.state.sum,
            rank: self.rank,
            inverse_cross_product: self.inverse,
            offset: self.offset,
            iterations,
            evaluations,
            reason,
        }
    }
}

fn scaled(x: &[f64], units: &[f64]) -> Vec<f64> {
    x.iter().zip(units).map(|(x, unit)| x * unit).collect()
}

/// Singular value decomposition `U S V'` of the Jacobian with columns divided by `units`. Steps are
/// expressed in the coordinates `V'`.
struct Linearisation {
    singular_values: Vec<f64>,
    v: Matrix,
    /// `U' residuals`, without the directions that the data do not determine.
    projection: Vec<f64>,
}

impl Linearisation {
    fn new(jacobian: &Matrix, residuals: &[f64], units: &[f64]) -> Result<Self, OptimError> {
        let p = units.len();
        let mut scales = units.to_vec();
        scales.push(1.0);
        let r = triangle(jacobian, residuals, &scales);
        let square = Matrix::from_fn(p, p, |i, j| r[(i, j)]);
        let rhs: Vec<f64> = (0..p).map(|i| r[(i, p)]).collect();
        let svd = Svd::new(&square)?;
        let mut singular_values = svd.singular_values;
        let limit = residuals.len() as f64 * f64::EPSILON * singular_values[0];
        let mut projection = vec![0.0; p];
        for j in 0..p {
            if singular_values[j] > limit {
                projection[j] = vector::dot(svd.u.column(j), &rhs);
            } else {
                singular_values[j] = 0.0;
            }
        }
        Ok(Self {
            singular_values,
            v: svd.v,
            projection,
        })
    }

    fn rank(&self) -> usize {
        self.singular_values.iter().filter(|&&s| s > 0.0).count()
    }

    /// Minimiser of the linearised sum of squares plus `damping` times the squared step length,
    /// with the opposite sign.
    fn step(&self, damping: f64) -> Vec<f64> {
        (self.singular_values.iter().zip(&self.projection))
            .map(|(&s, c)| {
                if s > 0.0 {
                    s * c / (s * s + damping)
                } else {
                    0.0
                }
            })
            .collect()
    }

    /// Half the gradient of the sum of squares.
    fn gradient(&self) -> Vec<f64> {
        (self.singular_values.iter().zip(&self.projection))
            .map(|(s, c)| s * c)
            .collect()
    }

    /// Finds the damping for which the step has the length `radius` within 10%.
    fn damped_step(&self, radius: f64) -> (f64, Vec<f64>) {
        let (mut low, mut high) = (0.0, vector::norm(&self.gradient()) / radius);
        let mut damping = 1e-3 * high;
        let mut step = self.step(damping);
        for _ in 0..100 {
            let length = vector::norm(&step);
            if (length - radius).abs() <= 0.1 * radius {
                break;
            }
            if length > radius {
                low = damping;
            } else {
                high = damping;
            }
            // Newton's method for 1 / length, which is almost linear in the damping.
            let derivative: f64 = (step.iter().zip(&self.singular_values))
                .filter(|(t, _)| **t != 0.0)
                .map(|(t, s)| t * t / (s * s + damping))
                .sum::<f64>()
                / length;
            let next = damping + (length - radius) / radius * length / derivative;
            damping = if next > low && next < high {
                next
            } else {
                (low.max(1e-3 * high) * high).sqrt()
            };
            step = self.step(damping);
        }
        (damping, step)
    }

    fn move_from(&self, x: &[f64], step: &[f64], units: &[f64]) -> Vec<f64> {
        let mut moved = x.to_vec();
        for (j, factor) in step.iter().enumerate() {
            for (i, value) in moved.iter_mut().enumerate() {
                *value -= self.v[(i, j)] * factor / units[i];
            }
        }
        moved
    }

    /// Squared length of the change of the fitted values that a step causes.
    fn explained(&self, step: &[f64]) -> f64 {
        (step.iter().zip(&self.singular_values))
            .map(|(t, s)| (t * s) * (t * s))
            .sum()
    }

    fn inverse_cross_product(&self, units: &[f64]) -> Option<Matrix> {
        let p = units.len();
        (self.rank() == p).then(|| {
            Matrix::from_fn(p, p, |i, j| {
                let sum: f64 = (0..p)
                    .map(|k| {
                        (self.v[(i, k)] / self.singular_values[k])
                            * (self.v[(j, k)] / self.singular_values[k])
                    })
                    .sum();
                sum / units[i] / units[j]
            })
        })
    }
}
