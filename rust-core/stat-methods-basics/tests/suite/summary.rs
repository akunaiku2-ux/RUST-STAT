use stat_contract::{MethodRequest, Profile};
use stat_data::Dataset;
use stat_data::testing::DatasetBuilder;

use crate::{
    assert_close, assert_printed, column, dataset, issues, mpg, numbers, repeated, run, table,
    texts, try_run,
};

const ID: &str = "general.descriptives.summary";

fn request(variables: &[&str]) -> MethodRequest {
    MethodRequest::new(ID, "ds-1").with_role("variables", variables)
}

fn single(values: &[f64]) -> Dataset {
    dataset(DatasetBuilder::new().numeric("x", values))
}

/// The writing scores of 200 students (UCLA, hsb2), rebuilt from published value counts.
fn write() -> Vec<f64> {
    let counts = [
        (31, 4),
        (33, 4),
        (35, 2),
        (36, 2),
        (37, 3),
        (38, 1),
        (39, 5),
        (40, 3),
        (41, 10),
        (42, 2),
        (43, 1),
        (44, 12),
        (45, 1),
        (46, 9),
        (47, 2),
        (49, 11),
        (50, 2),
        (52, 15),
        (53, 1),
        (54, 17),
        (55, 3),
        (57, 12),
        (59, 25),
        (60, 4),
        (61, 4),
        (62, 18),
        (63, 4),
        (65, 16),
        (67, 7),
    ];
    repeated(&counts.map(|(x, n)| (f64::from(x), n)))
}

#[test]
fn published_statistics_of_the_writing_scores() {
    let data = single(&write());
    let result = run(&data, &request(&["x"]).with_profile(Profile::Spss));
    let summary = table(&result, "summary");
    assert_eq!(numbers(summary, "n"), [200.0]);
    assert_printed(numbers(summary, "mean")[0], "52.775");
    assert_printed(numbers(summary, "sd")[0], "9.47858602");
    let interval = table(&result, "mean_interval");
    assert_printed(numbers(interval, "se")[0], "0.6702372");
    assert_printed(numbers(interval, "ci_lower")[0], "51.45332");
    assert_printed(numbers(interval, "ci_upper")[0], "54.09668");
    let shape = table(&result, "shape");
    assert_printed(numbers(shape, "skewness")[0], "-0.482");
    assert_printed(numbers(shape, "kurtosis")[0], "-0.750");
    for (level, lower, upper) in [(90.0, "51.6674", "53.8826"), (99.0, "51.03187", "54.51813")] {
        let request = request(&["x"]).with_option("confidence_level", level);
        let result = run(&data, &request);
        let interval = table(&result, "mean_interval");
        assert_printed(numbers(interval, "ci_lower")[0], lower);
        assert_printed(numbers(interval, "ci_upper")[0], upper);
    }
    for (rule, p5) in [
        ("type_2", "35.5"),
        ("type_6", "35.05"),
        ("type_7", "35.95"),
        ("type_8", "35.35"),
    ] {
        let request = request(&["x"])
            .with_option("quantile_rule", rule)
            .with_option("percentiles", "5; 75");
        let result = run(&data, &request);
        assert_printed(numbers(table(&result, "percentiles"), "p5")[0], p5);
    }
}

#[test]
fn the_stata_profile_reports_moment_ratios() {
    let result = run(
        &single(&mpg()),
        &request(&["x"]).with_profile(Profile::Stata),
    );
    let shape = table(&result, "shape");
    assert_printed(numbers(shape, "skewness")[0], "0.9487176");
    assert_printed(numbers(shape, "kurtosis")[0], "3.975005");
    // Exact variances of the moment ratios for normal data (Joanes and Gill 1998).
    let n = 74.0_f64;
    let skewness = (6.0 * (n - 2.0) / ((n + 1.0) * (n + 3.0))).sqrt();
    let square = (n + 1.0) * (n + 1.0);
    let kurtosis = (24.0 * n * (n - 2.0) * (n - 3.0) / (square * (n + 3.0) * (n + 5.0))).sqrt();
    assert_close(numbers(shape, "skewness_se")[0], skewness, 1e-14);
    assert_close(numbers(shape, "kurtosis_se")[0], kurtosis, 1e-14);
    let percentiles = table(&result, "percentiles");
    assert_eq!(numbers(percentiles, "p25"), [18.0]);
    assert_eq!(numbers(percentiles, "p75"), [25.0]);
}

