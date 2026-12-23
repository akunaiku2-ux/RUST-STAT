//! `BridgeError`, and the guard that turns panics into errors.

use std::any::Any;
use std::fmt;
use std::panic::{AssertUnwindSafe, catch_unwind};

use serde::Serialize;
use stat_contract::EngineError;

/// A failed call, with the `error_json` of A.7.6.
#[derive(Debug, Clone, PartialEq)]
pub struct BridgeError {
    pub error_json: String,
}

impl fmt::Display for BridgeError {
    /// The code and the English message; the technical text is left out.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match serde_json::from_str::<EngineError>(&self.error_json) {
            Ok(error) => fmt::Display::fmt(&error, f),
            Err(_) => f.write_str("E_INTERNAL: unreadable error"),
        }
    }
}

impl std::error::Error for BridgeError {}

impl From<EngineError> for BridgeError {
    fn from(error: EngineError) -> Self {
        Self {
            error_json: error.to_json(),
        }
    }
}

/// Runs `run`, reporting a panic as `E_INTERNAL`.
pub(crate) fn caught<T>(run: impl FnOnce() -> Result<T, EngineError>) -> Result<T, EngineError> {
    catch_unwind(AssertUnwindSafe(run))
        .unwrap_or_else(|panic| Err(EngineError::internal(panic_text(&*panic))))
}

/// An entry point that returns a `Result`.
pub(crate) fn guard<T>(run: impl FnOnce() -> Result<T, EngineError>) -> Result<T, BridgeError> {
    caught(run).map_err(BridgeError::from)
}

/// An entry point that returns a string: the answer, or else the error.
pub(crate) fn answer(run: impl FnOnce() -> Result<String, EngineError>) -> String {
    caught(run).unwrap_or_else(|error| error.to_json())
}

pub(crate) fn to_json<T: Serialize + ?Sized>(value: &T) -> Result<String, EngineError> {
    serde_json::to_string(value).map_err(|error| EngineError::internal(error.to_string()))
}

fn panic_text(panic: &(dyn Any + Send)) -> String {
    let text = panic
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| panic.downcast_ref::<String>().map(String::as_str));
    format!("panic: {}", text.unwrap_or("without a message"))
}
