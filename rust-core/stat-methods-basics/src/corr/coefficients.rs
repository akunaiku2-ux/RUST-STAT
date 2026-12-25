//! The correlation coefficients of `general.corr` on complete samples. Specification:
//! `docs/literature/corr.md`.

use std::collections::BTreeMap;

use stat_linalg::{Matrix, least_squares};
use stat_math::distribution::{Beta, Continuous, Normal, StudentT};
use stat_math::summation::{dot, sum};

use crate::nonpar::{average_ranks, doubled};

/// The most counted state updates for an exact permutation distribution (shared with C-107).
const WORK: u64 = 40_000_000;

/// The most cases for the exact Spearman permutation distribution.
const EXACT_SPEARMAN_MAX: usize = 12;

/// The most cases for the exact Kendall distribution (R's exact range).
const EXACT_KENDALL_MAX: usize = 50;

/// Whether every value is the same (never called on an empty slice).
fn constant(values: &[f64]) -> bool {
    values.iter().all(|&value| value == values[0])
}

/// Pearson's r of two complete samples of equal length; `NaN` when either is constant.
fn correlation(first: &[f64], second: &[f64]) -> f64 {
    if first.len() < 2 || constant(first) || constant(second) {
        return f64::NAN;
    }
    let n = first.len() as f64;
    let mean_first = sum(first) / n;
    let mean_second = sum(second) / n;
    let dev_first: Vec<f64> = first.iter().map(|x| x - mean_first).collect();
    let dev_second: Vec<f64> = second.iter().map(|y| y - mean_second).collect();
    let sxy = dot(&dev_first, &dev_second);
    let sxx = dot(&dev_first, &dev_first);
    let syy = dot(&dev_second, &dev_second);
    if sxx <= 0.0 || syy <= 0.0 {
        return f64::NAN;
    }
    (sxy / (sxx * syy).sqrt()).clamp(-1.0, 1.0)
}

/// The t statistic and two-sided p-value of a correlation with `df` degrees of freedom;
/// `1 - r^2` is formed as `(1 - r)(1 + r)` so that near-perfect correlations stay accurate.
fn t_test(r: f64, df: f64) -> (f64, f64) {
    let df_ok = df > 0.0;
    if r.is_nan() || !df_ok {
        return (f64::NAN, f64::NAN);
    }
    let t = r * (df / ((1.0 - r) * (1.0 + r))).sqrt();
    let p = StudentT::new(df).map_or(f64::NAN, |law| law.two_sided(t));
    (t, p)
}

/// The Fisher-z interval of a correlation with the given variance on the z scale at the
/// given outside probability `alpha`; `NaN` bounds when the variance is unusable.
pub(crate) fn fisher_interval(r: f64, variance_z: f64, alpha: f64) -> (f64, f64) {
    let variance_ok = variance_z > 0.0 && variance_z.is_finite();
    if r.is_nan() || !variance_ok {
        return (f64::NAN, f64::NAN);
    }
    let reach = Normal::standard().upper_quantile(alpha / 2.0) * variance_z.sqrt();
    let centre = libm::atanh(r);
    (libm::tanh(centre - reach), libm::tanh(centre + reach))
}

/// Pearson's product-moment correlation, its t test included.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pearson {
    /// The correlation coefficient.
    pub r: f64,
    /// The t statistic; infinite at a perfect correlation.
    pub t: f64,
    /// Degrees of freedom, n - 2.
    pub df: f64,
    /// The two-sided p-value.
    pub p: f64,
}

/// Pearson's correlation of two complete samples.
pub fn pearson(first: &[f64], second: &[f64]) -> Pearson {
    let r = correlation(first, second);
    let df = first.len().saturating_sub(2) as f64;
    let (t, p) = t_test(r, df);
    Pearson { r, t, df, p }
}

/// Spearman's rank correlation with its approximations and, when requested and feasible,
/// the exact permutation p-value.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spearman {
    /// The rank correlation (Pearson on average ranks).
    pub rho: f64,
    /// The t statistic of the t approximation.
    pub t: f64,
    /// Degrees of freedom of the t approximation, n - 2.
    pub df: f64,
    /// The two-sided p-value of the t approximation.
    pub p_t: f64,
    /// Stata's moment-beta p-value, when that approximation was requested and the fit held.
    pub p_beta: Option<f64>,
    /// The exact two-sided permutation p-value, when requested and counted.
    pub p_exact: Option<f64>,
}

