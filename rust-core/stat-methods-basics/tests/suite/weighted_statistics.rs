use stat_contract::{MethodRequest, Profile};
use stat_data::Dataset;
use stat_data::testing::DatasetBuilder;

use crate::{assert_printed, dataset, numbers, run, table};

const ID: &str = "general.descriptives.weighted_statistics";

/// The twin sample and its weights (sum 18, sum of squared weights 30).
const X: [f64; 13] = [
    2.0, 3.0, 3.0, 4.0, 5.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 15.0, 40.0,
];
const W: [f64; 13] = [
    1.0, 2.0, 1.0, 1.0, 3.0, 1.0, 2.0, 1.0, 1.0, 2.0, 1.0, 1.0, 1.0,
];

fn request() -> MethodRequest {
    MethodRequest::new(ID, "ds-1").with_role("variables", &["x"])
}

fn single(values: &[f64]) -> Dataset {
    dataset(DatasetBuilder::new().numeric("x", values))
}

fn weighted() -> Dataset {
    dataset(
        DatasetBuilder::new()
            .numeric("x", &X)
            .numeric("w", &W)
            .weight("w"),
    )
}

#[test]
fn twin_values_weighted() {
    let data = weighted();
    let result = run(&data, &request());
    let weighted = table(&result, "weighted");
    assert_eq!(numbers(weighted, "cases"), [13.0]);
    assert_printed(numbers(weighted, "sum_weights")[0], "18");
    assert_printed(numbers(weighted, "weighted_mean")[0], "8.05555556");
    // The frequency-weight variance equals the variance of the expanded sample.
    assert_printed(numbers(weighted, "variance_frequency")[0], "73.58496732");
    assert_printed(numbers(weighted, "sd_frequency")[0], "8.57816806");
    assert_printed(numbers(weighted, "variance_reliability")[0], "76.58843537");
    assert_printed(numbers(weighted, "sd_reliability")[0], "8.7514819");
    assert_printed(numbers(weighted, "effective_n")[0], "10.8");
    assert_printed(numbers(weighted, "p25")[0], "3.91666667");
    assert_printed(numbers(weighted, "p50")[0], "5.5");
    assert_printed(numbers(weighted, "p75")[0], "9");
}

#[test]
fn unweighted_the_variances_agree() {
    let data = single(&X);
    let result = run(&data, &request());
    let weighted = table(&result, "weighted");
    assert_printed(numbers(weighted, "variance_frequency")[0], "99.16666667");
    assert_printed(numbers(weighted, "variance_reliability")[0], "99.16666667");
    assert_printed(numbers(weighted, "effective_n")[0], "13");
}

#[test]
fn the_variance_option_selects_the_columns() {
    let data = weighted();
    let keys = |result: &stat_contract::MethodResult| -> Vec<String> {
        table(result, "weighted")
            .columns
            .iter()
            .map(|column| column.key.clone())
            .collect()
    };
    let frequency = run(&data, &request().with_option("variance", "frequency"));
    let frequency_keys = keys(&frequency);
    assert!(frequency_keys.iter().any(|k| k == "variance_frequency"));
    assert!(!frequency_keys.iter().any(|k| k == "variance_reliability"));

    let reliability = run(&data, &request().with_option("variance", "reliability"));
    let reliability_keys = keys(&reliability);
    assert!(reliability_keys.iter().any(|k| k == "variance_reliability"));
    assert!(!reliability_keys.iter().any(|k| k == "variance_frequency"));
}

#[test]
fn quartiles_follow_the_profile_rule() {
    let data = weighted();
    let spss = run(&data, &request().with_profile(Profile::Spss));
    assert_printed(numbers(table(&spss, "weighted"), "p25")[0], "3.75");
    let stata = run(&data, &request().with_profile(Profile::Stata));
    assert_printed(numbers(table(&stata, "weighted"), "p25")[0], "4");
}

#[test]
fn one_case_has_no_reliability_variance() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric("x", &[5.0])
            .numeric("w", &[3.0])
            .weight("w"),
    );
    let result = run(&data, &request());
    let weighted = table(&result, "weighted");
    assert_printed(numbers(weighted, "sum_weights")[0], "3");
    assert_printed(numbers(weighted, "weighted_mean")[0], "5");
    assert_eq!(numbers(weighted, "variance_frequency"), [0.0]);
    assert!(numbers(weighted, "variance_reliability")[0].is_nan());
    assert_printed(numbers(weighted, "effective_n")[0], "1");
}
