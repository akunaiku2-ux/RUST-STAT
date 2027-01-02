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
            .map(|i| {
                (0..factors)
                    .map(|j| vectors[(i, j)] * values[j].sqrt())
                    .collect()
            })
            .collect();
        orient(&mut loadings);
        let updated: Vec<f64> = loadings
            .iter()
            .map(|row| {
                total(row.iter().copied().map(|value| value * value)).clamp(0.0, COMMUNALITY_CAP)
            })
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
            if norm == 0.0 { 1.0 } else { norm }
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
                let u: Vec<f64> = x.iter().zip(&y).map(|(&a, &b)| a * a - b * b).collect();
                let v: Vec<f64> = x.iter().zip(&y).map(|(&a, &b)| 2.0 * a * b).collect();
                let a_sum = sum(&u);
                let b_sum = sum(&v);
                let c_sum = total(u.iter().zip(&v).map(|(&ui, &vi)| ui * ui - vi * vi));
                let d_term = 2.0 * total(u.iter().zip(&v).map(|(&ui, &vi)| ui * vi));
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

/// The symmetric inverse square root of a correlation block, by eigendecomposition
/// with a pseudoinverse floor: directions at or below `peak * 1e-12` contribute zero,
/// so a singular block whitens onto its column space instead of failing.
fn inverse_sqrt(matrix: &Matrix) -> Option<Matrix> {
    let (values, vectors) = descending(matrix)?;
    let k = matrix.rows();
    let peak = values.first().copied().unwrap_or(0.0);
    if peak.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) {
        return None;
    }
    let floor = peak * 1e-12;
    Some(Matrix::from_fn(k, k, |i, j| {
        total(
            (0..k)
                .filter(|&t| values[t] > floor)
                .map(|t| vectors[(i, t)] * vectors[(j, t)] / values[t].sqrt()),
        )
    }))
}

/// Canonical correlation analysis of two complete-case variable sets.
///
/// Canonical correlations are the singular values of the whitened cross-correlation
/// `R11^{-1/2} R12 R22^{-1/2}` (singular blocks whitened by pseudoinverse), returned
/// in decreasing order, `min(p, q)` of them. `weights_first`/`weights_second` hold
/// the canonical weights (one row per variable, one column per root) and
/// `loadings_first`/`loadings_second` the correlations of each variable with its
/// set's canonical variates, sign-oriented so the largest-absolute loading of each
/// variate is positive. Everything is empty when a variable is constant or an
/// eigendecomposition fails.
#[derive(Debug, Clone, PartialEq)]
pub struct Canonical {
    /// Canonical correlations, decreasing.
    pub correlations: Vec<f64>,
    /// Canonical weights of the first set, variables by roots.
    pub weights_first: Vec<Vec<f64>>,
    /// Canonical weights of the second set, variables by roots.
    pub weights_second: Vec<Vec<f64>>,
    /// Loadings of the first set, variables by roots.
    pub loadings_first: Vec<Vec<f64>>,
    /// Loadings of the second set, variables by roots.
    pub loadings_second: Vec<Vec<f64>>,
}

impl Canonical {
    fn empty() -> Self {
        Self {
            correlations: Vec::new(),
            weights_first: Vec::new(),
            weights_second: Vec::new(),
            loadings_first: Vec::new(),
            loadings_second: Vec::new(),
        }
    }
}

/// The first `roots` eigenvector columns of a symmetric matrix, decreasing.
fn top_vectors(matrix: &Matrix, roots: usize) -> Option<Matrix> {
    let (_, vectors) = descending(matrix)?;
    let rows = matrix.rows();
    Some(Matrix::from_fn(rows, roots, |i, t| vectors[(i, t)]))
}

/// Sign-orient the columns of a variable-by-root matrix (and a companion weight
/// matrix) so the largest-absolute loading of each root is positive.
fn orient_columns(loadings: &mut [Vec<f64>], weights: &mut [Vec<f64>]) {
    let roots = loadings.first().map_or(0, Vec::len);
    for root in 0..roots {
        let mut biggest_row = 0;
        let mut biggest = -1.0;
        for (i, row) in loadings.iter().enumerate() {
            if row[root].abs() > biggest {
                biggest = row[root].abs();
                biggest_row = i;
            }
        }
        if loadings[biggest_row][root] < 0.0 {
            for row in loadings.iter_mut() {
                row[root] = -row[root];
            }
            for row in weights.iter_mut() {
                row[root] = -row[root];
            }
        }
    }
}

