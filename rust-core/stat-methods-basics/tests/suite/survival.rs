//! Tests for the Kaplan-Meier estimator and the Cox model (C-116):
//! printed values on the ovarian and NCCTG lung data, exact small
//! fixtures, and undefined-fit cases.

use stat_contract::{MethodRequest, MethodResult};
use stat_data::testing::DatasetBuilder;

use crate::{assert_printed, dataset, issues, numbers, run, table};

const KM_URI: &str = "general.survival.kaplan_meier";
const COX_URI: &str = "general.survival.cox";

fn cell(result: &MethodResult, table_id: &str, key: &str, row: usize) -> f64 {
    numbers(table(result, table_id), key)[row]
}

fn close(actual: f64, expected: f64, tolerance: f64) -> bool {
    (actual - expected).abs() <= tolerance
}

const OVARIAN_TIME: [f64; 26] = [
    59.0, 115.0, 156.0, 421.0, 431.0, 448.0, 464.0, 475.0, 477.0, 563.0, 638.0, 744.0, 769.0,
    770.0, 803.0, 855.0, 1040.0, 1106.0, 1129.0, 1206.0, 1227.0, 268.0, 329.0, 353.0, 365.0, 377.0,
];

const OVARIAN_STATUS: [f64; 26] = [
    1.0, 1.0, 1.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    0.0, 0.0, 1.0, 1.0, 1.0, 1.0, 0.0,
];

const OVARIAN_GROUP: [f64; 26] = [
    2.0, 2.0, 2.0, 2.0, 2.0, 1.0, 2.0, 2.0, 2.0, 1.0, 1.0, 1.0, 2.0, 2.0, 1.0, 1.0, 2.0, 1.0, 1.0,
    2.0, 1.0, 2.0, 2.0, 1.0, 2.0, 1.0,
];

fn ovarian_data() -> stat_data::Dataset {
    dataset(
        DatasetBuilder::new()
            .numeric("time", &OVARIAN_TIME)
            .numeric("status", &OVARIAN_STATUS)
            .numeric("group", &OVARIAN_GROUP),
    )
}

fn ovarian_request() -> MethodRequest {
    MethodRequest::new(KM_URI, "ds-1")
        .with_role("time", &["time"])
        .with_role("status", &["status"])
        .with_role("grouping", &["group"])
}

#[test]
fn kaplan_meier_ovarian_printed() {
    let output = run(&ovarian_data(), &ovarian_request());
    let survival = numbers(table(&output, "steps"), "survival");
    let errors = numbers(table(&output, "steps"), "se");
    let lower = numbers(table(&output, "steps"), "lower");
    let upper = numbers(table(&output, "steps"), "upper");
    let risks = numbers(table(&output, "steps"), "n_risk");
    // Group 1 (residual disease 1): three event times.
    assert_eq!(risks[0], 11.0);
    assert_printed(survival[0], "0.909");
    assert_printed(errors[0], "0.0867");
    assert_printed(survival[2], "0.682");
    assert_printed(errors[2], "0.1536");
    assert!(close(survival[0], 0.9090909090909091, 1e-12));
    assert!(close(errors[0], 0.08667841720414475, 1e-9));
    assert!(close(lower[0], 0.7541338450815255, 1e-9));
    assert_eq!(upper[0], 1.0);
    // Group 2 (residual disease 2): nine event times, rows 3..12.
    assert_eq!(risks[5], 13.0);
    assert_printed(survival[5], "0.800");
    assert_printed(errors[5], "0.103");
    assert_printed(lower[5], "0.621");
    assert_eq!(upper[5], 1.0);
    assert_printed(survival[8], "0.600");
    assert_printed(errors[8], "0.126");
    assert_printed(lower[8], "0.397");
    assert_printed(upper[8], "0.907");
    assert_printed(survival[11], "0.375");
    assert_printed(errors[11], "0.130");
    assert_printed(lower[11], "0.190");
    assert_printed(upper[11], "0.738");
    assert!(close(errors[5], 0.10327955589886446, 1e-9));
    assert!(close(lower[5], 0.6211555075328271, 1e-9));
    // Summary: counts and medians (group 1 never reaches 0.5).
    let medians = numbers(table(&output, "summary"), "median");
    assert!(medians[0].is_nan(), "{medians:?}");
    assert_eq!(medians[1], 464.0);
    assert_eq!(cell(&output, "summary", "n", 0), 11.0);
    assert_eq!(cell(&output, "summary", "n", 1), 15.0);
    assert_eq!(cell(&output, "summary", "events", 0), 3.0);
    assert_eq!(cell(&output, "summary", "events", 1), 9.0);
    assert_eq!(cell(&output, "cases", "n", 0), 26.0);
    assert_eq!(cell(&output, "cases", "missing", 0), 0.0);
}

