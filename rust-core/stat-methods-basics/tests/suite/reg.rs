//! Tests for regression and diagnostics (C-113).

use stat_contract::{MethodRequest, MethodResult};
use stat_data::testing::DatasetBuilder;
use stat_math::summation::sum;

use crate::{dataset, issues, numbers, run, table, texts};

const OLS_URI: &str = "general.reg.ols";
const INFLUENCE_URI: &str = "general.reg.influence_diagnostics";
const COLLINEARITY_URI: &str = "general.reg.multicollinearity_diagnostics";
const LOGIT_BINARY_URI: &str = "general.reg.logit_binary";
const LOGIT_MULTINOMIAL_URI: &str = "general.reg.logit_multinomial";
const ORDINAL_URI: &str = "general.reg.ordinal";

fn cell(result: &MethodResult, table_id: &str, key: &str, row: usize) -> f64 {
    numbers(table(result, table_id), key)[row]
}

fn close(actual: f64, expected: f64, tolerance: f64) -> bool {
    (actual - expected).abs() <= tolerance
}

/// The small OLS fixture of the specification: y = 1 + 2 x1 - 0.5 x2 + noise.
fn small_data() -> stat_data::Dataset {
    dataset(
        DatasetBuilder::new()
            .numeric("x1", &[0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0])
            .numeric("x2", &[1.0, 0.0, 2.0, 1.0, 0.0, 2.0, 1.0, 3.0])
            .numeric("y", &[0.8, 2.8, 4.1, 6.5, 8.9, 10.2, 12.2, 13.6]),
    )
}

fn ols_request() -> MethodRequest {
    MethodRequest::new(OLS_URI, "ds-1")
        .with_role("response", &["y"])
        .with_role("predictors", &["x1", "x2"])
}

#[test]
fn ols_small_fixture_values() {
    let output = run(&small_data(), &ols_request());
    let estimates = numbers(table(&output, "coefficients"), "estimate");
    assert_eq!(estimates.len(), 3);
    assert!(close(estimates[0], 0.99743590, 1e-6), "{estimates:?}");
    assert!(close(estimates[1], 1.94294872, 1e-6));
    assert!(close(estimates[2], -0.32820513, 1e-6));
    let errors = numbers(table(&output, "coefficients"), "se");
    assert!(close(errors[0], 0.09943628, 1e-6));
    assert!(close(errors[1], 0.02620376, 1e-6));
    assert!(close(errors[2], 0.06200942, 1e-6));
    assert!(close(
        cell(&output, "summary", "r_squared", 0),
        0.999276192,
        1e-6
    ));
    assert!(close(
        cell(&output, "summary", "adjusted_r_squared", 0),
        0.998986669,
        1e-6
    ));
    assert!(close(
        cell(&output, "summary", "rss", 0),
        0.10711538461538442,
        1e-9
    ));
    assert!(close(
        cell(&output, "summary", "sigma", 0),
        0.1463662424299978,
        1e-9
    ));
    assert_eq!(cell(&output, "summary", "df_residual", 0), 5.0);
    assert_eq!(cell(&output, "cases", "n", 0), 8.0);
    assert_eq!(cell(&output, "cases", "missing", 0), 0.0);
}

#[test]
fn ols_no_intercept_uncentred_r_squared() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric("x1", &[1.0, 2.0, 3.0, 4.0, 5.0])
            .numeric("y", &[2.0, 4.0, 6.0, 8.0, 10.0]),
    );
    let request = MethodRequest::new(OLS_URI, "ds-1")
        .with_role("response", &["y"])
        .with_role("predictors", &["x1"])
        .with_option("intercept", false);
    let output = run(&data, &request);
    let estimates = numbers(table(&output, "coefficients"), "estimate");
    assert_eq!(estimates.len(), 1);
    assert!(close(estimates[0], 2.0, 1e-12));
    assert!(close(cell(&output, "summary", "r_squared", 0), 1.0, 1e-12));
}

