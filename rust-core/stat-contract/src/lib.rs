//! Types of the engine contract (master prompt A.7), version 1.0.
//!
//! Everything that crosses the boundary of `stat-api` is JSON with these shapes, and the methods of
//! AGEN-2 use the same types (protocol P.6). Changes are additive: consumers ignore what they do
//! not know, and no field or code is removed or renamed. The types that methods build are
//! `#[non_exhaustive]` and have constructors, so that adding a field breaks nothing; datasets and
//! the answers of `stat-api` are plain structs that only the engine builds.
//! Every serde shape also derives `schemars::JsonSchema`. The PLATFORM generator selects
//! Draft 2020-12 and the serialize or deserialize contract appropriate to each API direction.
//!
//! In field names, `_id` marks Indonesian text and `_en` English text.

mod catalog;
mod data;
mod error;
mod request;
mod result;
mod service;
mod types;
mod validation;

pub use catalog::*;
pub use data::*;
pub use error::*;
pub use request::*;
pub use result::*;
pub use service::*;
pub use types::*;
pub use validation::*;

/// The version of the contract, carried by requests and results.
pub const CONTRACT_VERSION: &str = "1.0";
