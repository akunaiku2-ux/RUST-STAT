//! `general.nonpar`: rank tests and goodness of fit. Specification: `docs/literature/nonpar.md`.

mod friedman;
mod gof;
mod ks;
mod runs;
mod signed;
mod trend;

pub use ks::{KsOne, KsTwo, kolmogorov_sf, ks_one_sample, ks_two_sample};
pub use runs::{Runs, runs_test};
pub use signed::{
    Alternative, Sign, Signed, ZeroRule, sign_interval, sign_p, sign_test, wilcoxon,
};
pub use trend::{Jonckheere, Mood, jonckheere, jonckheere_p, mood_median};

use stat_contract::{
    EngineError, MethodDescriptor, MethodRequest, MethodResult, OptionSpec, Profile, Reference,
    ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_math::distribution::{ChiSquared, Continuous, Normal};
use stat_math::summation::sum;
use stat_report::{Cell, Column, Words, decimals_for};

use crate::comparison::{Comparison, charts_option, slots, validate};
use crate::descriptives::{Unit, limit_columns, scale_decimals};
use crate::frame::{alpha, level, level_option, missing_option, w};

/// The most groups of the Kruskal-Wallis test.
const LEVELS: usize = 100;

/// The most counted state updates for an exact distribution.
const WORK: u64 = 40_000_000;

/// The most pairwise differences (or Walsh averages) formed for an estimate.
const PAIRS: usize = 2_000_000;

const PROFILES: [Profile; 3] = [Profile::Neutral, Profile::Spss, Profile::Stata];

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(MannWhitney);
    registry.register(KruskalWallis);
    friedman::register(registry);
    gof::register(registry);
    signed::register(registry);
    trend::register(registry);
    runs::register(registry);
    ks::register(registry);
}

/// Average ranks of the values, in input order; ties share the mean of their positions.
pub(crate) fn average_ranks(values: &[f64]) -> Vec<f64> {
    let mut order: Vec<usize> = (0..values.len()).collect();
    order.sort_unstable_by(|&a, &b| values[a].total_cmp(&values[b]));
    let mut ranks = vec![0.0; values.len()];
    let mut i = 0;
    while i < order.len() {
        let mut j = i + 1;
        while j < order.len() && values[order[j]] == values[order[i]] {
            j += 1;
        }
        let average = ((i + 1 + j) as f64) / 2.0;
        for &index in &order[i..j] {
            ranks[index] = average;
        }
        i = j;
    }
    ranks
}

/// The sum of `t^3 - t` over the tie groups of the values.
pub(crate) fn tie_cubic(values: &[f64]) -> f64 {
    let mut sorted: Vec<f64> = values.to_vec();
    sorted.sort_unstable_by(|a, b| a.total_cmp(b));
    let mut total = 0.0;
    let mut i = 0;
    while i < sorted.len() {
        let mut j = i + 1;
        while j < sorted.len() && sorted[j] == sorted[i] {
            j += 1;
        }
        let t = (j - i) as f64;
        if t > 1.0 {
            total += t * t * t - t;
        }
        i = j;
    }
    total
}

