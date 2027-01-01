//! `general.posthoc`: all pairwise comparisons of the means of independent groups.
//! Specification: `docs/literature/posthoc.md`.

use stat_contract::{
    ChartKind, EngineError, MethodDescriptor, MethodRequest, MethodResult, Profile, Reference,
    ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_math::distribution::{
    ChiSquared, Continuous, FisherF, Normal, StudentT, StudentizedRange,
};
use stat_math::root::find_root;
use stat_report::{Cell, ChartBuilder, Column, Positions, Trace, Words, decimals_for};

use crate::anova::no_error;
use crate::comparison::{Comparison, Set, charts_option, slots, validate};
use crate::descriptives::{Unit, limit_columns, scale_decimals};
use crate::frame::{alpha, level, level_option, missing_option, w};
use crate::ttest::means::Group;
use crate::variation::one_way;

/// The most groups.
const LEVELS: usize = 100;

/// The most pairs in one set with a chart of the differences.
const CHART_PAIRS: usize = 12;

/// The most sets with charts.
const CHART_SETS: usize = 12;

const PROFILES: [Profile; 3] = [Profile::Neutral, Profile::Spss, Profile::Stata];

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(Posthoc(Kind::Tukey));
    registry.register(Posthoc(Kind::Bonferroni));
    registry.register(Posthoc(Kind::GamesHowell));
    registry.register(Posthoc(Kind::Scheffe));
    registry.register(Posthoc(Kind::Dunnett));
    registry.register(Posthoc(Kind::Dunn));
    registry.register(Posthoc(Kind::Holm));
    registry.register(Posthoc(Kind::BenjaminiHochberg));
    registry.register(Posthoc(Kind::Sidak));
}

/// One pair of groups: the difference `first - second` before any adjustment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pair {
    pub first: usize,
    pub second: usize,
    /// `mean[first] - mean[second]`.
    pub difference: f64,
    /// Standard error of the difference.
    pub se: f64,
    /// The studentized range `q` for Tukey and Games-Howell, the t statistic for Bonferroni.
    pub statistic: f64,
    pub df: f64,
    /// The p-value after the adjustment of the procedure; both tails come from `df`.
    pub p: f64,
    pub lower: f64,
    pub upper: f64,
}

fn blank(groups: &[Group], first: usize, second: usize) -> Pair {
    Pair {
        first,
        second,
        difference: groups[first].mean - groups[second].mean,
        se: f64::NAN,
        statistic: f64::NAN,
        df: f64::NAN,
        p: f64::NAN,
        lower: f64::NAN,
        upper: f64::NAN,
    }
}

/// All pairs with the Tukey-Kramer procedure: the pooled error `mse` on `df` degrees of freedom
/// and a familywise level of `alpha`. Exact for equal sizes, conservative otherwise.
pub fn tukey(groups: &[Group], mse: f64, df: f64, alpha: f64) -> Vec<Pair> {
    pooled_pairs(groups, mse, df, alpha, true)
}

/// All pairs with Bonferroni's adjustment on the pooled error `mse` with `df` degrees of
/// freedom: each p-value is multiplied by the number of pairs and capped at 1.
pub fn bonferroni(groups: &[Group], mse: f64, df: f64, alpha: f64) -> Vec<Pair> {
    pooled_pairs(groups, mse, df, alpha, false)
}

fn pooled_pairs(groups: &[Group], mse: f64, df: f64, alpha: f64, range: bool) -> Vec<Pair> {
    let k = groups.len();
    if k < 2 {
        return Vec::new();
    }
    let count = (k * (k - 1) / 2) as f64;
    let law = StudentizedRange::new(k as u32, df)
        .ok()
        .filter(|_| mse > 0.0);
    let t_law = StudentT::new(df).ok().filter(|_| mse > 0.0);
    let crit = if range {
        law.as_ref().map(|law| law.upper_quantile(alpha))
    } else {
        t_law
            .as_ref()
            .map(|law| law.upper_quantile(alpha / (2.0 * count)))
    };
    let mut pairs = Vec::with_capacity(k * (k - 1) / 2);
    for first in 0..k {
        for second in first + 1..k {
            let (a, b) = (&groups[first], &groups[second]);
            let mut pair = blank(groups, first, second);
            if a.n > 0.0 && b.n > 0.0 && mse >= 0.0 {
                let inv = 1.0 / a.n + 1.0 / b.n;
                pair.se = (mse * inv).sqrt();
            }
            if let (Some(crit), Some(se)) = (crit, (pair.se > 0.0).then_some(pair.se)) {
                pair.df = df;
                if range {
                    let q = pair.difference.abs() / (se / std::f64::consts::SQRT_2);
                    pair.statistic = q;
                    pair.p = law.as_ref().map_or(f64::NAN, |law| law.sf(q));
                    let half = crit * se / std::f64::consts::SQRT_2;
                    pair.lower = pair.difference - half;
                    pair.upper = pair.difference + half;
                } else {
                    let t = pair.difference / se;
                    pair.statistic = t;
                    let raw = t_law.as_ref().map_or(f64::NAN, |law| 2.0 * law.sf(t.abs()));
                    pair.p = (count * raw).min(1.0);
                    let half = crit * se;
                    pair.lower = pair.difference - half;
                    pair.upper = pair.difference + half;
                }
            }
            pairs.push(pair);
        }
    }
    pairs
}

/// All pairs with the Games-Howell procedure: each pair has its own variances and Welch
/// degrees of freedom, judged against the studentized range of all `k` groups. A pair is left
/// undefined when a group has at most one case or no variation.
pub fn games_howell(groups: &[Group], alpha: f64) -> Vec<Pair> {
    let k = groups.len();
    if k < 2 {
        return Vec::new();
    }
    let mut pairs = Vec::with_capacity(k * (k - 1) / 2);
    for first in 0..k {
        for second in first + 1..k {
            let (a, b) = (&groups[first], &groups[second]);
            let mut pair = blank(groups, first, second);
            let usable = a.n > 1.0 && b.n > 1.0 && a.variance > 0.0 && b.variance > 0.0;
            if a.n > 0.0 && b.n > 0.0 && a.variance >= 0.0 && b.variance >= 0.0 {
                pair.se = (a.variance / a.n + b.variance / b.n).sqrt();
            }
            if usable {
                let (va, vb) = (a.variance / a.n, b.variance / b.n);
                let total = va + vb;
                // In shares of the sum, so that no square leaves the range of numbers.
                let (sa, sb) = (va / total, vb / total);
                pair.df = 1.0 / (sa * sa / (a.n - 1.0) + sb * sb / (b.n - 1.0));
                if let Ok(law) = StudentizedRange::new(k as u32, pair.df) {
                    let q = pair.difference.abs() / (pair.se / std::f64::consts::SQRT_2);
                    pair.statistic = q;
                    pair.p = law.sf(q);
                    let half = law.upper_quantile(alpha) * pair.se / std::f64::consts::SQRT_2;
                    pair.lower = pair.difference - half;
                    pair.upper = pair.difference + half;
                }
            }
            pairs.push(pair);
        }
    }
    pairs
}

