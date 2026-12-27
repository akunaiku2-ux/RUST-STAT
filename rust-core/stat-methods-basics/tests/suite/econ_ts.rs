//! Tests for `econ.ts` (C-119): values printed by the reference
//! implementations (statsmodels, arch, Stata via the statsmodels BSD
//! test suites, R urca), exact fixtures, and undefined cases.
//! Specification: `docs/literature/econ-ts.md`.

use stat_contract::{MethodRequest, MethodResult};
use stat_data::Dataset;
use stat_data::testing::DatasetBuilder;

use crate::{dataset, issues, numbers, run, table, texts, try_run};

const ADF: &str = "econ.ts.unitroot_adf";
const PP: &str = "econ.ts.unitroot_pp";
const KPSS: &str = "econ.ts.unitroot_kpss";
const ZA: &str = "econ.ts.unitroot_zivot_andrews";
const HP: &str = "econ.ts.filter_hp";
const STL: &str = "econ.ts.stl";
const LAGSEL: &str = "econ.ts.lag_selection";
const ARIMA: &str = "econ.ts.arima";
const SARIMAX: &str = "econ.ts.sarimax";
const ARDL: &str = "econ.ts.ardl_bounds";
const EG: &str = "econ.ts.coint_engle_granger";
const JOHANSEN: &str = "econ.ts.coint_johansen";
const VAR_ID: &str = "econ.ts.var";
const SVAR: &str = "econ.ts.svar";

fn cell(result: &MethodResult, table_id: &str, key: &str, row: usize) -> f64 {
    numbers(table(result, table_id), key)[row]
}

fn close(actual: f64, expected: f64, tolerance: f64) -> bool {
    (actual - expected).abs() <= tolerance
}

fn rel_close(actual: f64, expected: f64, tolerance: f64) -> bool {
    (actual - expected).abs() <= tolerance * expected.abs()
}

fn response_request(id: &str) -> MethodRequest {
    MethodRequest::new(id, "ds-1").with_role("response", &["y"])
}

fn one_series(name: &str, values: &[f64]) -> Dataset {
    dataset(DatasetBuilder::new().numeric(name, values))
}

fn macro_unemp() -> Dataset {
    one_series("y", &MACRO_UNEMP)
}

/// diff-log of a positive series, as the printed fixtures use.
fn diff_log(values: &[f64]) -> Vec<f64> {
    values
        .windows(2)
        .map(|w| libm::log(w[1]) - libm::log(w[0]))
        .collect()
}

fn macro_logs() -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    (
        diff_log(&MACRO_REALGDP),
        diff_log(&MACRO_REALCONS),
        diff_log(&MACRO_REALINV),
    )
}

fn var_dataset() -> Dataset {
    let (gdp, cons, inv) = macro_logs();
    dataset(
        DatasetBuilder::new()
            .numeric("realgdp", &gdp)
            .numeric("realcons", &cons)
            .numeric("realinv", &inv),
    )
}

#[test]
fn adf_unemp_printed() {
    let output = run(&macro_unemp(), &response_request(ADF));
    let stat = cell(&output, "test", "statistic", 0);
    let p_value = cell(&output, "test", "p_value", 0);
    assert!(close(stat, -2.5364584673, 1e-7), "{stat}");
    assert!(close(p_value, 0.1068536646, 1e-7), "{p_value}");
    assert_eq!(cell(&output, "test", "used_lags", 0), 9.0);
    assert_eq!(cell(&output, "test", "nobs", 0), 193.0);
    assert!(close(
        cell(&output, "test", "critical_1", 0),
        -3.4646940755442612,
        1e-7
    ));
    assert!(close(
        cell(&output, "test", "critical_5", 0),
        -2.8766348847254934,
        1e-7
    ));
    assert!(close(
        cell(&output, "test", "critical_10", 0),
        -2.5748163958763994,
        1e-7
    ));
    assert_eq!(table(&output, "test").rows.len(), 1);
}

#[test]
fn adf_constant_and_short_are_errors() {
    let constant = one_series("y", &[3.0; 40]);
    assert!(try_run(&constant, &response_request(ADF)).is_err());
    let short = one_series("y", &[1.0, 2.0, 1.5]);
    assert!(try_run(&short, &response_request(ADF)).is_err());
    let request = response_request(ADF).with_option("max_lag", 500);
    assert!(try_run(&macro_unemp(), &request).is_err());
}

#[test]
fn pp_inflation_printed() {
    let infl = diff_log(&MACRO_CPI);
    let data = one_series("y", &infl);
    let request = response_request(PP)
        .with_option("trend", "c")
        .with_option("lags", 12);
    let output = run(&data, &request);
    let tau = cell(&output, "test", "statistic_tau", 0);
    let rho = cell(&output, "test", "statistic_rho", 0);
    assert!(close(tau, -7.8076798752, 1e-6), "{tau}");
    assert!(close(rho, -108.1560571751, 1e-5), "{rho}");
    assert!(rel_close(
        cell(&output, "test", "p_value", 0),
        1.0563921286280064e-13,
        1e-3
    ));
    assert!(close(
        cell(&output, "test", "critical_1", 0),
        -3.463278767231637,
        1e-7
    ));
    assert!(close(
        cell(&output, "test", "critical_5", 0),
        -2.876001654251945,
        1e-7
    ));
    assert!(close(
        cell(&output, "test", "critical_10", 0),
        -2.5744999359677934,
        1e-7
    ));

    let request_rho = response_request(PP)
        .with_option("trend", "c")
        .with_option("lags", 12)
        .with_option("test_type", "rho");
    let output_rho = run(&data, &request_rho);
    assert!(close(
        cell(&output_rho, "test", "statistic", 0),
        -108.1560571751,
        1e-5
    ));
    assert!(rel_close(
        cell(&output_rho, "test", "p_value", 0),
        2.1377504774838494e-12,
        1e-3
    ));
    assert!(close(
        cell(&output_rho, "test", "critical_5", 0),
        -13.809198818982733,
        1e-6
    ));

    let request_auto = response_request(PP).with_option("trend", "c");
    let output_auto = run(&data, &request_auto);
    assert!(close(
        cell(&output_auto, "test", "statistic_tau", 0),
        -8.1355784802,
        1e-6
    ));
    assert_eq!(cell(&output_auto, "test", "lags", 0), 15.0);
}

#[test]
fn kpss_unemp_printed() {
    let data = macro_unemp();
    let output = run(&data, &response_request(KPSS));
    assert!(close(
        cell(&output, "test", "statistic", 0),
        0.2319897543,
        1e-7
    ));
    assert!(close(cell(&output, "test", "p_value", 0), 0.1, 1e-12));
    assert_eq!(cell(&output, "test", "lags", 0), 9.0);
    assert!(close(cell(&output, "test", "critical_10", 0), 0.347, 1e-12));
    assert!(close(cell(&output, "test", "critical_1", 0), 0.739, 1e-12));

    let legacy = response_request(KPSS).with_option("legacy", true);
    let output = run(&data, &legacy);
    assert!(close(
        cell(&output, "test", "statistic", 0),
        0.1738592682,
        1e-7
    ));
    assert_eq!(cell(&output, "test", "lags", 0), 15.0);

    let ct = response_request(KPSS).with_option("regression", "ct");
    let output = run(&data, &ct);
    assert!(close(
        cell(&output, "test", "statistic", 0),
        0.2290564261,
        1e-7
    ));
    assert!(close(cell(&output, "test", "p_value", 0), 0.01, 1e-12));
}

#[test]
fn za_printed_fixtures() {
    // REAL_GNP, model A, fixed 8 lags (urca/arch printed values).
    let data = one_series("y", &ZA_REAL_GNP);
    let request = response_request(ZA)
        .with_option("model", "a")
        .with_option("method", "fixed")
        .with_option("lags", 8);
    let output = run(&data, &request);
    assert!(close(
        cell(&output, "test", "statistic", 0),
        -5.57615254,
        1e-5
    ));
    assert!(close(cell(&output, "test", "p_value", 0), 0.00311824, 2e-4));
    assert_eq!(cell(&output, "test", "used_lags", 0), 8.0);
    assert!(close(
        cell(&output, "test", "critical_1", 0),
        -5.27644,
        1e-6
    ));
    assert!(close(
        cell(&output, "test", "critical_5", 0),
        -4.81067,
        1e-6
    ));

    // GNP_DEFLATOR, model A, t-stat search to 8 lags -> 5 lags.
    let data = one_series("y", &ZA_GNP_DEFLATOR);
    let request = response_request(ZA)
        .with_option("model", "a")
        .with_option("method", "t-stat")
        .with_option("max_lags", 8);
    let output = run(&data, &request);
    assert!(close(
        cell(&output, "test", "statistic", 0),
        -4.12155389,
        1e-4
    ));
    assert_eq!(cell(&output, "test", "used_lags", 0), 5.0);

    // STOCK_PRICES, model C, t-stat search to 8 lags -> 1 lag.
    let data = one_series("y", &ZA_STOCK_PRICES);
    let request = response_request(ZA)
        .with_option("model", "c")
        .with_option("method", "t-stat")
        .with_option("max_lags", 8);
    let output = run(&data, &request);
    assert!(close(
        cell(&output, "test", "statistic", 0),
        -5.60689030,
        1e-4
    ));
    assert_eq!(cell(&output, "test", "used_lags", 0), 1.0);
    assert!(close(cell(&output, "test", "p_value", 0), 0.00894, 5e-4));

    // REAL_GNP_QTR, model B, t-stat search to 12 lags -> 12 lags.
    let data = one_series("y", &ZA_REAL_GNP_QTR);
    let request = response_request(ZA)
        .with_option("model", "b")
        .with_option("method", "t-stat")
        .with_option("max_lags", 12);
    let output = run(&data, &request);
    assert!(close(
        cell(&output, "test", "statistic", 0),
        -3.02760584,
        1e-5
    ));
    assert_eq!(cell(&output, "test", "used_lags", 0), 12.0);
    assert!(close(cell(&output, "test", "p_value", 0), 0.63992698, 2e-4));
}

#[test]
fn hp_macrodata_printed() {
    let data = one_series("y", &MACRO_REALGDP);
    let output = run(&data, &response_request(HP));
    let cycle = numbers(table(&output, "components"), "cycle");
    let trend = numbers(table(&output, "components"), "trend");
    assert_eq!(cycle.len(), 203);
    assert!(close(cycle[0], 39.5119148, 2e-3), "{}", cycle[0]);
    assert!(close(trend[0], 2670.837085, 2e-3), "{}", trend[0]);
    assert!(close(cycle[1], 80.0885325, 2e-3));
    assert!(close(trend[1], 2698.712468, 2e-3));
    assert!(close(cycle[202], -333.1152428, 2e-3));
    assert!(close(trend[202], 13323.45428, 2e-3));

    let zero = response_request(HP).with_option("lambda", 0.0);
    let output = run(&data, &zero);
    let cycle0 = numbers(table(&output, "components"), "cycle");
    assert!(cycle0.iter().all(|v| *v == 0.0));
}

#[test]
fn hp_too_long_is_error() {
    let long: Vec<f64> = (0..4097).map(|i| i as f64).collect();
    let data = one_series("y", &long);
    assert!(try_run(&data, &response_request(HP)).is_err());
}