/// The distribution of the sums of `choose` items drawn from doubled average ranks, as
/// (sum, probability) pairs in increasing order. `None` when the counted updates would exceed
/// the work budget.
pub(crate) fn subset_distribution(items_in: &[i64], choose: usize) -> Option<Vec<(i64, f64)>> {
    let mut items: Vec<i64> = items_in.to_vec();
    items.sort_unstable();
    let n = items.len();
    if choose > n {
        return None;
    }
    let mut prefix = vec![0_i64; n + 1];
    for i in 0..n {
        prefix[i + 1] = prefix[i] + items[i];
    }
    let mut work: u64 = 0;
    for i in 1..=n {
        for c in 1..=i.min(choose) {
            let lo = prefix[c];
            let hi = prefix[i] - prefix[i - c];
            work += (hi - lo + 1) as u64;
            if work > WORK {
                return None;
            }
        }
    }
    let width = |c: usize| (prefix[n] - prefix[n - c] - prefix[c] + 1) as usize;
    let mut dp: Vec<Vec<f64>> = (0..=choose).map(|c| vec![0.0; width(c)]).collect();
    dp[0][0] = 1.0;
    for (i, &value) in items.iter().enumerate() {
        for c in (1..=(i + 1).min(choose)).rev() {
            let lo = prefix[c];
            let hi = prefix[i + 1] - prefix[i + 1 - c];
            let prev_lo = prefix[c - 1];
            for s in lo..=hi {
                let from = s - value;
                if from < prev_lo {
                    continue;
                }
                let from_index = (from - prev_lo) as usize;
                if from_index >= dp[c - 1].len() {
                    continue;
                }
                let count = dp[c - 1][from_index];
                if count != 0.0 {
                    dp[c][(s - lo) as usize] += count;
                }
            }
        }
    }
    let total = sum(&dp[choose]);
    if total == 0.0 || !total.is_finite() {
        return None;
    }
    Some(
        dp[choose]
            .iter()
            .enumerate()
            .filter(|&(_, &count)| count > 0.0)
            .map(|(index, &count)| (prefix[choose] + index as i64, count / total))
            .collect(),
    )
}

/// The distribution of the sums of all subsets of doubled ranks (the sign-flip distribution of
/// the signed-rank test). `None` over the work budget.
pub(crate) fn sign_distribution(items: &[i64]) -> Option<Vec<(i64, f64)>> {
    if items.iter().any(|&item| item < 0) {
        return None;
    }
    let total: i64 = items.iter().sum();
    let work = items.len() as u64 * (total as u64 + 1);
    if work > WORK {
        return None;
    }
    let mut dp = vec![0.0; total as usize + 1];
    dp[0] = 1.0;
    let mut top = 0_usize;
    for &item in items {
        let step = item as usize;
        for s in (step..=(top + step)).rev() {
            dp[s] += dp[s - step];
        }
        top += step;
    }
    let sum_all = sum(&dp);
    if sum_all == 0.0 {
        return None;
    }
    Some(
        dp.iter()
            .enumerate()
            .filter(|&(_, &count)| count > 0.0)
            .map(|(index, &count)| (index as i64, count / sum_all))
            .collect(),
    )
}

/// The two-sided probability of a value at least as far from `total / 2` as `observed`, both on
/// the doubled scale (`total` may be odd, when the centre is a half-integer).
pub(crate) fn distance_p(dist: &[(i64, f64)], observed: i64, total: i64) -> f64 {
    let reach = (2 * observed - total).abs();
    dist.iter()
        .filter(|&&(value, _)| (2 * value - total).abs() >= reach)
        .map(|&(_, p)| p)
        .sum()
}

/// The largest value whose lower tail does not exceed `alpha / 2`; one below the smallest value
/// when every lower tail is larger.
pub(crate) fn critical_low(dist: &[(i64, f64)], alpha: f64) -> i64 {
    let mut tail = 0.0;
    let mut found = dist.first().map_or(-1, |&(value, _)| value - 1);
    for &(value, p) in dist {
        tail += p;
        if tail <= alpha / 2.0 {
            found = value;
        } else {
            break;
        }
    }
    found
}

/// The smallest value whose upper tail does not exceed `alpha / 2`; one above the largest value
/// when every upper tail is larger.
pub(crate) fn critical_high(dist: &[(i64, f64)], alpha: f64) -> i64 {
    let mut tail = 0.0;
    let mut found = dist.last().map_or(0, |&(value, _)| value + 1);
    for &(value, p) in dist.iter().rev() {
        tail += p;
        if tail <= alpha / 2.0 {
            found = value;
        } else {
            break;
        }
    }
    found
}

/// The median of an ascending slice.
pub(crate) fn median_sorted(sorted: &[f64]) -> f64 {
    let middle = sorted.len() / 2;
    if sorted.len() % 2 == 1 {
        sorted[middle]
    } else {
        (sorted[middle - 1] + sorted[middle]) / 2.0
    }
}