/// Small fixture: times 2,3,3,5,7,8 with events 1,1,0,1,0,1.
fn fixture_a_data() -> stat_data::Dataset {
    dataset(
        DatasetBuilder::new()
            .numeric("time", &[2.0, 3.0, 3.0, 5.0, 7.0, 8.0])
            .numeric("status", &[1.0, 1.0, 0.0, 1.0, 0.0, 1.0]),
    )
}

fn plain_request() -> MethodRequest {
    MethodRequest::new(KM_URI, "ds-1")
        .with_role("time", &["time"])
        .with_role("status", &["status"])
}

#[test]
fn kaplan_meier_fixture_and_zero_survival() {
    let output = run(&fixture_a_data(), &plain_request());
    let survival = numbers(table(&output, "steps"), "survival");
    let errors = numbers(table(&output, "steps"), "se");
    assert_eq!(survival.len(), 4);
    assert!(close(survival[0], 5.0 / 6.0, 1e-12), "{survival:?}");
    assert!(close(survival[1], 2.0 / 3.0, 1e-12));
    assert!(close(survival[2], 4.0 / 9.0, 1e-12));
    assert_eq!(survival[3], 0.0);
    assert!(close(errors[0], 0.15214515486254615, 1e-9), "{errors:?}");
    assert!(close(errors[1], 0.1924500897298753, 1e-9));
    assert!(close(errors[2], 0.22222222222222224, 1e-9));
    // At zero survival the standard error and interval are undefined.
    assert!(errors[3].is_nan());
    assert!(cell(&output, "steps", "lower", 3).is_nan());
    assert!(cell(&output, "steps", "upper", 3).is_nan());
    assert_eq!(cell(&output, "summary", "median", 0), 5.0);
    assert_eq!(cell(&output, "summary", "n", 0), 6.0);
    assert_eq!(cell(&output, "summary", "events", 0), 4.0);
}

#[test]
fn kaplan_meier_plateau_median() {
    // Survival is exactly 0.5 from t=3 until the next event at t=5.
    let data = dataset(
        DatasetBuilder::new()
            .numeric("time", &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0])
            .numeric("status", &[1.0, 1.0, 1.0, 0.0, 1.0, 0.0]),
    );
    let output = run(&data, &plain_request());
    let survival = numbers(table(&output, "steps"), "survival");
    assert!(close(survival[2], 0.5, 1e-12), "{survival:?}");
    assert_eq!(cell(&output, "summary", "median", 0), 4.0);
}

#[test]
fn kaplan_meier_group_without_events() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric("time", &[5.0, 6.0, 1.0, 2.0])
            .numeric("status", &[0.0, 0.0, 1.0, 1.0])
            .numeric("group", &[1.0, 1.0, 2.0, 2.0]),
    );
    let request = MethodRequest::new(KM_URI, "ds-1")
        .with_role("time", &["time"])
        .with_role("status", &["status"])
        .with_role("grouping", &["group"]);
    let output = run(&data, &request);
    let survival = numbers(table(&output, "steps"), "survival");
    assert_eq!(survival.len(), 2, "{survival:?}");
    assert!(close(survival[0], 0.5, 1e-12));
    assert_eq!(survival[1], 0.0);
    let medians = numbers(table(&output, "summary"), "median");
    assert!(medians[0].is_nan(), "{medians:?}");
    // Plateau at 0.5 from t=1 to the next event at t=2.
    assert_eq!(medians[1], 1.5);
}

