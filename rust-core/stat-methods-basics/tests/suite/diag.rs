//! Tests for diagnostic accuracy (C-117): printed pROC values on aSAH,
//! printed caret confusion metrics, exact small fixtures, and
//! undefined cases.

use stat_contract::{MethodRequest, MethodResult};
use stat_data::testing::DatasetBuilder;

use crate::{assert_printed, dataset, issues, numbers, run, table};

const ROC_URI: &str = "general.diag.roc_auc";
const CONFUSION_URI: &str = "general.diag.confusion_metrics";

fn cell(result: &MethodResult, table_id: &str, key: &str, row: usize) -> f64 {
    numbers(table(result, table_id), key)[row]
}

fn close(actual: f64, expected: f64, tolerance: f64) -> bool {
    (actual - expected).abs() <= tolerance
}

const ASAH_OUTCOME: [f64; 113] = [
    0.0, 0.0, 0.0, 0.0, 1.0, 1.0,
    0.0, 1.0, 0.0, 0.0, 1.0, 0.0,
    1.0, 1.0, 0.0, 0.0, 1.0, 0.0,
    1.0, 1.0, 1.0, 0.0, 1.0, 0.0,
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    0.0, 0.0, 1.0, 0.0, 0.0, 1.0,
    1.0, 0.0, 1.0, 1.0, 0.0, 0.0,
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    0.0, 1.0, 1.0, 0.0, 0.0, 0.0,
    1.0, 0.0, 0.0, 0.0, 1.0, 0.0,
    1.0, 0.0, 0.0, 1.0, 1.0, 1.0,
    0.0, 1.0, 1.0, 0.0, 1.0, 1.0,
    1.0, 1.0, 0.0, 0.0, 0.0, 1.0,
    1.0, 0.0, 1.0, 0.0, 0.0, 0.0,
    0.0, 0.0, 0.0, 1.0, 0.0, 0.0,
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    0.0, 0.0, 0.0, 0.0, 1.0, 1.0,
    1.0, 1.0, 1.0, 1.0, 0.0, 0.0,
    0.0, 1.0, 0.0, 0.0, 0.0,
];

const ASAH_S100B: [f64; 113] = [
    0.13, 0.14, 0.1, 0.04, 0.13, 0.1,
    0.47, 0.16, 0.18, 0.1, 0.12, 0.1,
    0.44, 0.71, 0.04, 0.08, 0.49, 0.04,
    0.07, 0.33, 0.09, 0.09, 0.07, 0.11,
    0.07, 0.17, 0.07, 0.11, 0.13, 0.19,
    0.05, 0.16, 0.41, 0.14, 0.34, 0.35,
    0.48, 0.09, 0.96, 0.25, 0.5, 0.46,
    0.16, 0.07, 0.43, 0.45, 0.11, 0.08,
    0.09, 0.86, 0.52, 0.08, 0.06, 0.13,
    2.07, 0.1, 0.14, 0.15, 0.07, 0.06,
    0.77, 0.05, 0.09, 0.3, 0.03, 0.09,
    0.04, 0.23, 0.7, 0.09, 0.27, 0.71,
    0.08, 0.26, 0.08, 0.16, 0.09, 0.13,
    0.1, 0.08, 0.11, 0.33, 0.11, 0.28,
    0.07, 0.1, 0.32, 0.22, 0.07, 0.05,
    0.24, 0.38, 0.1, 0.15, 0.08, 0.14,
    0.1, 0.07, 0.04, 0.19, 0.56, 0.14,
    0.58, 0.32, 0.82, 0.74, 0.15, 0.47,
    0.17, 0.44, 0.15, 0.5, 0.48,
];

fn asah_data() -> stat_data::Dataset {
    dataset(
        DatasetBuilder::new()
            .numeric("outcome", &ASAH_OUTCOME)
            .numeric("score", &ASAH_S100B),
    )
}

