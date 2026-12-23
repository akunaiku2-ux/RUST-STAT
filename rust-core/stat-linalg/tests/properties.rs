//! Residual and invariance properties on random matrices.

use proptest::prelude::*;
use stat_linalg::{Cholesky, Matrix, PivotedQr, Svd, SymmetricEigen, eigenvalues, least_squares};

/// Residual limit per unit of `max(m, n) * EPSILON`. Fixed when the tests were written.
const FACTOR: f64 = 32.0;

fn limit(a: &Matrix) -> f64 {
    FACTOR * a.rows().max(a.columns()) as f64 * f64::EPSILON
}

fn matrix(rows: usize, columns: usize) -> impl Strategy<Value = Matrix> {
    // Small integers produce ties and dependent columns; the other values cover many magnitudes.
    let entry = prop_oneof![
        (-3_i32..=3).prop_map(f64::from),
        -1.0..1.0_f64,
        (-1.0..1.0_f64, -30_i32..=30).prop_map(|(x, exponent)| x * 2.0_f64.powi(exponent)),
    ];
    prop::collection::vec(entry, rows * columns)
        .prop_map(move |data| Matrix::from_columns(rows, columns, data).unwrap())
}

/// Rank of a matrix of small integers by fraction-free elimination.
fn exact_rank(a: &Matrix) -> usize {
    let mut rows: Vec<Vec<i128>> = (0..a.rows())
        .map(|i| (0..a.columns()).map(|j| a[(i, j)] as i128).collect())
        .collect();
    let mut rank = 0;
    let mut previous = 1;
    for j in 0..a.columns() {
        let Some(pivot) = (rank..rows.len()).find(|&i| rows[i][j] != 0) else {
            continue;
        };
        rows.swap(rank, pivot);
        let (done, rest) = rows.split_at_mut(rank + 1);
        let top = &done[rank];
        for row in rest {
            let factor = row[j];
            for (value, &above) in row.iter_mut().zip(top) {
                *value = (*value * top[j] - factor * above) / previous;
            }
        }
        previous = top[j];
        rank += 1;
    }
    rank
}

fn integer_matrix() -> impl Strategy<Value = Matrix> {
    (1_usize..=12, 1_usize..=12).prop_flat_map(|(rows, columns)| {
        prop::collection::vec((-2_i32..=2).prop_map(f64::from), rows * columns)
            .prop_map(move |data| Matrix::from_columns(rows, columns, data).unwrap())
    })
}

fn any_matrix() -> impl Strategy<Value = Matrix> {
    (1_usize..=12, 1_usize..=12).prop_flat_map(|(rows, columns)| matrix(rows, columns))
}

fn square_matrix() -> impl Strategy<Value = Matrix> {
    (1_usize..=10).prop_flat_map(|n| matrix(n, n))
}

fn distance(a: &Matrix, b: &Matrix) -> f64 {
    Matrix::from_fn(a.rows(), a.columns(), |i, j| a[(i, j)] - b[(i, j)]).frobenius_norm()
}

fn orthogonality_error(q: &Matrix) -> f64 {
    let gram = q.transpose().multiply(q).unwrap();
    distance(&gram, &Matrix::identity(q.columns()))
}

