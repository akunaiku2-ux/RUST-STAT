use stat_linalg::{Matrix, eigenvalues, least_squares};

use crate::error::TimeSeriesError;
use crate::state_space::{StateSpace, Varying};

/// What is known about the states before the first observation: `mean + diffuse * delta + e`, where
/// `e` has the given covariance and nothing at all is known about `delta`.
#[derive(Debug, Clone, PartialEq)]
pub struct Initial {
    pub mean: Vec<f64>,
    pub covariance: Matrix,
    /// One row per state and one column per unknown quantity; the columns must be independent.
    pub diffuse: Matrix,
}

impl Initial {
    pub fn known(mean: Vec<f64>, covariance: Matrix) -> Self {
        let states = mean.len();
        Self {
            mean,
            covariance,
            diffuse: Matrix::zeros(states, 0),
        }
    }

    /// Nothing is known.
    pub fn diffuse(states: usize) -> Self {
        Self {
            mean: vec![0.0; states],
            covariance: Matrix::zeros(states, states),
            diffuse: Matrix::identity(states),
        }
    }

    /// The stationary distribution of the states.
    pub fn stationary(model: &StateSpace) -> Result<Self, TimeSeriesError> {
        Self::partly_stationary(model, &vec![true; model.states()])
    }

    /// The marked states follow their stationary distribution, nothing is known about the others.
    /// The marked states must not depend on the others.
    pub fn partly_stationary(
        model: &StateSpace,
        stationary: &[bool],
    ) -> Result<Self, TimeSeriesError> {
        let m = model.states();
        let (
            Varying::Constant(transition),
            Varying::Constant(intercept),
            Varying::Constant(covariance),
        ) = (
            &model.transition,
            &model.state_intercept,
            &model.state_covariance,
        )
        else {
            return Err(TimeSeriesError::Invalid(
                "a stationary start needs constant transitions",
            ));
        };
        if stationary.len() != m {
            return Err(TimeSeriesError::Invalid("there is not one mark per state"));
        }
        let (inside, outside): (Vec<usize>, Vec<usize>) = (0..m).partition(|&j| stationary[j]);
        if (inside.iter()).any(|&i| outside.iter().any(|&j| transition[(i, j)] != 0.0)) {
            return Err(TimeSeriesError::Invalid(
                "a stationary state depends on one that is not stationary",
            ));
        }
        let k = inside.len();
        let block = |matrix: &Matrix| Matrix::from_fn(k, k, |i, j| matrix[(inside[i], inside[j])]);
        let constant: Vec<f64> = inside.iter().map(|&j| intercept[j]).collect();
        let (own_mean, own_covariance) =
            stationary_moments(&block(transition), &constant, &block(covariance))?;
        let mut mean = vec![0.0; m];
        let mut full = Matrix::zeros(m, m);
        for (i, &row) in inside.iter().enumerate() {
            mean[row] = own_mean[i];
            for (j, &column) in inside.iter().enumerate() {
                full[(row, column)] = own_covariance[(i, j)];
            }
        }
        Ok(Self {
            mean,
            covariance: full,
            diffuse: Matrix::from_fn(m, outside.len(), |i, j| {
                f64::from(u8::from(i == outside[j]))
            }),
        })
    }
}

/// Solves `mean = c + T mean` and `P = T P T' + V`.
fn stationary_moments(
    transition: &Matrix,
    intercept: &[f64],
    covariance: &Matrix,
) -> Result<(Vec<f64>, Matrix), TimeSeriesError> {
    let k = intercept.len();
    if k == 0 {
        return Ok((Vec::new(), Matrix::zeros(0, 0)));
    }
    if eigenvalues(transition)?[0].modulus() >= 1.0 {
        return Err(TimeSeriesError::NotStationary);
    }
    let system = Matrix::from_fn(k, k, |i, j| {
        f64::from(u8::from(i == j)) - transition[(i, j)]
    });
    let solution = least_squares(&system, intercept)?;
    if solution.rank < k {
        return Err(TimeSeriesError::NotStationary);
    }
    // The sum of T^i V T'^i, with twice as many terms in every step.
    let mut total = covariance.clone();
    let mut power = transition.clone();
    for _ in 0..64 {
        let step = power.multiply(&total)?.multiply(&power.transpose())?;
        let next = Matrix::from_fn(k, k, |i, j| {
            total[(i, j)] + 0.5 * (step[(i, j)] + step[(j, i)])
        });
        let done = step.frobenius_norm() <= 1e-17 * next.frobenius_norm();
        total = next;
        if done {
            return Ok((solution.coefficients, total));
        }
        power = power.multiply(&power)?;
    }
    Err(TimeSeriesError::NotStationary)
}
