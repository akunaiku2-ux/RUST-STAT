//! `general.nonpar.mood_median` and `general.nonpar.jonckheere_terpstra`:
//! specification in `docs/literature/nonpar.md` (P2 section).

use stat_contract::{
    EngineError, MethodDescriptor, MethodRequest, MethodResult, ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_math::distribution::{ChiSquared, Continuous, Normal};
use stat_report::{Cell, Column, Words};

use crate::comparison::{Comparison, charts_option, slots, validate};
use crate::descriptives::scale_decimals;
use crate::frame::{missing_option, w};
use crate::ttest::means::Alternative;

use super::{
    LEVELS, PROFILES, average_ranks, group_name, median_sorted, reason_two_groups, reason_weighted,
    reference, weighted,
};

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(MoodMedian);
    registry.register(JonckheereTerpstra);
}

/// One Mood median-test comparison.
#[derive(Debug, Clone, PartialEq)]
pub struct Mood {
    /// The grand median of all groups pooled.
    pub grand_median: f64,
    /// Values strictly above the grand median, per group.
    pub above: Vec<usize>,
    /// Values at or below the grand median, per group.
    pub below: Vec<usize>,
    /// Pearson's chi-squared of the 2-by-k table; `NaN` when a row total is zero.
    pub chi2: f64,
    /// Degrees of freedom (`k - 1`).
    pub df: f64,
    /// Upper-tail p-value; `NaN` when a row total is zero.
    pub p: f64,
}

/// Mood's median test on independent groups: values equal to the grand median
/// count as below, and Pearson's chi-squared (no Yates correction) is used.
pub fn mood_median(groups: &[&[f64]]) -> Mood {
    let pooled: Vec<f64> = groups
        .iter()
        .flat_map(|group| group.iter().copied())
        .collect();
    let mut sorted: Vec<f64> = pooled.clone();
    sorted.sort_unstable_by(|a, b| a.total_cmp(b));
    let grand = median_sorted(&sorted);
    let above: Vec<usize> = groups
        .iter()
        .map(|group| group.iter().filter(|&&x| x > grand).count())
        .collect();
    let below: Vec<usize> = groups
        .iter()
        .map(|group| group.len() - group.iter().filter(|&&x| x > grand).count())
        .collect();
    let n: f64 = pooled.len() as f64;
    let total_above: f64 = above.iter().sum::<usize>() as f64;
    let total_below = n - total_above;
    let df = (groups.len() - 1) as f64;
    let (chi2, p) = if total_above <= 0.0 || total_below <= 0.0 || n <= 0.0 {
        (f64::NAN, f64::NAN)
    } else {
        let mut stat = 0.0;
        for (index, group) in groups.iter().enumerate() {
            let size = group.len() as f64;
            let exp_above = total_above * size / n;
            let exp_below = total_below * size / n;
            let diff_a = above[index] as f64 - exp_above;
            let diff_b = below[index] as f64 - exp_below;
            stat += diff_a * diff_a / exp_above + diff_b * diff_b / exp_below;
        }
        let p = ChiSquared::new(df)
            .map(|law| law.sf(stat))
            .unwrap_or(f64::NAN);
        (stat, p)
    };
    Mood {
        grand_median: grand,
        above,
        below,
        chi2,
        df,
        p,
    }
}

struct MoodMedian;

fn reason_one_sided() -> Words {
    w(
        "semua nilai berada pada satu sisi median gabungan",
        "all values lie on one side of the pooled median",
    )
}

