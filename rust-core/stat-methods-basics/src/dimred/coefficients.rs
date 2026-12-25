//! The computations of `general.dimred`: principal components of a covariance or
//! correlation matrix and principal-axis factor analysis with Kaiser-normalised
//! varimax rotation. Specification: `docs/literature/dimred.md`.

use stat_linalg::{Cholesky, Matrix, SymmetricEigen};
use stat_math::summation::sum;

use crate::reliability::{covariance, total};

/// Principal-axis iterations before giving up.
const MAX_ITERATIONS: usize = 1000;
/// Varimax sweeps before giving up.
const MAX_SWEEPS: usize = 1000;
/// Stop iterating communalities when the largest change falls below this.
const COMMUNALITY_TOLERANCE: f64 = 1e-12;
/// Stop rotating when the largest plane rotation of a sweep falls below this.
const ROTATION_TOLERANCE: f64 = 1e-10;
/// Communality cap that keeps a Heywood case finite.
const COMMUNALITY_CAP: f64 = 0.999999;

/// Eigenvalues in decreasing order with their eigenvectors as columns.
fn descending(matrix: &Matrix) -> Option<(Vec<f64>, Matrix)> {
    let eigen = SymmetricEigen::new(matrix).ok()?;
    let k = eigen.values.len();
    let mut order: Vec<usize> = (0..k).collect();
    order.sort_by(|&a, &b| eigen.values[b].total_cmp(&eigen.values[a]));
    let values = order.iter().map(|&j| eigen.values[j]).collect();
    let vectors = Matrix::from_fn(k, k, |i, t| eigen.vectors[(i, order[t])]);
    Some((values, vectors))
}

/// The correlation matrix of a covariance matrix, or `None` when a variable is
/// constant (a zero diagonal entry).
fn correlation_of(covariance: &Matrix) -> Option<Matrix> {
    let k = covariance.rows();
    let diagonals: Vec<f64> = (0..k).map(|i| covariance[(i, i)]).collect();
    if diagonals
        .iter()
        .any(|&d| d.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater))
    {
        return None;
    }
    Some(Matrix::from_fn(k, k, |i, j| {
        covariance[(i, j)] / (diagonals[i] * diagonals[j]).sqrt()
    }))
}

/// Sign convention: the largest-absolute entry of each column is positive.
fn orient(loadings: &mut [Vec<f64>]) {
    let columns = loadings.first().map_or(0, Vec::len);
    for j in 0..columns {
        let mut biggest_row = 0;
        let mut biggest = -1.0;
        for (i, row) in loadings.iter().enumerate() {
            if row[j].abs() > biggest {
                biggest = row[j].abs();
                biggest_row = i;
            }
        }
        if loadings[biggest_row][j] < 0.0 {
            for row in loadings.iter_mut() {
                row[j] = -row[j];
            }
        }
    }
}

/// Principal components of complete-case columns.
///
/// Eigenvalues come first, in decreasing order; `loadings` holds one row per
/// variable and one column per component, all components included, as
/// eigenvector times square root of eigenvalue. The matrix decomposed is the
/// correlation matrix when `correlation` holds and the covariance matrix
/// otherwise. Both vectors are empty when fewer than two cases or variables are
/// present, when a variable is constant in the correlation form, or when the
/// eigendecomposition fails.
#[derive(Debug, Clone, PartialEq)]
pub struct Components {
    /// Component eigenvalues, decreasing.
    pub eigenvalues: Vec<f64>,
    /// Variable by component loadings.
    pub loadings: Vec<Vec<f64>>,
}

