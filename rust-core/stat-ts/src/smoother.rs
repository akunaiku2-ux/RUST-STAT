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

/// Weighted sums of the later prediction errors, `r0` and `r1`, and their covariances: `n00` of `r0`,
/// `n01` of `r0` with `r1`, `n11` of `r1`. The second sum exists only while starting values are
/// unknown.
struct Later {
    r0: Vec<f64>,
    r1: Vec<f64>,
    n00: Matrix,
    n01: Matrix,
    n11: Matrix,
}

impl StateSpace {
    /// Smoother for a filter result of this model.
    pub fn smooth(&self, filtered: &Filtered) -> Result<Smoothed, TimeSeriesError> {
        let (n, m) = (filtered.steps.len(), self.states());
        if filtered.predicted_states.columns() != m {
            return Err(TimeSeriesError::Invalid(
                "the filter result belongs to another model",
            ));
        }
        let mut later = Later {
            r0: vec![0.0; m],
            r1: vec![0.0; m],
            n00: Matrix::zeros(m, m),
            n01: Matrix::zeros(m, m),
            n11: Matrix::zeros(m, m),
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
            let finite = &filtered.predicted_covariances[t];
            let factor = &filtered.factors[t];
            let infinite = factor.multiply(&factor.transpose())?;
            let change = finite.multiply_vector(&later.r0)?;
            let start = infinite.multiply_vector(&later.r1)?;
            for j in 0..m {
                states[(t, j)] = filtered.predicted_states[(t, j)] + change[j] + start[j];
            }
            let own = finite.multiply(&later.n00)?.multiply(finite)?;
            let mixed = finite.multiply(&later.n01)?.multiply(&infinite)?;
            let unknown = infinite.multiply(&later.n11)?.multiply(&infinite)?;
            covariances.push(Matrix::from_fn(m, m, |i, j| {
                finite[(i, j)]
                    - 0.5 * (own[(i, j)] + own[(j, i)])
                    - (mixed[(i, j)] + mixed[(j, i)])
                    - 0.5 * (unknown[(i, j)] + unknown[(j, i)])
            }));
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
        self.r0 = back.multiply_vector(&self.r0)?;
        self.r1 = back.multiply_vector(&self.r1)?;
        for matrix in [&mut self.n00, &mut self.n01, &mut self.n11] {
            *matrix = back.multiply(matrix)?.multiply(transition)?;
        }
        Ok(())
    }

    fn add(&mut self, step: &Step) -> Result<(), TimeSeriesError> {
        let Step {
            row,
            innovation: v,
            variance,
            gain,
            infinite,
        } = step;
        let m = row.len();
        // I - gain row / f
        let left = |gain: &[f64], f: f64| {
            Matrix::from_fn(m, m, |i, j| {
                f64::from(u8::from(i == j)) - gain[i] / f * row[j]
            })
        };
        // a' n b, plus a multiple of row' row
        let transform = |a: &Matrix, n: &Matrix, b: &Matrix| a.transpose().multiply(n)?.multiply(b);
        let add_row = |matrix: Matrix, factor: f64| {
            Matrix::from_fn(m, m, |i, j| matrix[(i, j)] + factor * row[i] * row[j])
        };
        let apply = |a: &Matrix, r: &[f64]| -> Vec<f64> {
            (0..m).map(|j| dot(a.column(j), r)).collect()
        };
        let Some((f, gain_infinite)) = infinite else {
            let l = left(gain, *variance);
            self.r0 = (apply(&l, &self.r0).iter().zip(row))
                .map(|(r, z)| r + z * v / variance)
                .collect();
            self.r1 = apply(&l, &self.r1);
            self.n00 = add_row(transform(&l, &self.n00, &l)?, 1.0 / variance);
            self.n01 = transform(&l, &self.n01, &l)?;
            self.n11 = transform(&l, &self.n11, &l)?;
            return Ok(());
        };
        let l = left(gain_infinite, *f);
        let g = Matrix::from_fn(m, m, |i, j| {
            (gain_infinite[i] * variance / f - gain[i]) * row[j] / f
        });
        let (from_r0, from_r1) = (apply(&g, &self.r0), apply(&l, &self.r1));
        self.r1 = (0..m)
            .map(|j| row[j] * v / f + from_r0[j] + from_r1[j])
            .collect();
        self.r0 = apply(&l, &self.r0);
        let mixed = transform(&g, &self.n01, &l)?;
        let from_n00 = transform(&g, &self.n00, &g)?;
        let from_n11 = transform(&l, &self.n11, &l)?;
        self.n11 = add_row(
            Matrix::from_fn(m, m, |i, j| {
                from_n11[(i, j)] + mixed[(i, j)] + mixed[(j, i)] + from_n00[(i, j)]
            }),
            -variance / (f * f),
        );
        let from_n01 = transform(&l, &self.n01, &l)?;
        let from_n00 = transform(&l, &self.n00, &g)?;
        self.n01 = add_row(
            Matrix::from_fn(m, m, |i, j| from_n01[(i, j)] + from_n00[(i, j)]),
            1.0 / f,
        );
        self.n00 = transform(&l, &self.n00, &l)?;
        Ok(())
    }
}
