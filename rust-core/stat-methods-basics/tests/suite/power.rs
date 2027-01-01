//! Power and sample-size planning (C-208), against the independent SciPy 1.17
//! recomputations of `docs/literature/power.md`.

use stat_contract::MethodRequest;
use stat_data::testing::DatasetBuilder;

use crate::{assert_close, assert_printed, dataset, numbers, run, table};

const SAMPLE_SIZE: &str = "general.power.sample_size";
const POWER_ANALYSIS: &str = "general.power.power_analysis";
const TTEST: &str = "general.power.power_ttest";
const ANOVA: &str = "general.power.power_anova";
const PROPORTIONS: &str = "general.power.power_proportions";
const CORRELATION: &str = "general.power.power_correlation";
const REGRESSION: &str = "general.power.power_regression";
const SURVEY: &str = "general.power.sample_size_survey";

fn data() -> stat_data::Dataset {
    dataset(DatasetBuilder::new().numeric("x", &[1.0, 2.0, 3.0, 4.0]))
}

fn request(id: &str) -> MethodRequest {
    MethodRequest::new(id, "ds-1")
}

/// One row of the `power` table at the given options.
fn row(id: &str, request: &MethodRequest) -> stat_contract::Table {
    let result = run(&data(), request);
    let found = table(&result, "power");
    assert_eq!(found.rows.len(), 1);
    found.clone()
}

#[test]
fn z_mean_anchors() {
    let found = row(SAMPLE_SIZE, &request(SAMPLE_SIZE));
    assert_close(numbers(&found, "n_required")[0], 32.0, 1e-12);
    assert_close(numbers(&found, "power_n")[0], 0.781908, 1e-5);
    assert_printed(numbers(&found, "critical")[0], "1.9600");

    let analysis = row(POWER_ANALYSIS, &request(POWER_ANALYSIS));
    assert_close(numbers(&analysis, "n_required")[0], 32.0, 1e-12);

    let at_required = row(
        SAMPLE_SIZE,
        &request(SAMPLE_SIZE).with_option("sample_size", 32_i64),
    );
    assert_close(numbers(&at_required, "power_n")[0], 0.807430, 1e-5);
}

#[test]
fn ttest_anchors() {
    let one = row(TTEST, &request(TTEST));
    assert_close(numbers(&one, "n_required")[0], 34.0, 1e-12);
    assert_close(numbers(&one, "power_n")[0], 0.753965, 1e-5);
    assert_printed(numbers(&one, "critical")[0], "2.0452");

    let two = row(
        TTEST,
        &request(TTEST).with_option("design", "two_samples"),
    );
    assert_close(numbers(&two, "n_required")[0], 64.0, 1e-12);
    assert_close(numbers(&two, "power_n")[0], 0.477897, 1e-5);
    assert_printed(numbers(&two, "critical")[0], "2.0017");

    let at_required = row(
        TTEST,
        &request(TTEST)
            .with_option("design", "two_samples")
            .with_option("sample_size", 64_i64),
    );
    assert_close(numbers(&at_required, "power_n")[0], 0.801460, 1e-5);
}

#[test]
fn anova_anchor() {
    let found = row(ANOVA, &request(ANOVA));
    assert_close(numbers(&found, "n_required")[0], 158.0, 1e-12);
    assert_close(numbers(&found, "power_n")[0], 0.374431, 1e-5);
    assert_printed(numbers(&found, "critical")[0], "3.1588");
}

#[test]
fn proportions_anchor() {
    let found = row(PROPORTIONS, &request(PROPORTIONS));
    assert_close(numbers(&found, "n_required")[0], 388.0, 1e-12);
    assert_close(numbers(&found, "power_n")[0], 0.205022, 1e-5);
}

#[test]
fn correlation_anchor() {
    let found = row(CORRELATION, &request(CORRELATION));
    assert_close(numbers(&found, "n_required")[0], 85.0, 1e-12);
    assert_printed(numbers(&found, "zeta")[0], "0.3095");

    let at_required = row(
        CORRELATION,
        &request(CORRELATION).with_option("sample_size", 85_i64),
    );
    assert_close(numbers(&at_required, "power_n")[0], 0.800346, 1e-5);
}

#[test]
fn regression_anchor() {
    let found = row(REGRESSION, &request(REGRESSION));
    assert_close(numbers(&found, "n_required")[0], 77.0, 1e-12);
    assert_close(numbers(&found, "power_n")[0], 0.582130, 1e-5);
    assert_printed(numbers(&found, "critical")[0], "2.8068");
}

#[test]
fn survey_anchors() {
    let found = row(SURVEY, &request(SURVEY));
    assert_close(numbers(&found, "n_required")[0], 385.0, 1e-12);
    assert_close(numbers(&found, "margin_n")[0], 0.049945, 1e-5);

    let finite = row(
        SURVEY,
        &request(SURVEY).with_option("population", 10_000_i64),
    );
    assert_close(numbers(&finite, "n_required")[0], 370.0, 1e-12);
    assert_close(numbers(&finite, "margin_n")[0], 0.049998, 1e-5);
}

#[test]
fn undefined_paths() {
    // A zero effect has no finite required size.
    let zero = row(TTEST, &request(TTEST).with_option("effect_d", 0.0));
    assert!(numbers(&zero, "n_required")[0].is_nan());

    let zero_mean = row(
        SAMPLE_SIZE,
        &request(SAMPLE_SIZE).with_option("difference", 0.0),
    );
    assert!(numbers(&zero_mean, "n_required")[0].is_nan());

    // A supplied size too small for the degrees of freedom leaves the achieved
    // power undefined but still determines the required size.
    let tiny = row(
        CORRELATION,
        &request(CORRELATION).with_option("sample_size", 2_i64),
    );
    assert!(numbers(&tiny, "power_n")[0].is_nan());
    assert_close(numbers(&tiny, "n_required")[0], 85.0, 1e-12);
}
