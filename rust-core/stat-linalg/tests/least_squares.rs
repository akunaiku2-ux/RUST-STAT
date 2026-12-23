//! Least squares problems with known exact solutions, and NIST's Longley data.

use rayon::ThreadPoolBuilder;
use stat_linalg::{LinalgError, Matrix, least_squares};

fn largest_relative_error(actual: &[f64], expected: &[f64]) -> f64 {
    assert_eq!(actual.len(), expected.len());
    actual
        .iter()
        .zip(expected)
        .map(|(a, e)| ((a - e) / e).abs())
        .fold(0.0, f64::max)
}

/// Data and certified values: <https://www.itl.nist.gov/div898/strd/lls/data/Longley.shtml>.
/// The certified standard deviations are compared through the diagonal of `(X^T X)^-1`.
#[test]
fn longley_matches_the_certified_values() {
    #[rustfmt::skip]
    let data = [
        60323.0, 83.0, 234289.0, 2356.0, 1590.0, 107608.0, 1947.0,
        61122.0, 88.5, 259426.0, 2325.0, 1456.0, 108632.0, 1948.0,
        60171.0, 88.2, 258054.0, 3682.0, 1616.0, 109773.0, 1949.0,
        61187.0, 89.5, 284599.0, 3351.0, 1650.0, 110929.0, 1950.0,
        63221.0, 96.2, 328975.0, 2099.0, 3099.0, 112075.0, 1951.0,
        63639.0, 98.1, 346999.0, 1932.0, 3594.0, 113270.0, 1952.0,
        64989.0, 99.0, 365385.0, 1870.0, 3547.0, 115094.0, 1953.0,
        63761.0, 100.0, 363112.0, 3578.0, 3350.0, 116219.0, 1954.0,
        66019.0, 101.2, 397469.0, 2904.0, 3048.0, 117388.0, 1955.0,
        67857.0, 104.6, 419180.0, 2822.0, 2857.0, 118734.0, 1956.0,
        68169.0, 108.4, 442769.0, 2936.0, 2798.0, 120445.0, 1957.0,
        66513.0, 110.8, 444546.0, 4681.0, 2637.0, 121950.0, 1958.0,
        68655.0, 112.6, 482704.0, 3813.0, 2552.0, 123366.0, 1959.0,
        69564.0, 114.2, 502601.0, 3931.0, 2514.0, 125368.0, 1960.0,
        69331.0, 115.7, 518173.0, 4806.0, 2572.0, 127852.0, 1961.0,
        70551.0, 116.9, 554894.0, 4007.0, 2827.0, 130081.0, 1962.0,
    ];
    let coefficients = [
        -3482258.63459582,
        15.0618722713733,
        -0.358191792925910E-01,
        -2.02022980381683,
        -1.03322686717359,
        -0.511041056535807E-01,
        1829.15146461355,
    ];
    let deviations = [
        890420.383607373,
        84.9149257747669,
        0.334910077722432E-01,
        0.488399681651699,
        0.214274163161675,
        0.226073200069370,
        455.478499142212,
    ];
    let y: Vec<f64> = data.iter().step_by(7).copied().collect();
    let x = Matrix::from_fn(16, 7, |i, j| if j == 0 { 1.0 } else { data[7 * i + j] });

    let fit = least_squares(&x, &y).unwrap();
    assert_eq!(fit.rank, 7);
    // The certified values have 15 digits.
    assert!(largest_relative_error(&fit.coefficients, &coefficients) < 1e-13);

    let sum_of_squares: f64 = fit.residuals.iter().map(|r| r * r).sum();
    assert!((sum_of_squares / 836424.055505915 - 1.0).abs() < 1e-12);
    let variance = sum_of_squares / 9.0;
    let actual: Vec<f64> = (0..7)
        .map(|j| (variance * fit.inverse_cross_product[(j, j)]).sqrt())
        .collect();
    assert!(largest_relative_error(&actual, &deviations) < 1e-10);
}

/// Alternating binomial coefficients are orthogonal to every polynomial of lower degree, so the
/// exact solution is known although the design is badly conditioned. All values are integers below
/// 2^53, hence the data contain no rounding error.
#[test]
fn refinement_recovers_an_exact_polynomial_fit() {
    let degree = 9;
    let truth = [7.0, -3.0, 5.0, 2.0, -4.0, 1.0, 3.0, -2.0, 1.0, 1.0];
    let binomial = [
        1.0, 13.0, 78.0, 286.0, 715.0, 1287.0, 1716.0, 1716.0, 1287.0, 715.0, 286.0, 78.0, 13.0,
        1.0,
    ];
    let x = Matrix::from_fn(14, degree + 1, |i, j| (i as f64).powi(j as i32));
    let fitted = x.multiply_vector(&truth).unwrap();
    let residuals: Vec<f64> = (0..14)
        .map(|i| {
            if i % 2 == 0 {
                binomial[i]
            } else {
                -binomial[i]
            }
        })
        .collect();
    let y: Vec<f64> = fitted.iter().zip(&residuals).map(|(f, r)| f + r).collect();

    let fit = least_squares(&x, &y).unwrap();
    assert_eq!(fit.rank, degree + 1);
    assert!(largest_relative_error(&fit.coefficients, &truth) < 1e-14);
    assert!(largest_relative_error(&fit.residuals, &residuals) < 1e-12);
}

