//! The correlation coefficients of `general.corr` on complete samples. Specification:
//! `docs/literature/corr.md`.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use stat_linalg::{Matrix, SymmetricEigen, least_squares};
use stat_math::distribution::{Beta, ChiSquared, Continuous, FisherF, Normal, StudentT};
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

/// The semipartial (part) correlation of `first` with `second` given the controls: only
/// `second` is residualized on the controls, and the residuals are correlated with the
/// raw `first` variable.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Semipartial {
    /// The semipartial correlation; `NaN` when a control explains `second` completely.
    pub r: f64,
    /// The t statistic; infinite at a perfect correlation.
    pub t: f64,
    /// Degrees of freedom, n - 2 - g with g the effective number of controls.
    pub df: f64,
    /// The two-sided p-value.
    pub p: f64,
    /// The effective number of controls (design rank beyond the constant).
    pub controls: usize,
}

/// Semipartial correlation of `first` with `second` given the `controls` samples, through
/// the residuals of the least-squares fit of `second` on `[1, controls]`.
pub fn semipartial(first: &[f64], second: &[f64], controls: &[&[f64]]) -> Semipartial {
    let n = first.len();
    let given = controls.len();
    let df_of = |effective: usize| n as f64 - 2.0 - effective as f64;
    let undefined = |effective: usize| Semipartial {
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
    let Ok(fit) = least_squares(&design, second) else {
        return undefined(given);
    };
    let effective = fit.rank.saturating_sub(1);
    let mean = sum(second) / n as f64;
    let centred_ss = second.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>();
    let residual_ss = dot(&fit.residuals, &fit.residuals);
    if centred_ss <= 0.0 || residual_ss <= 1e-24 * centred_ss {
        return undefined(effective);
    }
    let r = correlation(first, &fit.residuals);
    let df = df_of(effective);
    let (t, p) = t_test(r, df);
    Semipartial {
        r,
        t,
        df,
        p,
        controls: effective,
    }
}

/// Nodes and weights of the sixteen-point Gauss-Legendre rule on `[-1, 1]` (DLMF 3.5(v)),
/// computed once by Newton's method on the Legendre polynomial.
fn gauss_legendre() -> &'static [(f64, f64); 16] {
    static RULE: OnceLock<[(f64, f64); 16]> = OnceLock::new();
    RULE.get_or_init(|| {
        let order = 16.0_f64;
        let legendre = |x: f64| {
            // Returns P_16(x) and P_16'(x) by the three-term recurrence.
            let (mut previous, mut current) = (1.0, x);
            for k in 2..=16 {
                let k = k as f64;
                let next = ((2.0 * k - 1.0) * x * current - (k - 1.0) * previous) / k;
                previous = current;
                current = next;
            }
            let derivative = order * (x * current - previous) / (x * x - 1.0);
            (current, derivative)
        };
        std::array::from_fn(|i| {
            let mut x = libm::cos(std::f64::consts::PI * (i as f64 + 0.75) / (order + 0.5));
            for _ in 0..8 {
                let (value, derivative) = legendre(x);
                x -= value / derivative;
            }
            let (_, derivative) = legendre(x);
            (x, 2.0 / ((1.0 - x * x) * derivative * derivative))
        })
    })
}

/// The search bound of the latent correlation, exclusive.
const ORDINAL_BOUND: f64 = 0.999;
/// The widest panel of the bivariate-normal quadrature.
const PANEL: f64 = 0.25;
/// The integrand is dropped below this abscissa; the standard normal mass beyond it is
/// below 1e-16, so the truncation is invisible at working precision.
const CUT: f64 = -8.5;

/// The bivariate standard normal distribution function `P(X <= h, Y <= k)` with
/// correlation `rho`, by Gauss-Legendre panels on the conditional representation
/// `integral of phi(x) Phi((k - rho x) / sqrt(1 - rho^2))` over `[-8.5, h]`.
fn bvn_cdf(h: f64, k: f64, rho: f64) -> f64 {
    let standard = Normal::standard();
    if h == f64::NEG_INFINITY || k == f64::NEG_INFINITY {
        return 0.0;
    }
    if h == f64::INFINITY {
        return standard.cdf(k);
    }
    if k == f64::INFINITY {
        return standard.cdf(h);
    }
    if h <= CUT {
        return 0.0;
    }
    let spread = (1.0 - rho * rho).sqrt();
    let panels = (((h - CUT) / PANEL).ceil() as usize).max(1);
    let width = (h - CUT) / panels as f64;
    let root_two_pi = libm::sqrt(2.0 * std::f64::consts::PI);
    let mut total = 0.0;
    for panel in 0..panels {
        let centre = CUT + width * (panel as f64 + 0.5);
        let half = width / 2.0;
        for &(node, weight) in gauss_legendre() {
            let x = centre + half * node;
            let density = libm::exp(-0.5 * x * x) / root_two_pi;
            total += weight * half * density * standard.cdf((k - rho * x) / spread);
        }
    }
    total
}

