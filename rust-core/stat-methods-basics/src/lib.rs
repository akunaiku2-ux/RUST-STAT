//! Descriptive statistics and the classical tests.
//!
//! The formulas and their sources are in `docs/literature/<module>.md`. [`sample`] holds the
//! statistics of one weighted sample, `frame` reads variables, case weights and split groups.

mod assumptions;
mod crosstabs;
mod descriptives;
mod frame;
pub mod sample;

pub use assumptions::{lilliefors, shapiro_wilk, variances};
pub use crosstabs::{effects, exact};
pub use descriptives::proportion;

use stat_data::method::MethodRegistry;

/// Registers the methods of this crate.
pub fn register(registry: &mut MethodRegistry) {
    descriptives::register(registry);
    crosstabs::register(registry);
    assumptions::register(registry);
}