fn roc_request() -> MethodRequest {
    MethodRequest::new(ROC_URI, "ds-1")
        .with_role("outcome", &["outcome"])
        .with_role("predictor", &["score"])
}

#[test]
fn roc_asah_printed() {
    let output = run(&asah_data(), &roc_request());
    assert_eq!(cell(&output, "cases", "n", 0), 113.0);
    assert_eq!(cell(&output, "cases", "missing", 0), 0.0);
    assert_eq!(cell(&output, "summary", "n_positive", 0), 41.0);
    assert_eq!(cell(&output, "summary", "n_negative", 0), 72.0);
    assert_printed(cell(&output, "summary", "auc", 0), "0.7314");
    assert!(close(
        cell(&output, "summary", "auc", 0),
        0.7313685636856367,
        1e-9
    ));
    assert!(close(
        cell(&output, "summary", "se", 0),
        0.051659292069989086,
        1e-9
    ));
    assert_printed(cell(&output, "summary", "lower", 0), "0.6301");
    assert_printed(cell(&output, "summary", "upper", 0), "0.8326");
    assert!(close(
        cell(&output, "summary", "lower", 0),
        0.6301182117616225,
        1e-9
    ));
    assert!(close(
        cell(&output, "summary", "upper", 0),
        0.832618915609651,
        1e-9
    ));
    assert_eq!(cell(&output, "summary", "best_threshold", 0), 0.22);
    assert!(close(
        cell(&output, "summary", "best_sensitivity", 0),
        0.6341463414634146,
        1e-12
    ));
    assert!(close(
        cell(&output, "summary", "best_specificity", 0),
        0.8055555555555556,
        1e-12
    ));
    // The curve has one row per distinct score (50 values), descending.
    let thresholds = numbers(table(&output, "curve"), "threshold");
    assert_eq!(thresholds.len(), 50);
    assert!(thresholds.windows(2).all(|pair| pair[0] > pair[1]));
    let sensitivities = numbers(table(&output, "curve"), "sensitivity");
    let specificities = numbers(table(&output, "curve"), "specificity");
    let at_best = thresholds
        .iter()
        .position(|&threshold| threshold == 0.22)
        .expect("the best threshold is a curve row");
    assert!(close(sensitivities[at_best], 26.0 / 41.0, 1e-12));
    assert!(close(specificities[at_best], 58.0 / 72.0, 1e-12));
    // The first row predicts only the highest scores as positive.
    assert_eq!(specificities[0], 1.0);
    assert!(sensitivities[0] > 0.0 && sensitivities[0] < 1.0);
    // The last row predicts everybody positive.
    assert_eq!(sensitivities[49], 1.0);
    assert_eq!(specificities[49], 0.0);
}

#[test]
fn roc_ties_fixture() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric("outcome", &[1.0, 1.0, 1.0, 0.0, 0.0, 0.0])
            .numeric("score", &[0.9, 0.8, 0.4, 0.8, 0.3, 0.2]),
    );
    let output = run(&data, &roc_request());
    assert!(close(cell(&output, "summary", "auc", 0), 7.5 / 9.0, 1e-12));
    assert!(close(
        cell(&output, "summary", "se", 0),
        0.19245008972987526,
        1e-9
    ));
    assert_eq!(cell(&output, "summary", "best_threshold", 0), 0.4);
    assert_eq!(cell(&output, "summary", "best_sensitivity", 0), 1.0);
    assert!(close(
        cell(&output, "summary", "best_specificity", 0),
        2.0 / 3.0,
        1e-12
    ));
}

