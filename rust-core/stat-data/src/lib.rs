//! Data engine: datasets, data operations and file formats.
//!
//! A [`Dataset`] stores columns. Tasks C-004 to C-006 add the file formats and data operations.

mod dataset;

pub use dataset::{Column, Dataset, Values};
