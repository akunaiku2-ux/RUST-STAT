use proptest::prelude::*;
use stat_contract::{MethodRequest, MethodResult, Profile};
use stat_data::testing::DatasetBuilder;
use stat_math::distribution::{Continuous, NoncentralChiSquared};
use stat_methods_basics::exact::fisher_test;

use crate::{
    assert_close, assert_printed, charts, column, crosstab, dataset, issues, numbers, run, table,
    texts,
};

const ID: &str = "general.crosstabs.association";

fn request() -> MethodRequest {
    MethodRequest::new(ID, "ds-1")
        .with_role("row", &["row"])
        .with_role("column", &["column"])
}

fn analyse(cells: &[&[f64]]) -> MethodResult {
    run(&dataset(crosstab(cells)), &request())
}

/// The number in the line of a test or measure.
fn value(result: &MethodResult, id: &str, name: &str, key: &str) -> f64 {
    let table = table(result, id);
    let names = texts(table, &table.columns[0].key);
    let line = names.iter().position(|&x| x == name).expect("a line");
    numbers(table, key)[line]
}

const PEARSON: &str = "Pearson chi-squared";
const RATIO: &str = "Likelihood ratio";
const V: &str = "Cramér's V";
const CORRECTED: &str = "Cramér's V, bias-corrected (Bergsma)";

#[test]
fn chi_squared_of_published_tables() {
    // NIST e-Handbook 7.4.5.
    let nist = analyse(&[
        &[15.0, 21.0, 45.0, 13.0],
        &[26.0, 31.0, 34.0, 5.0],
        &[33.0, 17.0, 49.0, 20.0],
    ]);
    assert_printed(value(&nist, "tests", PEARSON, "statistic"), "19.18");
    assert_eq!(value(&nist, "tests", PEARSON, "df"), 6.0);
    assert_eq!(numbers(table(&nist, "cases"), "valid"), [309.0]);
    // Stata manual, `tabulate twoway`: dose by function, and region by age in `citytemp2`.
    let dose = analyse(&[&[20.0, 10.0, 2.0], &[16.0, 12.0, 4.0], &[10.0, 16.0, 6.0]]);
    assert_printed(value(&dose, "tests", PEARSON, "statistic"), "6.7780");
    assert_printed(value(&dose, "tests", PEARSON, "p"), "0.148");
    assert_printed(value(&dose, "tests", RATIO, "statistic"), "6.9844");
    assert_printed(value(&dose, "tests", RATIO, "p"), "0.137");
    assert_printed(value(&dose, "measures", V, "value"), "0.1879");
    let regions = analyse(&[
        &[46.0, 83.0, 37.0],
        &[162.0, 92.0, 30.0],
        &[139.0, 68.0, 43.0],
        &[160.0, 73.0, 23.0],
    ]);
    assert_printed(value(&regions, "tests", PEARSON, "statistic"), "61.2877");
}

#[test]
fn two_by_two_tables_have_exact_tests() {
    // SAS FREQ, high-cholesterol diet.
    let diet = analyse(&[&[11.0, 4.0], &[2.0, 6.0]]);
    let p = |name: &str| value(&diet, "tests", name, "p");
    assert_printed(value(&diet, "tests", PEARSON, "statistic"), "4.9597");
    assert_printed(p(PEARSON), "0.0259");
    assert_printed(p("Fisher's exact, two-sided"), "0.0393");
    assert_printed(p("Fisher's exact, one-sided"), "0.0367");
    // The table itself has probability 0.0334.
    let half = p("Fisher's exact, two-sided") - p("Fisher's mid-p, two-sided");
    assert_printed(2.0 * half, "0.0334");
    assert!(diet.warnings.iter().any(|x| x.code == "W_SMALL_EXPECTED"));
    let phi = value(&diet, "measures", "Phi", "value");
    assert_close(phi * phi, 4.9597 / 23.0, 1e-4);
    // The sign of phi follows the order of the categories; V has none.
    let mirrored = analyse(&[&[4.0, 11.0], &[6.0, 2.0]]);
    assert_eq!(value(&mirrored, "measures", "Phi", "value"), -phi);
    assert_eq!(value(&mirrored, "measures", V, "value"), phi);
    // Stata `csi 7 12 9 2`.
    let test = fisher_test(7.0, 12.0, 9.0, 2.0).unwrap();
    assert_printed(test.one_sided, "0.0212");
    assert_printed(test.two_sided, "0.0259");
    let two = analyse(&[&[7.0, 12.0], &[9.0, 2.0]]);
    assert_close(value(&two, "tests", PEARSON, "statistic"), 5.66217, 1e-5);
    let yates = value(&two, "tests", "Yates continuity correction", "statistic");
    assert_close(yates, 3.99927, 1e-5);
    // R manual, `chisq.test`.
    let yates = analyse(&[&[12.0, 7.0], &[5.0, 7.0]]);
    let yates = value(&yates, "tests", "Yates continuity correction", "p");
    assert_printed(yates, "0.4233");
}