#[test]
fn roc_perfect_and_constant() {
    let perfect = dataset(
        DatasetBuilder::new()
            .numeric("outcome", &[1.0, 1.0, 0.0, 0.0])
            .numeric("score", &[2.0, 3.0, 0.0, 1.0]),
    );
    let output = run(&perfect, &roc_request());
    assert_eq!(cell(&output, "summary", "auc", 0), 1.0);
    assert_eq!(cell(&output, "summary", "se", 0), 0.0);
    assert_eq!(cell(&output, "summary", "lower", 0), 1.0);
    assert_eq!(cell(&output, "summary", "upper", 0), 1.0);

    let constant = dataset(
        DatasetBuilder::new()
            .numeric("outcome", &[1.0, 1.0, 0.0, 0.0])
            .numeric("score", &[0.5, 0.5, 0.5, 0.5]),
    );
    let output = run(&constant, &roc_request());
    assert_eq!(cell(&output, "summary", "auc", 0), 0.5);
    assert_eq!(cell(&output, "summary", "se", 0), 0.0);
    assert_eq!(cell(&output, "summary", "lower", 0), 0.5);
    assert_eq!(cell(&output, "summary", "upper", 0), 0.5);
    assert_eq!(numbers(table(&output, "curve"), "threshold").len(), 1);
}

#[test]
fn roc_single_class_is_undefined() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric("outcome", &[1.0, 1.0, 1.0, 1.0])
            .numeric("score", &[0.1, 0.4, 0.2, 0.9]),
    );
    let output = run(&data, &roc_request());
    assert!(cell(&output, "summary", "auc", 0).is_nan());
    assert_eq!(cell(&output, "summary", "n_positive", 0), 4.0);
    assert_eq!(cell(&output, "summary", "n_negative", 0), 0.0);
    let sensitivities = numbers(table(&output, "curve"), "sensitivity");
    assert_eq!(sensitivities.len(), 4);
    assert!(sensitivities.iter().all(|value| value.is_nan()));
}

#[test]
fn roc_weighted_and_missing_cases() {
    let weighted = dataset(
        DatasetBuilder::new()
            .numeric("outcome", &[1.0, 1.0, 0.0, 0.0])
            .numeric("score", &[0.9, 0.8, 0.3, 0.2])
            .numeric("w", &[2.0, 1.0, 1.0, 1.0])
            .weight("w"),
    );
    let output = run(&weighted, &roc_request());
    assert!(cell(&output, "summary", "auc", 0).is_nan());

    let missing = dataset(
        DatasetBuilder::new()
            .numeric("outcome", &[1.0, 1.0, 0.0, 0.0, 1.0])
            .numeric("score", &[0.9, 0.8, 0.3, 0.2, f64::NAN]),
    );
    let output = run(&missing, &roc_request());
    assert_eq!(cell(&output, "cases", "n", 0), 4.0);
    assert_eq!(cell(&output, "cases", "missing", 0), 1.0);
    assert_eq!(cell(&output, "summary", "auc", 0), 1.0);
}

/// Builds outcome/predicted columns from confusion counts.
fn confusion_data(tp: usize, fn_: usize, fp: usize, tn: usize) -> stat_data::Dataset {
    let mut outcome: Vec<f64> = Vec::new();
    let mut predicted: Vec<f64> = Vec::new();
    for (actual, guess, count) in [(1.0, 1.0, tp), (1.0, 0.0, fn_), (0.0, 1.0, fp), (0.0, 0.0, tn)]
    {
        outcome.extend((0..count).map(|_| actual));
        predicted.extend((0..count).map(|_| guess));
    }
    dataset(
        DatasetBuilder::new()
            .numeric("outcome", &outcome)
            .numeric("predicted", &predicted),
    )
}

fn confusion_request() -> MethodRequest {
    MethodRequest::new(CONFUSION_URI, "ds-1")
        .with_role("outcome", &["outcome"])
        .with_role("predicted", &["predicted"])
}

