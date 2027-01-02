//! Item response theory core computation: Rasch, two-parameter logistic, and
//! graded response models fitted by marginal maximum likelihood (EM with
//! Gauss-Hermite quadrature over a standard normal latent distribution).
//! Specification: `docs/literature/irt.md`.

use std::collections::BTreeMap;

use stat_linalg::{Cholesky, Matrix, SymmetricEigen};

/// Quadrature nodes for the latent distribution.
const QUAD_NODES: usize = 21;
/// EM cycles before giving up.
const EM_MAX: usize = 500;
/// Fisher-scoring steps per item per M-step.
const M_MAX: usize = 50;

/// Logistic function, stable in both tails.
fn logistic(z: f64) -> f64 {
    if z >= 0.0 {
        1.0 / (1.0 + libm::exp(-z))
    } else {
        let e = libm::exp(z);
        e / (1.0 + e)
    }
}

/// Nodes and weights of the 21-point Gauss-Hermite rule for the standard
/// normal distribution, by the Golub-Welsch algorithm: the eigenvalues of
/// the symmetric tridiagonal Jacobi matrix (zero diagonal, off-diagonals
/// sqrt(1), sqrt(2), ..., sqrt(n - 1)) are the nodes, and the squared first
/// components of its eigenvectors are the weights (they sum to 1).
fn quadrature() -> Option<(Vec<f64>, Vec<f64>)> {
    let n = QUAD_NODES;
    let jacobi = Matrix::from_fn(n, n, |i, j| {
        if i.abs_diff(j) == 1 {
            ((i.min(j) + 1) as f64).sqrt()
        } else {
            0.0
        }
    });
    let eigen = SymmetricEigen::new(&jacobi).ok()?;
    let mut weights = vec![0.0; n];
    for (q, weight) in weights.iter_mut().enumerate() {
        let first = eigen.vectors.column(q)[0];
        *weight = first * first;
    }
    Some((eigen.values, weights))
}

/// Category probabilities of one item at the quadrature nodes: row q holds
/// the K category probabilities at node q, from the cumulative curves
/// C_k(theta) = logistic(a (theta - b_k)) with C_0 = 1 and C_K = 0.
fn category_probabilities(nodes: &[f64], discrimination: f64, thresholds: &[f64]) -> Vec<Vec<f64>> {
    let categories = thresholds.len() + 1;
    nodes
        .iter()
        .map(|&theta| {
            let mut cumulative = vec![1.0];
            cumulative.extend(
                thresholds
                    .iter()
                    .map(|&b| logistic(discrimination * (theta - b))),
            );
            cumulative.push(0.0);
            (0..categories)
                .map(|c| cumulative[c] - cumulative[c + 1])
                .collect()
        })
        .collect()
}

/// Expected complete-data log-likelihood of one item.
fn item_expected_log_likelihood(counts: &[Vec<f64>], probabilities: &[Vec<f64>]) -> f64 {
    let mut total = 0.0;
    for (row_counts, row_probabilities) in counts.iter().zip(probabilities) {
        for (&count, &probability) in row_counts.iter().zip(row_probabilities) {
            if count == 0.0 {
                continue;
            }
            if probability <= 0.0 {
                return f64::NEG_INFINITY;
            }
            total += count * libm::log(probability);
        }
    }
    total
}

/// Newton direction from the Fisher information of one item, with a ridge
/// escalated until the information matrix factorises. Returns `None` when
/// no ridge works.
fn fisher_direction(information: &Matrix, gradient: &[f64]) -> Option<Vec<f64>> {
    let dim = gradient.len();
    let trace: f64 = (0..dim).map(|i| information[(i, i)]).sum();
    let scale = trace / dim.max(1) as f64;
    for multiplier in [0.0, 1e-8, 1e-6, 1e-4, 1e-2] {
        let adjusted = Matrix::from_fn(dim, dim, |i, j| {
            let ridge = if i == j { multiplier * scale } else { 0.0 };
            information[(i, j)] + ridge
        });
        if let Ok(factor) = Cholesky::new(&adjusted)
            && let Ok(direction) = factor.solve(gradient)
        {
            return Some(direction);
        }
    }
    None
}