#[test]
fn kaplan_meier_weighted_undefined() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric("time", &[2.0, 3.0, 3.0, 5.0, 7.0, 8.0])
            .numeric("status", &[1.0, 1.0, 0.0, 1.0, 0.0, 1.0])
            .numeric("w", &[2.0, 1.0, 1.0, 1.0, 1.0, 3.0])
            .weight("w"),
    );
    let output = run(&data, &plain_request());
    let survival = numbers(table(&output, "steps"), "survival");
    assert_eq!(survival.len(), 4);
    assert!(survival.iter().all(|value| value.is_nan()), "{survival:?}");
    assert!(cell(&output, "summary", "median", 0).is_nan());
}

#[test]
fn kaplan_meier_missing_cases_excluded() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric("time", &[2.0, 3.0, 3.0, 5.0, 7.0, 8.0, f64::NAN, 4.0])
            .numeric("status", &[1.0, 1.0, 0.0, 1.0, 0.0, 1.0, 1.0, f64::NAN]),
    );
    let output = run(&data, &plain_request());
    assert_eq!(cell(&output, "cases", "n", 0), 6.0);
    assert_eq!(cell(&output, "cases", "missing", 0), 2.0);
    assert_eq!(cell(&output, "summary", "median", 0), 5.0);
}

const LUNG_TIME: [f64; 228] = [
    306.0, 455.0, 1010.0, 210.0, 883.0, 1022.0, 310.0, 361.0, 218.0, 166.0, 170.0, 654.0, 728.0,
    71.0, 567.0, 144.0, 613.0, 707.0, 61.0, 88.0, 301.0, 81.0, 624.0, 371.0, 394.0, 520.0, 574.0,
    118.0, 390.0, 12.0, 473.0, 26.0, 533.0, 107.0, 53.0, 122.0, 814.0, 965.0, 93.0, 731.0, 460.0,
    153.0, 433.0, 145.0, 583.0, 95.0, 303.0, 519.0, 643.0, 765.0, 735.0, 189.0, 53.0, 246.0, 689.0,
    65.0, 5.0, 132.0, 687.0, 345.0, 444.0, 223.0, 175.0, 60.0, 163.0, 65.0, 208.0, 821.0, 428.0,
    230.0, 840.0, 305.0, 11.0, 132.0, 226.0, 426.0, 705.0, 363.0, 11.0, 176.0, 791.0, 95.0, 196.0,
    167.0, 806.0, 284.0, 641.0, 147.0, 740.0, 163.0, 655.0, 239.0, 88.0, 245.0, 588.0, 30.0, 179.0,
    310.0, 477.0, 166.0, 559.0, 450.0, 364.0, 107.0, 177.0, 156.0, 529.0, 11.0, 429.0, 351.0, 15.0,
    181.0, 283.0, 201.0, 524.0, 13.0, 212.0, 524.0, 288.0, 363.0, 442.0, 199.0, 550.0, 54.0, 558.0,
    207.0, 92.0, 60.0, 551.0, 543.0, 293.0, 202.0, 353.0, 511.0, 267.0, 511.0, 371.0, 387.0, 457.0,
    337.0, 201.0, 404.0, 222.0, 62.0, 458.0, 356.0, 353.0, 163.0, 31.0, 340.0, 229.0, 444.0, 315.0,
    182.0, 156.0, 329.0, 364.0, 291.0, 179.0, 376.0, 384.0, 268.0, 292.0, 142.0, 413.0, 266.0,
    194.0, 320.0, 181.0, 285.0, 301.0, 348.0, 197.0, 382.0, 303.0, 296.0, 180.0, 186.0, 145.0,
    269.0, 300.0, 284.0, 350.0, 272.0, 292.0, 332.0, 285.0, 259.0, 110.0, 286.0, 270.0, 81.0,
    131.0, 225.0, 269.0, 225.0, 243.0, 279.0, 276.0, 135.0, 79.0, 59.0, 240.0, 202.0, 235.0, 105.0,
    224.0, 239.0, 237.0, 173.0, 252.0, 221.0, 185.0, 92.0, 13.0, 222.0, 192.0, 183.0, 211.0, 175.0,
    197.0, 203.0, 116.0, 188.0, 191.0, 105.0, 174.0, 177.0,
];

