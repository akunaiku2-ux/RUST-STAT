//! Tests for missing-value pattern analysis (C-118): printed naniar
//! values on airquality, exact small fixtures, and undefined cases.

use stat_contract::{MethodRequest, MethodResult};
use stat_data::testing::DatasetBuilder;

use crate::{assert_printed, dataset, issues, numbers, run, table, texts};

const PATTERN_URI: &str = "general.missing.pattern_analysis";

fn cell(result: &MethodResult, table_id: &str, key: &str, row: usize) -> f64 {
    numbers(table(result, table_id), key)[row]
}

fn close(actual: f64, expected: f64, tolerance: f64) -> bool {
    (actual - expected).abs() <= tolerance
}

const AQ_OZONE: [f64; 153] = [
    41.0,
    36.0,
    12.0,
    18.0,
    f64::NAN,
    28.0,
    23.0,
    19.0,
    8.0,
    f64::NAN,
    7.0,
    16.0,
    11.0,
    14.0,
    18.0,
    14.0,
    34.0,
    6.0,
    30.0,
    11.0,
    1.0,
    11.0,
    4.0,
    32.0,
    f64::NAN,
    f64::NAN,
    f64::NAN,
    23.0,
    45.0,
    115.0,
    37.0,
    f64::NAN,
    f64::NAN,
    f64::NAN,
    f64::NAN,
    f64::NAN,
    f64::NAN,
    29.0,
    f64::NAN,
    71.0,
    39.0,
    f64::NAN,
    f64::NAN,
    23.0,
    f64::NAN,
    f64::NAN,
    21.0,
    37.0,
    20.0,
    12.0,
    13.0,
    f64::NAN,
    f64::NAN,
    f64::NAN,
    f64::NAN,
    f64::NAN,
    f64::NAN,
    f64::NAN,
    f64::NAN,
    f64::NAN,
    f64::NAN,
    135.0,
    49.0,
    32.0,
    f64::NAN,
    64.0,
    40.0,
    77.0,
    97.0,
    97.0,
    85.0,
    f64::NAN,
    10.0,
    27.0,
    f64::NAN,
    7.0,
    48.0,
    35.0,
    61.0,
    79.0,
    63.0,
    16.0,
    f64::NAN,
    f64::NAN,
    80.0,
    108.0,
    20.0,
    52.0,
    82.0,
    50.0,
    64.0,
    59.0,
    39.0,
    9.0,
    16.0,
    78.0,
    35.0,
    66.0,
    122.0,
    89.0,
    110.0,
    f64::NAN,
    f64::NAN,
    44.0,
    28.0,
    65.0,
    f64::NAN,
    22.0,
    59.0,
    23.0,
    31.0,
    44.0,
    21.0,
    9.0,
    f64::NAN,
    45.0,
    168.0,
    73.0,
    f64::NAN,
    76.0,
    118.0,
    84.0,
    85.0,
    96.0,
    78.0,
    73.0,
    91.0,
    47.0,
    32.0,
    20.0,
    23.0,
    21.0,
    24.0,
    44.0,
    21.0,
    28.0,
    9.0,
    13.0,
    46.0,
    18.0,
    13.0,
    24.0,
    16.0,
    13.0,
    23.0,
    36.0,
    7.0,
    14.0,
    30.0,
    f64::NAN,
    14.0,
    18.0,
    20.0,
];

