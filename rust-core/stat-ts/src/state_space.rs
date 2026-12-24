use stat_linalg::Matrix;

use crate::error::TimeSeriesError;
use crate::initial::Initial;
use crate::start::{Estimate, Role, Start};

/// Below this share of its terms the variance of a prediction error counts as zero.
const NO_VARIANCE: f64 = 1e-13;
/// Largest relative deviation of an observation that the model determines exactly.
const DEVIATION: f64 = 1e-6;

/// A quantity that is the same at all times or has one value per observation time.
#[derive(Debug, Clone, PartialEq)]
pub enum Varying<T> {
    Constant(T),
    ByTime(Vec<T>),
}

impl<T> Varying<T> {
    pub fn at(&self, time: usize) -> &T {
        match self {
            Self::Constant(value) => value,
            Self::ByTime(values) => &values[time],
        }
    }

    fn all(&self) -> &[T] {
        match self {
            Self::Constant(value) => std::slice::from_ref(value),
            Self::ByTime(values) => values,
        }
    }

    pub(crate) fn covers(&self, times: usize) -> bool {
        match self {
            Self::Constant(_) => true,
            Self::ByTime(values) => values.len() == times,
        }
    }
}

/// Linear Gaussian state space model.
///
/// ```text
/// y_t     = observation_intercept + design * a_t + e_t,      Var e_t = observation_covariance
/// a_{t+1} = state_intercept + transition * a_t + u_t,        Var u_t = state_covariance
/// ```
///
/// ```
/// use stat_linalg::Matrix;
/// use stat_ts::{Initial, StateSpace};
///
/// // A level that changes, observed with error. The last value is missing, so it is predicted.
/// let one = Matrix::identity(1);
/// let model = StateSpace::new(one.clone(), one.clone(), one.clone(), one).unwrap();
/// let y = Matrix::from_columns(4, 1, vec![1.0, 2.0, 1.5, f64::NAN]).unwrap();
/// let filtered = model.filter(&y, &Initial::diffuse(1)).unwrap();
/// assert_eq!(filtered.predicted_states[(1, 0)], 1.0);
/// let smoothed = model.smooth(&filtered).unwrap();
/// assert!((smoothed.states[(3, 0)] - smoothed.states[(2, 0)]).abs() < 1e-14);
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct StateSpace {
    /// One row per series, one column per state.
    pub design: Varying<Matrix>,
    pub observation_covariance: Varying<Matrix>,
    pub observation_intercept: Varying<Vec<f64>>,
    pub transition: Varying<Matrix>,
    pub state_covariance: Varying<Matrix>,
    pub state_intercept: Varying<Vec<f64>>,
}

/// Result of [`StateSpace::filter`].
#[derive(Debug, Clone)]
pub struct Filtered {
    /// Diffuse log-likelihood if some starting values are unknown. It may be compared only between
    /// models with the same unknown starting values.
    pub log_likelihood: f64,
    /// Observations that contribute to the likelihood.
    pub observations: usize,
    /// Those of them that were used up to determine the starting values.
    pub used_for_start: usize,
    /// Observations that follow exactly from earlier ones and were skipped.
    pub redundant: usize,
    /// Unknown starting values that the data do not determine. The states that depend on them are
    /// arbitrary, and their variance is infinite.
    pub undetermined: usize,
    /// Row `t` holds the expected states at time `t` given the observations before `t`. There is one
    /// row more than observation times.
    pub predicted_states: Matrix,
    /// Their covariances, without the infinite part that comes from unknown starting values.
    pub predicted_covariances: Vec<Matrix>,
    /// Number of unknown starting values at each time before the observation. The covariances are
    /// complete where it is zero.
    pub unknown: Vec<usize>,
    /// Expected states given the observations up to and including `t`.
    pub filtered_states: Matrix,
    pub filtered_covariances: Vec<Matrix>,
    /// Observations minus their predictions, `NaN` for missing ones.
    pub innovations: Matrix,
    /// Covariances of the predictions errors of all series, whether observed or not, without the
    /// infinite part.
    pub innovation_covariances: Vec<Matrix>,
    /// The predictions as functions of the unknown starting values.
    pub(crate) given_start: Vec<Given>,
    /// Final estimate of the starting values.
    pub(crate) start: Estimate,
    pub(crate) steps: Vec<Vec<Step>>,
}

/// Mean `mean + load * delta` and covariance of the states if the starting values `delta` were known.
#[derive(Debug, Clone)]
pub(crate) struct Given {
    pub mean: Vec<f64>,
    pub covariance: Matrix,
    pub load: Matrix,
}