const LUNG_STATUS: [f64; 228] = [
    1.0, 1.0, 0.0, 1.0, 1.0, 0.0,
    1.0, 1.0, 1.0, 1.0, 1.0, 1.0,
    1.0, 1.0, 1.0, 1.0, 1.0, 1.0,
    1.0, 1.0, 1.0, 1.0, 1.0, 1.0,
    1.0, 1.0, 1.0, 1.0, 1.0, 1.0,
    1.0, 1.0, 1.0, 1.0, 1.0, 1.0,
    1.0, 0.0, 1.0, 1.0, 1.0, 1.0,
    1.0, 1.0, 1.0, 1.0, 1.0, 1.0,
    1.0, 1.0, 1.0, 1.0, 1.0, 1.0,
    1.0, 1.0, 1.0, 1.0, 1.0, 1.0,
    1.0, 1.0, 1.0, 1.0, 1.0, 1.0,
    1.0, 0.0, 1.0, 1.0, 0.0, 1.0,
    1.0, 1.0, 1.0, 1.0, 1.0, 1.0,
    1.0, 1.0, 1.0, 1.0, 0.0, 1.0,
    0.0, 1.0, 1.0, 1.0, 0.0, 1.0,
    1.0, 1.0, 1.0, 1.0, 0.0, 1.0,
    1.0, 1.0, 1.0, 1.0, 0.0, 1.0,
    1.0, 1.0, 1.0, 1.0, 0.0, 1.0,
    1.0, 1.0, 1.0, 1.0, 1.0, 1.0,
    1.0, 1.0, 1.0, 1.0, 1.0, 1.0,
    1.0, 1.0, 1.0, 1.0, 1.0, 1.0,
    1.0, 1.0, 0.0, 0.0, 1.0, 1.0,
    1.0, 0.0, 1.0, 0.0, 1.0, 1.0,
    1.0, 1.0, 1.0, 0.0, 1.0, 1.0,
    0.0, 0.0, 1.0, 1.0, 1.0, 1.0,
    1.0, 0.0, 0.0, 1.0, 1.0, 1.0,
    0.0, 1.0, 1.0, 0.0, 0.0, 1.0,
    0.0, 1.0, 0.0, 0.0, 1.0, 1.0,
    1.0, 1.0, 0.0, 1.0, 1.0, 0.0,
    0.0, 0.0, 1.0, 1.0, 1.0, 0.0,
    0.0, 0.0, 1.0, 0.0, 0.0, 0.0,
    1.0, 0.0, 1.0, 1.0, 1.0, 1.0,
    1.0, 0.0, 1.0, 0.0, 0.0, 0.0,
    0.0, 1.0, 1.0, 1.0, 0.0, 0.0,
    0.0, 1.0, 0.0, 1.0, 0.0, 0.0,
    0.0, 0.0, 0.0, 0.0, 1.0, 0.0,
    0.0, 1.0, 0.0, 0.0, 0.0, 0.0,
    1.0, 0.0, 0.0, 0.0, 0.0, 0.0,
];

const LUNG_AGE: [f64; 228] = [
    74.0, 68.0, 56.0, 57.0, 60.0, 74.0, 68.0, 71.0, 53.0, 61.0, 57.0, 68.0, 68.0, 60.0, 57.0, 67.0,
    70.0, 63.0, 56.0, 57.0, 67.0, 49.0, 50.0, 58.0, 72.0, 70.0, 60.0, 70.0, 53.0, 74.0, 69.0, 73.0,
    48.0, 60.0, 61.0, 62.0, 65.0, 66.0, 74.0, 64.0, 70.0, 73.0, 59.0, 60.0, 68.0, 76.0, 74.0, 63.0,
    74.0, 50.0, 72.0, 63.0, 68.0, 58.0, 59.0, 62.0, 65.0, 57.0, 58.0, 64.0, 75.0, 48.0, 73.0, 65.0,
    69.0, 68.0, 67.0, 64.0, 68.0, 67.0, 63.0, 48.0, 74.0, 40.0, 53.0, 71.0, 51.0, 56.0, 81.0, 73.0,
    59.0, 55.0, 42.0, 44.0, 44.0, 71.0, 62.0, 61.0, 44.0, 72.0, 63.0, 70.0, 66.0, 57.0, 69.0, 72.0,
    69.0, 71.0, 64.0, 70.0, 58.0, 69.0, 56.0, 63.0, 59.0, 66.0, 54.0, 67.0, 55.0, 75.0, 69.0, 44.0,
    80.0, 75.0, 54.0, 76.0, 49.0, 68.0, 66.0, 80.0, 75.0, 60.0, 69.0, 72.0, 70.0, 66.0, 50.0, 64.0,
    77.0, 48.0, 59.0, 53.0, 47.0, 55.0, 67.0, 74.0, 58.0, 56.0, 54.0, 56.0, 73.0, 74.0, 76.0, 65.0,
    57.0, 53.0, 71.0, 54.0, 82.0, 59.0, 70.0, 60.0, 62.0, 53.0, 55.0, 69.0, 68.0, 62.0, 63.0, 56.0,
    62.0, 44.0, 69.0, 63.0, 64.0, 57.0, 60.0, 46.0, 61.0, 65.0, 61.0, 58.0, 56.0, 43.0, 53.0, 59.0,
    56.0, 55.0, 53.0, 74.0, 60.0, 39.0, 66.0, 65.0, 51.0, 45.0, 72.0, 58.0, 64.0, 53.0, 72.0, 52.0,
    50.0, 64.0, 71.0, 70.0, 63.0, 64.0, 52.0, 60.0, 64.0, 73.0, 63.0, 50.0, 63.0, 62.0, 55.0, 50.0,
    69.0, 59.0, 60.0, 67.0, 69.0, 64.0, 65.0, 65.0, 41.0, 76.0, 70.0, 57.0, 67.0, 71.0, 76.0, 77.0,
    39.0, 75.0, 66.0, 58.0,
];

