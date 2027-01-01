use stat_contract::MethodRequest;
use stat_data::Dataset;
use stat_data::testing::DatasetBuilder;

use crate::{assert_printed, charts, dataset, numbers, run, table, try_run};

const ID: &str = "general.descriptives.kernel_density";

/// The twin sample.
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

fn densities(result: &stat_contract::MethodResult) -> Vec<f64> {
    let found = charts(result);
    assert_eq!(found.len(), 1, "one density curve");
    found[0].series[0]
        .y
        .iter()
        .map(|y| y.expect("a density"))
        .collect()
}

#[test]
fn silverman_bandwidth_and_curve_on_the_twin_sample() {
    let data = single(&X);
    let result = run(&data, &request());
    let band = table(&result, "bandwidth");
    assert_eq!(numbers(band, "n"), [13.0]);
    assert_printed(numbers(band, "sd")[0], "9.95824616");
    assert_printed(numbers(band, "iqr")[0], "5.66666667");
    assert_printed(numbers(band, "bandwidth")[0], "2.2786452");

    let curve = densities(&result);
    assert_eq!(curve.len(), 100);
    assert_printed(curve[0], "0.06308101");
    assert_printed(curve[50], "0.00033571");
    assert_printed(curve[99], "0.01346759");
}

#[test]
fn scott_bandwidth_matches_the_gaussian_kde_factor() {
    let data = single(&X);
    let result = run(&data, &request().with_option("bandwidth", "scott"));
    // SciPy gaussian_kde with bw_method="scott" uses h = sd(ddof=1) * n^(-1/5).
    assert_printed(
        numbers(table(&result, "bandwidth"), "bandwidth")[0],
        "5.96203041",
    );
}

#[test]
fn custom_bandwidth_and_grid_points() {
    let data = single(&X);
    let result = run(
        &data,
        &request()
            .with_option("bandwidth", "custom")
            .with_option("bandwidth_value", 2.0)
            .with_option("points", 5),
    );
    assert_printed(numbers(table(&result, "bandwidth"), "bandwidth")[0], "2");
    let curve = densities(&result);
    assert_eq!(curve.len(), 5);
    assert_printed(curve[0], "0.06465525");
    assert_printed(curve[4], "0.01534393");
}

#[test]
fn weighted_twin_sample() {
    let data = weighted();
    let result = run(&data, &request());
    let band = table(&result, "bandwidth");
    assert_eq!(numbers(band, "n"), [18.0]);
    assert_printed(numbers(band, "sd")[0], "8.57816806");
    assert_printed(numbers(band, "iqr")[0], "5.08333333");
    assert_printed(numbers(band, "bandwidth")[0], "1.91527791");
    assert_printed(densities(&result)[0], "0.06526031");
}

#[test]
fn a_constant_sample_has_no_density() {
    let data = single(&[5.0, 5.0, 5.0]);
    let result = run(&data, &request());
    assert!(numbers(table(&result, "bandwidth"), "bandwidth")[0].is_nan());
    assert!(charts(&result).is_empty());
}

#[test]
fn invalid_options_are_errors() {
    let data = single(&X);
    assert!(
        try_run(
            &data,
            &request()
                .with_option("bandwidth", "custom")
                .with_option("bandwidth_value", 0.0)
        )
        .is_err()
    );
    assert!(try_run(&data, &request().with_option("points", 1)).is_err());
}