/// Spearman's correlation of two complete samples. `beta` also computes Stata's
/// four-parameter beta approximation; `exact` counts the permutation distribution.
pub fn spearman(first: &[f64], second: &[f64], exact: bool, beta: bool) -> Spearman {
    let ranks_first = average_ranks(first);
    let ranks_second = average_ranks(second);
    let rho = correlation(&ranks_first, &ranks_second);
    let df = first.len().saturating_sub(2) as f64;
    let (t, p_t) = t_test(rho, df);
    let p_beta = if beta {
        beta_moment_p(&ranks_first, &ranks_second)
    } else {
        None
    };
    let p_exact = if exact {
        exact_permutation_p(&ranks_first, &ranks_second)
    } else {
        None
    };
    Spearman {
        rho,
        t,
        df,
        p_t,
        p_beta,
        p_exact,
    }
}

/// Power sums `a_k = sum x_i^k` for k = 2, 3, 4 of centred ranks.
fn power_sums(centred: &[f64]) -> (f64, f64, f64) {
    let square: Vec<f64> = centred.iter().map(|x| x * x).collect();
    let a2 = sum(&square);
    let a3 = sum(&centred
        .iter()
        .zip(&square)
        .map(|(x, s)| x * s)
        .collect::<Vec<f64>>());
    let a4 = sum(&square.iter().map(|s| s * s).collect::<Vec<f64>>());
    (a2, a3, a4)
}

/// Stata's four-parameter beta p-value for Spearman's rho, from the exact permutation
/// moments of `T = sum x_i y_pi(i)` over centred ranks (Lord 1965; Hanson 1991; the moment
/// equations are those of Stuart, Ord & Arnold 1999, collected into power sums as in the
/// specification). `None` when the fit is degenerate.
fn beta_moment_p(ranks_first: &[f64], ranks_second: &[f64]) -> Option<f64> {
    let n = ranks_first.len() as f64;
    if n < 4.0 {
        return None;
    }
    let centred = |ranks: &[f64]| {
        let mean = sum(ranks) / ranks.len() as f64;
        ranks.iter().map(|x| x - mean).collect::<Vec<f64>>()
    };
    let (x, y) = (centred(ranks_first), centred(ranks_second));
    let (a2, a3, a4) = power_sums(&x);
    let (b2, b3, b4) = power_sums(&y);
    if a2 <= 0.0 || b2 <= 0.0 {
        return None;
    }
    let observed = dot(&x, &y);
    let e2 = a2 * b2 / (n - 1.0);
    let e3 = n * a3 * b3 / ((n - 1.0) * (n - 2.0));
    let e4x = (a2 * a2 - 2.0 * a4) / 8.0;
    let e4y = (b2 * b2 - 2.0 * b4) / 8.0;
    let e4 = a4 * b4 / n
        + 4.0 * a4 * b4 / (n * (n - 1.0))
        + 3.0 * (a2 * a2 - a4) * (b2 * b2 - b4) / (n * (n - 1.0))
        + 24.0 * (a4 - a2 * a2 / 2.0) * (b4 - b2 * b2 / 2.0) / (n * (n - 1.0) * (n - 2.0))
        + 576.0 * e4x * e4y / (n * (n - 1.0) * (n - 2.0) * (n - 3.0));
    let sd = e2.sqrt();
    let g3 = e3 / (sd * sd * sd);
    let g4 = e4 / (e2 * e2);
    let shape_sum = 6.0 * (g4 - g3 * g3 - 1.0) / (6.0 + 3.0 * g3 * g3 - 2.0 * g4);
    let shape_ok = shape_sum.is_finite() && shape_sum > 0.0;
    if !shape_ok {
        return None;
    }
    let spread = 1.0
        - 24.0 * (shape_sum + 1.0)
            / ((shape_sum + 2.0) * (shape_sum + 3.0) * g4
                - 3.0 * (shape_sum - 6.0) * (shape_sum + 1.0));
    let spread_ok = (0.0..1.0).contains(&spread);
    if !spread_ok {
        return None;
    }
    let root = spread.sqrt();
    let (lower_shape, upper_shape) = (
        shape_sum * (1.0 - root) / 2.0,
        shape_sum * (1.0 + root) / 2.0,
    );
    let (alpha, beta) = if g3 > 0.0 {
        (lower_shape, upper_shape)
    } else {
        (upper_shape, lower_shape)
    };
    let shapes_ok = alpha > 0.0 && beta > 0.0;
    if !shapes_ok {
        return None;
    }
    let width = (e2 * (alpha + beta + 1.0) / (alpha * beta)).sqrt();
    let (low, high) = (-alpha * width, beta * width);
    let scaled = (observed - low) / (high - low);
    let scaled_ok = (0.0..=1.0).contains(&scaled);
    if !scaled_ok {
        return None;
    }
    let law = Beta::new(alpha, beta).ok()?;
    let p = (2.0 * law.cdf(scaled).min(law.sf(scaled))).min(1.0);
    p.is_finite().then_some(p)
}