#[test]
fn dependent_columns_are_dropped_and_named() {
    // Intercept and a full set of group indicators: one of the three columns is redundant.
    let x = Matrix::from_fn(6, 3, |i, j| match j {
        0 => 1.0,
        1 => f64::from(u8::from(i < 3)),
        _ => f64::from(u8::from(i >= 3)),
    });
    let y = [1.0, 2.0, 3.0, 11.0, 12.0, 13.0];
    let fit = least_squares(&x, &y).unwrap();
    assert_eq!((fit.rank, fit.dropped.len()), (2, 1));
    assert_eq!(fit.coefficients[fit.dropped[0]], 0.0);
    for (residual, expected) in fit.residuals.iter().zip([-1.0, 0.0, 1.0, -1.0, 0.0, 1.0]) {
        assert!((residual - expected).abs() < 1e-13);
    }
}

#[test]
fn more_columns_than_rows_still_fit() {
    let x = Matrix::from_rows(2, 3, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.5]).unwrap();
    let fit = least_squares(&x, &[1.0, 2.0]).unwrap();
    assert_eq!(fit.rank, 2);
    assert!(fit.residuals.iter().all(|r| r.abs() < 1e-13));
}

#[test]
fn units_of_measurement_do_not_change_the_fit() {
    let base = Matrix::from_fn(8, 2, |i, j| if j == 0 { 1.0 } else { (i * i) as f64 });
    let scaled = Matrix::from_fn(8, 2, |i, j| base[(i, j)] * if j == 0 { 1e-9 } else { 3e12 });
    let y: Vec<f64> = (0..8).map(|i| (i as f64).sqrt()).collect();
    let (a, b) = (
        least_squares(&base, &y).unwrap(),
        least_squares(&scaled, &y).unwrap(),
    );
    assert_eq!((a.rank, b.rank), (2, 2));
    for (left, right) in a.residuals.iter().zip(&b.residuals) {
        assert!((left - right).abs() < 1e-13);
    }
}

#[test]
fn invalid_input_is_reported() {
    let mut x = Matrix::identity(3);
    assert!(matches!(
        least_squares(&x, &[1.0]),
        Err(LinalgError::Shape(_))
    ));
    x[(1, 2)] = f64::NAN;
    let error = LinalgError::NonFinite { row: 1, column: 2 };
    assert_eq!(least_squares(&x, &[1.0; 3]).unwrap_err(), error);
    let response = least_squares(&Matrix::identity(3), &[0.0, f64::INFINITY, 0.0]);
    let error = LinalgError::NonFinite { row: 1, column: 3 };
    assert_eq!(response.unwrap_err(), error);
}

/// The block algorithm must find a dependent column although it only sees a small triangle.
#[test]
fn many_rows_with_a_dependent_column_lose_one_rank() {
    let (n, p) = (200_000, 6);
    let value = |i: usize, j: usize| ((i * (2 * j + 3) + j) % (101 + 2 * j)) as f64 / 7.0;
    let x = Matrix::from_fn(n, p, |i, j| match j {
        5 => value(i, 0) - 0.3 * value(i, 1) + 1.7 * value(i, 4),
        _ => value(i, j),
    });
    let y: Vec<f64> = (0..n).map(|i| value(i, 2)).collect();
    let fit = least_squares(&x, &y).unwrap();
    assert_eq!((fit.rank, fit.dropped.len()), (5, 1));
    assert!(fit.residuals.iter().all(|r| r.abs() < 1e-11));
}

/// The block algorithm must agree with the known solution and must not depend on the threads.
#[test]
fn many_rows_give_the_same_bits_for_any_number_of_threads() {
    let (n, p) = (60_000, 20);
    let x = Matrix::from_fn(n, p, |i, j| ((i * (2 * j + 3) + j) % (101 + 2 * j)) as f64);
    let truth: Vec<f64> = (0..p).map(|j| 1.0 + j as f64).collect();
    let y = x.multiply_vector(&truth).unwrap();
    let fits: Vec<_> = [1, 2, 8]
        .into_iter()
        .map(|threads| {
            let pool = ThreadPoolBuilder::new().num_threads(threads).build();
            pool.unwrap().install(|| least_squares(&x, &y).unwrap())
        })
        .collect();
    assert_eq!(fits[0].rank, p);
    assert!(largest_relative_error(&fits[0].coefficients, &truth) < 1e-12);
    for fit in &fits[1..] {
        assert_eq!(fit.coefficients, fits[0].coefficients);
        assert_eq!(fit.residuals, fits[0].residuals);
        assert_eq!(fit.inverse_cross_product, fits[0].inverse_cross_product);
    }
}