#[test]
fn ols_aliased_column_is_undefined() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric("x1", &[0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0])
            .numeric("x2", &[0.0, 2.0, 4.0, 6.0, 8.0, 10.0, 12.0, 14.0])
            .numeric("y", &[0.8, 2.8, 4.1, 6.5, 8.9, 10.2, 12.2, 13.6]),
    );
    let output = run(&data, &ols_request());
    let estimates = numbers(table(&output, "coefficients"), "estimate");
    assert!(estimates[0].is_finite());
    assert!(estimates[1].is_finite());
    assert!(estimates[2].is_nan());
}

#[test]
fn ols_missing_cases_are_excluded() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric("x1", &[0.0, 1.0, f64::NAN, 3.0, 4.0, 5.0, 6.0, 7.0])
            .numeric("x2", &[1.0, 0.0, 2.0, 1.0, 0.0, 2.0, 1.0, 3.0])
            .numeric("y", &[0.8, 2.8, 4.1, 6.5, 8.9, 10.2, 12.2, 13.6]),
    );
    let output = run(&data, &ols_request());
    assert_eq!(cell(&output, "cases", "n", 0), 7.0);
    assert_eq!(cell(&output, "cases", "missing", 0), 1.0);
    assert_eq!(numbers(table(&output, "residuals"), "residual").len(), 7);
}

#[test]
fn ols_weighted_cases_are_undefined() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric("x1", &[0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0])
            .numeric("x2", &[1.0, 0.0, 2.0, 1.0, 0.0, 2.0, 1.0, 3.0])
            .numeric("y", &[0.8, 2.8, 4.1, 6.5, 8.9, 10.2, 12.2, 13.6])
            .numeric("w", &[2.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 3.0])
            .weight("w"),
    );
    let output = run(&data, &ols_request());
    for estimate in numbers(table(&output, "coefficients"), "estimate") {
        assert!(estimate.is_nan());
    }
}

/// The mtcars data of the published anchors (R datasets, also in
/// `docs/literature/reg.md`).
const MPG: [f64; 32] = [
    21.0, 21.0, 22.8, 21.4, 18.7, 18.1, 14.3, 24.4, 22.8, 19.2, 17.8, 16.4, 17.3, 15.2, 10.4, 10.4,
    14.7, 32.4, 30.4, 33.9, 21.5, 15.5, 15.2, 13.3, 19.2, 27.3, 26.0, 30.4, 15.8, 19.7, 15.0, 21.4,
];
const WT: [f64; 32] = [
    2.62, 2.875, 2.32, 3.215, 3.44, 3.46, 3.57, 3.19, 3.15, 3.44, 3.44, 4.07, 3.73, 3.78, 5.25,
    5.424, 5.345, 2.2, 1.615, 1.835, 2.465, 3.52, 3.435, 3.84, 3.845, 1.935, 2.14, 1.513, 3.17,
    2.77, 3.57, 2.78,
];
const HP: [f64; 32] = [
    110.0, 110.0, 93.0, 110.0, 175.0, 105.0, 245.0, 62.0, 95.0, 123.0, 123.0, 180.0, 180.0, 180.0,
    205.0, 215.0, 230.0, 66.0, 52.0, 65.0, 97.0, 150.0, 150.0, 245.0, 175.0, 66.0, 91.0, 113.0,
    264.0, 175.0, 335.0, 109.0,
];
const DISP: [f64; 32] = [
    160.0, 160.0, 108.0, 258.0, 360.0, 225.0, 360.0, 146.7, 140.8, 167.6, 167.6, 275.8, 275.8,
    275.8, 472.0, 460.0, 440.0, 78.7, 75.7, 71.1, 120.1, 318.0, 304.0, 350.0, 400.0, 79.0, 120.3,
    95.1, 351.0, 145.0, 301.0, 121.0,
];
const AM: [f64; 32] = [
    1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0,
    1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0,
];

fn mtcars() -> stat_data::Dataset {
    dataset(
        DatasetBuilder::new()
            .numeric("mpg", &MPG)
            .numeric("wt", &WT)
            .numeric("hp", &HP)
            .numeric("disp", &DISP)
            .numeric("am", &AM)
            .value_labels(&[(0.0, "Automatic"), (1.0, "Manual")]),
    )
}

