use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum ResampleError {
    /// The caller stopped the computation.
    Cancelled,
    /// Fewer observations, groups or replicates than the method needs.
    TooFew(&'static str),
    /// Inputs that do not fit together or are out of range.
    Invalid(&'static str),
    /// The method is not defined for these values, for example because they do not vary.
    Degenerate(&'static str),
}

impl fmt::Display for ResampleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Cancelled => write!(f, "the computation was cancelled"),
            Self::TooFew(message) | Self::Invalid(message) | Self::Degenerate(message) => {
                write!(f, "{message}")
            }
        }
    }
}

impl std::error::Error for ResampleError {}
