//! Closed forms.

use stat_linalg::{Matrix, least_squares};
use stat_ts::{Initial, LagPolynomial, StateSpace, Varying, cross_correlation, ljung_box};

use crate::{assert_close, column, diagonal};

#[test]
fn seasonal_differences() {
    let polynomial = LagPolynomial::difference(1, 1, 4).unwrap();
    assert_eq!(polynomial.coefficients(), [1.0, -1.0, 0.0, 0.0, -1.0, 1.0]);
    assert_eq!(
        LagPolynomial::difference(2, 0, 0).unwrap().coefficients(),
        [1.0, -2.0, 1.0]
    );
    // A trend with a fixed seasonal pattern disappears.
    let y: Vec<f64> = (0..12)
        .map(|t| 3.0 * f64::from(t) + f64::from(t % 4))
        .collect();
    assert!(polynomial.apply(&y).iter().all(|d| *d == 0.0));
    assert!(polynomial.apply(&y[..5]).is_empty());
}

#[test]
fn moving_average_weights_of_an_arma_process() {
    let ar = LagPolynomial::autoregressive(&[0.5]).unwrap();
    let ma = LagPolynomial::moving_average(&[0.4]).unwrap();
    let weights = ma.divide(&ar, 5);
    for (j, weight) in weights.iter().enumerate() {
        let expected = if j == 0 {
            1.0
        } else {
            0.9 * libm::pow(0.5, j as f64 - 1.0)
        };
        assert_close(*weight, expected, 1e-15);
    }
}

#[test]
fn roots_decide_about_stability() {
    let roots = LagPolynomial::autoregressive(&[1.1, -0.3, 0.0])
        .unwrap()
        .inverse_roots()
        .unwrap();
    // 1 - 1.1 L + 0.3 L^2 = (1 - 0.6 L)(1 - 0.5 L)
    assert_eq!(roots.len(), 2);
    assert_close(roots[0].re, 0.6, 1e-14);
    assert_close(roots[1].re, 0.5, 1e-14);
    let stable = |phi: &[f64]| {
        LagPolynomial::autoregressive(phi)
            .unwrap()
            .is_stable()
            .unwrap()
    };
    assert!(stable(&[]) && stable(&[0.99]) && stable(&[0.5, -0.9]));
    assert!(!stable(&[1.0]) && !stable(&[0.5, 0.6]) && !stable(&[-1.2]));
}

/// Variance and first autocovariance of an ARMA(1,1) process.
#[test]
fn stationary_moments_of_an_arma_process() {
    let (phi, theta, variance) = (0.8, -0.3, 2.0);
    let mut model = StateSpace::arma(&[phi], &[theta], variance).unwrap();
    model.state_intercept = Varying::Constant(vec![1.0, 0.0]);
    let initial = Initial::stationary(&model).unwrap();
    let gamma0 = variance * (1.0 + 2.0 * phi * theta + theta * theta) / (1.0 - phi * phi);
    assert_close(initial.covariance[(0, 0)], gamma0, 1e-13);
    assert_close(initial.mean[0], 5.0, 1e-13);
    // The next value is phi y + (theta e): the second state is theta e.
    assert_close(initial.covariance[(1, 1)], variance * theta * theta, 1e-14);

    // Nearly nonstationary.
    let model = StateSpace::arma(&[0.999_999], &[], 1.0).unwrap();
    let exact = 1.0 / (1.0 - 0.999_999_f64 * 0.999_999);
    let covariance = Initial::stationary(&model).unwrap().covariance;
    assert_close(covariance[(0, 0)] / exact, 1.0, 1e-9);
}