/// Which adjustment of the pooled-error t statistics a core applies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Adjustment {
    Scheffe,
    Sidak,
    Holm,
    BenjaminiHochberg,
}

/// All pairs with Scheffe's procedure for all contrasts, applied to the pairs: the critical
/// value is `sqrt((k-1) F)` and the adjusted p-value is the F tail of `t^2/(k-1)`, so the
/// p-value and the interval agree exactly.
pub fn scheffe(groups: &[Group], mse: f64, df: f64, alpha: f64) -> Vec<Pair> {
    adjusted_t_pairs(groups, mse, df, alpha, Adjustment::Scheffe)
}

/// All pairs with Sidak's adjustment on the pooled error: the adjusted p-value is
/// `1 - (1-p)^C` and the intervals use the per-pair Sidak level.
pub fn sidak(groups: &[Group], mse: f64, df: f64, alpha: f64) -> Vec<Pair> {
    adjusted_t_pairs(groups, mse, df, alpha, Adjustment::Sidak)
}

/// All pairs with Holm's sequentially rejective adjustment on the pooled error. The intervals
/// use each pair's step level `alpha/(C-rank+1)`; an adjusted p-value at most `alpha` always
/// excludes zero, but the converse can fail (see `docs/literature/posthoc.md`).
pub fn holm(groups: &[Group], mse: f64, df: f64, alpha: f64) -> Vec<Pair> {
    adjusted_t_pairs(groups, mse, df, alpha, Adjustment::Holm)
}

/// All pairs with the Benjamini-Hochberg adjustment on the pooled error, controlling the false
/// discovery rate rather than the familywise rate. The intervals use the per-pair level
/// `alpha*rank/C`; an interval excluding zero implies an adjusted p-value at most `alpha`, but
/// not conversely.
pub fn benjamini_hochberg(groups: &[Group], mse: f64, df: f64, alpha: f64) -> Vec<Pair> {
    adjusted_t_pairs(groups, mse, df, alpha, Adjustment::BenjaminiHochberg)
}

fn adjusted_t_pairs(
    groups: &[Group],
    mse: f64,
    df: f64,
    alpha: f64,
    kind: Adjustment,
) -> Vec<Pair> {
    let k = groups.len();
    if k < 2 {
        return Vec::new();
    }
    let count = (k * (k - 1) / 2) as f64;
    let usable = mse > 0.0 && df > 0.0;
    let t_law = if usable { StudentT::new(df).ok() } else { None };
    let f_law = if usable && kind == Adjustment::Scheffe {
        FisherF::new(k as f64 - 1.0, df).ok()
    } else {
        None
    };
    let fixed_crit = match kind {
        Adjustment::Scheffe => f_law
            .as_ref()
            .map(|law| ((k as f64 - 1.0) * law.upper_quantile(alpha)).sqrt()),
        Adjustment::Sidak => {
            let level = 1.0 - libm::pow(1.0 - alpha, 1.0 / count);
            t_law.as_ref().map(|law| law.upper_quantile(level / 2.0))
        }
        _ => None,
    };
    let mut pairs = Vec::with_capacity(k * (k - 1) / 2);
    let mut raw: Vec<f64> = Vec::with_capacity(k * (k - 1) / 2);
    for first in 0..k {
        for second in first + 1..k {
            let (a, b) = (&groups[first], &groups[second]);
            let mut pair = blank(groups, first, second);
            if a.n > 0.0 && b.n > 0.0 && mse >= 0.0 {
                pair.se = (mse * (1.0 / a.n + 1.0 / b.n)).sqrt();
            }
            let mut raw_p = f64::NAN;
            if pair.se > 0.0
                && let Some(law) = t_law
            {
                raw_p = 2.0 * law.sf((pair.difference / pair.se).abs());
            }
            raw.push(raw_p);
            pairs.push(pair);
        }
    }
    // Ascending ranks of the raw p-values; ties keep the pair order.
    let mut order: Vec<usize> = (0..pairs.len()).collect();
    order.sort_by(|&x, &y| raw[x].total_cmp(&raw[y]).then_with(|| x.cmp(&y)));
    let mut rank = vec![0usize; pairs.len()];
    for (position, &index) in order.iter().enumerate() {
        rank[index] = position + 1;
    }
    let mut holm_running = 0.0f64;
    let mut bh_running = 1.0f64;
    let mut adjusted = vec![f64::NAN; pairs.len()];
    let mut crits = vec![f64::NAN; pairs.len()];
    for &index in &order {
        let r = rank[index] as f64;
        match kind {
            Adjustment::Holm => {
                holm_running = holm_running.max((count - r + 1.0) * raw[index]);
                adjusted[index] = holm_running.min(1.0);
                crits[index] = t_law.as_ref().map_or(f64::NAN, |law| {
                    law.upper_quantile(alpha / (2.0 * (count - r + 1.0)))
                });
            }
            Adjustment::BenjaminiHochberg => {
                // Filled in the descending pass below.
            }
            _ => {}
        }
    }
    if kind == Adjustment::BenjaminiHochberg {
        for &index in order.iter().rev() {
            let r = rank[index] as f64;
            bh_running = bh_running.min((count / r) * raw[index]);
            adjusted[index] = bh_running.min(1.0);
            crits[index] = t_law.as_ref().map_or(f64::NAN, |law| {
                law.upper_quantile(alpha * r / (2.0 * count))
            });
        }
    }
    for (index, pair) in pairs.iter_mut().enumerate() {
        if pair.se.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) || raw[index].is_nan() {
            continue;
        }
        let t = pair.difference / pair.se;
        pair.statistic = t;
        pair.df = df;
        let (p_value, crit) = match kind {
            Adjustment::Scheffe => {
                let p_value = f_law
                    .as_ref()
                    .map_or(f64::NAN, |law| law.sf(t * t / (k as f64 - 1.0)));
                (p_value, fixed_crit.unwrap_or(f64::NAN))
            }
            Adjustment::Sidak => (
                1.0 - libm::pow(1.0 - raw[index], count),
                fixed_crit.unwrap_or(f64::NAN),
            ),
            _ => (adjusted[index], crits[index]),
        };
        if p_value.is_finite() && crit.is_finite() {
            pair.p = p_value;
            let half = crit * pair.se;
            pair.lower = pair.difference - half;
            pair.upper = pair.difference + half;
        }
    }
    pairs
}

