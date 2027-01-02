//! Tests for linear and quadratic discriminant analysis (C-112, C-214).

use proptest::prelude::*;
use stat_contract::{MethodRequest, MethodResult};
use stat_data::testing::DatasetBuilder;

use stat_methods_basics::discriminant::{Priors, qda};

use crate::{assert_close, dataset, issues, numbers, run, table, try_run};

const LDA_URI: &str = "general.discriminant.lda";

fn small() -> stat_data::Dataset {
    dataset(
        DatasetBuilder::new()
            .numeric("x", &[0.0, 1.0, 2.0, 10.0, 11.0, 12.0])
            .numeric("y", &[0.0, 2.0, 1.0, 0.0, 2.0, 1.0])
            .numeric("g", &[1.0, 1.0, 1.0, 2.0, 2.0, 2.0]),
    )
}

fn small_request() -> MethodRequest {
    MethodRequest::new(LDA_URI, "ds-1")
        .with_role("variables", &["x", "y"])
        .with_role("grouping", &["g"])
}

fn cell(result: &MethodResult, table_id: &str, key: &str, row: usize) -> f64 {
    numbers(table(result, table_id), key)[row]
}

#[test]
fn counts_used_and_missing() {
    let output = run(&small(), &small_request());
    assert_eq!(cell(&output, "cases", "n", 0), 6.0);
    assert_eq!(cell(&output, "cases", "missing", 0), 0.0);
}

#[test]
fn group_means_and_priors() {
    let output = run(&small(), &small_request());
    assert_eq!(numbers(table(&output, "means"), "x").len(), 2);
    assert_eq!(cell(&output, "means", "x", 0), 1.0);
    assert_eq!(cell(&output, "means", "y", 0), 1.0);
    assert_eq!(cell(&output, "means", "x", 1), 11.0);
    assert_eq!(cell(&output, "means", "prior", 0), 0.5);
    assert_eq!(cell(&output, "means", "n", 1), 3.0);
}

#[test]
fn root_is_separating_direction() {
    let output = run(&small(), &small_request());
    assert_eq!(numbers(table(&output, "roots"), "eigenvalue").len(), 1);
    assert_eq!(cell(&output, "roots", "proportion", 0), 1.0);
    assert!(cell(&output, "roots", "eigenvalue", 0) > 0.0);
    assert_eq!(
        numbers(table(&output, "coefficients"), "discriminant_1").len(),
        2
    );
    // x carries the separation; y does not differ by group.
    assert!(
        cell(&output, "coefficients", "discriminant_1", 0).abs()
            > cell(&output, "coefficients", "discriminant_1", 1).abs()
    );
}

#[test]
fn classifies_training_cases() {
    let output = run(&small(), &small_request());
    assert_eq!(cell(&output, "summary", "correct", 0), 6.0);
    assert_eq!(cell(&output, "summary", "accuracy", 0), 1.0);
    assert_eq!(cell(&output, "confusion", "group_1", 0), 3.0);
    assert_eq!(cell(&output, "confusion", "group_2", 0), 0.0);
    assert_eq!(cell(&output, "confusion", "group_2", 1), 3.0);
}

#[test]
fn equal_priors_on_balanced_data_match_proportional() {
    let output = run(&small(), &small_request());
    let equal = run(&small(), &small_request().with_option("priors", "equal"));
    assert_eq!(
        cell(&equal, "means", "prior", 0),
        cell(&output, "means", "prior", 0)
    );
    assert_eq!(cell(&equal, "summary", "correct", 0), 6.0);
}

#[test]
fn proportional_priors_reflect_group_sizes() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric("x", &[0.0, 1.0, 2.0, 3.0, 10.0])
            .numeric("y", &[0.0, 2.0, 1.0, 3.0, 0.0])
            .numeric("g", &[1.0, 1.0, 1.0, 1.0, 2.0]),
    );
    let output = run(&data, &small_request());
    assert!((cell(&output, "means", "prior", 0) - 0.8).abs() < 1e-12);
    assert!((cell(&output, "means", "prior", 1) - 0.2).abs() < 1e-12);
}