/// Twice the count of entries above `value`, plus the count of entries equal to it.
fn count_twice(sorted: &[f64], value: f64) -> i64 {
    let end = sorted.partition_point(|&x| x <= value);
    let start = sorted.partition_point(|&x| x < value);
    2 * (sorted.len() - end) as i64 + (end - start) as i64
}

/// The inversion interval of a sorted set of differences or Walsh averages: the smallest and
/// largest entries whose doubled count lies strictly between the critical values. Falls back to
/// the extreme entries when no entry qualifies.
pub(crate) fn interval(sorted: &[f64], low: i64, high: i64) -> (f64, f64) {
    let mut lower = *sorted.last().unwrap_or(&0.0);
    let mut index = 0;
    while index < sorted.len() {
        let value = sorted[index];
        if count_twice(sorted, value) < high {
            lower = value;
            break;
        }
        index = sorted.partition_point(|&x| x <= value);
    }
    let mut upper = *sorted.first().unwrap_or(&0.0);
    let mut index = sorted.len();
    while index > 0 {
        let value = sorted[index - 1];
        if count_twice(sorted, value) > low {
            upper = value;
            break;
        }
        index = sorted.partition_point(|&x| x < value);
    }
    (lower, upper)
}

/// Doubling the average ranks: exact integers.
pub(crate) fn doubled(ranks: &[f64]) -> Vec<i64> {
    ranks
        .iter()
        .map(|&rank| (2.0 * rank).round() as i64)
        .collect()
}

fn reference(
    id: &'static str,
    citation: &'static str,
    doi: &'static str,
    why_id: &'static str,
    why_en: &'static str,
) -> Reference {
    Reference::new(id, citation, why_id, why_en)
        .with_doi(doi)
        .verified()
}

fn group_name(unit: &Unit) -> Words {
    match unit.lead.last() {
        Some(Cell::Words(name)) => name.clone(),
        _ => unit.name.clone(),
    }
}

fn reason_two_groups() -> Words {
    w(
        "diperlukan sedikitnya dua kelompok yang berisi kasus",
        "at least two groups with cases are needed",
    )
}

fn reason_weighted() -> Words {
    w(
        "kasus berbobot tidak didukung oleh uji peringkat ini",
        "weighted cases are not supported by this rank test",
    )
}

fn weighted(unit: &Unit) -> bool {
    unit.values
        .weights
        .as_ref()
        .is_some_and(|weights| weights.iter().any(|&weight| weight != 1.0))
}

/// One Mann-Whitney comparison of the samples `first` and `second`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Whitney {
    /// The rank sum of the first sample.
    pub rank_sum: f64,
    /// `U` of the first sample.
    pub u: f64,
    /// The expectation of `U`.
    pub expected: f64,
    /// The tie-corrected permutation variance of `U`.
    pub variance: f64,
    /// The standardized statistic; `NaN` when the variance is zero.
    pub z: f64,
    /// The two-sided asymptotic p-value; `NaN` when the variance is zero.
    pub p: f64,
}

/// The Mann-Whitney test of two samples, optionally with the continuity correction.
pub fn mann_whitney(first: &[f64], second: &[f64], continuity: bool) -> Whitney {
    let n1 = first.len() as f64;
    let n2 = second.len() as f64;
    let pooled: Vec<f64> = first.iter().chain(second).copied().collect();
    let ranks = average_ranks(&pooled);
    let rank_sum = sum(&ranks[..first.len()]);
    let u = rank_sum - n1 * (n1 + 1.0) / 2.0;
    let expected = n1 * n2 / 2.0;
    let n = n1 + n2;
    let variance = if n > 1.0 && n1 > 0.0 && n2 > 0.0 {
        (n1 * n2 / 12.0) * ((n + 1.0) - tie_cubic(&pooled) / (n * (n - 1.0)))
    } else {
        0.0
    };
    let (z, p) = standardize(u - expected, variance, continuity);
    Whitney {
        rank_sum,
        u,
        expected,
        variance,
        z,
        p,
    }
}

