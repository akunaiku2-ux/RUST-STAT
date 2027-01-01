use stat_contract::{MethodRequest, MethodResult, Profile};

use crate::{assert_close, assert_printed, crosstab, dataset, issues, numbers, run, table};

const ID: &str = "general.crosstabs.mcnemar";

fn request() -> MethodRequest {
    MethodRequest::new(ID, "ds-1")
        .with_role("first", &["row"])
        .with_role("second", &["column"])
}

fn analyse(cells: &[&[f64]]) -> MethodResult {
    run(&dataset(crosstab(cells)), &request())
}

fn analyse_with(cells: &[&[f64]], method: &str) -> MethodResult {
    run(
        &dataset(crosstab(cells)),
        &request().with_option("method", method),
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

/// The (estimate, lower, upper) of the single odds ratio row.
fn odds_row(result: &MethodResult) -> (f64, f64, f64) {
    let effects = table(result, "effects");
    (
        numbers(effects, "estimate")[0],
        numbers(effects, "ci_lower")[0],
        numbers(effects, "ci_upper")[0],
    )
}

#[test]
fn published_table() {
    // R manual, `mcnemar.test`: [[101, 33], [19, 47]].
    let cells: &[&[f64]] = &[&[101.0, 33.0], &[19.0, 47.0]];
    let result = analyse(&cells);
    assert_eq!(
        numbers(table(&result, "pairs"), "cases"),
        [101.0, 33.0, 19.0, 47.0]
    );
    // The neutral default is the continuity-corrected chi-squared.
    let (statistic, df, p) = test_row(&result);
    assert_printed(statistic, "3.25");
    assert_eq!(df, 1.0);
    assert_printed(p, "0.071423");
    let (odds, low, high) = odds_row(&result);
    assert_printed(odds, "1.736842");
    assert_printed(low, "0.959090");
    assert_printed(high, "3.232919");

    let (statistic, _, p) = test_row(&analyse_with(&cells, "uncorrected"));
    assert_printed(statistic, "3.769231");
    assert_printed(p, "0.052204");

    let (statistic, _, p) = test_row(&analyse_with(&cells, "exact"));
    assert!(statistic.is_nan());
    assert_printed(p, "0.070394");

    // The Woolf interval of the odds ratio.
    let woolf = run(
        &dataset(crosstab(&cells)),
        &request().with_option("odds_interval", "woolf"),
    );
    let (_, low, high) = odds_row(&woolf);
    assert_printed(low, "0.987697");
    assert_printed(high, "3.054197");
}

#[test]
fn small_table() {
    let cells: &[&[f64]] = &[&[20.0, 8.0], &[3.0, 12.0]];
    let (statistic, _, p) = test_row(&analyse_with(&cells, "corrected"));
    assert_printed(statistic, "1.454545");
    assert_printed(p, "0.227800");
    let (_, _, p) = test_row(&analyse_with(&cells, "exact"));
    // 2 * P(X <= 3) for X ~ Binomial(11, 1/2) is exactly 29/128.
    assert_close(p, 0.2265625, 1e-12);
    let (odds, low, high) = odds_row(&analyse_with(&cells, "exact"));
    assert_printed(odds, "2.666667");
    assert_printed(low, "0.640036");
    assert_printed(high, "15.606404");
}

#[test]
fn profiles() {
    let cells: &[&[f64]] = &[&[101.0, 33.0], &[19.0, 47.0]];
    // SPSS and Stata report the exact test by default.
    for profile in [Profile::Spss, Profile::Stata] {
        let result = run(&dataset(crosstab(&cells)), &request().with_profile(profile));
        assert_printed(test_row(&result).2, "0.070394");
    }
    let neutral = run(
        &dataset(crosstab(&cells)),
        &request().with_profile(Profile::Neutral),
    );
    assert_printed(test_row(&neutral).0, "3.25");
}

#[test]
fn undefined_and_fractional() {
    // No discordant pairs: the chi-squared forms are undefined, the exact p-value is 1.
    let cells: &[&[f64]] = &[&[10.0, 0.0], &[0.0, 10.0]];
    let (statistic, _, p) = test_row(&analyse(&cells));
    assert!(statistic.is_nan() && p.is_nan());
    assert_eq!(test_row(&analyse_with(&cells, "exact")).2, 1.0);
    let (odds, low, _) = odds_row(&analyse(&cells));
    assert!(odds.is_nan() && low.is_nan());
    // One empty discordant cell: the exact test and the exact interval stay informative.
    let cells: &[&[f64]] = &[&[10.0, 0.0], &[3.0, 12.0]];
    assert_close(test_row(&analyse_with(&cells, "exact")).2, 0.25, 1e-12);
    assert_eq!(odds_row(&analyse_with(&cells, "exact")).0, 0.0);
    // Fractional weights: the exact test refuses, the chi-squared forms still compute.
    let cells: &[&[f64]] = &[&[10.5, 3.5], &[1.5, 9.5]];
    assert!(test_row(&analyse_with(&cells, "exact")).2.is_nan());
    assert_close(test_row(&analyse(&cells)).0, 0.2, 1e-12);
}

#[test]
fn validation() {
    let data = dataset(crosstab(&[&[1.0, 1.0, 1.0], &[1.0, 1.0, 1.0]]));
    assert_eq!(issues(&data, &request()), ["E_INVALID_REQUEST"]);
    let same = MethodRequest::new(ID, "ds-1")
        .with_role("first", &["column"])
        .with_role("second", &["column"]);
    let data = dataset(crosstab(&[&[2.0, 12.0], &[9.0, 7.0]]));
    assert_eq!(issues(&data, &same), ["E_INVALID_REQUEST"]);
}
