//! Tests for item response models (C-215): Rasch, two-parameter logistic,
//! and graded response, by marginal maximum likelihood (EM).

use stat_contract::{MethodRequest, MethodResult};
use stat_data::testing::DatasetBuilder;

use stat_methods_basics::irt::{graded_response, rasch, two_pl};

use crate::{assert_close, dataset, issues, numbers, run, table};

const RASCH_URI: &str = "general.irt.rasch";
const TWO_PL_URI: &str = "general.irt.two_pl";
const GRADED_URI: &str = "general.irt.graded_response";

fn cell(result: &MethodResult, table_id: &str, key: &str, row: usize) -> f64 {
    numbers(table(result, table_id), key)[row]
}

/// Symmetric two-item fixture: patterns (1,1), (0,0), (1,0), (0,1) with
/// counts 10, 10, 5, 5. Both items are exchangeable, so every fitted
/// quantity is symmetric.
fn binary_rows() -> Vec<Vec<f64>> {
    let mut rows = Vec::new();
    for _ in 0..10 {
        rows.push(vec![1.0, 1.0]);
    }
    for _ in 0..10 {
        rows.push(vec![0.0, 0.0]);
    }
    for _ in 0..5 {
        rows.push(vec![1.0, 0.0]);
    }
    for _ in 0..5 {
        rows.push(vec![0.0, 1.0]);
    }
    rows
}

fn binary_dataset() -> stat_data::Dataset {
    let rows = binary_rows();
    let x: Vec<f64> = rows.iter().map(|row| row[0]).collect();
    let y: Vec<f64> = rows.iter().map(|row| row[1]).collect();
    dataset(DatasetBuilder::new().numeric("x", &x).numeric("y", &y))
}

fn binary_request(uri: &str) -> MethodRequest {
    MethodRequest::new(uri, "ds-1").with_role("items", &["x", "y"])
}

/// Simulated graded-response fixture: 120 persons, three items with three
/// categories (seed 42 in the generating script, pattern counts below).
fn graded_rows() -> Vec<Vec<f64>> {
    let patterns: &[([f64; 3], usize)] = &[
        ([0.0, 0.0, 0.0], 5),
        ([0.0, 0.0, 1.0], 3),
        ([0.0, 0.0, 2.0], 11),
        ([0.0, 1.0, 0.0], 6),
        ([0.0, 1.0, 1.0], 1),
        ([0.0, 1.0, 2.0], 5),
        ([0.0, 2.0, 0.0], 1),
        ([0.0, 2.0, 1.0], 1),
        ([0.0, 2.0, 2.0], 3),
        ([1.0, 0.0, 0.0], 3),
        ([1.0, 0.0, 1.0], 2),
        ([1.0, 0.0, 2.0], 5),
        ([1.0, 1.0, 0.0], 8),
        ([1.0, 1.0, 1.0], 4),
        ([1.0, 1.0, 2.0], 14),
        ([1.0, 2.0, 0.0], 3),
        ([1.0, 2.0, 1.0], 1),
        ([1.0, 2.0, 2.0], 2),
        ([2.0, 0.0, 0.0], 5),
        ([2.0, 0.0, 1.0], 2),
        ([2.0, 0.0, 2.0], 3),
        ([2.0, 1.0, 0.0], 6),
        ([2.0, 1.0, 1.0], 3),
        ([2.0, 1.0, 2.0], 8),
        ([2.0, 2.0, 0.0], 4),
        ([2.0, 2.0, 1.0], 1),
        ([2.0, 2.0, 2.0], 10),
    ];
    let mut rows = Vec::new();
    for (pattern, count) in patterns {
        for _ in 0..*count {
            rows.push(pattern.to_vec());
        }
    }
    rows
}

fn graded_dataset() -> stat_data::Dataset {
    let rows = graded_rows();
    let g1: Vec<f64> = rows.iter().map(|row| row[0]).collect();
    let g2: Vec<f64> = rows.iter().map(|row| row[1]).collect();
    let g3: Vec<f64> = rows.iter().map(|row| row[2]).collect();
    dataset(
        DatasetBuilder::new()
            .numeric("g1", &g1)
            .numeric("g2", &g2)
            .numeric("g3", &g3),
    )
}

#[test]
fn rasch_kernel_symmetric() {
    let fit = rasch(&binary_rows()).expect("the symmetric fixture fits");
    assert!(fit.converged);
    assert!(fit.discriminations.iter().all(|&a| a == 1.0));
    assert!(fit.difficulties.iter().all(|&b| b.abs() < 1e-9));
    assert_close(fit.log_likelihood, -40.294489929952434, 1e-9);
    // Row 0 is pattern (1,1), row 10 is (0,0), row 20 is (1,0).
    assert_close(fit.abilities[0], 0.7042799212812334, 1e-9);
    assert_close(fit.abilities[10], -0.7042799212812332, 1e-9);
    assert!(fit.abilities[20].abs() < 1e-9);
    assert_close(fit.ability_sds[0], 0.8465648011195873, 1e-9);
    assert_close(fit.ability_sds[20], 0.8354727524939166, 1e-9);
}

