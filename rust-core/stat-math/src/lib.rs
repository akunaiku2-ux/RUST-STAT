//! Numerical building blocks shared by the statistics engine.
//!
//! Only basic arithmetic, square roots and the `libm` crate are used, so results are identical on
//! every platform (ADR METHODS-0001). Formulas and sources are in
//! `docs/literature/distributions.md`.

pub mod distribution;
pub mod integrate;
pub mod iterative;
pub mod quadrature;
pub mod random;
pub mod root;
pub mod special;
pub mod summation;