#[test]
fn missing_values_are_left_out_per_variable_or_per_case() {
    let nan = f64::NAN;
    let builder = DatasetBuilder::new()
        .numeric("x", &[1.0, nan, 3.0, 5.0])
        .numeric("y", &[2.0, 2.0, nan, 6.0])
        .label("Yield");
    let data = dataset(builder);
    let result = run(&data, &request(&["x", "y"]));
    let summary = table(&result, "summary");
    assert_eq!(texts(summary, "variable"), ["x", "Yield (y)"]);
    assert_eq!(numbers(summary, "n"), [3.0, 3.0]);
    assert_eq!(numbers(summary, "mean"), [3.0, 10.0 / 3.0]);
    let result = run(
        &data,
        &request(&["x", "y"]).with_option("missing", "listwise"),
    );
    let summary = table(&result, "summary");
    assert_eq!(numbers(summary, "missing"), [2.0, 2.0]);
    assert_eq!(numbers(summary, "mean"), [3.0, 4.0]);
}

#[test]
fn split_groups_have_their_own_rows() {
    let builder = DatasetBuilder::new()
        .numeric("x", &[1.0, 10.0, 3.0, 20.0, 7.0])
        .numeric("g", &[1.0, 2.0, 1.0, 2.0, f64::NAN])
        .value_labels(&[(1.0, "North")])
        .split(&["g"]);
    let result = run(&dataset(builder), &request(&["x"]));
    let summary = table(&result, "summary");
    assert_eq!(texts(summary, "split_1"), ["(missing)", "North", "2"]);
    assert_eq!(numbers(summary, "mean"), [7.0, 2.0, 15.0]);
    // One case has no standard deviation, and the note says so.
    assert!(numbers(summary, "sd")[0].is_nan());
    let note = summary.notes.join(" ");
    assert!(
        note.contains("(missing) / x): at least two cases are needed"),
        "{note}"
    );
}

#[test]
fn weights_are_frequencies_and_must_be_positive() {
    let builder = DatasetBuilder::new()
        .numeric("x", &[1.0, 2.0, 4.0, 100.0, 50.0, f64::NAN])
        .numeric("w", &[2.0, 1.0, 3.0, 0.0, f64::NAN, 2.0])
        .weight("w");
    let result = run(&dataset(builder), &request(&["x"]));
    let expected = run(&single(&[1.0, 1.0, 2.0, 4.0, 4.0, 4.0]), &request(&["x"]));
    for (id, key) in [
        ("summary", "variance"),
        ("shape", "kurtosis"),
        ("percentiles", "p75"),
    ] {
        let (actual, expected) = (table(&result, id), table(&expected, id));
        assert_close(numbers(actual, key)[0], numbers(expected, key)[0], 1e-14);
    }
    assert_eq!(numbers(table(&result, "summary"), "missing"), [2.0]);
    assert_eq!(result.warnings.len(), 1);
    assert_eq!(result.warnings[0].code, "W_WEIGHT_NOT_POSITIVE");
}

#[test]
fn undefined_statistics_have_a_reason() {
    let builder = DatasetBuilder::new()
        .numeric("constant", &[2.0, 2.0, 2.0, 2.0])
        .numeric("empty", &[f64::NAN; 4]);
    let data = dataset(builder);
    let result = run(&data, &request(&["constant", "empty"]));
    let summary = table(&result, "summary");
    assert_eq!(numbers(summary, "variance")[0], 0.0);
    assert!(column(summary, "mean")[1].is_null());
    let shape = table(&result, "shape").notes.join(" ");
    assert!(
        shape.contains("(constant): all values are equal"),
        "{shape}"
    );
    assert!(shape.contains("(empty): there are no values"), "{shape}");
    assert_eq!(
        issues(&data, &request(&["constant", "empty"])),
        ["W_NO_VALUES"]
    );
    assert_eq!(issues(&data, &request(&["empty"])), ["E_NOT_ENOUGH_OBS"]);
}

#[test]
fn percentiles_are_read_from_text() {
    let data = single(&[1.0, 2.0, 3.0, 4.0, 5.0]);
    let result = run(
        &data,
        &request(&["x"]).with_option("percentiles", "97.5, 50 2.5;50"),
    );
    let keys: Vec<&str> = table(&result, "percentiles")
        .columns
        .iter()
        .map(|c| &*c.key)
        .collect();
    assert_eq!(keys, ["variable", "p2_5", "p50", "p97_5"]);
    let none = run(&data, &request(&["x"]).with_option("percentiles", " "));
    assert_eq!(none.blocks.len(), 3);
    for wrong in ["0", "100", "half", "-5", "NaN"] {
        let request = request(&["x"]).with_option("percentiles", wrong);
        assert_eq!(issues(&data, &request), ["E_INVALID_REQUEST"], "{wrong}");
        assert!(try_run(&data, &request).is_err());
    }
}
