//! Tests of the time series core on published values and against direct definitions.

// Definitions are written with indices, as in the literature.
#![allow(clippy::needless_range_loop)]

mod definition;
mod failures;
mod known;
mod published;

use stat_linalg::Matrix;

#[track_caller]
fn assert_close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual} instead of {expected}"
    );
}

fn column(values: &[f64]) -> Matrix {
    Matrix::from_columns(values.len(), 1, values.to_vec()).unwrap()
}

fn diagonal(values: &[f64]) -> Matrix {
    Matrix::from_fn(values.len(), values.len(), |i, j| {
        if i == j { values[i] } else { 0.0 }
    })
}
