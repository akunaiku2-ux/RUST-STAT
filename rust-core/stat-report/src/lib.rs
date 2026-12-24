//! What every method needs to report: builders for the result blocks of the contract (master prompt
//! A.7.3) and the generator of the method pages `docs/methods/<id>.md` (B.8).
//!
//! The builders enforce the rules that are easy to forget: a value that is not finite becomes
//! `null` and its block says why, rows and series have matching lengths, and numbers stay unrounded.
//! `docs/literature/reporting.md` is the specification.

mod chart;
mod model;
pub mod page;
mod table;
mod words;

pub use chart::{ChartBuilder, Positions, Trace};
pub use model::ModelBuilder;
pub use table::{Cell, Column, TableBuilder, decimals_for};
pub use words::{Words, paragraph};
