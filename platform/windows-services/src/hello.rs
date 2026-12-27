//! The P-009 hello window: deterministic Rust pixels with a small Win32 host adapter.

#[cfg(any(windows, test))]
mod raster;

#[cfg(windows)]
mod platform;

#[cfg(windows)]
pub use platform::run_from_env;

#[cfg(not(windows))]
pub fn run_from_env() -> Result<(), String> {
    Err("the Nalar hello window is only available on Windows".to_string())
}
