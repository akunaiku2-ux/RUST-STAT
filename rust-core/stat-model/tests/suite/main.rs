//! Tests of linear models on certified and published values and against direct definitions.

// Definitions are written with indices, as in the literature.
#![allow(clippy::needless_range_loop)]

mod design;
mod failures;
mod known;
mod nist;
mod panels;
mod properties;
mod wild;

use stat_linalg::Matrix;

fn standard_errors(covariance: &Matrix) -> Vec<f64> {
    (0..covariance.rows())
        .map(|j| covariance[(j, j)].sqrt())
        .collect()
}

#[track_caller]
fn assert_close(actual: &[f64], expected: &[f64], tolerance: f64) {
    assert_eq!(actual.len(), expected.len());
    for (a, e) in actual.iter().zip(expected) {
        assert!(
            (a - e).abs() <= tolerance * e.abs(),
            "{actual:?}\n{expected:?}"
        );
    }
}
