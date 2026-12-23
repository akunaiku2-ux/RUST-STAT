//! Dense linear algebra for the statistics engine.
//!
//! - [`PivotedQr`]: Householder QR with column pivoting and rank detection
//! - [`least_squares`]: regression through QR, with iterative refinement
//! - [`ColumnSpace`]: orthonormal basis for leverages and robust covariances
//! - [`Cholesky`]: factorisation of covariance matrices
//! - [`Svd`]: singular values by one-sided Jacobi rotations
//! - [`SymmetricEigen`] and [`eigenvalues`]: symmetric and general eigenproblems
//!
//! Results are bit for bit identical for any number of threads and for every instruction set path.
//! Formulas and sources: `docs/literature/linalg.md`.

// The algorithms address several rows and columns through the same index, as in the literature.
#![allow(clippy::needless_range_loop)]

mod cholesky;
mod column_space;
mod eigen_general;
mod eigen_symmetric;
mod error;
mod householder;
mod kernels;
mod least_squares;
mod matrix;
mod qr;
mod svd;
mod tall;

pub use cholesky::Cholesky;
pub use column_space::ColumnSpace;
pub use eigen_general::{Complex, eigenvalues};
pub use eigen_symmetric::SymmetricEigen;
pub use error::LinalgError;
pub use least_squares::{LeastSquares, least_squares};
pub use matrix::Matrix;
pub use qr::PivotedQr;
pub use svd::Svd;
pub use tall::triangle;