impl Method for MoodMedian {
    fn descriptor(&self) -> MethodDescriptor {
        slots(
            MethodDescriptor::new(
                "general.nonpar.mood_median",
                "Uji median Mood",
                "Mood's median test",
            )
            .with_description(
                "Menguji median yang sama pada lebih dari dua kelompok bebas lewat tabel \
                 nilai di atas dan di bawah median gabungan; statistiknya chi-kuadrat \
                 Pearson tanpa koreksi Yates.",
                "Tests a common median over more than two independent groups through the \
                 table of values above and at or below the pooled median; the statistic is \
                 Pearson's chi-square without Yates' correction.",
            )
            .with_profiles(&PROFILES),
        )
        .with_option(missing_option("pairwise"))
        .with_option(charts_option())
        .with_verification(
            VerificationLevel::ReferenceImpl,
            &[
                "Independent recomputation with SciPy 1.17 median_test (correction=False): \
              two groups [[2,4],[4,3]] chi2 0.736961 p 0.390636; three groups [[2,1,4],[2,4,2]] \
              chi2 2.410714 p 0.299585",
            ],
        )
        .with_reference(reference(
            "mood_1954",
            "Mood, A. M. (1954). On the asymptotic efficiency of certain nonparametric \
             two-sample tests. Annals of Mathematical Statistics, 25(3), 514-522.",
            "10.1214/aoms/1177728719",
            "Definisi uji median.",
            "The definition of the median test.",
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
            .flat_map(|set| set.units.iter())
            .map(|unit| scale_decimals(std::slice::from_ref(unit)))
            .max()
            .unwrap_or(2);
        let mut counts = comparison
            .table(cx, "counts", w("Hitungan median", "Median counts"))
            .column(Column::text("group", w("Kelompok", "Group")))
            .column(Column::int("n", w("N", "N")))
            .column(Column::int("above", w("Di atas median", "Above median")))
            .column(Column::int(
                "below",
                w("Pada atau di bawah median", "At or below median"),
            ));
        let mut tests = comparison
            .table(cx, "tests", w("Uji median Mood", "Mood's median test"))
            .column(Column::num(
                "median",
                w("Median gabungan", "Pooled median"),
                decimals,
            ))
            .column(Column::num(
                "chi2",
                w("Chi kuadrat", "Chi-square"),
                decimals,
            ))
            .column(Column::int("df", w("db", "df")))
            .column(Column::p("p", w("p", "p")));
        tests.note(w(
            "Nilai yang sama dengan median gabungan dihitung sebagai di bawah; tanpa \
             koreksi Yates.",
            "Values equal to the pooled median count as below; no Yates correction.",
        ));
        let one_sided = reason_one_sided();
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
                Ok(mood_median(&groups))
            };
            for (index, unit) in set.units.iter().enumerate() {
                let mut line = set.lead.clone();
                let (above_cell, below_cell) = match &outcome {
                    Ok(found) => (
                        Cell::Number(found.above[index] as f64),
                        Cell::Number(found.below[index] as f64),
                    ),
                    Err(reason) => (
                        Cell::Undefined(reason.clone()),
                        Cell::Undefined(reason.clone()),
                    ),
                };
                line.push(names[index].clone().into());
                line.extend([
                    Cell::Number(unit.values.values.len() as f64),
                    above_cell,
                    below_cell,
                ]);
                counts.row(line);
            }
            let mut line = set.lead.clone();
            match &outcome {
                Err(reason) => {
                    line.extend(vec![Cell::Undefined(reason.clone()); 4]);
                }
                Ok(found) => {
                    let cell = |value: f64| {
                        if value.is_nan() {
                            Cell::Undefined(one_sided.clone())
                        } else {
                            Cell::Number(value)
                        }
                    };
                    line.extend([
                        cell(found.grand_median),
                        cell(found.chi2),
                        Cell::Number(found.df),
                        cell(found.p),
                    ]);
                }
            }
            tests.row(line);
        }
        comparison.tables.push(counts.build());
        comparison.tables.push(tests.build());
        Ok(comparison.finish())
    }
}

/// One Jonckheere-Terpstra comparison.
#[derive(Debug, Clone, PartialEq)]
pub struct Jonckheere {
    /// The statistic J over the ordered group pairs.
    pub statistic: f64,
    /// Its expectation under the null.
    pub expected: f64,
    /// Its exact permutation variance conditional on the pooled values.
    pub variance: f64,
    /// The standardised statistic; `NaN` when the variance is zero.
    pub z: f64,
}

/// Pairwise Mann-Whitney kernel of group `i` against the later group `j`:
/// `#{a < b} + (1/2) #{a = b}` for `a` in `i`, `b` in `j`, from average ranks.
fn pair_kernel(first: &[f64], second: &[f64]) -> f64 {
    let mut both: Vec<f64> = Vec::with_capacity(first.len() + second.len());
    both.extend_from_slice(first);
    both.extend_from_slice(second);
    let ranks = average_ranks(&both);
    let sum_second: f64 = ranks[first.len()..].iter().sum();
    let n2 = second.len() as f64;
    sum_second - n2 * (n2 + 1.0) / 2.0
}