const LUNG_SEX: [f64; 228] = [
    1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 2.0, 2.0, 1.0, 1.0, 1.0, 2.0, 2.0, 1.0, 1.0, 1.0, 1.0, 1.0, 2.0,
    1.0, 1.0, 2.0, 1.0, 1.0, 1.0, 2.0, 1.0, 1.0, 1.0, 1.0, 2.0, 1.0, 1.0, 2.0, 1.0, 2.0, 1.0, 2.0,
    1.0, 2.0, 1.0, 2.0, 2.0, 2.0, 1.0, 2.0, 1.0, 1.0, 1.0, 2.0, 2.0, 1.0, 1.0, 1.0, 1.0, 1.0, 2.0,
    1.0, 2.0, 2.0, 2.0, 1.0, 1.0, 2.0, 1.0, 1.0, 2.0, 2.0, 1.0, 1.0, 1.0, 2.0, 1.0, 1.0, 2.0, 2.0,
    2.0, 2.0, 1.0, 1.0, 1.0, 1.0, 1.0, 2.0, 1.0, 1.0, 2.0, 1.0, 2.0, 1.0, 1.0, 1.0, 1.0, 2.0, 2.0,
    1.0, 1.0, 1.0, 1.0, 2.0, 2.0, 2.0, 1.0, 1.0, 1.0, 1.0, 2.0, 1.0, 1.0, 2.0, 1.0, 1.0, 1.0, 2.0,
    2.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 2.0, 2.0, 1.0, 1.0, 1.0, 1.0, 1.0, 2.0, 2.0, 2.0, 1.0, 1.0,
    2.0, 1.0, 2.0, 2.0, 1.0, 1.0, 1.0, 2.0, 1.0, 1.0, 2.0, 1.0, 2.0, 1.0, 1.0, 1.0, 2.0, 1.0, 1.0,
    2.0, 2.0, 1.0, 1.0, 2.0, 1.0, 1.0, 2.0, 2.0, 2.0, 1.0, 1.0, 1.0, 2.0, 2.0, 1.0, 1.0, 1.0, 1.0,
    2.0, 1.0, 2.0, 1.0, 2.0, 1.0, 2.0, 2.0, 2.0, 1.0, 1.0, 2.0, 2.0, 2.0, 2.0, 2.0, 1.0, 1.0, 1.0,
    1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 2.0, 1.0, 2.0, 1.0, 2.0, 1.0, 2.0, 2.0, 2.0, 1.0, 2.0, 2.0, 1.0,
    2.0, 2.0, 1.0, 1.0, 2.0, 1.0, 1.0, 2.0, 1.0, 2.0, 2.0, 1.0, 2.0, 1.0, 1.0, 1.0, 2.0, 1.0, 2.0,
];