/// The negative profile log-likelihood of the latent correlation `rho` for a contingency
/// table with the given interior thresholds on both margins.
fn ordinal_nll(
    counts: &[Vec<f64>],
    row_thresholds: &[f64],
    col_thresholds: &[f64],
    rho: f64,
) -> f64 {
    let rows = counts.len();
    let cols = counts[0].len();
    let mut bounds_row: Vec<f64> = Vec::with_capacity(rows + 1);
    bounds_row.push(f64::NEG_INFINITY);
    bounds_row.extend(row_thresholds.iter().copied());
    bounds_row.push(f64::INFINITY);
    let mut bounds_col: Vec<f64> = Vec::with_capacity(cols + 1);
    bounds_col.push(f64::NEG_INFINITY);
    bounds_col.extend(col_thresholds.iter().copied());
    bounds_col.push(f64::INFINITY);
    // Grid of bivariate probabilities at the threshold pairs, shared by every cell.
    let grid: Vec<Vec<f64>> = bounds_row
        .iter()
        .map(|&h| bounds_col.iter().map(|&k| bvn_cdf(h, k, rho)).collect())
        .collect();
    let mut nll = 0.0;
    for (i, row) in counts.iter().enumerate() {
        for (j, &count) in row.iter().enumerate() {
            if count == 0.0 {
                continue;
            }
            let cell = grid[i + 1][j + 1] - grid[i][j + 1] - grid[i + 1][j] + grid[i][j];
            nll -= count * libm::log(cell.max(1e-300));
        }
    }
    nll
}

/// The two-step maximum-likelihood estimate of the latent (polychoric) correlation of two
/// ordinal variables from their contingency table (Olsson 1979): thresholds from the two
/// margins, then the correlation by maximum likelihood, with its standard error from the
/// observed information of the profile likelihood.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ordinal {
    /// The latent correlation estimate; `NaN` when the table cannot support one.
    pub rho: f64,
    /// Its standard error from the observed information; `NaN` when unavailable.
    pub se: f64,
    /// The maximized profile log-likelihood.
    pub loglik: f64,
}

/// The latent correlation of the contingency table `counts` (rows by columns), by the
/// two-step maximum likelihood of Olsson (1979). The tetrachoric coefficient is the
/// two-by-two case.
pub fn ordinal_correlation(counts: &[Vec<f64>]) -> Ordinal {
    let undefined = Ordinal {
        rho: f64::NAN,
        se: f64::NAN,
        loglik: f64::NAN,
    };
    let rows = counts.len();
    if rows < 2 || counts.iter().any(|row| row.len() != counts[0].len()) {
        return undefined;
    }
    let cols = counts[0].len();
    if cols < 2 {
        return undefined;
    }
    let row_sums: Vec<f64> = counts.iter().map(|row| row.iter().sum()).collect();
    let col_sums: Vec<f64> = (0..cols)
        .map(|j| counts.iter().map(|row| row[j]).sum())
        .collect();
    let total: f64 = row_sums.iter().sum();
    let usable = total > 0.0
        && counts
            .iter()
            .flat_map(|row| row.iter())
            .all(|&c| c.is_finite() && c >= 0.0)
        && row_sums.iter().all(|&s| s > 0.0)
        && col_sums.iter().all(|&s| s > 0.0);
    if !usable {
        return undefined;
    }
    let standard = Normal::standard();
    let thresholds = |sums: &[f64]| {
        let mut cumulative = 0.0;
        sums[..sums.len() - 1]
            .iter()
            .map(|&s| {
                cumulative += s / total;
                standard.quantile(cumulative)
            })
            .collect::<Vec<f64>>()
    };
    let row_thresholds = thresholds(&row_sums);
    let col_thresholds = thresholds(&col_sums);
    let nll = |rho: f64| ordinal_nll(counts, &row_thresholds, &col_thresholds, rho);
    // Golden-section minimization of the profile negative log-likelihood.
    let golden = (libm::sqrt(5.0) - 1.0) / 2.0;
    let (mut a, mut b) = (-ORDINAL_BOUND, ORDINAL_BOUND);
    let mut c = b - golden * (b - a);
    let mut d = a + golden * (b - a);
    let mut fc = nll(c);
    let mut fd = nll(d);
    for _ in 0..200 {
        if b - a < 1e-12 {
            break;
        }
        if fc < fd {
            b = d;
            d = c;
            fd = fc;
            c = b - golden * (b - a);
            fc = nll(c);
        } else {
            a = c;
            c = d;
            fc = fd;
            d = a + golden * (b - a);
            fd = nll(d);
        }
    }
    let rho = 0.5 * (a + b);
    let loglik = -nll(rho);
    // Observed information from a central second difference of the profile likelihood.
    let step = 1e-4;
    let se = if rho - step >= -ORDINAL_BOUND && rho + step <= ORDINAL_BOUND {
        let information = (nll(rho + step) - 2.0 * nll(rho) + nll(rho - step)) / (step * step);
        if information > 0.0 && information.is_finite() {
            1.0 / information.sqrt()
        } else {
            f64::NAN
        }
    } else {
        f64::NAN
    };
    Ordinal { rho, se, loglik }
}