#[test]
fn two_pl_kernel_symmetric() {
    let fit = two_pl(&binary_rows()).expect("the symmetric fixture fits");
    assert!(fit.converged);
    for &a in &fit.discriminations {
        assert_close(a, 1.6868213177195972, 1e-4);
    }
    assert!(fit.difficulties.iter().all(|&b| b.abs() < 1e-7));
    assert_close(fit.log_likelihood, -39.88984046780112, 1e-9);
}

#[test]
fn graded_kernel_simulated() {
    let rows = graded_rows();
    let fit = graded_response(&rows).expect("the simulated fixture fits");
    assert!(fit.converged);
    assert_close(fit.log_likelihood, -372.75866816690746, 1e-8);
    // The EM direction toward the optimum is flat, so a few iterations of
    // stopping slack move a by up to about 1e-4; 1e-3 is a wide margin.
    let anchor_a = [0.9274406231322153, 1.9263023225230524, 0.3157581435847618];
    for (actual, expected) in fit.discriminations.iter().zip(&anchor_a) {
        assert!(
            (actual - expected).abs() < 1e-3,
            "{actual} instead of {expected}"
        );
    }
    let anchor_b = [
        [-1.059624676123305, 0.7925816998415226],
        [-0.60392800622067, 1.0488632118824395],
        [-1.9614654722933902, -0.10541020685432022],
    ];
    for (item_thresholds, item_anchor) in fit.thresholds.iter().zip(&anchor_b) {
        assert!(item_thresholds[0] < item_thresholds[1]);
        for (actual, expected) in item_thresholds.iter().zip(item_anchor) {
            assert!(
                (actual - expected).abs() < 1e-3,
                "{actual} instead of {expected}"
            );
        }
    }
    // Row 0 is pattern (0,0,0); the first (1,1,1) row is index 54 and the
    // first (2,2,2) row is index 110.
    assert!((fit.abilities[0] - (-1.1993207164738702)).abs() < 1e-3);
    assert!((fit.ability_sds[0] - 0.7489996901566427).abs() < 1e-3);
    assert!((fit.abilities[54] - 0.05567617561646941).abs() < 1e-3);
    assert!((fit.abilities[110] - 1.2933495527894028).abs() < 1e-3);
    assert!((fit.ability_sds[110] - 0.7336965734164217).abs() < 1e-3);
}

#[test]
fn kernel_rejects_bad_rows() {
    // A value outside {0, 1} is not a binary response.
    assert!(rasch(&[vec![0.0, 2.0], vec![1.0, 0.0]]).is_none());
    assert!(two_pl(&[vec![0.0, 1.0], vec![1.0, 1.0]]).is_none());
    // A constant item cannot be calibrated.
    assert!(rasch(&[vec![1.0, 0.0], vec![1.0, 1.0], vec![1.0, 0.0]]).is_none());
    // No rows at all.
    assert!(rasch(&[]).is_none());
    assert!(graded_response(&[]).is_none());
    // A missing intermediate category leaves a threshold unidentified.
    assert!(graded_response(&[vec![0.0, 0.0], vec![2.0, 1.0], vec![0.0, 2.0]]).is_none());
    // Codes must be non-negative integers.
    assert!(graded_response(&[vec![0.5, 0.0], vec![1.0, 1.0]]).is_none());
    assert!(graded_response(&[vec![-1.0, 0.0], vec![1.0, 1.0]]).is_none());
    // Codes must start at 0.
    assert!(graded_response(&[vec![1.0, 0.0], vec![2.0, 1.0], vec![1.0, 1.0]]).is_none());
}

#[test]
fn rasch_method_symmetric() {
    let output = run(&binary_dataset(), &binary_request(RASCH_URI));
    assert_eq!(cell(&output, "cases", "n", 0), 30.0);
    assert_eq!(cell(&output, "cases", "missing", 0), 0.0);
    assert_eq!(cell(&output, "summary", "persons", 0), 30.0);
    assert_eq!(cell(&output, "summary", "items", 0), 2.0);
    assert_close(
        cell(&output, "summary", "log_likelihood", 0),
        -40.294489929952434,
        1e-9,
    );
    let difficulties = numbers(table(&output, "items"), "difficulty");
    assert!(difficulties.iter().all(|&b| b.abs() < 1e-9));
    let thetas = numbers(table(&output, "persons"), "theta");
    assert_eq!(thetas.len(), 30);
    assert_close(thetas[0], 0.7042799212812334, 1e-9);
    assert_close(thetas[10], -0.7042799212812332, 1e-9);
    assert!(thetas[20].abs() < 1e-9);
    assert_eq!(cell(&output, "persons", "case", 0), 1.0);
    assert_eq!(cell(&output, "persons", "case", 29), 30.0);
}