const SEPAL_LENGTH: [f64; 150] = [
    5.1, 4.9, 4.7, 4.6, 5.0, 5.4, 4.6, 5.0, 4.4, 4.9, 5.4, 4.8, 4.8, 4.3, 5.8, 5.7, 5.4, 5.1, 5.7,
    5.1, 5.4, 5.1, 4.6, 5.1, 4.8, 5.0, 5.0, 5.2, 5.2, 4.7, 4.8, 5.4, 5.2, 5.5, 4.9, 5.0, 5.5, 4.9,
    4.4, 5.1, 5.0, 4.5, 4.4, 5.0, 5.1, 4.8, 5.1, 4.6, 5.3, 5.0, 7.0, 6.4, 6.9, 5.5, 6.5, 5.7, 6.3,
    4.9, 6.6, 5.2, 5.0, 5.9, 6.0, 6.1, 5.6, 6.7, 5.6, 5.8, 6.2, 5.6, 5.9, 6.1, 6.3, 6.1, 6.4, 6.6,
    6.8, 6.7, 6.0, 5.7, 5.5, 5.5, 5.8, 6.0, 5.4, 6.0, 6.7, 6.3, 5.6, 5.5, 5.5, 6.1, 5.8, 5.0, 5.6,
    5.7, 5.7, 6.2, 5.1, 5.7, 6.3, 5.8, 7.1, 6.3, 6.5, 7.6, 4.9, 7.3, 6.7, 7.2, 6.5, 6.4, 6.8, 5.7,
    5.8, 6.4, 6.5, 7.7, 7.7, 6.0, 6.9, 5.6, 7.7, 6.3, 6.7, 7.2, 6.2, 6.1, 6.4, 7.2, 7.4, 7.9, 6.4,
    6.3, 6.1, 7.7, 6.3, 6.4, 6.0, 6.9, 6.7, 6.9, 5.8, 6.8, 6.7, 6.7, 6.3, 6.5, 6.2, 5.9,
];
const SEPAL_WIDTH: [f64; 150] = [
    3.5, 3.0, 3.2, 3.1, 3.6, 3.9, 3.4, 3.4, 2.9, 3.1, 3.7, 3.4, 3.0, 3.0, 4.0, 4.4, 3.9, 3.5, 3.8,
    3.8, 3.4, 3.7, 3.6, 3.3, 3.4, 3.0, 3.4, 3.5, 3.4, 3.2, 3.1, 3.4, 4.1, 4.2, 3.1, 3.2, 3.5, 3.6,
    3.0, 3.4, 3.5, 2.3, 3.2, 3.5, 3.8, 3.0, 3.8, 3.2, 3.7, 3.3, 3.2, 3.2, 3.1, 2.3, 2.8, 2.8, 3.3,
    2.4, 2.9, 2.7, 2.0, 3.0, 2.2, 2.9, 2.9, 3.1, 3.0, 2.7, 2.2, 2.5, 3.2, 2.8, 2.5, 2.8, 2.9, 3.0,
    2.8, 3.0, 2.9, 2.6, 2.4, 2.4, 2.7, 2.7, 3.0, 3.4, 3.1, 2.3, 3.0, 2.5, 2.6, 3.0, 2.6, 2.3, 2.7,
    3.0, 2.9, 2.9, 2.5, 2.8, 3.3, 2.7, 3.0, 2.9, 3.0, 3.0, 2.5, 2.9, 2.5, 3.6, 3.2, 2.7, 3.0, 2.5,
    2.8, 3.2, 3.0, 3.8, 2.6, 2.2, 3.2, 2.8, 2.8, 2.7, 3.3, 3.2, 2.8, 3.0, 2.8, 3.0, 2.8, 3.8, 2.8,
    2.8, 2.6, 3.0, 3.4, 3.1, 3.0, 3.1, 3.1, 3.1, 2.7, 3.2, 3.3, 3.0, 2.5, 3.0, 3.4, 3.0,
];
const PETAL_LENGTH: [f64; 150] = [
    1.4, 1.4, 1.3, 1.5, 1.4, 1.7, 1.4, 1.5, 1.4, 1.5, 1.5, 1.6, 1.4, 1.1, 1.2, 1.5, 1.3, 1.4, 1.7,
    1.5, 1.7, 1.5, 1.0, 1.7, 1.9, 1.6, 1.6, 1.5, 1.4, 1.6, 1.6, 1.5, 1.5, 1.4, 1.5, 1.2, 1.3, 1.4,
    1.3, 1.5, 1.3, 1.3, 1.3, 1.6, 1.9, 1.4, 1.6, 1.4, 1.5, 1.4, 4.7, 4.5, 4.9, 4.0, 4.6, 4.5, 4.7,
    3.3, 4.6, 3.9, 3.5, 4.2, 4.0, 4.7, 3.6, 4.4, 4.5, 4.1, 4.5, 3.9, 4.8, 4.0, 4.9, 4.7, 4.3, 4.4,
    4.8, 5.0, 4.5, 3.5, 3.8, 3.7, 3.9, 5.1, 4.5, 4.5, 4.7, 4.4, 4.1, 4.0, 4.4, 4.6, 4.0, 3.3, 4.2,
    4.2, 4.2, 4.3, 3.0, 4.1, 6.0, 5.1, 5.9, 5.6, 5.8, 6.6, 4.5, 6.3, 5.8, 6.1, 5.1, 5.3, 5.5, 5.0,
    5.1, 5.3, 5.5, 6.7, 6.9, 5.0, 5.7, 4.9, 6.7, 4.9, 5.7, 6.0, 4.8, 4.9, 5.6, 5.8, 6.1, 6.4, 5.6,
    5.1, 5.6, 6.1, 5.6, 5.5, 4.8, 5.4, 5.6, 5.1, 5.1, 5.9, 5.7, 5.2, 5.0, 5.2, 5.4, 5.1,
];
const PETAL_WIDTH: [f64; 150] = [
    0.2, 0.2, 0.2, 0.2, 0.2, 0.4, 0.3, 0.2, 0.2, 0.1, 0.2, 0.2, 0.1, 0.1, 0.2, 0.4, 0.4, 0.3, 0.3,
    0.3, 0.2, 0.4, 0.2, 0.5, 0.2, 0.2, 0.4, 0.2, 0.2, 0.2, 0.2, 0.4, 0.1, 0.2, 0.2, 0.2, 0.2, 0.1,
    0.2, 0.2, 0.3, 0.3, 0.2, 0.6, 0.4, 0.3, 0.2, 0.2, 0.2, 0.2, 1.4, 1.5, 1.5, 1.3, 1.5, 1.3, 1.6,
    1.0, 1.3, 1.4, 1.0, 1.5, 1.0, 1.4, 1.3, 1.4, 1.5, 1.0, 1.5, 1.1, 1.8, 1.3, 1.5, 1.2, 1.3, 1.4,
    1.4, 1.7, 1.5, 1.0, 1.1, 1.0, 1.2, 1.6, 1.5, 1.6, 1.5, 1.3, 1.3, 1.3, 1.2, 1.4, 1.2, 1.0, 1.3,
    1.2, 1.3, 1.3, 1.1, 1.3, 2.5, 1.9, 2.1, 1.8, 2.2, 2.1, 1.7, 1.8, 1.8, 2.5, 2.0, 1.9, 2.1, 2.0,
    2.4, 2.3, 1.8, 2.2, 2.3, 1.5, 2.3, 2.0, 2.0, 1.8, 2.1, 1.8, 1.8, 1.8, 2.1, 1.6, 1.9, 2.0, 2.2,
    1.5, 1.4, 2.3, 2.4, 1.8, 1.8, 2.1, 2.4, 2.3, 1.9, 2.3, 2.5, 2.3, 1.9, 2.0, 2.3, 1.8,
];
const SPECIES_CODES: [f64; 150] = [
    1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0,
    1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0,
    1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0,
    2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0,
    2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0,
    2.0, 2.0, 2.0, 2.0, 2.0, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0,
    3.0, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0,
    3.0, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0, 3.0,
];