#[test]
fn ols_published_mtcars_anchor() {
    let request = MethodRequest::new(OLS_URI, "ds-1")
        .with_role("response", &["mpg"])
        .with_role("predictors", &["wt", "hp"]);
    let output = run(&mtcars(), &request);
    let estimates = numbers(table(&output, "coefficients"), "estimate");
    assert!(close(estimates[0], 37.22727012, 1e-6), "{estimates:?}");
    assert!(close(estimates[1], -3.87783074, 1e-6));
    assert!(close(estimates[2], -0.03177295, 1e-6));
    let errors = numbers(table(&output, "coefficients"), "se");
    assert!(close(errors[0], 1.59878754, 1e-6));
    assert!(close(errors[1], 0.63273349, 1e-6));
    assert!(close(errors[2], 0.00902971, 1e-6));
    assert!(close(
        cell(&output, "summary", "r_squared", 0),
        0.8267854519,
        1e-8
    ));
    assert!(close(
        cell(&output, "summary", "sigma", 0),
        2.593411777,
        1e-8
    ));
    let f_stat = cell(&output, "summary", "f_statistic", 0);
    assert!(close(f_stat, 69.21121339, 1e-6));
    let f_p = cell(&output, "summary", "f_p_value", 0);
    assert!((f_p / 9.109054385e-12 - 1.0).abs() < 1e-4, "{f_p}");
}

#[test]
fn influence_mtcars_anchor() {
    let request = MethodRequest::new(INFLUENCE_URI, "ds-1")
        .with_role("response", &["mpg"])
        .with_role("predictors", &["wt", "hp"]);
    let output = run(&mtcars(), &request);
    let hats = numbers(table(&output, "diagnostics"), "leverage");
    assert_eq!(hats.len(), 32);
    assert!(close(hats[0], 0.04427691, 1e-7), "{hats:?}");
    assert!(close(hats[1], 0.04048669, 1e-7));
    assert!(close(hats[2], 0.06020097, 1e-7));
    assert!(close(sum(&hats), 3.0, 1e-9));
    let studentized = numbers(table(&output, "diagnostics"), "studentized");
    assert!(close(studentized[0], -1.01511928, 1e-6));
    assert!(close(studentized[1], -0.61663091, 1e-6));
    assert!(close(studentized[2], -0.98422728, 1e-6));
    assert!(close(studentized[3], 0.05240355, 1e-6));
    assert!(close(studentized[4], 0.14395389, 1e-6));
    let cooks = numbers(table(&output, "diagnostics"), "cooks_distance");
    assert!(close(cooks[0], 0.0158965233, 1e-8));
    assert!(close(cooks[1], 0.00546477876, 1e-8));
    assert!(close(cooks[2], 0.0207065144, 1e-8));
    assert!(close(cooks[16], 0.4236109016240524, 1e-9), "{}", cooks[16]);
    assert!(close(hats[16], 0.18648720888572493, 1e-9));
    let maximum = cooks
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.partial_cmp(b.1).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(index, _)| index);
    assert_eq!(maximum, Some(16));
}