/// Canonical correlations of the two column sets.
pub fn canonical_correlations(first: &[&[f64]], second: &[&[f64]]) -> Canonical {
    let p = first.len();
    let q = second.len();
    let n = first.first().map_or(0, |column| column.len());
    if p == 0 || q == 0 || n < 2 {
        return Canonical::empty();
    }
    let all: Vec<&[f64]> = first.iter().chain(second.iter()).copied().collect();
    let Some(full) = correlation_of(&covariance(&all)) else {
        return Canonical::empty();
    };
    let block = |rows: std::ops::Range<usize>, cols: std::ops::Range<usize>| {
        Matrix::from_fn(rows.len(), cols.len(), |i, j| {
            full[(rows.start + i, cols.start + j)]
        })
    };
    let r11 = block(0..p, 0..p);
    let r12 = block(0..p, p..p + q);
    let r22 = block(p..p + q, p..p + q);
    let (Some(w1), Some(w2)) = (inverse_sqrt(&r11), inverse_sqrt(&r22)) else {
        return Canonical::empty();
    };
    let Ok(cross) = w1.multiply(&r12).and_then(|left| left.multiply(&w2)) else {
        return Canonical::empty();
    };
    let roots = p.min(q);
    let left_result = cross.multiply(&cross.transpose());
    let right_result = cross.transpose().multiply(&cross);
    let (Ok(left_gram), Ok(right_gram)) = (left_result, right_result) else {
        return Canonical::empty();
    };
    let Some((values, _)) = descending(&left_gram) else {
        return Canonical::empty();
    };
    let Some(u) = top_vectors(&left_gram, roots) else {
        return Canonical::empty();
    };
    let Some(mut v) = top_vectors(&right_gram, roots) else {
        return Canonical::empty();
    };
    let correlations: Vec<f64> = (0..roots)
        .map(|t| values[t].max(0.0).sqrt().clamp(0.0, 1.0))
        .collect();
    // Align the right singular vectors so each variate pair correlates at +sigma.
    for t in 0..roots {
        let a: Vec<f64> = (0..p).map(|i| u[(i, t)]).collect();
        let b: Vec<f64> = (0..q).map(|j| v[(j, t)]).collect();
        let w2b = w2.multiply_vector(&b).unwrap_or_default();
        let r12b = r12.multiply_vector(&w2b).unwrap_or_default();
        let a_side = w1.multiply_vector(&a).unwrap_or_default();
        let score: f64 = a_side.iter().zip(&r12b).map(|(x, y)| x * y).sum();
        if score < 0.0 {
            for j in 0..q {
                v[(j, t)] = -v[(j, t)];
            }
        }
    }
    let (Ok(weights_first_m), Ok(weights_second_m)) = (w1.multiply(&u), w2.multiply(&v)) else {
        return Canonical::empty();
    };
    let (Ok(loadings_first_m), Ok(loadings_second_m)) = (
        r11.multiply(&weights_first_m),
        r22.multiply(&weights_second_m),
    ) else {
        return Canonical::empty();
    };
    let take = |matrix: &Matrix, rows: usize| -> Vec<Vec<f64>> {
        (0..rows)
            .map(|i| (0..roots).map(|t| matrix[(i, t)]).collect())
            .collect()
    };
    let mut weights_first = take(&weights_first_m, p);
    let mut weights_second = take(&weights_second_m, q);
    let mut loadings_first = take(&loadings_first_m, p);
    let mut loadings_second = take(&loadings_second_m, q);
    orient_columns(&mut loadings_first, &mut weights_first);
    orient_columns(&mut loadings_second, &mut weights_second);
    Canonical {
        correlations,
        weights_first,
        weights_second,
        loadings_first,
        loadings_second,
    }
}

/// Correspondence analysis of a two-way count table (rows by columns).
///
/// Row and column categories with a zero total are dropped (their original indices
/// are kept in `rows`/`columns`). Singular values, inertias, masses, and principal
/// coordinates of the kept categories are returned, dimensions in decreasing order
/// and sign-oriented so the largest-absolute row coordinate of each dimension is
/// positive. Everything is empty when fewer than two non-empty rows or columns
/// remain or an eigendecomposition fails.
#[derive(Debug, Clone, PartialEq)]
pub struct Correspondence {
    /// Singular values of the standardized table, decreasing.
    pub singular_values: Vec<f64>,
    /// Squared singular values.
    pub inertia: Vec<f64>,
    /// Row masses of the kept rows.
    pub row_masses: Vec<f64>,
    /// Column masses of the kept columns.
    pub col_masses: Vec<f64>,
    /// Principal row coordinates, kept rows by dimensions.
    pub row_coordinates: Vec<Vec<f64>>,
    /// Principal column coordinates, kept columns by dimensions.
    pub col_coordinates: Vec<Vec<f64>>,
    /// Original indices of the kept rows.
    pub rows: Vec<usize>,
    /// Original indices of the kept columns.
    pub columns: Vec<usize>,
}