/// The z statistic and two-sided p-value of a deviation with the given variance, shrinking the
/// deviation by half a unit when `continuity` asks for the correction.
pub(crate) fn standardize(deviation: f64, variance: f64, continuity: bool) -> (f64, f64) {
    if variance <= 0.0 || variance.is_nan() {
        return (f64::NAN, f64::NAN);
    }
    let shrink = if continuity {
        (deviation.abs() - 0.5).max(0.0)
    } else {
        deviation.abs()
    };
    let z = shrink.copysign(deviation) / variance.sqrt();
    let p = 2.0 * Normal::standard().sf(z.abs());
    (z, p)
}

/// The critical values of a statistic on the doubled scale: exact from its distribution when
/// given, otherwise from the normal approximation (the correction widens them by one doubled
/// unit).
pub(crate) fn critical_bounds(
    exact: Option<&[(i64, f64)]>,
    mean: f64,
    variance: f64,
    alpha: f64,
    continuity: bool,
) -> (i64, i64) {
    if let Some(dist) = exact {
        return (critical_low(dist, alpha), critical_high(dist, alpha));
    }
    let reach = Normal::standard().upper_quantile(alpha / 2.0) * variance.sqrt();
    let pad = if continuity { 0.5 } else { 0.0 };
    (
        (2.0 * (mean - reach - pad)).floor() as i64,
        (2.0 * (mean + reach + pad)).ceil() as i64,
    )
}

struct MannWhitney;