#[test]
fn two_pl_method_symmetric() {
    let output = run(&binary_dataset(), &binary_request(TWO_PL_URI));
    assert_close(
        cell(&output, "summary", "log_likelihood", 0),
        -39.88984046780112,
        1e-9,
    );
    let discriminations = numbers(table(&output, "items"), "discrimination");
    assert_eq!(discriminations.len(), 2);
    for a in discriminations {
        assert_close(a, 1.6868213177195972, 1e-4);
    }
    let difficulties = numbers(table(&output, "items"), "difficulty");
    assert!(difficulties.iter().all(|&b| b.abs() < 1e-7));
}

#[test]
fn graded_method_simulated() {
    let request = MethodRequest::new(GRADED_URI, "ds-1").with_role("items", &["g1", "g2", "g3"]);
    let output = run(&graded_dataset(), &request);
    assert_eq!(cell(&output, "cases", "n", 0), 120.0);
    assert_close(
        cell(&output, "summary", "log_likelihood", 0),
        -372.75866816690746,
        1e-8,
    );
    assert_eq!(cell(&output, "summary", "persons", 0), 120.0);
    assert_eq!(cell(&output, "summary", "items", 0), 3.0);
    let anchor_a = [0.9274406231322153, 1.9263023225230524, 0.3157581435847618];
    let discriminations = numbers(table(&output, "items"), "discrimination");
    assert_eq!(discriminations.len(), 3);
    for (actual, expected) in discriminations.iter().zip(&anchor_a) {
        assert!(
            (actual - expected).abs() < 1e-3,
            "{actual} instead of {expected}"
        );
    }
    let categories = numbers(table(&output, "items"), "categories");
    assert!(categories.iter().all(|&c| c == 3.0));
    let values = numbers(table(&output, "thresholds"), "value");
    assert_eq!(values.len(), 6);
    let anchor_b = [
        -1.059624676123305,
        0.7925816998415226,
        -0.60392800622067,
        1.0488632118824395,
        -1.9614654722933902,
        -0.10541020685432022,
    ];
    for (actual, expected) in values.iter().zip(&anchor_b) {
        assert!(
            (actual - expected).abs() < 1e-3,
            "{actual} instead of {expected}"
        );
    }
    for pair in values.as_chunks::<2>().0 {
        assert!(pair[0] < pair[1]);
    }
    let thetas = numbers(table(&output, "persons"), "theta");
    assert_eq!(thetas.len(), 120);
    assert!((thetas[0] - (-1.1993207164738702)).abs() < 1e-3);
    assert!((thetas[110] - 1.2933495527894028).abs() < 1e-3);
}

#[test]
fn method_undefined_constant_item() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric("x", &[0.0, 1.0, 0.0, 1.0, 1.0, 0.0])
            .numeric("y", &[1.0, 1.0, 1.0, 1.0, 1.0, 1.0]),
    );
    let output = run(&data, &binary_request(RASCH_URI));
    assert_eq!(cell(&output, "cases", "n", 0), 6.0);
    assert!(cell(&output, "summary", "log_likelihood", 0).is_nan());
    assert!(
        numbers(table(&output, "items"), "difficulty")
            .iter()
            .all(|value| value.is_nan())
    );
    assert!(
        numbers(table(&output, "persons"), "theta")
            .iter()
            .all(|value| value.is_nan())
    );
}

#[test]
fn method_undefined_bad_binary_value() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric("x", &[0.0, 2.0, 1.0, 0.0])
            .numeric("y", &[1.0, 0.0, 1.0, 0.0]),
    );
    let output = run(&data, &binary_request(TWO_PL_URI));
    assert!(cell(&output, "summary", "log_likelihood", 0).is_nan());
}

#[test]
fn method_counts_missing_cases() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric("x", &[0.0, 1.0, f64::NAN, 1.0, 0.0, 1.0])
            .numeric("y", &[1.0, 0.0, 1.0, 1.0, 0.0, 0.0]),
    );
    let output = run(&data, &binary_request(RASCH_URI));
    assert_eq!(cell(&output, "cases", "n", 0), 5.0);
    assert_eq!(cell(&output, "cases", "missing", 0), 1.0);
    let thetas = numbers(table(&output, "persons"), "theta");
    assert_eq!(thetas.len(), 5);
    assert!(!cell(&output, "summary", "log_likelihood", 0).is_nan());
}

#[test]
fn validation_rejects_duplicates_and_empty() {
    let data = binary_dataset();
    let duplicate = MethodRequest::new(RASCH_URI, "ds-1").with_role("items", &["x", "x"]);
    assert!(!issues(&data, &duplicate).is_empty());
    let empty = MethodRequest::new(GRADED_URI, "ds-1").with_role("items", &[] as &[&str]);
    assert!(!issues(&data, &empty).is_empty());
}
