//! Output of Stata and KFAS; `docs/literature/time-series.md` names the sources.

use std::f64::consts::PI;

use serde_json::Value;
use stat_linalg::Matrix;
use stat_ts::{
    Initial, PartialMethod, StateSpace, autocorrelation, ljung_box, partial_autocorrelation,
};

use crate::{assert_close, column, diagonal};

fn published() -> Value {
    serde_json::from_str(include_str!("../published.json")).unwrap()
}

/// Missing values become `NaN`.
fn numbers(value: &Value) -> Vec<f64> {
    (value.as_array().unwrap().iter())
        .map(|v| v.as_f64().unwrap_or(f64::NAN))
        .collect()
}

/// Compares with numbers in print: half of the last digit.
#[track_caller]
fn assert_printed(actual: &[f64], printed: &Value) {
    let printed: Vec<&str> = printed.as_str().unwrap().split(' ').collect();
    assert_eq!(actual.len(), printed.len());
    for (a, text) in actual.iter().zip(printed) {
        let decimals = text.split('.').nth(1).map_or(0, str::len) as f64;
        // Rounding of the last binary digits must not matter.
        let half = 0.5 * libm::pow(10.0, -decimals) + 1e-12;
        assert_close(*a, text.parse().unwrap(), half);
    }
}

#[test]
fn correlogram_of_stata() {
    let json = published();
    let gdp = numbers(&json["gdp"]);
    let expected = &json["correlogram"];
    let result = autocorrelation(&gdp, 40).unwrap();
    assert_printed(&result.values, &expected["acvar"]);
    let z = 1.959_963_984_540_054;
    let bounds: Vec<f64> = result.standard_errors.iter().map(|s| z * s).collect();
    assert_printed(&bounds, &expected["acvar_ub"]);
    let tests = ljung_box(&result.values, gdp.len(), 0).unwrap();
    // `svmat` stored the statistics in single precision before they were printed.
    let statistics: Vec<f64> = (tests.iter())
        .map(|t| f64::from(t.statistic as f32))
        .collect();
    assert_printed(&statistics, &expected["Q1"]);
    let regression = partial_autocorrelation(&gdp, 40, PartialMethod::Regression).unwrap();
    assert_printed(&regression, &expected["PACOLS"]);
    let recursion = partial_autocorrelation(&gdp, 40, PartialMethod::YuleWalker).unwrap();
    assert_printed(&recursion, &expected["PACYW"]);
}

fn sum(matrix: &Matrix) -> f64 {
    (0..matrix.columns())
        .map(|j| matrix.column(j).iter().sum::<f64>())
        .sum()
}

/// The files hold the sums of all entries of the covariance matrices.
fn compare_with_kfas(expected: &Value, model: &StateSpace, y: &[f64], initial: &Initial) {
    let filtered = model.filter(&column(y), initial).unwrap();
    let start = initial.diffuse.columns();
    assert_eq!(filtered.used_for_start, start);
    let likelihood = expected["llf"].as_f64().unwrap() - 0.5 * start as f64 * libm::log(2.0 * PI);
    assert_close(filtered.log_likelihood, likelihood, 1e-10);
    let smoothed = model.smooth(&filtered).unwrap();
    for j in 0..model.states() {
        let predicted = numbers(&expected[format!("a_{}", j + 1)]);
        let states = numbers(&expected[format!("alphahat_{}", j + 1)]);
        for t in 0..y.len() {
            assert_close(filtered.predicted_states[(t, j)], predicted[t], 1e-10);
            assert_close(smoothed.states[(t, j)], states[t], 1e-10);
        }
    }
    let (predicted, variances) = (numbers(&expected["sumP"]), numbers(&expected["sumV"]));
    for t in 0..y.len() {
        assert_close(sum(&filtered.predicted_covariances[t]), predicted[t], 1e-10);
        assert_close(sum(&smoothed.covariances[t]), variances[t], 1e-10);
    }
}