#[test]
fn stl_fixture_printed() {
    let data = one_series("y", &STL_Y);
    let request = response_request(STL).with_option("period", 12);
    let output = run(&data, &request);
    let resid = numbers(table(&output, "components"), "resid");
    let seasonal = numbers(table(&output, "components"), "seasonal");
    let trend = numbers(table(&output, "components"), "trend");
    let observed = numbers(table(&output, "components"), "observed");
    assert!(close(resid[0], -0.164147, 2e-6), "{}", resid[0]);
    assert!(close(resid[1], 0.056077, 2e-6));
    assert!(close(resid[2], 0.120829, 2e-6));
    assert!(close(resid[3], 0.119899, 2e-6));
    assert!(close(seasonal[0], -0.048069, 2e-6));
    assert!(close(seasonal[1], 1.970953, 2e-6));
    assert!(close(trend[0], 10.460572, 2e-6));
    assert!(close(trend[3], 11.191103, 2e-6));
    for i in 0..observed.len() {
        assert!(close(observed[i], seasonal[i] + trend[i] + resid[i], 1e-9));
    }

    let robust_request = response_request(STL)
        .with_option("period", 12)
        .with_option("robust", true);
    let output = run(&data, &robust_request);
    let resid = numbers(table(&output, "components"), "resid");
    assert!(close(resid[0], -0.012105, 2e-6), "{}", resid[0]);
    assert!(close(resid[1], 0.011215, 2e-6));
    assert!(close(resid[2], 0.016395, 2e-6));
    assert!(close(resid[3], 0.019587, 2e-6));
}

#[test]
fn stl_period_required() {
    let data = one_series("y", &STL_Y);
    let found = issues(&data, &response_request(STL));
    assert!(!found.is_empty());
    assert!(try_run(&data, &response_request(STL)).is_err());
}

#[test]
fn lag_selection_printed() {
    let data = var_dataset();
    let names = ["realgdp", "realcons", "realinv"];
    let request = MethodRequest::new(LAGSEL, "ds-1")
        .with_role("variables", &names)
        .with_option("max_lag", 12);
    let output = run(&data, &request);
    let criteria = table(&output, "criteria");
    assert_eq!(criteria.rows.len(), 13);
    let nobs = numbers(criteria, "nobs");
    assert_eq!(nobs[0], 190.0);
    assert_eq!(nobs[2], 190.0);
    assert_eq!(nobs[3], 190.0);
    let selected = texts(table(&output, "selected"), "criterion");
    let lags = numbers(table(&output, "selected"), "lags");
    assert_eq!(selected, ["aic", "bic", "hqic", "fpe"]);
    assert_eq!(lags, [3.0, 1.0, 1.0, 3.0]);
}

#[test]
fn var_lag2_printed() {
    let data = var_dataset();
    let names = ["realgdp", "realcons", "realinv"];
    let request = MethodRequest::new(VAR_ID, "ds-1")
        .with_role("variables", &names)
        .with_option("lags", 2);
    let output = run(&data, &request);
    assert!(close(
        cell(&output, "fit", "log_likelihood", 0),
        1962.5708240443246,
        1e-3
    ));
    assert!(close(cell(&output, "fit", "aic", 0), -27.9293394397, 1e-6));
    assert!(close(cell(&output, "fit", "bic", 0), -27.5830161162, 1e-6));
    assert!(close(cell(&output, "fit", "hqic", 0), -27.7891876883, 1e-6));
    assert!(rel_close(
        cell(&output, "fit", "fpe", 0),
        7.421287668356965e-13,
        1e-6
    ));
    assert_eq!(cell(&output, "fit", "nobs", 0), 200.0);
    assert_eq!(table(&output, "coefficients").rows.len(), 21);
    assert_eq!(table(&output, "sigma").rows.len(), 9);
}

#[test]
fn svar_cholesky_printed() {
    let data = var_dataset();
    let names = ["realgdp", "realcons", "realinv"];
    let request = MethodRequest::new(SVAR, "ds-1")
        .with_role("variables", &names)
        .with_option("lags", 3);
    let output = run(&data, &request);
    let mats = table(&output, "matrices");
    let which = texts(mats, "matrix");
    let rows = numbers(mats, "row");
    let cols = numbers(mats, "column");
    let value = numbers(mats, "value");
    let at = |matrix: &str, r: f64, c: f64| -> f64 {
        (0..which.len())
            .find(|&i| which[i] == matrix && rows[i] == r && cols[i] == c)
            .map(|i| value[i])
            .expect("matrix entry")
    };
    assert!(close(at("A", 2.0, 1.0), -0.506802245, 1e-6));
    assert!(close(at("A", 3.0, 1.0), -5.536056520, 1e-5));
    assert!(close(at("A", 3.0, 2.0), 3.04117686, 1e-5));
    assert!(close(at("A", 1.0, 1.0), 1.0, 1e-12));
    assert!(close(at("B", 1.0, 1.0), 0.0075756676, 1e-9));
    assert!(close(at("B", 2.0, 2.0), 0.00512051886, 1e-9));
    assert!(close(at("B", 3.0, 3.0), 0.020708948, 1e-8));
}

#[test]
fn svar_ab_pattern_matches_cholesky() {
    let data = var_dataset();
    let names = ["realgdp", "realcons", "realinv"];
    let request = MethodRequest::new(SVAR, "ds-1")
        .with_role("variables", &names)
        .with_option("lags", 3)
        .with_option("identification", "ab")
        .with_option("a_spec", "1,0,0,E,1,0,E,E,1")
        .with_option("b_spec", "E,0,0,0,E,0,0,0,E");
    let output = run(&data, &request);
    let mats = table(&output, "matrices");
    let which = texts(mats, "matrix");
    let rows = numbers(mats, "row");
    let cols = numbers(mats, "column");
    let value = numbers(mats, "value");
    let at = |matrix: &str, r: f64, c: f64| -> f64 {
        (0..which.len())
            .find(|&i| which[i] == matrix && rows[i] == r && cols[i] == c)
            .map(|i| value[i])
            .expect("matrix entry")
    };
    assert!(close(at("A", 2.0, 1.0), -0.506802245, 1e-4));
    assert!(close(at("B", 1.0, 1.0), 0.0075756676, 1e-6));
}

fn coef_at(output: &MethodResult, term: &str) -> (f64, f64) {
    let terms = texts(table(output, "coefficients"), "term");
    let estimates = numbers(table(output, "coefficients"), "estimate");
    let ses = numbers(table(output, "coefficients"), "std_error");
    let index = terms
        .iter()
        .position(|t| *t == term)
        .unwrap_or_else(|| panic!("term {term}"));
    (estimates[index], ses[index])
}

#[test]
fn arima_wpi_printed() {
    let data = one_series("y", &WPI);
    let request = response_request(ARIMA)
        .with_option("p", 1)
        .with_option("d", 1)
        .with_option("q", 1);
    let output = run(&data, &request);
    let (ar1, _) = coef_at(&output, "ar1");
    let (ma1, _) = coef_at(&output, "ma1");
    let (constant, _) = coef_at(&output, "const");
    let (sigma2, _) = coef_at(&output, "sigma2");
    assert!(close(ar1, 0.874227, 2e-3), "{ar1}");
    assert!(close(ma1, -0.412045, 2e-3), "{ma1}");
    assert!(close(constant, 0.094303, 2e-3), "{constant}");
    assert!(rel_close(sigma2, 0.525684, 0.01), "{sigma2}");
    assert!(close(
        cell(&output, "fit", "log_likelihood", 0),
        -135.351314,
        0.02
    ));
    assert!(close(cell(&output, "fit", "aic", 0), 278.702628, 0.05));
    assert!(close(cell(&output, "fit", "bic", 0), 289.951365, 0.05));
    assert_eq!(cell(&output, "fit", "nobs", 0), 124.0);
    assert_eq!(cell(&output, "fit", "n_params", 0), 4.0);
}

#[test]
fn arima_airline_seasonal_printed() {
    let data = one_series("y", &AIRLINE);
    let request = response_request(ARIMA)
        .with_option("d", 1)
        .with_option("q", 1)
        .with_option("seasonal_d", 1)
        .with_option("seasonal_q", 1)
        .with_option("seasonal_period", 12)
        .with_option("trend", "n");
    let output = run(&data, &request);
    let (ma1, _) = coef_at(&output, "ma1");
    let (sma1, _) = coef_at(&output, "sma1");
    let (sigma2, _) = coef_at(&output, "sigma2");
    assert!(close(ma1, -0.308677, 2e-3), "{ma1}");
    assert!(close(sma1, -0.107449, 2e-3), "{sma1}");
    assert!(rel_close(sigma2, 135.42, 0.01), "{sigma2}");
    assert!(close(
        cell(&output, "fit", "log_likelihood", 0),
        -507.501484,
        0.02
    ));
}

#[test]
fn sarimax_exog_smoke() {
    let trend_xs: Vec<f64> = (1..=144).map(|i| i as f64).collect();
    let data = dataset(
        DatasetBuilder::new()
            .numeric("y", &AIRLINE)
            .numeric("t", &trend_xs),
    );
    let request = response_request(SARIMAX)
        .with_role("exog", &["t"])
        .with_option("d", 1)
        .with_option("q", 1)
        .with_option("seasonal_d", 1)
        .with_option("seasonal_q", 1)
        .with_option("seasonal_period", 12)
        .with_option("trend", "n");
    let output = run(&data, &request);
    let (exog_coef, _) = coef_at(&output, "t");
    assert!(exog_coef.is_finite());
    assert!(cell(&output, "fit", "sigma2", 0) > 0.0);
}

#[test]
fn eg_macrodata_printed() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric("realcons", &MACRO_REALCONS)
            .numeric("realgdp", &MACRO_REALGDP),
    );
    let request = MethodRequest::new(EG, "ds-1")
        .with_role("response", &["realcons"])
        .with_role("variables", &["realgdp"]);
    let output = run(&data, &request);
    assert!(close(
        cell(&output, "test", "statistic", 0),
        -1.8301709861,
        1e-6
    ));
    assert!(close(
        cell(&output, "test", "p_value", 0),
        0.6149545602,
        1e-6
    ));
    // 1% surface at N=2, T=202 with the paper's beta2 = -22.527 (the
    // reference implementation's -33.527 is a transcription error).
    assert!(close(
        cell(&output, "test", "critical_1", 0),
        -3.951209405,
        1e-6
    ));
    assert!(close(
        cell(&output, "test", "critical_5", 0),
        -3.36654523,
        1e-6
    ));
    assert!(close(
        cell(&output, "test", "critical_10", 0),
        -3.0655127,
        1e-6
    ));
    let (slope, _) = coef_at(&output, "realgdp");
    assert!(slope.is_finite());
}

#[test]
fn eg_perfect_fit_undefined() {
    let x: Vec<f64> = (0..60)
        .map(|i| libm::sin(i as f64 * 0.31) + i as f64 * 0.05)
        .collect();
    let y: Vec<f64> = x.iter().map(|v| 2.0 * v + 1.0).collect();
    let data = dataset(DatasetBuilder::new().numeric("y", &y).numeric("x", &x));
    let request = MethodRequest::new(EG, "ds-1")
        .with_role("response", &["y"])
        .with_role("variables", &["x"]);
    let output = run(&data, &request);
    assert!(cell(&output, "test", "statistic", 0).is_nan());
}

