//! Matrices with known factors and matrices that are known to break careless implementations.

use std::cmp::Ordering;

use stat_linalg::{Cholesky, LinalgError, Matrix, PivotedQr, Svd, SymmetricEigen, eigenvalues};

fn distance(a: &Matrix, b: &Matrix) -> f64 {
    assert_eq!((a.rows(), a.columns()), (b.rows(), b.columns()));
    Matrix::from_fn(a.rows(), a.columns(), |i, j| a[(i, j)] - b[(i, j)]).frobenius_norm()
}

fn orthogonality_error(q: &Matrix) -> f64 {
    let gram = q.transpose().multiply(q).unwrap();
    distance(&gram, &Matrix::identity(q.columns()))
}

fn rebuild(svd: &Svd) -> Matrix {
    let scaled = Matrix::from_fn(svd.u.rows(), svd.u.columns(), |i, j| {
        svd.u[(i, j)] * svd.singular_values[j]
    });
    scaled.multiply(&svd.v.transpose()).unwrap()
}

/// Product of an `n x rank` and a `rank x n` matrix with irregular entries.
fn low_rank(n: usize, rank: usize) -> Matrix {
    let left = Matrix::from_fn(n, rank, |i, j| ((i * 7 + j * 13 + i * j) % 17) as f64 - 8.0);
    let right = Matrix::from_fn(rank, n, |i, j| {
        ((i * 5 + j * 11 + 3 * i * j) % 19) as f64 - 9.0
    });
    left.multiply(&right).unwrap()
}

/// Kahan's matrix has one negligible singular value, but the smallest diagonal entry of `R` is
/// still near 0.004. Only the additional check of the rank can see the deficiency.
#[test]
fn kahan_matrix_loses_exactly_one_rank() {
    let n = 110;
    let sine = 0.95_f64;
    // Without the small reduction all remaining norms would be tied and rounding would choose the
    // pivots. With it, the columns stay where they are.
    let cosine = (1.0 - sine * sine).sqrt() * (1.0 - 1e-8);
    let kahan = Matrix::from_fn(n, n, |i, j| {
        let row = sine.powi(i as i32);
        match i.cmp(&j) {
            Ordering::Less => -cosine * row,
            Ordering::Equal => row,
            Ordering::Greater => 0.0,
        }
    });
    let qr = PivotedQr::new(&kahan).unwrap();
    assert!(qr.permutation().iter().copied().eq(0..n));
    assert!(qr.r()[(n - 1, n - 1)].abs() > 1e-3);
    assert_eq!(qr.rank(), n - 1);
}

/// Shape of the reports against another library: products of low rank whose singular vectors came
/// out inaccurate or as NaN.
#[test]
fn svd_of_a_rank_deficient_matrix_is_accurate() {
    let a = low_rank(64, 8);
    let svd = Svd::new(&a).unwrap();
    let size = a.frobenius_norm();
    assert!(distance(&rebuild(&svd), &a) < 1e-13 * size);
    assert!(orthogonality_error(&svd.u) < 1e-13);
    assert!(orthogonality_error(&svd.v) < 1e-13);
    assert!(svd.singular_values[7] > 1e-6 * size);
    assert!(svd.singular_values[8] < 1e-13 * size);
    assert_eq!(PivotedQr::new(&a).unwrap().rank(), 8);
}

#[test]
fn svd_of_a_zero_matrix_has_orthonormal_vectors() {
    let svd = Svd::new(&Matrix::zeros(4, 3)).unwrap();
    assert_eq!(svd.singular_values, vec![0.0; 3]);
    assert!(orthogonality_error(&svd.u) < 1e-15);
    assert!(orthogonality_error(&svd.v) < 1e-15);
}

/// The squared norms of these columns differ by more than the range of `f64`.
#[test]
fn extreme_scales_do_not_stop_the_svd() {
    let a = Matrix::from_rows(
        3,
        3,
        &[1.0, 1e-130, 1e-170, 1.0, 0.0, 1e-170, 0.0, 1e-130, 0.0],
    );
    let svd = Svd::new(&a.unwrap()).unwrap();
    assert!((svd.singular_values[0] / 2.0_f64.sqrt() - 1.0).abs() < 1e-14);
    assert!(orthogonality_error(&svd.u) < 1e-14);
    assert!(orthogonality_error(&svd.v) < 1e-14);
}