fn iris() -> stat_data::Dataset {
    dataset(
        DatasetBuilder::new()
            .numeric("sepal_length", &SEPAL_LENGTH)
            .numeric("sepal_width", &SEPAL_WIDTH)
            .numeric("petal_length", &PETAL_LENGTH)
            .numeric("petal_width", &PETAL_WIDTH)
            .numeric("species", &SPECIES_CODES),
    )
}

fn iris_request() -> MethodRequest {
    MethodRequest::new(LDA_URI, "ds-1")
        .with_role(
            "variables",
            &["sepal_length", "sepal_width", "petal_length", "petal_width"],
        )
        .with_role("grouping", &["species"])
}

#[test]
fn iris_means_match_printed_values() {
    let output = run(&iris(), &iris_request());
    assert_eq!(cell(&output, "cases", "n", 0), 150.0);
    // Group means printed by MASS lda on iris (three species, 50 each).
    let expected: [[f64; 4]; 3] = [
        [5.006, 3.428, 1.462, 0.246],
        [5.936, 2.770, 4.260, 1.326],
        [6.588, 2.974, 5.552, 2.026],
    ];
    let names = ["sepal_length", "sepal_width", "petal_length", "petal_width"];
    for (g, row) in expected.iter().enumerate() {
        for (k, mean) in row.iter().enumerate() {
            assert!(
                (cell(&output, "means", names[k], g) - mean).abs() < 1e-9,
                "group {g} {}",
                names[k]
            );
        }
        assert!((cell(&output, "means", "prior", g) - 1.0 / 3.0).abs() < 1e-12);
        assert_eq!(cell(&output, "means", "n", g), 50.0);
    }
}

