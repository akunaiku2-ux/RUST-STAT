//! Descriptive statistics and the classical tests.
//!
//! The formulas and their sources are in `docs/literature/<module>.md`. [`sample`] holds the
//! statistics of one weighted sample, `frame` reads variables, case weights and split groups.

mod descriptives;
mod frame;
pub mod sample;

pub use descriptives::proportion;

use stat_data::method::MethodRegistry;

/// Registers the methods of this crate.
pub fn register(registry: &mut MethodRegistry) {
    descriptives::register(registry);
}
