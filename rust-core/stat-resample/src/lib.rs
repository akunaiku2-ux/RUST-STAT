//! Resampling for the statistics engine.
//!
//! - [`Streams`]: independent random streams, one per replicate
//! - [`replicate`]: replicates in parallel, with progress and cancellation
//! - [`Scheme`]: bootstrap samples of observations, strata, clusters or blocks of a series
//! - [`Bootstrap`]: bias, standard error and confidence intervals
//! - [`Jackknife`] and [`acceleration`]
//! - [`permutation_test`]: exact where possible, otherwise by simulation
//! - [`WildWeights`]: random weights of the wild bootstrap
//! - [`block_length`]: block length for dependent data
//!
//! Every replicate has a random stream of its own, so results depend only on the seed, never on the
//! number of threads. Formulas and sources: `docs/literature/resampling.md`.

mod blocks;
mod bootstrap;
mod error;
mod jackknife;
mod permutation;
mod replicate;
mod scheme;
mod stream;
mod wild;

pub use blocks::{BlockLength, block_length};
pub use bootstrap::{Bootstrap, Bounds, Interval, studentized_interval};
pub use error::ResampleError;
pub use jackknife::{Jackknife, acceleration};
pub use permutation::{Arrangements, PermutationTest, Tail, permutation_test};
pub use replicate::{Observe, replicate, unobserved};
pub use scheme::Scheme;
pub use stream::{Stream, Streams};
pub use wild::WildWeights;