/// The most comparisons against a control that Dunnett's integral is evaluated for.
pub const DUNNETT_MAX: usize = 20;

/// Gauss-Legendre nodes and weights on `[-1, 1]` (DLMF 3.5(v)), by Newton's method on the
/// Legendre polynomial, as in `stat_math::quadrature`.
fn gauss_legendre(points: usize) -> Vec<(f64, f64)> {
    let n = points as f64;
    (0..points)
        .map(|i| {
            let mut x = libm::cos(std::f64::consts::PI * (i as f64 + 0.75) / (n + 0.5));
            let mut derivative = 0.0;
            for _ in 0..6 {
                let (mut previous, mut current) = (1.0, x);
                for k in 2..=points {
                    let k = k as f64;
                    let next = ((2.0 * k - 1.0) * x * current - (k - 1.0) * previous) / k;
                    (previous, current) = (current, next);
                }
                derivative = n * (x * current - previous) / (x * x - 1.0);
                x -= current / derivative;
            }
            (x, 2.0 / ((1.0 - x * x) * derivative * derivative))
        })
        .collect()
}

/// Nodes and weights on `[lo, hi]` from panels of a Gauss-Legendre rule, with the panel edges
/// given by `edges`.
fn panel_nodes(edges: &[f64], points: usize) -> Vec<(f64, f64)> {
    let rule = gauss_legendre(points);
    let mut nodes = Vec::with_capacity((edges.len() - 1) * points);
    for window in edges.windows(2) {
        let (lo, hi) = (window[0], window[1]);
        let (centre, half) = ((lo + hi) / 2.0, (hi - lo) / 2.0);
        for &(x, weight) in &rule {
            nodes.push((centre + half * x, half * weight));
        }
    }
    nodes
}

/// The one-factor coefficients of Dunnett's statistics: with control size `n0` and group sizes
/// `n_i`, `a_i = sqrt(n0/(n0+n_i))` and `b_i = sqrt(1-a_i^2)`.
fn dunnett_coeffs(sizes: &[f64]) -> Vec<(f64, f64)> {
    let n0 = sizes[0];
    sizes[1..]
        .iter()
        .map(|&n| {
            let a = (n0 / (n0 + n)).sqrt();
            (a, (1.0 - a * a).sqrt())
        })
        .collect()
}

/// `P(max |T_i| <= t)` for Dunnett's statistics on `df` degrees of freedom, from the one-factor
/// representation in `docs/literature/posthoc.md`. Fixed panels: 16 panels of 12 points on
/// `[-8, 8]` for the control deviate and 12 graded panels of 24 points for `sqrt(chi2/df)`.
fn dunnett_cdf(
    t: f64,
    coeffs: &[(f64, f64)],
    u_nodes: &[(f64, f64)],
    s_nodes: &[(f64, f64)],
) -> f64 {
    let normal = Normal::standard();
    let mut total = 0.0;
    for &(u, wu) in u_nodes {
        for &(s, ws) in s_nodes {
            let mut product = 1.0;
            for &(a, b) in coeffs {
                let grown = normal.cdf((t * s + b * u) / a) - normal.cdf((-t * s + b * u) / a);
                product *= grown.max(0.0);
            }
            total += wu * ws * product;
        }
    }
    total.clamp(0.0, 1.0)
}

/// A set of panel nodes with weights.
type NodeSet = Vec<(f64, f64)>;

/// The panel nodes of [`dunnett_cdf`] on `df` degrees of freedom: the control-deviate nodes
/// and the chi-ratio nodes, each with weights ready to sum.
fn dunnett_panels(df: f64) -> Option<(NodeSet, NodeSet)> {
    let normal = Normal::standard();
    let u_edges: Vec<f64> = (0..=16).map(|j| -8.0 + f64::from(j)).collect();
    let u_nodes: Vec<(f64, f64)> = panel_nodes(&u_edges, 12)
        .into_iter()
        .map(|(x, weight)| (x, weight * normal.pdf(x)))
        .collect();
    let smax = 1.0 + 10.0 / (2.0 * df).sqrt() + 2.0 / df.sqrt();
    let s_edges: Vec<f64> = (0..=12)
        .map(|j| smax * libm::pow(f64::from(j) / 12.0, 1.5))
        .collect();
    let chi = ChiSquared::new(df).ok()?;
    let s_nodes: Vec<(f64, f64)> = panel_nodes(&s_edges, 24)
        .into_iter()
        .map(|(s, weight)| (s, weight * 2.0 * s * df * chi.pdf(s * s * df)))
        .collect();
    Some((u_nodes, s_nodes))
}

/// The two-sided Dunnett critical value at level `alpha` for group sizes `sizes` on `df`
/// degrees of freedom, by Chandrupatla's method between the univariate t quantile and the
/// Bonferroni quantile, on the panels of [`dunnett_panels`]. `None` when the family exceeds
/// [`DUNNETT_MAX`] comparisons or the bracket cannot be formed.
fn dunnett_critical(
    sizes: &[f64],
    df: f64,
    alpha: f64,
    u_nodes: &[(f64, f64)],
    s_nodes: &[(f64, f64)],
) -> Option<f64> {
    let m = sizes.len().checked_sub(1)?;
    if m == 0 || m > DUNNETT_MAX {
        return None;
    }
    let law = StudentT::new(df).ok()?;
    let low = law.upper_quantile(alpha / 2.0);
    if m == 1 {
        return low.is_finite().then_some(low);
    }
    let high = law.upper_quantile(alpha / (2.0 * m as f64));
    if !low.is_finite() || !high.is_finite() || high <= low {
        return None;
    }
    let coeffs = dunnett_coeffs(sizes);
    find_root(
        |t| dunnett_cdf(t, &coeffs, u_nodes, s_nodes) - (1.0 - alpha),
        low,
        high,
        1e-12,
    )
}

