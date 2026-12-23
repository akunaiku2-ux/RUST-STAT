use std::fmt;

/// Reasons why a computation cannot return a trustworthy result.
#[derive(Debug, Clone, PartialEq)]
pub enum LinalgError {
    /// The dimensions of the operands do not fit together.
    Shape(String),
    /// The input contains NaN or an infinite value.
    NonFinite { row: usize, column: usize },
    /// A pivot of a Cholesky factorisation is not positive beyond rounding error.
    NotPositiveDefinite { index: usize },
    /// The matrix is not symmetric.
    NotSymmetric { row: usize, column: usize },
    /// An iteration did not converge within its limit.
    NoConvergence(&'static str),
}

impl fmt::Display for LinalgError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Shape(message) => write!(f, "incompatible dimensions: {message}"),
            Self::NonFinite { row, column } => {
                write!(f, "value at row {row}, column {column} is not finite")
            }
            Self::NotPositiveDefinite { index } => {
                write!(f, "matrix is not positive definite at index {index}")
            }
            Self::NotSymmetric { row, column } => {
                write!(f, "matrix is not symmetric at row {row}, column {column}")
            }
            Self::NoConvergence(algorithm) => write!(f, "{algorithm} did not converge"),
        }
    }
}

impl std::error::Error for LinalgError {}