impl Correspondence {
    fn empty() -> Self {
        Self {
            singular_values: Vec::new(),
            inertia: Vec::new(),
            row_masses: Vec::new(),
            col_masses: Vec::new(),
            row_coordinates: Vec::new(),
            col_coordinates: Vec::new(),
            rows: Vec::new(),
            columns: Vec::new(),
        }
    }
}

/// Correspondence analysis of the count table.
pub fn correspondence(counts: &[Vec<f64>]) -> Correspondence {
    let row_totals: Vec<f64> = counts
        .iter()
        .map(|row| total(row.iter().copied()))
        .collect();
    let width = counts.first().map_or(0, Vec::len);
    let col_totals: Vec<f64> = (0..width)
        .map(|j| total(counts.iter().map(|row| row[j])))
        .collect();
    let total_n = total(row_totals.iter().copied());
    let rows: Vec<usize> = (0..counts.len()).filter(|&i| row_totals[i] > 0.0).collect();
    let columns: Vec<usize> = (0..width).filter(|&j| col_totals[j] > 0.0).collect();
    if rows.len() < 2 || columns.len() < 2 || total_n <= 0.0 {
        return Correspondence::empty();
    }
    let (ni, nj) = (rows.len(), columns.len());
    let row_masses: Vec<f64> = rows.iter().map(|&i| row_totals[i] / total_n).collect();
    let col_masses: Vec<f64> = columns.iter().map(|&j| col_totals[j] / total_n).collect();
    let standardized = Matrix::from_fn(ni, nj, |i, j| {
        let share = counts[rows[i]][columns[j]] / total_n;
        (share - row_masses[i] * col_masses[j]) / (row_masses[i] * col_masses[j]).sqrt()
    });
    let left_gram = match standardized.multiply(&standardized.transpose()) {
        Ok(matrix) => matrix,
        Err(_) => return Correspondence::empty(),
    };
    let right_gram = match standardized.transpose().multiply(&standardized) {
        Ok(matrix) => matrix,
        Err(_) => return Correspondence::empty(),
    };
    let Some((values, u_vectors)) = descending(&left_gram) else {
        return Correspondence::empty();
    };
    let Some((_, v_vectors)) = descending(&right_gram) else {
        return Correspondence::empty();
    };
    let peak = values.first().copied().unwrap_or(0.0);
    if peak.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) {
        return Correspondence::empty();
    }
    let floor = peak * 1e-14;
    let dims: Vec<usize> = (0..values.len()).filter(|&t| values[t] > floor).collect();
    let singular: Vec<f64> = dims.iter().map(|&t| values[t].max(0.0).sqrt()).collect();
    let inertia: Vec<f64> = singular.iter().map(|&s| s * s).collect();
    let mut row_coordinates: Vec<Vec<f64>> = (0..ni)
        .map(|i| {
            dims.iter()
                .enumerate()
                .map(|(d, &t)| u_vectors[(i, t)] * singular[d] / row_masses[i].sqrt())
                .collect()
        })
        .collect();
    let mut col_coordinates: Vec<Vec<f64>> = (0..nj)
        .map(|j| {
            dims.iter()
                .enumerate()
                .map(|(d, &t)| v_vectors[(j, t)] * singular[d] / col_masses[j].sqrt())
                .collect()
        })
        .collect();
    // Align column signs with the row signs through the standardized table, then
    // orient each dimension by its largest-absolute row coordinate.
    for (d, &t) in dims.iter().enumerate() {
        let score: f64 = (0..ni)
            .map(|i| {
                u_vectors[(i, t)]
                    * (0..nj)
                        .map(|j| standardized[(i, j)] * v_vectors[(j, t)])
                        .sum::<f64>()
            })
            .sum();
        if score < 0.0 {
            for row in col_coordinates.iter_mut() {
                row[d] = -row[d];
            }
        }
        let mut biggest_row = 0;
        let mut biggest = -1.0;
        for (i, row) in row_coordinates.iter().enumerate() {
            if row[d].abs() > biggest {
                biggest = row[d].abs();
                biggest_row = i;
            }
        }
        if row_coordinates[biggest_row][d] < 0.0 {
            for row in row_coordinates.iter_mut() {
                row[d] = -row[d];
            }
            for row in col_coordinates.iter_mut() {
                row[d] = -row[d];
            }
        }
    }
    Correspondence {
        singular_values: singular,
        inertia,
        row_masses,
        col_masses,
        row_coordinates,
        col_coordinates,
        rows,
        columns,
    }
}