fn level(noise: f64, change: f64) -> StateSpace {
    StateSpace::new(
        Matrix::identity(1),
        diagonal(&[noise]),
        Matrix::identity(1),
        diagonal(&[change]),
    )
    .unwrap()
}

fn trend() -> StateSpace {
    StateSpace::new(
        Matrix::from_rows(1, 2, &[1.0, 0.0]).unwrap(),
        diagonal(&[1.993]),
        Matrix::from_rows(2, 2, &[1.0, 1.0, 0.0, 1.0]).unwrap(),
        diagonal(&[8.253, 2.334]),
    )
    .unwrap()
}

#[test]
fn unknown_starting_values_as_in_kfas() {
    let json = published();
    let mut y = [1.0; 10];
    y[0] = 10.2394;
    let model = level(1.993, 8.253);
    compare_with_kfas(&json["local_level"], &model, &y, &Initial::diffuse(1));

    (y[1], y[2]) = (4.2039, 6.123_123);
    let expected = &json["local_linear_trend"];
    compare_with_kfas(expected, &trend(), &y, &Initial::diffuse(2));
    y[1] = f64::NAN;
    let expected = &json["local_linear_trend_missing"];
    compare_with_kfas(expected, &trend(), &y, &Initial::diffuse(2));
}

/// Koopman (1997): the state after two observations of a local linear trend.
#[test]
fn trend_after_two_observations() {
    let (y1, y2) = (10.2394, 4.2039);
    let filtered = trend()
        .filter(&column(&[y1, y2]), &Initial::diffuse(2))
        .unwrap();
    let state = &filtered.predicted_states;
    assert_close(state[(2, 0)], 2.0 * y2 - y1, 1e-12);
    assert_close(state[(2, 1)], y2 - y1, 1e-12);
    let (noise, level, slope) = (1.993, 8.253, 2.334);
    let p = &filtered.predicted_covariances[2];
    assert_close(p[(0, 0)], 5.0 * noise + 2.0 * level + slope, 1e-12);
    assert_close(p[(0, 1)], 3.0 * noise + level + slope, 1e-12);
    assert_close(p[(1, 1)], 2.0 * noise + level + 2.0 * slope, 1e-12);
    assert_eq!(filtered.unknown, [2, 1, 0]);
}

/// Fulton starts the level with variance 1e6 and leaves out the first term.
#[test]
fn likelihood_of_the_nile() {
    let y = numbers(&published()["nile"]);
    let model = level(15_099.0, 1_469.1);
    let likelihood =
        |y: &[f64], initial: &Initial| model.filter(&column(y), initial).unwrap().log_likelihood;
    let initial = Initial::known(vec![0.0], diagonal(&[1e6]));
    let value = likelihood(&y, &initial) - likelihood(&y[..1], &initial);
    assert_close(value, -632.537_695_048, 5.1e-10);
    // Durbin and Koopman: -632.54, without the constant of the first observation.
    let value = likelihood(&y, &Initial::diffuse(1)) + 0.5 * libm::log(2.0 * PI);
    assert_close(value, -632.54, 0.01);
}

/// `arima wpi, arima(1,1,1)` of Stata, which keeps the data in single precision.
#[test]
fn likelihood_of_an_arma_model() {
    let prices: Vec<f64> = (numbers(&published()["prices"]).iter())
        .map(|&v| f64::from(v as f32))
        .collect();
    let difference = stat_ts::LagPolynomial::difference(1, 0, 0).unwrap();
    let y: Vec<f64> = (difference.apply(&prices).iter())
        .map(|d| d - 0.749_819_7)
        .collect();
    let model =
        StateSpace::arma(&[0.874_228_8], &[-0.412_045_8], 0.725_043_6 * 0.725_043_6).unwrap();
    let initial = Initial::stationary(&model).unwrap();
    let filtered = model.filter(&column(&y), &initial).unwrap();
    assert_close(filtered.log_likelihood, -135.351_31, 5e-6);
}