/// The exact two-sided permutation p-value of Spearman's rho: assignments of one doubled
/// rank vector to the other, counted by subset dynamic programming. `None` beyond the case
/// cap or the work budget.
fn exact_permutation_p(ranks_first: &[f64], ranks_second: &[f64]) -> Option<f64> {
    let n = ranks_first.len();
    if !(2..=EXACT_SPEARMAN_MAX).contains(&n) {
        return None;
    }
    let a = doubled(ranks_first);
    let b = doubled(ranks_second);
    let sum_a: i64 = a.iter().sum();
    let sum_b: i64 = b.iter().sum();
    let centre = sum_a * sum_b;
    let observed: i64 = a.iter().zip(&b).map(|(x, y)| x * y).sum();
    let reach = (n as i64 * observed - centre).abs();
    let size = 1_usize << n;
    let mut dp: Vec<BTreeMap<i64, u64>> = (0..size).map(|_| BTreeMap::new()).collect();
    dp[0].insert(0, 1);
    let mut work: u64 = 0;
    for mask in 0..size {
        let placed = mask.count_ones() as usize;
        if placed >= n || dp[mask].is_empty() {
            continue;
        }
        let entries: Vec<(i64, u64)> = dp[mask].iter().map(|(&s, &c)| (s, c)).collect();
        for j in 0..n {
            if mask & (1 << j) != 0 {
                continue;
            }
            let step = a[placed] * b[j];
            for &(total, count) in &entries {
                work += 1;
                if work > WORK {
                    return None;
                }
                *dp[mask | (1 << j)].entry(total + step).or_insert(0) += count;
            }
        }
    }
    let full = &dp[size - 1];
    let total: u64 = full.values().sum();
    if total == 0 {
        return None;
    }
    let extreme: u64 = full
        .iter()
        .filter(|&(value, _)| (n as i64 * value - centre).abs() >= reach)
        .map(|(_, count)| *count)
        .sum();
    Some(extreme as f64 / total as f64)
}

/// Sizes of the tie groups (runs of equal values) larger than one.
fn tie_sizes(values: &[f64]) -> Vec<i64> {
    let mut sorted: Vec<f64> = values.to_vec();
    sorted.sort_unstable_by(|x, y| x.total_cmp(y));
    let mut sizes = Vec::new();
    let mut at = 0;
    while at < sorted.len() {
        let mut end = at + 1;
        while end < sorted.len() && sorted[end] == sorted[at] {
            end += 1;
        }
        if end - at > 1 {
            sizes.push((end - at) as i64);
        }
        at = end;
    }
    sizes
}

/// The number of pairs tied in both variables.
fn joint_tie_pairs(first: &[f64], second: &[f64]) -> i64 {
    let mut pairs: Vec<(f64, f64)> = first.iter().copied().zip(second.iter().copied()).collect();
    pairs.sort_unstable_by(|p, q| p.0.total_cmp(&q.0).then_with(|| p.1.total_cmp(&q.1)));
    let mut total = 0_i64;
    let mut at = 0;
    while at < pairs.len() {
        let mut end = at + 1;
        while end < pairs.len() && pairs[end] == pairs[at] {
            end += 1;
        }
        let size = (end - at) as i64;
        total += size * (size - 1) / 2;
        at = end;
    }
    total
}