/// Quantities that the smoother needs from the update with a single observation, whose prediction
/// error is `innovation - load * delta`.
#[derive(Debug, Clone)]
pub(crate) struct Step {
    pub row: Vec<f64>,
    pub innovation: f64,
    pub load: Vec<f64>,
    pub variance: f64,
    pub gain: Vec<f64>,
}

impl StateSpace {
    /// A model that does not change with time, without intercepts.
    pub fn new(
        design: Matrix,
        observation_covariance: Matrix,
        transition: Matrix,
        state_covariance: Matrix,
    ) -> Result<Self, TimeSeriesError> {
        let (p, m) = (design.rows(), design.columns());
        let model = Self {
            design: Varying::Constant(design),
            observation_covariance: Varying::Constant(observation_covariance),
            observation_intercept: Varying::Constant(vec![0.0; p]),
            transition: Varying::Constant(transition),
            state_covariance: Varying::Constant(state_covariance),
            state_intercept: Varying::Constant(vec![0.0; m]),
        };
        model.check()?;
        Ok(model)
    }

    /// ARMA process `phi(L) y_t = theta(L) e_t` in the form of Harvey, with
    /// `phi = 1 - ar_1 L - ...` and `theta = 1 + ma_1 L + ...`. The first state is the process.
    pub fn arma(ar: &[f64], ma: &[f64], variance: f64) -> Result<Self, TimeSeriesError> {
        let m = ar.len().max(ma.len() + 1);
        let effect = |i: usize| match i {
            0 => 1.0,
            _ => ma.get(i - 1).copied().unwrap_or(0.0),
        };
        Self::new(
            Matrix::from_fn(1, m, |_, j| f64::from(u8::from(j == 0))),
            Matrix::zeros(1, 1),
            Matrix::from_fn(m, m, |i, j| {
                if j == 0 {
                    ar.get(i).copied().unwrap_or(0.0)
                } else {
                    f64::from(u8::from(j == i + 1))
                }
            }),
            Matrix::from_fn(m, m, |i, j| variance * effect(i) * effect(j)),
        )
    }

    pub fn states(&self) -> usize {
        self.design.all().first().map_or(0, Matrix::columns)
    }

    pub fn series(&self) -> usize {
        self.design.all().first().map_or(0, Matrix::rows)
    }

    /// Dimensions, missing values and variances.
    fn check(&self) -> Result<(), TimeSeriesError> {
        let (p, m) = (self.series(), self.states());
        if p == 0 || m == 0 {
            return Err(TimeSeriesError::Invalid(
                "the model needs at least one series and one state",
            ));
        }
        let shape = |matrices: &Varying<Matrix>, rows: usize, columns: usize| {
            (matrices.all().iter()).all(|a| a.rows() == rows && a.columns() == columns)
        };
        let length = |vectors: &Varying<Vec<f64>>, count: usize| {
            vectors.all().iter().all(|v| v.len() == count)
        };
        if !(shape(&self.design, p, m)
            && shape(&self.observation_covariance, p, p)
            && length(&self.observation_intercept, p)
            && shape(&self.transition, m, m)
            && shape(&self.state_covariance, m, m)
            && length(&self.state_intercept, m))
        {
            return Err(TimeSeriesError::Invalid(
                "the dimensions of the model matrices do not fit together",
            ));
        }
        let matrices = [
            &self.design,
            &self.observation_covariance,
            &self.transition,
            &self.state_covariance,
        ];
        let vectors = [&self.observation_intercept, &self.state_intercept];
        let complete = (matrices.iter().flat_map(|v| v.all())).all(is_finite)
            && (vectors.iter().flat_map(|v| v.all())).all(|v| v.iter().all(|x| x.is_finite()));
        if !complete {
            return Err(TimeSeriesError::Invalid(
                "the model has a missing parameter",
            ));
        }
        let covariances = [&self.observation_covariance, &self.state_covariance];
        if !(covariances.iter().flat_map(|v| v.all())).all(is_covariance) {
            return Err(TimeSeriesError::Invalid(
                "a covariance matrix is not symmetric or has a negative variance",
            ));
        }
        Ok(())
    }