#[test]
fn johansen_printed() {
    let log_gdp: Vec<f64> = MACRO_REALGDP.iter().map(|v| libm::log(*v)).collect();
    let log_cons: Vec<f64> = MACRO_REALCONS.iter().map(|v| libm::log(*v)).collect();
    let log_inv: Vec<f64> = MACRO_REALINV.iter().map(|v| libm::log(*v)).collect();
    let data = dataset(
        DatasetBuilder::new()
            .numeric("realgdp", &log_gdp)
            .numeric("realcons", &log_cons)
            .numeric("realinv", &log_inv),
    );
    let names = ["realgdp", "realcons", "realinv"];
    let request = MethodRequest::new(JOHANSEN, "ds-1").with_role("variables", &names);
    let output = run(&data, &request);
    let trace = numbers(table(&output, "test"), "trace");
    let max_eig = numbers(table(&output, "test"), "max_eig");
    assert!(close(trace[0], 28.868229, 1e-4), "{}", trace[0]);
    assert!(close(trace[1], 11.443632, 1e-4));
    assert!(close(trace[2], 2.590841, 1e-4));
    assert!(close(max_eig[0], 17.424597, 1e-4));
    assert!(close(max_eig[2], 2.590841, 1e-4));

    let request_m1 = MethodRequest::new(JOHANSEN, "ds-1")
        .with_role("variables", &names)
        .with_option("det_order", -1);
    let output = run(&data, &request_m1);
    assert!(close(cell(&output, "test", "trace", 0), 110.032937, 1e-4));
    assert!(close(
        cell(&output, "test", "eigenvalue", 0),
        0.38504807,
        1e-6
    ));

    let request_1 = MethodRequest::new(JOHANSEN, "ds-1")
        .with_role("variables", &names)
        .with_option("det_order", 1);
    let output = run(&data, &request_1);
    assert!(close(cell(&output, "test", "trace", 0), 26.991032, 1e-4));
}

#[test]
fn johansen_critical_values_undefined_beyond_table() {
    // Thirteen variables: the MacKinnon-Haug-Michelis tables end at 12.
    let mut builder = DatasetBuilder::new();
    let mut names: Vec<String> = Vec::new();
    for v in 0..13 {
        let name = format!("v{v}");
        // Deterministic pseudo-random values: smooth series would make
        // the Johansen moment matrices singular before the critical
        // values are even consulted.
        let mut state = 0x2545_F491_4F6C_DD1Du64
            ^ u64::try_from(v)
                .unwrap()
                .wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let values: Vec<f64> = (0..60)
            .map(|i| {
                state = state
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                ((state >> 11) as f64) / 9_007_199_254_740_992.0 - 0.5 + i as f64 * 0.001
            })
            .collect();
        builder = builder.numeric(&name, &values);
        names.push(name);
    }
    let data = dataset(builder);
    let refs: Vec<&str> = names.iter().map(String::as_str).collect();
    let request = MethodRequest::new(JOHANSEN, "ds-1").with_role("variables", &refs);
    let output = run(&data, &request);
    let crits = numbers(table(&output, "test"), "trace_crit_95");
    assert!(crits[0].is_nan());
}

fn dane_data() -> Dataset {
    dataset(
        DatasetBuilder::new()
            .numeric("lrm", &DANE_LRM)
            .numeric("lry", &DANE_LRY)
            .numeric("ibo", &DANE_IBO)
            .numeric("ide", &DANE_IDE),
    )
}

fn ardl_request(case: i64) -> MethodRequest {
    MethodRequest::new(ARDL, "ds-1")
        .with_role("response", &["lrm"])
        .with_role("variables", &["lry", "ibo", "ide"])
        .with_option("case", case)
        .with_option("y_lags", 3)
        .with_option("x_lags", "0,2,1")
}

#[test]
fn ardl_bounds_dane_printed() {
    let data = dane_data();
    let expected_f = [
        (1, 0.7109023),
        (2, 5.1167682),
        (3, 6.2058749),
        (4, 5.4306221),
        (5, 6.7853249),
    ];
    for (case, expected) in expected_f {
        let output = run(&data, &ardl_request(case));
        let f = cell(&output, "test", "f_statistic", 0);
        assert!(close(f, expected, 1e-5), "case {case}: {f}");
    }
    let output = run(&data, &ardl_request(3));
    let bounds = table(&output, "bounds");
    let lower = numbers(bounds, "lower");
    let upper = numbers(bounds, "upper");
    assert!(close(lower[1], 2.877209, 1e-5));
    assert!(close(upper[1], 4.010500, 1e-5));
    assert!(close(lower[0], 2.456553, 1e-5));
    assert!(close(upper[3], 6.402243, 1e-5));
    assert!(rel_close(
        cell(&output, "test", "p_lower", 0),
        9.048830953994891e-05,
        1e-3
    ));
    assert!(rel_close(
        cell(&output, "test", "p_upper", 0),
        0.00142366541432426,
        1e-3
    ));
    let conclusion = texts(table(&output, "test"), "conclusion");
    assert_eq!(conclusion, ["Cointegration"]);
    assert_eq!(cell(&output, "test", "nobs", 0), 52.0);
}

// Reference data (printed fixtures, BSD sources; see docs/literature/econ-ts.md).

const VECM: &str = "econ.ts.vecm";
const GRANGER: &str = "econ.ts.granger";
const GARCH: &str = "econ.ts.garch";
const EGARCH: &str = "econ.ts.egarch";
const GJR: &str = "econ.ts.gjr_garch";
const FORECAST_EVAL: &str = "econ.ts.forecast_eval";
const ACF_PACF: &str = "econ.ts.acf_pacf";

#[test]
fn vecm_printed() {
    let log_gdp: Vec<f64> = MACRO_REALGDP.iter().map(|v| libm::log(*v)).collect();
    let log_cons: Vec<f64> = MACRO_REALCONS.iter().map(|v| libm::log(*v)).collect();
    let log_inv: Vec<f64> = MACRO_REALINV.iter().map(|v| libm::log(*v)).collect();
    let data = dataset(
        DatasetBuilder::new()
            .numeric("realgdp", &log_gdp)
            .numeric("realcons", &log_cons)
            .numeric("realinv", &log_inv),
    );
    let names = ["realgdp", "realcons", "realinv"];
    let request = MethodRequest::new(VECM, "ds-1")
        .with_role("variables", &names)
        .with_option("rank", 1)
        .with_option("k_ar_diff", 1)
        .with_option("deterministic", "co");
    let output = run(&data, &request);
    let alpha = numbers(table(&output, "alpha"), "value");
    assert!(close(alpha[0], -0.0005697308, 1e-9), "{}", alpha[0]);
    assert!(close(alpha[1], 0.0001281545, 1e-9), "{}", alpha[1]);
    assert!(close(alpha[2], -0.0071397585, 1e-9), "{}", alpha[2]);
    let beta = numbers(table(&output, "beta"), "value");
    assert!(close(beta[0], 1.0, 1e-12), "{}", beta[0]);
    assert!(rel_close(beta[1], -20.0969063879, 1e-7), "{}", beta[1]);
    assert!(rel_close(beta[2], 15.6607698598, 1e-7), "{}", beta[2]);
    let gamma = numbers(table(&output, "gamma"), "estimate");
    // Equation-major rows: lag1 terms then const, per equation.
    let expected_gamma = [
        -0.3145163602,
        0.7412426710,
        0.0609022066,
        -0.0270795592,
        -0.1393475469,
        0.3288845881,
        0.0418543864,
        0.0131823264,
        -1.9258635500,
        4.5227959397,
        0.3381235681,
        -0.4000221732,
    ];
    for (actual, expected) in gamma.iter().zip(expected_gamma.iter()) {
        assert!(
            rel_close(*actual, *expected, 1e-6),
            "{} vs {}",
            actual,
            expected
        );
    }
    assert!(close(
        cell(&output, "fit", "log_likelihood", 0),
        1972.6571071290368,
        1e-4
    ));
    assert!(close(cell(&output, "fit", "nobs", 0), 201.0, 0.0));

    // Rank 0 reduces to a VAR in differences: alpha/beta empty.
    let request0 = MethodRequest::new(VECM, "ds-1")
        .with_role("variables", &names)
        .with_option("rank", 0)
        .with_option("k_ar_diff", 1)
        .with_option("deterministic", "co");
    let output0 = run(&data, &request0);
    assert!(numbers(table(&output0, "alpha"), "value").is_empty());
    assert!(numbers(table(&output0, "beta"), "value").is_empty());
    assert!(cell(&output0, "gamma", "estimate", 0).is_finite());
}

#[test]
fn granger_printed() {
    let (gdp, cons, _inv) = macro_logs();
    let data = dataset(
        DatasetBuilder::new()
            .numeric("realgdp", &gdp)
            .numeric("realcons", &cons),
    );
    let request = MethodRequest::new(GRANGER, "ds-1")
        .with_role("response", &["realgdp"])
        .with_role("variables", &["realcons"])
        .with_option("max_lag", 4)
        .with_option("trend", "c");
    let output = run(&data, &request);
    let f_stat = numbers(table(&output, "test"), "f_statistic");
    let chi2 = numbers(table(&output, "test"), "chi2_statistic");
    let lr = numbers(table(&output, "test"), "lr_statistic");
    assert!(rel_close(f_stat[0], 28.9969709, 1e-6), "{}", f_stat[0]);
    assert!(rel_close(chi2[0], 29.4363189, 1e-6), "{}", chi2[0]);
    assert!(rel_close(lr[0], 27.4705981, 1e-6), "{}", lr[0]);
    assert!(rel_close(f_stat[1], 19.0353176, 1e-6), "{}", f_stat[1]);
    assert!(rel_close(f_stat[2], 13.5290023, 1e-6), "{}", f_stat[2]);
    assert!(rel_close(f_stat[3], 11.0070212, 1e-6), "{}", f_stat[3]);
    let p_f = cell(&output, "test", "f_p_value", 0);
    assert!(p_f > 0.0 && p_f < 1e-6, "{p_f}");
    assert!(close(cell(&output, "test", "df_resid", 0), 198.0, 0.0));
    assert!(close(cell(&output, "test", "df_resid", 3), 189.0, 0.0));
    assert!(close(cell(&output, "test", "nobs", 0), 201.0, 0.0));
}

#[test]
fn granger_needs_cause_and_response() {
    let (gdp, _cons, _inv) = macro_logs();
    let data = one_series("y", &gdp);
    let request = MethodRequest::new(GRANGER, "ds-1").with_role("response", &["y"]);
    assert!(try_run(&data, &request).is_err());
}

fn pct_growth() -> Vec<f64> {
    MACRO_REALGDP
        .windows(2)
        .map(|w| 100.0 * (libm::log(w[1]) - libm::log(w[0])))
        .collect()
}

