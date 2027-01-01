use stat_contract::{MethodRequest, MethodResult};

use crate::{assert_close, assert_printed, crosstab, dataset, issues, numbers, run, table, texts};

const ID: &str = "general.crosstabs.cohens_kappa";

fn request() -> MethodRequest {
    MethodRequest::new(ID, "ds-1")
        .with_role("first", &["row"])
        .with_role("second", &["column"])
}

fn analyse(cells: &[&[f64]]) -> MethodResult {
    run(&dataset(crosstab(cells)), &request())
}

/// The row of `measures` named `name` in the value column.
fn measure(result: &MethodResult, name: &str) -> (f64, f64, f64) {
    let measures = table(result, "measures");
    let names = texts(measures, "measure");
    let line = names.iter().position(|&x| x == name).expect("a line");
    (
        numbers(measures, "value")[line],
        numbers(measures, "ci_lower")[line],
        numbers(measures, "ci_upper")[line],
    )
}

#[test]
fn published_values() {
    // statsmodels 0.15 `cohens_kappa`; the variance is Fleiss, Cohen & Everitt (1969).
    let result = analyse(&[&[6.0, 2.0, 1.0], &[1.0, 5.0, 2.0], &[0.0, 1.0, 7.0]]);
    assert_close(measure(&result, "Observed agreement").0, 0.72, 1e-12);
    assert_close(measure(&result, "Expected agreement").0, 0.3312, 1e-12);
    let (kappa, low, high) = measure(&result, "Cohen's kappa");
    assert_printed(kappa, "0.581340");
    assert_printed(low, "0.321417");
    assert_printed(high, "0.841263");
    assert_printed(
        measure(&result, "Standard error of kappa").0,
        "0.132616",
    );
    let tests = table(&result, "tests");
    assert_printed(numbers(tests, "statistic")[0], "4.157060");
    assert_close(numbers(tests, "p")[0], 3.22369e-5, 1e-4);

    let result = analyse(&[&[10.0, 3.0], &[5.0, 12.0]]);
    let (kappa, low, high) = measure(&result, "Cohen's kappa");
    assert_printed(kappa, "0.466667");
    assert_printed(low, "0.153008");
    assert_printed(high, "0.780325");
    assert_printed(
        measure(&result, "Standard error of kappa").0,
        "0.160033",
    );
    let tests = table(&result, "tests");
    assert_printed(numbers(tests, "statistic")[0], "2.579066");
    assert_printed(numbers(tests, "p")[0], "0.009907");
}

#[test]
fn perfect_and_no_agreement() {
    let result = analyse(&[&[5.0, 0.0], &[0.0, 5.0]]);
    let (kappa, low, high) = measure(&result, "Cohen's kappa");
    assert_eq!(kappa, 1.0);
    assert_eq!((low, high), (1.0, 1.0));
    assert_eq!(measure(&result, "Standard error of kappa").0, 0.0);

    let result = analyse(&[&[0.0, 5.0], &[5.0, 0.0]]);
    let (kappa, low, _) = measure(&result, "Cohen's kappa");
    assert_eq!(kappa, -1.0);
    // The interval is cut off at -1.
    assert_eq!(low, -1.0);

    // Symmetry: transposing the raters changes nothing.
    let table = [&[6.0, 2.0, 1.0], &[1.0, 5.0, 2.0], &[3.0, 1.0, 7.0]];
    let transposed = [&[6.0, 1.0, 3.0], &[2.0, 5.0, 1.0], &[1.0, 2.0, 7.0]];
    assert_close(
        measure(&analyse(&table), "Cohen's kappa").0,
        measure(&analyse(&transposed), "Cohen's kappa").0,
        1e-12,
    );
}

#[test]
fn validation() {
    // Different numbers of categories.
    let data = dataset(crosstab(&[&[1.0, 2.0, 3.0], &[4.0, 5.0, 6.0]]));
    assert_eq!(issues(&data, &request()), ["E_INVALID_REQUEST"]);
    // One category only.
    let data = dataset(crosstab(&[&[5.0, 0.0], &[0.0, 0.0]]));
    assert!(!issues(&data, &request()).is_empty());
    // The same variable as both raters.
    let same = MethodRequest::new(ID, "ds-1")
        .with_role("first", &["column"])
        .with_role("second", &["column"]);
    let data = dataset(crosstab(&[&[2.0, 12.0], &[9.0, 7.0]]));
    assert_eq!(issues(&data, &same), ["E_INVALID_REQUEST"]);
}