const AQ_SOLAR_R: [f64; 153] = [
    190.0,
    118.0,
    149.0,
    313.0,
    f64::NAN,
    f64::NAN,
    299.0,
    99.0,
    19.0,
    194.0,
    f64::NAN,
    256.0,
    290.0,
    274.0,
    65.0,
    334.0,
    307.0,
    78.0,
    322.0,
    44.0,
    8.0,
    320.0,
    25.0,
    92.0,
    66.0,
    266.0,
    f64::NAN,
    13.0,
    252.0,
    223.0,
    279.0,
    286.0,
    287.0,
    242.0,
    186.0,
    220.0,
    264.0,
    127.0,
    273.0,
    291.0,
    323.0,
    259.0,
    250.0,
    148.0,
    332.0,
    322.0,
    191.0,
    284.0,
    37.0,
    120.0,
    137.0,
    150.0,
    59.0,
    91.0,
    250.0,
    135.0,
    127.0,
    47.0,
    98.0,
    31.0,
    138.0,
    269.0,
    248.0,
    236.0,
    101.0,
    175.0,
    314.0,
    276.0,
    267.0,
    272.0,
    175.0,
    139.0,
    264.0,
    175.0,
    291.0,
    48.0,
    260.0,
    274.0,
    285.0,
    187.0,
    220.0,
    7.0,
    258.0,
    295.0,
    294.0,
    223.0,
    81.0,
    82.0,
    213.0,
    275.0,
    253.0,
    254.0,
    83.0,
    24.0,
    77.0,
    f64::NAN,
    f64::NAN,
    f64::NAN,
    255.0,
    229.0,
    207.0,
    222.0,
    137.0,
    192.0,
    273.0,
    157.0,
    64.0,
    71.0,
    51.0,
    115.0,
    244.0,
    190.0,
    259.0,
    36.0,
    255.0,
    212.0,
    238.0,
    215.0,
    153.0,
    203.0,
    225.0,
    237.0,
    188.0,
    167.0,
    197.0,
    183.0,
    189.0,
    95.0,
    92.0,
    252.0,
    220.0,
    230.0,
    259.0,
    236.0,
    259.0,
    238.0,
    24.0,
    112.0,
    237.0,
    224.0,
    27.0,
    238.0,
    201.0,
    238.0,
    14.0,
    139.0,
    49.0,
    20.0,
    193.0,
    145.0,
    191.0,
    131.0,
    223.0,
];

const AQ_WIND: [f64; 153] = [
    7.4, 8.0, 12.6, 11.5, 14.3, 14.9, 8.6, 13.8, 20.1, 8.6, 6.9, 9.7, 9.2, 10.9, 13.2, 11.5, 12.0,
    18.4, 11.5, 9.7, 9.7, 16.6, 9.7, 12.0, 16.6, 14.9, 8.0, 12.0, 14.9, 5.7, 7.4, 8.6, 9.7, 16.1,
    9.2, 8.6, 14.3, 9.7, 6.9, 13.8, 11.5, 10.9, 9.2, 8.0, 13.8, 11.5, 14.9, 20.7, 9.2, 11.5, 10.3,
    6.3, 1.7, 4.6, 6.3, 8.0, 8.0, 10.3, 11.5, 14.9, 8.0, 4.1, 9.2, 9.2, 10.9, 4.6, 10.9, 5.1, 6.3,
    5.7, 7.4, 8.6, 14.3, 14.9, 14.9, 14.3, 6.9, 10.3, 6.3, 5.1, 11.5, 6.9, 9.7, 11.5, 8.6, 8.0,
    8.6, 12.0, 7.4, 7.4, 7.4, 9.2, 6.9, 13.8, 7.4, 6.9, 7.4, 4.6, 4.0, 10.3, 8.0, 8.6, 11.5, 11.5,
    11.5, 9.7, 11.5, 10.3, 6.3, 7.4, 10.9, 10.3, 15.5, 14.3, 12.6, 9.7, 3.4, 8.0, 5.7, 9.7, 2.3,
    6.3, 6.3, 6.9, 5.1, 2.8, 4.6, 7.4, 15.5, 10.9, 10.3, 10.9, 9.7, 14.9, 15.5, 6.3, 10.9, 11.5,
    6.9, 13.8, 10.3, 10.3, 8.0, 12.6, 9.2, 10.3, 10.3, 16.6, 6.9, 13.2, 14.3, 8.0, 11.5,
];

