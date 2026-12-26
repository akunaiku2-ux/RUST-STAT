//! Tests for count generalized linear models (C-114): Poisson and negative
//! binomial regression against the printed R values on InsectSprays and
//! against closed forms on a two-group fixture.

use stat_contract::{MethodRequest, MethodResult};
use stat_data::testing::DatasetBuilder;

use crate::{assert_printed, dataset, issues, numbers, run, table};

const POISSON_URI: &str = "general.glm.poisson";
const NEGBIN_URI: &str = "general.glm.negbin";

fn cell(result: &MethodResult, table_id: &str, key: &str, row: usize) -> f64 {
    numbers(table(result, table_id), key)[row]
}

fn close(actual: f64, expected: f64, tolerance: f64) -> bool {
    (actual - expected).abs() <= tolerance
}

/// InsectSprays counts (12 per spray A..F) with one binary column per spray
/// B..F; the printed R fits use these as the spray factor contrasts.
fn insect_data() -> stat_data::Dataset {
    let counts: [f64; 72] = [
        10.0, 7.0, 20.0, 14.0, 14.0, 12.0, 10.0, 23.0, 17.0, 20.0, 14.0, 13.0, 11.0, 17.0, 21.0,
        11.0, 16.0, 14.0, 17.0, 17.0, 19.0, 21.0, 7.0, 13.0, 0.0, 1.0, 7.0, 2.0, 3.0, 1.0, 2.0,
        1.0, 3.0, 0.0, 1.0, 4.0, 3.0, 5.0, 12.0, 6.0, 4.0, 3.0, 5.0, 5.0, 5.0, 5.0, 2.0, 4.0, 3.0,
        5.0, 5.0, 5.0, 3.0, 6.0, 1.0, 1.0, 3.0, 2.0, 6.0, 4.0, 11.0, 9.0, 15.0, 22.0, 15.0, 16.0,
        13.0, 10.0, 26.0, 26.0, 24.0, 13.0,
    ];
    let dummy = |group: usize| -> Vec<f64> {
        (0..72)
            .map(|i| if i / 12 == group + 1 { 1.0 } else { 0.0 })
            .collect()
    };
    dataset(
        DatasetBuilder::new()
            .numeric("count", &counts)
            .numeric("spray_b", &dummy(0))
            .numeric("spray_c", &dummy(1))
            .numeric("spray_d", &dummy(2))
            .numeric("spray_e", &dummy(3))
            .numeric("spray_f", &dummy(4)),
    )
}

fn insect_request(uri: &str) -> MethodRequest {
    MethodRequest::new(uri, "ds-1")
        .with_role("response", &["count"])
        .with_role(
            "predictors",
            &["spray_b", "spray_c", "spray_d", "spray_e", "spray_f"],
        )
}

#[test]
fn poisson_insectsprays_printed_values() {
    let output = run(&insect_data(), &insect_request(POISSON_URI));
    let estimates = numbers(table(&output, "coefficients"), "estimate");
    let errors = numbers(table(&output, "coefficients"), "se");
    assert_eq!(estimates.len(), 6);
    // Printed R values (docs/literature/glm.md).
    assert_printed(estimates[0], "2.67415");
    assert_printed(estimates[1], "0.05588");
    assert_printed(errors[0], "0.07581");
    assert_printed(errors[1], "0.10574");
    assert_printed(cell(&output, "coefficients", "z", 0), "35.274");
    assert_printed(cell(&output, "coefficients", "p", 1), "0.597");
    // Full-precision values of the same fit.
    assert!(
        close(estimates[2], -1.9401794743463283, 1e-6),
        "{estimates:?}"
    );
    assert!(close(estimates[5], 0.13926206733350752, 1e-6));
    assert!(close(errors[2], 0.21388577894937671, 1e-6));
    assert!(close(
        cell(&output, "summary", "loglik", 0),
        -182.29460401558518,
        1e-6
    ));
    assert!(close(
        cell(&output, "summary", "null_loglik", 0),
        -337.65086886678284,
        1e-6
    ));
    assert_printed(cell(&output, "summary", "deviance", 0), "98.329");
    assert_printed(cell(&output, "summary", "null_deviance", 0), "409.041");
    assert_printed(cell(&output, "summary", "aic", 0), "376.59");
    assert!(close(
        cell(&output, "summary", "dispersion", 0),
        1.50771255798471,
        1e-6
    ));
    assert_eq!(cell(&output, "summary", "df_residual", 0), 66.0);
    assert_eq!(cell(&output, "cases", "n", 0), 72.0);
    // exp(intercept) is the spray A mean count, 174 / 12.
    assert!(close(cell(&output, "coefficients", "irr", 0), 14.5, 1e-7));
}