/// The exact permutation variance of J by the indicator-covariance decomposition
/// over ordered item pairs (see the P2 section of `docs/literature/nonpar.md`).
fn jt_variance(sizes: &[usize], pooled_sorted: &[f64]) -> f64 {
    let k = sizes.len();
    let nn = pooled_sorted.len() as f64;
    let pair_sum: f64 = (0..k)
        .flat_map(|i| (i + 1..k).map(move |j| (i, j)))
        .map(|(i, j)| sizes[i] as f64 * sizes[j] as f64)
        .sum();
    let theta = pair_sum / (nn * (nn - 1.0));
    let (theta2a, theta2b, theta3, theta4) = if nn >= 3.0 {
        let denom = (nn - 1.0) * (nn - 2.0);
        let mut a_acc = 0.0;
        let mut b_acc = 0.0;
        let mut suffix = nn;
        let mut prefix = 0.0f64;
        for &size in sizes {
            suffix -= size as f64;
            a_acc += (size as f64 / nn) * (suffix * (suffix - 1.0) / denom);
            b_acc += (size as f64 / nn) * (prefix * (prefix - 1.0) / denom);
            prefix += size as f64;
        }
        let mut t3 = 0.0;
        for i in 0..k {
            for j in (i + 1)..k {
                for l in (j + 1)..k {
                    t3 += sizes[i] as f64 * sizes[j] as f64 * sizes[l] as f64;
                }
            }
        }
        let t3 = t3 / (nn * (nn - 1.0) * (nn - 2.0));
        let t4 = if nn >= 4.0 {
            let sum_sq: f64 = sizes
                .iter()
                .map(|&size| (size as f64) * (size as f64))
                .sum();
            let mut acc = 0.0;
            for i in 0..k {
                for j in (i + 1)..k {
                    let inner = ((nn - 2.0) * (nn - 2.0) - sum_sq
                        + 2.0 * sizes[i] as f64
                        + 2.0 * sizes[j] as f64
                        - 2.0)
                        / (2.0 * (nn - 2.0) * (nn - 3.0));
                    acc += (sizes[i] as f64 * sizes[j] as f64 / (nn * (nn - 1.0))) * inner;
                }
            }
            acc
        } else {
            theta
        };
        (a_acc, b_acc, t3, t4)
    } else {
        (theta, theta, theta, theta)
    };

    let mut s_id = 0.0;
    let mut s_rev = 0.0;
    let mut share1 = 0.0;
    let mut share2 = 0.0;
    let mut cross = 0.0;
    let mut start = 0_usize;
    while start < pooled_sorted.len() {
        let mut end = start + 1;
        while end < pooled_sorted.len() && pooled_sorted[end] == pooled_sorted[start] {
            end += 1;
        }
        let t = (end - start) as f64;
        let below = start as f64;
        let above = nn - below - t;
        let u = above + (t - 1.0) / 2.0;
        let w = below + (t - 1.0) / 2.0;
        let u2 = above + (t - 1.0) / 4.0;
        let w2 = below + (t - 1.0) / 4.0;
        s_id += t * u2;
        s_rev += t * (t - 1.0) / 4.0;
        share1 += t * (u * u - u2);
        share2 += t * (w * w - w2);
        cross += t * (u * w - (t - 1.0) / 4.0);
        start = end;
    }
    let total = nn * (nn - 1.0) / 2.0;
    let disjoint = total * total - s_id - s_rev - share1 - share2 - 2.0 * cross;
    let t2 = theta * theta;

    (theta - t2) * s_id - t2 * s_rev
        + (theta2a - t2) * share1
        + (theta2b - t2) * share2
        + 2.0 * (theta3 - t2) * cross
        + (theta4 - t2) * disjoint
}

/// The Jonckheere-Terpstra statistic of ordered groups (increasing direction).
pub fn jonckheere(groups: &[&[f64]]) -> Jonckheere {
    let sizes: Vec<usize> = groups.iter().map(|group| group.len()).collect();
    let nn: f64 = sizes.iter().sum::<usize>() as f64;
    let mut statistic = 0.0;
    for i in 0..groups.len() {
        for j in (i + 1)..groups.len() {
            statistic += pair_kernel(groups[i], groups[j]);
        }
    }
    let sum_sq: f64 = sizes
        .iter()
        .map(|&size| (size as f64) * (size as f64))
        .sum();
    let expected = (nn * nn - sum_sq) / 4.0;
    let mut pooled: Vec<f64> = groups
        .iter()
        .flat_map(|group| group.iter().copied())
        .collect();
    pooled.sort_unstable_by(|a, b| a.total_cmp(b));
    let all_tied = pooled.first() == pooled.last();
    let variance = if nn >= 2.0 && !all_tied {
        jt_variance(&sizes, &pooled).max(0.0)
    } else {
        0.0
    };
    let z = if variance > 0.0 {
        (statistic - expected) / variance.sqrt()
    } else {
        f64::NAN
    };
    Jonckheere {
        statistic,
        expected,
        variance,
        z,
    }
}

