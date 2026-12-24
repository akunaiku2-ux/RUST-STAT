//! Linear models for the statistics engine.
//!
//! - [`Formula`], [`Design`]: model formulas, contrasts, splines, missing values and weights
//! - [`LinearModel`]: ordinary, weighted and generalised least squares
//! - [`Sandwich`]: covariances that are robust to heteroskedasticity, clustering, autocorrelation and
//!   cross-sectional dependence, and small-sample degrees of freedom
//! - [`PolynomialFit`]: polynomials of high degree without loss of digits
//! - [`wald`]: joint tests of linear hypotheses
//! - [`WildCluster`]: wild cluster bootstrap for few clusters
//!
//! Formulas and sources: `docs/literature/linear-model.md` and `docs/literature/design.md`.

// The algorithms address several rows and columns through the same index, as in the literature.
#![allow(clippy::needless_range_loop)]

mod basis;
mod contrast;
mod design;
mod design_error;
mod error;
mod formula;
mod hac;
mod linear;
mod polynomial;
mod sandwich;
mod wald;
mod wild;

pub use contrast::Contrast;
pub use design::{Data, Design, DesignBuilder, DesignColumn, DesignTerm, WeightKind};
pub use design_error::DesignError;
pub use error::ModelError;
pub use formula::{Factor, Formula};
pub use hac::{Hac, Kernel};
pub use linear::LinearModel;
pub use polynomial::PolynomialFit;
pub use sandwich::{ClusterCorrection, HcCorrection, RobustCovariance, Sandwich};
pub use wald::{Wald, wald};
pub use wild::{WildCluster, WildScores, WildTest};