impl Method for MannWhitney {
    fn descriptor(&self) -> MethodDescriptor {
        slots(
            MethodDescriptor::new(
                "general.nonpar.mann_whitney",
                "Uji Mann-Whitney",
                "Mann-Whitney U test",
            )
            .with_description(
                "Membandingkan dua kelompok bebas lewat peringkat gabungannya dan distribusi \
                 permutasi nilai U; juga melaporkan peluang suatu kasus dari kelompok pertama \
                 melebihi kasus dari kelompok kedua dan estimasi Hodges-Lehmann.",
                "Compares two independent groups through their pooled ranks and the permutation \
                 distribution of U; also reports the probability that a case from the first \
                 group exceeds a case from the second and the Hodges-Lehmann estimate.",
            )
            .with_profiles(&PROFILES),
        )
        .with_option(level_option())
        .with_option(
            OptionSpec::boolean("exact_p", "Nilai-p eksak", "Exact p-value", true)
                .with_default_for(Profile::Spss, false),
        )
        .with_option(OptionSpec::boolean(
            "continuity_correction",
            "Koreksi kontinuitas",
            "Continuity correction",
            false,
        ))
        .with_option(missing_option("pairwise"))
        .with_option(charts_option())
        .with_verification(
            VerificationLevel::Published,
            &[
                "NIST e-Handbook 7.3.5: wafer ranks, U and z (tie-corrected from the printed data); U recomputed with SciPy 1.17.1 (P-101), whose asymptotic p uses continuity correction",
                "Exact p-value and interval by enumeration over the C(22,11) rank assignments",
            ],
        )
        .with_reference(reference(
            "mann_whitney_1947",
            "Mann, H. B., & Whitney, D. R. (1947). On a test of whether one of two random \
             variables is stochastically larger than the other. Annals of Mathematical \
             Statistics, 18(1), 50-60.",
            "10.1214/aoms/1177730491",
            "Definisi nilai U dan hipotesisnya.",
            "The definition of U and its hypothesis.",
        ))
        .with_reference(reference(
            "divine_2018",
            "Divine, G. W., Norton, H. J., Barón, A. E., & Juarez-Colunga, E. (2018). The \
             Wilcoxon-Mann-Whitney procedure fails as a test of medians. The American \
             Statistician, 72(3), 278-286.",
            "10.1080/00031305.2017.1305291",
            "Uji ini menguji peluang, bukan kesamaan median, kecuali dalam model pergeseran.",
            "The test concerns the probability, not equal medians, except under a shift model.",
        ))
        .with_reference(reference(
            "hodges_lehmann_1963",
            "Hodges, J. L., & Lehmann, E. L. (1963). Estimates of location based on rank tests. \
             Annals of Mathematical Statistics, 34(2), 598-611.",
            "10.1214/aoms/1177704172",
            "Estimasi Hodges-Lehmann sebagai median semua selisih berpasangan.",
            "The Hodges-Lehmann estimate as the median of all pairwise differences.",
        ))
        .with_reference(reference(
            "bauer_1972",
            "Bauer, D. F. (1972). Constructing confidence sets using rank statistics. Journal of \
             the American Statistical Association, 67(339), 687-690.",
            "10.1080/01621459.1972.10481279",
            "Interval kepercayaan dengan membalik uji peringkat.",
            "Confidence intervals by inverting the rank test.",
        ))
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate(cx, request, 2)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let level = level(request);
        let alpha = alpha(level);
        let exact_on = request.option_bool("exact_p") != Some(false);
        let continuity = request.option_bool("continuity_correction") == Some(true);
        let mut comparison = Comparison::new(cx, request, self.descriptor())?;
        let decimals = comparison
            .sets
            .iter()
            .map(|set| scale_decimals(&set.units))
            .max()
            .unwrap_or(2);
        let [lower, upper] = limit_columns(level, decimals);

        let mut ranks_table = comparison
            .table(cx, "ranks", w("Peringkat", "Ranks"))
            .column(Column::text("group", w("Kelompok", "Group")))
            .column(Column::int("n", w("N", "N")))
            .column(Column::num(
                "rank_sum",
                w("Jumlah peringkat", "Rank sum"),
                1,
            ))
            .column(Column::num(
                "mean_rank",
                w("Peringkat rata-rata", "Mean rank"),
                decimals,
            ));
        let mut tests = comparison
            .table(cx, "tests", w("Uji Mann-Whitney", "Mann-Whitney test"))
            .column(Column::num("u", w("U", "U"), 1))
            .column(Column::num("expected", w("Harapan U", "Expected U"), 1))
            .column(Column::num(
                "variance",
                w("Varians", "Variance"),
                decimals_for(
                    comparison
                        .sets
                        .iter()
                        .flat_map(|set| set.units.iter().map(|unit| unit.moments.variance)),
                ),
            ))
            .column(Column::num("z", w("z", "z"), decimals))
            .column(Column::p("p", w("p", "p")))
            .column(Column::p("p_exact", w("p eksak", "Exact p")))
            .column(Column::num(
                "superiority",
                w("P(X > Y) + P(X = Y)/2", "P(X > Y) + P(X = Y)/2"),
                3,
            ))
            .column(Column::num(
                "hl",
                w("Estimasi Hodges-Lehmann", "Hodges-Lehmann estimate"),
                decimals,
            ))
            .column(lower)
            .column(upper);
        tests.note(w(
            "Hipotesis nolnya adalah P(X > Y) + P(X = Y)/2 = 1/2, bukan kesamaan median, \
             kecuali kedua distribusi hanya bergeser.",
            "The null hypothesis is P(X > Y) + P(X = Y)/2 = 1/2, not equal medians, unless the \
             two distributions differ only by a shift.",
        ));

        for set in &comparison.sets {
            cx.check_cancelled()?;
            let names: Vec<Words> = set.units.iter().map(group_name).collect();
            let outcome = mann_whitney_set(set, exact_on, continuity, alpha);
            for (index, (unit, name)) in set.units.iter().zip(&names).enumerate() {
                let mut line = set.lead.clone();
                let (sum_cell, mean_cell) = match &outcome {
                    SetOutcome::Ready(found) => {
                        let rank_sum = found.rank_sums[index];
                        let n = unit.values.values.len() as f64;
                        (Cell::Number(rank_sum), Cell::Number(rank_sum / n))
                    }
                    SetOutcome::Reason(reason) => (
                        Cell::Undefined(reason.clone()),
                        Cell::Undefined(reason.clone()),
                    ),
                };
                line.push(name.clone().into());
                line.extend([Cell::Number(unit.sample.n()), sum_cell, mean_cell]);
                ranks_table.row(line);
            }
            let mut line = set.lead.clone();
            match &outcome {
                SetOutcome::Reason(reason) => {
                    line.extend(vec![Cell::Undefined(reason.clone()); 10]);
                }
                SetOutcome::Ready(found) => {
                    let cell = |value: f64, reason: &Words| -> Cell {
                        if value.is_nan() {
                            Cell::Undefined(reason.clone())
                        } else {
                            Cell::Number(value)
                        }
                    };
                    line.extend([
                        Cell::Number(found.core.u),
                        Cell::Number(found.core.expected),
                        Cell::Number(found.core.variance),
                        cell(found.core.z, &found.zero_variance),
                        cell(found.core.p, &found.zero_variance),
                        match found.p_exact {
                            Some(p) => Cell::Number(p),
                            None => Cell::Undefined(found.exact_reason.clone()),
                        },
                        Cell::Number(found.superiority),
                        match found.hl {
                            Some(value) => Cell::Number(value),
                            None => Cell::Undefined(found.pairs_reason.clone()),
                        },
                        cell(found.lower, &found.interval_reason),
                        cell(found.upper, &found.interval_reason),
                    ]);
                }
            }
            tests.row(line);
        }
        comparison.tables.push(ranks_table.build());
        comparison.tables.push(tests.build());
        Ok(comparison.finish())
    }
}

