use stat_contract::{MethodRequest, MethodResult};
use stat_data::testing::DatasetBuilder;

use crate::{assert_close, assert_printed, crosstab, dataset, issues, numbers, run, table};

const ID: &str = "general.crosstabs.cochran_q";

fn analyse(rows: &[&[f64]]) -> MethodResult {
    analyse_weighted(rows, &[])
}

fn analyse_weighted(rows: &[&[f64]], weights: &[f64]) -> MethodResult {
    let k = rows[0].len();
    let names: Vec<String> = (1..=k).map(|j| format!("v{j}")).collect();
    let mut builder = DatasetBuilder::new();
    for (j, name) in names.iter().enumerate() {
        let column: Vec<f64> = rows.iter().map(|row| row[j]).collect();
        builder = builder.numeric(name, &column);
    }
    if !weights.is_empty() {
        builder = builder.numeric("w", weights).weight("w");
    }
    let roles: Vec<&str> = names.iter().map(|name| name.as_str()).collect();
    run(
        &dataset(builder),
        &MethodRequest::new(ID, "ds-1").with_role("variables", &roles),
    )
}

/// The (statistic, df, p) of the single test row.
fn test_row(result: &MethodResult) -> (f64, f64, f64) {
    let tests = table(result, "tests");
    (
        numbers(tests, "statistic")[0],
        numbers(tests, "df")[0],
        numbers(tests, "p")[0],
    )
}

const TABLE_1: &[&[f64]] = &[
    &[1.0, 0.0, 1.0, 1.0],
    &[0.0, 1.0, 1.0, 1.0],
    &[1.0, 1.0, 1.0, 0.0],
    &[0.0, 1.0, 0.0, 0.0],
    &[0.0, 1.0, 0.0, 0.0],
    &[1.0, 0.0, 1.0, 0.0],
    &[0.0, 1.0, 0.0, 0.0],
    &[1.0, 1.0, 1.0, 1.0],
    &[0.0, 1.0, 0.0, 0.0],
];

const TABLE_2: &[&[f64]] = &[
    &[0.0, 0.0, 1.0, 1.0, 0.0],
    &[0.0, 1.0, 0.0, 1.0, 0.0],
    &[0.0, 1.0, 1.0, 0.0, 1.0],
    &[1.0, 0.0, 0.0, 0.0, 1.0],
    &[1.0, 1.0, 0.0, 0.0, 0.0],
    &[1.0, 0.0, 1.0, 0.0, 0.0],
    &[0.0, 1.0, 0.0, 0.0, 0.0],
    &[0.0, 0.0, 1.0, 1.0, 0.0],
    &[0.0, 0.0, 0.0, 0.0, 0.0],
];

#[test]
fn published_tables() {
    // R package DescTools, `CochranQTest` examples.
    let (statistic, df, p) = test_row(&analyse(TABLE_1));
    assert_printed(statistic, "4.2");
    assert_eq!(df, 3.0);
    assert_printed(p, "0.2407");
    let result = analyse(TABLE_1);
    let conditions = table(&result, "conditions");
    assert_eq!(numbers(conditions, "successes"), [4.0, 7.0, 5.0, 3.0]);
    assert_eq!(numbers(conditions, "cases"), [9.0; 4]);

    let (statistic, df, p) = test_row(&analyse(TABLE_2));
    assert_printed(statistic, "1.2174");
    assert_eq!(df, 4.0);
    assert_printed(p, "0.8752");
}