/// Fixed coefficients with unknown starting values are recursive least squares. The years are nearly
/// collinear with the constant.
#[test]
fn regression_on_calendar_years() {
    let n = 21;
    let y: Vec<f64> = (0..n).map(|t| f64::from((t * t * 7) % 13)).collect();
    let row = |t: usize| [1.0, 2000.0 + t as f64];
    let designs = (0..n as usize)
        .map(|t| Matrix::from_rows(1, 2, &row(t)).unwrap())
        .collect();
    let model = StateSpace {
        design: Varying::ByTime(designs),
        ..StateSpace::new(
            Matrix::zeros(1, 2),
            Matrix::identity(1),
            Matrix::identity(2),
            Matrix::zeros(2, 2),
        )
        .unwrap()
    };
    let filtered = model.filter(&column(&y), &Initial::diffuse(2)).unwrap();
    let x = Matrix::from_fn(n as usize, 2, |t, j| row(t)[j]);
    let fit = least_squares(&x, &y).unwrap();
    let last = n as usize;
    for j in 0..2 {
        let state = filtered.predicted_states[(last, j)];
        assert_close(state / fit.coefficients[j], 1.0, 1e-9);
        let variance = filtered.predicted_covariances[last][(j, j)];
        assert_close(variance / fit.inverse_cross_product[(j, j)], 1.0, 1e-9);
    }
}

#[test]
fn two_exact_series_that_add_up() {
    // The third series is the sum of the first two and carries no information.
    let design = Matrix::from_rows(3, 2, &[1.0, 0.0, 0.0, 1.0, 1.0, 1.0]).unwrap();
    let model = StateSpace::new(
        design,
        Matrix::zeros(3, 3),
        diagonal(&[0.5, 0.2]),
        diagonal(&[1.0, 2.0]),
    )
    .unwrap();
    let initial = Initial::stationary(&model).unwrap();
    let y = Matrix::from_rows(2, 3, &[0.1, 0.2, 0.3, -1.0, 0.7, -0.3]).unwrap();
    let filtered = model.filter(&y, &initial).unwrap();
    assert_eq!((filtered.observations, filtered.redundant), (4, 2));
    assert_close(filtered.filtered_states[(1, 0)], -1.0, 1e-14);
    let y = Matrix::from_rows(1, 3, &[0.1, 0.2, 0.4]).unwrap();
    let error = model.filter(&y, &initial).unwrap_err();
    assert_eq!(
        error,
        stat_ts::TimeSeriesError::Contradiction { time: 0, series: 2 }
    );
}

#[test]
fn starting_values_that_stay_unknown_are_counted() {
    // The second state is never observed.
    let model = StateSpace::new(
        Matrix::from_rows(1, 2, &[1.0, 0.0]).unwrap(),
        Matrix::identity(1),
        Matrix::identity(2),
        Matrix::identity(2),
    )
    .unwrap();
    let filtered = model
        .filter(&column(&[1.0, 2.0, 4.0]), &Initial::diffuse(2))
        .unwrap();
    assert_eq!(filtered.undetermined, 1);
    assert_eq!(filtered.unknown, [2, 1, 1, 1]);
}