/// All comparisons against the first group (the control) with Dunnett's procedure on the pooled
/// error. Families of more than [`DUNNETT_MAX`] comparisons keep their differences and standard
/// errors but no statistic: the run reports a reason for them.
pub fn dunnett(groups: &[Group], mse: f64, df: f64, alpha: f64) -> Vec<Pair> {
    let k = groups.len();
    if k < 2 {
        return Vec::new();
    }
    let sizes: Vec<f64> = groups.iter().map(|group| group.n).collect();
    let panels = if mse > 0.0 && df > 0.0 {
        dunnett_panels(df)
    } else {
        None
    };
    let crit = panels
        .as_ref()
        .and_then(|(u, s)| dunnett_critical(&sizes, df, alpha, u, s));
    let coeffs = dunnett_coeffs(&sizes);
    let mut pairs = Vec::with_capacity(k - 1);
    for first in 1..k {
        let (a, b) = (&groups[first], &groups[0]);
        let mut pair = blank(groups, first, 0);
        if a.n > 0.0 && b.n > 0.0 && mse >= 0.0 {
            pair.se = (mse * (1.0 / a.n + 1.0 / b.n)).sqrt();
        }
        if let (Some(crit), Some(se), Some((u_nodes, s_nodes))) =
            (crit, (pair.se > 0.0).then_some(pair.se), &panels)
        {
            let t = pair.difference / se;
            pair.statistic = t;
            pair.df = df;
            pair.p = 1.0 - dunnett_cdf(t.abs(), &coeffs, u_nodes, s_nodes);
            let half = crit * se;
            pair.lower = pair.difference - half;
            pair.upper = pair.difference + half;
        }
        pairs.push(pair);
    }
    pairs
}

/// All pairs with Dunn's rank-sum procedure (1964): average ranks over all cases of the set
/// (frequency weights count as repeated cases), the tie-corrected standard error of a mean-rank
/// difference, the normal statistic `z`, and Bonferroni's adjustment over the pairs. Groups are
/// `(values, weights)` slices as in [`one_way`]; the degrees of freedom reported on a pair are
/// `N - k`. A pair is left without a statistic when the tie correction is not positive.
pub fn dunn(groups: &[(&[f64], Option<&[f64]>)], alpha: f64) -> Vec<Pair> {
    let k = groups.len();
    if k < 2 {
        return Vec::new();
    }
    let count = (k * (k - 1) / 2) as f64;
    let mut sizes = vec![0.0; k];
    let mut observed: Vec<(f64, f64, usize)> = Vec::new();
    for (index, &(values, weights)) in groups.iter().enumerate() {
        for (position, &value) in values.iter().enumerate() {
            let weight = weights.map_or(1.0, |weights| weights[position]);
            if value.is_finite() && weight > 0.0 {
                observed.push((value, weight, index));
                sizes[index] += weight;
            }
        }
    }
    let total: f64 = sizes.iter().sum();
    let mut pairs: Vec<Pair> = Vec::with_capacity(k * (k - 1) / 2);
    for first in 0..k {
        for second in first + 1..k {
            pairs.push(Pair {
                first,
                second,
                difference: f64::NAN,
                se: f64::NAN,
                statistic: f64::NAN,
                df: f64::NAN,
                p: f64::NAN,
                lower: f64::NAN,
                upper: f64::NAN,
            });
        }
    }
    if total.partial_cmp(&1.0) != Some(std::cmp::Ordering::Greater) {
        return pairs;
    }
    observed.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut rank_sums = vec![0.0; k];
    let mut tie = 0.0;
    let mut before = 0.0;
    let mut start = 0;
    while start < observed.len() {
        let mut end = start + 1;
        let mut tied_weight = observed[start].1;
        while end < observed.len() && observed[end].0 == observed[start].0 {
            tied_weight += observed[end].1;
            end += 1;
        }
        tie += tied_weight * tied_weight * tied_weight - tied_weight;
        let average = before + (tied_weight + 1.0) / 2.0;
        for entry in &observed[start..end] {
            rank_sums[entry.2] += entry.1 * average;
        }
        before += tied_weight;
        start = end;
    }
    let mean_ranks: Vec<f64> = rank_sums
        .iter()
        .zip(&sizes)
        .map(|(&sum, &size)| if size > 0.0 { sum / size } else { f64::NAN })
        .collect();
    let sigma2 = total * (total + 1.0) / 12.0 - tie / (12.0 * (total - 1.0));
    let normal = Normal::standard();
    let crit = normal.upper_quantile(alpha / (2.0 * count));
    for pair in &mut pairs {
        let (first, second) = (pair.first, pair.second);
        pair.difference = mean_ranks[first] - mean_ranks[second];
        if sigma2 > 0.0 && sizes[first] > 0.0 && sizes[second] > 0.0 {
            pair.se = (sigma2 * (1.0 / sizes[first] + 1.0 / sizes[second])).sqrt();
            let z = pair.difference / pair.se;
            pair.statistic = z;
            pair.df = total - k as f64;
            pair.p = (count * 2.0 * normal.sf(z.abs())).min(1.0);
            let half = crit * pair.se;
            pair.lower = pair.difference - half;
            pair.upper = pair.difference + half;
        }
    }
    pairs
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Tukey,
    Bonferroni,
    GamesHowell,
    Scheffe,
    Dunnett,
    Dunn,
    Holm,
    BenjaminiHochberg,
    Sidak,
}

pub(crate) struct Posthoc(Kind);

fn group_name(unit: &Unit) -> Words {
    match unit.lead.last() {
        Some(Cell::Words(name)) => name.clone(),
        _ => unit.name.clone(),
    }
}

fn contrast(a: &Words, b: &Words) -> Words {
    Words::new(
        format!("({}) - ({})", a.id, b.id),
        format!("({}) - ({})", a.en, b.en),
    )
}

/// The values and frequency weights of a set's groups, in group order.
fn parts(set: &Set) -> Vec<(&[f64], Option<&[f64]>)> {
    set.units
        .iter()
        .map(|unit| {
            (
                unit.values.values.as_slice(),
                unit.values.weights.as_deref(),
            )
        })
        .collect()
}