#[test]
fn iris_coefficients_match_printed_scaling() {
    let output = run(&iris(), &iris_request());
    // MASS scaling coefficients on iris (to 7 printed digits). The sign
    // convention of this implementation (documented in the spec) makes the
    // largest-absolute coefficient of each discriminant positive, so LD1 is
    // the negative of the printed MASS column.
    let expected: [[f64; 2]; 4] = [
        [-0.8293776, 0.02410215],
        [-1.5344731, 2.16452123],
        [2.2012117, -0.93192121],
        [2.8104603, 2.83918785],
    ];
    let names = ["sepal_length", "sepal_width", "petal_length", "petal_width"];
    for (k, row) in expected.iter().enumerate() {
        for (j, &expected_value) in row.iter().enumerate() {
            let key = format!("discriminant_{}", j + 1);
            assert!(
                (cell(&output, "coefficients", &key, k) - expected_value).abs() < 1e-6,
                "{}{}",
                names[k],
                key
            );
        }
    }
    let roots = table(&output, "roots");
    assert_eq!(numbers(roots, "eigenvalue").len(), 2);
    assert!((cell(&output, "roots", "proportion", 0) - 0.9912).abs() < 5e-4);
    assert!((cell(&output, "roots", "proportion", 1) - 0.0088).abs() < 5e-4);
    assert!((cell(&output, "roots", "cumulative", 1) - 1.0).abs() < 1e-12);
}

#[test]
fn iris_classification_agrees_with_printed_fit() {
    let output = run(&iris(), &iris_request());
    // Resubstitution: 147 of 150 iris cases land in their own species under
    // the printed MASS fit (setosa 50/50, versicolor 48/50, virginica 49/50).
    assert_eq!(cell(&output, "summary", "correct", 0), 147.0);
    assert!((cell(&output, "summary", "accuracy", 0) - 0.98).abs() < 1e-12);
    assert_eq!(cell(&output, "confusion", "group_1", 0), 50.0);
    assert_eq!(cell(&output, "confusion", "group_2", 1), 48.0);
    assert_eq!(cell(&output, "confusion", "group_3", 1), 2.0);
    assert_eq!(cell(&output, "confusion", "group_2", 2), 1.0);
    assert_eq!(cell(&output, "confusion", "group_3", 2), 49.0);
}

#[test]
fn missing_cases_are_excluded_and_counted() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric("sl", &[5.1, f64::NAN, 4.7, 4.4, 6.0, 6.3])
            .numeric("sw", &[3.5, 3.0, 3.2, 3.0, 3.3, 3.1])
            .numeric("g", &[1.0, 1.0, 1.0, 1.0, 2.0, 2.0]),
    );
    let request = MethodRequest::new(LDA_URI, "ds-1")
        .with_role("variables", &["sl", "sw"])
        .with_role("grouping", &["g"]);
    let output = run(&data, &request);
    assert_eq!(cell(&output, "cases", "n", 0), 5.0);
    assert_eq!(cell(&output, "cases", "missing", 0), 1.0);
}

#[test]
fn singular_pooled_covariance_is_undefined() {
    // y = 2x exactly: the pooled covariance is singular.
    let data = dataset(
        DatasetBuilder::new()
            .numeric("x", &[0.0, 1.0, 2.0, 10.0, 11.0, 12.0])
            .numeric("y", &[0.0, 2.0, 4.0, 20.0, 22.0, 24.0])
            .numeric("g", &[1.0, 1.0, 1.0, 2.0, 2.0, 2.0]),
    );
    let output = run(&data, &small_request());
    assert!(cell(&output, "summary", "accuracy", 0).is_nan());
}

#[test]
fn singleton_groups_are_undefined() {
    // N - G = 0: within-group degrees of freedom vanish.
    let data = dataset(
        DatasetBuilder::new()
            .numeric("x", &[0.0, 10.0])
            .numeric("y", &[0.0, 1.0])
            .numeric("g", &[1.0, 2.0]),
    );
    let output = run(&data, &small_request());
    assert!(cell(&output, "summary", "accuracy", 0).is_nan());
}