proptest! {
    #[test]
    fn qr_reproduces_the_matrix(a in any_matrix()) {
        let qr = PivotedQr::new(&a).unwrap();
        let q = qr.q();
        prop_assert!(orthogonality_error(&q) <= limit(&a));
        let r = qr.r();
        let product = q.multiply(&r).unwrap();
        // The size of each pivot relative to its column can only decrease. Unsafe updating of the
        // column norms breaks this order first (Drmač and Bujanović 2008).
        let mut last = 1.0_f64;
        for (position, &source) in qr.kept().iter().enumerate() {
            let size: f64 = a.column(source).iter().map(|x| x * x).sum::<f64>().sqrt();
            let relative = r[(position, position)].abs() / size;
            prop_assert!(relative <= last * (1.0 + 1e-7));
            last = relative;
        }
        for (position, &source) in qr.permutation().iter().enumerate() {
            // Column by column, because columns of very different size share one matrix.
            let size: f64 = a.column(source).iter().map(|x| x * x).sum::<f64>().sqrt();
            for (actual, expected) in product.column(position).iter().zip(a.column(source)) {
                prop_assert!((actual - expected).abs() <= limit(&a) * size);
            }
        }
    }

    #[test]
    fn rank_is_exact_and_ignores_order_and_units(a in integer_matrix(), seed in 0_usize..100) {
        let n = a.columns();
        let changed = Matrix::from_fn(a.rows(), n, |i, j| {
            let source = (j + seed) % n;
            a[(i, source)] * 4.0_f64.powi((source * seed % 40) as i32 - 20)
        });
        let rank = exact_rank(&a);
        prop_assert_eq!(PivotedQr::new(&a).unwrap().rank(), rank);
        prop_assert_eq!(PivotedQr::new(&changed).unwrap().rank(), rank);
    }

    #[test]
    fn svd_reproduces_the_matrix(a in any_matrix()) {
        let svd = Svd::new(&a).unwrap();
        prop_assert!(orthogonality_error(&svd.u) <= limit(&a));
        prop_assert!(orthogonality_error(&svd.v) <= limit(&a));
        prop_assert!(svd.singular_values.windows(2).all(|pair| pair[0] >= pair[1]));
        let scaled = Matrix::from_fn(svd.u.rows(), svd.u.columns(), |i, j| {
            svd.u[(i, j)] * svd.singular_values[j]
        });
        let product = scaled.multiply(&svd.v.transpose()).unwrap();
        prop_assert!(distance(&product, &a) <= limit(&a) * a.frobenius_norm());
    }

    #[test]
    fn symmetric_eigenvectors_reproduce_the_matrix(a in square_matrix()) {
        let n = a.rows();
        let symmetric = Matrix::from_fn(n, n, |i, j| a[(i, j)] + a[(j, i)]);
        let eigen = SymmetricEigen::new(&symmetric).unwrap();
        prop_assert!(orthogonality_error(&eigen.vectors) <= limit(&a));
        let scaled = Matrix::from_fn(n, n, |i, j| eigen.vectors[(i, j)] * eigen.values[j]);
        let product = scaled.multiply(&eigen.vectors.transpose()).unwrap();
        let size = symmetric.frobenius_norm();
        prop_assert!(distance(&product, &symmetric) <= limit(&a) * size);
    }

    #[test]
    fn eigenvalues_sum_to_the_trace(a in square_matrix()) {
        let values = eigenvalues(&a).unwrap();
        prop_assert_eq!(values.len(), a.rows());
        let trace: f64 = (0..a.rows()).map(|i| a[(i, i)]).sum();
        let sum: f64 = values.iter().map(|value| value.re).sum();
        prop_assert!((sum - trace).abs() <= limit(&a) * a.frobenius_norm());
        prop_assert_eq!(values.iter().map(|value| value.im).sum::<f64>(), 0.0);
    }

    #[test]
    fn cholesky_reproduces_a_covariance_matrix(a in square_matrix()) {
        let n = a.rows();
        let gram = a.transpose().multiply(&a).unwrap();
        let size = gram.frobenius_norm() + 1.0;
        let positive = Matrix::from_fn(n, n, |i, j| {
            gram[(i, j)] / size + if i == j { 1.0 } else { 0.0 }
        });
        let cholesky = Cholesky::new(&positive).unwrap();
        let product = cholesky.l().multiply(&cholesky.l().transpose()).unwrap();
        prop_assert!(distance(&product, &positive) <= limit(&a) * positive.frobenius_norm());
        let identity = positive.multiply(&cholesky.inverse().unwrap()).unwrap();
        prop_assert!(distance(&identity, &Matrix::identity(n)) <= 4.0 * limit(&a));
    }

    #[test]
    fn residuals_are_orthogonal_to_the_design(
        (x, y) in (1_usize..=12, 1_usize..=6).prop_flat_map(|(n, p)| {
            (matrix(n, p), prop::collection::vec(-10.0..10.0_f64, n))
        })
    ) {
        let fit = least_squares(&x, &y).unwrap();
        prop_assert_eq!(fit.rank + fit.dropped.len(), x.columns());
        let y_size = y.iter().map(|v| v * v).sum::<f64>().sqrt();
        for j in 0..x.columns() {
            let column = x.column(j);
            let overlap: f64 = column.iter().zip(&fit.residuals).map(|(a, r)| a * r).sum();
            let size = column.iter().map(|v| v * v).sum::<f64>().sqrt();
            prop_assert!(overlap.abs() <= limit(&x) * size * y_size);
        }
    }
}