/// Strict inversions of the slice (pairs `i < j` with `values[i] > values[j]`), counted by
/// merge sort in `O(n log n)` (Knight 1966). The slice ends sorted.
fn inversions(values: &mut [f64], aux: &mut [f64]) -> i64 {
    let n = values.len();
    if n < 2 {
        return 0;
    }
    let mid = n / 2;
    let mut count = inversions(&mut values[..mid], &mut aux[..mid])
        + inversions(&mut values[mid..], &mut aux[mid..]);
    let (mut i, mut j, mut k) = (0_usize, mid, 0_usize);
    while i < mid && j < n {
        if values[j] < values[i] {
            count += (mid - i) as i64;
            aux[k] = values[j];
            j += 1;
        } else {
            aux[k] = values[i];
            i += 1;
        }
        k += 1;
    }
    while i < mid {
        aux[k] = values[i];
        i += 1;
        k += 1;
    }
    while j < n {
        aux[k] = values[j];
        j += 1;
        k += 1;
    }
    values.copy_from_slice(&aux[..n]);
    count
}

/// Kendall's tau-b with its tie-corrected score variance and normal approximation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Kendall {
    /// The score S = C - D.
    pub s: i64,
    /// Tau-b; `NaN` when a denominator factor is zero.
    pub tau_b: f64,
    /// The tie-corrected variance of S under independence.
    pub variance: f64,
    /// The standardized score, with the continuity correction when asked.
    pub z: f64,
    /// The two-sided normal-approximation p-value.
    pub p_normal: f64,
    /// The exact two-sided p-value, when requested, the data are untied and n <= 50.
    pub p_exact: Option<f64>,
}

/// Kendall's tau-b of two complete samples, counted by merge sort.
pub fn kendall_tau_b(first: &[f64], second: &[f64], continuity: bool, exact: bool) -> Kendall {
    let none = Kendall {
        s: 0,
        tau_b: f64::NAN,
        variance: f64::NAN,
        z: f64::NAN,
        p_normal: f64::NAN,
        p_exact: None,
    };
    let n = first.len();
    if n < 2 || second.len() != n {
        return none;
    }
    let mut pairs: Vec<(f64, f64)> = first.iter().copied().zip(second.iter().copied()).collect();
    pairs.sort_unstable_by(|p, q| p.0.total_cmp(&q.0).then_with(|| p.1.total_cmp(&q.1)));
    let mut ys: Vec<f64> = pairs.iter().map(|pair| pair.1).collect();
    let mut aux = vec![0.0; n];
    let discordant = inversions(&mut ys, &mut aux);

    let sizes_first = tie_sizes(first);
    let sizes_second = tie_sizes(second);
    let pairs_tied = |sizes: &[i64]| sizes.iter().map(|t| t * (t - 1) / 2).sum::<i64>();
    let tied_first = pairs_tied(&sizes_first);
    let tied_second = pairs_tied(&sizes_second);
    let tied_y_only = tied_second - joint_tie_pairs(first, second);
    let total_pairs = (n as i64) * (n as i64 - 1) / 2;
    let s = (total_pairs - tied_first - tied_y_only) - 2 * discordant;
    let den_first = total_pairs - tied_first;
    let den_second = total_pairs - tied_second;
    let tau_b = if den_first > 0 && den_second > 0 {
        s as f64 / ((den_first * den_second) as f64).sqrt()
    } else {
        f64::NAN
    };

    let moments = |sizes: &[i64]| -> (f64, f64, f64) {
        (
            sizes
                .iter()
                .map(|&t| {
                    let t = t as f64;
                    t * (t - 1.0) * (2.0 * t + 5.0)
                })
                .sum(),
            sizes
                .iter()
                .map(|&t| {
                    let t = t as f64;
                    t * (t - 1.0) * (t - 2.0)
                })
                .sum(),
            sizes
                .iter()
                .map(|&t| {
                    let t = t as f64;
                    t * (t - 1.0)
                })
                .sum(),
        )
    };
    let (fx1, fx2, fx3) = moments(&sizes_first);
    let (fy1, fy2, fy3) = moments(&sizes_second);
    let nf = n as f64;
    let mut variance = (nf * (nf - 1.0) * (2.0 * nf + 5.0) - fx1 - fy1) / 18.0;
    if n > 2 {
        variance += fx2 * fy2 / (9.0 * nf * (nf - 1.0) * (nf - 2.0));
    }
    variance += fx3 * fy3 / (2.0 * nf * (nf - 1.0));

    let (z, p_normal) = if variance > 0.0 && variance.is_finite() {
        let shrink = if continuity {
            ((s as f64).abs() - 1.0).max(0.0)
        } else {
            (s as f64).abs()
        };
        let z = shrink.copysign(s as f64) / variance.sqrt();
        let p = 2.0 * Normal::standard().sf(z.abs());
        (z, p)
    } else {
        (f64::NAN, f64::NAN)
    };

    let p_exact =
        if exact && sizes_first.is_empty() && sizes_second.is_empty() && n <= EXACT_KENDALL_MAX {
            Some(mahonian_p(n, s))
        } else {
            None
        };
    Kendall {
        s,
        tau_b,
        variance,
        z,
        p_normal,
        p_exact,
    }
}

