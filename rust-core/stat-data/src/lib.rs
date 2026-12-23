//! Data engine: datasets, data operations and file formats.
//!
//! A [`Dataset`] stores columns, and a [`DatasetView`] is the read-only view that analyses get. The
//! feature `testing` adds `testing::DatasetBuilder` for tests. Tasks C-004 to C-006 add the file
//! formats and data operations.

mod dataset;
#[cfg(any(test, feature = "testing"))]
pub mod testing;
mod view;

pub use dataset::{Column, Dataset, Values};
pub use view::{Categorical, ColumnView, DatasetView, Level, SplitGroup};