/// The p-value of a standardised Jonckheere statistic under an alternative.
pub fn jonckheere_p(z: f64, alternative: Alternative) -> f64 {
    let normal = Normal::standard();
    match alternative {
        Alternative::Greater => normal.sf(z),
        Alternative::Less => normal.cdf(z),
        Alternative::TwoSided => 2.0 * normal.sf(z.abs()),
    }
}

struct JonckheereTerpstra;

fn reason_tied() -> Words {
    w(
        "semua nilai sama; varians statistiknya nol",
        "all values are tied; the statistic has zero variance",
    )
}

impl Method for JonckheereTerpstra {
    fn descriptor(&self) -> MethodDescriptor {
        slots(
            MethodDescriptor::new(
                "general.nonpar.jonckheere_terpstra",
                "Uji tren Jonckheere-Terpstra",
                "Jonckheere-Terpstra trend test",
            )
            .with_description(
                "Menguji tren terurut pada kelompok-kelompok bebas: apakah distribusi \
                 bergeser secara monoton mengikuti urutan kelompoknya.",
                "Tests an ordered trend over independent groups: whether the distributions \
                 shift monotonically with the order of the groups.",
            )
            .with_profiles(&PROFILES),
        )
        .with_option(super::signed::alternative_option())
        .with_option(missing_option("pairwise"))
        .with_option(charts_option())
        .with_verification(
            VerificationLevel::ReferenceImpl,
            &[
                "Independent recomputation with SciPy 1.17 normal tails and brute-force \
              permutation enumeration of the variance (15 small cases, ties included): \
              J 25, var 20.25, z 2.555556; tied case J 24.5, var 18.607143, z 2.665987",
            ],
        )
        .with_reference(reference(
            "jonckheere_1954",
            "Jonckheere, A. R. (1954). A distribution-free k-sample test against ordered \
             alternatives. Biometrika, 41(1-2), 133-145.",
            "10.1093/biomet/41.1-2.133",
            "Definisi uji terhadap alternatif terurut.",
            "The definition of the test against ordered alternatives.",
        ))
        .with_reference(reference(
            "terpstra_1952",
            "Terpstra, T. J. (1952). The asymptotic normality and consistency of Kendall's \
             test against trend, when ties are present in one ranking. Indagationes \
             Mathematicae (Proceedings), 14, 195-203.",
            "10.1016/s1385-7258(52)50043-x",
            "Normalitas asimtotik statistik tren dengan ikatan.",
            "Asymptotic normality of the trend statistic with ties.",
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
        let alternative = super::signed::parse_alternative(request);
        let mut comparison = Comparison::new(cx, request, self.descriptor())?;
        let mut tests = comparison
            .table(
                cx,
                "tests",
                w("Uji Jonckheere-Terpstra", "Jonckheere-Terpstra test"),
            )
            .column(Column::num("j", w("J", "J"), 2))
            .column(Column::num("expected", w("Harapan J", "Expected J"), 2))
            .column(Column::num("variance", w("Varians", "Variance"), 3))
            .column(Column::num("z", w("z", "z"), 3))
            .column(Column::p("p", w("p", "p")));
        tests.note(w(
            "Kelompok disusun sesuai urutannya; variansnya varians permutasi eksak dengan \
             ikatan yang teramati.",
            "Groups are ordered as they occur; the variance is the exact permutation \
             variance at the observed ties.",
        ));
        let tied = reason_tied();
        for set in &comparison.sets {
            cx.check_cancelled()?;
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
                Ok(jonckheere(&groups))
            };
            let mut line = set.lead.clone();
            match &outcome {
                Err(reason) => {
                    line.extend(vec![Cell::Undefined(reason.clone()); 5]);
                }
                Ok(found) => {
                    let cell = |value: f64| {
                        if value.is_nan() {
                            Cell::Undefined(tied.clone())
                        } else {
                            Cell::Number(value)
                        }
                    };
                    line.extend([
                        Cell::Number(found.statistic),
                        Cell::Number(found.expected),
                        Cell::Number(found.variance),
                        cell(found.z),
                        cell(jonckheere_p(found.z, alternative)),
                    ]);
                }
            }
            tests.row(line);
        }
        comparison.tables.push(tests.build());
        Ok(comparison.finish())
    }
}