#[test]
fn with_two_variables_it_is_mcnemar() {
    // The paired table [[20, 8], [3, 12]] as subjects: 20 of (1,1), 8 of (1,0), 3 of (0,1),
    // 12 of (0,0). Cochran's Q with k = 2 is McNemar's uncorrected chi-squared.
    let mut rows: Vec<[f64; 2]> = Vec::new();
    for (row, count) in [
        ([1.0, 1.0], 20),
        ([1.0, 0.0], 8),
        ([0.0, 1.0], 3),
        ([0.0, 0.0], 12),
    ] {
        rows.extend(std::iter::repeat_n(row, count));
    }
    let references: Vec<&[f64]> = rows.iter().map(|row| row.as_slice()).collect();
    let (statistic, df, p) = test_row(&analyse(&references));
    assert_printed(statistic, "2.272727");
    assert_eq!(df, 1.0);
    assert_printed(p, "0.131668");
    let mcnemar = run(
        &dataset(crosstab(&[&[20.0, 8.0], &[3.0, 12.0]])),
        &MethodRequest::new("general.crosstabs.mcnemar", "ds-1")
            .with_role("first", &["row"])
            .with_role("second", &["column"])
            .with_option("method", "uncorrected"),
    );
    let mc = table(&mcnemar, "tests");
    assert_close(statistic, numbers(mc, "statistic")[0], 1e-12);
    assert_close(p, numbers(mc, "p")[0], 1e-12);
}

#[test]
fn weighted_subjects() {
    // Each subject weighted as a frequency; Q of the replicated subjects.
    let rows: &[&[f64]] = &[
        &[1.0, 1.0, 1.0],
        &[1.0, 1.0, 0.0],
        &[1.0, 1.0, 1.0],
        &[0.0, 1.0, 1.0],
        &[1.0, 0.0, 0.0],
        &[0.0, 1.0, 0.0],
        &[0.0, 0.0, 0.0],
        &[1.0, 1.0, 1.0],
        &[0.0, 0.0, 0.0],
        &[1.0, 0.0, 1.0],
        &[0.0, 1.0, 1.0],
        &[1.0, 1.0, 0.0],
    ];
    let weights = [1.0, 2.0, 1.0, 1.0, 3.0, 1.0, 2.0, 1.0, 1.0, 2.0, 1.0, 1.0];
    let (statistic, df, p) = test_row(&analyse_weighted(rows, &weights));
    assert_printed(statistic, "2.1818");
    assert_eq!(df, 2.0);
    assert_printed(p, "0.3359");
    // Unweighted, as a cross-check of the same table.
    let (statistic, _, p) = test_row(&analyse(rows));
    assert_printed(statistic, "0.8571");
    assert_printed(p, "0.6514");
}

#[test]
fn constant_rows_and_missing() {
    // Every complete case is constant: the denominator is zero.
    let rows: &[&[f64]] = &[&[1.0, 1.0, 1.0], &[0.0, 0.0, 0.0], &[1.0, 1.0, 1.0]];
    let (statistic, _, p) = test_row(&analyse(rows));
    assert!(statistic.is_nan() && p.is_nan());
    // A case with a missing variable is left out of every condition.
    let rows: &[&[f64]] = &[&[1.0, 1.0], &[1.0, 0.0], &[0.0, 1.0], &[f64::NAN, 1.0]];
    let result = analyse(rows);
    let conditions = table(&result, "conditions");
    assert_eq!(numbers(conditions, "cases"), [3.0, 3.0]);
    assert_eq!(numbers(conditions, "successes"), [2.0, 2.0]);
}

#[test]
fn validation() {
    // A variable with three categories.
    let rows: &[&[f64]] = &[&[0.0, 1.0], &[1.0, 2.0], &[2.0, 0.0]];
    let names = ["v1", "v2"];
    let mut builder = DatasetBuilder::new();
    for (j, name) in names.iter().enumerate() {
        let column: Vec<f64> = rows.iter().map(|row| row[j]).collect();
        builder = builder.numeric(name, &column);
    }
    let request = MethodRequest::new(ID, "ds-1").with_role("variables", &names);
    assert!(issues(&dataset(builder), &request).contains(&"E_INVALID_REQUEST".to_string()));
    // The same variable twice.
    let dupe = MethodRequest::new(ID, "ds-1").with_role("variables", &["v1", "v1"]);
    let rows: &[&[f64]] = &[&[1.0, 1.0], &[0.0, 1.0]];
    let data = dataset({
        let mut builder = DatasetBuilder::new();
        for (j, name) in names.iter().enumerate() {
            let column: Vec<f64> = rows.iter().map(|row| row[j]).collect();
            builder = builder.numeric(name, &column);
        }
        builder
    });
    assert!(issues(&data, &dupe).contains(&"E_INVALID_REQUEST".to_string()));
}
