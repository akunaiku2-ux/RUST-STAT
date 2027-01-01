use stat_contract::{MethodRequest, Profile};
use stat_data::Dataset;
use stat_data::testing::DatasetBuilder;

use crate::{assert_printed, column, dataset, numbers, run, table, texts, try_run};

const ID: &str = "general.descriptives.outlier_screening";

/// The twin sample: only the case with 40 lies beyond the fences.
const X: [f64; 13] = [
    2.0, 3.0, 3.0, 4.0, 5.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 15.0, 40.0,
];

fn request() -> MethodRequest {
    MethodRequest::new(ID, "ds-1").with_role("variables", &["x"])
}

fn single(values: &[f64]) -> Dataset {
    dataset(DatasetBuilder::new().numeric("x", values))
}

#[test]
fn twin_fences_and_case() {
    let data = single(&X);
    let result = run(&data, &request());
    let fences = table(&result, "fences");
    assert_printed(numbers(fences, "q1")[0], "3.66666667");
    assert_printed(numbers(fences, "median")[0], "6");
    assert_printed(numbers(fences, "q3")[0], "9.33333333");
    assert_printed(numbers(fences, "iqr")[0], "5.66666667");
    assert_printed(numbers(fences, "lower_fence")[0], "-4.83333333");
    assert_printed(numbers(fences, "upper_fence")[0], "17.83333333");
    assert_printed(numbers(fences, "lower_extreme")[0], "-13.33333333");
    assert_printed(numbers(fences, "upper_extreme")[0], "26.33333333");
    assert_eq!(numbers(fences, "outliers"), [1.0]);
    assert_eq!(numbers(fences, "extreme_cases"), [1.0]);

    let cases = table(&result, "cases");
    assert_eq!(numbers(cases, "case"), [13.0]);
    assert_eq!(numbers(cases, "value"), [40.0]);
    assert_printed(numbers(cases, "modified_z")[0], "7.64433333");
    assert_eq!(texts(cases, "kind"), ["extreme"]);
}

#[test]
fn fences_follow_the_quartile_rule_of_the_profile() {
    let data = single(&X);
    let spss = run(&data, &request().with_profile(Profile::Spss));
    let fences = table(&spss, "fences");
    assert_printed(numbers(fences, "q1")[0], "3.5");
    assert_printed(numbers(fences, "q3")[0], "9.5");
    assert_printed(numbers(fences, "iqr")[0], "6");
    assert_printed(numbers(fences, "upper_fence")[0], "18.5");
    assert_printed(numbers(fences, "upper_extreme")[0], "27.5");

    let stata = run(&data, &request().with_profile(Profile::Stata));
    let fences = table(&stata, "fences");
    assert_printed(numbers(fences, "q1")[0], "4");
    assert_printed(numbers(fences, "q3")[0], "9");
    assert_printed(numbers(fences, "iqr")[0], "5");
    assert_printed(numbers(fences, "upper_fence")[0], "16.5");
    assert_printed(numbers(fences, "upper_extreme")[0], "24");
}

#[test]
fn no_outliers_gives_an_empty_cases_table() {
    let data = single(&[1.0, 2.0, 3.0, 4.0, 5.0]);
    let result = run(&data, &request());
    assert_eq!(numbers(table(&result, "fences"), "outliers"), [0.0]);
    assert!(column(table(&result, "cases"), "case").is_empty());
}

#[test]
fn a_zero_mad_leaves_the_modified_z_undefined() {
    let mut values = vec![1.0; 9];
    values.push(100.0);
    let data = single(&values);
    let result = run(&data, &request());
    assert_eq!(numbers(table(&result, "fences"), "outliers"), [1.0]);
    let cases = table(&result, "cases");
    assert_eq!(numbers(cases, "case"), [10.0]);
    assert!(numbers(cases, "modified_z")[0].is_nan());
    assert_eq!(texts(cases, "kind"), ["extreme"]);
}

#[test]
fn invalid_multipliers_are_errors() {
    let data = single(&X);
    assert!(try_run(&data, &request().with_option("fence_multiplier", 0.0)).is_err());
    assert!(
        try_run(
            &data,
            &request()
                .with_option("fence_multiplier", 3.0)
                .with_option("extreme_multiplier", 1.5)
        )
        .is_err()
    );
}