fn reason_zero_variance() -> Words {
    w(
        "semua nilai sama; variansnya nol",
        "all values are tied; the variance is zero",
    )
}

fn reason_no_exact(requested: bool) -> Words {
    if requested {
        w(
            "terlalu banyak penugasan peringkat; hanya pendekatan asimtotik",
            "too many rank assignments; asymptotic only",
        )
    } else {
        w("nilai-p eksak tidak diminta", "exact p-value not requested")
    }
}

fn reason_too_many_pairs() -> Words {
    w(
        "terlalu banyak pasangan untuk estimasi Hodges-Lehmann",
        "too many pairs for the Hodges-Lehmann estimate",
    )
}

enum SetOutcome {
    Ready(Box<MwFound>),
    Reason(Words),
}

struct MwFound {
    core: Whitney,
    rank_sums: Vec<f64>,
    p_exact: Option<f64>,
    exact_reason: Words,
    superiority: f64,
    hl: Option<f64>,
    lower: f64,
    upper: f64,
    zero_variance: Words,
    interval_reason: Words,
    pairs_reason: Words,
}

fn mann_whitney_set(
    set: &crate::comparison::Set,
    exact_on: bool,
    continuity: bool,
    alpha: f64,
) -> SetOutcome {
    if set.units.len() != 2 {
        return SetOutcome::Reason(reason_two_groups());
    }
    if set.units.iter().any(weighted) {
        return SetOutcome::Reason(reason_weighted());
    }
    let first = &set.units[0].values.values;
    let second = &set.units[1].values.values;
    let core = mann_whitney(first, second, continuity);
    let n1 = first.len();
    let n2 = second.len();
    let total_rank = (n1 + n2) as f64 * ((n1 + n2 + 1) as f64) / 2.0;
    let rank_sums = vec![core.rank_sum, total_rank - core.rank_sum];

    let zero_variance = reason_zero_variance();
    let pairs_reason = reason_too_many_pairs();
    let (p_exact, exact_reason, crit) = if core.variance <= 0.0 {
        (None, zero_variance.clone(), None)
    } else if !exact_on {
        (None, reason_no_exact(false), None)
    } else {
        let mut pooled = first.clone();
        pooled.extend(second.iter().copied());
        let dr = doubled(&average_ranks(&pooled));
        match subset_distribution(&dr, n1) {
            Some(dist) => {
                let offset = (n1 * (n1 + 1)) as i64;
                let centre = (n1 * (n1 + n2 + 1)) as i64;
                let observed: i64 = dr[..n1].iter().sum();
                let p = distance_p(&dist, observed, 2 * centre);
                let crit = (
                    critical_low(&dist, alpha) - offset,
                    critical_high(&dist, alpha) - offset,
                );
                (Some(p), reason_no_exact(false), Some(crit))
            }
            None => (None, reason_no_exact(true), None),
        }
    };

    let (hl, lower, upper) = if n1.checked_mul(n2).is_none_or(|pairs| pairs > PAIRS) {
        (None, f64::NAN, f64::NAN)
    } else {
        let mut diffs: Vec<f64> = Vec::with_capacity(n1 * n2);
        for &x in first {
            for &y in second {
                diffs.push(x - y);
            }
        }
        diffs.sort_unstable_by(|a, b| a.total_cmp(b));
        if core.variance <= 0.0 {
            (Some(median_sorted(&diffs)), f64::NAN, f64::NAN)
        } else {
            let (lo, hi) = match crit {
                Some(crit) => crit,
                None => critical_bounds(None, core.expected, core.variance, alpha, continuity),
            };
            let (lower, upper) = interval(&diffs, lo, hi);
            (Some(median_sorted(&diffs)), lower, upper)
        }
    };

    SetOutcome::Ready(Box::new(MwFound {
        core,
        rank_sums,
        p_exact,
        exact_reason,
        superiority: core.u / (n1 * n2) as f64,
        hl,
        lower,
        upper,
        zero_variance: zero_variance.clone(),
        interval_reason: if core.variance <= 0.0 {
            zero_variance
        } else {
            pairs_reason.clone()
        },
        pairs_reason,
    }))
}

