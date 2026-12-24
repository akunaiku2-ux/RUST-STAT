use stat_linalg::Matrix;

use crate::error::TimeSeriesError;
use crate::state_space::{Filtered, StateSpace, Step, dot};

/// Expected states given all observations.
#[derive(Debug, Clone)]
pub struct Smoothed {
    /// One row per time.
    pub states: Matrix,
    /// Without the infinite part if [`Filtered::undetermined`] is not zero.
    pub covariances: Vec<Matrix>,
}

/// Weighted sum of the later prediction errors, `mean - load * delta` with the unknown starting
/// values `delta`, and its covariance.
struct Later {
    mean: Vec<f64>,
    load: Matrix,
    covariance: Matrix,
}

impl StateSpace {
    /// Smoother for a filter result of this model.
    pub fn smooth(&self, filtered: &Filtered) -> Result<Smoothed, TimeSeriesError> {
        let (n, m) = (filtered.steps.len(), self.states());
        if filtered.predicted_states.columns() != m || !self.transition.covers(n) {
            return Err(TimeSeriesError::Invalid(
                "the filter result belongs to another model",
            ));
        }
        let start = &filtered.start;
        let mut later = Later {
            mean: vec![0.0; m],
            load: Matrix::zeros(m, start.values.len()),
            covariance: Matrix::zeros(m, m),
        };
        let mut states = Matrix::zeros(n, m);
        let mut covariances = Vec::with_capacity(n);
        for t in (0..n).rev() {
            if t + 1 < n {
                later.go_back(self.transition.at(t))?;
            }
            for step in filtered.steps[t].iter().rev() {
                later.add(step)?;
            }
            // Given the starting values, then with their estimate.
            let given = &filtered.given_start[t];
            let change = given.covariance.multiply_vector(&later.mean)?;
            let mean: Vec<f64> = given.mean.iter().zip(change).map(|(a, b)| a + b).collect();
            let explained = given.covariance.multiply(&later.load)?;
            let load = Matrix::from_fn(m, start.values.len(), |i, j| {
                given.load[(i, j)] - explained[(i, j)]
            });
            let known = (given.covariance)
                .multiply(&later.covariance)?
                .multiply(&given.covariance)?;
            let covariance = Matrix::from_fn(m, m, |i, j| {
                given.covariance[(i, j)] - 0.5 * (known[(i, j)] + known[(j, i)])
            });
            let (mean, covariance) = start.complete(&mean, &covariance, &load)?;
            for (j, mean) in mean.iter().enumerate() {
                states[(t, j)] = *mean;
            }
            covariances.push(covariance);
        }
        covariances.reverse();
        Ok(Smoothed {
            states,
            covariances,
        })
    }
}

impl Later {
    /// From the time after a transition to the time before it.
    fn go_back(&mut self, transition: &Matrix) -> Result<(), TimeSeriesError> {
        let back = transition.transpose();
        self.mean = back.multiply_vector(&self.mean)?;
        self.load = back.multiply(&self.load)?;
        self.covariance = back.multiply(&self.covariance)?.multiply(transition)?;
        Ok(())
    }

    fn add(&mut self, step: &Step) -> Result<(), TimeSeriesError> {
        let Step {
            row,
            innovation,
            load,
            variance,
            gain,
        } = step;
        let m = row.len();
        // With `l = I - gain row / f`: `l' x = x - row' (gain' x) / f`.
        let shift = (innovation - dot(gain, &self.mean)) / variance;
        for (mean, z) in self.mean.iter_mut().zip(row) {
            *mean += z * shift;
        }
        for (j, load) in load.iter().enumerate() {
            let column = self.load.column_mut(j);
            let shift = (load - dot(gain, column)) / variance;
            for (entry, z) in column.iter_mut().zip(row) {
                *entry += z * shift;
            }
        }
        let l = Matrix::from_fn(m, m, |i, j| {
            f64::from(u8::from(i == j)) - gain[i] / variance * row[j]
        });
        let moved = l.transpose().multiply(&self.covariance)?.multiply(&l)?;
        self.covariance = Matrix::from_fn(m, m, |i, j| {
            0.5 * (moved[(i, j)] + moved[(j, i)]) + row[i] * row[j] / variance
        });
        Ok(())
    }
}