const LUNG_ECOG: [f64; 228] = [
    1.0,
    0.0,
    0.0,
    1.0,
    0.0,
    1.0,
    2.0,
    2.0,
    1.0,
    2.0,
    1.0,
    2.0,
    1.0,
    f64::NAN,
    1.0,
    1.0,
    1.0,
    2.0,
    2.0,
    1.0,
    1.0,
    0.0,
    1.0,
    0.0,
    0.0,
    1.0,
    0.0,
    3.0,
    1.0,
    2.0,
    1.0,
    2.0,
    2.0,
    2.0,
    2.0,
    2.0,
    2.0,
    1.0,
    2.0,
    1.0,
    1.0,
    2.0,
    0.0,
    2.0,
    1.0,
    2.0,
    0.0,
    1.0,
    0.0,
    1.0,
    1.0,
    0.0,
    0.0,
    0.0,
    1.0,
    0.0,
    0.0,
    2.0,
    1.0,
    1.0,
    2.0,
    1.0,
    1.0,
    1.0,
    1.0,
    2.0,
    2.0,
    0.0,
    0.0,
    1.0,
    0.0,
    1.0,
    2.0,
    1.0,
    1.0,
    1.0,
    0.0,
    1.0,
    0.0,
    0.0,
    0.0,
    1.0,
    1.0,
    1.0,
    1.0,
    1.0,
    1.0,
    0.0,
    1.0,
    2.0,
    0.0,
    1.0,
    1.0,
    1.0,
    0.0,
    2.0,
    1.0,
    1.0,
    1.0,
    0.0,
    0.0,
    1.0,
    1.0,
    1.0,
    2.0,
    1.0,
    1.0,
    1.0,
    1.0,
    2.0,
    0.0,
    1.0,
    1.0,
    0.0,
    1.0,
    2.0,
    2.0,
    2.0,
    2.0,
    1.0,
    0.0,
    2.0,
    1.0,
    2.0,
    0.0,
    1.0,
    1.0,
    1.0,
    2.0,
    0.0,
    1.0,
    1.0,
    0.0,
    1.0,
    0.0,
    2.0,
    1.0,
    2.0,
    1.0,
    0.0,
    2.0,
    1.0,
    2.0,
    1.0,
    1.0,
    1.0,
    0.0,
    1.0,
    0.0,
    0.0,
    1.0,
    0.0,
    0.0,
    1.0,
    2.0,
    2.0,
    1.0,
    2.0,
    1.0,
    1.0,
    0.0,
    1.0,
    2.0,
    1.0,
    1.0,
    0.0,
    1.0,
    0.0,
    1.0,
    0.0,
    1.0,
    0.0,
    1.0,
    0.0,
    1.0,
    1.0,
    2.0,
    1.0,
    1.0,
    0.0,
    0.0,
    0.0,
    0.0,
    1.0,
    0.0,
    0.0,
    2.0,
    0.0,
    1.0,
    0.0,
    1.0,
    2.0,
    1.0,
    1.0,
    1.0,
    0.0,
    1.0,
    1.0,
    0.0,
    1.0,
    1.0,
    1.0,
    0.0,
    0.0,
    0.0,
    2.0,
    0.0,
    2.0,
    1.0,
    1.0,
    0.0,
    1.0,
    1.0,
    2.0,
    1.0,
    1.0,
    1.0,
    2.0,
    2.0,
    0.0,
    1.0,
    1.0,
    1.0,
    1.0,
    0.0,
    2.0,
    1.0,
    1.0,
];

fn lung_data() -> stat_data::Dataset {
    dataset(
        DatasetBuilder::new()
            .numeric("time", &LUNG_TIME)
            .numeric("status", &LUNG_STATUS)
            .numeric("age", &LUNG_AGE)
            .numeric("sex", &LUNG_SEX)
            .numeric("ecog", &LUNG_ECOG),
    )
}

fn cox_request(predictors: &[&str]) -> MethodRequest {
    MethodRequest::new(COX_URI, "ds-1")
        .with_role("time", &["time"])
        .with_role("status", &["status"])
        .with_role("predictors", predictors)
}

fn coefficient(output: &MethodResult, key: &str, row: usize) -> f64 {
    cell(output, "coefficients", key, row)
}