fn vol_coef(output: &MethodResult, term: &str) -> f64 {
    let terms = texts(table(output, "coefficients"), "term");
    let ests = numbers(table(output, "coefficients"), "estimate");
    let pos = terms.iter().position(|t| *t == term).expect("term present");
    ests[pos]
}

#[test]
fn garch_printed() {
    let y = pct_growth();
    let data = one_series("y", &y);
    let request = response_request(GARCH);
    let output = run(&data, &request);
    assert!(
        close(vol_coef(&output, "const"), 0.85174873, 2e-3),
        "{}",
        vol_coef(&output, "const")
    );
    assert!(close(vol_coef(&output, "omega"), 0.03322788, 2e-3));
    assert!(close(vol_coef(&output, "alpha1"), 0.23643621, 2e-3));
    assert!(close(vol_coef(&output, "beta1"), 0.74852538, 2e-3));
    let llf = cell(&output, "fit", "log_likelihood", 0);
    assert!(llf >= -244.59051100550636 - 0.01, "{llf}");
    assert!(close(llf, -244.59051100550636, 0.05), "{llf}");
    assert!(close(cell(&output, "fit", "nobs", 0), 202.0, 0.0));
    assert!(close(cell(&output, "fit", "n_params", 0), 4.0, 0.0));
    let variances = numbers(table(&output, "variance"), "conditional_variance");
    assert_eq!(variances.len(), 202);
    assert!(variances.iter().all(|v| *v > 0.0));
}

#[test]
fn gjr_garch_printed() {
    let y = pct_growth();
    let data = one_series("y", &y);
    let request = response_request(GJR);
    let output = run(&data, &request);
    assert!(close(vol_coef(&output, "const"), 0.87233896, 3e-3));
    assert!(close(vol_coef(&output, "omega"), 0.05637906, 3e-3));
    assert!(close(vol_coef(&output, "alpha1"), 0.1705032, 3e-3));
    assert!(close(vol_coef(&output, "gamma1"), 0.30347899, 5e-3));
    assert!(close(vol_coef(&output, "beta1"), 0.64910704, 3e-3));
    let llf = cell(&output, "fit", "log_likelihood", 0);
    assert!(llf >= -243.18561828321032 - 0.01, "{llf}");
    assert!(close(llf, -243.18561828321032, 0.05), "{llf}");
}

#[test]
fn egarch_printed() {
    let y = pct_growth();
    let data = one_series("y", &y);
    let request = response_request(EGARCH);
    let output = run(&data, &request);
    assert!(
        close(vol_coef(&output, "const"), 0.85478153, 3e-3),
        "{} vs 0.85478153",
        vol_coef(&output, "const")
    );
    assert!(
        close(vol_coef(&output, "omega"), -0.05251856, 3e-3),
        "{} vs -0.05251856",
        vol_coef(&output, "omega")
    );
    assert!(
        close(vol_coef(&output, "alpha1"), 0.48012854, 5e-3),
        "{} vs 0.48012854",
        vol_coef(&output, "alpha1")
    );
    assert!(
        close(vol_coef(&output, "gamma1"), -0.15456501, 5e-3),
        "{} vs -0.15456501",
        vol_coef(&output, "gamma1")
    );
    assert!(
        close(vol_coef(&output, "beta1"), 0.86292913, 3e-3),
        "{} vs 0.86292913",
        vol_coef(&output, "beta1")
    );
    let llf = cell(&output, "fit", "log_likelihood", 0);
    assert!(llf >= -240.64338283817273 - 0.01, "{llf}");
    assert!(close(llf, -240.64338283817273, 0.05), "{llf}");
}

#[test]
fn garch_constant_series_is_error() {
    let data = one_series("y", &[3.0; 40]);
    assert!(try_run(&data, &response_request(GARCH)).is_err());
    assert!(try_run(&data, &response_request(EGARCH)).is_err());
    assert!(try_run(&data, &response_request(GJR)).is_err());
}

fn dm_dataset() -> Dataset {
    let y = diff_log(&MACRO_REALCONS);
    let mean = y.iter().sum::<f64>() / y.len() as f64;
    let mut fa = vec![0.0];
    fa.extend_from_slice(&y[..y.len() - 1]);
    let fb = vec![mean; y.len()];
    dataset(
        DatasetBuilder::new()
            .numeric("y", &y)
            .numeric("fa", &fa)
            .numeric("fb", &fb),
    )
}

#[test]
fn forecast_eval_printed() {
    let data = dm_dataset();
    let make = |harvey: bool, criterion: &str| {
        MethodRequest::new(FORECAST_EVAL, "ds-1")
            .with_role("response", &["y"])
            .with_role("variables", &["fa", "fb"])
            .with_option("criterion", criterion)
            .with_option("harvey_adj", harvey)
    };
    let output = run(&data, &make(false, "mse"));
    let stat = cell(&output, "dm_test", "statistic", 0);
    let p_value = cell(&output, "dm_test", "p_value", 0);
    assert!(close(stat, 3.0889492693970673, 1e-9), "{stat}");
    assert!(close(p_value, 0.002008657349727996, 1e-9), "{p_value}");
    assert!(close(cell(&output, "dm_test", "lags", 0), 6.0, 0.0));
    assert!(close(cell(&output, "dm_test", "nobs", 0), 202.0, 0.0));

    let output_hln = run(&data, &make(true, "mse"));
    let stat_hln = cell(&output_hln, "dm_test", "statistic", 0);
    let p_hln = cell(&output_hln, "dm_test", "p_value", 0);
    assert!(close(stat_hln, 3.081293869103605, 1e-9), "{stat_hln}");
    assert!(close(p_hln, 0.0023498210920925838, 1e-9), "{p_hln}");

    let output_mae = run(&data, &make(false, "mae"));
    let stat_mae = cell(&output_mae, "dm_test", "statistic", 0);
    assert!(close(stat_mae, 3.5647876295558256, 1e-9), "{stat_mae}");

    // Accuracy rows exist for both forecasts and are finite.
    let mses = numbers(table(&output, "accuracy"), "mse");
    assert_eq!(mses.len(), 2);
    assert!(mses.iter().all(|v| v.is_finite() && *v > 0.0));
}

#[test]
fn acf_pacf_printed() {
    let data = macro_unemp();
    let request = response_request(ACF_PACF).with_option("lags", 10);
    let output = run(&data, &request);
    let acf = numbers(table(&output, "acf"), "acf");
    let expected_acf = [
        1.0, 0.95614769, 0.87964048, 0.79278695, 0.70633772, 0.62703196, 0.55577557, 0.49050306,
        0.42883932, 0.37625982, 0.33159204,
    ];
    assert_eq!(acf.len(), expected_acf.len());
    for (actual, expected) in acf.iter().zip(expected_acf.iter()) {
        assert!(
            close(*actual, *expected, 1e-7),
            "{} vs {}",
            actual,
            expected
        );
    }
    let pacf = numbers(table(&output, "pacf"), "pacf");
    let expected_pacf = [
        1.0,
        0.96088109,
        -0.454966484,
        -0.00280073703,
        -0.000303139600,
        0.0313136910,
        -0.0101684817,
        -0.0312559448,
        -0.0370196746,
        0.0864484350,
        -0.0159151128,
    ];
    assert_eq!(pacf.len(), expected_pacf.len());
    for (actual, expected) in pacf.iter().zip(expected_pacf.iter()) {
        assert!(
            close(*actual, *expected, 1e-7),
            "{} vs {}",
            actual,
            expected
        );
    }

    // Adjusted ACF.
    let request_adj = response_request(ACF_PACF)
        .with_option("lags", 5)
        .with_option("adjusted", true);
    let output_adj = run(&data, &request_adj);
    let acf_adj = numbers(table(&output_adj, "acf"), "acf");
    let expected_adj = [
        1.0, 0.96088109, 0.88839312, 0.80467876, 0.72053546, 0.6428661,
    ];
    for (actual, expected) in acf_adj.iter().zip(expected_adj.iter()) {
        assert!(
            close(*actual, *expected, 1e-7),
            "{} vs {}",
            actual,
            expected
        );
    }

    // OLS PACF.
    let request_ols = response_request(ACF_PACF)
        .with_option("lags", 10)
        .with_option("pacf_method", "ols");
    let output_ols = run(&data, &request_ols);
    let pacf_ols = numbers(table(&output_ols, "pacf"), "pacf");
    let expected_ols = [
        1.0,
        0.98804418,
        -0.67997394,
        0.0680482,
        -0.03680567,
        0.08014381,
        -0.05814555,
        -0.09134986,
        0.05586672,
        0.16594103,
        -0.16514345,
    ];
    for (actual, expected) in pacf_ols.iter().zip(expected_ols.iter()) {
        assert!(
            close(*actual, *expected, 1e-7),
            "{} vs {}",
            actual,
            expected
        );
    }

    // Default lag counts: ACF min(int(10*log10 203), 202) = 23 rows 0..=23;
    // PACF min(23, 100) = 23.
    let output_default = run(&data, &response_request(ACF_PACF));
    assert_eq!(numbers(table(&output_default, "acf"), "acf").len(), 24);
    assert_eq!(numbers(table(&output_default, "pacf"), "pacf").len(), 24);

    // Requested lags above n/2 are an error.
    let data_short = one_series("y", &[1.0, 2.0, 4.0, 7.0, 11.0, 16.0, 22.0, 29.0]);
    let request_bad = response_request(ACF_PACF).with_option("lags", 5);
    assert!(try_run(&data_short, &request_bad).is_err());
}

const MACRO_UNEMP: [f64; 203] = [
    5.8, 5.1, 5.3, 5.6, 5.2, 5.2, 5.6, 6.3, 6.8, 7.0, 6.8, 6.2, 5.6, 5.5, 5.6, 5.5, 5.8, 5.7, 5.5,
    5.6, 5.5, 5.2, 5.0, 5.0, 4.9, 4.7, 4.4, 4.1, 3.9, 3.8, 3.8, 3.7, 3.8, 3.8, 3.8, 3.9, 3.7, 3.5,
    3.5, 3.4, 3.4, 3.4, 3.6, 3.6, 4.2, 4.8, 5.2, 5.8, 5.9, 5.9, 6.0, 6.0, 5.8, 5.7, 5.6, 5.3, 5.0,
    4.9, 4.8, 4.8, 5.1, 5.2, 5.6, 6.6, 8.2, 8.9, 8.5, 8.3, 7.7, 7.6, 7.7, 7.8, 7.5, 7.1, 6.9, 6.6,
    6.3, 6.0, 6.0, 5.9, 5.9, 5.7, 5.9, 5.9, 6.3, 7.3, 7.7, 7.4, 7.4, 7.4, 7.4, 8.2, 8.8, 9.4, 9.9,
    10.7, 10.4, 10.1, 9.4, 8.5, 7.9, 7.5, 7.4, 7.3, 7.3, 7.3, 7.2, 7.0, 7.0, 7.2, 7.0, 6.8, 6.6,
    6.3, 6.0, 5.9, 5.7, 5.5, 5.5, 5.3, 5.2, 5.2, 5.3, 5.4, 5.3, 5.3, 5.7, 6.1, 6.6, 6.8, 6.9, 7.1,
    7.4, 7.6, 7.6, 7.4, 7.2, 7.1, 6.8, 6.6, 6.6, 6.2, 6.0, 5.6, 5.5, 5.7, 5.7, 5.6, 5.5, 5.5, 5.3,
    5.3, 5.2, 5.0, 4.9, 4.7, 4.6, 4.4, 4.5, 4.4, 4.3, 4.3, 4.2, 4.1, 4.0, 3.9, 4.0, 3.9, 4.2, 4.4,
    4.8, 5.5, 5.7, 5.8, 5.7, 5.8, 5.9, 6.2, 6.1, 5.8, 5.7, 5.6, 5.4, 5.4, 5.3, 5.1, 5.0, 4.9, 4.7,
    4.7, 4.7, 4.4, 4.5, 4.5, 4.7, 4.8, 4.9, 5.4, 6.0, 6.9, 8.1, 9.2, 9.6,
];