    /// Kalman filter. `observations` has one row per time and one column per series; missing ones are
    /// `NaN`. Rows of missing values at the end give forecasts.
    pub fn filter(
        &self,
        observations: &Matrix,
        initial: &Initial,
    ) -> Result<Filtered, TimeSeriesError> {
        self.check()?;
        let (n, p, m) = (observations.rows(), self.series(), self.states());
        if observations.columns() != p {
            return Err(TimeSeriesError::Invalid(
                "the observations do not have one column per series",
            ));
        }
        if !(self.design.covers(n)
            && self.observation_covariance.covers(n)
            && self.observation_intercept.covers(n)
            && self.transition.covers(n)
            && self.state_covariance.covers(n)
            && self.state_intercept.covers(n))
        {
            return Err(TimeSeriesError::Invalid(
                "a model matrix does not have one value per observation time",
            ));
        }
        if (0..p).any(|j| observations.column(j).iter().any(|y| y.is_infinite())) {
            return Err(TimeSeriesError::Invalid("an observation is infinite"));
        }
        let mut state = State::new(initial, m)?;
        let mut result = Filtered {
            log_likelihood: 0.0,
            observations: 0,
            used_for_start: 0,
            redundant: 0,
            undetermined: 0,
            predicted_states: Matrix::zeros(n + 1, m),
            predicted_covariances: Vec::with_capacity(n + 1),
            unknown: Vec::with_capacity(n + 1),
            filtered_states: Matrix::zeros(n, m),
            filtered_covariances: Vec::with_capacity(n),
            innovations: Matrix::zeros(n, p),
            innovation_covariances: Vec::with_capacity(n),
            given_start: Vec::with_capacity(n),
            start: state.start.estimate(),
            steps: Vec::with_capacity(n),
        };
        for t in 0..n {
            result.record(t, &state)?;
            result.given_start.push(state.given.clone());
            let design = self.design.at(t);
            let noise = self.observation_covariance.at(t);
            let intercept = self.observation_intercept.at(t);
            let spread = design
                .multiply(&result.predicted_covariances[t])?
                .multiply(&design.transpose())?;
            result
                .innovation_covariances
                .push(Matrix::from_fn(p, p, |i, j| {
                    0.5 * (spread[(i, j)] + spread[(j, i)]) + noise[(i, j)]
                }));
            let mean: Vec<f64> = (0..m).map(|j| result.predicted_states[(t, j)]).collect();
            let fitted = design.multiply_vector(&mean)?;
            for j in 0..p {
                result.innovations[(t, j)] = observations[(t, j)] - intercept[j] - fitted[j];
            }

            let present: Vec<usize> = (0..p).filter(|&j| !observations[(t, j)].is_nan()).collect();
            let mut values: Vec<f64> = (present.iter())
                .map(|&j| observations[(t, j)] - intercept[j])
                .collect();
            let mut rows: Vec<Vec<f64>> = (present.iter())
                .map(|&j| (0..m).map(|k| design[(j, k)]).collect())
                .collect();
            let variances = decorrelate(noise, &present, &mut values, &mut rows)?;
            let mut steps = Vec::with_capacity(present.len());
            for (i, row) in rows.into_iter().enumerate() {
                match state.observe(values[i], row, variances[i]) {
                    Update::Used { step, new } => {
                        result.observations += 1;
                        result.used_for_start += usize::from(new);
                        steps.extend(step);
                    }
                    Update::Redundant => result.redundant += 1,
                    Update::Impossible => {
                        return Err(TimeSeriesError::Contradiction {
                            time: t,
                            series: present[i],
                        });
                    }
                }
            }
            result.steps.push(steps);
            let (mean, covariance) = state.complete()?;
            for (j, mean) in mean.iter().enumerate() {
                result.filtered_states[(t, j)] = *mean;
            }
            result.filtered_covariances.push(covariance);
            state.advance(
                self.transition.at(t),
                self.state_intercept.at(t),
                self.state_covariance.at(t),
            )?;
        }
        result.record(n, &state)?;
        result.undetermined = state.start.unknown();
        result.start = state.start.estimate();
        result.log_likelihood = state.start.log_likelihood();
        Ok(result)
    }
}

impl Filtered {
    fn record(&mut self, time: usize, state: &State) -> Result<(), TimeSeriesError> {
        let (mean, covariance) = state.complete()?;
        for (j, mean) in mean.iter().enumerate() {
            self.predicted_states[(time, j)] = *mean;
        }
        self.predicted_covariances.push(covariance);
        self.unknown.push(state.start.unknown());
        Ok(())
    }
}