/// The analysis of variance and the six classical intraclass correlation forms of a
/// complete subjects-by-raters table (Shrout & Fleiss 1979), with McGraw & Wong (1996)
/// intervals computed by [`icc_intervals`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Icc {
    /// The number of subjects (rows).
    pub subjects: usize,
    /// The number of raters (columns).
    pub raters: usize,
    /// Between-subjects sum of squares.
    pub ss_subjects: f64,
    /// Between-raters sum of squares.
    pub ss_raters: f64,
    /// Residual sum of squares of the two-way decomposition.
    pub ss_error: f64,
    /// Within-subjects sum of squares of the one-way decomposition.
    pub ss_within: f64,
    /// Mean square between subjects.
    pub ms_subjects: f64,
    /// Mean square between raters.
    pub ms_raters: f64,
    /// Mean square of the two-way residual.
    pub ms_error: f64,
    /// Mean square within subjects.
    pub ms_within: f64,
    /// ICC(1,1): one-way random, single measurement.
    pub one_single: f64,
    /// ICC(1,k): one-way random, average of k measurements.
    pub one_average: f64,
    /// ICC(2,1) absolute agreement: two-way random, single measurement.
    pub abs_single: f64,
    /// ICC(2,1) consistency: two-way random, single measurement.
    pub cons_single: f64,
    /// ICC(2,k) absolute agreement: two-way random, average measurement.
    pub abs_average: f64,
    /// ICC(2,k) consistency: two-way random, average measurement.
    pub cons_average: f64,
    /// The subjects F statistic of the one-way decomposition, MSB/MSW.
    pub f_one_way: f64,
    /// Its p-value on (n - 1, n(k - 1)) degrees of freedom.
    pub p_one_way: f64,
    /// The subjects F statistic of the two-way decomposition, MSB/MSE.
    pub f_two_way: f64,
    /// Its p-value on (n - 1, (n - 1)(k - 1)) degrees of freedom.
    pub p_two_way: f64,
}

/// `numerator / denominator`, `NaN` when the denominator is zero.
fn ratio(numerator: f64, denominator: f64) -> f64 {
    if denominator == 0.0 {
        f64::NAN
    } else {
        numerator / denominator
    }
}