/// The groups of a set as summaries, and the pooled mean square of the one-way model.
fn analyse(set: &Set) -> (Vec<Group>, f64, f64) {
    let groups: Vec<Group> = set
        .units
        .iter()
        .map(|unit| Group {
            n: unit.moments.n,
            mean: unit.moments.mean,
            variance: unit.moments.variance,
        })
        .collect();
    let parts = parts(set);
    let table = one_way(&parts);
    let mse = if table.df2 > 0.0 {
        table.within / table.df2
    } else {
        f64::NAN
    };
    (groups, mse, table.df2)
}

fn pooled_reason(mse: f64, df: f64) -> Words {
    if df <= 0.0 {
        w(
            "jumlah kasus harus lebih besar daripada jumlah kelompok",
            "there must be more cases than groups",
        )
    } else if mse <= 0.0 || mse.is_nan() {
        no_error()
    } else {
        w("", "")
    }
}

fn games_reason(a: &Group, b: &Group) -> Words {
    if a.n <= 1.0 || b.n <= 1.0 {
        w(
            "setiap kelompok harus memiliki sedikitnya dua kasus",
            "each group needs at least two cases",
        )
    } else {
        w(
            "nilainya tidak bervariasi di dalam salah satu kelompok",
            "the values do not vary within one of the groups",
        )
    }
}

fn dunn_reason() -> Words {
    w(
        "semua nilai sama, atau kasusnya paling banyak satu",
        "all values are tied, or there is at most one case",
    )
}

fn dunnett_limit_reason() -> Words {
    w(
        "prosedur Dunnett di sini dibatasi untuk paling banyak 20 perbandingan dengan kontrol",
        "Dunnett's procedure here is limited to at most 20 comparisons with a control",
    )
}

impl Posthoc {
    fn pairs(&self, groups: &[Group], mse: f64, df: f64, alpha: f64) -> Vec<Pair> {
        match self.0 {
            Kind::Tukey => tukey(groups, mse, df, alpha),
            Kind::Bonferroni => bonferroni(groups, mse, df, alpha),
            Kind::GamesHowell => games_howell(groups, alpha),
            Kind::Scheffe => scheffe(groups, mse, df, alpha),
            Kind::Dunnett => dunnett(groups, mse, df, alpha),
            Kind::Dunn => Vec::new(),
            Kind::Holm => holm(groups, mse, df, alpha),
            Kind::BenjaminiHochberg => benjamini_hochberg(groups, mse, df, alpha),
            Kind::Sidak => sidak(groups, mse, df, alpha),
        }
    }

    fn note(&self) -> Words {
        match self.0 {
            Kind::Tukey => w(
                "Memakai galat gabungan semua kelompok, sehingga menganggap variansnya sama. \
                 Dengan ukuran kelompok yang tidak sama, prosedur Tukey-Kramer bersifat konservatif.",
                "Uses the pooled error of all groups, so it assumes equal variances. With unequal \
                 group sizes the Tukey-Kramer procedure is conservative.",
            ),
            Kind::Bonferroni => w(
                "Memakai galat gabungan semua kelompok, sehingga menganggap variansnya sama. \
                 Setiap nilai-p dikalikan banyaknya pasangan dalam himpunannya dan dibatasi 1.",
                "Uses the pooled error of all groups, so it assumes equal variances. Each p-value \
                 is multiplied by the number of pairs in its set and capped at 1.",
            ),
            Kind::GamesHowell => w(
                "Setiap pasangan memakai varians kedua kelompoknya sendiri dan derajat bebas \
                 Welch. Dengan kelompok yang sangat kecil, prosedur ini cenderung liberal.",
                "Each pair uses the variances of its own two groups and Welch degrees of freedom. \
                 With very small groups this procedure tends to be liberal.",
            ),
            Kind::Scheffe => w(
                "Memakai galat gabungan semua kelompok, sehingga menganggap variansnya sama. \
                 Metode ini melindungi semua kontras, bukan hanya pasangan, sehingga intervalnya \
                 lebih lebar daripada Tukey untuk pasangan.",
                "Uses the pooled error of all groups, so it assumes equal variances. It protects \
                 all contrasts, not only the pairs, so its intervals are wider than Tukey's for pairs.",
            ),
            Kind::Dunnett => w(
                "Kelompok pertama adalah kontrolnya; setiap kelompok lain dibandingkan dengan \
                 kontrol itu. Memakai galat gabungan semua kelompok, sehingga menganggap \
                 variansnya sama. Prosedur ini dibatasi untuk paling banyak 20 perbandingan.",
                "The first group is the control; every other group is compared with it. Uses the \
                 pooled error of all groups, so it assumes equal variances. The procedure is \
                 limited to at most 20 comparisons.",
            ),
            Kind::Dunn => w(
                "Berdasarkan peringkat semua kasus dalam himpunannya, dengan penyesuaian untuk \
                 nilai yang sama. Nilai-pnya disesuaikan ala Bonferroni atas seluruh pasangan. \
                 Prosedur ini tidak memakai asumsi varians yang sama.",
                "Based on the ranks of all cases in its set, with a tie correction for equal \
                 values. Its p-values are Bonferroni-adjusted over all pairs. It does not assume \
                 equal variances.",
            ),
            Kind::Holm => w(
                "Memakai galat gabungan semua kelompok, sehingga menganggap variansnya sama. \
                 Setiap nilai-p disesuaikan secara bertahap menurut urutan nilai-p mentahnya. \
                 Selang untuk suatu pasangan memakai taraf tahapannya, sehingga nilai-p yang \
                 disesuaikan tidak lebih besar dari taraf selalu berarti selangnya tidak \
                 memuat nol, tetapi kebalikannya dapat gagal.",
                "Uses the pooled error of all groups, so it assumes equal variances. Each p-value \
                 is adjusted step by step in the order of the raw p-values. A pair's interval \
                 uses its step level, so an adjusted p-value at most the level always excludes \
                 zero, but the converse can fail.",
            ),
            Kind::BenjaminiHochberg => w(
                "Memakai galat gabungan semua kelompok, sehingga menganggap variansnya sama. \
                 Penyesuaiannya mengendalikan proporsi penemuan keliru yang diharapkan, \
                 bukan peluang satu kesalahan pun; selangnya memakai taraf menurut \
                 peringkat nilai-p mentah pasangan itu.",
                "Uses the pooled error of all groups, so it assumes equal variances. Its \
                 adjustment controls the expected proportion of false discoveries, not the \
                 chance of any error; the intervals use the level of each pair's raw-p rank.",
            ),
            Kind::Sidak => w(
                "Memakai galat gabungan semua kelompok, sehingga menganggap variansnya sama. \
                 Setiap nilai-p diubah dengan 1-(1-p) berpangkat banyaknya pasangan, dan \
                 selangnya memakai taraf Sidak yang bersesuaian.",
                "Uses the pooled error of all groups, so it assumes equal variances. Each \
                 p-value is transformed as 1-(1-p) to the number of pairs, and the intervals \
                 use the matching Sidak level.",
            ),
        }
    }