/// Gradient and Fisher information of one item at the current parameters.
/// The parameter vector is the discrimination (when free) followed by the
/// thresholds; `counts[q][c]` is the expected number of category-c answers
/// at node q.
fn item_gradient_information(
    nodes: &[f64],
    counts: &[Vec<f64>],
    discrimination: f64,
    thresholds: &[f64],
    free_discrimination: bool,
) -> (Vec<f64>, Matrix) {
    let categories = thresholds.len() + 1;
    let m = thresholds.len();
    let dim = m + usize::from(free_discrimination);
    let probabilities = category_probabilities(nodes, discrimination, thresholds);
    let mut gradient = vec![0.0; dim];
    let mut information = Matrix::zeros(dim, dim);
    let offset = usize::from(free_discrimination);
    for q in 0..nodes.len() {
        let theta = nodes[q];
        let node_total: f64 = counts[q].iter().sum();
        // cum_ext[k] for k = 0..=K: 1, logistic curves, 0. Its factors
        // dc[k] = C_k (1 - C_k) vanish at both ends.
        let mut dc = vec![0.0; categories + 1];
        let mut cumulative = 0.0;
        for (i, &probability) in probabilities[q].iter().enumerate() {
            cumulative += probability;
            if i < m {
                dc[i + 1] = cumulative * (1.0 - cumulative);
            }
        }
        // Derivatives of the category probabilities.
        let mut derivatives: Vec<Vec<f64>> = vec![vec![0.0; dim]; categories];
        for c in 0..categories {
            if free_discrimination {
                derivatives[c][0] = theta * (dc[c] - dc[c + 1]);
            }
            for j in 1..=m {
                let at_left = if j == c { -discrimination * dc[c] } else { 0.0 };
                let at_right = if j == c + 1 {
                    discrimination * dc[c + 1]
                } else {
                    0.0
                };
                derivatives[c][offset + j - 1] = at_left + at_right;
            }
        }
        for c in 0..categories {
            let probability = probabilities[q][c];
            if probability <= 0.0 {
                continue;
            }
            let weight = counts[q][c] / probability;
            for d in 0..dim {
                gradient[d] += weight * derivatives[c][d];
                for e in d..dim {
                    let term = node_total * derivatives[c][d] * derivatives[c][e]
                        / probability.max(f64::MIN_POSITIVE);
                    information[(d, e)] += term;
                    if e != d {
                        information[(e, d)] += term;
                    }
                }
            }
        }
    }
    (gradient, information)
}

/// One M-step for an item: Fisher scoring with step halving on the expected
/// complete-data log-likelihood.
fn m_step_item(
    nodes: &[f64],
    counts: &[Vec<f64>],
    discrimination: &mut f64,
    thresholds: &mut [f64],
    free_discrimination: bool,
) {
    let mut current = item_expected_log_likelihood(
        counts,
        &category_probabilities(nodes, *discrimination, thresholds),
    );
    for _ in 0..M_MAX {
        let (gradient, information) = item_gradient_information(
            nodes,
            counts,
            *discrimination,
            thresholds,
            free_discrimination,
        );
        let Some(direction) = fisher_direction(&information, &gradient) else {
            break;
        };
        let mut scale = 1.0;
        let mut accepted: Option<(f64, Vec<f64>, f64)> = None;
        for _ in 0..31 {
            let candidate_a = if free_discrimination {
                *discrimination + scale * direction[0]
            } else {
                *discrimination
            };
            if free_discrimination && candidate_a <= 0.0 {
                scale *= 0.5;
                continue;
            }
            let offset = usize::from(free_discrimination);
            let candidate_b: Vec<f64> = thresholds
                .iter()
                .enumerate()
                .map(|(j, &b)| b + scale * direction[offset + j])
                .collect();
            let value = item_expected_log_likelihood(
                counts,
                &category_probabilities(nodes, candidate_a, &candidate_b),
            );
            if value.is_finite() && value >= current - 1e-12 {
                accepted = Some((candidate_a, candidate_b, value));
                break;
            }
            scale *= 0.5;
        }
        let Some((next_a, next_b, value)) = accepted else {
            break;
        };
        let largest = direction
            .iter()
            .copied()
            .map(|d| (scale * d).abs())
            .fold(0.0, f64::max);
        *discrimination = next_a;
        thresholds.copy_from_slice(&next_b);
        current = value;
        if largest < 1e-10 {
            break;
        }
    }
}

/// One fitted item response model.
struct Fit {
    discriminations: Vec<f64>,
    thresholds: Vec<Vec<f64>>,
    log_likelihood: f64,
    iterations: usize,
    converged: bool,
    abilities: Vec<f64>,
    ability_sds: Vec<f64>,
}

