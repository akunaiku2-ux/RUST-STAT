//! Time series for the statistics engine.
//!
//! - [`LagPolynomial`]: differences, autoregressive and moving average polynomials
//! - [`autocorrelation`], [`partial_autocorrelation`], [`cross_correlation`], [`ljung_box`]
//! - [`StateSpace`]: Kalman filter and smoother with an exact treatment of unknown starting values
//!   and with missing observations
//!
//! Formulas and sources: `docs/literature/time-series.md`.

// The algorithms address several rows and columns through the same index, as in the literature.
#![allow(clippy::needless_range_loop)]

mod correlation;
mod error;
mod initial;
mod lag;
mod smoother;
mod start;
mod state_space;

pub use correlation::{
    Autocorrelation, PartialMethod, Portmanteau, autocorrelation, cross_correlation, ljung_box,
    partial_autocorrelation,
};
pub use error::TimeSeriesError;
pub use initial::Initial;
pub use lag::LagPolynomial;
pub use smoother::Smoothed;
pub use state_space::{Filtered, StateSpace, Varying};