    fn statistic_name(&self) -> Words {
        match self.0 {
            Kind::Dunn => w("z", "z"),
            Kind::Tukey | Kind::GamesHowell => w("q", "q"),
            _ => w("t", "t"),
        }
    }
}

impl Method for Posthoc {
    fn descriptor(&self) -> MethodDescriptor {
        let (id, title_id, title_en, desc_id, desc_en, verification, sources): (
            &str,
            &str,
            &str,
            &str,
            &str,
            VerificationLevel,
            Vec<&str>,
        ) = match self.0 {
            Kind::Tukey => (
                "general.posthoc.tukey",
                "Uji Tukey",
                "Tukey's test",
                "Membandingkan semua pasangan rata-rata kelompok secara simultan dengan distribusi \
                 jangkuan pelajar dan memberi interval kepercayaan serentak; untuk ukuran kelompok \
                 yang tidak sama dipakai bentuk Tukey-Kramer.",
                "Compares all pairs of group means simultaneously with the studentized range \
                 distribution and gives simultaneous confidence intervals; the Tukey-Kramer form \
                 is used for unequal group sizes.",
                VerificationLevel::Published,
                vec![
                    "NIST e-Handbook 7.4.7.1: simultaneous intervals for the four-group example",
                    "Stata manual, pwcompare: Tukey adjusted p-values and intervals for fertilizer data",
                ],
            ),
            Kind::Bonferroni => (
                "general.posthoc.bonferroni",
                "Uji Bonferroni",
                "Bonferroni's test",
                "Membandingkan semua pasangan rata-rata kelompok dengan galat gabungan model satu \
                 arah, mengalikan nilai-p setiap pasangan dengan banyaknya pasangan.",
                "Compares all pairs of group means with the pooled error of the one-way model, \
                 multiplying each p-value by the number of pairs.",
                VerificationLevel::Published,
                vec![
                    "Printed SPSS Bonferroni output (Purdue course handout): adjusted significances \
                     and intervals, from the printed differences and within-group mean square",
                ],
            ),
            Kind::GamesHowell => (
                "general.posthoc.games_howell",
                "Uji Games-Howell",
                "Games-Howell test",
                "Membandingkan semua pasangan rata-rata kelompok tanpa menganggap varians sama, \
                 dengan derajat bebas Welch untuk setiap pasangan.",
                "Compares all pairs of group means without assuming equal variances, with Welch \
                 degrees of freedom for each pair.",
                VerificationLevel::Published,
                vec![
                    "rstatix manual, games_howell_test: ToothGrowth results by dose and within \
                     supplement (printed to three significant figures)",
                ],
            ),
            Kind::Scheffe => (
                "general.posthoc.scheffe",
                "Uji Scheffe",
                "Scheffe's test",
                "Membandingkan semua pasangan rata-rata kelompok dengan metode Scheffe untuk \
                 semua kontras, memakai galat gabungan model satu arah dan nilai kritis F.",
                "Compares all pairs of group means with Scheffe's method for all contrasts, \
                 using the pooled error of the one-way model and the F critical value.",
                VerificationLevel::ReferenceImpl,
                vec![
                    "Independent recomputation with SciPy 1.17 F and t tails of Scheffe (1953) on the \
                     NIST four-group example: S 3.117148 at the 5% level; with two groups it \
                     reduces to the pooled t test",
                ],
            ),
            Kind::Dunnett => (
                "general.posthoc.dunnett",
                "Uji Dunnett",
                "Dunnett's test",
                "Membandingkan setiap kelompok dengan kelompok pertama (kontrol) secara \
                 serentak dengan distribusi t multivariat Dunnett, memakai galat gabungan \
                 model satu arah.",
                "Compares each group with the first group (the control) simultaneously \
                 through Dunnett's multivariate t distribution, using the pooled error of \
                 the one-way model.",
                VerificationLevel::Published,
                vec![
                    "SciPy 1.17 stats.dunnett on the NIST example against the first group: \
                     critical value 2.592321 and adjusted p-values 0.013020, 0.001204, \
                     0.992403 at the 5% level",
                ],
            ),
            Kind::Dunn => (
                "general.posthoc.dunn",
                "Uji Dunn",
                "Dunn's test",
                "Membandingkan semua pasangan rata-rata peringkat kelompok dengan statistik \
                 z Dunn dan penyesuaian Bonferroni, tanpa menganggap varians sama.",
                "Compares all pairs of group mean ranks with Dunn's z statistic and \
                 Bonferroni's adjustment, without assuming equal variances.",
                VerificationLevel::ReferenceImpl,
                vec![
                    "Independent recomputation of Dunn (1964) average ranks on the NIST \
                     example (mean ranks 5.6, 14.0, 16.5, 5.9); the two-group case against \
                     the asymptotic Mann-Whitney p-value",
                ],
            ),
            Kind::Holm => (
                "general.posthoc.holm",
                "Uji Holm",
                "Holm's test",
                "Membandingkan semua pasangan rata-rata kelompok dengan galat gabungan model \
                 satu arah dan penyesuaian Holm yang bertahap menurun menurut nilai-p mentah.",
                "Compares all pairs of group means with the pooled error of the one-way \
                 model and Holm's step-down adjustment ordered by the raw p-values.",
                VerificationLevel::ReferenceImpl,
                vec![
                    "Independent recomputation with SciPy 1.17 t tails applying Holm (1979) to the \
                     NIST example: adjusted p-values 0.019579, 0.002610, 0.829188, 0.533021, \
                     0.023263, 0.003434 in pair order",
                ],
            ),
            Kind::BenjaminiHochberg => (
                "general.posthoc.benjamini_hochberg",
                "Uji Benjamini-Hochberg",
                "Benjamini-Hochberg test",
                "Membandingkan semua pasangan rata-rata kelompok dengan galat gabungan model \
                 satu arah dan penyesuaian Benjamini-Hochberg atas proporsi penemuan keliru.",
                "Compares all pairs of group means with the pooled error of the one-way \
                 model and the Benjamini-Hochberg adjustment of the false discovery \
                 proportion.",
                VerificationLevel::ReferenceImpl,
                vec![
                    "Independent recomputation with SciPy 1.17 t tails applying Benjamini and \
                     Hochberg (1995) to the NIST example: adjusted p-values 0.009789, 0.002061, \
                     0.829188, 0.319812, 0.011632, 0.002061 in pair order",
                ],
            ),
            Kind::Sidak => (
                "general.posthoc.sidak",
                "Uji Sidak",
                "Sidak's test",
                "Membandingkan semua pasangan rata-rata kelompok dengan galat gabungan model \
                 satu arah dan penyesuaian Sidak atas nilai-p setiap pasangan.",
                "Compares all pairs of group means with the pooled error of the one-way \
                 model and Sidak's adjustment of each pair's p-value.",
                VerificationLevel::ReferenceImpl,
                vec![
                    "Independent recomputation with SciPy 1.17 t tails applying Sidak (1967) to the \
                     NIST example: critical value 2.998141 and adjusted p-values 0.029011, \
                     0.002607, 0.999975, 0.844273, 0.045634, 0.004114 at the 5% level",
                ],
            ),
        };
        let mut descriptor = slots(
            MethodDescriptor::new(id, title_id, title_en)
                .with_description(desc_id, desc_en)
                .with_profiles(&PROFILES),
        )
        .with_option(level_option())
        .with_option(missing_option("pairwise"))
        .with_option(charts_option())
        .with_verification(verification, &sources);
        for reference in match self.0 {
            Kind::Tukey => vec![kramer(), hayter()],
            Kind::Bonferroni => vec![dunn_1961()],
            Kind::GamesHowell => vec![games_howell_ref(), sauder()],
            Kind::Scheffe => vec![scheffe_ref()],
            Kind::Dunnett => vec![dunnett_ref()],
            Kind::Dunn => vec![dunn_ref()],
            Kind::Holm => vec![holm_ref()],
            Kind::BenjaminiHochberg => vec![benjamini_hochberg_ref()],
            Kind::Sidak => vec![sidak_ref()],
        } {
            descriptor = descriptor.with_reference(reference);
        }
        descriptor
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate(cx, request, LEVELS)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let level = level(request);
        let alpha = alpha(level);
        let mut comparison = Comparison::new(cx, request, self.descriptor())?;
        let decimals = comparison.sets.iter().map(|set| scale_decimals(&set.units));
        let decimals = decimals.max().unwrap_or(2);

        let mut analysed = Vec::new();
        for set in &comparison.sets {
            let (groups, mse, df) = analyse(set);
            let pairs = if self.0 == Kind::Dunn {
                dunn(&parts(set), alpha)
            } else {
                self.pairs(&groups, mse, df, alpha)
            };
            analysed.push((groups, mse, df, pairs));
        }
        let fine = decimals_for(
            analysed
                .iter()
                .flat_map(|(_, _, _, pairs)| pairs.iter().map(|pair| pair.se))
                .filter(|se| se.is_finite()),
        );
        let [lower, upper] = limit_columns(level, decimals);
        let mut table = comparison
            .table(
                cx,
                "comparisons",
                w("Perbandingan berpasangan", "Pairwise comparisons"),
            )
            .column(Column::text("contrast", w("Selisih", "Difference")))
            .column(Column::num(
                "difference",
                w("Selisih rata-rata", "Mean difference"),
                decimals,
            ))
            .column(Column::num("se", w("Galat baku", "Standard error"), fine))
            .column(Column::num("statistic", self.statistic_name(), 3))
            .column(Column::num("df", w("db", "df"), 2))
            .column(Column::p("p", w("p", "p")))
            .column(lower)
            .column(upper);
        table.note(self.note());

        let drawn = !comparison.charts.is_empty() && comparison.sets.len() <= CHART_SETS;
        let mut plots = Vec::new();
        for (index, (set, (groups, mse, df, pairs))) in
            comparison.sets.iter().zip(&analysed).enumerate()
        {
            cx.check_cancelled()?;
            let names: Vec<Words> = set.units.iter().map(group_name).collect();
            if groups.len() < 2 {
                let reason = w(
                    "diperlukan sedikitnya dua kelompok yang berisi kasus",
                    "at least two groups with cases are needed",
                );
                let mut line = set.lead.clone();
                line.push(
                    contrast(&w("kelompok 1", "group 1"), &w("kelompok 2", "group 2")).into(),
                );
                line.extend(vec![Cell::Undefined(reason); 7]);
                table.row(line);
                continue;
            }
            let pooled = pooled_reason(*mse, *df);
            for pair in pairs {
                let reason = if pair.p.is_finite() {
                    pooled.clone()
                } else {
                    match self.0 {
                        Kind::GamesHowell => {
                            games_reason(&groups[pair.first], &groups[pair.second])
                        }
                        Kind::Dunn => dunn_reason(),
                        Kind::Dunnett if groups.len() > DUNNETT_MAX + 1 => dunnett_limit_reason(),
                        _ => pooled.clone(),
                    }
                };
                let tested = pair.p.is_finite();
                let cell = |value: f64| {
                    if tested {
                        Cell::Number(value)
                    } else {
                        Cell::Undefined(reason.clone())
                    }
                };
                let mut line = set.lead.clone();
                line.push(contrast(&names[pair.first], &names[pair.second]).into());
                line.extend([
                    Cell::Number(pair.difference),
                    cell(pair.se),
                    cell(pair.statistic),
                    cell(pair.df),
                    cell(pair.p),
                    cell(pair.lower),
                    cell(pair.upper),
                ]);
                table.row(line);
            }
            if drawn
                && !pairs.is_empty()
                && pairs.len() <= CHART_PAIRS
                && pairs.iter().all(|pair| pair.p.is_finite())
            {
                let labels: Vec<Words> = pairs
                    .iter()
                    .map(|pair| contrast(&names[pair.first], &names[pair.second]))
                    .collect();
                let pick = |get: fn(&Pair) -> f64| pairs.iter().map(get).collect::<Vec<_>>();
                let mut plot = ChartBuilder::new(
                    &format!("differences_{}", index + 1),
                    ChartKind::Generic,
                    Words::new(
                        format!("Selisih rata-rata: {}", set.title.id),
                        format!("Mean differences: {}", set.title.en),
                    ),
                    w("Pasangan", "Pair"),
                    set.title.clone(),
                );
                let name = Words::new(
                    format!("Selisih dan IK {level}%"),
                    format!("Difference and {level}% CI"),
                );
                plot.series(
                    Trace::points(
                        name,
                        Positions::Names(&labels),
                        &pick(|pair| pair.difference),
                    )
                    .with_interval(&pick(|pair| pair.lower), &pick(|pair| pair.upper)),
                );
                plots.push(plot.build());
            }
        }
        comparison.tables.push(table.build());
        comparison.charts.splice(0..0, plots);
        Ok(comparison.finish())
    }
}