/// Posterior weights of the patterns at the nodes, and the marginal
/// log-likelihood.
fn posteriors(
    patterns: &[Vec<usize>],
    counts: &[usize],
    nodes: &[f64],
    weights: &[f64],
    discriminations: &[f64],
    thresholds: &[Vec<f64>],
) -> (Vec<Vec<f64>>, f64) {
    let item_probabilities: Vec<Vec<Vec<f64>>> = discriminations
        .iter()
        .zip(thresholds)
        .map(|(&a, b)| category_probabilities(nodes, a, b))
        .collect();
    let mut all_posteriors = Vec::with_capacity(patterns.len());
    let mut log_likelihood = 0.0;
    for (pattern_index, pattern) in patterns.iter().enumerate() {
        let logs: Vec<f64> = nodes
            .iter()
            .enumerate()
            .map(|(q, _)| {
                pattern
                    .iter()
                    .enumerate()
                    .map(|(i, &code)| {
                        let p = item_probabilities[i][q][code];
                        if p > 0.0 {
                            libm::log(p)
                        } else {
                            f64::NEG_INFINITY
                        }
                    })
                    .sum()
            })
            .collect();
        let peak = logs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let scaled: Vec<f64> = logs.iter().map(|log| libm::exp(log - peak)).collect();
        let weighted: Vec<f64> = scaled
            .iter()
            .zip(weights)
            .map(|(&value, &weight)| value * weight)
            .collect();
        let total: f64 = weighted.iter().sum();
        if total > 0.0 && peak.is_finite() {
            log_likelihood += counts[pattern_index] as f64 * (peak + libm::log(total));
            all_posteriors.push(weighted.iter().map(|value| value / total).collect());
        } else {
            log_likelihood = f64::NEG_INFINITY;
            all_posteriors.push(weights.to_vec());
        }
    }
    (all_posteriors, log_likelihood)
}

/// Marginal maximum likelihood by EM for coded response rows (persons
/// by items, codes 0..K_i - 1). `free_discrimination` is false for Rasch.
fn fit_model(rows: &[Vec<f64>], free_discrimination: bool) -> Option<Fit> {
    if rows.is_empty() || rows[0].is_empty() {
        return None;
    }
    let items = rows[0].len();
    // Validate codes and count categories per item.
    let mut categories = vec![0usize; items];
    let mut codes: Vec<Vec<usize>> = Vec::with_capacity(rows.len());
    for row in rows {
        if row.len() != items {
            return None;
        }
        let mut coded = Vec::with_capacity(items);
        for (i, &value) in row.iter().enumerate() {
            if !value.is_finite() || value.fract() != 0.0 || value < 0.0 || value > 1e9 {
                return None;
            }
            let code = value as usize;
            categories[i] = categories[i].max(code + 1);
            coded.push(code);
        }
        codes.push(coded);
    }
    for i in 0..items {
        let distinct: std::collections::BTreeSet<usize> = codes.iter().map(|row| row[i]).collect();
        if distinct.len() < 2 || distinct.len() != categories[i] {
            return None;
        }
        if distinct.iter().next() != Some(&0) {
            return None;
        }
    }
    // Aggregate identical response patterns.
    let mut aggregated: BTreeMap<Vec<usize>, usize> = BTreeMap::new();
    for code in &codes {
        *aggregated.entry(code.clone()).or_insert(0) += 1;
    }
    let patterns: Vec<Vec<usize>> = aggregated.keys().cloned().collect();
    let counts: Vec<usize> = aggregated.values().copied().collect();
    let pattern_index: BTreeMap<&Vec<usize>, usize> = patterns
        .iter()
        .enumerate()
        .map(|(index, pattern)| (pattern, index))
        .collect();

    let (nodes, weights) = quadrature()?;
    let total_persons: usize = counts.iter().sum();
    // Initial thresholds from the marginal cumulative proportions.
    let mut discriminations = vec![1.0; items];
    let mut thresholds: Vec<Vec<f64>> = Vec::with_capacity(items);
    for i in 0..items {
        let mut item_thresholds = Vec::with_capacity(categories[i] - 1);
        for k in 1..categories[i] {
            let at_least: usize = patterns
                .iter()
                .zip(&counts)
                .filter(|(pattern, _)| pattern[i] >= k)
                .map(|(_, &count)| count)
                .sum();
            let proportion = (at_least as f64 / total_persons as f64).clamp(0.001, 0.999);
            item_thresholds.push(-libm::log(proportion / (1.0 - proportion)));
        }
        thresholds.push(item_thresholds);
    }

    let mut iterations = 0;
    let mut converged = false;
    let mut previous: Option<f64> = None;
    for _ in 0..EM_MAX {
        iterations += 1;
        let (pattern_posteriors, next_ll) = posteriors(
            &patterns,
            &counts,
            &nodes,
            &weights,
            &discriminations,
            &thresholds,
        );
        let change = previous.map_or(f64::INFINITY, |old| (next_ll - old).abs());
        previous = Some(next_ll);
        if change <= 1e-10 * (1.0 + next_ll.abs()) {
            converged = true;
            break;
        }
        // M-step: expected counts per item, node, and category.
        for i in 0..items {
            let mut item_counts = vec![vec![0.0; categories[i]]; nodes.len()];
            for (pattern_index, pattern) in patterns.iter().enumerate() {
                let weight = counts[pattern_index] as f64;
                for (q, row) in item_counts.iter_mut().enumerate() {
                    row[pattern[i]] += weight * pattern_posteriors[pattern_index][q];
                }
            }
            m_step_item(
                &nodes,
                &item_counts,
                &mut discriminations[i],
                &mut thresholds[i],
                free_discrimination,
            );
        }
    }
    let (pattern_posteriors, final_ll) = posteriors(
        &patterns,
        &counts,
        &nodes,
        &weights,
        &discriminations,
        &thresholds,
    );
    if !final_ll.is_finite() {
        return None;
    }
    let log_likelihood = final_ll;
    let mut abilities = vec![0.0; codes.len()];
    let mut ability_sds = vec![0.0; codes.len()];
    for (row_index, code) in codes.iter().enumerate() {
        let posterior = &pattern_posteriors[pattern_index[code]];
        let mean: f64 = posterior
            .iter()
            .zip(&nodes)
            .map(|(&weight, &node)| weight * node)
            .sum();
        let second: f64 = posterior
            .iter()
            .zip(&nodes)
            .map(|(&weight, &node)| weight * node * node)
            .sum();
        abilities[row_index] = mean;
        ability_sds[row_index] = (second - mean * mean).max(0.0).sqrt();
    }
    Some(Fit {
        discriminations,
        thresholds,
        log_likelihood,
        iterations,
        converged,
        abilities,
        ability_sds,
    })
}