const MACRO_CPI: [f64; 203] = [
    28.98, 29.15, 29.35, 29.37, 29.54, 29.55, 29.75, 29.84, 29.81, 29.92, 29.98, 30.04, 30.21,
    30.22, 30.38, 30.44, 30.48, 30.69, 30.75, 30.94, 30.95, 31.02, 31.12, 31.28, 31.38, 31.58,
    31.65, 31.88, 32.28, 32.45, 32.85, 32.9, 33.1, 33.4, 33.7, 34.1, 34.4, 34.9, 35.3, 35.7, 36.3,
    36.8, 37.3, 37.9, 38.5, 38.9, 39.4, 39.9, 40.1, 40.6, 40.9, 41.2, 41.5, 41.8, 42.2, 42.7, 43.7,
    44.2, 45.6, 46.8, 48.1, 49.3, 51.0, 52.3, 53.0, 54.0, 54.9, 55.8, 56.1, 57.0, 57.9, 58.7, 60.0,
    60.8, 61.6, 62.7, 63.9, 65.5, 67.1, 68.5, 70.6, 73.0, 75.2, 78.0, 80.9, 82.6, 84.7, 87.2, 89.1,
    91.5, 93.4, 94.4, 95.0, 97.5, 98.1, 97.9, 98.8, 99.8, 100.8, 102.1, 103.3, 104.1, 105.1, 105.7,
    107.0, 107.7, 108.5, 109.9, 108.7, 109.5, 110.2, 111.4, 112.7, 113.8, 115.0, 116.0, 117.2,
    118.5, 119.9, 121.2, 123.1, 124.5, 125.4, 127.5, 128.9, 130.5, 133.4, 134.7, 135.1, 136.2,
    137.2, 138.3, 139.4, 140.5, 141.7, 142.8, 143.8, 144.5, 145.6, 146.3, 147.2, 148.4, 149.4,
    150.5, 151.8, 152.6, 153.5, 154.7, 156.1, 157.0, 158.2, 159.4, 159.9, 160.4, 161.5, 162.0,
    162.2, 163.2, 163.9, 164.7, 165.9, 166.7, 168.1, 169.3, 170.9, 172.7, 173.9, 175.6, 176.4,
    177.4, 177.6, 177.7, 179.3, 180.0, 181.2, 182.6, 183.2, 183.7, 184.9, 186.3, 187.4, 189.1,
    190.8, 191.8, 193.8, 194.7, 199.2, 199.4, 200.7, 202.7, 201.9, 203.574, 205.92, 207.338,
    209.133, 212.495, 213.997, 218.61, 216.889, 212.174, 212.671, 214.469, 216.385,
];


// ---------------------------------------------------------------------------
// C-121: econ.diag. Anchors are the values printed by statsmodels on the
// diff-log macrodata regression (DL realgdp on DL realcons, DL realinv).
// Specification: docs/literature/econ-diag.md.

const BG: &str = "econ.diag.breusch_godfrey";
const ARCHLM: &str = "econ.diag.arch_lm";
const BP: &str = "econ.diag.breusch_pagan";
const JB: &str = "econ.diag.jarque_bera";
const DW: &str = "econ.diag.durbin_watson";
const LB: &str = "econ.diag.ljung_box";
const CHOW: &str = "econ.diag.chow";
const QA: &str = "econ.diag.quandt_andrews";
const BAIPERRON: &str = "econ.diag.bai_perron";
const CUSUM: &str = "econ.diag.cusum";
const CUSUMSQ: &str = "econ.diag.cusumsq";

fn diag_request(id: &str) -> MethodRequest {
    MethodRequest::new(id, "ds-1")
        .with_role("response", &["realgdp"])
        .with_role("variables", &["realcons", "realinv"])
}

#[test]
fn bg_printed() {
    let output = run(&var_dataset(), &diag_request(BG).with_option("nlags", 4));
    assert!(close(cell(&output, "test", "lm", 0), 8.1936716144, 1e-6));
    assert!(close(
        cell(&output, "test", "lm_p_value", 0),
        0.0847359024,
        1e-6
    ));
    assert!(close(
        cell(&output, "test", "f_statistic", 0),
        2.0610343044,
        1e-6
    ));
    assert!(close(
        cell(&output, "test", "f_p_value", 0),
        0.0874276756,
        1e-6
    ));
    assert!(close(cell(&output, "test", "nobs", 0), 198.0, 0.0));
}

#[test]
fn arch_lm_printed() {
    let output = run(&var_dataset(), &diag_request(ARCHLM).with_option("nlags", 4));
    assert!(close(cell(&output, "test", "lm", 0), 8.3919086549, 1e-6));
    assert!(close(
        cell(&output, "test", "lm_p_value", 0),
        0.0782321947,
        1e-6
    ));
    assert!(close(
        cell(&output, "test", "f_statistic", 0),
        2.1355079824,
        1e-6
    ));
    assert!(close(
        cell(&output, "test", "f_p_value", 0),
        0.0779318859,
        1e-6
    ));
    let corrected = run(
        &var_dataset(),
        &diag_request(ARCHLM)
            .with_option("nlags", 4)
            .with_option("ddof", 3),
    );
    assert!(close(
        cell(&corrected, "test", "lm", 0),
        8.2647585238,
        1e-6
    ));
}

#[test]
fn breusch_pagan_printed() {
    let output = run(&var_dataset(), &diag_request(BP));
    assert!(close(cell(&output, "test", "lm", 0), 2.6936473382, 1e-6));
    assert!(close(
        cell(&output, "test", "lm_p_value", 0),
        0.2600650026,
        1e-6
    ));
    assert!(close(
        cell(&output, "test", "f_statistic", 0),
        1.3447534741,
        1e-6
    ));
    assert!(close(
        cell(&output, "test", "f_p_value", 0),
        0.2629615950,
        1e-6
    ));
    let classic = run(&var_dataset(), &diag_request(BP).with_option("robust", false));
    assert!(close(cell(&classic, "test", "lm", 0), 5.4726022434, 1e-6));
    assert!(close(
        cell(&classic, "test", "lm_p_value", 0),
        0.0648096270,
        1e-5
    ));
}

#[test]
fn jarque_bera_printed() {
    let output = run(&var_dataset(), &diag_request(JB));
    assert!(close(
        cell(&output, "test", "statistic", 0),
        43.3512726043,
        1e-5
    ));
    assert!(rel_close(
        cell(&output, "test", "p_value", 0),
        3.8582535303e-10,
        1e-3
    ));
    assert!(close(
        cell(&output, "test", "skewness", 0),
        0.4725661442,
        1e-7
    ));
    assert!(close(
        cell(&output, "test", "kurtosis", 0),
        5.0633398187,
        1e-7
    ));
}

#[test]
fn durbin_watson_printed() {
    let output = run(&var_dataset(), &diag_request(DW));
    assert!(close(
        cell(&output, "test", "statistic", 0),
        1.9346813624,
        1e-7
    ));
}

#[test]
fn ljung_box_printed() {
    let output = run(&var_dataset(), &diag_request(LB).with_option("nlags", 20));
    let table = table(&output, "test");
    assert!(close(numbers(table, "lb_statistic")[0], 0.164506, 1e-4));
    assert!(close(numbers(table, "lb_statistic")[3], 8.331701, 1e-4));
    assert!(close(numbers(table, "lb_p_value")[3], 0.080156, 1e-4));
    assert!(close(numbers(table, "lb_statistic")[19], 26.851740, 1e-4));
    assert!(close(numbers(table, "lb_p_value")[19], 0.139487, 1e-4));
    assert!(close(numbers(table, "bp_statistic")[19], 25.368059, 1e-4));
    assert!(close(numbers(table, "df")[19], 20.0, 0.0));
    let adjusted = run(
        &var_dataset(),
        &diag_request(LB)
            .with_option("nlags", 10)
            .with_option("model_df", 2),
    );
    let atable = table(&adjusted, "test");
    assert!(close(numbers(atable, "lb_p_value")[9], 0.072326, 1e-4));
    assert!(numbers(atable, "lb_p_value")[1].is_nan());
}

#[test]
fn chow_printed() {
    let output = run(&var_dataset(), &diag_request(CHOW));
    assert!(close(
        cell(&output, "test", "statistic", 0),
        1.4053175160,
        1e-6
    ));
    assert!(close(cell(&output, "test", "p_value", 0), 0.242485, 1e-4));
    assert!(close(cell(&output, "test", "break_index", 0), 102.0, 0.0));
    assert!(close(cell(&output, "test", "df_num", 0), 3.0, 0.0));
    assert!(close(cell(&output, "test", "df_resid", 0), 196.0, 0.0));
}

#[test]
fn quandt_andrews_printed() {
    let output = run(
        &var_dataset(),
        &diag_request(QA).with_option("trim", 0.15),
    );
    assert!(close(
        cell(&output, "test", "statistic", 0),
        3.24195497,
        1e-6
    ));
    assert!(close(cell(&output, "test", "break_index", 0), 33.0, 0.0));
    assert!(close(
        cell(&output, "test", "sup_wald", 0),
        9.7258649100,
        3e-6
    ));
    assert!(close(cell(&output, "test", "crit_01", 0), 6.027440, 1e-5));
    assert!(close(cell(&output, "test", "crit_05", 0), 4.692284, 1e-5));
    assert!(close(cell(&output, "test", "crit_10", 0), 4.074287, 1e-5));
    let p = cell(&output, "test", "p_value", 0);
    assert!(p > 0.22 && p < 0.25, "supF p-value {p}");
    let offgrid = run(
        &var_dataset(),
        &diag_request(QA).with_option("trim", 0.12),
    );
    assert!(cell(&offgrid, "test", "statistic", 0).is_finite());
    assert!(cell(&offgrid, "test", "p_value", 0).is_nan());
    assert!(cell(&offgrid, "test", "crit_05", 0).is_nan());
}

#[test]
fn quandt_andrews_many_parameters_undefined() {
    let (gdp, _, _) = macro_logs();
    let mut builder = DatasetBuilder::new().numeric("realgdp", &gdp);
    let mut names: Vec<String> = Vec::new();
    for j in 0..9usize {
        let col: Vec<f64> = (0..gdp.len())
            .map(|i| libm::sin((i as f64) * 0.11 * (j as f64 + 1.0)) + 0.01 * i as f64)
            .collect();
        let name = format!("v{j}");
        builder = builder.numeric(&name, &col);
        names.push(name);
    }
    let refs: Vec<&str> = names.iter().map(String::as_str).collect();
    let data = dataset(builder);
    let request = MethodRequest::new(QA, "ds-1")
        .with_role("response", &["realgdp"])
        .with_role("variables", &refs)
        .with_option("trim", 0.15);
    let output = run(&data, &request);
    assert!(cell(&output, "test", "statistic", 0).is_finite());
    assert!(cell(&output, "test", "p_value", 0).is_nan());
}

