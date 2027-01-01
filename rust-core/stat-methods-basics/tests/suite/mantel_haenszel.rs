use stat_contract::{MethodRequest, MethodResult};
use stat_data::testing::DatasetBuilder;

use crate::{assert_close, assert_printed, dataset, issues, numbers, run, table};

const ID: &str = "general.crosstabs.mantel_haenszel";

fn request() -> MethodRequest {
    MethodRequest::new(ID, "ds-1")
        .with_role("group", &["row"])
        .with_role("outcome", &["column"])
        .with_role("stratum", &["stratum"])
}

/// Each stratum is [a, b, c, d] with a = exposed and event, as in the variable coding below.
fn analyse(strata: &[&[f64; 4]]) -> MethodResult {
    analyse_with(strata, &request())
}

fn analyse_with(strata: &[&[f64; 4]], request: &MethodRequest) -> MethodResult {
    let (mut group, mut outcome, mut stratum, mut counts) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for (s, cells) in strata.iter().enumerate() {
        let [a, b, c, d] = **cells;
        for (g, o, n) in [(1.0, 1.0, a), (1.0, 0.0, b), (0.0, 1.0, c), (0.0, 0.0, d)] {
            if n > 0.0 {
                group.push(g);
                outcome.push(o);
                stratum.push((s + 1) as f64);
                counts.push(n);
            }
        }
    }
    let data = dataset(
        DatasetBuilder::new()
            .numeric("row", &group)
            .numeric("column", &outcome)
            .numeric("stratum", &stratum)
            .numeric("n", &counts)
            .weight("n"),
    );
    run(&data, request)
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

/// The (estimate, lower, upper) of the pooled odds ratio row.
fn odds_row(result: &MethodResult) -> (f64, f64, f64) {
    let effects = table(result, "effects");
    (
        numbers(effects, "estimate")[0],
        numbers(effects, "ci_lower")[0],
        numbers(effects, "ci_upper")[0],
    )
}

const STRATA_2: &[&[f64; 4]] = &[
    &[20.0, 14.0, 10.0, 24.0],
    &[15.0, 12.0, 3.0, 15.0],
    &[3.0, 2.0, 3.0, 2.0],
    &[12.0, 3.0, 7.0, 5.0],
    &[1.0, 0.0, 3.0, 2.0],
];

const STRATA_1: &[&[f64; 4]] = &[
    &[0.0, 0.0, 6.0, 5.0],
    &[3.0, 0.0, 3.0, 6.0],
    &[6.0, 2.0, 0.0, 4.0],
    &[5.0, 6.0, 1.0, 0.0],
    &[2.0, 5.0, 0.0, 0.0],
];

#[test]
fn published_tables() {
    // R package DescTools, `mantelhaen.test`, five strata.
    let corrected = analyse_with(STRATA_2, &request().with_option("correction", true));
    let (statistic, df, p) = test_row(&corrected);
    assert_printed(statistic, "11.8852");
    assert_eq!(df, 1.0);
    assert_printed(p, "0.000566");
    let (odds, low, high) = odds_row(&corrected);
    assert_printed(odds, "3.5912");
    assert_printed(low, "1.781135");
    assert_printed(high, "7.240633");
    // Without the correction.
    let (statistic, _, p) = test_row(&analyse(STRATA_2));
    assert_printed(statistic, "13.0466");
    assert_printed(p, "0.000304");
    // The strata table lists the cells and each stratum's odds ratio.
    let result = analyse(STRATA_2);
    let strata_table = table(&result, "strata");
    assert_eq!(
        numbers(strata_table, "exposed_events"),
        [20.0, 15.0, 3.0, 12.0, 1.0]
    );
    assert_eq!(
        numbers(strata_table, "cases"),
        [68.0, 45.0, 10.0, 27.0, 6.0]
    );
    assert_printed(numbers(strata_table, "odds_ratio")[0], "3.4286");

    // The `mantelhaen.test` example with empty margins: the pooled ratio is exactly 7.
    let corrected = analyse_with(STRATA_1, &request().with_option("correction", true));
    let (statistic, _, p) = test_row(&corrected);
    assert_printed(statistic, "3.9286");
    assert_printed(p, "0.04747");
    let (odds, low, high) = odds_row(&corrected);
    assert_close(odds, 7.0, 1e-12);
    assert_printed(low, "1.026713");
    assert_printed(high, "47.725133");
}

#[test]
fn sparse_strata() {
    // Three strata; the Robins-Breslow-Greenland interval is the wide one.
    let strata: &[&[f64; 4]] = &[
        &[10.0, 3.0, 2.0, 15.0],
        &[8.0, 10.0, 5.0, 20.0],
        &[2.0, 9.0, 1.0, 12.0],
    ];
    let (statistic, _, p) = test_row(&analyse(strata));
    assert_printed(statistic, "13.3638");
    assert_printed(p, "0.0002565");
    let corrected = analyse_with(strata, &request().with_option("correction", true));
    assert_printed(test_row(&corrected).0, "11.7422");
    let (odds, low, high) = odds_row(&analyse(strata));
    assert_printed(odds, "5.5938");
    assert_printed(low, "2.117169");
    assert_printed(high, "14.779682");
}

#[test]
fn exchanged_categories_invert_the_ratio() {
    let inverted = analyse_with(STRATA_2, &request().with_option("exposed", "first"));
    assert_printed(odds_row(&inverted).0, "0.2785");
    // Comparing the first outcome category instead also inverts it.
    let event = analyse_with(STRATA_2, &request().with_option("event", "first"));
    assert_printed(odds_row(&event).0, "0.2785");
}

#[test]
fn validation() {
    let strata: &[&[f64; 4]] = &[&[20.0, 14.0, 10.0, 24.0], &[15.0, 12.0, 3.0, 15.0]];
    let same = MethodRequest::new(ID, "ds-1")
        .with_role("group", &["row"])
        .with_role("outcome", &["column"])
        .with_role("stratum", &["row"]);
    let (mut group, mut outcome, mut stratum, mut counts) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for (s, cells) in strata.iter().enumerate() {
        let [a, b, c, d] = **cells;
        for (g, o, n) in [(1.0, 1.0, a), (1.0, 0.0, b), (0.0, 1.0, c), (0.0, 0.0, d)] {
            group.push(g);
            outcome.push(o);
            stratum.push((s + 1) as f64);
            counts.push(n);
        }
    }
    let data = dataset(
        DatasetBuilder::new()
            .numeric("row", &group)
            .numeric("column", &outcome)
            .numeric("stratum", &stratum)
            .numeric("n", &counts)
            .weight("n"),
    );
    assert_eq!(issues(&data, &same), ["E_INVALID_REQUEST"]);
}
