//! Latent class analysis core computation: finite-mixture model for
//! categorical item responses, fitted by EM from multiple seeded starts.
//! Specification: `docs/literature/lca.md`.

use std::collections::BTreeMap;

/// Random starts per fit; the best log-likelihood wins.
const STARTS: usize = 20;
/// EM cycles per start before giving up.
const EM_MAX: usize = 1000;
/// Seed of the deterministic start stream.
const SEED: u64 = 20261223;

/// SplitMix64 generator; the stream is part of the specification, so a fit
/// is reproducible for a given data set and class count.
struct SplitMix64 {
    x: u64,
}

impl SplitMix64 {
    fn new(seed: u64) -> Self {
        Self { x: seed }
    }

    fn next_u64(&mut self) -> u64 {
        self.x = self.x.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.x;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn rand01(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * (1.0 / 9_007_199_254_740_992.0)
    }
}

/// One EM run from a seeded start.
struct Run {
    prevalence: Vec<f64>,
    theta: Vec<Vec<Vec<f64>>>,
    log_likelihood: f64,
    iterations: usize,
    converged: bool,
}

/// Posterior class probabilities of the patterns and the log-likelihood.
fn posteriors(
    patterns: &[Vec<usize>],
    counts: &[usize],
    prevalence: &[f64],
    theta: &[Vec<Vec<f64>>],
) -> (Vec<Vec<f64>>, f64) {
    let classes = prevalence.len();
    let mut all_posteriors = Vec::with_capacity(patterns.len());
    let mut log_likelihood = 0.0;
    for (pattern_index, pattern) in patterns.iter().enumerate() {
        let logs: Vec<f64> = (0..classes)
            .map(|c| {
                let mut value = libm::log(prevalence[c].max(1e-300));
                for (i, &code) in pattern.iter().enumerate() {
                    value += libm::log(theta[c][i][code].max(1e-300));
                }
                value
            })
            .collect();
        let peak = logs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let scaled: Vec<f64> = logs.iter().map(|log| libm::exp(log - peak)).collect();
        let total: f64 = scaled.iter().sum();
        if total > 0.0 && peak.is_finite() {
            log_likelihood += counts[pattern_index] as f64 * (peak + libm::log(total));
            all_posteriors.push(scaled.iter().map(|value| value / total).collect());
        } else {
            log_likelihood = f64::NEG_INFINITY;
            all_posteriors.push(vec![1.0 / classes as f64; classes]);
        }
    }
    (all_posteriors, log_likelihood)
}

/// One EM run: seeded initial values, then alternating posterior
/// expectations and weighted-proportion updates.
fn em_run(
    patterns: &[Vec<usize>],
    counts: &[usize],
    categories: &[usize],
    classes: usize,
    rng: &mut SplitMix64,
) -> Run {
    let items = categories.len();
    let total_persons: usize = counts.iter().sum();
    let mut prevalence: Vec<f64> = (0..classes).map(|_| rng.rand01() + 0.05).collect();
    let prevalence_total: f64 = prevalence.iter().sum();
    for value in &mut prevalence {
        *value /= prevalence_total;
    }
    let mut theta: Vec<Vec<Vec<f64>>> = Vec::with_capacity(classes);
    for _ in 0..classes {
        let mut item_theta: Vec<Vec<f64>> = Vec::with_capacity(items);
        for &k in categories {
            let mut values: Vec<f64> = (0..k).map(|_| rng.rand01() + 0.05).collect();
            let sum: f64 = values.iter().sum();
            for value in &mut values {
                *value /= sum;
            }
            item_theta.push(values);
        }
        theta.push(item_theta);
    }

    let mut iterations = 0;
    let mut converged = false;
    let mut previous: Option<f64> = None;
    for _ in 0..EM_MAX {
        iterations += 1;
        let (pattern_posteriors, next_ll) = posteriors(patterns, counts, &prevalence, &theta);
        let change = previous.map_or(f64::INFINITY, |old| (next_ll - old).abs());
        previous = Some(next_ll);
        if change <= 1e-10 * (1.0 + next_ll.abs()) {
            converged = true;
            break;
        }
        // M-step: class masses, prevalences, weighted proportions.
        let mut masses = vec![0.0; classes];
        for (pattern_index, posterior) in pattern_posteriors.iter().enumerate() {
            let weight = counts[pattern_index] as f64;
            for (c, &responsibility) in posterior.iter().enumerate() {
                masses[c] += weight * responsibility;
            }
        }
        for c in 0..classes {
            prevalence[c] = masses[c] / total_persons as f64;
        }
        for c in 0..classes {
            if masses[c] <= 0.0 {
                continue;
            }
            for i in 0..items {
                let mut values = vec![0.0; categories[i]];
                for (pattern_index, pattern) in patterns.iter().enumerate() {
                    values[pattern[i]] +=
                        counts[pattern_index] as f64 * pattern_posteriors[pattern_index][c];
                }
                for value in &mut values {
                    *value /= masses[c];
                }
                theta[c][i] = values;
            }
        }
    }
    let (_, log_likelihood) = posteriors(patterns, counts, &prevalence, &theta);
    Run {
        prevalence,
        theta,
        log_likelihood,
        iterations,
        converged,
    }
}

/// One fitted latent class model.
pub struct LatentClassFit {
    /// Class prevalences, in decreasing order.
    pub prevalence: Vec<f64>,
    /// Response probabilities: theta[class][item][category].
    pub theta: Vec<Vec<Vec<f64>>>,
    /// Log-likelihood at the solution.
    pub log_likelihood: f64,
    /// EM cycles of the winning start.
    pub iterations: usize,
    /// Whether the winning start met the tolerance.
    pub converged: bool,
    /// Posterior class probabilities of every row, classes in the same
    /// order as `prevalence`.
    pub posteriors: Vec<Vec<f64>>,
}

/// Latent class fit of coded response rows (persons by items, codes
/// 0, 1, 2, ...) with `classes` classes, or `None` when a code is negative
/// or non-integer, an item has a single category or a missing intermediate
/// category, there are no rows, or `classes` is zero.
pub fn latent_class(rows: &[Vec<f64>], classes: usize) -> Option<LatentClassFit> {
    if classes == 0 || rows.is_empty() || rows[0].is_empty() {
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
        let distinct: std::collections::BTreeSet<usize> =
            codes.iter().map(|row| row[i]).collect();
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

    let mut rng = SplitMix64::new(SEED);
    let mut best: Option<Run> = None;
    for _ in 0..STARTS {
        let run = em_run(&patterns, &counts, &categories, classes, &mut rng);
        if best
            .as_ref()
            .is_none_or(|current| run.log_likelihood > current.log_likelihood)
        {
            best = Some(run);
        }
    }
    let best = best?;
    if !best.log_likelihood.is_finite() {
        return None;
    }
    // Order classes by decreasing prevalence (stable for ties).
    let mut order: Vec<usize> = (0..classes).collect();
    order.sort_by(|&a, &b| best.prevalence[b].total_cmp(&best.prevalence[a]));
    let prevalence: Vec<f64> = order.iter().map(|&c| best.prevalence[c]).collect();
    let theta: Vec<Vec<Vec<f64>>> = order.iter().map(|&c| best.theta[c].clone()).collect();
    let (pattern_posteriors, _) = posteriors(&patterns, &counts, &prevalence, &theta);
    let posteriors: Vec<Vec<f64>> = codes
        .iter()
        .map(|code| pattern_posteriors[pattern_index[code]].clone())
        .collect();
    Some(LatentClassFit {
        prevalence,
        theta,
        log_likelihood: best.log_likelihood,
        iterations: best.iterations,
        converged: best.converged,
        posteriors,
    })
}