#[test]
fn equal_probabilities_count_as_ties() {
    // Both margins are balanced, so every table and its mirror image are equally probable.
    for n in 1..200 {
        for a in 0..=n {
            let (a, b) = (f64::from(a), f64::from(n - a));
            let test = fisher_test(a, b, b, a).unwrap();
            if a == b {
                assert_eq!(test.two_sided, 1.0);
            } else {
                assert_close(test.two_sided, 2.0 * test.one_sided, 1e-12);
            }
        }
    }
    assert_eq!(fisher_test(1.5, 2.0, 3.0, 4.0), None);
    assert_eq!(fisher_test(0.0, 0.0, 3.0, 4.0).unwrap().two_sided, 1.0);
}

/// Exact binomial coefficient.
fn choose(n: u128, k: u128) -> u128 {
    (0..k).fold(1, |product, i| product * (n - i) / (i + 1))
}

proptest! {
    /// Against integer arithmetic.
    #[test]
    fn fisher_adds_the_tables_that_are_no_more_probable(
        a in 0_u128..25, b in 0_u128..25, c in 0_u128..25, d in 0_u128..25,
    ) {
        let (first, second, events) = (a + b, c + d, a + c);
        let ways = |x: u128| choose(first, x) * choose(second, events - x);
        let values = events.saturating_sub(second)..=events.min(first);
        let all: u128 = values.clone().map(ways).sum();
        let unlikely: u128 = values.map(ways).filter(|&x| x <= ways(a)).sum();
        let expected = unlikely as f64 / all as f64;
        let test = fisher_test(a as f64, b as f64, c as f64, d as f64).unwrap();
        prop_assert!((test.two_sided - expected).abs() <= 1e-11 * expected);
        let own = ways(a) as f64 / all as f64;
        prop_assert!((test.two_sided - test.mid_p - own / 2.0).abs() <= 1e-12);
        prop_assert!(test.one_sided <= test.two_sided + 1e-12 || test.two_sided == 1.0);
    }

    /// The order of the categories and the exchange of the variables do not matter, and the interval
    /// of V belongs to the statistic.
    #[test]
    fn association_does_not_depend_on_the_arrangement(
        cells in prop::collection::vec(prop::collection::vec(1_u32..40, 4), 3),
    ) {
        let cells: Vec<Vec<f64>> = cells
            .into_iter()
            .map(|row| row.into_iter().map(f64::from).collect())
            .collect();
        let turned: Vec<Vec<f64>> = (0..4)
            .map(|j| cells.iter().rev().map(|row| row[j]).collect())
            .collect();
        let analyse = |cells: &[Vec<f64>]| {
            let rows: Vec<&[f64]> = cells.iter().map(Vec::as_slice).collect();
            analyse(&rows)
        };
        let (one, other) = (analyse(&cells), analyse(&turned));
        let near = |a: f64, b: f64| (a - b).abs() <= 1e-11 * (1.0 + a.abs());
        for (id, name, key) in [
            ("tests", PEARSON, "statistic"),
            ("tests", RATIO, "statistic"),
            ("measures", V, "value"),
            ("measures", CORRECTED, "value"),
        ] {
            let (a, b) = (value(&one, id, name, key), value(&other, id, name, key));
            prop_assert!(near(a, b), "{} {} {}", name, a, b);
        }
        let v = value(&one, "measures", V, "value");
        prop_assert!(value(&one, "measures", CORRECTED, "value") <= v);
        let statistic = value(&one, "tests", PEARSON, "statistic");
        let n = numbers(table(&one, "cases"), "valid")[0];
        let limit = |key: &str| value(&one, "measures", V, key);
        let law = |v: f64| NoncentralChiSquared::new(6.0, v * v * n * 2.0).unwrap();
        let (low, high) = (limit("ci_lower"), limit("ci_upper"));
        if low == 0.0 {
            prop_assert!(law(0.0).sf(statistic) >= 0.025 - 1e-12);
        } else {
            prop_assert!((law(low).sf(statistic) - 0.025).abs() < 1e-9);
        }
        if high == 0.0 {
            prop_assert!(law(0.0).cdf(statistic) <= 0.025 + 1e-12);
        } else if high < 1.0 {
            prop_assert!((law(high).cdf(statistic) - 0.025).abs() < 1e-9);
        }
    }
}