/// The exact two-sided p-value of Kendall's S for untied data: the Mahonian inversion
/// counts by dynamic programming, judged by `|S|` at least the observed one.
fn mahonian_p(n: usize, observed_s: i64) -> f64 {
    let mut counts = vec![1.0_f64];
    for k in 2..=n {
        let mut next = vec![0.0; counts.len() + k - 1];
        let mut window = 0.0_f64;
        for (at, slot) in next.iter_mut().enumerate() {
            if at < counts.len() {
                window += counts[at];
            }
            if at >= k {
                window -= counts[at - k];
            }
            *slot = window;
        }
        counts = next;
    }
    let total_pairs = (n as i64) * (n as i64 - 1) / 2;
    let total: f64 = counts.iter().sum();
    let extreme: f64 = counts
        .iter()
        .enumerate()
        .filter(|&(inv, _)| (total_pairs - 2 * inv as i64).abs() >= observed_s.abs())
        .map(|(_, &count)| count)
        .sum();
    extreme / total
}

/// The partial correlation of two variables given controls, from QR residuals.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Partial {
    /// The partial correlation; `NaN` when a control explains a variable completely.
    pub r: f64,
    /// The t statistic; infinite at a perfect partial correlation.
    pub t: f64,
    /// Degrees of freedom, n - 2 - g with g the effective number of controls.
    pub df: f64,
    /// The two-sided p-value.
    pub p: f64,
    /// The effective number of controls (design rank beyond the constant).
    pub controls: usize,
}

/// Partial correlation of `first` and `second` given the `controls` samples, through the
/// residuals of least-squares fits on `[1, controls]`.
pub fn partial(first: &[f64], second: &[f64], controls: &[&[f64]]) -> Partial {
    let n = first.len();
    let given = controls.len();
    let df_of = |effective: usize| n as f64 - 2.0 - effective as f64;
    let undefined = |effective: usize| Partial {
        r: f64::NAN,
        t: f64::NAN,
        df: df_of(effective),
        p: f64::NAN,
        controls: effective,
    };
    if n < 2 || second.len() != n || controls.iter().any(|c| c.len() != n) {
        return undefined(given);
    }
    let design = Matrix::from_fn(n, given + 1, |row, col| {
        if col == 0 {
            1.0
        } else {
            controls[col - 1][row]
        }
    });
    let Ok(fit_first) = least_squares(&design, first) else {
        return undefined(given);
    };
    let Ok(fit_second) = least_squares(&design, second) else {
        return undefined(fit_first.rank.saturating_sub(1));
    };
    let effective = fit_first.rank.saturating_sub(1);
    let explained = |values: &[f64], residuals: &[f64]| -> bool {
        let mean = sum(values) / values.len() as f64;
        let centred: Vec<f64> = values.iter().map(|x| x - mean).collect();
        let centred_ss = dot(&centred, &centred);
        let residual_ss = dot(residuals, residuals);
        centred_ss <= 0.0 || residual_ss <= 1e-24 * centred_ss
    };
    if explained(first, &fit_first.residuals) || explained(second, &fit_second.residuals) {
        return undefined(effective);
    }
    let r = correlation(&fit_first.residuals, &fit_second.residuals);
    let df = df_of(effective);
    let (t, p) = t_test(r, df);
    Partial {
        r,
        t,
        df,
        p,
        controls: effective,
    }
}