struct KruskalWallis;

#[derive(Debug, Clone, PartialEq)]
struct KwFound {
    rank_sums: Vec<f64>,
    h: f64,
    df: f64,
    p: f64,
    epsilon_squared: f64,
}

fn kruskal(groups: &[&[f64]]) -> KwFound {
    let pooled: Vec<f64> = groups
        .iter()
        .flat_map(|group| group.iter().copied())
        .collect();
    let ranks = average_ranks(&pooled);
    let n: f64 = pooled.len() as f64;
    let mut rank_sums = Vec::with_capacity(groups.len());
    let mut at = 0;
    for group in groups {
        rank_sums.push(sum(&ranks[at..at + group.len()]));
        at += group.len();
    }
    let squares: Vec<f64> = rank_sums
        .iter()
        .zip(groups)
        .map(|(r, group)| r * r / group.len() as f64)
        .collect();
    let uncorrected = 12.0 / (n * (n + 1.0)) * sum(&squares) - 3.0 * (n + 1.0);
    let correction = 1.0 - tie_cubic(&pooled) / (n * n * n - n);
    let h = if correction > 0.0 {
        (uncorrected / correction).max(0.0)
    } else {
        f64::NAN
    };
    let df = (groups.len() - 1) as f64;
    let p = if h.is_nan() {
        f64::NAN
    } else {
        ChiSquared::new(df).map(|law| law.sf(h)).unwrap_or(f64::NAN)
    };
    KwFound {
        rank_sums,
        h,
        df,
        p,
        epsilon_squared: h / (n - 1.0),
    }
}