#[test]
fn negbin_insectsprays_printed_values() {
    let data = insect_data();
    let output = run(&data, &insect_request(NEGBIN_URI));
    let estimates = numbers(table(&output, "coefficients"), "estimate");
    let errors = numbers(table(&output, "coefficients"), "se");
    assert_eq!(estimates.len(), 6);
    assert_printed(estimates[0], "2.67415");
    assert_printed(errors[0], "0.09334");
    assert_printed(cell(&output, "summary", "theta", 0), "28.0995");
    assert_printed(cell(&output, "summary", "theta_se", 0), "17.7");
    assert_printed(cell(&output, "summary", "null_deviance", 0), "313.444");
    assert_printed(cell(&output, "summary", "aic", 0), "374.22");
    assert!(close(errors[1], 0.13081747276508743, 1e-6), "{errors:?}");
    assert!(close(
        cell(&output, "summary", "theta", 0),
        28.0995071349489,
        1e-4
    ));
    assert!(close(
        cell(&output, "summary", "theta_se", 0),
        17.700432829640505,
        1e-3
    ));
    assert!(close(
        cell(&output, "summary", "loglik", 0),
        -180.1089418093568,
        1e-5
    ));
    assert!(close(
        cell(&output, "summary", "null_loglik", 0),
        -233.9801892170722,
        1e-5
    ));
    assert!(close(
        cell(&output, "summary", "deviance", 0),
        74.14496828242378,
        1e-4
    ));
    assert!(close(
        cell(&output, "summary", "null_deviance", 0),
        313.44368874391415,
        1e-4
    ));
    assert!(close(
        cell(&output, "summary", "dispersion", 0),
        1.137844377702954,
        1e-5
    ));
    // On this design the NB slopes equal the Poisson ones at their optima.
    let poisson_output = run(&data, &insect_request(POISSON_URI));
    let poisson_estimates = numbers(table(&poisson_output, "coefficients"), "estimate");
    for (nb, pois) in estimates.iter().zip(&poisson_estimates) {
        assert!(close(*nb, *pois, 1e-6), "{nb} vs {pois}");
    }
}

/// Two-group fixture: group means 10.5 and 20.25 give closed-form Poisson
/// estimates log(10.5) and log(20.25 / 10.5).
fn two_group_data() -> stat_data::Dataset {
    dataset(
        DatasetBuilder::new()
            .numeric("group", &[0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0])
            .numeric("count", &[10.0, 12.0, 9.0, 11.0, 20.0, 22.0, 18.0, 21.0]),
    )
}

fn two_group_request(uri: &str) -> MethodRequest {
    MethodRequest::new(uri, "ds-1")
        .with_role("response", &["count"])
        .with_role("predictors", &["group"])
}

#[test]
fn poisson_two_group_closed_form() {
    let output = run(&two_group_data(), &two_group_request(POISSON_URI));
    let estimates = numbers(table(&output, "coefficients"), "estimate");
    let errors = numbers(table(&output, "coefficients"), "se");
    assert!(
        close(estimates[0], 2.3513752571634776, 1e-7),
        "{estimates:?}"
    );
    assert!(close(estimates[1], 0.6567795363890705, 1e-7));
    assert!(close(errors[0], 0.1543033499620919, 1e-7), "{errors:?}");
    assert!(close(errors[1], 0.19014521509064983, 1e-7));
    assert!(close(
        cell(&output, "summary", "deviance", 0),
        0.9150862497353172,
        1e-7
    ));
    assert!(close(
        cell(&output, "summary", "loglik", 0),
        -18.559845235168943,
        1e-7
    ));
    let fitted = numbers(table(&output, "cases_rows"), "fitted");
    assert!(close(fitted[0], 10.5, 1e-7));
    assert!(close(fitted[7], 20.25, 1e-7));
}