/// One fitted binary item response model (Rasch or two-parameter logistic).
pub struct BinaryFit {
    /// Item discriminations (all 1 for the Rasch model).
    pub discriminations: Vec<f64>,
    /// Item difficulties.
    pub difficulties: Vec<f64>,
    /// Marginal log-likelihood at the solution.
    pub log_likelihood: f64,
    /// EM cycles run.
    pub iterations: usize,
    /// Whether the log-likelihood change met the tolerance.
    pub converged: bool,
    /// Expected a posteriori ability of every row.
    pub abilities: Vec<f64>,
    /// Posterior standard deviation of every row.
    pub ability_sds: Vec<f64>,
}

/// Rasch model fit of coded 0/1 response rows (persons by items), or `None`
/// when a value is not 0 or 1, an item does not vary, or there are no rows.
pub fn rasch(rows: &[Vec<f64>]) -> Option<BinaryFit> {
    binary_fit(rows, false)
}

/// Two-parameter logistic model fit of coded 0/1 response rows, or `None`
/// under the conditions of [`rasch`].
pub fn two_pl(rows: &[Vec<f64>]) -> Option<BinaryFit> {
    binary_fit(rows, true)
}

fn binary_fit(rows: &[Vec<f64>], free_discrimination: bool) -> Option<BinaryFit> {
    if rows
        .iter()
        .any(|row| row.iter().any(|&value| value != 0.0 && value != 1.0))
    {
        return None;
    }
    let fit = fit_model(rows, free_discrimination)?;
    Some(BinaryFit {
        discriminations: fit.discriminations,
        difficulties: fit
            .thresholds
            .iter()
            .map(|thresholds| *thresholds.first().unwrap_or(&0.0))
            .collect(),
        log_likelihood: fit.log_likelihood,
        iterations: fit.iterations,
        converged: fit.converged,
        abilities: fit.abilities,
        ability_sds: fit.ability_sds,
    })
}

/// One fitted graded response model.
pub struct GradedFit {
    /// Item discriminations.
    pub discriminations: Vec<f64>,
    /// Ordered category thresholds per item.
    pub thresholds: Vec<Vec<f64>>,
    /// Marginal log-likelihood at the solution.
    pub log_likelihood: f64,
    /// EM cycles run.
    pub iterations: usize,
    /// Whether the log-likelihood change met the tolerance.
    pub converged: bool,
    /// Expected a posteriori ability of every row.
    pub abilities: Vec<f64>,
    /// Posterior standard deviation of every row.
    pub ability_sds: Vec<f64>,
}

/// Graded response model fit of coded response rows (persons by items,
/// codes 0, 1, 2, ...), or `None` when a code is negative or non-integer,
/// an item has a single category or a missing intermediate category, or
/// there are no rows.
pub fn graded_response(rows: &[Vec<f64>]) -> Option<GradedFit> {
    let fit = fit_model(rows, true)?;
    Some(GradedFit {
        discriminations: fit.discriminations,
        thresholds: fit.thresholds,
        log_likelihood: fit.log_likelihood,
        iterations: fit.iterations,
        converged: fit.converged,
        abilities: fit.abilities,
        ability_sds: fit.ability_sds,
    })
}
