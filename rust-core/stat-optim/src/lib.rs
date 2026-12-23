//! Optimisation for the statistics engine.
//!
//! - [`bfgs`] and [`lbfgs`]: smooth functions with a gradient; `lbfgs` for many parameters
//! - [`newton`]: smooth functions with a Hessian
//! - [`nelder_mead`]: functions without derivatives, few parameters
//! - [`nonlinear_least_squares`]: sums of squares (Levenberg-Marquardt)
//! - [`derivative`]: numerical gradients, Jacobians and Hessians
//!
//! Every routine finds a local minimum. A result is only returned if a convergence test is met;
//! otherwise the error says why, with the best point found. Formulas and sources:
//! `docs/literature/optimisation.md`.

// The algorithms address several rows and columns through the same index, as in the literature.
#![allow(clippy::needless_range_loop)]

mod control;
pub mod derivative;
mod line_search;
mod nelder_mead;
mod newton;
mod nonlinear;
mod quasi_newton;
mod vector;

pub use control::{Control, Minimum, OptimError, Progress, Reason};
pub use nelder_mead::nelder_mead;
pub use newton::newton;
pub use nonlinear::{NonlinearFit, nonlinear_least_squares};
pub use quasi_newton::{bfgs, lbfgs};