const AQ_TEMP: [f64; 153] = [
    67.0, 72.0, 74.0, 62.0, 56.0, 66.0, 65.0, 59.0, 61.0, 69.0, 74.0, 69.0, 66.0, 68.0, 58.0, 64.0,
    66.0, 57.0, 68.0, 62.0, 59.0, 73.0, 61.0, 61.0, 57.0, 58.0, 57.0, 67.0, 81.0, 79.0, 76.0, 78.0,
    74.0, 67.0, 84.0, 85.0, 79.0, 82.0, 87.0, 90.0, 87.0, 93.0, 92.0, 82.0, 80.0, 79.0, 77.0, 72.0,
    65.0, 73.0, 76.0, 77.0, 76.0, 76.0, 76.0, 75.0, 78.0, 73.0, 80.0, 77.0, 83.0, 84.0, 85.0, 81.0,
    84.0, 83.0, 83.0, 88.0, 92.0, 92.0, 89.0, 82.0, 73.0, 81.0, 91.0, 80.0, 81.0, 82.0, 84.0, 87.0,
    85.0, 74.0, 81.0, 82.0, 86.0, 85.0, 82.0, 86.0, 88.0, 86.0, 83.0, 81.0, 81.0, 81.0, 82.0, 86.0,
    85.0, 87.0, 89.0, 90.0, 90.0, 92.0, 86.0, 86.0, 82.0, 80.0, 79.0, 77.0, 79.0, 76.0, 78.0, 78.0,
    77.0, 72.0, 75.0, 79.0, 81.0, 86.0, 88.0, 97.0, 94.0, 96.0, 94.0, 91.0, 92.0, 93.0, 93.0, 87.0,
    84.0, 80.0, 78.0, 75.0, 73.0, 81.0, 76.0, 77.0, 71.0, 71.0, 78.0, 67.0, 76.0, 68.0, 82.0, 64.0,
    71.0, 81.0, 69.0, 63.0, 70.0, 77.0, 75.0, 76.0, 68.0,
];

const AQ_MONTH: [f64; 153] = [
    5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 5.0,
    5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 6.0, 6.0, 6.0, 6.0, 6.0, 6.0, 6.0,
    6.0, 6.0, 6.0, 6.0, 6.0, 6.0, 6.0, 6.0, 6.0, 6.0, 6.0, 6.0, 6.0, 6.0, 6.0, 6.0, 6.0, 6.0, 6.0,
    6.0, 6.0, 6.0, 6.0, 7.0, 7.0, 7.0, 7.0, 7.0, 7.0, 7.0, 7.0, 7.0, 7.0, 7.0, 7.0, 7.0, 7.0, 7.0,
    7.0, 7.0, 7.0, 7.0, 7.0, 7.0, 7.0, 7.0, 7.0, 7.0, 7.0, 7.0, 7.0, 7.0, 7.0, 7.0, 8.0, 8.0, 8.0,
    8.0, 8.0, 8.0, 8.0, 8.0, 8.0, 8.0, 8.0, 8.0, 8.0, 8.0, 8.0, 8.0, 8.0, 8.0, 8.0, 8.0, 8.0, 8.0,
    8.0, 8.0, 8.0, 8.0, 8.0, 8.0, 8.0, 8.0, 8.0, 9.0, 9.0, 9.0, 9.0, 9.0, 9.0, 9.0, 9.0, 9.0, 9.0,
    9.0, 9.0, 9.0, 9.0, 9.0, 9.0, 9.0, 9.0, 9.0, 9.0, 9.0, 9.0, 9.0, 9.0, 9.0, 9.0, 9.0, 9.0, 9.0,
    9.0,
];

const AQ_DAY: [f64; 153] = [
    1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0,
    18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 1.0, 2.0,
    3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0, 18.0, 19.0,
    20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0,
    7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0, 18.0, 19.0, 20.0, 21.0, 22.0,
    23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0,
    9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0,
    25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0,
    11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0,
    27.0, 28.0, 29.0, 30.0,
];

