//! Cases whose results follow by hand.

use stat_linalg::Matrix;
use stat_model::{ClusterCorrection, HcCorrection, LinearModel, PolynomialFit, wald};

use crate::{assert_close, standard_errors};

fn two_groups(first: usize, second: usize) -> (Matrix, Vec<f64>) {
    let n = first + second;
    let x = Matrix::from_fn(n, 2, |i, j| f64::from(u8::from(j == 0 || i < first)));
    let y = (0..n).map(|i| ((i * i * 7 + 3 * i) % 11) as f64).collect();
    (x, y)
}

fn mean_and_variance(values: &[f64]) -> (f64, f64) {
    let n = values.len() as f64;
    let mean = values.iter().sum::<f64>() / n;
    let sum: f64 = values.iter().map(|v| (v - mean) * (v - mean)).sum();
    (mean, sum / (n - 1.0))
}

/// For two groups, HC2 is the variance of Welch's test, and the degrees of freedom are Welch's
/// formula for equal variances.
#[test]
fn two_groups_give_the_welch_test() {
    for (first, second) in [(3, 27), (8, 8), (2, 5)] {
        let (x, y) = two_groups(first, second);
        let model = LinearModel::ordinary(&x, &y).unwrap();
        let sandwich = model.sandwich().unwrap();
        let ((mean1, var1), (mean2, var2)) = (
            mean_and_variance(&y[..first]),
            mean_and_variance(&y[first..]),
        );
        assert_close(&model.coefficients()[1..], &[mean1 - mean2], 1e-13);
        let (n1, n2) = (first as f64, second as f64);
        let robust = sandwich.heteroskedastic(HcCorrection::Hc2).unwrap();
        assert_close(&[robust.matrix[(1, 1)]], &[var1 / n1 + var2 / n2], 1e-13);

        let sum = 1.0 / n1 + 1.0 / n2;
        let parts = 1.0 / (n1 * n1 * (n1 - 1.0)) + 1.0 / (n2 * n2 * (n2 - 1.0));
        let df = sandwich.satterthwaite(&[0.0, 1.0], None).unwrap();
        assert_close(&[df], &[sum * sum / parts], 1e-12);
    }
}

/// With a constant only and clusters of equal size, CR2 and CR3 are the variance of the mean of the
/// cluster means, with one degree of freedom less than there are clusters.
#[test]
fn equal_clusters_reduce_to_their_means() {
    let y: Vec<f64> = (0..20).map(|i| ((i * i * 5 + i) % 13) as f64).collect();
    let labels: Vec<usize> = (0..20).map(|i| i % 5).collect();
    let means: Vec<f64> = (0..5)
        .map(|g| (0..4).map(|i| y[g + 5 * i]).sum::<f64>() / 4.0)
        .collect();
    let (_, variance) = mean_and_variance(&means);
    let model = LinearModel::ordinary(&Matrix::from_fn(20, 1, |_, _| 1.0), &y).unwrap();
    let sandwich = model.sandwich().unwrap();
    for kind in [ClusterCorrection::Cr2, ClusterCorrection::Cr3] {
        let robust = sandwich.clustered(&[&labels], kind).unwrap();
        assert_close(&[robust.matrix[(0, 0)]], &[variance / 5.0], 1e-13);
    }
    let df = sandwich.satterthwaite(&[1.0], Some(&labels)).unwrap();
    assert_close(&[df], &[4.0], 1e-13);
}

/// Generalised least squares for a random walk is ordinary least squares on the differences.
#[test]
fn random_walk_errors_are_differenced() {
    let n = 12;
    let covariance = Matrix::from_fn(n, n, |i, j| (i.min(j) + 1) as f64);
    let y: Vec<f64> = (0..n).map(|i| ((i * i * 3) % 7) as f64).collect();
    let x = Matrix::from_fn(n, 2, |i, j| if j == 0 { 1.0 } else { ((i * i) % 5) as f64 });
    let differences = |v: &[f64]| -> Vec<f64> {
        (0..n)
            .map(|i| if i == 0 { v[0] } else { v[i] - v[i - 1] })
            .collect()
    };
    let columns = [differences(x.column(0)), differences(x.column(1))].concat();
    let whitened = Matrix::from_columns(n, 2, columns).unwrap();
    let general = LinearModel::generalised(&x, &y, &covariance).unwrap();
    let plain = LinearModel::ordinary(&whitened, &differences(&y)).unwrap();
    assert_close(general.coefficients(), plain.coefficients(), 1e-13);
    assert_close(
        &standard_errors(&general.covariance().unwrap()),
        &standard_errors(&plain.covariance().unwrap()),
        1e-13,
    );
    let fitted = x.multiply_vector(general.coefficients()).unwrap();
    for i in 0..n {
        assert!((general.residuals()[i] - (y[i] - fitted[i])).abs() < 1e-13);
    }
}

