use std::fmt;

use stat_linalg::LinalgError;

#[derive(Debug, Clone, PartialEq)]
pub enum TimeSeriesError {
    /// Dimensions that do not fit together, or values out of range.
    Invalid(&'static str),
    TooShort(&'static str),
    MissingValue {
        time: usize,
    },
    /// The series does not vary.
    Constant,
    /// The process has no stationary distribution.
    NotStationary,
    /// The model says that this observation follows exactly from earlier ones, but it does not.
    Contradiction {
        time: usize,
        series: usize,
    },
    Linalg(LinalgError),
}

impl fmt::Display for TimeSeriesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(message) | Self::TooShort(message) => write!(f, "{message}"),
            Self::MissingValue { time } => write!(f, "the value at position {time} is missing"),
            Self::Constant => write!(f, "the series does not vary"),
            Self::NotStationary => write!(f, "the process is not stationary"),
            Self::Contradiction { time, series } => write!(
                f,
                "the observation of series {series} at position {time} is impossible under the model"
            ),
            Self::Linalg(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for TimeSeriesError {}

impl From<LinalgError> for TimeSeriesError {
    fn from(error: LinalgError) -> Self {
        Self::Linalg(error)
    }
}