#[test]
fn bias_correction_of_cramers_v() {
    // V = 0.4924 and 0.4845 for this table; also from the formulas of Bergsma (2013) by hand.
    let result = analyse(&[&[30.0, 10.0], &[15.0, 45.0]]);
    assert_printed(value(&result, "measures", V, "value"), "0.4924");
    assert_printed(value(&result, "measures", CORRECTED, "value"), "0.4845");
    let independent = analyse(&[&[10.0, 20.0], &[20.0, 40.0]]);
    assert_eq!(value(&independent, "measures", CORRECTED, "value"), 0.0);
    assert!(value(&independent, "tests", PEARSON, "statistic").abs() < 1e-14);
    let perfect = analyse(&[&[10.0, 0.0], &[0.0, 20.0]]);
    assert_close(value(&perfect, "measures", V, "value"), 1.0, 1e-15);
    assert_close(value(&perfect, "measures", CORRECTED, "value"), 1.0, 1e-14);
}

#[test]
fn simulation_agrees_with_the_exact_tests() {
    let data = dataset(crosstab(&[
        &[20.0, 10.0, 2.0],
        &[16.0, 12.0, 4.0],
        &[10.0, 16.0, 6.0],
    ]));
    let request = request().with_option("simulations", 40_000).with_seed(7);
    let result = run(&data, &request);
    let simulated = table(&result, "monte_carlo");
    let (p, error) = (
        numbers(simulated, "p"),
        numbers(simulated, "standard_error"),
    );
    // Stata prints 0.145 for the exact test of this table.
    assert!(
        (p[1] - 0.1449).abs() < 4.0 * error[1],
        "{} {}",
        p[1],
        error[1]
    );
    assert!((p[0] - 0.148).abs() < 0.01, "{}", p[0]);
    let again = run(&data, &request);
    assert_eq!(numbers(table(&again, "monte_carlo"), "p"), p);
    let other = run(&data, &request.clone().with_seed(8));
    assert_ne!(numbers(table(&other, "monte_carlo"), "p"), p);
    // In a 2 x 2 table both orders of the tables are known exactly.
    let diet = dataset(crosstab(&[&[11.0, 4.0], &[2.0, 6.0]]));
    let result = run(&diet, &request);
    let simulated = numbers(table(&result, "monte_carlo"), "p");
    let exact = value(&result, "tests", "Fisher's exact, two-sided", "p");
    assert!(
        (simulated[1] - exact).abs() < 0.006,
        "{} {exact}",
        simulated[1]
    );
}