impl Estimate {
    /// Mean and covariance with the estimated starting values and the error of the estimate.
    pub fn complete(
        &self,
        mean: &[f64],
        covariance: &Matrix,
        load: &Matrix,
    ) -> Result<(Vec<f64>, Matrix), TimeSeriesError> {
        if self.root.columns() == 0 && self.values.iter().all(|v| *v == 0.0) {
            return Ok((mean.to_vec(), covariance.clone()));
        }
        let shift = load.multiply_vector(&self.values)?;
        let mean = mean.iter().zip(shift).map(|(a, b)| a + b).collect();
        let (m, k) = (covariance.rows(), self.root.columns());
        let error = if k == 0 {
            Matrix::zeros(m, 0)
        } else {
            load.multiply(&self.root)?
        };
        let covariance = Matrix::from_fn(m, m, |i, j| {
            covariance[(i, j)] + (0..k).map(|l| error[(i, l)] * error[(j, l)]).sum::<f64>()
        });
        Ok((mean, covariance))
    }
}

/// Distribution of the states while the filter runs.
struct State {
    given: Given,
    start: Start,
    /// Largest variance of every state so far; tells rounding errors from small variances.
    largest: Vec<f64>,
    /// The same for the lengths of the rows of the load.
    largest_load: Vec<f64>,
}

enum Update {
    /// Without a step if the observation speaks only about the starting values.
    Used {
        step: Option<Step>,
        new: bool,
    },
    Redundant,
    Impossible,
}

impl State {
    fn new(initial: &Initial, m: usize) -> Result<Self, TimeSeriesError> {
        let covariance = &initial.covariance;
        if initial.mean.len() != m
            || covariance.rows() != m
            || covariance.columns() != m
            || initial.diffuse.rows() != m
            || initial.diffuse.columns() > m
        {
            return Err(TimeSeriesError::Invalid(
                "the starting values do not have one entry per state",
            ));
        }
        if !(initial.mean.iter().all(|v| v.is_finite())
            && is_finite(covariance)
            && is_finite(&initial.diffuse)
            && is_covariance(covariance))
        {
            return Err(TimeSeriesError::Invalid(
                "the starting values are missing or have an invalid covariance",
            ));
        }
        let mut state = Self {
            given: Given {
                mean: initial.mean.clone(),
                covariance: covariance.clone(),
                load: initial.diffuse.clone(),
            },
            start: Start::new(&initial.diffuse),
            largest: vec![0.0; m],
            largest_load: vec![0.0; m],
        };
        state.remember();
        Ok(state)
    }

    fn complete(&self) -> Result<(Vec<f64>, Matrix), TimeSeriesError> {
        let Given {
            mean,
            covariance,
            load,
        } = &self.given;
        self.start.estimate().complete(mean, covariance, load)
    }

    /// Updates with one observation `value = row * states + error`.
    fn observe(&mut self, value: f64, row: Vec<f64>, noise: f64) -> Update {
        let m = row.len();
        let Given {
            mean,
            covariance,
            load: effects,
        } = &self.given;
        let innovation = value - dot(&row, mean);
        let load: Vec<f64> = (0..effects.columns())
            .map(|j| dot(effects.column(j), &row))
            .collect();
        let gain: Vec<f64> = (0..m).map(|j| dot(covariance.column(j), &row)).collect();
        let variance = dot(&row, &gain) + noise;
        let size: f64 = (0..m).map(|j| row[j].abs() * self.largest[j].sqrt()).sum();
        let certain = variance <= NO_VARIANCE * (noise + size * size);
        let role = self.start.add(
            innovation,
            &load,
            (!certain).then_some(variance),
            &row,
            &self.largest_load,
        );
        let new = match role {
            Role::New => true,
            Role::Known => false,
            Role::None => {
                let offset = self.start.offset();
                let terms: f64 = (0..m)
                    .map(|i| {
                        let shift: f64 = (offset.iter().enumerate())
                            .map(|(j, d)| effects[(i, j)] * d)
                            .sum();
                        row[i].abs() * (mean[i].abs() + shift.abs())
                    })
                    .sum();
                let rest = innovation - dot(&load, offset);
                return if rest.abs() <= DEVIATION * (value.abs() + terms) {
                    Update::Redundant
                } else {
                    Update::Impossible
                };
            }
        };
        if certain {
            return Update::Used { step: None, new };
        }
        let step = Step {
            row,
            innovation,
            load,
            variance,
            gain,
        };
        self.update(&step, noise);
        Update::Used {
            step: Some(step),
            new,
        }
    }

