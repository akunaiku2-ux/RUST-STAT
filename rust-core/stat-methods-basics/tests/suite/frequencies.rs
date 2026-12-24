use stat_contract::{MethodRequest, MissingRule, Scalar};
use stat_data::testing::DatasetBuilder;

use crate::{
    assert_close, assert_printed, charts, column, dataset, numbers, repeated, run, table, texts,
};

const ID: &str = "general.descriptives.frequencies";

fn request(variables: &[&str]) -> MethodRequest {
    MethodRequest::new(ID, "ds-1").with_role("variables", variables)
}

/// SPSS Frequencies output for the mathematics scores of 30 students.
#[test]
fn spss_percentages() {
    let counts = [
        (80.0, 3),
        (81.0, 2),
        (82.0, 4),
        (84.0, 3),
        (85.0, 2),
        (86.0, 2),
        (87.0, 2),
        (88.0, 4),
        (89.0, 3),
        (90.0, 3),
        (92.0, 1),
        (95.0, 1),
    ];
    let data = dataset(DatasetBuilder::new().numeric("score", &repeated(&counts)));
    let result = run(&data, &request(&["score"]));
    let frequencies = table(&result, "frequencies_1");
    let percent = [
        "10.0", "6.7", "13.3", "10.0", "6.7", "6.7", "6.7", "13.3", "10.0", "10.0", "3.3", "3.3",
    ];
    let cumulative = [
        "10.0", "16.7", "30.0", "40.0", "46.7", "53.3", "60.0", "73.3", "83.3", "93.3", "96.7",
        "100.0",
    ];
    for (index, (percent, cumulative)) in percent.iter().zip(cumulative).enumerate() {
        assert_printed(numbers(frequencies, "percent")[index], percent);
        assert_printed(numbers(frequencies, "valid_percent")[index], percent);
        assert_printed(
            numbers(frequencies, "cumulative_percent")[index],
            cumulative,
        );
    }
    assert_eq!(numbers(frequencies, "count")[12], 30.0);
    // SPSS shows the smallest mode, 82, and says that there are more.
    assert_eq!(texts(table(&result, "statistics"), "mode"), ["82, 88"]);
}

/// SAS UNIVARIATE example 4.2.
#[test]
fn sas_modes() {
    let scores = [
        81, 97, 78, 99, 77, 81, 84, 86, 86, 97, 85, 86, 94, 76, 75, 42, 91, 90, 88, 86, 97, 97, 89,
        69, 72, 82, 83, 81, 80, 81,
    ];
    let scores = scores.map(Some);
    let data = dataset(DatasetBuilder::new().integer("score", &scores));
    let result = run(&data, &request(&["score"]));
    let statistics = table(&result, "statistics");
    assert_eq!(texts(statistics, "mode"), ["81, 86, 97"]);
    assert_eq!(numbers(statistics, "mode_count"), [4.0]);
}

#[test]
fn missing_codes_have_their_own_rows() {
    let builder = DatasetBuilder::new()
        .numeric("x", &[1.0, 2.0, 1.0, 9.0, f64::NAN, 8.0, 9.0, 1.0])
        .value_labels(&[(1.0, "Yes"), (2.0, "No"), (9.0, "Refused")])
        .user_missing(MissingRule::Value(Scalar::Number(9.0)))
        .user_missing(MissingRule::Value(Scalar::Number(8.0)));
    let result = run(&dataset(builder), &request(&["x"]));
    let frequencies = table(&result, "frequencies_1");
    assert_eq!(
        texts(frequencies, "value"),
        ["1", "2", "Total", "8", "9", "System missing", ""]
    );
    assert_eq!(
        texts(frequencies, "label"),
        ["Yes", "No", "", "", "Refused", "", ""]
    );
    assert_eq!(
        numbers(frequencies, "count"),
        [3.0, 1.0, 4.0, 1.0, 2.0, 1.0, 8.0]
    );
    assert_eq!(numbers(frequencies, "percent")[0], 37.5);
    assert_eq!(numbers(frequencies, "valid_percent")[0], 75.0);
    assert!(column(frequencies, "valid_percent")[4].is_null());
    assert_eq!(numbers(frequencies, "percent")[6], 100.0);
    assert!(frequencies.notes.is_empty());
}

#[test]
fn values_can_be_ordered_and_combined() {
    let texts_in = ["b", "a", "c", "c", "c", "b", "d"].map(Some);
    let data = dataset(DatasetBuilder::new().text("g", &texts_in));
    let order = |order: &str| {
        let result = run(&data, &request(&["g"]).with_option("order", order));
        let table = table(&result, "frequencies_1");
        texts(table, "value")[..4].concat()
    };
    assert_eq!(order("value_ascending"), "abcd");
    assert_eq!(order("value_descending"), "dcba");
    assert_eq!(order("count_descending"), "cbad");
    assert_eq!(order("count_ascending"), "adbc");
    let request = request(&["g"])
        .with_option("order", "count_descending")
        .with_option("max_categories", 2);
    let result = run(&data, &request);
    let frequencies = table(&result, "frequencies_1");
    assert_eq!(
        texts(frequencies, "value"),
        ["c", "b", "(2 other values)", ""]
    );
    assert_eq!(numbers(frequencies, "count"), [3.0, 2.0, 2.0, 7.0]);
    assert_eq!(result.warnings[0].code, "W_CATEGORIES_COLLAPSED");
}

#[test]
fn weighted_and_split_counts() {
    let builder = DatasetBuilder::new()
        .boolean("yes", &[Some(true), Some(false), Some(true), Some(true)])
        .numeric("w", &[0.5, 1.5, 2.0, 1.0])
        .text("g", &[Some("a"), Some("a"), Some("a"), Some("b")])
        .weight("w")
        .split(&["g"]);
    let result = run(&dataset(builder), &request(&["yes"]));
    let frequencies = table(&result, "frequencies_1");
    assert_eq!(texts(frequencies, "split_1"), ["a", "a", "a", "b", "b"]);
    assert_eq!(numbers(frequencies, "count"), [1.5, 2.5, 4.0, 1.0, 1.0]);
    assert_close(numbers(frequencies, "percent")[1], 62.5, 1e-15);
    assert_eq!(charts(&result)[0].series.len(), 2);
}

#[test]
fn a_mode_needs_a_repeated_value() {
    let builder = DatasetBuilder::new()
        .numeric("different", &[1.0, 2.0, 3.0])
        .numeric("empty", &[f64::NAN; 3])
        .text("blank", &[Some(""), Some(""), Some("x")]);
    let result = run(
        &dataset(builder),
        &request(&["different", "empty", "blank"]),
    );
    let statistics = table(&result, "statistics");
    assert_eq!(texts(statistics, "mode"), ["", "", "\"\""]);
    let notes = statistics.notes.join(" ");
    assert!(
        notes.contains("(different): no value occurs more than once"),
        "{notes}"
    );
    assert!(notes.contains("(empty): there are no values"), "{notes}");
    assert_eq!(
        numbers(table(&result, "frequencies_2"), "percent"),
        [100.0, 100.0]
    );
}
