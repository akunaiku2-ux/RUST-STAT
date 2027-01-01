//! A-009 candidate prototype: pure model, egui UI, and a native eframe/wgpu host.
//!
//! This crate is an eligibility probe, not an approved application or a claim that any C.2 gate
//! has passed.  In particular, synthetic kittest input is not real OS input and UI callback
//! timings are not GPU performance measurements.

pub mod clipboard;
pub mod host;
pub mod model;
pub mod native;
pub mod system;
// Windows FFI is isolated in these modules. Every unsafe block has a SAFETY comment and every
// native handle has an owning guard; the workspace otherwise denies unsafe code.
#[cfg(target_os = "windows")]
#[allow(unsafe_code)]
pub mod native_clipboard;
#[cfg(target_os = "windows")]
#[allow(unsafe_code)]
pub mod native_dialog;
#[cfg(target_os = "windows")]
#[allow(unsafe_code)]
pub mod native_second_window;
#[cfg(target_os = "windows")]
#[allow(unsafe_code)]
pub mod native_system;
#[cfg(target_os = "windows")]
#[allow(unsafe_code)]
pub mod native_window;
pub mod ui;