#[test]
fn a_shifted_series_has_its_peak_at_the_shift() {
    let x = [0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
    let y = [0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0];
    let r = cross_correlation(&x, &y, 3).unwrap();
    let largest = r.iter().fold(0.0_f64, |max, v| max.max(*v));
    assert_eq!(r.iter().position(|v| *v == largest), Some(3 + 2));
}

#[test]
fn portmanteau_test_needs_free_lags() {
    let tests = ljung_box(&[0.3, 0.1], 50, 1).unwrap();
    assert_eq!(tests[0].p_value, None);
    assert_eq!(tests[1].degrees_of_freedom, 1);
    let expected = 50.0 * 52.0 * (0.09 / 49.0 + 0.01 / 48.0);
    assert_close(tests[1].statistic, expected, 1e-13);
}

/// An integrated process that is observed without error: the likelihood is that of the differences.
#[test]
fn starting_values_without_observation_errors() {
    let y = [3.0, 5.5, 4.0, 7.0, 12.5, 11.0, 14.0];
    let model = StateSpace::new(
        Matrix::from_rows(1, 2, &[1.0, 0.0]).unwrap(),
        Matrix::zeros(1, 1),
        Matrix::from_rows(2, 2, &[1.0, 1.0, 0.0, 1.0]).unwrap(),
        diagonal(&[0.0, 2.0]),
    )
    .unwrap();
    let filtered = model.filter(&column(&y), &Initial::diffuse(2)).unwrap();
    let changes = LagPolynomial::difference(2, 0, 0).unwrap().apply(&y);
    let squares: f64 = changes.iter().map(|d| d * d).sum();
    let two_pi = 2.0 * std::f64::consts::PI;
    let expected = -0.5 * (7.0 * libm::log(two_pi) + 5.0 * libm::log(2.0) + squares / 2.0);
    assert_close(filtered.log_likelihood, expected, 1e-12);
    assert_eq!((filtered.used_for_start, filtered.undetermined), (2, 0));
    let smoothed = model.smooth(&filtered).unwrap();
    for t in 0..y.len() {
        assert_close(smoothed.states[(t, 0)], y[t], 1e-12);
        assert_close(smoothed.covariances[t][(0, 0)], 0.0, 1e-12);
        if t + 1 < y.len() {
            assert_close(smoothed.states[(t, 1)], y[t + 1] - y[t], 1e-12);
        }
    }
}

/// An exact observation after noisy ones fixes a combination that was already estimated.
#[test]
fn an_exact_observation_after_noisy_ones() {
    let one = Matrix::identity(1);
    let model = StateSpace {
        observation_covariance: Varying::ByTime(vec![
            one.clone(),
            one.clone(),
            Matrix::zeros(1, 1),
            one.clone(),
        ]),
        ..StateSpace::new(one.clone(), one.clone(), one, Matrix::zeros(1, 1)).unwrap()
    };
    let filtered = model
        .filter(&column(&[1.0, 2.0, 4.0, 3.0]), &Initial::diffuse(1))
        .unwrap();
    // A constant level: known exactly from the third value, errors -3, -2 and -1.
    assert_close(filtered.filtered_states[(1, 0)], 1.5, 1e-14);
    assert_close(filtered.filtered_covariances[1][(0, 0)], 0.5, 1e-14);
    assert_close(filtered.filtered_states[(2, 0)], 4.0, 1e-14);
    let two_pi = 2.0 * std::f64::consts::PI;
    assert_close(
        filtered.log_likelihood,
        -0.5 * (4.0 * libm::log(two_pi) + 14.0),
        1e-13,
    );
    let smoothed = model.smooth(&filtered).unwrap();
    assert_close(smoothed.states[(0, 0)], 4.0, 1e-14);
    assert_close(smoothed.covariances[0][(0, 0)], 0.0, 1e-14);
}

/// The first observation says almost nothing about the second starting value. Its variance is that of
/// the regression although the first step alone would be nearly singular.
#[test]
fn a_nearly_singular_start() {
    let rows = [[1.0, 1e-7], [1.0, 0.0], [1.0, 1.0], [1.0, 2.0]];
    let y = [0.3, 0.1, 1.4, 1.9];
    let designs = rows
        .iter()
        .map(|r| Matrix::from_rows(1, 2, r).unwrap())
        .collect();
    let model = StateSpace {
        design: Varying::ByTime(designs),
        ..StateSpace::new(
            Matrix::zeros(1, 2),
            Matrix::identity(1),
            Matrix::identity(2),
            Matrix::zeros(2, 2),
        )
        .unwrap()
    };
    let filtered = model.filter(&column(&y), &Initial::diffuse(2)).unwrap();
    let smoothed = model.smooth(&filtered).unwrap();
    let fit = least_squares(&Matrix::from_fn(4, 2, |t, j| rows[t][j]), &y).unwrap();
    for t in 0..4 {
        for j in 0..2 {
            assert_close(smoothed.states[(t, j)], fit.coefficients[j], 1e-13);
            let variance = smoothed.covariances[t][(j, j)];
            assert_close(variance, fit.inverse_cross_product[(j, j)], 1e-13);
        }
    }
}