#[test]
fn cox_lung_sex_printed() {
    let output = run(&lung_data(), &cox_request(&["sex"]));
    assert!(close(
        coefficient(&output, "estimate", 0),
        -0.531023540005767,
        1e-6
    ));
    assert_printed(coefficient(&output, "estimate", 0), "-0.5310");
    assert_printed(coefficient(&output, "se", 0), "0.1672");
    assert_printed(coefficient(&output, "z", 0), "-3.176");
    assert_printed(coefficient(&output, "p", 0), "0.00149");
    assert!(close(
        coefficient(&output, "hazard_ratio", 0),
        0.5880028171604615,
        1e-6
    ));
    assert_printed(coefficient(&output, "hazard_ratio", 0), "0.5880");
    assert!(close(
        cell(&output, "summary", "loglik", 0),
        -744.5929990249549,
        1e-6
    ));
    assert!(close(
        cell(&output, "summary", "concordance", 0),
        0.5785460726963652,
        1e-9
    ));
    assert_printed(cell(&output, "summary", "concordance", 0), "0.579");
    assert_eq!(cell(&output, "summary", "n", 0), 228.0);
    assert_eq!(cell(&output, "summary", "events", 0), 165.0);
    assert!(cell(&output, "summary", "iterations", 0) >= 1.0);
}

#[test]
fn cox_lung_age_sex_printed() {
    let output = run(&lung_data(), &cox_request(&["age", "sex"]));
    assert!(close(
        coefficient(&output, "estimate", 0),
        0.01704533185016522,
        1e-6
    ));
    assert_printed(coefficient(&output, "estimate", 0), "0.017045");
    assert_printed(coefficient(&output, "se", 0), "0.009223");
    assert!(close(
        coefficient(&output, "estimate", 1),
        -0.5132185198361829,
        1e-6
    ));
    assert_printed(coefficient(&output, "estimate", 1), "-0.513219");
    assert!(close(
        cell(&output, "summary", "concordance", 0),
        0.6026948652567372,
        1e-6
    ));
}

#[test]
fn cox_lung_three_predictors_printed() {
    let output = run(&lung_data(), &cox_request(&["age", "sex", "ecog"]));
    assert_eq!(cell(&output, "cases", "n", 0), 227.0);
    assert_eq!(cell(&output, "cases", "missing", 0), 1.0);
    assert!(close(
        coefficient(&output, "estimate", 0),
        0.011066764596118751,
        1e-6
    ));
    assert!(close(
        coefficient(&output, "estimate", 1),
        -0.5526123955318365,
        1e-6
    ));
    assert!(close(
        coefficient(&output, "estimate", 2),
        0.46372847511573195,
        1e-6
    ));
    assert_printed(coefficient(&output, "estimate", 0), "0.011067");
    assert_printed(coefficient(&output, "estimate", 1), "-0.552612");
    assert_printed(coefficient(&output, "estimate", 2), "0.463728");
    assert!(close(
        coefficient(&output, "se", 0),
        0.009267411014365672,
        1e-6
    ));
    assert!(close(
        coefficient(&output, "se", 1),
        0.16773905378342224,
        1e-6
    ));
    assert!(close(
        coefficient(&output, "se", 2),
        0.11357726616137127,
        1e-6
    ));
    assert_printed(coefficient(&output, "hazard_ratio", 2), "1.5900");
    assert!(close(
        cell(&output, "summary", "loglik", 0),
        -729.2301213748624,
        1e-6
    ));
    assert!(close(
        cell(&output, "summary", "concordance", 0),
        0.6370486497420855,
        1e-6
    ));
    assert_printed(cell(&output, "summary", "concordance", 0), "0.637");
    assert_eq!(cell(&output, "summary", "events", 0), 164.0);
}

#[test]
fn cox_ties_fixture_efron() {
    // Tied event times at t=1: the Efron log-likelihood differs from
    // the Breslow value (-5.1397123) while the coefficient is ln(3).
    let data = dataset(
        DatasetBuilder::new()
            .numeric("time", &[1.0, 1.0, 2.0, 3.0, 4.0, 5.0])
            .numeric("status", &[1.0, 1.0, 1.0, 0.0, 1.0, 0.0])
            .numeric("x", &[0.0, 1.0, 1.0, 0.0, 1.0, 0.0]),
    );
    let output = run(&data, &cox_request(&["x"]));
    assert!(
        close(
            coefficient(&output, "estimate", 0),
            1.0986122886681098,
            1e-6
        ),
        "{}",
        coefficient(&output, "estimate", 0)
    );
    assert!(
        close(coefficient(&output, "se", 0), 1.1547005383792517, 1e-6),
        "{}",
        coefficient(&output, "se", 0)
    );
    assert!(close(
        cell(&output, "summary", "loglik", 0),
        -4.957390779577444,
        1e-6
    ));
    assert!(close(
        cell(&output, "summary", "concordance", 0),
        0.625,
        1e-12
    ));
}