#[test]
fn bai_perron_macro_printed() {
    let output = run(
        &var_dataset(),
        &diag_request(BAIPERRON)
            .with_option("trim", 0.15)
            .with_option("max_breaks", 4),
    );
    let models = table(&output, "models");
    assert!(rel_close(numbers(models, "ssr")[0], 0.0020197544, 1e-6));
    assert!(close(numbers(models, "bic")[0], -2309.710703, 1e-3));
    assert!(close(numbers(models, "selected")[0], 1.0, 0.0));
    assert!(close(numbers(models, "selected")[1], 0.0, 0.0));
    assert_eq!(texts(table(&output, "breaks"), "breaks")[1], "33");
    assert!(close(
        cell(&output, "test", "break_index", 0),
        33.0,
        0.0
    ));
    assert!(close(cell(&output, "test", "crit_05", 0), 4.692284, 1e-5));
}

#[test]
fn bai_perron_recovers_synthetic_breaks() {
    let n = 210usize;
    let xs: Vec<f64> = (0..n)
        .map(|i| libm::sin(i as f64 * 0.7) + 0.5 * libm::sin(i as f64 * 1.9 + 1.0))
        .collect();
    let ys: Vec<f64> = (0..n)
        .map(|i| {
            let level = if i < 70 {
                0.0
            } else if i < 140 {
                2.0
            } else {
                -1.0
            };
            level
                + 0.5 * xs[i]
                + 0.04 * libm::sin(i as f64 * 2.3 + 0.5)
                + 0.03 * libm::cos(i as f64 * 0.9)
        })
        .collect();
    let data = dataset(
        DatasetBuilder::new()
            .numeric("y", &ys)
            .numeric("x", &xs),
    );
    let request = MethodRequest::new(BAIPERRON, "ds-1")
        .with_role("response", &["y"])
        .with_role("variables", &["x"])
        .with_option("trim", 0.15);
    let output = run(&data, &request);
    let models = table(&output, "models");
    assert_eq!(texts(models, "breaks")[2], "71, 141");
    assert!(close(numbers(models, "selected")[2], 1.0, 0.0));
    assert_eq!(texts(table(&output, "breaks"), "breaks")[2], "71, 141");
}

#[test]
fn cusum_printed() {
    let output = run(&var_dataset(), &diag_request(CUSUM));
    let series = table(&output, "cusum");
    let values = numbers(series, "cusum");
    assert_eq!(values.len(), 199);
    assert!(close(values[0], 0.06897356, 1e-5));
    assert!(close(*values.last().unwrap(), -19.49076007, 1e-5));
    assert!(close(
        cell(&output, "test", "max_ratio", 0),
        0.70692133,
        1e-6
    ));
    assert!(close(cell(&output, "test", "crosses", 0), 0.0, 0.0));
}

#[test]
fn cusum_crosses_on_shift() {
    let n = 200usize;
    let xs: Vec<f64> = (0..n).map(|i| libm::sin(i as f64 * 0.31)).collect();
    let ys: Vec<f64> = (0..n)
        .map(|i| {
            (if i < 100 { 0.0 } else { 2.0 })
                + 0.5 * xs[i]
                + 0.05 * libm::sin(i as f64 * 1.7)
        })
        .collect();
    let data = dataset(
        DatasetBuilder::new()
            .numeric("y", &ys)
            .numeric("x", &xs),
    );
    let request = MethodRequest::new(CUSUM, "ds-1")
        .with_role("response", &["y"])
        .with_role("variables", &["x"]);
    let output = run(&data, &request);
    assert!(close(cell(&output, "test", "crosses", 0), 1.0, 0.0));
    assert!(cell(&output, "test", "first_crossing", 0).is_finite());
}

#[test]
fn cusumsq_printed() {
    let output = run(&var_dataset(), &diag_request(CUSUMSQ));
    assert!(close(
        cell(&output, "test", "statistic", 0),
        2.55016870,
        1e-5
    ));
    assert!(rel_close(
        cell(&output, "test", "p_value", 0),
        4.4903783e-6,
        0.02
    ));
    assert!(close(cell(&output, "test", "crit_01", 0), 1.6276, 0.0));
    assert!(close(cell(&output, "test", "crit_05", 0), 1.3581, 0.0));
    let series = numbers(table(&output, "cusumsq"), "cusumsq");
    assert!(close(series[0], 0.00002403, 1e-7));
    assert!(close(*series.last().unwrap(), 1.0, 1e-12));
}

#[test]
fn diag_short_samples_error() {
    let y: Vec<f64> = (0..8).map(|i| libm::sin(i as f64)).collect();
    let x: Vec<f64> = (0..8).map(|i| libm::cos(i as f64 * 0.7)).collect();
    let data = dataset(
        DatasetBuilder::new()
            .numeric("y", &y)
            .numeric("x", &x),
    );
    let bg = MethodRequest::new(BG, "ds-1")
        .with_role("response", &["y"])
        .with_role("variables", &["x"])
        .with_option("nlags", 4);
    assert!(try_run(&data, &bg).is_err());
    let chow = MethodRequest::new(CHOW, "ds-1")
        .with_role("response", &["y"])
        .with_role("variables", &["x"])
        .with_option("break_fraction", 0.01);
    assert!(try_run(&data, &chow).is_err());
    let qa = MethodRequest::new(QA, "ds-1")
        .with_role("response", &["y"])
        .with_role("variables", &["x"])
        .with_option("trim", 0.6);
    assert!(try_run(&data, &qa).is_err());
    let bp = MethodRequest::new(BAIPERRON, "ds-1")
        .with_role("response", &["y"])
        .with_role("variables", &["x"])
        .with_option("trim", 0.01);
    assert!(try_run(&data, &bp).is_err());
}


const MACRO_REALGDP: [f64; 203] = [
    2710.349, 2778.801, 2775.488, 2785.204, 2847.699, 2834.39, 2839.022, 2802.616, 2819.264,
    2872.005, 2918.419, 2977.83, 3031.241, 3064.709, 3093.047, 3100.563, 3141.087, 3180.447,
    3240.332, 3264.967, 3338.246, 3376.587, 3422.469, 3431.957, 3516.251, 3563.96, 3636.285,
    3724.014, 3815.423, 3828.124, 3853.301, 3884.52, 3918.74, 3919.556, 3950.826, 3980.97,
    4063.013, 4131.998, 4160.267, 4178.293, 4244.1, 4256.46, 4283.378, 4263.261, 4256.573,
    4264.289, 4302.259, 4256.637, 4374.016, 4398.829, 4433.943, 4446.264, 4525.769, 4633.101,
    4677.503, 4754.546, 4876.166, 4932.571, 4906.252, 4953.05, 4909.617, 4922.188, 4873.52,
    4854.34, 4795.295, 4831.942, 4913.328, 4977.511, 5090.663, 5128.947, 5154.072, 5191.499,
    5251.762, 5356.131, 5451.921, 5450.793, 5469.405, 5684.569, 5740.3, 5816.222, 5825.949,
    5831.418, 5873.335, 5889.495, 5908.467, 5787.373, 5776.617, 5883.46, 6005.717, 5957.795,
    6030.184, 5955.062, 5857.333, 5889.074, 5866.37, 5871.001, 5944.02, 6077.619, 6197.468,
    6325.574, 6448.264, 6559.594, 6623.343, 6677.264, 6740.275, 6797.344, 6903.523, 6955.918,
    7022.757, 7050.969, 7118.95, 7153.359, 7193.019, 7269.51, 7332.558, 7458.022, 7496.6, 7592.881,
    7632.082, 7733.991, 7806.603, 7865.016, 7927.393, 7944.697, 8027.693, 8059.598, 8059.476,
    7988.864, 7950.164, 8003.822, 8037.538, 8069.046, 8157.616, 8244.294, 8329.361, 8417.016,
    8432.485, 8486.435, 8531.108, 8643.769, 8727.919, 8847.303, 8904.289, 9003.18, 9025.267,
    9044.668, 9120.684, 9184.275, 9247.188, 9407.052, 9488.879, 9592.458, 9666.235, 9809.551,
    9932.672, 10008.874, 10103.425, 10194.277, 10328.787, 10507.575, 10601.179, 10684.049,
    10819.914, 11014.254, 11043.044, 11258.454, 11267.867, 11334.544, 11297.171, 11371.251,
    11340.075, 11380.128, 11477.868, 11538.77, 11596.43, 11598.824, 11645.819, 11738.706,
    11935.461, 12042.817, 12127.623, 12213.818, 12303.533, 12410.282, 12534.113, 12587.535,
    12683.153, 12748.699, 12915.938, 12962.462, 12965.916, 13060.679, 13099.901, 13203.977,
    13321.109, 13391.249, 13366.865, 13415.266, 13324.6, 13141.92, 12925.41, 12901.504, 12990.341,
];

const MACRO_REALCONS: [f64; 203] = [
    1707.4, 1733.7, 1751.8, 1753.7, 1770.5, 1792.9, 1785.8, 1788.2, 1787.7, 1814.3, 1823.1, 1859.6,
    1879.4, 1902.5, 1917.9, 1945.1, 1958.2, 1976.9, 2003.8, 2020.6, 2060.5, 2096.7, 2135.2, 2141.2,
    2188.8, 2213.0, 2251.0, 2314.3, 2348.5, 2354.5, 2381.5, 2391.4, 2405.3, 2438.1, 2450.6, 2465.7,
    2524.6, 2563.3, 2611.5, 2623.5, 2652.9, 2669.8, 2682.7, 2704.1, 2720.7, 2733.2, 2757.1, 2749.6,
    2802.2, 2827.9, 2850.4, 2897.8, 2936.5, 2992.6, 3038.8, 3110.1, 3167.0, 3165.4, 3176.7, 3167.4,
    3139.7, 3150.6, 3163.6, 3117.3, 3143.4, 3195.8, 3241.4, 3275.7, 3341.2, 3371.8, 3407.5, 3451.8,
    3491.3, 3510.6, 3544.1, 3597.5, 3618.5, 3695.9, 3711.4, 3741.3, 3760.2, 3758.0, 3794.9, 3805.0,
    3798.4, 3712.2, 3752.0, 3802.0, 3822.8, 3822.8, 3838.3, 3809.3, 3833.9, 3847.7, 3877.2, 3947.9,
    3986.6, 4065.7, 4137.6, 4203.2, 4239.2, 4299.9, 4333.0, 4390.1, 4464.6, 4505.2, 4590.8, 4600.9,
    4639.3, 4688.7, 4770.7, 4799.4, 4792.1, 4856.3, 4910.4, 4922.2, 5004.4, 5040.8, 5080.6, 5140.4,
    5159.3, 5182.4, 5236.1, 5261.7, 5303.3, 5320.8, 5341.0, 5299.5, 5284.4, 5324.7, 5345.0, 5342.6,
    5434.5, 5466.7, 5527.1, 5594.6, 5617.2, 5671.1, 5732.7, 5783.7, 5848.1, 5891.5, 5938.7, 5997.3,
    6004.3, 6053.5, 6107.6, 6150.6, 6206.9, 6277.1, 6314.6, 6366.1, 6430.2, 6456.2, 6566.0, 6641.1,
    6707.2, 6822.6, 6913.1, 7019.1, 7088.3, 7199.9, 7286.4, 7389.2, 7501.3, 7571.8, 7645.9, 7713.5,
    7744.3, 7773.5, 7807.7, 7930.0, 7957.3, 7997.8, 8052.0, 8080.6, 8122.3, 8197.8, 8312.1, 8358.0,
    8437.6, 8483.2, 8555.8, 8654.2, 8719.0, 8802.9, 8865.6, 8888.5, 8986.6, 9035.0, 9090.7, 9181.6,
    9265.1, 9291.5, 9335.6, 9363.6, 9349.6, 9351.0, 9267.7, 9195.3, 9209.2, 9189.0, 9256.0,
];