/// The subjects F test of complete subjects-by-raters `rows` (Shrout & Fleiss 1979).
pub fn icc_analysis(rows: &[Vec<f64>]) -> Icc {
    let subjects = rows.len();
    let raters = if subjects == 0 { 0 } else { rows[0].len() };
    let undefined = Icc {
        subjects,
        raters,
        ss_subjects: f64::NAN,
        ss_raters: f64::NAN,
        ss_error: f64::NAN,
        ss_within: f64::NAN,
        ms_subjects: f64::NAN,
        ms_raters: f64::NAN,
        ms_error: f64::NAN,
        ms_within: f64::NAN,
        one_single: f64::NAN,
        one_average: f64::NAN,
        abs_single: f64::NAN,
        cons_single: f64::NAN,
        abs_average: f64::NAN,
        cons_average: f64::NAN,
        f_one_way: f64::NAN,
        p_one_way: f64::NAN,
        f_two_way: f64::NAN,
        p_two_way: f64::NAN,
    };
    if subjects < 2 || raters < 2 || rows.iter().any(|row| row.len() != raters) {
        return undefined;
    }
    let n = subjects as f64;
    let k = raters as f64;
    let subject_means: Vec<f64> = rows.iter().map(|row| row.iter().sum::<f64>() / k).collect();
    let rater_means: Vec<f64> = (0..raters)
        .map(|j| rows.iter().map(|row| row[j]).sum::<f64>() / n)
        .collect();
    let grand = subject_means.iter().sum::<f64>() / n;
    let ss_subjects = k * subject_means
        .iter()
        .map(|m| (m - grand) * (m - grand))
        .sum::<f64>();
    let ss_raters = n * rater_means
        .iter()
        .map(|m| (m - grand) * (m - grand))
        .sum::<f64>();
    let ss_total: f64 = rows
        .iter()
        .flat_map(|row| row.iter())
        .map(|x| (x - grand) * (x - grand))
        .sum();
    let ss_within = ss_total - ss_subjects;
    let ss_error = ss_within - ss_raters;
    let ms_subjects = ratio(ss_subjects, n - 1.0);
    let ms_raters = ratio(ss_raters, k - 1.0);
    let ms_error = ratio(ss_error, (n - 1.0) * (k - 1.0));
    let ms_within = ratio(ss_within, n * (k - 1.0));
    let one_single = ratio(ms_subjects - ms_within, ms_subjects + (k - 1.0) * ms_within);
    let one_average = ratio(ms_subjects - ms_within, ms_subjects);
    let abs_single = ratio(
        ms_subjects - ms_error,
        ms_subjects + (k - 1.0) * ms_error + (k / n) * (ms_raters - ms_error),
    );
    let cons_single = ratio(ms_subjects - ms_error, ms_subjects + (k - 1.0) * ms_error);
    let abs_average = ratio(
        ms_subjects - ms_error,
        ms_subjects + (ms_raters - ms_error) / n,
    );
    let cons_average = ratio(ms_subjects - ms_error, ms_subjects);
    let f_one_way = ratio(ms_subjects, ms_within);
    let f_two_way = ratio(ms_subjects, ms_error);
    let p_one_way = FisherF::new(n - 1.0, n * (k - 1.0)).map_or(f64::NAN, |law| law.sf(f_one_way));
    let p_two_way =
        FisherF::new(n - 1.0, (n - 1.0) * (k - 1.0)).map_or(f64::NAN, |law| law.sf(f_two_way));
    Icc {
        subjects,
        raters,
        ss_subjects,
        ss_raters,
        ss_error,
        ss_within,
        ms_subjects,
        ms_raters,
        ms_error,
        ms_within,
        one_single,
        one_average,
        abs_single,
        cons_single,
        abs_average,
        cons_average,
        f_one_way,
        p_one_way,
        f_two_way,
        p_two_way,
    }
}

/// The confidence intervals of the six intraclass forms of an [`Icc`] analysis at the
/// given outside probability, following McGraw & Wong (1996): the F transform for the
/// one-way and consistency forms, and their Satterthwaite degrees of freedom for the
/// absolute-agreement forms.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IccIntervals {
    pub one_single: (f64, f64),
    pub one_average: (f64, f64),
    pub abs_single: (f64, f64),
    pub cons_single: (f64, f64),
    pub abs_average: (f64, f64),
    pub cons_average: (f64, f64),
}

/// A quantile of Fisher's F distribution, `NaN` when it cannot be formed.
fn f_quantile(probability: f64, df1: f64, df2: f64) -> f64 {
    FisherF::new(df1, df2).map_or(f64::NAN, |law| law.quantile(probability))
}

/// The single- and average-measurement bounds of `(F - 1) / (F + k - 1)` and its average
/// transform under the F distribution of `f_statistic`.
fn f_transform_bounds(
    f_statistic: f64,
    df1: f64,
    df2: f64,
    k: f64,
    alpha: f64,
) -> ((f64, f64), (f64, f64)) {
    let lower_f = f_statistic / f_quantile(1.0 - alpha / 2.0, df1, df2);
    let upper_f = f_statistic / f_quantile(alpha / 2.0, df1, df2);
    let single = (
        (lower_f - 1.0) / (lower_f + k - 1.0),
        (upper_f - 1.0) / (upper_f + k - 1.0),
    );
    let average = (1.0 - 1.0 / lower_f, 1.0 - 1.0 / upper_f);
    (single, average)
}