fn kramer() -> Reference {
    Reference::new(
        "kramer_1956",
        "Kramer, C. Y. (1956). Extension of multiple range tests to group means with unequal \
         numbers of replications. Biometrics, 12(3), 307.",
        "Bentuk Tukey-Kramer untuk ukuran kelompok yang tidak sama.",
        "The Tukey-Kramer form for unequal group sizes.",
    )
    .with_doi("10.2307/3001469")
    .verified()
}

fn hayter() -> Reference {
    Reference::new(
        "hayter_1984",
        "Hayter, A. J. (1984). A proof of the conjecture that the Tukey-Kramer multiple \
         comparisons procedure is conservative. Annals of Statistics, 12(1), 61-75.",
        "Prosedur ini konservatif untuk ukuran kelompok yang tidak sama dan tidak memerlukan uji F sebelumnya.",
        "The procedure is conservative for unequal group sizes and needs no preceding F test.",
    )
    .with_doi("10.1214/aos/1176346392")
    .verified()
}

fn dunn_1961() -> Reference {
    Reference::new(
        "dunn_1961",
        "Dunn, O. J. (1961). Multiple comparisons among means. Journal of the American Statistical \
         Association, 56(293), 52-64.",
        "Perbandingan semua pasangan rata-rata dengan penyesuaian Bonferroni.",
        "Bonferroni-adjusted comparisons of all pairs of means.",
    )
    .with_doi("10.1080/01621459.1961.10482090")
    .verified()
}