fn airquality_data() -> stat_data::Dataset {
    dataset(
        DatasetBuilder::new()
            .numeric("Ozone", &AQ_OZONE)
            .numeric("Solar.R", &AQ_SOLAR_R)
            .numeric("Wind", &AQ_WIND)
            .numeric("Temp", &AQ_TEMP)
            .numeric("Month", &AQ_MONTH)
            .numeric("Day", &AQ_DAY),
    )
}

fn pattern_request(names: &[&str]) -> MethodRequest {
    MethodRequest::new(PATTERN_URI, "ds-1").with_role("variables", names)
}

#[test]
fn patterns_airquality_printed() {
    let names = ["Ozone", "Solar.R", "Wind", "Temp", "Month", "Day"];
    let output = run(&airquality_data(), &pattern_request(&names));
    // Summary: 111 complete cases, 42 incomplete (printed n_miss 44 cells).
    assert_eq!(cell(&output, "summary", "n", 0), 153.0);
    assert_eq!(cell(&output, "summary", "n_complete", 0), 111.0);
    assert_eq!(cell(&output, "summary", "n_incomplete", 0), 42.0);
    assert!(close(
        cell(&output, "summary", "percent_incomplete", 0),
        27.45098039215686,
        1e-9
    ));
    // Per-variable counts and percentages as printed by naniar.
    let variables = texts(table(&output, "variables"), "variable");
    assert_eq!(
        variables,
        ["Ozone", "Solar.R", "Wind", "Temp", "Month", "Day"]
    );
    let missing = numbers(table(&output, "variables"), "n_missing");
    assert_eq!(missing, [37.0, 7.0, 0.0, 0.0, 0.0, 0.0]);
    let percent = numbers(table(&output, "variables"), "percent_missing");
    assert_printed(percent[0], "24.2");
    assert_printed(percent[1], "4.58");
    assert!(close(percent[0], 24.18300653594771, 1e-9));
    assert!(close(percent[1], 4.57516339869281, 1e-9));
    assert!(percent[2..].iter().all(|&value| value == 0.0));
    // Patterns by decreasing frequency: complete, Ozone only,
    // Solar.R only, and both missing together (2 cases as printed).
    let patterns = texts(table(&output, "patterns"), "pattern");
    assert_eq!(patterns, ["000000", "100000", "010000", "110000"]);
    let frequencies = numbers(table(&output, "patterns"), "frequency");
    assert_eq!(frequencies, [111.0, 35.0, 5.0, 2.0]);
    let pattern_missing = numbers(table(&output, "patterns"), "n_missing");
    assert_eq!(pattern_missing, [0.0, 1.0, 1.0, 2.0]);
    let percents = numbers(table(&output, "patterns"), "percent");
    let expected_percents = [
        72.54901960784314,
        22.875816993464053,
        3.2679738562091503,
        1.3071895424836601,
    ];
    for (actual, expected) in percents.iter().zip(expected_percents) {
        assert!(close(*actual, expected, 1e-9), "{actual}");
    }
    let cumulative = numbers(table(&output, "patterns"), "cumulative_percent");
    let expected_cumulative = [
        72.54901960784314,
        95.42483660130719,
        98.69281045751634,
        100.0,
    ];
    for (actual, expected) in cumulative.iter().zip(expected_cumulative) {
        assert!(close(*actual, expected, 1e-9), "{actual}");
    }
}

#[test]
fn patterns_ties_in_pattern_order() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric("a", &[1.0, 1.0, 1.0, f64::NAN, 2.0])
            .numeric("b", &[1.0, 1.0, f64::NAN, 1.0, 2.0])
            .numeric("c", &[1.0, f64::NAN, 1.0, 1.0, 2.0]),
    );
    let output = run(&data, &pattern_request(&["a", "b", "c"]));
    assert_eq!(cell(&output, "summary", "n_complete", 0), 2.0);
    assert_eq!(cell(&output, "summary", "n_incomplete", 0), 3.0);
    // Equal frequencies fall back to increasing pattern order.
    let patterns = texts(table(&output, "patterns"), "pattern");
    assert_eq!(patterns, ["000", "001", "010", "100"]);
    let frequencies = numbers(table(&output, "patterns"), "frequency");
    assert_eq!(frequencies, [2.0, 1.0, 1.0, 1.0]);
    let cumulative = numbers(table(&output, "patterns"), "cumulative_percent");
    assert_eq!(cumulative, [40.0, 60.0, 80.0, 100.0]);
}