/// The confidence intervals of the six forms of `analysis` at outside probability `alpha`.
pub fn icc_intervals(analysis: &Icc, alpha: f64) -> IccIntervals {
    let (n, k) = (analysis.subjects as f64, analysis.raters as f64);
    let nan_pair = (f64::NAN, f64::NAN);
    if analysis.subjects < 2 || analysis.raters < 2 {
        return IccIntervals {
            one_single: nan_pair,
            one_average: nan_pair,
            abs_single: nan_pair,
            cons_single: nan_pair,
            abs_average: nan_pair,
            cons_average: nan_pair,
        };
    }
    let (one_single, one_average) =
        f_transform_bounds(analysis.f_one_way, n - 1.0, n * (k - 1.0), k, alpha);
    let (cons_single, cons_average) =
        f_transform_bounds(analysis.f_two_way, n - 1.0, (n - 1.0) * (k - 1.0), k, alpha);
    // Absolute agreement: Satterthwaite degrees of freedom for the error term that also
    // carries the rater mean square (McGraw & Wong 1996).
    let rho = analysis.abs_single;
    let fj = analysis.ms_raters / analysis.ms_error;
    let remainder = n * (1.0 + (k - 1.0) * rho) - k * rho;
    let numerator = (n - 1.0) * (k - 1.0) * (k * rho * fj + remainder) * (k * rho * fj + remainder);
    let denominator = (n - 1.0) * k * k * rho * rho * fj * fj + remainder * remainder;
    let df_sat = numerator / denominator;
    let (abs_single, abs_average) = if df_sat > 0.0 && df_sat.is_finite() {
        let f_upper = f_quantile(1.0 - alpha / 2.0, n - 1.0, df_sat);
        let f_reciprocal = f_quantile(1.0 - alpha / 2.0, df_sat, n - 1.0);
        let (msb, msj, mse) = (analysis.ms_subjects, analysis.ms_raters, analysis.ms_error);
        let lower =
            n * (msb - f_upper * mse) / (f_upper * (k * msj + (k * n - k - n) * mse) + n * msb);
        let upper = n * (f_reciprocal * msb - mse)
            / (k * msj + (k * n - k - n) * mse + n * f_reciprocal * msb);
        let average = |bound: f64| {
            let denominator = 1.0 + (k - 1.0) * bound;
            if denominator == 0.0 {
                f64::NAN
            } else {
                k * bound / denominator
            }
        };
        ((lower, upper), (average(lower), average(upper)))
    } else {
        (nan_pair, nan_pair)
    };
    IccIntervals {
        one_single,
        one_average,
        abs_single,
        cons_single,
        abs_average,
        cons_average,
    }
}

/// Bartlett's sphericity test of a correlation matrix: the determinant, the corrected
/// chi-squared statistic `-(n - 1 - (2p + 5)/6) ln|R|` on `p(p - 1)/2` degrees of
/// freedom (Bartlett 1954), and the smallest eigenvalue guarding singularity.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bartlett {
    /// The determinant of the correlation matrix.
    pub det: f64,
    /// The chi-squared statistic; `NaN` when the matrix is singular or `n` is too small.
    pub chi2: f64,
    /// Degrees of freedom, p(p - 1)/2.
    pub df: f64,
    /// The upper-tail p-value.
    pub p: f64,
    /// The smallest eigenvalue; non-positive means (near-)singular.
    pub min_eigenvalue: f64,
}

/// Bartlett's sphericity test of the p-by-p correlation `matrix` from `n` cases.
pub fn bartlett_sphericity(matrix: &[Vec<f64>], n: usize) -> Bartlett {
    let p = matrix.len();
    let df = (p as f64) * ((p as f64) - 1.0) / 2.0;
    let undefined = Bartlett {
        det: f64::NAN,
        chi2: f64::NAN,
        df,
        p: f64::NAN,
        min_eigenvalue: f64::NAN,
    };
    if p < 2 || n < 2 || matrix.iter().any(|row| row.len() != p) {
        return undefined;
    }
    let symmetrised = Matrix::from_fn(p, p, |i, j| 0.5 * (matrix[i][j] + matrix[j][i]));
    let Ok(eigen) = SymmetricEigen::new(&symmetrised) else {
        return undefined;
    };
    let det: f64 = eigen.values.iter().product();
    let min_eigenvalue = eigen.values.first().copied().unwrap_or(f64::NAN);
    let factor = (n as f64) - 1.0 - (2.0 * p as f64 + 5.0) / 6.0;
    let chi2 = if det > 0.0 && factor > 0.0 {
        -factor * libm::log(det)
    } else {
        f64::NAN
    };
    let p_value = ChiSquared::new(df).map_or(f64::NAN, |law| law.sf(chi2));
    Bartlett {
        det,
        chi2,
        df,
        p: p_value,
        min_eigenvalue,
    }
}
