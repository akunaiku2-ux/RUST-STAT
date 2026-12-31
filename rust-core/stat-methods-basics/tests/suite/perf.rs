//! Performance gate (C-036): the sizes named in the P1 gate text — a 100k by 30
//! regression, 1M by 50 descriptives, and a 5,000-rep bootstrap. The regression
//! runs in every CI test pass; the other two are minutes-scale in a debug build
//! and are marked ignore: run them explicitly with
//! `cargo test -- --ignored perf` (a release profile is recommended).

use stat_contract::MethodRequest;
use stat_data::testing::DatasetBuilder;

use crate::{dataset, numbers, run, table};

/// One deterministic draw in (0, 1) from a 64-bit LCG (Knuth MMIX constants).
fn draw(state: &mut u64) -> f64 {
    *state = state
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    (*state >> 11) as f64 / 9007199254740992.0
}

/// The slope of predictor `j` in the synthetic regressions below.
fn beta(j: usize) -> f64 {
    ((j % 5) as f64 - 2.0) * 0.25
}

#[test]
fn ols_100k_by_30_recovers_coefficients() {
    const ROWS: usize = 100_000;
    const COLS: usize = 30;
    let mut state = 0x9e37_79b9_7f4a_7c15_u64;
    let mut columns: Vec<Vec<f64>> = (0..COLS).map(|_| Vec::with_capacity(ROWS)).collect();
    let mut response = Vec::with_capacity(ROWS);
    for _ in 0..ROWS {
        let mut fitted = 3.0;
        for (j, column) in columns.iter_mut().enumerate() {
            let value = draw(&mut state) - 0.5;
            column.push(value);
            fitted += beta(j) * value;
        }
        response.push(fitted + 0.001 * (draw(&mut state) - 0.5));
    }
    let mut builder = DatasetBuilder::new().numeric("y", &response);
    let mut names = Vec::new();
    for (j, column) in columns.iter().enumerate() {
        let name = format!("x{j}");
        builder = builder.numeric(&name, column);
        names.push(name);
    }
    let predictors: Vec<&str> = names.iter().map(String::as_str).collect();
    let request = MethodRequest::new("general.reg.ols", "ds-1")
        .with_role("response", &["y"])
        .with_role("predictors", &predictors);
    let result = run(&dataset(builder), &request);
    let estimates = numbers(table(&result, "coefficients"), "estimate");
    assert_eq!(estimates.len(), COLS + 1);
    assert!(
        (estimates[0] - 3.0).abs() < 0.01,
        "intercept {} against 3",
        estimates[0]
    );
    for (j, estimate) in estimates.iter().skip(1).enumerate() {
        let truth = beta(j);
        assert!(
            (estimate - truth).abs() < 0.01,
            "x{j}: {estimate} against {truth}"
        );
    }
}

#[test]
#[ignore = "performance gate: 1M by 50 descriptives takes minutes in a debug build"]
fn summary_1m_by_50() {
    const ROWS: usize = 1_000_000;
    const COLS: usize = 50;
    let mut state = 0x2545_f491_4f6c_dd1d_u64;
    let mut builder = DatasetBuilder::new();
    let mut names = Vec::new();
    for j in 0..COLS {
        let values: Vec<f64> = (0..ROWS).map(|_| draw(&mut state)).collect();
        let name = format!("x{j}");
        builder = builder.numeric(&name, &values);
        names.push(name);
    }
    let variables: Vec<&str> = names.iter().map(String::as_str).collect();
    let request = MethodRequest::new("general.descriptives.summary", "ds-1")
        .with_role("variables", &variables);
    let result = run(&dataset(builder), &request);
    assert_eq!(table(&result, "summary").rows.len(), COLS);
}

#[test]
#[ignore = "performance gate: 5,000 PLS bootstrap reps take minutes in a debug build"]
fn pls_bootstrap_5000_reps() {
    let request = MethodRequest::new("sem.pls.bootstrap", "ds-1")
        .with_model(crate::sem_pls::anchor_model(false))
        .with_option("reps", 5000)
        .with_option("seed", 42);
    let result = run(&crate::sem_pls::anchor_data(false), &request);
    let standard_errors = numbers(table(&result, "paths"), "se");
    assert!(!standard_errors.is_empty());
    assert!(standard_errors.iter().all(|se| se.is_finite() && *se > 0.0));
}
