use stat_contract::{MethodRequest, Profile};
use stat_data::Dataset;
use stat_data::testing::DatasetBuilder;

use crate::{assert_printed, dataset, numbers, run, table, try_run};

const ID: &str = "general.descriptives.robust_location";

/// The twin sample: median 6, MAD 3, mean 9.
const X: [f64; 13] = [
    2.0, 3.0, 3.0, 4.0, 5.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 15.0, 40.0,
];
const W: [f64; 13] = [
    1.0, 2.0, 1.0, 1.0, 3.0, 1.0, 2.0, 1.0, 1.0, 2.0, 1.0, 1.0, 1.0,
];

fn request() -> MethodRequest {
    MethodRequest::new(ID, "ds-1").with_role("variables", &["x"])
}

fn single(values: &[f64]) -> Dataset {
    dataset(DatasetBuilder::new().numeric("x", values))
}

fn weighted() -> Dataset {
    dataset(
        DatasetBuilder::new()
            .numeric("x", &X)
            .numeric("w", &W)
            .weight("w"),
    )
}

#[test]
fn twin_values_unweighted() {
    let data = single(&X);
    let result = run(&data, &request());
    let robust = table(&result, "robust_location");
    assert_eq!(numbers(robust, "n"), [13.0]);
    assert_eq!(numbers(robust, "missing"), [0.0]);
    assert_printed(numbers(robust, "median")[0], "6");
    assert_printed(numbers(robust, "mad")[0], "3");
    assert_printed(numbers(robust, "hodges_lehmann")[0], "6.5");
    assert_printed(numbers(robust, "trimmed_mean")[0], "6.30769231");
    assert_printed(numbers(robust, "trimmed_se")[0], "1.32470523");
    // SciPy mstats.winsorize with limits 0.2 gives the same Winsorised mean.
    assert_printed(numbers(robust, "winsorised_mean")[0], "6.38461538");
    assert_printed(numbers(robust, "huber")[0], "6.72405291");
}

#[test]
fn no_trimming_gives_the_mean() {
    let data = single(&X);
    let result = run(&data, &request().with_option("trim_percent", 0.0));
    let robust = table(&result, "robust_location");
    assert_printed(numbers(robust, "trimmed_mean")[0], "9");
    assert_printed(numbers(robust, "winsorised_mean")[0], "9");
}

#[test]
fn weighted_values_match_the_mirror() {
    let data = weighted();
    let result = run(&data, &request());
    let robust = table(&result, "robust_location");
    assert_eq!(numbers(robust, "n"), [18.0]);
    assert_printed(numbers(robust, "median")[0], "5.5");
    assert_printed(numbers(robust, "mad")[0], "2.5");
    assert_printed(numbers(robust, "hodges_lehmann")[0], "6");
    assert_printed(numbers(robust, "trimmed_mean")[0], "6");
    assert_printed(numbers(robust, "trimmed_se")[0], "0.9424081");
    assert_printed(numbers(robust, "winsorised_mean")[0], "6");
    assert_printed(numbers(robust, "huber")[0], "6.24815531");
}

#[test]
fn constant_and_single_values() {
    let data = single(&[4.0, 4.0, 4.0]);
    let result = run(&data, &request());
    let robust = table(&result, "robust_location");
    for key in [
        "median",
        "hodges_lehmann",
        "trimmed_mean",
        "winsorised_mean",
        "huber",
    ] {
        assert_eq!(numbers(robust, key), [4.0], "{key}");
    }
    assert_eq!(numbers(robust, "mad"), [0.0]);
    assert_eq!(numbers(robust, "trimmed_se"), [0.0]);

    let data = single(&[7.0]);
    let result = run(&data, &request());
    let robust = table(&result, "robust_location");
    assert_eq!(numbers(robust, "median"), [7.0]);
    assert_eq!(numbers(robust, "hodges_lehmann"), [7.0]);
    assert!(numbers(robust, "trimmed_se")[0].is_nan());
}

#[test]
fn invalid_options_are_errors() {
    let data = single(&X);
    assert!(try_run(&data, &request().with_option("huber_tuning", 0.0)).is_err());
    assert!(try_run(&data, &request().with_option("trim_percent", 60.0)).is_err());
}

#[test]
fn the_profiles_agree_on_the_defaults() {
    let data = single(&X);
    let neutral = run(&data, &request());
    for profile in [Profile::Spss, Profile::Stata] {
        let other = run(&data, &request().with_profile(profile));
        for key in ["median", "hodges_lehmann", "trimmed_mean", "huber"] {
            assert_eq!(
                numbers(table(&other, "robust_location"), key),
                numbers(table(&neutral, "robust_location"), key),
                "{key} under {profile:?}"
            );
        }
    }
}