fn games_howell_ref() -> Reference {
    Reference::new(
        "games_howell_1976",
        "Games, P. A., & Howell, J. F. (1976). Pairwise multiple comparison procedures with \
         unequal N's and/or variances: A Monte Carlo study. Journal of Educational Statistics, \
         1(2), 113-125.",
        "Prosedur untuk ukuran kelompok dan varians yang tidak sama.",
        "The procedure for unequal group sizes and variances.",
    )
    .with_doi("10.3102/10769986001002113")
    .verified()
}

fn sauder() -> Reference {
    Reference::new(
        "sauder_demars_2019",
        "Sauder, D. C., & DeMars, C. E. (2019). An updated recommendation for multiple \
         comparisons. Advances in Methods and Practices in Psychological Science, 2(1), 26-44.",
        "Rekomendasi prosedur ini bila asumsi dilanggar, dan kecenderungannya yang liberal untuk kelompok yang sangat kecil.",
        "The recommendation of this procedure when assumptions are violated, and its liberal \
         tendency with very small groups.",
    )
    .with_doi("10.1177/2515245918808784")
    .verified()
}

fn scheffe_ref() -> Reference {
    Reference::new(
        "scheffe_1953",
        "Scheffe, H. (1953). A method for judging all contrasts in the analysis of variance. \
         Annals of Mathematical Statistics, 24(2), 167-194.",
        "Metode Scheffe untuk semua kontras, dipakai di sini untuk pasangan.",
        "Scheffe's method for all contrasts, used here for the pairs.",
    )
    .with_doi("10.2307/2333100")
    .verified()
}

fn dunnett_ref() -> Reference {
    Reference::new(
        "dunnett_1955",
        "Dunnett, C. W. (1955). A multiple comparison procedure for comparing several \
         treatments with a control. Journal of the American Statistical Association, \
         50(272), 1096-1121.",
        "Perbandingan banyak kelompok dengan satu kontrol.",
        "Comparisons of several groups with one control.",
    )
    .with_doi("10.1080/01621459.1955.10501294")
    .verified()
}

fn dunn_ref() -> Reference {
    Reference::new(
        "dunn_1964",
        "Dunn, O. J. (1964). Multiple comparisons using rank sums. Technometrics, 6(3), \
         241-252.",
        "Perbandingan berpasangan atas jumlah peringkat dengan penyesuaian Bonferroni.",
        "Pairwise comparisons of rank sums with Bonferroni's adjustment.",
    )
    .with_doi("10.1080/00401706.1964.10490181")
    .verified()
}

fn holm_ref() -> Reference {
    Reference::new(
        "holm_1979",
        "Holm, S. (1979). A simple sequentially rejective multiple test procedure. \
         Scandinavian Journal of Statistics, 6(2), 65-70.",
        "Prosedur Bonferroni yang menolak secara bertahap menurut urutan nilai-p.",
        "The sequentially rejective Bonferroni procedure ordered by the p-values.",
    )
    .verified()
}

fn benjamini_hochberg_ref() -> Reference {
    Reference::new(
        "benjamini_hochberg_1995",
        "Benjamini, Y., & Hochberg, Y. (1995). Controlling the false discovery rate: A \
         practical and powerful approach to multiple testing. Journal of the Royal \
         Statistical Society B, 57(1), 289-300.",
        "Penyesuaian atas proporsi penemuan keliru yang diharapkan.",
        "Adjustment of the expected false discovery proportion.",
    )
    .with_doi("10.1111/j.2517-6161.1995.tb02031.x")
    .verified()
}

fn sidak_ref() -> Reference {
    Reference::new(
        "sidak_1967",
        "Sidak, Z. (1967). Rectangular confidence regions for the means of multivariate \
         normal distributions. Journal of the American Statistical Association, 62(318), \
         626-633.",
        "Wilayah kepercayaan persegi panjang dan pertidaksamaan Sidak.",
        "Rectangular confidence regions and Sidak's inequality.",
    )
    .with_doi("10.2307/2283989")
    .verified()
}