const MACRO_REALINV: [f64; 203] = [
    286.898, 310.859, 289.226, 299.356, 331.722, 298.152, 296.375, 259.764, 266.405, 286.246,
    310.227, 315.463, 334.271, 331.039, 336.962, 325.65, 343.721, 348.73, 360.102, 364.534,
    379.523, 377.778, 386.754, 389.91, 429.145, 429.119, 444.444, 446.493, 484.244, 475.408,
    470.697, 472.957, 460.007, 440.393, 453.033, 462.834, 472.907, 492.026, 476.053, 480.998,
    512.686, 508.601, 520.36, 492.334, 476.925, 478.419, 486.594, 458.406, 517.935, 533.986,
    541.01, 524.085, 561.147, 595.495, 603.97, 607.104, 645.654, 675.837, 649.412, 674.253, 631.23,
    628.102, 592.672, 598.306, 493.212, 476.085, 516.402, 530.596, 585.541, 610.513, 611.646,
    615.898, 646.198, 696.141, 734.078, 713.356, 727.504, 777.454, 801.452, 819.689, 819.556,
    817.66, 801.742, 786.817, 781.114, 710.64, 656.477, 723.22, 795.091, 757.24, 804.242, 773.053,
    692.514, 691.9, 683.825, 622.93, 645.11, 707.372, 754.937, 834.427, 921.763, 952.841, 974.989,
    958.993, 927.375, 943.383, 932.959, 969.434, 967.442, 945.972, 916.315, 917.736, 945.776,
    947.1, 948.055, 1021.98, 964.398, 987.858, 994.204, 1007.371, 1045.975, 1033.753, 1021.604,
    1011.119, 1021.07, 1021.36, 997.319, 934.248, 896.21, 891.704, 913.904, 948.891, 927.796,
    988.912, 999.135, 1030.758, 1054.979, 1063.263, 1062.514, 1118.583, 1166.845, 1234.855,
    1212.655, 1269.19, 1282.09, 1247.61, 1235.601, 1270.392, 1287.128, 1353.795, 1422.059,
    1418.193, 1451.304, 1543.976, 1571.426, 1596.523, 1672.732, 1652.716, 1700.071, 1754.743,
    1809.993, 1803.674, 1848.949, 1914.567, 1887.836, 2018.529, 1986.956, 1987.845, 1882.691,
    1876.65, 1837.074, 1731.189, 1789.327, 1810.779, 1814.531, 1813.219, 1813.141, 1823.698,
    1889.883, 1959.783, 1970.015, 2055.58, 2082.231, 2125.152, 2170.299, 2131.468, 2154.949,
    2232.193, 2264.721, 2261.247, 2229.636, 2165.966, 2132.609, 2162.214, 2166.491, 2123.426,
    2082.886, 2026.518, 1990.693, 1857.661, 1558.494, 1456.678, 1486.398,
];

const WPI: [f64; 124] = [
    30.70000076,
    30.79999924,
    30.70000076,
    30.70000076,
    30.79999924,
    30.5,
    30.5,
    30.60000038,
    30.70000076,
    30.60000038,
    30.70000076,
    30.70000076,
    30.60000038,
    30.5,
    30.60000038,
    30.70000076,
    30.70000076,
    30.60000038,
    30.70000076,
    30.70000076,
    30.89999962,
    31.20000076,
    31.39999962,
    31.60000038,
    32.09999847,
    32.20000076,
    32.59999847,
    32.40000153,
    32.29999924,
    32.29999924,
    32.40000153,
    32.5,
    32.90000153,
    33.09999847,
    33.29999924,
    33.40000153,
    33.90000153,
    34.40000153,
    34.70000076,
    35.0,
    35.5,
    35.70000076,
    35.90000153,
    35.90000153,
    36.5,
    36.90000153,
    37.20000076,
    37.20000076,
    37.90000153,
    38.29999924,
    38.79999924,
    39.20000076,
    41.09999847,
    43.09999847,
    44.90000153,
    45.29999924,
    48.29999924,
    50.0,
    53.59999847,
    55.40000153,
    55.40000153,
    56.0,
    57.20000076,
    57.79999924,
    58.09999847,
    59.0,
    59.70000076,
    60.20000076,
    61.59999847,
    63.0,
    63.09999847,
    63.90000153,
    65.40000153,
    67.40000153,
    68.40000153,
    70.0,
    72.5,
    75.09999847,
    77.40000153,
    80.19999695,
    83.90000153,
    85.59999847,
    88.40000153,
    90.40000153,
    93.09999847,
    95.19999695,
    95.90000153,
    95.80000305,
    96.59999847,
    96.69999695,
    97.09999847,
    97.19999695,
    97.30000305,
    97.59999847,
    98.59999847,
    99.09999847,
    100.19999695,
    100.80000305,
    100.59999847,
    100.30000305,
    100.09999847,
    100.19999695,
    99.5,
    100.09999847,
    98.59999847,
    96.80000305,
    96.30000305,
    96.69999695,
    97.80000305,
    99.40000153,
    100.5,
    101.0,
    101.59999847,
    103.19999695,
    104.69999695,
    105.19999695,
    107.5,
    109.40000153,
    109.0,
    109.40000153,
    111.0,
    110.80000305,
    112.80000305,
    116.19999695,
];

const AIRLINE: [f64; 144] = [
    112.0, 118.0, 132.0, 129.0, 121.0, 135.0, 148.0, 148.0, 136.0, 119.0, 104.0, 118.0, 115.0,
    126.0, 141.0, 135.0, 125.0, 149.0, 170.0, 170.0, 158.0, 133.0, 114.0, 140.0, 145.0, 150.0,
    178.0, 163.0, 172.0, 178.0, 199.0, 199.0, 184.0, 162.0, 146.0, 166.0, 171.0, 180.0, 193.0,
    181.0, 183.0, 218.0, 230.0, 242.0, 209.0, 191.0, 172.0, 194.0, 196.0, 196.0, 236.0, 235.0,
    229.0, 243.0, 264.0, 272.0, 237.0, 211.0, 180.0, 201.0, 204.0, 188.0, 235.0, 227.0, 234.0,
    264.0, 302.0, 293.0, 259.0, 229.0, 203.0, 229.0, 242.0, 233.0, 267.0, 269.0, 270.0, 315.0,
    364.0, 347.0, 312.0, 274.0, 237.0, 278.0, 284.0, 277.0, 317.0, 313.0, 318.0, 374.0, 413.0,
    405.0, 355.0, 306.0, 271.0, 306.0, 315.0, 301.0, 356.0, 348.0, 355.0, 422.0, 465.0, 467.0,
    404.0, 347.0, 305.0, 336.0, 340.0, 318.0, 362.0, 348.0, 363.0, 435.0, 491.0, 505.0, 404.0,
    359.0, 310.0, 337.0, 360.0, 342.0, 406.0, 396.0, 420.0, 472.0, 548.0, 559.0, 463.0, 407.0,
    362.0, 405.0, 417.0, 391.0, 419.0, 461.0, 472.0, 535.0, 622.0, 606.0, 508.0, 461.0, 390.0,
    432.0,
];

const DANE_LRM: [f64; 55] = [
    11.63255023,
    11.60415248,
    11.58152067,
    11.60184741,
    11.5863049,
    11.60449857,
    11.65330707,
    11.76424639,
    11.75293375,
    11.76547979,
    11.78058298,
    11.77017822,
    11.74589213,
    11.76865141,
    11.74982457,
    11.74869654,
    11.70491581,
    11.70344416,
    11.70300114,
    11.70367301,
    11.67890305,
    11.7077816,
    11.67615506,
    11.68592074,
    11.64160637,
    11.63517976,
    11.60926098,
    11.65761265,
    11.62781841,
    11.62885232,
    11.60377761,
    11.62906485,
    11.60202333,
    11.60377532,
    11.59462235,
    11.60382017,
    11.61712564,
    11.68809589,
    11.72651492,
    11.78125043,
    11.79762019,
    11.84191204,
    11.84029539,
    11.92357753,
    11.90296222,
    11.92678366,
    11.9709981,
    12.02590261,
    12.05115078,
    12.07546038,
    12.05618931,
    12.07162795,
    12.02795222,
    12.03978834,
    12.0152941,
];

const DANE_LRY: [f64; 55] = [
    5.903658491,
    5.873820002,
    5.837817615,
    5.812254744,
    5.803945406,
    5.786761176,
    5.833412391,
    5.929848684,
    5.93765414,
    5.935332459,
    5.931754616,
    5.940524348,
    5.928043535,
    5.937180205,
    5.956553434,
    5.93960188,
    5.932407774,
    5.931237518,
    5.972135693,
    5.968729043,
    5.962472819,
    5.986486427,
    5.984788311,
    5.977043816,
    5.985101093,
    5.945198333,
    5.901625175,
    5.902439872,
    5.897421689,
    5.893865775,
    5.883451071,
    5.894687367,
    5.902336021,
    5.924388142,
    5.949906605,
    5.928667975,
    5.915890154,
    5.938669863,
    5.932185504,
    5.974308978,
    5.963915791,
    6.000993502,
    5.990537618,
    5.968702189,
    6.013799749,
    6.003318016,
    6.044517043,
    6.081291311,
    6.095570251,
    6.089658293,
    6.098991614,
    6.080705894,
    6.061174595,
    6.063729858,
    6.050830024,
];

const DANE_IBO: [f64; 55] = [
    0.1547356, 0.1779912, 0.1705647, 0.1522273, 0.1342276, 0.1334805, 0.1284132, 0.1288357,
    0.1413445, 0.1531187, 0.1605787, 0.1618325, 0.1665814, 0.1630213, 0.1692466, 0.1728896,
    0.1717371, 0.1757075, 0.1711933, 0.1820041, 0.1700434, 0.1689293, 0.178275, 0.1804463,
    0.1910667, 0.1967, 0.1923, 0.1829667, 0.1845333, 0.1928667, 0.2032333, 0.1923333, 0.2032667,
    0.2107667, 0.2088667, 0.1970667, 0.1611, 0.1383, 0.1417, 0.1338, 0.1341, 0.1417, 0.1448,
    0.1412, 0.1317, 0.1196, 0.107, 0.1037, 0.0977, 0.0984, 0.1115, 0.114267, 0.1193333, 0.1173333,
    0.1189667,
];