/// Two-way clustering can produce negative variances. The negative part is removed and reported.
#[test]
fn indefinite_two_way_covariance_is_repaired() {
    let x = Matrix::from_fn(6, 2, |i, j| if j == 0 { 1.0 } else { i as f64 });
    let model = LinearModel::ordinary(&x, &[4.0, 1.0, 3.0, 0.0, 1.0, 4.0]).unwrap();
    let labels: [&[usize]; 2] = [&[1, 1, 0, 0, 1, 1], &[1, 2, 1, 1, 2, 2]];
    let sandwich = model.sandwich().unwrap();
    let robust = sandwich.clustered(&labels, ClusterCorrection::Cr0).unwrap();
    assert!(robust.truncated);
    let v = &robust.matrix;
    assert!(v[(0, 0)] > 0.0 && v[(1, 1)] > 0.0);
    // One eigenvalue is left, so the determinant is zero.
    let determinant = v[(0, 0)] * v[(1, 1)] - v[(0, 1)] * v[(1, 0)];
    assert!(determinant.abs() < 1e-13 * v[(0, 0)] * v[(1, 1)]);
}

/// An observation with a dummy variable of its own has leverage 1 and tells nothing about its error.
#[test]
fn saturated_observations_are_counted() {
    let x = Matrix::from_fn(6, 2, |i, j| f64::from(u8::from(j == 0 || i == 5)));
    let y = [1.0, 2.0, 4.0, 3.0, 5.0, 20.0];
    let model = LinearModel::ordinary(&x, &y).unwrap();
    let sandwich = model.sandwich().unwrap();
    assert!((sandwich.leverages()[5] - 1.0).abs() < 1e-14);
    for kind in [
        HcCorrection::Hc0,
        HcCorrection::Hc1,
        HcCorrection::Hc2,
        HcCorrection::Hc3,
        HcCorrection::Hc4,
    ] {
        let robust = sandwich.heteroskedastic(kind).unwrap();
        assert_eq!(robust.saturated, 1);
        assert!(
            standard_errors(&robust.matrix)
                .iter()
                .all(|e| e.is_finite())
        );
    }
    // The other five observations still give the variance of their mean.
    let robust = sandwich.heteroskedastic(HcCorrection::Hc2).unwrap();
    assert_close(&[robust.matrix[(0, 0)]], &[0.5], 1e-13);
    let labels = [0, 0, 1, 1, 1, 2];
    let robust = sandwich
        .clustered(&[&labels], ClusterCorrection::Cr3)
        .unwrap();
    assert_eq!(robust.saturated, 1);
}

#[test]
fn dependent_columns_have_no_variance() {
    let x = Matrix::from_fn(8, 3, |i, j| match j {
        0 => 1.0,
        1 => i as f64,
        _ => 2.0 * i as f64 + 3.0,
    });
    let y = [1.0, 3.0, 2.0, 5.0, 4.0, 7.0, 5.0, 9.0];
    let model = LinearModel::ordinary(&x, &y).unwrap();
    let dropped = model.dropped()[0];
    assert_eq!((model.rank(), model.degrees_of_freedom()), (2, 6));
    let robust = model
        .sandwich()
        .unwrap()
        .heteroskedastic(HcCorrection::Hc3)
        .unwrap();
    let errors = standard_errors(&robust.matrix);
    for j in 0..3 {
        assert_eq!(errors[j] == 0.0, j == dropped);
    }
}

/// Taylor shift with integers: `(x - 3)^3 + 2` around 0.
#[test]
fn polynomial_is_expanded() {
    let x: Vec<f64> = (0..7).map(f64::from).collect();
    let y: Vec<f64> = x.iter().map(|x| (x - 3.0).powi(3) + 2.0).collect();
    let fit = PolynomialFit::new(&x, &y, 3, None).unwrap();
    assert_eq!(fit.centre(), 3.0);
    assert_close(fit.coefficients(), &[-25.0, 27.0, -9.0, 1.0], 1e-14);
}

#[test]
fn wald_does_not_depend_on_units() {
    let covariance = Matrix::from_rows(2, 2, &[1.0, 0.5, 0.5, 1.0]).unwrap();
    let units = [1e-9, 1e7];
    let scaled = Matrix::from_fn(2, 2, |i, j| covariance[(i, j)] * units[i] * units[j]);
    let identity = Matrix::identity(2);
    for (b, v) in [([1.0, 2.0], &covariance), ([1e-9, 2e7], &scaled)] {
        // (1 - 2 + 4) / (1 - 0.25)
        let test = wald(&b, v, &identity, &[0.0, 0.0]).unwrap();
        assert_close(&[test.chi_squared], &[4.0], 1e-13);
    }
}

/// Rounding errors do not add up over many observations. The residuals are 1/2 and -1/2.
#[test]
fn many_observations_keep_their_digits() {
    let n = 1_500_000;
    let y: Vec<f64> = (0..n).map(|i| (i % 2) as f64).collect();
    let model = LinearModel::ordinary(&Matrix::from_fn(n, 1, |_, _| 1.0), &y).unwrap();
    let sandwich = model.sandwich().unwrap();
    let expected = 0.25 / n as f64;
    let robust = sandwich.heteroskedastic(HcCorrection::Hc0).unwrap();
    assert_close(&[robust.matrix[(0, 0)]], &[expected], 1e-12);
    // The even and the odd observations have opposite errors.
    let labels: Vec<usize> = (0..n).map(|i| i % 2).collect();
    let robust = sandwich
        .clustered(&[&labels], ClusterCorrection::Cr0)
        .unwrap();
    assert_close(&[robust.matrix[(0, 0)]], &[0.125], 1e-12);
}