#[test]
fn invalid_requests_are_reported() {
    let data = small();
    let two_grouping = MethodRequest::new(LDA_URI, "ds-1")
        .with_role("variables", &["x"])
        .with_role("grouping", &["g", "y"]);
    assert!(!issues(&data, &two_grouping).is_empty());
    let repeated = MethodRequest::new(LDA_URI, "ds-1")
        .with_role("variables", &["x", "x"])
        .with_role("grouping", &["g"]);
    assert!(!issues(&data, &repeated).is_empty());
    let grouping_as_predictor = MethodRequest::new(LDA_URI, "ds-1")
        .with_role("variables", &["x", "g"])
        .with_role("grouping", &["g"]);
    assert!(!issues(&data, &grouping_as_predictor).is_empty());
    let no_predictor = MethodRequest::new(LDA_URI, "ds-1").with_role("grouping", &["g"]);
    assert!(!issues(&data, &no_predictor).is_empty());
    let no_grouping = MethodRequest::new(LDA_URI, "ds-1").with_role("variables", &["x"]);
    assert!(!issues(&data, &no_grouping).is_empty());
    let bad_prior = small_request().with_option("priors", "uniform");
    assert!(!issues(&data, &bad_prior).is_empty());
}

#[test]
fn weighted_cases_are_undefined() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric("x", &[0.0, 1.0, 2.0, 10.0, 11.0, 12.0])
            .numeric("y", &[0.0, 2.0, 1.0, 0.0, 2.0, 1.0])
            .numeric("g", &[1.0, 1.0, 1.0, 2.0, 2.0, 2.0])
            .numeric("w", &[2.0, 1.0, 1.0, 1.0, 1.0, 3.0])
            .weight("w"),
    );
    let output = run(&data, &small_request());
    assert!(cell(&output, "summary", "accuracy", 0).is_nan());
}

proptest! {
    #[test]
    fn random_frames_do_not_panic(
        x in proptest::collection::vec(-2.0f64..10.0, 4..=12),
        y in proptest::collection::vec(-2.0f64..10.0, 5..=12),
    ) {
        let n = x.len().min(y.len());
        let x = &x[..n];
        let y = &y[..n];
        let g: Vec<f64> = (0..n).map(|i| if i % 2 == 0 { 1.0 } else { 2.0 }).collect();
        let built = DatasetBuilder::new()
            .numeric("x", x)
            .numeric("y", y)
            .numeric("g", &g)
            .build();
        if let Ok(data) = built {
            let request = MethodRequest::new(LDA_URI, "ds-1")
                .with_role("variables", &["x", "y"])
                .with_role("grouping", &["g"]);
            let _ = try_run(&data, &request);
        }
    }
}

const QDA_URI: &str = "general.discriminant.qda";

fn qda_request() -> MethodRequest {
    MethodRequest::new(QDA_URI, "ds-1")
        .with_role("variables", &["x", "y"])
        .with_role("grouping", &["g"])
}

fn qda_squares() -> stat_data::Dataset {
    dataset(
        DatasetBuilder::new()
            .numeric("x", &[0.0, 2.0, 0.0, 2.0, 8.0, 12.0, 8.0, 12.0])
            .numeric("y", &[0.0, 0.0, 2.0, 2.0, -2.0, -2.0, 2.0, 2.0])
            .numeric("g", &[1.0, 1.0, 1.0, 1.0, 2.0, 2.0, 2.0, 2.0]),
    )
}