#[test]
fn patterns_no_missing_and_text_variable() {
    let complete = dataset(
        DatasetBuilder::new()
            .numeric("a", &[1.0, 2.0, 3.0, 4.0])
            .numeric("b", &[5.0, 6.0, 7.0, 8.0]),
    );
    let output = run(&complete, &pattern_request(&["a", "b"]));
    assert_eq!(texts(table(&output, "patterns"), "pattern"), ["00"]);
    assert_eq!(cell(&output, "patterns", "frequency", 0), 4.0);
    assert_eq!(cell(&output, "patterns", "percent", 0), 100.0);
    assert_eq!(cell(&output, "patterns", "cumulative_percent", 0), 100.0);
    assert_eq!(cell(&output, "summary", "percent_incomplete", 0), 0.0);

    // Presence is read across storage types.
    let mixed = dataset(
        DatasetBuilder::new()
            .text("grp", &[Some("x"), None, Some("y"), None])
            .numeric("num", &[1.0, 2.0, f64::NAN, f64::NAN]),
    );
    let output = run(&mixed, &pattern_request(&["grp", "num"]));
    let patterns = texts(table(&output, "patterns"), "pattern");
    assert_eq!(patterns, ["00", "01", "10", "11"]);
    assert_eq!(cell(&output, "summary", "n_complete", 0), 1.0);
    assert_eq!(cell(&output, "variables", "n_missing", 0), 2.0);
    assert_eq!(cell(&output, "variables", "n_missing", 1), 2.0);
}

#[test]
fn patterns_all_missing_variable_warns() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric("a", &[1.0, 2.0, 3.0])
            .numeric("b", &[f64::NAN, f64::NAN, f64::NAN]),
    );
    assert!(!issues(&data, &pattern_request(&["a", "b"])).is_empty());
    let output = run(&data, &pattern_request(&["a", "b"]));
    assert_eq!(texts(table(&output, "patterns"), "pattern"), ["01"]);
    assert_eq!(cell(&output, "patterns", "frequency", 0), 3.0);
    assert_eq!(cell(&output, "variables", "percent_missing", 1), 100.0);
    assert_eq!(cell(&output, "summary", "n_complete", 0), 0.0);
}

#[test]
fn patterns_weighted_percentages_undefined() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric("a", &[1.0, 1.0, f64::NAN, f64::NAN])
            .numeric("b", &[1.0, f64::NAN, 1.0, f64::NAN])
            .numeric("w", &[2.0, 1.0, 1.0, 1.0])
            .weight("w"),
    );
    let output = run(&data, &pattern_request(&["a", "b"]));
    // Counts are shown; percentages are undefined.
    assert_eq!(cell(&output, "summary", "n", 0), 4.0);
    assert_eq!(cell(&output, "summary", "n_complete", 0), 1.0);
    assert!(cell(&output, "summary", "percent_incomplete", 0).is_nan());
    assert!(cell(&output, "variables", "percent_missing", 0).is_nan());
    assert_eq!(cell(&output, "patterns", "frequency", 0), 1.0);
    assert!(cell(&output, "patterns", "percent", 0).is_nan());
    assert!(cell(&output, "patterns", "cumulative_percent", 0).is_nan());
}

#[test]
fn validation_reports_request_problems() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric("a", &[1.0, 2.0, 3.0])
            .numeric("b", &[4.0, f64::NAN, 6.0]),
    );
    assert!(issues(&data, &pattern_request(&["a", "b"])).is_empty());
    assert!(!issues(&data, &pattern_request(&["a"])).is_empty());
    assert!(!issues(&data, &pattern_request(&["a", "a"])).is_empty());
    assert!(!issues(&data, &pattern_request(&[])).is_empty());
}