#[test]
fn confusion_caret_printed() {
    // 231 true positives, 27 false negatives, 32 false positives,
    // 54 true negatives (the caret documented example).
    let output = run(&confusion_data(231, 27, 32, 54), &confusion_request());
    assert_eq!(cell(&output, "confusion", "true_positive", 0), 231.0);
    assert_eq!(cell(&output, "confusion", "false_negative", 0), 27.0);
    assert_eq!(cell(&output, "confusion", "false_positive", 0), 32.0);
    assert_eq!(cell(&output, "confusion", "true_negative", 0), 54.0);
    let metric = |key: &str| cell(&output, "metrics", key, 0);
    assert_printed(metric("sensitivity"), "0.8953488");
    assert_printed(metric("specificity"), "0.6279070");
    assert_printed(metric("positive_predictive_value"), "0.8783270");
    assert_printed(metric("negative_predictive_value"), "0.6667");
    assert_printed(metric("accuracy"), "0.8284883721");
    assert_printed(metric("kappa"), "0.5335968379");
    assert_printed(metric("balanced_accuracy"), "0.7616279");
    assert!(close(metric("sensitivity"), 0.8953488372093024, 1e-12));
    assert!(close(metric("specificity"), 0.627906976744186, 1e-12));
    assert!(close(metric("f1"), 0.8867562380038387, 1e-12), "{}", metric("f1"));
    assert!(
        close(metric("matthews_correlation"), 0.5340141408816783, 1e-12),
        "{}",
        metric("matthews_correlation")
    );
}

#[test]
fn confusion_degenerate_metrics() {
    // Never predicts positive: PPV and MCC have zero denominators.
    let output = run(&confusion_data(0, 5, 0, 5), &confusion_request());
    let metric = |key: &str| cell(&output, "metrics", key, 0);
    assert_eq!(metric("sensitivity"), 0.0);
    assert_eq!(metric("specificity"), 1.0);
    assert!(metric("positive_predictive_value").is_nan());
    assert!(metric("matthews_correlation").is_nan());
    assert_eq!(metric("f1"), 0.0);
    assert!(close(metric("accuracy"), 0.5, 1e-12));
    assert!(close(metric("kappa"), 1.0 / 3.0, 1e-12));
}

#[test]
fn confusion_single_class_and_weighted() {
    // One actual class only: counts shown, every metric undefined.
    let output = run(&confusion_data(4, 0, 0, 0), &confusion_request());
    assert_eq!(cell(&output, "confusion", "true_positive", 0), 4.0);
    for key in ["sensitivity", "accuracy", "kappa"] {
        assert!(cell(&output, "metrics", key, 0).is_nan(), "{key}");
    }

    let data = dataset(
        DatasetBuilder::new()
            .numeric("outcome", &[1.0, 1.0, 0.0, 0.0])
            .numeric("predicted", &[1.0, 0.0, 1.0, 0.0])
            .numeric("w", &[2.0, 1.0, 1.0, 1.0])
            .weight("w"),
    );
    let output = run(&data, &confusion_request());
    assert_eq!(cell(&output, "confusion", "true_positive", 0), 1.0);
    assert!(cell(&output, "metrics", "accuracy", 0).is_nan());
}

#[test]
fn validation_reports_request_problems() {
    let data = asah_data();
    assert!(issues(&data, &roc_request()).is_empty());
    let no_predictor = MethodRequest::new(ROC_URI, "ds-1").with_role("outcome", &["outcome"]);
    assert!(!issues(&data, &no_predictor).is_empty());
    let same_variable = MethodRequest::new(ROC_URI, "ds-1")
        .with_role("outcome", &["outcome"])
        .with_role("predictor", &["outcome"]);
    assert!(!issues(&data, &same_variable).is_empty());
    let three_levels = dataset(
        DatasetBuilder::new()
            .numeric("outcome", &[0.0, 1.0, 2.0, 1.0])
            .numeric("score", &[0.1, 0.5, 0.9, 0.4]),
    );
    assert!(!issues(&three_levels, &roc_request()).is_empty());
    let confusion_data = confusion_data(3, 1, 1, 3);
    assert!(issues(&confusion_data, &confusion_request()).is_empty());
    let same_predicted = MethodRequest::new(CONFUSION_URI, "ds-1")
        .with_role("outcome", &["outcome"])
        .with_role("predicted", &["outcome"]);
    assert!(!issues(&confusion_data, &same_predicted).is_empty());
}