/// The kernel on two squares: exact means and group covariances (divisor
/// n_g - 1), perfect resubstitution, as scikit-learn computes them.
#[test]
fn qda_kernel_squares() {
    let rows = vec![
        vec![0.0, 0.0],
        vec![2.0, 0.0],
        vec![0.0, 2.0],
        vec![2.0, 2.0],
        vec![8.0, -2.0],
        vec![12.0, -2.0],
        vec![8.0, 2.0],
        vec![12.0, 2.0],
    ];
    let codes = vec![0, 0, 0, 0, 1, 1, 1, 1];
    let found = qda(&rows, &codes, Priors::Proportional).expect("fit");
    assert_eq!(found.means, vec![vec![1.0, 1.0], vec![10.0, 0.0]]);
    assert_close(found.covariances[0][0][0], 4.0 / 3.0, 1e-12);
    assert_close(found.covariances[1][1][1], 16.0 / 3.0, 1e-12);
    assert!(found.covariances[0][0][1].abs() < 1e-12);
    assert!(found.covariances[1][0][1].abs() < 1e-12);
    assert_eq!(found.predicted, codes);
    // A collinear group has a singular covariance.
    let collinear = vec![
        vec![0.0, 0.0],
        vec![1.0, 1.0],
        vec![2.0, 2.0],
        vec![3.0, 3.0],
        vec![10.0, 0.0],
        vec![12.0, -2.0],
        vec![10.0, 2.0],
        vec![12.0, 2.0],
    ];
    assert!(qda(&collinear, &codes, Priors::Proportional).is_none());
    // A group with one case has no covariance divisor.
    let thin_codes = vec![0, 0, 0, 0, 0, 0, 0, 1];
    assert!(qda(&rows, &thin_codes, Priors::Proportional).is_none());
}

#[test]
fn qda_method_squares() {
    let output = run(&qda_squares(), &qda_request());
    assert_eq!(cell(&output, "cases", "n", 0), 8.0);
    assert_eq!(cell(&output, "means", "x", 0), 1.0);
    assert_eq!(cell(&output, "means", "y", 1), 0.0);
    let covariances = numbers(table(&output, "covariances"), "covariance");
    assert_eq!(covariances.len(), 8);
    assert_close(covariances[0], 4.0 / 3.0, 1e-12);
    assert_close(covariances[4], 16.0 / 3.0, 1e-12);
    assert!(covariances[1].abs() < 1e-12);
    assert_eq!(cell(&output, "summary", "correct", 0), 8.0);
    assert_eq!(cell(&output, "summary", "accuracy", 0), 1.0);
    assert_eq!(cell(&output, "confusion", "group_1", 0), 4.0);
    assert_eq!(cell(&output, "confusion", "group_2", 1), 4.0);
}

/// On iris the quadratic rule resubstitutes 147 of 150 cases (scikit-learn
/// QuadraticDiscriminantAnalysis on the same data), with the printed means.
#[test]
fn qda_iris_classification() {
    let request = MethodRequest::new(QDA_URI, "ds-1")
        .with_role(
            "variables",
            &["sepal_length", "sepal_width", "petal_length", "petal_width"],
        )
        .with_role("grouping", &["species"]);
    let output = run(&iris(), &request);
    assert_eq!(cell(&output, "cases", "n", 0), 150.0);
    assert!((cell(&output, "means", "sepal_length", 0) - 5.006).abs() < 1e-9);
    assert!((cell(&output, "means", "petal_width", 2) - 2.026).abs() < 1e-9);
    assert_eq!(cell(&output, "summary", "correct", 0), 147.0);
    assert!((cell(&output, "summary", "accuracy", 0) - 0.98).abs() < 1e-12);
    assert_eq!(cell(&output, "confusion", "group_1", 0), 50.0);
    assert_eq!(cell(&output, "confusion", "group_2", 1), 48.0);
    assert_eq!(cell(&output, "confusion", "group_3", 1), 2.0);
    assert_eq!(cell(&output, "confusion", "group_2", 2), 1.0);
    assert_eq!(cell(&output, "confusion", "group_3", 2), 49.0);
}

#[test]
fn qda_undefined_cases() {
    // A singleton group has no covariance divisor.
    let thin = dataset(
        DatasetBuilder::new()
            .numeric("x", &[0.0, 1.0, 2.0, 10.0])
            .numeric("y", &[0.0, 2.0, 1.0, 0.0])
            .numeric("g", &[1.0, 1.0, 1.0, 2.0]),
    );
    let output = run(&thin, &qda_request());
    assert!(cell(&output, "summary", "correct", 0).is_nan());
    assert!(
        numbers(table(&output, "covariances"), "covariance")
            .iter()
            .all(|value| value.is_nan())
    );
    // A collinear group has a singular covariance matrix.
    let singular = dataset(
        DatasetBuilder::new()
            .numeric("x", &[0.0, 2.0, 0.0, 2.0, 10.0, 11.0, 12.0])
            .numeric("y", &[0.0, 0.0, 2.0, 2.0, 0.0, 1.0, 2.0])
            .numeric("g", &[1.0, 1.0, 1.0, 1.0, 2.0, 2.0, 2.0]),
    );
    let output = run(&singular, &qda_request());
    assert!(cell(&output, "summary", "correct", 0).is_nan());
}