#[test]
fn negbin_two_group_matches_poisson_slopes() {
    // Overdispersed two-group fixture with a finite theta maximiser.
    let data = dataset(
        DatasetBuilder::new()
            .numeric("group", &[0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0])
            .numeric("count", &[0.0, 12.0, 25.0, 3.0, 2.0, 20.0, 30.0, 5.0]),
    );
    let output = run(&data, &two_group_request(NEGBIN_URI));
    let estimates = numbers(table(&output, "coefficients"), "estimate");
    let errors = numbers(table(&output, "coefficients"), "se");
    assert!(
        close(estimates[0], 2.302585092994046, 1e-7),
        "{estimates:?}"
    );
    assert!(close(estimates[1], 0.3541718137206136, 1e-7));
    assert!(close(errors[0], 0.5505864314041797, 1e-6), "{errors:?}");
    assert!(close(errors[1], 0.7738441035130407, 1e-6));
    assert!(close(
        cell(&output, "summary", "theta", 0),
        0.8988104186522339,
        1e-5
    ));
    assert!(close(
        cell(&output, "summary", "theta_se", 0),
        0.4923665144291509,
        1e-4
    ));
    assert!(close(
        cell(&output, "summary", "loglik", 0),
        -28.14902303136245,
        1e-5
    ));
    let poisson_output = run(&data, &two_group_request(POISSON_URI));
    let poisson_estimates = numbers(table(&poisson_output, "coefficients"), "estimate");
    assert!(close(estimates[0], poisson_estimates[0], 1e-7));
    assert!(close(estimates[1], poisson_estimates[1], 1e-7));
}

#[test]
fn negbin_underdispersed_two_group_is_undefined() {
    // The two-group fixture above is underdispersed: the NB likelihood
    // increases toward theta = infinity, so no finite fit exists.
    let output = run(&two_group_data(), &two_group_request(NEGBIN_URI));
    let estimates = numbers(table(&output, "coefficients"), "estimate");
    assert!(estimates.iter().all(|v| v.is_nan()), "{estimates:?}");
    assert!(cell(&output, "summary", "theta", 0).is_nan());
    assert_eq!(cell(&output, "cases", "n", 0), 8.0);
}

#[test]
fn poisson_no_intercept_constant_mean() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric("ones", &[1.0, 1.0, 1.0, 1.0])
            .numeric("count", &[2.0, 4.0, 4.0, 6.0]),
    );
    let request = MethodRequest::new(POISSON_URI, "ds-1")
        .with_role("response", &["count"])
        .with_role("predictors", &["ones"])
        .with_option("intercept", false);
    let output = run(&data, &request);
    let estimates = numbers(table(&output, "coefficients"), "estimate");
    assert_eq!(estimates.len(), 1);
    assert!(
        close(estimates[0], 1.3862943611198906, 1e-7),
        "{estimates:?}"
    );
    let fitted = numbers(table(&output, "cases_rows"), "fitted");
    assert!(fitted.iter().all(|&f| close(f, 4.0, 1e-7)), "{fitted:?}");
    assert!(close(
        cell(&output, "summary", "deviance", 0),
        cell(&output, "summary", "null_deviance", 0),
        1e-9
    ));
    assert!(close(
        cell(&output, "summary", "dispersion", 0),
        2.0 / 3.0,
        1e-7
    ));
    assert_eq!(cell(&output, "summary", "df_residual", 0), 3.0);
}

#[test]
fn poisson_zero_residual_df_dispersion_undefined() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric("group", &[0.0, 1.0])
            .numeric("count", &[10.0, 20.0]),
    );
    let output = run(&data, &two_group_request(POISSON_URI));
    let estimates = numbers(table(&output, "coefficients"), "estimate");
    assert!(estimates.iter().all(|v| v.is_finite()), "{estimates:?}");
    assert!(close(cell(&output, "summary", "deviance", 0), 0.0, 1e-6));
    assert!(cell(&output, "summary", "dispersion", 0).is_nan());
}

#[test]
fn non_integer_response_is_undefined() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric("group", &[0.0, 0.0, 1.0, 1.0])
            .numeric("count", &[10.0, 12.5, 20.0, 22.0]),
    );
    for uri in [POISSON_URI, NEGBIN_URI] {
        let output = run(&data, &two_group_request(uri));
        let estimates = numbers(table(&output, "coefficients"), "estimate");
        assert!(estimates.iter().all(|v| v.is_nan()), "{uri}: {estimates:?}");
        assert_eq!(cell(&output, "cases", "n", 0), 4.0);
    }
}

#[test]
fn negative_response_is_undefined() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric("group", &[0.0, 0.0, 1.0, 1.0])
            .numeric("count", &[10.0, -1.0, 20.0, 22.0]),
    );
    let output = run(&data, &two_group_request(POISSON_URI));
    let estimates = numbers(table(&output, "coefficients"), "estimate");
    assert!(estimates.iter().all(|v| v.is_nan()), "{estimates:?}");
}

