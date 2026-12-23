//! The engine API of master prompt A.7.1: JSON in, JSON out.
//!
//! The values that cross this boundary have the shapes of `stat-contract`. Every entry point
//! catches panics and reports them as `E_INTERNAL`.
//!
//! In this walking skeleton the engine runs the methods that `stat_methods::register_all` adds on
//! the datasets of a session. File formats, data operations, sample datasets, projects, scripts
//! and table export come with later tasks; until then they answer with an error that says so
//! (ADR CORE-0002).

mod catalog;
#[cfg(test)]
mod contract_tests;
mod engine;
mod error;
mod job;
mod session;
mod validate;

use std::sync::Arc;

use stat_contract::SampleDataset;

pub use error::BridgeError;
pub use job::Job;
pub use session::Session;

/// `{engine_version, contract_version, git_sha, methods_implemented, methods_planned}`.
pub fn engine_info() -> String {
    error::answer(|| error::to_json(&engine::global()?.info()))
}

/// The method catalog (A.7.4): every ID of the method registry, implemented or planned.
pub fn list_methods() -> String {
    error::answer(|| error::to_json(engine::global()?.catalog()))
}

/// The built-in sample datasets (A.7.7); task C-007 adds them.
pub fn list_sample_datasets() -> String {
    error::answer(|| error::to_json(&Vec::<SampleDataset>::new()))
}

/// A session with its own datasets.
pub fn new_session() -> Arc<Session> {
    Arc::new(Session::new(engine::global()))
}