impl Method for KruskalWallis {
    fn descriptor(&self) -> MethodDescriptor {
        slots(
            MethodDescriptor::new(
                "general.nonpar.kruskal_wallis",
                "Uji Kruskal-Wallis",
                "Kruskal-Wallis test",
            )
            .with_description(
                "Membandingkan lebih dari dua kelompok bebas lewat peringkat gabungannya; \
                 statistik H yang terkoreksi ikatan dibandingkan dengan distribusi \
                 chi-kuadrat.",
                "Compares more than two independent groups through their pooled ranks; the \
                 tie-corrected H statistic is judged against the chi-square distribution.",
            )
            .with_profiles(&PROFILES),
        )
        .with_option(missing_option("pairwise"))
        .with_option(charts_option())
        .with_verification(
            VerificationLevel::Published,
            &["NIST e-Handbook 7.4.1: investment-firm ranks and H (tie-corrected from the printed data)"],
        )
        .with_reference(reference(
            "kruskal_wallis_1952",
            "Kruskal, W. H., & Wallis, W. A. (1952). Use of ranks in one-criterion variance \
             analysis. Journal of the American Statistical Association, 47(260), 583-621.",
            "10.1080/01621459.1952.10483441",
            "Definisi statistik H.",
            "The definition of the H statistic.",
        ))
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate(cx, request, LEVELS)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let mut comparison = Comparison::new(cx, request, self.descriptor())?;
        let decimals = comparison
            .sets
            .iter()
            .map(|set| scale_decimals(&set.units))
            .max()
            .unwrap_or(2);

        let mut ranks_table = comparison
            .table(cx, "ranks", w("Peringkat", "Ranks"))
            .column(Column::text("group", w("Kelompok", "Group")))
            .column(Column::int("n", w("N", "N")))
            .column(Column::num(
                "rank_sum",
                w("Jumlah peringkat", "Rank sum"),
                1,
            ))
            .column(Column::num(
                "mean_rank",
                w("Peringkat rata-rata", "Mean rank"),
                decimals,
            ));
        let mut tests = comparison
            .table(cx, "tests", w("Uji Kruskal-Wallis", "Kruskal-Wallis test"))
            .column(Column::num("h", w("H", "H"), decimals))
            .column(Column::int("df", w("db", "df")))
            .column(Column::p("p", w("p", "p")))
            .column(Column::num(
                "epsilon_squared",
                w("Epsilon kuadrat", "Epsilon squared"),
                decimals,
            ));

        let tied = w(
            "semua nilai sama; faktor koreksinya nol",
            "all values are tied; the correction factor is zero",
        );
        for set in &comparison.sets {
            cx.check_cancelled()?;
            let names: Vec<Words> = set.units.iter().map(group_name).collect();
            let outcome = if set.units.len() < 2 {
                Err(reason_two_groups())
            } else if set.units.iter().any(weighted) {
                Err(reason_weighted())
            } else {
                let groups: Vec<&[f64]> = set
                    .units
                    .iter()
                    .map(|unit| unit.values.values.as_slice())
                    .collect();
                Ok(kruskal(&groups))
            };
            for (index, unit) in set.units.iter().enumerate() {
                let mut line = set.lead.clone();
                let (sum_cell, mean_cell) = match &outcome {
                    Ok(found) => {
                        let rank_sum = found.rank_sums[index];
                        let n = unit.values.values.len() as f64;
                        (Cell::Number(rank_sum), Cell::Number(rank_sum / n))
                    }
                    Err(reason) => (
                        Cell::Undefined(reason.clone()),
                        Cell::Undefined(reason.clone()),
                    ),
                };
                line.push(names[index].clone().into());
                line.extend([Cell::Number(unit.sample.n()), sum_cell, mean_cell]);
                ranks_table.row(line);
            }
            let mut line = set.lead.clone();
            match &outcome {
                Err(reason) => {
                    line.extend(vec![Cell::Undefined(reason.clone()); 4]);
                }
                Ok(found) => {
                    let cell = |value: f64| -> Cell {
                        if value.is_nan() {
                            Cell::Undefined(tied.clone())
                        } else {
                            Cell::Number(value)
                        }
                    };
                    line.extend([
                        cell(found.h),
                        Cell::Number(found.df),
                        cell(found.p),
                        cell(found.epsilon_squared),
                    ]);
                }
            }
            tests.row(line);
        }
        comparison.tables.push(ranks_table.build());
        comparison.tables.push(tests.build());
        Ok(comparison.finish())
    }
}