const DANE_IDE: [f64; 55] = [
    0.094, 0.0955, 0.0955, 0.0955, 0.0885, 0.079, 0.076, 0.074, 0.072, 0.078, 0.08, 0.103, 0.097,
    0.088, 0.095, 0.097, 0.099, 0.088, 0.081, 0.077, 0.075, 0.077, 0.086, 0.101, 0.109, 0.121,
    0.121, 0.107, 0.105, 0.109, 0.111, 0.109, 0.107, 0.111, 0.111, 0.11, 0.106, 0.087, 0.083,
    0.085, 0.085, 0.083, 0.085, 0.09164725, 0.09026459, 0.08763519, 0.08004259, 0.07558355,
    0.07237913, 0.06745833, 0.06794079, 0.0753957, 0.07665326, 0.07625867, 0.07516289,
];

const ZA_REAL_GNP: [f64; 62] = [
    4.76046307,
    4.788324729,
    4.813809051000001,
    4.86907173,
    4.878246106000001,
    4.833102254,
    4.8243057160000005,
    4.900076104,
    4.906755164,
    5.022563865,
    4.986342602,
    4.941642423,
    4.8504665419999995,
    4.997212274,
    5.111385197,
    5.108971195,
    5.18961795,
    5.247024072,
    5.245970886,
    5.251749731,
    5.316157285,
    5.212214667,
    5.131672289,
    4.971201225,
    4.952299717,
    5.038898758999999,
    5.132852927,
    5.262690189,
    5.314190716000001,
    5.26217192,
    5.344246298,
    5.425830687,
    5.574812092999999,
    5.69642212,
    5.820379622000001,
    5.889708637999999,
    5.872681011,
    5.744924417999999,
    5.736249665,
    5.779817161,
    5.78105211,
    5.872962502999999,
    5.9490788310000005,
    5.979138897,
    6.022963214,
    6.008813185,
    6.08221891,
    6.100543142,
    6.114787763,
    6.10322951,
    6.165207747999999,
    6.189700462999999,
    6.20899236,
    6.2724995770000005,
    6.311734809,
    6.364750757,
    6.42616478,
    6.489356895,
    6.515008943,
    6.560464735,
    6.585757776,
    6.579251212000001,
];

const ZA_GNP_DEFLATOR: [f64; 82] = [
    3.254242969,
    3.2347491739999996,
    3.214867803,
    3.17805383,
    3.1986731180000003,
    3.135494216,
    3.1223649239999998,
    3.095577609,
    3.1000922889999996,
    3.131136911,
    3.161246712,
    3.2068032439999996,
    3.1986731180000003,
    3.2347491739999996,
    3.246490992,
    3.258096538,
    3.277144733,
    3.303216973,
    3.342861805,
    3.335769576,
    3.370738174,
    3.39785848,
    3.3911470460000004,
    3.430756184,
    3.4372078189999997,
    3.446807893,
    3.481240089,
    3.5973122610000003,
    3.80666249,
    3.96271612,
    3.985273467,
    4.115779843,
    3.955082495,
    3.90197267,
    3.925925911,
    3.914021008,
    3.9318256330000003,
    3.935739532,
    3.912023005,
    3.919991175,
    3.9239515760000003,
    3.897924081,
    3.8022081389999998,
    3.693866996,
    3.671224519,
    3.742420221,
    3.7518542530000003,
    3.75419892,
    3.7954891889999995,
    3.78191432,
    3.765840495,
    3.78191432,
    3.854393893,
    3.9702919139999997,
    4.039536326,
    4.063885355,
    4.08933202,
    4.200204953,
    4.312140507,
    4.3770140930000005,
    4.370712875,
    4.384523515,
    4.449685283,
    4.471638793,
    4.480740108,
    4.49535532,
    4.509760001,
    4.543294782,
    4.579852378,
    4.6051701860000005,
    4.621043535,
    4.637637376,
    4.650143552,
    4.6615505189999995,
    4.674696249,
    4.689511334,
    4.708628893999999,
    4.73532087,
    4.767289035,
    4.806477043,
    4.8535915439999995,
    4.907494535,
];

const ZA_STOCK_PRICES: [f64; 100] = [
    1.5454325819999999,
    1.615419984,
    1.568615918,
    1.519513205,
    1.492904096,
    1.4011829740000001,
    1.1442228,
    1.217875709,
    1.4158531630000002,
    1.650579856,
    1.832581464,
    1.774952351,
    1.7281094419999998,
    1.5539252030000001,
    1.526056303,
    1.678963975,
    1.710187816,
    1.648658626,
    1.6714733030000002,
    1.6620303630000002,
    1.615419984,
    1.7137979280000002,
    1.5644405469999998,
    1.4793292269999998,
    1.510721939,
    1.442201993,
    1.492904096,
    1.6193882430000002,
    1.838961071,
    1.8164520819999999,
    2.059238834,
    2.1306098280000003,
    1.9754689509999999,
    1.9530276169999998,
    2.1961128480000003,
    2.265921109,
    2.059238834,
    2.051556338,
    2.273156282,
    2.235376343,
    2.223541886,
    2.2544447180000002,
    2.1412419430000003,
    2.0893918730000003,
    2.117459609,
    2.248128907,
    2.140066163,
    2.020222182,
    2.172476408,
    2.076938411,
    1.925707442,
    2.129421474,
    2.148267733,
    2.2027647580000003,
    2.411439498,
    2.532902848,
    2.7304637960000004,
    2.993229143,
    3.258865473,
    3.04594999,
    2.614471854,
    1.9358598130000002,
    2.192770227,
    2.286455711,
    2.360854001,
    2.738902665,
    2.735016649,
    2.441477092,
    2.489894191,
    2.3997118040000003,
    2.284421122,
    2.159868791,
    2.442347035,
    2.52332576,
    2.71866038,
    2.837908188,
    2.719319793,
    2.742773637,
    2.723267167,
    2.912350665,
    3.106378794,
    3.1986731180000003,
    3.208017082,
    3.3908102889999996,
    3.70105503,
    3.8420296339999997,
    3.7927889180000003,
    3.8338452239999996,
    4.049695811,
    4.0226695260000005,
    4.193737306,
    4.133244711000001,
    4.246636373,
    4.399006655,
    4.479266769,
    4.4457054110000005,
    4.521027418,
    4.592084946,
    4.583333491,
    4.428671642,
];

const ZA_REAL_GNP_QTR: [f64; 159] = [
    7.574046546,
    7.57317714,
    7.572137692,
    7.5879752620000005,
    7.6030092389999995,
    7.619338957999999,
    7.624913865,
    7.625972074,
    7.612026853,
    7.608513919,
    7.619217216,
    7.609736821,
    7.64895235,
    7.678893988,
    7.717463415,
    7.73645774,
    7.749721523,
    7.767782914,
    7.788308982999999,
    7.790875916,
    7.800935406,
    7.803043799999999,
    7.810091497999999,
    7.842072945,
    7.860306963999999,
    7.8683847579999995,
    7.862151487,
    7.8469610439999995,
    7.842783365,
    7.843791774,
    7.855082556,
    7.875000687999999,
    7.903106697999999,
    7.9190445060000005,
    7.932385485,
    7.938487648,
    7.935347642999999,
    7.943431672999999,
    7.942781482000001,
    7.95805334,
    7.965516752999999,
    7.963850387000001,
    7.973146129,
    7.961410647,
    7.935454997999999,
    7.942091057000001,
    7.964597902,
    7.987517347000001,
    8.005806077,
    8.029696649,
    8.028198202999999,
    8.032465371,
    8.054128313,
    8.05048684,
    8.053219665,
    8.041480496,
    8.048602323999999,
    8.066533731,
    8.083106671,
    8.103186306,
    8.120874427999999,
    8.132150812,
    8.141632748,
    8.146526533,
    8.157127075,
    8.169702797000001,
    8.189029344,
    8.196320487000001,
    8.21820963,
    8.229634045,
    8.243249382,
    8.246225322,
    8.27136017,
    8.28508533,
    8.304486486,
    8.326986468,
    8.351440805,
    8.355512029,
    8.362415749,
    8.371183352000001,
    8.380181005,
    8.380869561,
    8.390058212000001,
    8.397823447999999,
    8.41796075,
    8.434729422,
    8.442058354,
    8.446418305,
    8.461771175,
    8.464704024,
    8.470614241,
    8.46626341,
    8.464664819,
    8.466637309,
    8.475306255,
    8.464482261,
    8.491824715,
    8.497852357000001,
    8.504897103,
    8.50814498,
    8.526099017,
    8.548729067,
    8.558398664,
    8.574709175,
    8.599925325,
    8.611635358,
    8.607636091,
    8.616896616,
    8.610370189,
    8.612338267,
    8.60170767,
    8.596322251,
    8.582833543,
    8.590508149,
    8.60737954,
    8.622181478,
    8.644035336,
    8.651846629,
    8.656963829,
    8.664596128,
    8.677385526,
    8.696406422,
    8.713664336,
    8.712645988,
    8.717480723,
    8.753594547999999,
    8.763996862,
    8.778508906,
    8.780721086,
    8.783162795,
    8.792464873,
    8.794915377999999,
    8.79834841,
    8.777076072,
    8.774829064,
    8.790719847,
    8.811642862000001,
    8.803792328,
    8.815690419,
    8.80535145,
    8.788048535,
    8.794778715,
    8.789314013,
    8.789882582999999,
    8.80264999,
    8.825624207999999,
    8.845012672000001,
    8.865598516,
    8.884287327000001,
    8.901584056,
    8.911186752,
    8.918036033,
    8.926040175,
    8.935421567999999,
    8.949569717000001,
    8.957637981,
    8.966070473,
    8.969101967,
    8.979542602,
];

const STL_Y: [f64; 48] = [
    10.248357076505616,
    12.730867849414409,
    15.253971287972538,
    16.661514928204014,
    15.413050331560527,
    13.88293152152541,
    12.589606407753696,
    9.983717364576457,
    7.835135788110332,
    7.971280021792982,
    8.438164134671576,
    10.56713512321487,
    13.720981135783015,
    15.4433598776711,
    17.667668102665672,
    19.218856235379512,
    18.623711458754983,
    17.757123666297634,
    14.945987962239395,
    12.493848149332358,
    12.402697365538582,
    11.187111849756732,
    12.30363708342177,
    13.687625906893263,
    16.927808637737403,
    20.055461294854936,
    21.554630230211043,
    23.287849009172838,
    22.429807673962795,
    21.054153125103362,
    18.69914669388531,
    17.726139092254474,
    15.263124368708848,
    14.371144535522049,
    16.281145437129403,
    17.38957817501449,
    20.904431797502372,
    22.620164938060107,
    25.06603399447297,
    26.79843061793456,
    26.699360308919896,
    24.885684140595,
    22.542175858805884,
    20.24944815220536,
    18.1306119858941,
    18.140077895802644,
    19.2395535955979,
    22.12856111310946,
];