#[test]
fn logit_binary_published_mtcars_anchor() {
    let request = MethodRequest::new(LOGIT_BINARY_URI, "ds-1")
        .with_role("response", &["am"])
        .with_role("predictors", &["disp", "hp"]);
    let output = run(&mtcars(), &request);
    let estimates = numbers(table(&output, "coefficients"), "estimate");
    assert_eq!(estimates.len(), 3);
    assert!(close(estimates[0], 1.40342203, 2e-6), "{estimates:?}");
    assert!(close(estimates[1], -0.09517972, 2e-6));
    assert!(close(estimates[2], 0.12170173, 2e-6));
    let errors = numbers(table(&output, "coefficients"), "se");
    assert!(close(errors[0], 1.36756814, 2e-6), "{errors:?}");
    assert!(close(errors[1], 0.04800304, 2e-6));
    assert!(close(errors[2], 0.06777347, 2e-6));
    let events = texts(table(&output, "coefficients"), "event");
    assert!(events.iter().all(|event| *event == "Manual"), "{events:?}");
    assert!(close(
        cell(&output, "summary", "loglik", 0),
        -8.356463952031588,
        1e-7
    ));
    assert!(close(
        cell(&output, "summary", "null_loglik", 0),
        -21.614866638844596,
        1e-9
    ));
    assert!(close(
        cell(&output, "summary", "aic", 0),
        22.712927904063175,
        1e-7
    ));
    assert!(close(
        cell(&output, "summary", "mcfadden", 0),
        0.6133927591755766,
        1e-9
    ));
    let fitted = numbers(table(&output, "cases_rows"), "fitted");
    assert_eq!(fitted.len(), 32);
    assert!(fitted.iter().all(|&p| (0.0..=1.0).contains(&p)));
    let odds = numbers(table(&output, "coefficients"), "odds");
    assert!(close(odds[0], libm::exp(estimates[0]), 1e-9));
}

/// The recorded three-class fixture of the specification (rng 42, centres
/// (0,0), (1.6,0.4), (0.4,1.9), sd 1.1, 12 cases per class).
const SYNTH_X1: [f64; 36] = [
    0.335189, 0.825496, -2.146139, 0.140624, -0.018481, 0.967338, 0.072634, 0.51426, 0.405626,
    0.966295, -0.203349, 1.344795, 1.128839, 2.18554, 2.054006, 3.955812, 1.036533, 2.277577,
    1.474658, 0.693071, 2.41758, 0.867939, 1.728354, 2.558572, 1.146805, 0.718031, -1.202871,
    -0.11741, 0.097344, -0.552414, -1.451157, 0.579028, 1.182349, 0.016402, 1.343773, -1.003255,
];
const SYNTH_X2: [f64; 36] = [
    -1.143983, 1.034621, -1.432397, -0.347867, -0.938348, 0.855571, 1.239965, -0.945222, -1.054771,
    -0.054919, -0.749022, -0.169982, 0.012653, 0.801988, 0.873903, -0.047057, -0.49515, 1.64187,
    -0.524172, 1.115652, 0.99747, 0.655377, 0.640557, 0.645955, 1.974337, 2.594417, 1.548362,
    1.197234, 3.544435, 2.965106, 1.531626, 2.544845, 2.772682, 1.391413, 1.689565, 0.653384,
];
const SYNTH_Y: [f64; 36] = [
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0,
    1.0, 1.0, 1.0, 1.0, 1.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0, 2.0,
];

fn synthetic() -> stat_data::Dataset {
    dataset(
        DatasetBuilder::new()
            .numeric("x1", &SYNTH_X1)
            .numeric("x2", &SYNTH_X2)
            .numeric("y", &SYNTH_Y)
            .value_labels(&[(0.0, "Alpha"), (1.0, "Beta"), (2.0, "Gamma")]),
    )
}

