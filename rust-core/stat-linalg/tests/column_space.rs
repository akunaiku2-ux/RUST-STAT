//! Orthonormal bases for small matrices and for matrices with many rows.

use proptest::prelude::*;
use stat_linalg::{ColumnSpace, Matrix, least_squares};
use stat_math::summation;

/// `basis' basis = I`, `basis = X transform`, and the projection of a column is the column itself.
fn check(x: &Matrix, rank: usize, limit: f64) {
    let ColumnSpace { basis, transform } = ColumnSpace::new(x).unwrap();
    assert_eq!((basis.columns(), transform.columns()), (rank, rank));
    assert_eq!((basis.rows(), transform.rows()), (x.rows(), x.columns()));
    for i in 0..rank {
        for j in 0..rank {
            let expected = f64::from(u8::from(i == j));
            // A plain sum over many rows would be less accurate than the basis.
            let product = summation::dot(basis.column(i), basis.column(j));
            assert!((product - expected).abs() <= limit, "{product}");
        }
    }
    let projected = basis
        .multiply(&basis.transpose().multiply(x).unwrap())
        .unwrap();
    for j in 0..x.columns() {
        let size = x.column(j).iter().fold(0.0_f64, |max, v| max.max(v.abs()));
        for (a, b) in projected.column(j).iter().zip(x.column(j)) {
            assert!((a - b).abs() <= limit * size * (x.rows() as f64).sqrt());
        }
    }
}

fn wide_scales(rows: usize) -> Matrix {
    // The last column is the sum of the two before it.
    let base = |i: usize, j: usize| match j {
        0 => 1.0,
        1 => (i % 7) as f64,
        2 => ((i * i) % 11) as f64,
        _ => (i % 7) as f64 + ((i * i) % 11) as f64,
    };
    Matrix::from_fn(rows, 4, |i, j| base(i, j) * [1e-8, 1e9, 1e9, 1e9][j])
}

#[test]
fn few_rows() {
    check(&wide_scales(40), 3, 1e-13);
}

/// Large enough for the block algorithm.
#[test]
fn many_rows() {
    let x = wide_scales(300_000);
    check(&x, 3, 1e-13);
    let y: Vec<f64> = (0..x.rows()).map(|i| ((i * 13) % 17) as f64).collect();
    let fit = least_squares(&x, &y).unwrap();
    let ColumnSpace { basis, transform } = ColumnSpace::new(&x).unwrap();
    let inverse = transform.multiply(&transform.transpose()).unwrap();
    for j in 0..4 {
        let expected = fit.inverse_cross_product[(j, j)];
        assert!((inverse[(j, j)] - expected).abs() <= 1e-12 * expected);
    }
    let scores: Vec<f64> = (0..3)
        .map(|j| summation::dot(basis.column(j), &y))
        .collect();
    let coefficients = transform.multiply_vector(&scores).unwrap();
    for (a, b) in coefficients.iter().zip(&fit.coefficients) {
        assert!((a - b).abs() <= 1e-11 * b.abs());
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(20000))]
    #[test]
    fn random_matrices(n in 6_usize..30, k in 1_usize..6, seed in prop::collection::vec(-1.0..1.0_f64, 180)) {
        let x = Matrix::from_columns(n, k, seed[..n * k].to_vec()).unwrap();
        let rank = least_squares(&x, &vec![0.0; n]).unwrap().rank;
        check(&x, rank, 1e-13);
    }
}
