//! A transpiler and interpreter for subsets of the Stata (`.do`), SPSS
//! (`.sps`) and EViews (`.prg`) script languages (task C-034).
//!
//! Each dialect front end parses a script into one shared intermediate
//! representation ([`parse::Stmt`]); the executor ([`exec`]) then runs the
//! program over an in-memory numeric table ([`exec::Table`]) and returns the
//! statistical output of every executed command. The `script.run.*` methods
//! of `stat-methods-basics` are thin descriptors over this crate.
//!
//! The supported subsets, the dialect differences that are kept (missing
//! value comparisons, name normalisation, the constant term) and the chosen
//! statistics are specified in `docs/literature/script-run.md`. Only the
//! documented manuals were used as sources for the syntax (clean room):
//! StataCorp, *Stata 18 Programming Reference Manual*; IBM, *IBM SPSS
//! Statistics Base Programming Reference Guide*; IHS Markit, *EViews 13
//! User's Guide*.

pub mod exec;
pub mod expr;
pub mod parse;

pub use exec::{
    CommandOutput, CorrelationOut, ExecOutcome, RegressionOut, SummaryRow, TTestOut, Table,
    execute,
};
pub use expr::{AggKind, BinOp, Expr, FnKind};
pub use parse::{AssignMode, Dialect, LangError, LineStmt, Program, Stmt, parse_program};