#[test]
fn logit_multinomial_synthetic_anchor() {
    let request = MethodRequest::new(LOGIT_MULTINOMIAL_URI, "ds-1")
        .with_role("response", &["y"])
        .with_role("predictors", &["x1", "x2"]);
    let output = run(&synthetic(), &request);
    let estimates = numbers(table(&output, "coefficients"), "estimate");
    assert_eq!(estimates.len(), 6);
    let expected = [
        -3.414324, 3.236752, 0.247241, -9.401905, -3.519185, 9.356535,
    ];
    for (actual, want) in estimates.iter().zip(&expected) {
        assert!(close(*actual, *want, 1e-5), "{actual} vs {want}");
    }
    let errors = numbers(table(&output, "coefficients"), "se");
    let expected_se = [1.637628, 1.537873, 0.844792, 6.620657, 2.657483, 6.003241];
    for (actual, want) in errors.iter().zip(&expected_se) {
        assert!(close(*actual, *want, 1e-4), "{actual} vs {want}");
    }
    let categories = texts(table(&output, "coefficients"), "category");
    assert_eq!(categories[0], "Beta");
    assert_eq!(categories[3], "Gamma");
    assert!(close(
        cell(&output, "summary", "loglik", 0),
        -10.958786649636734,
        1e-7
    ));
    assert!(close(
        cell(&output, "summary", "aic", 0),
        33.91757329927347,
        1e-6
    ));
    assert!(close(
        cell(&output, "summary", "mcfadden", 0),
        0.7229134032018375,
        1e-9
    ));
    let first = numbers(table(&output, "probabilities"), "p_0");
    assert!(close(first[0], 0.931645185, 1e-6), "{}", first[0]);
    let second = numbers(table(&output, "probabilities"), "p_1");
    assert!(close(second[0], 0.0683548142, 1e-6));
    let third = numbers(table(&output, "probabilities"), "p_2");
    assert!(close(third[35], 0.559872, 1e-5), "{}", third[35]);
    assert!(close(first[35], 0.43946734, 1e-6));
}

#[test]
fn ordinal_synthetic_anchor() {
    let request = MethodRequest::new(ORDINAL_URI, "ds-1")
        .with_role("response", &["y"])
        .with_role("predictors", &["x1", "x2"]);
    let output = run(&synthetic(), &request);
    let estimates = numbers(table(&output, "coefficients"), "estimate");
    assert_eq!(estimates.len(), 2);
    assert!(close(estimates[0], -0.204829, 1e-5), "{estimates:?}");
    assert!(close(estimates[1], 2.167937, 1e-5));
    let errors = numbers(table(&output, "coefficients"), "se");
    assert!(close(errors[0], 0.320548, 5e-4), "{errors:?}");
    assert!(close(errors[1], 0.52977, 5e-4));
    let thresholds = numbers(table(&output, "thresholds"), "estimate");
    assert_eq!(thresholds.len(), 2);
    assert!(close(thresholds[0], -0.197082, 1e-5), "{thresholds:?}");
    assert!(close(thresholds[1], 2.695163, 1e-5));
    assert!(thresholds[1] > thresholds[0]);
    let threshold_se = numbers(table(&output, "thresholds"), "se");
    assert!(close(threshold_se[0], 0.625096, 5e-4));
    assert!(close(threshold_se[1], 0.788074, 5e-4));
    assert!(close(
        cell(&output, "summary", "loglik", 0),
        -23.42267635905397,
        1e-7
    ));
    assert!(close(
        cell(&output, "summary", "mcfadden", 0),
        0.40777114403900006,
        1e-9
    ));
    let first = numbers(table(&output, "probabilities"), "p_0");
    assert!(close(first[0], 0.913066, 1e-5), "{}", first[0]);
    let second = numbers(table(&output, "probabilities"), "p_1");
    assert!(close(second[35], 0.605655, 1e-5), "{}", second[35]);
}

#[test]
fn logit_singular_design_is_undefined() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric("x1", &[0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0])
            .numeric("x2", &[0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0])
            .numeric("y", &[0.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0])
            .value_labels(&[(0.0, "No"), (1.0, "Yes")]),
    );
    let request = MethodRequest::new(LOGIT_BINARY_URI, "ds-1")
        .with_role("response", &["y"])
        .with_role("predictors", &["x1", "x2"]);
    let output = run(&data, &request);
    for estimate in numbers(table(&output, "coefficients"), "estimate") {
        assert!(estimate.is_nan());
    }
}

#[test]
fn multinomial_needs_three_categories() {
    let request = MethodRequest::new(LOGIT_MULTINOMIAL_URI, "ds-1")
        .with_role("response", &["am"])
        .with_role("predictors", &["disp", "hp"]);
    let output = run(&mtcars(), &request);
    for estimate in numbers(table(&output, "coefficients"), "estimate") {
        assert!(estimate.is_nan());
    }
}