/// The principal components of the columns.
pub fn principal_components(columns: &[&[f64]], correlation: bool) -> Components {
    let empty = Components {
        eigenvalues: Vec::new(),
        loadings: Vec::new(),
    };
    let k = columns.len();
    let n = columns.first().map_or(0, |column| column.len());
    if k < 2 || n < 2 {
        return empty;
    }
    let cov = covariance(columns);
    let matrix = if correlation {
        match correlation_of(&cov) {
            Some(matrix) => matrix,
            None => return empty,
        }
    } else {
        cov
    };
    let Some((values, vectors)) = descending(&matrix) else {
        return empty;
    };
    let loadings = (0..k)
        .map(|i| {
            (0..k)
                .map(|j| vectors[(i, j)] * values[j].max(0.0).sqrt())
                .collect()
        })
        .collect();
    Components {
        eigenvalues: values,
        loadings,
    }
}

/// A principal-axis factor solution and its rotation state.
#[derive(Debug, Clone, PartialEq)]
pub struct Factors {
    /// Eigenvalues of the correlation matrix, decreasing.
    pub correlation_eigenvalues: Vec<f64>,
    /// Variable by factor loadings, after the requested rotation.
    pub loadings: Vec<Vec<f64>>,
    /// Row sums of squared loadings.
    pub communalities: Vec<f64>,
    /// Column sums of squared loadings, in the printed factor order.
    pub ss_loadings: Vec<f64>,
}

impl Factors {
    fn empty() -> Self {
        Self {
            correlation_eigenvalues: Vec::new(),
            loadings: Vec::new(),
            communalities: Vec::new(),
            ss_loadings: Vec::new(),
        }
    }
}

/// Principal-axis factoring of the correlation matrix with `factors` factors.
///
/// Communalities start from squared multiple correlations and iterate to a fixed
/// point; when `rotate` holds, Kaiser's varimax (communality-normalised, pairwise
/// plane rotations) is applied and the factors are ordered by descending sum of
/// squared loadings. An all-empty result means the solution does not exist: too
/// few cases or variables, a constant variable, a singular correlation matrix, a
/// non-positive retained eigenvalue, or non-convergence.
pub fn principal_factors(columns: &[&[f64]], factors: usize, rotate: bool) -> Factors {
    let k = columns.len();
    let n = columns.first().map_or(0, |column| column.len());
    if k < 2 || n < 2 || factors == 0 || factors >= k {
        return Factors::empty();
    }
    let Some(correlation) = correlation_of(&covariance(columns)) else {
        return Factors::empty();
    };
    let Some((correlation_eigenvalues, _)) = descending(&correlation) else {
        return Factors::empty();
    };
    // Squared multiple correlations from the diagonal of the inverse.
    let inverse = match Cholesky::new(&correlation).and_then(|cholesky| cholesky.inverse()) {
        Ok(inverse) => inverse,
        Err(_) => return Factors::empty(),
    };
    let mut communalities: Vec<f64> = (0..k)
        .map(|i| {
            let diagonal = inverse[(i, i)];
            if diagonal == 0.0 {
                f64::NAN
            } else {
                (1.0 - 1.0 / diagonal).clamp(0.0, COMMUNALITY_CAP)
            }
        })
        .collect();
    if communalities.iter().any(|value| !value.is_finite()) {
        return Factors::empty();
    }
    let mut loadings: Vec<Vec<f64>> = Vec::new();
    let mut converged = false;
    for _ in 0..MAX_ITERATIONS {
        let reduced = Matrix::from_fn(k, k, |i, j| {
            if i == j {
                communalities[i]
            } else {
                correlation[(i, j)]
            }
        });
        let Some((values, vectors)) = descending(&reduced) else {
            return Factors::empty();
        };
        if values[..factors]
            .iter()
            .any(|&value| value.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater))
        {
            return Factors::empty();
        }
        loadings = (0..k)
            .map(|i| (0..factors).map(|j| vectors[(i, j)] * values[j].sqrt()).collect())
            .collect();
        orient(&mut loadings);
        let updated: Vec<f64> = loadings
            .iter()
            .map(|row| total(row.iter().copied().map(|value| value * value)).clamp(0.0, COMMUNALITY_CAP))
            .collect();
        let change = communalities
            .iter()
            .zip(&updated)
            .map(|(before, after)| (after - before).abs())
            .fold(0.0_f64, f64::max);
        communalities = updated;
        if change < COMMUNALITY_TOLERANCE {
            converged = true;
            break;
        }
    }
    if !converged {
        return Factors::empty();
    }
    if rotate && factors >= 2 {
        varimax(&mut loadings);
    }
    let communalities: Vec<f64> = loadings
        .iter()
        .map(|row| {
            total(row.iter().copied().map(|value| value * value)).clamp(0.0, COMMUNALITY_CAP)
        })
        .collect();
    let ss_loadings: Vec<f64> = (0..factors)
        .map(|j| total(loadings.iter().map(|row| row[j] * row[j])))
        .collect();
    Factors {
        correlation_eigenvalues,
        loadings,
        communalities,
        ss_loadings,
    }
}

