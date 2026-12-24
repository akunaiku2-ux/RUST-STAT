use stat_contract::{ChartKind, MethodRequest, Profile, SeriesKind};
use stat_data::testing::DatasetBuilder;

use crate::{
    PINDLING, SYSTOLIC, assert_printed, charts, dataset, issues, numbers, run, table, texts,
};

const ID: &str = "general.descriptives.explore";

fn request(variables: &[&str]) -> MethodRequest {
    MethodRequest::new(ID, "ds-1").with_role("variables", variables)
}

/// Tables 8 and 9 of Pindling (2007).
#[test]
fn spss_output_of_ten_scores() {
    let data = dataset(DatasetBuilder::new().numeric("score", &PINDLING));
    let result = run(&data, &request(&["score"]).with_profile(Profile::Spss));
    for (id, key, printed) in [
        ("summary", "mean", "85.7000"),
        ("summary", "variance", "6.233"),
        ("summary", "sd", "2.49666"),
        ("summary", "min", "82.00"),
        ("summary", "max", "90.00"),
        ("summary", "range", "8.00"),
        ("mean_interval", "se", "0.78951"),
        ("mean_interval", "ci_lower", "83.9140"),
        ("mean_interval", "ci_upper", "87.4860"),
        ("robust", "trimmed_mean", "85.6667"),
        ("robust", "median", "85.5000"),
        ("robust", "iqr", "3.75"),
        ("shape", "skewness", "0.373"),
        ("shape", "skewness_se", "0.687"),
        ("shape", "kurtosis", "-0.336"),
        ("shape", "kurtosis_se", "1.334"),
        ("percentiles", "p5", "82.0000"),
        ("percentiles", "p10", "82.1000"),
        ("percentiles", "p25", "83.7500"),
        ("percentiles", "p75", "87.5000"),
        ("percentiles", "p90", "89.9000"),
        ("box", "hinge_lower", "84.0000"),
        ("box", "hinge_upper", "87.0000"),
    ] {
        assert_printed(numbers(table(&result, id), key)[0], printed);
    }
    let kinds: Vec<ChartKind> = charts(&result)
        .iter()
        .map(|chart| chart.chart_kind)
        .collect();
    assert_eq!(
        kinds,
        [ChartKind::Generic, ChartKind::Generic, ChartKind::Qq]
    );
}

/// SAS UNIVARIATE example 4.11. The extreme values can be read off the 22 numbers.
#[test]
fn sas_extreme_values_and_trimmed_interval() {
    let data = dataset(DatasetBuilder::new().numeric("systolic", &SYSTOLIC));
    let request = request(&["systolic"]).with_option("trim_percent", 100.0 * 3.0 / 22.0);
    let result = run(&data, &request);
    let robust = table(&result, "robust");
    assert_printed(numbers(robust, "ci_lower")[0], "115.2069");
    assert_printed(numbers(robust, "ci_upper")[0], "125.4181");
    let extremes = table(&result, "extremes");
    assert_eq!(&texts(extremes, "end")[4..6], ["Highest", "Lowest"]);
    let values = numbers(extremes, "value");
    assert_eq!(
        values,
        [
            165.0, 140.0, 134.0, 133.0, 130.0, 96.0, 100.0, 108.0, 110.0, 110.0
        ]
    );
    let cases = numbers(extremes, "case");
    assert_eq!(
        cases,
        [7.0, 5.0, 16.0, 11.0, 14.0, 2.0, 3.0, 12.0, 8.0, 13.0]
    );
}

#[test]
fn outliers_lie_beyond_the_fences() {
    let values = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 18.0, 40.0];
    let data = dataset(DatasetBuilder::new().numeric("x", &values));
    let result = run(&data, &request(&["x"]));
    // With 11 cases the hinges have depth 3.5. The fences lie at 16 and 23.5.
    let table = table(&result, "box");
    assert_eq!(numbers(table, "hinge_lower"), [3.5]);
    assert_eq!(numbers(table, "hinge_upper"), [8.5]);
    assert_eq!(numbers(table, "whisker_upper"), [9.0]);
    assert_eq!(numbers(table, "outliers"), [1.0]);
    assert_eq!(numbers(table, "far"), [1.0]);
    let boxes = charts(&result)[0];
    assert_eq!(boxes.series[2].y, [Some(18.0), Some(40.0)]);
    assert_eq!(
        (boxes.series[1].lo[0], boxes.series[1].hi[0]),
        (Some(3.5), Some(8.5))
    );
}