/// Classical (metric) multidimensional scaling of complete-case columns: the cases
/// are points, dissimilarities are squared Euclidean distances, and coordinates
/// come from the eigendecomposition of the double-centred distance matrix.
/// `eigenvalues` holds all of them in decreasing order; `coordinates` holds one
/// row per case over the positive eigenvalues only, sign-oriented so the
/// largest-absolute coordinate of each dimension is positive. Both are empty when
/// fewer than two cases are present or the eigendecomposition fails.
#[derive(Debug, Clone, PartialEq)]
pub struct Scaling {
    /// Eigenvalues of the double-centred matrix, decreasing.
    pub eigenvalues: Vec<f64>,
    /// Case coordinates, cases by positive dimensions.
    pub coordinates: Vec<Vec<f64>>,
}

impl Scaling {
    fn empty() -> Self {
        Self {
            eigenvalues: Vec::new(),
            coordinates: Vec::new(),
        }
    }
}

/// Classical scaling of the columns' cases.
pub fn classical_scaling(columns: &[&[f64]]) -> Scaling {
    let n = columns.first().map_or(0, |column| column.len());
    if n < 2 || columns.is_empty() {
        return Scaling::empty();
    }
    let squared: Vec<Vec<f64>> = (0..n)
        .map(|i| {
            (0..n)
                .map(|j| {
                    total(
                        columns
                            .iter()
                            .map(|column| (column[i] - column[j]) * (column[i] - column[j])),
                    )
                })
                .collect()
        })
        .collect();
    let row_means: Vec<f64> = squared
        .iter()
        .map(|row| total(row.iter().copied()) / n as f64)
        .collect();
    let grand = total(row_means.iter().copied()) / n as f64;
    let centred = Matrix::from_fn(n, n, |i, j| {
        -0.5 * (squared[i][j] - row_means[i] - row_means[j] + grand)
    });
    let Some((values, vectors)) = descending(&centred) else {
        return Scaling::empty();
    };
    let peak = values.first().copied().unwrap_or(0.0);
    let floor = if peak > 0.0 { peak * 1e-12 } else { 0.0 };
    let dims: Vec<usize> = (0..values.len()).filter(|&t| values[t] > floor).collect();
    let mut coordinates: Vec<Vec<f64>> = (0..n)
        .map(|i| {
            dims.iter()
                .map(|&t| vectors[(i, t)] * values[t].sqrt())
                .collect()
        })
        .collect();
    for d in 0..dims.len() {
        let mut biggest_row = 0;
        let mut biggest = -1.0;
        for (i, row) in coordinates.iter().enumerate() {
            if row[d].abs() > biggest {
                biggest = row[d].abs();
                biggest_row = i;
            }
        }
        if coordinates[biggest_row][d] < 0.0 {
            for row in coordinates.iter_mut() {
                row[d] = -row[d];
            }
        }
    }
    Scaling {
        eigenvalues: values,
        coordinates,
    }
}

/// Eigenvalues of the correlation matrix of one simulated dataset: `cases` rows of
/// `variables` independent standard normal values, drawn variable by variable.
/// Empty when the correlation form does not exist (cannot happen for simulated
/// continuous data unless the eigendecomposition fails).
pub fn simulated_eigenvalues(
    cases: usize,
    variables: usize,
    random: &mut (impl stat_math::random::RandomBits + ?Sized),
) -> Vec<f64> {
    let columns: Vec<Vec<f64>> = (0..variables)
        .map(|_| (0..cases).map(|_| random.normal()).collect())
        .collect();
    let refs: Vec<&[f64]> = columns.iter().map(Vec::as_slice).collect();
    let Some(correlation) = correlation_of(&covariance(&refs)) else {
        return Vec::new();
    };
    descending(&correlation).map_or_else(Vec::new, |(values, _)| values)
}

/// A percentile of a sample by linear interpolation between the closest ranks
/// (the NumPy `linear` convention), for `percent` in [0, 100].
pub fn percentile(values: &[f64], percent: f64) -> f64 {
    if values.is_empty() {
        return f64::NAN;
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(|a, b| a.total_cmp(b));
    let rank = (percent / 100.0 * (sorted.len() - 1) as f64).clamp(0.0, (sorted.len() - 1) as f64);
    let lower = rank.floor() as usize;
    let upper = (lower + 1).min(sorted.len() - 1);
    let fraction = rank - lower as f64;
    sorted[lower] * (1.0 - fraction) + sorted[upper] * fraction
}