/// Kaiser-normalised varimax by pairwise plane rotations, factors reordered by
/// descending sum of squared loadings afterwards.
fn varimax(loadings: &mut [Vec<f64>]) {
    let k = loadings.len();
    let m = loadings.first().map_or(0, Vec::len);
    if m < 2 || k == 0 {
        return;
    }
    let scales: Vec<f64> = loadings
        .iter()
        .map(|row| {
            let norm = total(row.iter().copied().map(|value| value * value)).sqrt();
            if norm == 0.0 {
                1.0
            } else {
                norm
            }
        })
        .collect();
    let mut rotated: Vec<Vec<f64>> = loadings
        .iter()
        .zip(&scales)
        .map(|(row, &scale)| row.iter().map(|value| value / scale).collect())
        .collect();
    for _ in 0..MAX_SWEEPS {
        let mut largest = 0.0_f64;
        for p in 0..m {
            for q in (p + 1)..m {
                let x: Vec<f64> = rotated.iter().map(|row| row[p]).collect();
                let y: Vec<f64> = rotated.iter().map(|row| row[q]).collect();
                let u: Vec<f64> = x
                    .iter()
                    .zip(&y)
                    .map(|(&a, &b)| a * a - b * b)
                    .collect();
                let v: Vec<f64> = x.iter().zip(&y).map(|(&a, &b)| 2.0 * a * b).collect();
                let a_sum = sum(&u);
                let b_sum = sum(&v);
                let c_sum = total(
                    u.iter()
                        .zip(&v)
                        .map(|(&ui, &vi)| ui * ui - vi * vi),
                );
                let d_term =
                    2.0 * total(u.iter().zip(&v).map(|(&ui, &vi)| ui * vi));
                let count = k as f64;
                let phi = 0.25
                    * libm::atan2(
                    d_term - 2.0 * a_sum * b_sum / count,
                    c_sum - (a_sum * a_sum - b_sum * b_sum) / count,
                );
                largest = largest.max(phi.abs());
                let (cosine, sine) = (libm::cos(phi), libm::sin(phi));
                for (row, (&xi, &yi)) in rotated.iter_mut().zip(x.iter().zip(&y)) {
                    row[p] = cosine * xi + sine * yi;
                    row[q] = -sine * xi + cosine * yi;
                }
            }
        }
        if largest < ROTATION_TOLERANCE {
            break;
        }
    }
    for (row, &scale) in rotated.iter_mut().zip(&scales) {
        for value in row.iter_mut() {
            *value *= scale;
        }
    }
    // Order factors by descending sum of squared loadings, then orient signs.
    let sums: Vec<f64> = (0..m)
        .map(|j| total(rotated.iter().map(|row| row[j] * row[j])))
        .collect();
    let mut order: Vec<usize> = (0..m).collect();
    order.sort_by(|&a, &b| sums[b].total_cmp(&sums[a]));
    let reordered: Vec<Vec<f64>> = rotated
        .iter()
        .map(|row| order.iter().map(|&j| row[j]).collect())
        .collect();
    for (target, source) in loadings.iter_mut().zip(reordered) {
        *target = source;
    }
    orient(loadings);
}