/// The singular values of `B D` with a well conditioned `B` keep their relative accuracy. Scaling
/// one column by a power of two must therefore not disturb the smallest value.
#[test]
fn small_singular_values_keep_their_digits() {
    let tiny = 2.0_f64.powi(-60);
    let a = Matrix::from_rows(2, 2, &[1.0, tiny, 1.0, -tiny]).unwrap();
    let values = Svd::new(&a).unwrap().singular_values;
    let root = 2.0_f64.sqrt();
    assert!((values[0] / root - 1.0).abs() < 1e-14);
    assert!((values[1] / (root * tiny) - 1.0).abs() < 1e-14);
}

/// Eigenvalues of the second difference matrix are `2 - 2 cos(k pi / (n + 1))`.
#[test]
fn second_difference_matrix_has_its_known_eigenvalues() {
    let n = 50;
    let a = Matrix::from_fn(n, n, |i, j| match i.abs_diff(j) {
        0 => 2.0,
        1 => -1.0,
        _ => 0.0,
    });
    let eigen = SymmetricEigen::new(&a).unwrap();
    for (k, value) in eigen.values.iter().enumerate() {
        let angle = (k + 1) as f64 * std::f64::consts::PI / (n + 1) as f64;
        assert!((value - (2.0 - 2.0 * angle.cos())).abs() < 1e-13);
    }
    let general = eigenvalues(&a).unwrap();
    for (value, expected) in general.iter().zip(eigen.values.iter().rev()) {
        assert!((value.re - expected).abs() < 1e-12 && value.im == 0.0);
    }
}

/// The eigenvalues of a cyclic permutation are the roots of unity. Without exceptional shifts the
/// iteration would not move at all.
#[test]
fn cyclic_permutation_has_the_roots_of_unity() {
    for n in [3, 4, 8, 11] {
        let a = Matrix::from_fn(n, n, |i, j| f64::from(u8::from(i == (j + 1) % n)));
        let values = eigenvalues(&a).unwrap();
        for value in &values {
            assert!((value.modulus() - 1.0).abs() < 1e-13);
            let conjugates = values
                .iter()
                .filter(|other| other.re == value.re && other.im == -value.im)
                .count();
            assert_eq!(conjugates, 1);
        }
        let sum: f64 = values.iter().map(|value| value.re).sum();
        assert!(sum.abs() < 1e-13);
    }
}

/// Companion matrix of `(x - 1)(x - 2)(x - 3)(x^2 + 1)`.
#[test]
fn companion_matrix_returns_the_roots_of_the_polynomial() {
    // x^5 - 6 x^4 + 12 x^3 - 12 x^2 + 11 x - 6
    let first_row = [6.0, -12.0, 12.0, -11.0, 6.0];
    let a = Matrix::from_fn(5, 5, |i, j| {
        if i == 0 {
            first_row[j]
        } else {
            f64::from(u8::from(i == j + 1))
        }
    });
    let values = eigenvalues(&a).unwrap();
    for (value, expected) in values.iter().zip([3.0, 2.0]) {
        assert!((value.re - expected).abs() < 1e-11 && value.im == 0.0);
    }
    // The other three roots have modulus 1 and no fixed order among them.
    for value in &values[2..] {
        assert!((value.modulus() - 1.0).abs() < 1e-11);
    }
}

#[test]
fn cholesky_rejects_singular_and_indefinite_matrices() {
    let singular = Matrix::from_rows(2, 2, &[1.0, 1.0, 1.0, 1.0]).unwrap();
    let indefinite = Matrix::from_rows(2, 2, &[1.0, 2.0, 2.0, 1.0]).unwrap();
    for matrix in [&singular, &indefinite] {
        let error = LinalgError::NotPositiveDefinite { index: 1 };
        assert_eq!(Cholesky::new(matrix).unwrap_err(), error);
    }
    // Variances that differ by many orders of magnitude are not a reason to refuse.
    let mixed = Matrix::from_rows(2, 2, &[1e12, 0.0, 0.0, 1e-12]).unwrap();
    assert!(Cholesky::new(&mixed).is_ok());
}

#[test]
fn asymmetric_input_is_reported() {
    let a = Matrix::from_rows(2, 2, &[1.0, 0.5, 0.4, 1.0]).unwrap();
    let error = LinalgError::NotSymmetric { row: 0, column: 1 };
    assert_eq!(Cholesky::new(&a).unwrap_err(), error);
    assert_eq!(SymmetricEigen::new(&a).unwrap_err(), error);
    assert!(eigenvalues(&Matrix::zeros(2, 3)).is_err());
}