#[test]
fn factors_divide_the_cases_one_at_a_time() {
    let builder = DatasetBuilder::new()
        .numeric("x", &[1.0, 3.0, 10.0, f64::NAN, 7.0])
        .text("sex", &[Some("f"), Some("f"), Some("m"), Some("m"), None])
        .text_labels(&[("f", "Female"), ("m", "Male")])
        .numeric("age", &[1.0, 2.0, 1.0, 2.0, 2.0]);
    let data = dataset(builder);
    let request = request(&["x"]).with_role("factors", &["sex", "age"]);
    let result = run(&data, &request);
    let summary = table(&result, "summary");
    let groups = texts(summary, "group");
    let expected = [
        "All cases",
        "sex = Female",
        "sex = Male",
        "age = 1",
        "age = 2",
    ];
    assert_eq!(groups, expected);
    // The words of the method are translated, the names of the user are not.
    let translated = |pointer: &str| summary.text_id.get(pointer).map(String::as_str);
    assert_eq!(translated("/rows/0/1"), Some("Semua kasus"));
    assert_eq!(
        (translated("/rows/0/0"), translated("/rows/1/1")),
        (None, None)
    );
    assert_eq!(numbers(summary, "n"), [4.0, 2.0, 1.0, 2.0, 2.0]);
    // Cases of other levels are not missing.
    assert_eq!(numbers(summary, "missing"), [1.0, 0.0, 1.0, 0.0, 1.0]);
    let result = run(&data, &request.with_option("total", false));
    assert_eq!(table(&result, "summary").rows.len(), 4);
}

#[test]
fn a_factor_with_too_many_levels_is_refused() {
    let values: Vec<f64> = (0..101).map(f64::from).collect();
    let data = dataset(
        DatasetBuilder::new()
            .numeric("x", &values)
            .numeric("id", &values),
    );
    let wide = request(&["x"]).with_role("factors", &["id"]);
    assert_eq!(issues(&data, &wide), ["E_INVALID_REQUEST"]);
    let groups: Vec<f64> = (0..101).map(|x| f64::from(x % 15)).collect();
    let data = dataset(
        DatasetBuilder::new()
            .numeric("x", &values)
            .numeric("id", &groups),
    );
    let result = run(&data, &wide);
    assert_eq!(result.warnings[0].code, "W_CHARTS_OMITTED");
    assert_eq!(charts(&result).len(), 1);
}

#[test]
fn the_histogram_counts_every_case_once() {
    // 0.1, 0.2, ..., 3.0 are not exact, but lie on the boundaries of the bars.
    let values: Vec<f64> = (1..=30).map(|x| f64::from(x) / 10.0).collect();
    let data = dataset(DatasetBuilder::new().numeric("x", &values));
    let result = run(&data, &request(&["x"]));
    let histogram = charts(&result)[1];
    let bars = &histogram.series[0];
    assert_eq!(bars.kind, SeriesKind::Bars);
    // Hinge spread 1.5: 2 * 1.5 / cbrt(30) = 0.97, rounded to 1.
    let centres: Vec<f64> = bars
        .x
        .iter()
        .filter_map(serde_json::Value::as_f64)
        .collect();
    assert_eq!(centres, [0.5, 1.5, 2.5, 3.5]);
    assert_eq!(bars.y, [Some(9.0), Some(10.0), Some(10.0), Some(1.0)]);
}

#[test]
fn constant_and_empty_groups_do_not_fail() {
    let builder = DatasetBuilder::new()
        .numeric("x", &[2.0, 2.0, f64::NAN, f64::NAN, 1.0])
        .numeric("g", &[1.0, 1.0, 2.0, 2.0, 3.0]);
    let result = run(
        &dataset(builder),
        &request(&["x"]).with_role("factors", &["g"]),
    );
    assert_eq!(
        numbers(table(&result, "summary"), "n"),
        [3.0, 2.0, 0.0, 1.0]
    );
    let robust = table(&result, "robust").notes.join(" ");
    assert!(robust.contains("(x / g = 3): at most one case"), "{robust}");
    let extremes = table(&result, "extremes");
    assert_eq!(extremes.rows.len(), 2 * (3 + 2 + 1));
}
