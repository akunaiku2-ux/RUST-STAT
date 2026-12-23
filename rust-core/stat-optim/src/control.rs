use std::fmt;
use std::ops::ControlFlow;

use stat_linalg::LinalgError;

/// State of a running minimisation, reported once per iteration.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Progress {
    pub iteration: usize,
    /// Lowest function value so far; the residual sum of squares for least squares.
    pub value: f64,
}

/// Limits and hooks of a minimisation.
pub struct Control<'a> {
    pub max_iterations: usize,
    /// Called once per iteration. Returning `Break` cancels the minimisation.
    pub observer: Option<&'a mut dyn FnMut(Progress) -> ControlFlow<()>>,
}

impl Default for Control<'_> {
    fn default() -> Self {
        Self {
            max_iterations: 10_000,
            observer: None,
        }
    }
}

impl Control<'_> {
    pub(crate) fn report(&mut self, iteration: usize, value: f64) -> Result<(), OptimError> {
        match &mut self.observer {
            Some(observer) if observer(Progress { iteration, value }).is_break() => {
                Err(OptimError::Cancelled)
            }
            _ => Ok(()),
        }
    }
}

/// The convergence test that ended a minimisation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    /// The gradient is zero up to rounding.
    Gradient,
    /// The model of the function predicts no further decrease that matters.
    PredictedDecrease,
    /// The next step would not change the parameters.
    Step,
    /// Close to the minimum, rounding errors prevent further progress.
    Rounding,
}

/// A local minimum.
#[derive(Debug, Clone, PartialEq)]
pub struct Minimum {
    pub x: Vec<f64>,
    pub value: f64,
    pub iterations: usize,
    pub evaluations: usize,
    pub reason: Reason,
}

/// Reasons why no minimum can be returned.
#[derive(Debug, Clone, PartialEq)]
pub enum OptimError {
    /// There is nothing to minimise, or the dimensions do not fit together.
    Shape(&'static str),
    /// The function or its derivatives are not finite at this start.
    NonFiniteStart,
    /// The observer asked to stop.
    Cancelled,
    /// The iteration limit was reached first.
    IterationLimit {
        x: Vec<f64>,
        value: f64,
    },
    /// No acceptable step was found, although the gradient is not zero. Usually the derivatives do
    /// not match the function, or the function is not smooth or has no minimum.
    NoDecrease {
        x: Vec<f64>,
        value: f64,
    },
    /// The gradient is zero, but the function decreases in some direction: a saddle or a maximum.
    NotAMinimum {
        x: Vec<f64>,
        value: f64,
    },
    Linalg(LinalgError),
}

impl fmt::Display for OptimError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Shape(message) => write!(f, "{message}"),
            Self::NonFiniteStart => {
                write!(f, "the function is not finite at the starting values")
            }
            Self::Cancelled => write!(f, "cancelled"),
            Self::IterationLimit { value, .. } => {
                write!(
                    f,
                    "no convergence within the iteration limit (value {value})"
                )
            }
            Self::NoDecrease { value, .. } => {
                write!(f, "no acceptable step from the best point (value {value})")
            }
            Self::NotAMinimum { value, .. } => {
                write!(f, "stationary point that is not a minimum (value {value})")
            }
            Self::Linalg(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for OptimError {}

impl From<LinalgError> for OptimError {
    fn from(error: LinalgError) -> Self {
        Self::Linalg(error)
    }
}
