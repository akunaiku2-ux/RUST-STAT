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

/// Weighted mean of a set of rows.
fn mean(rows: &[Vec<f64>]) -> Vec<f64> {
    let p = rows[0].len();
    let mut out = vec![0.0; p];
    for row in rows {
        for (k, &x) in row.iter().enumerate() {
            out[k] += x;
        }
    }
    let n = rows.len() as f64;
    out.iter_mut().for_each(|value| *value /= n);
    out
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
                .filter(|(_, &code)| code == g)
                .map(|(row, _)| row.clone())
                .collect()
        })
        .collect();
    let means: Vec<Vec<f64>> = by_group.iter().map(|rows| mean(rows)).collect();
    let prior: Vec<f64> = match priors {
        Priors::Proportional => by_group.iter().map(|rows| rows.len() as f64 / n as f64).collect(),
        Priors::Equal => vec![1.0 / groups_count as f64; groups_count],
    };

    // Pooled within-group covariance with divisor N - G.
    let mut within = Matrix::zeros(p, p);
    for (g, group_rows) in by_group.iter().enumerate() {
        for row in group_rows {
            for i in 0..p {
                let diff_i = row[i] - means[g][i];
                for j in 0..p {
                    within[(i, j)] += diff_i * (row[j] - means[g][j]);
                }
            }
        }
    }
    let divisor = (n - groups_count) as f64;
    let within = Matrix::from_fn(p, p, |i, j| within[(i, j)] / divisor);

    // Prior-weighted between-group matrix.
    let grand: Vec<f64> = (0..p)
        .map(|k| sum(&prior.iter().zip(&means).map(|(&w, mean)| w * mean[k]).collect::<Vec<_>>()))
        .collect();
    let mut between = Matrix::zeros(p, p);
    for g in 0..groups_count {
        for i in 0..p {
            let diff_i = means[g][i] - grand[i];
            for j in 0..p {
                between[(i, j)] += prior[g] * diff_i * (means[g][j] - grand[j]);
            }
        }
    }

    // Canonical roots via the Cholesky factor of the within-group covariance.
    let cholesky = Cholesky::new(&within).ok()?;
    let factor = cholesky.l().clone();
    let factor_inverse = cholesky.inverse().ok()?;
    let middle = factor_inverse
        .multiply(&between)
        .ok()?
        .multiply(&factor_inverse.transpose())
        .ok()?;
    // Symmetrise against rounding before the symmetric eigensolver.
    let middle = Matrix::from_fn(p, p, |i, j| 0.5 * (middle[(i, j)] + middle[(j, i)]));
    let eigen = SymmetricEigen::new(&middle).ok()?;

    let keep = groups_count.min(p + 1) - 1;
    let mut eigenvalues = Vec::with_capacity(keep);
    let mut axes = Vec::with_capacity(keep);
    for rank in (0..keep).rev() {
        eigenvalues.push(eigen.values[rank]);
        let u: Vec<f64> = eigen.vectors.column(rank).to_vec();
        let mut axis = factor_inverse.transpose().multiply_vector(&u).ok()?;
        // Normalise so the within-group variance of the scores is one.
        let mut norm = 0.0;
        for i in 0..p {
            for j in 0..p {
                norm += axis[i] * within[(i, j)] * axis[j];
            }
        }
        if !(norm > 0.0) || !norm.is_finite() {
            return None;
        }
        let scale = 1.0 / norm.sqrt();
        axis.iter_mut().for_each(|value| *value *= scale);
        // Sign convention: the largest-absolute coefficient is positive.
        let largest = axis
            .iter()
            .copied()
            .enumerate()
            .max_by(|a, b| a.1.abs().partial_cmp(&b.1.abs()).unwrap_or(std::cmp::Ordering::Equal));
        if let Some((_, value)) = largest
            && value < 0.0
        {
            axis.iter_mut().for_each(|value| *value = -*value);
        }
        axes.push(axis);
    }

    // Classification by Mahalanobis distance to the group means, with priors.
    let inverse = factor_inverse.transpose().multiply(&factor_inverse).ok()?;
    let predicted = rows
        .iter()
        .map(|row| {
            let mut best = 0usize;
            let mut best_score = f64::NEG_INFINITY;
            for g in 0..groups_count {
                let diff: Vec<f64> = (0..p).map(|k| row[k] - means[g][k]).collect();
                let mut quad = 0.0;
                for i in 0..p {
                    for j in 0..p {
                        quad += diff[i] * inverse[(i, j)] * diff[j];
                    }
                }
                let score = -0.5 * quad + prior[g].ln();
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