#[test]
fn cox_singular_design_is_undefined() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric("time", &[5.0, 3.0, 8.0, 2.0, 6.0, 4.0, 7.0, 9.0])
            .numeric("status", &[1.0, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0, 1.0])
            .numeric("x1", &[0.0, 1.0, 2.0, 3.0, 0.0, 1.0, 2.0, 3.0])
            .numeric("x2", &[0.0, 2.0, 4.0, 6.0, 0.0, 2.0, 4.0, 6.0]),
    );
    let output = run(&data, &cox_request(&["x1", "x2"]));
    let estimates = numbers(table(&output, "coefficients"), "estimate");
    assert!(
        estimates.iter().all(|value| value.is_nan()),
        "{estimates:?}"
    );
}

#[test]
fn cox_separation_is_undefined() {
    // Every event has x = 1: the coefficient diverges.
    let data = dataset(
        DatasetBuilder::new()
            .numeric("time", &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0])
            .numeric("status", &[1.0, 1.0, 1.0, 0.0, 0.0, 0.0])
            .numeric("x", &[1.0, 1.0, 1.0, 0.0, 0.0, 0.0]),
    );
    let output = run(&data, &cox_request(&["x"]));
    let estimates = numbers(table(&output, "coefficients"), "estimate");
    assert!(
        estimates.iter().all(|value| value.is_nan()),
        "{estimates:?}"
    );
}

#[test]
fn cox_weighted_cases_are_undefined() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric("time", &[1.0, 1.0, 2.0, 3.0, 4.0, 5.0])
            .numeric("status", &[1.0, 1.0, 1.0, 0.0, 1.0, 0.0])
            .numeric("x", &[0.0, 1.0, 1.0, 0.0, 1.0, 0.0])
            .numeric("w", &[2.0, 1.0, 1.0, 1.0, 1.0, 1.0])
            .weight("w"),
    );
    let output = run(&data, &cox_request(&["x"]));
    let estimates = numbers(table(&output, "coefficients"), "estimate");
    assert!(
        estimates.iter().all(|value| value.is_nan()),
        "{estimates:?}"
    );
}

#[test]
fn validation_reports_request_problems() {
    let data = fixture_a_data();
    let good_km = plain_request();
    assert!(issues(&data, &good_km).is_empty());
    let no_status = MethodRequest::new(KM_URI, "ds-1").with_role("time", &["time"]);
    assert!(!issues(&data, &no_status).is_empty());
    let same_variable = MethodRequest::new(KM_URI, "ds-1")
        .with_role("time", &["time"])
        .with_role("status", &["time"]);
    assert!(!issues(&data, &same_variable).is_empty());
    let two_groupings = plain_request().with_role("grouping", &["time", "status"]);
    assert!(!issues(&data, &two_groupings).is_empty());
    let bad_status = dataset(
        DatasetBuilder::new()
            .numeric("time", &[1.0, 2.0, 3.0])
            .numeric("status", &[1.0, 2.0, 0.0]),
    );
    assert!(!issues(&bad_status, &plain_request()).is_empty());
    let negative_time = dataset(
        DatasetBuilder::new()
            .numeric("time", &[1.0, -2.0, 3.0])
            .numeric("status", &[1.0, 1.0, 0.0]),
    );
    assert!(!issues(&negative_time, &plain_request()).is_empty());
    let no_predictors = MethodRequest::new(COX_URI, "ds-1")
        .with_role("time", &["time"])
        .with_role("status", &["status"]);
    assert!(!issues(&data, &no_predictors).is_empty());
    let predictor_is_time = MethodRequest::new(COX_URI, "ds-1")
        .with_role("time", &["time"])
        .with_role("status", &["status"])
        .with_role("predictors", &["time"]);
    assert!(!issues(&data, &predictor_is_time).is_empty());
}