#[test]
fn aliased_predictors_are_undefined() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric("x1", &[0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0])
            .numeric("x2", &[0.0, 2.0, 4.0, 6.0, 8.0, 10.0, 12.0, 14.0])
            .numeric("count", &[10.0, 12.0, 9.0, 11.0, 20.0, 22.0, 18.0, 21.0]),
    );
    let request = MethodRequest::new(POISSON_URI, "ds-1")
        .with_role("response", &["count"])
        .with_role("predictors", &["x1", "x2"]);
    let output = run(&data, &request);
    let estimates = numbers(table(&output, "coefficients"), "estimate");
    assert!(estimates.iter().all(|v| v.is_nan()), "{estimates:?}");
}

#[test]
fn all_zero_response_is_undefined() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric("group", &[0.0, 0.0, 1.0, 1.0])
            .numeric("count", &[0.0, 0.0, 0.0, 0.0]),
    );
    for uri in [POISSON_URI, NEGBIN_URI] {
        let output = run(&data, &two_group_request(uri));
        let estimates = numbers(table(&output, "coefficients"), "estimate");
        assert!(estimates.iter().all(|v| v.is_nan()), "{uri}: {estimates:?}");
    }
}

#[test]
fn missing_cases_are_excluded() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric(
                "group",
                &[0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0, f64::NAN, 1.0],
            )
            .numeric(
                "count",
                &[10.0, 12.0, 9.0, 11.0, 20.0, 22.0, 18.0, 21.0, 5.0, f64::NAN],
            ),
    );
    let output = run(&data, &two_group_request(POISSON_URI));
    assert_eq!(cell(&output, "cases", "n", 0), 8.0);
    assert_eq!(cell(&output, "cases", "missing", 0), 2.0);
    let estimates = numbers(table(&output, "coefficients"), "estimate");
    assert!(
        close(estimates[0], 2.3513752571634776, 1e-7),
        "{estimates:?}"
    );
}

#[test]
fn validation_reports_request_problems() {
    let data = two_group_data();
    let good = two_group_request(POISSON_URI);
    assert!(issues(&data, &good).is_empty());
    let no_predictors = MethodRequest::new(POISSON_URI, "ds-1").with_role("response", &["count"]);
    assert!(!issues(&data, &no_predictors).is_empty());
    let response_as_predictor = MethodRequest::new(POISSON_URI, "ds-1")
        .with_role("response", &["count"])
        .with_role("predictors", &["count"]);
    assert!(!issues(&data, &response_as_predictor).is_empty());
    let no_response = MethodRequest::new(NEGBIN_URI, "ds-1").with_role("predictors", &["group"]);
    assert!(!issues(&data, &no_response).is_empty());
}

#[test]
fn diagnostic_dump_values() {
    use stat_math::special::{digamma, ln_gamma, trigamma};
    let data = insect_data();
    let pois = run(&data, &insect_request(POISSON_URI));
    let nb = run(&data, &insect_request(NEGBIN_URI));
    let pb = numbers(table(&pois, "coefficients"), "estimate");
    let pse = numbers(table(&pois, "coefficients"), "se");
    let nb_beta = numbers(table(&nb, "coefficients"), "estimate");
    let nb_se = numbers(table(&nb, "coefficients"), "se");
    panic!(
        "DBG pois_ll={:.12} pois_llnull={:.12} pois_dev={:.9} pois_b0={:.12} pois_se0={:.12} \
         nb_ll={:.12} nb_theta={:.9} nb_theta_se={:.9} nb_b0={:.12} nb_se0={:.12} nb_b2={:.12} \
         lg27={:.12} lgth={:.12} digth={:.12} trigth={:.12} digth26={:.12} trigth26={:.12} \
         pois_b={:?} nb_b={:?} nb_se={:?}",
        cell(&pois, "summary", "loglik", 0),
        cell(&pois, "summary", "null_loglik", 0),
        cell(&pois, "summary", "deviance", 0),
        pb[0],
        pse[0],
        cell(&nb, "summary", "loglik", 0),
        cell(&nb, "summary", "theta", 0),
        cell(&nb, "summary", "theta_se", 0),
        nb_beta[0],
        nb_se[0],
        nb_beta[2],
        ln_gamma(27.0),
        ln_gamma(28.0995071349489),
        digamma(28.0995071349489),
        trigamma(28.0995071349489),
        digamma(54.0995071349489),
        trigamma(54.0995071349489),
        pb,
        nb_beta,
        nb_se,
    );
}
