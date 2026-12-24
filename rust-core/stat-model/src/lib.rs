//! Linear models for the statistics engine.
//!
//! - [`LinearModel`]: ordinary, weighted and generalised least squares
//! - [`Sandwich`]: covariances that are robust to heteroskedasticity, clustering, autocorrelation and
//!   cross-sectional dependence, and small-sample degrees of freedom
//! - [`PolynomialFit`]: polynomials of high degree without loss of digits
//! - [`wald`]: joint tests of linear hypotheses
//! - [`WildCluster`]: wild cluster bootstrap for few clusters
//!
//! Formulas and sources: `docs/literature/linear-model.md`.

// The algorithms address several rows and columns through the same index, as in the literature.
#![allow(clippy::needless_range_loop)]

mod error;
mod hac;
mod linear;
mod polynomial;
mod sandwich;
mod wald;
mod wild;

pub use error::ModelError;
pub use hac::{Hac, Kernel};
pub use linear::LinearModel;
pub use polynomial::PolynomialFit;
pub use sandwich::{ClusterCorrection, HcCorrection, RobustCovariance, Sandwich};
pub use wald::{Wald, wald};
pub use wild::{WildCluster, WildScores, WildTest};