    /// `P = (I - gain row / f) P (I - gain row / f)' + noise gain gain' / f^2`, which cannot make a
    /// variance negative.
    fn update(&mut self, step: &Step, noise: f64) {
        let Step {
            row,
            innovation,
            load,
            variance: f,
            gain,
        } = step;
        let m = row.len();
        for (mean, gain) in self.given.mean.iter_mut().zip(gain) {
            *mean += gain * innovation / f;
        }
        for (j, load) in load.iter().enumerate() {
            for (effect, gain) in self.given.load.column_mut(j).iter_mut().zip(gain) {
                *effect -= gain * load / f;
            }
        }
        // Left factor first, then the right one.
        let mut half = self.given.covariance.clone();
        for j in 0..m {
            for i in 0..m {
                half[(i, j)] -= gain[i] / f * gain[j];
            }
        }
        let along: Vec<f64> = (0..m)
            .map(|i| (0..m).map(|j| half[(i, j)] * row[j]).sum())
            .collect();
        for j in 0..m {
            for i in 0..m {
                half[(i, j)] += (noise * gain[i] / f - along[i]) * gain[j] / f;
            }
        }
        self.given.covariance = Matrix::from_fn(m, m, |i, j| 0.5 * (half[(i, j)] + half[(j, i)]));
        self.remember();
    }

    fn advance(
        &mut self,
        transition: &Matrix,
        intercept: &[f64],
        covariance: &Matrix,
    ) -> Result<(), TimeSeriesError> {
        let m = intercept.len();
        let given = &mut self.given;
        given.mean = transition.multiply_vector(&given.mean)?;
        for (mean, intercept) in given.mean.iter_mut().zip(intercept) {
            *mean += intercept;
        }
        let moved = transition
            .multiply(&given.covariance)?
            .multiply(&transition.transpose())?;
        given.covariance = Matrix::from_fn(m, m, |i, j| {
            0.5 * (moved[(i, j)] + moved[(j, i)]) + covariance[(i, j)]
        });
        given.load = transition.multiply(&given.load)?;
        self.start.advance(transition)?;
        self.remember();
        Ok(())
    }

    fn remember(&mut self) {
        let Given {
            covariance, load, ..
        } = &self.given;
        for i in 0..self.largest.len() {
            self.largest[i] = self.largest[i].max(covariance[(i, i)]);
            let square: f64 = (0..load.columns())
                .map(|j| load[(i, j)] * load[(i, j)])
                .sum();
            self.largest_load[i] = self.largest_load[i].max(square.sqrt());
        }
    }
}

/// Transforms the present observations to independent errors with `H = L D L'` and returns `D`.
fn decorrelate(
    covariance: &Matrix,
    present: &[usize],
    values: &mut [f64],
    rows: &mut [Vec<f64>],
) -> Result<Vec<f64>, TimeSeriesError> {
    let k = present.len();
    let mut rest = Matrix::from_fn(k, k, |i, j| covariance[(present[i], present[j])]);
    let mut variances = vec![0.0; k];
    for j in 0..k {
        let own = covariance[(present[j], present[j])];
        let pivot = rest[(j, j)];
        if pivot <= NO_VARIANCE * own {
            // An error that follows from the others. The rest of its column must vanish as well.
            let bad = (j + 1..k).any(|i| {
                let other = covariance[(present[i], present[i])];
                rest[(i, j)].abs() > 1e-6 * (own * other).sqrt()
            });
            if bad || pivot < -1e-10 * own {
                return Err(TimeSeriesError::Invalid(
                    "the observation covariance is not positive semidefinite",
                ));
            }
            continue;
        }
        variances[j] = pivot;
        let (head, tail) = rows.split_at_mut(j + 1);
        for i in j + 1..k {
            let factor = rest[(i, j)] / pivot;
            values[i] -= factor * values[j];
            for (value, other) in tail[i - j - 1].iter_mut().zip(&head[j]) {
                *value -= factor * other;
            }
            for l in j + 1..k {
                let change = factor * rest[(j, l)];
                rest[(i, l)] -= change;
            }
        }
    }
    Ok(variances)
}

fn is_finite(matrix: &Matrix) -> bool {
    (0..matrix.columns()).all(|j| matrix.column(j).iter().all(|v| v.is_finite()))
}

fn is_covariance(matrix: &Matrix) -> bool {
    (0..matrix.rows()).all(|i| {
        matrix[(i, i)] >= 0.0
            && (0..i).all(|j| {
                let size = (matrix[(i, i)] * matrix[(j, j)]).sqrt();
                (matrix[(i, j)] - matrix[(j, i)]).abs() <= 1e-10 * size
                    && matrix[(i, j)].abs() <= (1.0 + 1e-10) * size
            })
    })
}

pub(crate) fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}