#[test]
fn every_table_of_the_result() {
    let data = dataset(crosstab(&[&[3.0, 1.0], &[2.0, 4.0]]));
    let request = request()
        .with_option("percentages", "all")
        .with_option("expected", true)
        .with_option("residuals", true);
    let result = run(&data, &request);
    let both = |id: &str| {
        let table = table(&result, id);
        (numbers(table, "column_1"), numbers(table, "column_2"))
    };
    assert_eq!(both("counts"), (vec![3.0, 2.0, 5.0], vec![1.0, 4.0, 5.0]));
    assert_eq!(numbers(table(&result, "counts"), "total"), [4.0, 6.0, 10.0]);
    assert_eq!(both("expected"), (vec![2.0, 3.0], vec![2.0, 3.0]));
    let (first, second) = both("row_percentages");
    assert_eq!((first[0], first[2], second[0]), (75.0, 50.0, 25.0));
    let (first, second) = both("column_percentages");
    assert_eq!((first[0], first[2], second[1]), (60.0, 100.0, 80.0));
    assert_eq!(both("total_percentages").0, [30.0, 20.0, 50.0]);
    // In a 2 x 2 table every squared residual is the statistic of Pearson.
    let statistic = value(&result, "tests", PEARSON, "statistic");
    let (first, second) = both("residuals");
    for residual in first.iter().chain(&second) {
        assert_close(residual * residual, statistic, 1e-14);
    }
    assert!(first[0] > 0.0 && second[0] < 0.0);
    let drawn = charts(&result);
    assert_eq!((drawn.len(), drawn[0].series.len()), (1, 2));
    assert_eq!(drawn[0].series[0].y[0], Some(75.0));
    let plain = request.clone().with_profile(Profile::Spss);
    assert_eq!(charts(&run(&data, &plain)).len(), 1);
}

#[test]
fn split_groups_share_the_categories() {
    let builder = DatasetBuilder::new()
        .text("row", &["a", "a", "b", "b", "a", "a", "b"].map(Some))
        .numeric("column", &[1.0, 2.0, 1.0, 2.0, 1.0, 1.0, f64::NAN])
        .text("g", &["x", "x", "x", "x", "y", "y", "y"].map(Some))
        .split(&["g"]);
    let result = run(&dataset(builder), &request().with_option("simulations", 10));
    let counts = table(&result, "counts");
    assert_eq!(
        texts(counts, "category"),
        ["a", "b", "Total", "a", "b", "Total"]
    );
    assert_eq!(numbers(counts, "column_1"), [1.0, 1.0, 2.0, 2.0, 0.0, 2.0]);
    assert_eq!(numbers(table(&result, "cases"), "missing"), [0.0, 1.0]);
    let tests = table(&result, "tests");
    // The second group has no table to test.
    let p = column(tests, "p");
    assert!(p[p.len() - 1].is_null() && p[0].is_number());
    let notes = tests.notes.join(" ");
    assert!(notes.contains("single category"), "{notes}");
}

#[test]
fn unusable_variables_are_reported() {
    let builder = DatasetBuilder::new()
        .numeric("one", &[1.0, 1.0, 1.0])
        .numeric("two", &[1.0, 2.0, 1.0]);
    let data = dataset(builder);
    let ask = |row: &str, column: &str| {
        let request = MethodRequest::new(ID, "ds-1")
            .with_role("row", &[row])
            .with_role("column", &[column]);
        issues(&data, &request)
    };
    assert_eq!(ask("one", "two"), ["E_NOT_ENOUGH_OBS"]);
    assert_eq!(ask("two", "two"), ["E_INVALID_REQUEST"]);
    let many: Vec<f64> = (0..60).map(f64::from).collect();
    let data = dataset(
        DatasetBuilder::new()
            .numeric("row", &many)
            .numeric("column", &many),
    );
    assert_eq!(issues(&data, &request()), ["E_INVALID_REQUEST"]);
    // Fractional weights leave the exact tests undefined.
    let result = run(&dataset(crosstab(&[&[3.5, 1.0], &[2.0, 4.0]])), &request());
    assert!(value(&result, "tests", "Fisher's exact, two-sided", "p").is_nan());
    assert!(value(&result, "tests", PEARSON, "p") > 0.0);
}
