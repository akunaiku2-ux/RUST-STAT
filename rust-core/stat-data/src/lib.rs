//! Data engine: datasets, data operations and file formats.
//!
//! A [`Dataset`] stores columns. Statistical methods read it through a [`DatasetView`] and are
//! written against the interface in [`method`]. The feature `testing` adds
//! `testing::DatasetBuilder` for tests. Tasks C-004 to C-006 add the file formats and data
//! operations.

mod dataset;
pub mod method;
#[cfg(any(test, feature = "testing"))]
pub mod testing;
mod view;

pub use dataset::{Column, Dataset, Values};
pub use view::{Categorical, ColumnView, DatasetView, Level, SplitGroup};
