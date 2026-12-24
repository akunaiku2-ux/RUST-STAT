use std::fmt;

use stat_linalg::LinalgError;
use stat_resample::ResampleError;

#[derive(Debug, Clone, PartialEq)]
pub enum ModelError {
    /// The lengths or dimensions of the inputs do not fit together.
    Shape(&'static str),
    /// Weights must be positive and finite. Rows with weight zero have to be left out.
    InvalidWeight {
        row: usize,
    },
    /// There are not more observations than estimated coefficients.
    NoDegreesOfFreedom,
    /// Clusters or periods in this dimension number fewer than two.
    TooFewClusters {
        dimension: usize,
    },
    /// The correction is only defined for one dimension of clusters.
    OneWayOnly,
    /// The bandwidth is not a positive number.
    InvalidBandwidth,
    /// Two observations of the same unit have this time.
    DuplicateTime {
        time: i64,
    },
    /// The hypotheses cannot be tested jointly: they are redundant, or there are more of them than
    /// the covariance matrix supports (for example, more than the number of clusters minus one).
    SingularHypotheses,
    /// Without this cluster the hypothesis cannot be tested at all.
    DecisiveCluster {
        label: usize,
    },
    Linalg(LinalgError),
    Resample(ResampleError),
}

impl fmt::Display for ModelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Shape(message) => write!(f, "{message}"),
            Self::InvalidWeight { row } => {
                write!(f, "the weight in row {row} is not a positive number")
            }
            Self::NoDegreesOfFreedom => {
                write!(f, "there are not more observations than coefficients")
            }
            Self::TooFewClusters { dimension } => {
                write!(
                    f,
                    "dimension {dimension} has fewer than two clusters or periods"
                )
            }
            Self::OneWayOnly => {
                write!(f, "this correction needs exactly one dimension of clusters")
            }
            Self::InvalidBandwidth => write!(f, "the bandwidth is not a positive number"),
            Self::DuplicateTime { time } => {
                write!(f, "a unit is observed more than once at time {time}")
            }
            Self::SingularHypotheses => write!(f, "the hypotheses cannot be tested jointly"),
            Self::DecisiveCluster { label } => {
                write!(
                    f,
                    "the coefficients cannot be estimated without cluster {label}"
                )
            }
            Self::Resample(error) => write!(f, "{error}"),
            Self::Linalg(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for ModelError {}

impl From<LinalgError> for ModelError {
    fn from(error: LinalgError) -> Self {
        Self::Linalg(error)
    }
}

impl From<ResampleError> for ModelError {
    fn from(error: ResampleError) -> Self {
        Self::Resample(error)
    }
}