#[test]
fn multicollinearity_mtcars_anchor() {
    let request =
        MethodRequest::new(COLLINEARITY_URI, "ds-1").with_role("predictors", &["wt", "hp", "disp"]);
    let output = run(&mtcars(), &request);
    let vifs = numbers(table(&output, "vif"), "vif");
    assert!(close(vifs[0], 4.8446175259, 1e-7), "{vifs:?}");
    assert!(close(vifs[1], 2.7366326917, 1e-7));
    assert!(close(vifs[2], 7.3245171504, 1e-7));
    let tolerances = numbers(table(&output, "vif"), "tolerance");
    for (vif, tolerance) in vifs.iter().zip(&tolerances) {
        assert!(close(vif * tolerance, 1.0, 1e-12));
    }
    let eigenvalues = numbers(table(&output, "condition"), "eigenvalue");
    assert!(close(eigenvalues[0], 2.56217668, 1e-6), "{eigenvalues:?}");
    assert!(close(eigenvalues[1], 0.35217753, 1e-6));
    assert!(close(eigenvalues[2], 0.08564579, 1e-6));
    let indices = numbers(table(&output, "condition"), "condition_index");
    assert!(close(indices[0], 1.0, 1e-12));
    assert!(close(indices[1], 2.69726563, 1e-6));
    assert!(close(indices[2], 5.46954913, 1e-6));
    for variable in ["wt", "hp", "disp"] {
        let column = numbers(table(&output, "condition"), variable);
        assert_eq!(column.len(), 3);
    }
    let wt_parts = numbers(table(&output, "condition"), "wt");
    let hp_parts = numbers(table(&output, "condition"), "hp");
    let disp_parts = numbers(table(&output, "condition"), "disp");
    assert!(close(wt_parts[0], 0.33158283, 1e-6), "{wt_parts:?}");
    assert!(close(hp_parts[1], 0.62616727, 1e-6));
    assert!(close(disp_parts[2], 0.60916624, 1e-6));
    for component in 0..3 {
        let total = wt_parts[component] + hp_parts[component] + disp_parts[component];
        assert!(close(total, 1.0, 1e-12));
    }
}

#[test]
fn validation_reports_request_problems() {
    let data = small_data();
    let no_predictors = MethodRequest::new(OLS_URI, "ds-1").with_role("response", &["y"]);
    assert!(!issues(&data, &no_predictors).is_empty());
    let duplicate = MethodRequest::new(OLS_URI, "ds-1")
        .with_role("response", &["y"])
        .with_role("predictors", &["x1", "x1"]);
    assert!(!issues(&data, &duplicate).is_empty());
    let response_as_predictor = MethodRequest::new(OLS_URI, "ds-1")
        .with_role("response", &["y"])
        .with_role("predictors", &["x1", "y"]);
    assert!(!issues(&data, &response_as_predictor).is_empty());
    let no_response = MethodRequest::new(OLS_URI, "ds-1").with_role("predictors", &["x1"]);
    assert!(!issues(&data, &no_response).is_empty());
}

#[test]
fn binary_logit_rejects_three_categories() {
    let request = MethodRequest::new(LOGIT_BINARY_URI, "ds-1")
        .with_role("response", &["y"])
        .with_role("predictors", &["x1", "x2"]);
    assert!(!issues(&synthetic(), &request).is_empty());
}

#[test]
fn ols_split_groups_each_get_a_row() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric("x1", &[0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0])
            .numeric("x2", &[1.0, 0.0, 2.0, 1.0, 0.0, 2.0, 1.0, 3.0])
            .numeric("y", &[0.8, 2.8, 4.1, 6.5, 8.9, 10.2, 12.2, 13.6])
            .numeric("g", &[1.0, 1.0, 1.0, 1.0, 2.0, 2.0, 2.0, 2.0])
            .split(&["g"]),
    );
    let output = run(&data, &ols_request());
    assert_eq!(numbers(table(&output, "summary"), "n").len(), 2);
    assert_eq!(cell(&output, "cases", "n", 0), 4.0);
    assert_eq!(cell(&output, "cases", "n", 1), 4.0);
}
