//! Linear discriminant analysis core computation. Specification:
//! `docs/literature/discriminant.md`.

use stat_linalg::{Cholesky, Matrix, SymmetricEigen};
use stat_math::summation::sum;

/// How the group priors are formed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Priors {
    /// Proportional to the group sizes (the default).
    Proportional,
    /// Equal for every group.
    Equal,
}

/// The result of one linear discriminant analysis.
pub struct Lda {
    /// Priors per group.
    pub priors: Vec<f64>,
    /// Group means, one vector per group.
    pub means: Vec<Vec<f64>>,
    /// Canonical roots (eigenvalues of S_W^-1 B) in decreasing order.
    pub eigenvalues: Vec<f64>,
    /// Discriminant coefficients per discriminant, each a vector over the predictors.
    pub axes: Vec<Vec<f64>>,
    /// Predicted group index per case, in the order of the input rows.
    pub predicted: Vec<usize>,
}

/// The componentwise mean of a set of rows.
fn mean(rows: &[Vec<f64>]) -> Vec<f64> {
    let p = rows[0].len();
    (0..p)
        .map(|k| {
            let values: Vec<f64> = rows.iter().map(|row| row[k]).collect();
            sum(&values) / rows.len() as f64
        })
        .collect()
}

/// The inverse of a lower-triangular matrix, by forward substitution on the
/// identity columns.
fn lower_inverse(lower: &Matrix) -> Matrix {
    let p = lower.rows();
    let mut inverse = Matrix::zeros(p, p);
    for j in 0..p {
        for i in j..p {
            let mut value = if i == j { 1.0 } else { 0.0 };
            for k in j..i {
                value -= lower[(i, k)] * inverse[(k, j)];
            }
            inverse[(i, j)] = value / lower[(i, i)];
        }
    }
    inverse
}

/// The fit of `rows` grouped by `codes` (0-based group labels present in the
/// rows), or `None` when there is no pooled covariance to invert. `rows` are
/// complete (no missing values) and every group in `codes` has a case.
pub fn lda(rows: &[Vec<f64>], codes: &[usize], priors: Priors) -> Option<Lda> {
    if rows.is_empty() || rows[0].is_empty() || rows.len() != codes.len() {
        return None;
    }
    let (n, p) = (rows.len(), rows[0].len());
    let groups_count = codes.iter().copied().max().map_or(0, |m| m + 1);
    if groups_count < 2 || n <= groups_count {
        return None;
    }

    let by_group: Vec<Vec<Vec<f64>>> = (0..groups_count)
        .map(|g| {
            rows.iter()
                .zip(codes.iter())
                .filter(|pair| *pair.1 == g)
                .map(|pair| pair.0.clone())
                .collect()
        })
        .collect();
    let means: Vec<Vec<f64>> = by_group.iter().map(|group_rows| mean(group_rows)).collect();
    let prior: Vec<f64> = match priors {
        Priors::Proportional => by_group
            .iter()
            .map(|group_rows| group_rows.len() as f64 / n as f64)
            .collect(),
        Priors::Equal => vec![1.0 / groups_count as f64; groups_count],
    };

    // Pooled within-group covariance with divisor N - G.
    let within = Matrix::from_fn(p, p, |i, j| {
        let means_ref = &means;
        let values: Vec<f64> = by_group
            .iter()
            .enumerate()
            .flat_map(|(g, group_rows)| {
                group_rows
                    .iter()
                    .map(move |row| (row[i] - means_ref[g][i]) * (row[j] - means_ref[g][j]))
            })
            .collect();
        sum(&values) / (n - groups_count) as f64
    });

    // Prior-weighted between-group matrix.
    let grand: Vec<f64> = (0..p)
        .map(|k| {
            let values: Vec<f64> = prior
                .iter()
                .zip(&means)
                .map(|(&w, group_mean)| w * group_mean[k])
                .collect();
            sum(&values)
        })
        .collect();
    let between = Matrix::from_fn(p, p, |i, j| {
        let values: Vec<f64> = (0..groups_count)
            .map(|g| prior[g] * (means[g][i] - grand[i]) * (means[g][j] - grand[j]))
            .collect();
        sum(&values)
    });

    // Canonical roots via the Cholesky factor of the within-group covariance:
    // eigenvalues of L^-1 B L^-T, axes L^-T u.
    let cholesky = Cholesky::new(&within).ok()?;
    let factor_inverse = lower_inverse(cholesky.l());
    let middle = factor_inverse
        .multiply(&between)
        .ok()?
        .multiply(&factor_inverse.transpose())
        .ok()?;
    // Symmetrise against rounding before the symmetric eigensolver.
    let middle = Matrix::from_fn(p, p, |i, j| 0.5 * (middle[(i, j)] + middle[(j, i)]));
    let eigen = SymmetricEigen::new(&middle).ok()?;

    let keep = (groups_count - 1).min(p);
    let mut eigenvalues = Vec::with_capacity(keep);
    let mut axes = Vec::with_capacity(keep);
    for rank in 0..keep {
        // Eigenvalues are in increasing order; take the largest ones first.
        let source = eigen.values.len() - 1 - rank;
        eigenvalues.push(eigen.values[source]);
        let u: Vec<f64> = eigen.vectors.column(source).to_vec();
        let mut axis = factor_inverse.transpose().multiply_vector(&u).ok()?;
        // Normalise so the within-group variance of the scores is one.
        let within_ref = &within;
        let terms: Vec<f64> = axis
            .iter()
            .enumerate()
            .flat_map(|(i, &a_i)| {
                axis.iter()
                    .enumerate()
                    .map(move |(j, &a_j)| a_i * (*within_ref)[(i, j)] * a_j)
            })
            .collect();
        let norm = sum(&terms);
        if !norm.is_finite() || norm.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) {
            return None;
        }
        let scale = 1.0 / norm.sqrt();
        axis.iter_mut().for_each(|value| *value *= scale);
        // Sign convention: the largest-absolute coefficient is positive.
        let largest = axis.iter().copied().enumerate().max_by(|a, b| {
            a.1.abs()
                .partial_cmp(&b.1.abs())
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        if let Some((_, value)) = largest
            && value < 0.0
        {
            axis.iter_mut().for_each(|value| *value = -*value);
        }
        axes.push(axis);
    }

    // Classification by Mahalanobis distance to the group means, with priors:
    // (x - mu)' S_W^-1 (x - mu) is the squared norm of L^-1 (x - mu).
    let predicted = rows
        .iter()
        .map(|row| {
            let mut best = 0usize;
            let mut best_score = f64::NEG_INFINITY;
            for g in 0..groups_count {
                let diff: Vec<f64> = (0..p).map(|k| row[k] - means[g][k]).collect();
                let whitened = factor_inverse.multiply_vector(&diff).ok();
                let quad = whitened.map_or(f64::INFINITY, |w| {
                    let squares: Vec<f64> = w.iter().map(|value| value * value).collect();
                    sum(&squares)
                });
                let score = -0.5 * quad + libm::log(prior[g]);
                if score > best_score {
                    best_score = score;
                    best = g;
                }
            }
            best
        })
        .collect();

    Some(Lda {
        priors: prior,
        means,
        eigenvalues,
        axes,
        predicted,
    })
}
