//! A-009 candidate prototype: pure model, egui UI, and a native eframe/wgpu host.
//!
//! This crate is an eligibility probe, not an approved application or a claim that any C.2 gate
//! has passed.  In particular, synthetic kittest input is not real OS input and UI callback
//! timings are not GPU performance measurements.

pub mod host;
pub mod model;
pub mod native;
pub mod ui;
