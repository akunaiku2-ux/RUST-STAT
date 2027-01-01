//! `general.nonpar.wilcoxon`: specification in `docs/literature/nonpar.md`.

use stat_contract::{
    EngineError, ErrorCode, Issue, MethodDescriptor, MethodRequest, MethodResult, OptionSpec,
    Profile, Reference, ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_math::distribution::{Binomial, Discrete};
use stat_math::summation::sum;
use stat_report::{Cell, Column, Words};

use crate::comparison::charts_option;
use crate::descriptives::{Unit, chart, scale_decimals, table};
use crate::frame::{
    Group, alpha, check_numeric, groups, level, level_option, listwise, missing_option,
    numeric_slot, result_of, split_cells, split_columns, variable, w,
};

use crate::ttest::means::Alternative;

use super::{
    WORK, average_ranks, critical_bounds, critical_high, critical_low, distance_p, doubled,
    interval, median_sorted, reason_weighted, reference, sign_distribution, standardize, weighted,
};

const FIRST: &str = "first";
const SECOND: &str = "second";

/// The most pairs for which box plots are drawn.
const CHARTS: usize = 12;

/// The most Walsh averages formed for the estimate.
const WALSH_MAX: usize = 2_000_000;

/// How a zero difference is handled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZeroRule {
    /// Pratt (1959): zeros stay in the ranking and their ranks count in the mean and variance.
    Pratt,
    /// Wilcoxon (1949): zeros are dropped before ranking.
    Wilcoxon,
}

/// One signed-rank comparison.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Signed {
    /// The sum of the positive ranks.
    pub positive: f64,
    /// The expectation of the positive sum.
    pub expected: f64,
    /// The tie-corrected variance under the chosen rule.
    pub variance: f64,
    /// The standardized statistic; `NaN` when the variance is zero.
    pub z: f64,
    /// The two-sided asymptotic p-value; `NaN` when the variance is zero.
    pub p: f64,
}

/// The (rank, difference) pairs under one zero rule: under Pratt every difference is ranked,
/// under Wilcoxon the zeros are dropped first.
fn ranked(diffs: &[f64], rule: ZeroRule) -> Vec<(f64, f64)> {
    let pooled: Vec<f64> = match rule {
        ZeroRule::Pratt => diffs.iter().map(|d| d.abs()).collect(),
        ZeroRule::Wilcoxon => diffs
            .iter()
            .copied()
            .filter(|&d| d != 0.0)
            .map(f64::abs)
            .collect(),
    };
    let ranks = average_ranks(&pooled);
    match rule {
        ZeroRule::Pratt => ranks.into_iter().zip(diffs.iter().copied()).collect(),
        ZeroRule::Wilcoxon => ranks
            .into_iter()
            .zip(diffs.iter().copied().filter(|&d| d != 0.0))
            .collect(),
    }
}

/// The signed-rank test of the differences under one zero rule. The expectation and variance run
/// over the non-zero differences, with their ranks under the chosen rule.
pub fn wilcoxon(diffs: &[f64], rule: ZeroRule, continuity: bool) -> Signed {
    let pairs = ranked(diffs, rule);
    let nonzero: Vec<(f64, f64)> = pairs.into_iter().filter(|&(_, d)| d != 0.0).collect();
    let positive: f64 = nonzero
        .iter()
        .filter(|&&(_, d)| d > 0.0)
        .map(|&(rank, _)| rank)
        .sum();
    let expected = sum(&nonzero.iter().map(|&(rank, _)| rank).collect::<Vec<_>>()) / 2.0;
    let variance = sum(&nonzero
        .iter()
        .map(|&(rank, _)| rank * rank)
        .collect::<Vec<_>>())
        / 4.0;
    let (z, p) = standardize(positive - expected, variance, continuity);
    Signed {
        positive,
        expected,
        variance,
        z,
        p,
    }
}

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(Wilcoxon);
    registry.register(SignTest);
}

struct Wilcoxon;

/// Two variables in one split group, for the cases that have both.
struct Pair {
    lead: Vec<Cell>,
    name: Words,
    first: Unit,
    second: Unit,
}

impl Pair {
    fn new(
        cx: &RunCx<'_>,
        group: &Group<'_>,
        (first, second): (&String, &String),
        complete: &[bool],
    ) -> Result<Self, EngineError> {
        let unit = |name: &String| -> Result<Unit, EngineError> {
            let label = variable(&cx.data, name);
            let values = group.values(name, |_| true, |row| complete[row])?;
            Ok(Unit::new(vec![label.clone().into()], label, values))
        };
        let (a, b) = (unit(first)?, unit(second)?);
        let name = Words::new(
            format!("{} - {}", a.name.id, b.name.id),
            format!("{} - {}", a.name.en, b.name.en),
        );
        let mut lead = split_cells(&group.split);
        lead.push(name.clone().into());
        Ok(Self {
            lead,
            name,
            first: a,
            second: b,
        })
    }

    fn differences(&self) -> Vec<f64> {
        self.first
            .values
            .values
            .iter()
            .zip(&self.second.values.values)
            .map(|(a, b)| a - b)
            .collect()
    }
}

/// The variable pairs of the request.
fn pairs(request: &MethodRequest) -> impl Iterator<Item = (&String, &String)> {
    request.role(FIRST).iter().zip(request.role(SECOND))
}

fn zero_choice() -> OptionSpec {
    OptionSpec::choice(
        "zero_method",
        "Penanganan selisih nol",
        "Zero-difference handling",
        &["pratt", "wilcoxon"],
        "pratt",
    )
    .with_default_for(Profile::Spss, "wilcoxon")
}

impl Method for Wilcoxon {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.nonpar.wilcoxon",
            "Uji peringkat bertanda Wilcoxon",
            "Wilcoxon signed-rank test",
        )
        .with_description(
            "Membandingkan dua pengukuran berpasangan lewat peringkat selisih-selisihnya; \
             hipotesis nolnya adalah median selisih nol. Selisih nol dapat tetap ikut \
             berperingkat (Pratt) atau dibuang sebelum berperingkat (Wilcoxon).",
            "Compares two paired measurements through the ranks of their differences; the \
             null hypothesis is a zero median difference. Zero differences may stay in the \
             ranking (Pratt) or be dropped before ranking (Wilcoxon).",
        )
        .with_profiles(&super::PROFILES)
        .with_slot(numeric_slot(
            FIRST,
            "Pengukuran pertama",
            "First measurement",
        ))
        .with_slot(numeric_slot(
            SECOND,
            "Pengukuran kedua",
            "Second measurement",
        ))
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
        .with_option(zero_choice())
        .with_option(missing_option("pairwise"))
        .with_option(charts_option())
        .with_verification(
            VerificationLevel::Published,
            &[
                "Stata manual [R] signrank: fuel example sums, variance, z and exact p-value",
                "Exact p-value by enumeration over all 2048 sign assignments",
            ],
        )
        .with_reference(reference(
            "wilcoxon_1945",
            "Wilcoxon, F. (1945). Individual comparisons by ranking methods. Biometrics \
             Bulletin, 1(6), 80-83.",
            "10.2307/3001968",
            "Definisi uji peringkat bertanda.",
            "The definition of the signed-rank test.",
        ))
        .with_reference(reference(
            "pratt_1959",
            "Pratt, J. W. (1959). Remarks on zeros and ties in the Wilcoxon signed rank \
             procedures. Journal of the American Statistical Association, 54(287), 655-667.",
            "10.1080/01621459.1959.10501526",
            "Selisih nol tetap ikut berperingkat dan masuk ke varians.",
            "Zero differences stay in the ranking and enter the variance.",
        ))
        .with_reference(reference(
            "hodges_lehmann_1963",
            "Hodges, J. L., & Lehmann, E. L. (1963). Estimates of location based on rank \
             tests. Annals of Mathematical Statistics, 34(2), 598-611.",
            "10.1214/aoms/1177704172",
            "Pseudo-median sebagai median rata-rata Walsh dan intervalnya.",
            "The pseudomedian as the median Walsh average and its interval.",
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
        let mut report = check_numeric(cx, request.role(FIRST), FIRST);
        let second = check_numeric(cx, request.role(SECOND), SECOND);
        for issue in second.issues {
            report.push(issue);
        }
        let (first, second) = (request.role(FIRST), request.role(SECOND));
        if first.len() != second.len() {
            report.push(
                Issue::error(
                    ErrorCode::InvalidRequest,
                    format!(
                        "Ada {} pengukuran pertama dan {} pengukuran kedua; jumlahnya harus sama.",
                        first.len(),
                        second.len()
                    ),
                    format!(
                        "There are {} first and {} second measurements; the numbers must be equal.",
                        first.len(),
                        second.len()
                    ),
                )
                .with_slot(SECOND),
            );
        }
        for (_, second) in pairs(request).filter(|(first, second)| first == second) {
            report.push(
                Issue::error(
                    ErrorCode::InvalidRequest,
                    format!("Variabel \"{second}\" dipasangkan dengan dirinya sendiri."),
                    format!("Variable \"{second}\" is paired with itself."),
                )
                .with_slot(SECOND)
                .with_column(second),
            );
        }
        report
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let alpha = alpha(level(request));
        let rule = match request.option_str("zero_method") {
            Some("wilcoxon") => ZeroRule::Wilcoxon,
            _ => ZeroRule::Pratt,
        };
        let exact_on = request.option_bool("exact_p") != Some(false);
        let continuity = request.option_bool("continuity_correction") == Some(true);
        let mut result = result_of(self.descriptor());
        let split_groups = groups(cx, &mut result);
        let every = [request.role(FIRST), request.role(SECOND)].concat();
        let mut found: Vec<Pair> = Vec::new();
        for (index, group) in split_groups.iter().enumerate() {
            cx.progress((70 * index / split_groups.len()) as u8, "groups");
            for (first, second) in pairs(request) {
                cx.check_cancelled()?;
                let complete = if listwise(request) {
                    group.complete(&every)?
                } else {
                    group.complete(&[first.clone(), second.clone()])?
                };
                found.push(Pair::new(cx, group, (first, second), &complete)?);
            }
        }

        let mut lead = split_columns(&cx.data);
        lead.push(Column::text("pair", w("Pasangan", "Pair")));
        let decimals = found
            .iter()
            .flat_map(|pair| {
                [
                    scale_decimals(std::slice::from_ref(&pair.first)),
                    scale_decimals(std::slice::from_ref(&pair.second)),
                ]
            })
            .max()
            .unwrap_or(2);
        let mut cases = table("cases", w("Pasangan", "Pairs"), &lead)
            .column(Column::int("n", w("N", "N")))
            .column(Column::int("missing", w("Hilang", "Missing")));
        let mut signed_table = table(
            "signed_ranks",
            w("Peringkat bertanda", "Signed ranks"),
            &lead,
        )
        .column(Column::text("kind", w("Selisih", "Difference")))
        .column(Column::int("n", w("N", "N")))
        .column(Column::num(
            "sum_of_ranks",
            w("Jumlah peringkat", "Rank sum"),
            1,
        ));
        let mut tests = table(
            "tests",
            w("Uji peringkat bertanda", "Signed-rank test"),
            &lead,
        )
        .column(Column::num("t_plus", w("T+", "T+"), 1))
        .column(Column::num("expected", w("Harapan", "Expected"), 1))
        .column(Column::num("variance", w("Varians", "Variance"), 3))
        .column(Column::num("z", w("z", "z"), 3))
        .column(Column::p("p", w("p", "p")))
        .column(Column::p("p_exact", w("p eksak", "Exact p")))
        .column(Column::text("zero_rule", w("Aturan nol", "Zero rule")))
        .column(Column::num(
            "hl",
            w("Pseudo-median", "Pseudomedian"),
            decimals,
        ))
        .column(Column::num("ci_lower", w("IK bawah", "CI lower"), decimals))
        .column(Column::num("ci_upper", w("IK atas", "CI upper"), decimals));
        tests.note(w(
            "Hipotesis nolnya adalah median selisih nol; pseudo-median adalah median \
             rata-rata Walsh selisih bukan nol.",
            "The null hypothesis is a zero median difference; the pseudomedian is the median \
             Walsh average of the nonzero differences.",
        ));

        for pair in &found {
            cx.check_cancelled()?;
            let with = |cells: &[Cell]| [pair.lead.as_slice(), cells].concat();
            let outcome = wilcoxon_pair(pair, rule, exact_on, continuity, alpha);
            cases.row(with(&[
                Cell::Number(pair.first.values.values.len() as f64),
                Cell::Number(pair.first.values.missing),
            ]));
            match &outcome {
                Outcome::Reason(reason) => {
                    for _ in 0..3 {
                        signed_table.row(with(&[
                            Cell::Undefined(reason.clone()),
                            Cell::Undefined(reason.clone()),
                            Cell::Undefined(reason.clone()),
                        ]));
                    }
                    tests.row(with(&vec![Cell::Undefined(reason.clone()); 10]));
                }
                Outcome::Ready(f) => {
                    let kinds = [
                        w("Positif", "Positive"),
                        w("Negatif", "Negative"),
                        w("Nol", "Zero"),
                    ];
                    for ((n, sum_cell), kind) in f.groups.iter().zip(kinds) {
                        signed_table.row(with(&[
                            kind.into(),
                            Cell::Number(*n),
                            match sum_cell {
                                Some(value) => Cell::Number(*value),
                                None => Cell::Undefined(f.zero_reason.clone()),
                            },
                        ]));
                    }
                    let cell = |value: f64, reason: &Words| -> Cell {
                        if value.is_nan() {
                            Cell::Undefined(reason.clone())
                        } else {
                            Cell::Number(value)
                        }
                    };
                    tests.row(with(&[
                        Cell::Number(f.core.positive),
                        Cell::Number(f.core.expected),
                        Cell::Number(f.core.variance),
                        cell(f.core.z, &f.zero_variance),
                        cell(f.core.p, &f.zero_variance),
                        match f.p_exact {
                            Some(p) => Cell::Number(p),
                            None => Cell::Undefined(f.exact_reason.clone()),
                        },
                        w(
                            if rule == ZeroRule::Pratt {
                                "Pratt"
                            } else {
                                "Wilcoxon"
                            },
                            if rule == ZeroRule::Pratt {
                                "Pratt"
                            } else {
                                "Wilcoxon"
                            },
                        )
                        .into(),
                        match f.hl {
                            Some(value) => Cell::Number(value),
                            None => Cell::Undefined(f.estimate_reason.clone()),
                        },
                        cell(f.lower, &f.interval_reason),
                        cell(f.upper, &f.interval_reason),
                    ]));
                }
            }
        }
        result.push(cases.build());
        result.push(signed_table.build());
        result.push(tests.build());

        if request.option_bool("charts") != Some(false) {
            if found.len() > CHARTS {
                result.warn(
                    "W_CHARTS_OMITTED",
                    &format!("Diagram kotak hanya dibuat untuk paling banyak {CHARTS} pasangan."),
                    &format!("Box plots are only made for at most {CHARTS} pairs."),
                );
            } else {
                for (index, pair) in found.iter().enumerate() {
                    let number = index + 1;
                    let both = [&pair.first, &pair.second];
                    if let Some(boxes) = chart::boxes(&format!("box_{number}"), &pair.name, &both) {
                        result.push(boxes);
                    }
                }
            }
        }
        Ok(result)
    }
}

fn reason_zero_variance() -> Words {
    w(
        "tidak ada selisih bukan nol; variansnya nol",
        "no nonzero differences; the variance is zero",
    )
}

fn reason_no_exact(requested: bool) -> Words {
    if requested {
        w(
            "terlalu banyak penugasan tanda; hanya pendekatan asimtotik",
            "too many sign assignments; asymptotic only",
        )
    } else {
        w("nilai-p eksak tidak diminta", "exact p-value not requested")
    }
}

fn reason_too_many_walsh() -> Words {
    w(
        "terlalu banyak rata-rata Walsh untuk pseudo-median",
        "too many Walsh averages for the pseudomedian",
    )
}

fn reason_no_zeros() -> Words {
    w("tidak ada selisih nol", "no zero differences")
}

enum Outcome {
    Ready(Box<Found>),
    Reason(Words),
}

struct Found {
    core: Signed,
    groups: [(f64, Option<f64>); 3],
    p_exact: Option<f64>,
    exact_reason: Words,
    hl: Option<f64>,
    lower: f64,
    upper: f64,
    zero_variance: Words,
    interval_reason: Words,
    estimate_reason: Words,
    zero_reason: Words,
}

fn wilcoxon_pair(
    pair: &Pair,
    rule: ZeroRule,
    exact_on: bool,
    continuity: bool,
    alpha: f64,
) -> Outcome {
    if weighted(&pair.first) || weighted(&pair.second) {
        return Outcome::Reason(reason_weighted());
    }
    let diffs = pair.differences();
    let core = wilcoxon(&diffs, rule, continuity);
    let zero_variance = reason_zero_variance();
    let zero_reason = reason_no_zeros();
    let pairs = ranked(&diffs, rule);
    let count = |want: fn(f64) -> bool| diffs.iter().filter(|&&d| want(d)).count() as f64;
    let rank_sum = |want: fn(f64) -> bool| {
        pairs
            .iter()
            .filter(|&&(_, d)| want(d))
            .map(|&(rank, _)| rank)
            .sum::<f64>()
    };
    let n_zero = count(|d| d == 0.0);
    let groups = [
        (count(|d| d > 0.0), Some(rank_sum(|d| d > 0.0))),
        (count(|d| d < 0.0), Some(rank_sum(|d| d < 0.0))),
        (
            n_zero,
            match rule {
                ZeroRule::Pratt if n_zero > 0.0 => Some(rank_sum(|d| d == 0.0)),
                _ => None,
            },
        ),
    ];

    let nonzero_pairs: Vec<(f64, f64)> = pairs.iter().copied().filter(|&(_, d)| d != 0.0).collect();
    let (p_exact, exact_reason, crit) = if core.variance <= 0.0 {
        (None, zero_variance.clone(), None)
    } else if !exact_on {
        (None, reason_no_exact(false), None)
    } else {
        let items: Vec<i64> = nonzero_pairs
            .iter()
            .map(|&(rank, _)| doubled(&[rank])[0])
            .collect();
        let works = (items.len() as u64).saturating_mul(items.iter().sum::<i64>() as u64 + 1);
        match (works <= WORK).then(|| sign_distribution(&items)).flatten() {
            Some(dist) => {
                let total: i64 = items.iter().sum();
                let observed: i64 = nonzero_pairs
                    .iter()
                    .zip(&items)
                    .filter_map(|(pair, &item)| (pair.1 > 0.0).then_some(item))
                    .sum();
                let p = distance_p(&dist, observed, total);
                let crit = (critical_low(&dist, alpha), critical_high(&dist, alpha));
                (Some(p), reason_no_exact(false), Some(crit))
            }
            None => (None, reason_no_exact(true), None),
        }
    };

    let nonzero: Vec<f64> = nonzero_pairs.iter().map(|&(_, d)| d).collect();
    let n = nonzero.len();
    let walsh_count = n.checked_mul(n + 1).map(|count| count / 2);
    let too_many = walsh_count.is_none_or(|count| count > WALSH_MAX);
    let (hl, lower, upper, interval_reason, estimate_reason) = if n == 0 {
        (
            None,
            f64::NAN,
            f64::NAN,
            zero_variance.clone(),
            zero_variance.clone(),
        )
    } else if too_many {
        let reason = reason_too_many_walsh();
        (None, f64::NAN, f64::NAN, reason.clone(), reason)
    } else {
        let mut walsh: Vec<f64> = Vec::with_capacity(n * (n + 1) / 2);
        for i in 0..n {
            for j in i..n {
                walsh.push((nonzero[i] + nonzero[j]) / 2.0);
            }
        }
        walsh.sort_unstable_by(|a, b| a.total_cmp(b));
        if core.variance <= 0.0 {
            (
                Some(median_sorted(&walsh)),
                f64::NAN,
                f64::NAN,
                zero_variance.clone(),
                zero_variance.clone(),
            )
        } else {
            let (lo, hi) = match crit {
                Some(crit) => crit,
                None => critical_bounds(None, core.expected, core.variance, alpha, continuity),
            };
            let (lower, upper) = interval(&walsh, lo, hi);
            (
                Some(median_sorted(&walsh)),
                lower,
                upper,
                zero_variance.clone(),
                zero_variance.clone(),
            )
        }
    };

    Outcome::Ready(Box::new(Found {
        core,
        groups,
        p_exact,
        exact_reason,
        hl,
        lower,
        upper,
        zero_variance,
        interval_reason,
        estimate_reason,
        zero_reason,
    }))
}

/// The counts of a sign test and its exact p-value.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sign {
    /// Differences above the hypothesised value.
    pub positive: usize,
    /// Differences below it.
    pub negative: usize,
    /// Differences exactly equal to it.
    pub zero: usize,
    /// The exact p-value; `NaN` when there are no nonzero differences.
    pub p: f64,
}

/// The exact binomial p-value of `positive` successes in `trials` nonzero differences.
pub fn sign_p(positive: u64, trials: u64, alternative: Alternative) -> f64 {
    if trials == 0 {
        return f64::NAN;
    }
    let law = Binomial::new(trials, 0.5);
    let law = match law {
        Ok(law) => law,
        Err(_) => return f64::NAN,
    };
    let below = law.cdf(positive);
    let above = if positive == 0 {
        1.0
    } else {
        law.sf(positive - 1)
    };
    match alternative {
        Alternative::Greater => above,
        Alternative::Less => below,
        Alternative::TwoSided => (2.0 * below.min(above)).min(1.0),
    }
}

/// The sign test of the differences: counts and the exact p-value.
pub fn sign_test(diffs: &[f64], alternative: Alternative) -> Sign {
    let positive = diffs.iter().filter(|&&d| d > 0.0).count();
    let negative = diffs.iter().filter(|&&d| d < 0.0).count();
    let zero = diffs.iter().filter(|&&d| d == 0.0).count();
    Sign {
        positive,
        negative,
        zero,
        p: sign_p(positive as u64, (positive + negative) as u64, alternative),
    }
}

/// The order-statistic interval for the median of the differences at level `alpha`.
pub fn sign_interval(diffs: &[f64], alpha: f64) -> (f64, f64) {
    if diffs.is_empty() {
        return (f64::NAN, f64::NAN);
    }
    let mut sorted: Vec<f64> = diffs.to_vec();
    sorted.sort_unstable_by(|a, b| a.total_cmp(b));
    let n = sorted.len();
    let mut c = 0_usize;
    if let Ok(law) = Binomial::new(n as u64, 0.5) {
        for k in 0..=n {
            if law.cdf(k as u64) <= alpha / 2.0 {
                c = k;
            } else {
                break;
            }
        }
    }
    (sorted[c], sorted[n - 1 - c])
}

fn reason_no_differences() -> Words {
    w(
        "tidak ada selisih yang dapat dihitung",
        "there are no differences to count",
    )
}

pub(crate) fn alternative_option() -> OptionSpec {
    OptionSpec::choice(
        "alternative",
        "Hipotesis alternatif",
        "Alternative hypothesis",
        &["two_sided", "less", "greater"],
        "two_sided",
    )
}

pub(crate) fn parse_alternative(request: &MethodRequest) -> Alternative {
    match request.option_str("alternative") {
        Some("less") => Alternative::Less,
        Some("greater") => Alternative::Greater,
        _ => Alternative::TwoSided,
    }
}

/// One sign-test row's inputs: a name, a lead, and its differences.
struct SignRow {
    lead: Vec<Cell>,
    diffs: Vec<f64>,
    decimals: u32,
    n: f64,
    missing: f64,
    weighted_reason: Option<Words>,
}

struct SignTest;

impl Method for SignTest {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.nonpar.sign_test",
            "Uji sign",
            "Sign test",
        )
        .with_description(
            "Menguji median selisih berpasangan, atau median satu variabel terhadap nilai \
             hipotesis, dari tanda-tanda selisihnya dengan peluang binomial eksak.",
            "Tests the median of paired differences, or of one variable against a \
             hypothesised value, from the signs of the differences with exact binomial \
             probabilities.",
        )
        .with_profiles(&super::PROFILES)
        .with_slot(numeric_slot(
            FIRST,
            "Pengukuran pertama",
            "First measurement",
        ))
        .with_slot(
            numeric_slot(SECOND, "Pengukuran kedua", "Second measurement").optional(),
        )
        .with_option(level_option())
        .with_option(alternative_option())
        .with_option(
            OptionSpec::float("test_value", "Nilai hipotesis", "Hypothesised value", 0.0),
        )
        .with_option(missing_option("pairwise"))
        .with_verification(
            VerificationLevel::ReferenceImpl,
            &["Independent recomputation with SciPy 1.17 binomtest and binomial sums: 7 positive, \
              2 negative, 1 zero differences give two-sided p = 0.1796875 and median interval \
              [-1, 6] at 95%"],
        )
        .with_reference(
            Reference::new(
                "siegel_1956",
                "Siegel, S. (1956). Nonparametric statistics for the behavioral sciences. \
                 McGraw-Hill.",
                "Definisi uji sign dan peluang binomial eksaknya.",
                "The definition of the sign test and its exact binomial probabilities.",
            )
            .verified(),
        )
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        let mut report = check_numeric(cx, request.role(FIRST), FIRST);
        let second = check_numeric(cx, request.role(SECOND), SECOND);
        for issue in second.issues {
            report.push(issue);
        }
        let (first, second) = (request.role(FIRST), request.role(SECOND));
        if !second.is_empty() && first.len() != second.len() {
            report.push(
                Issue::error(
                    ErrorCode::InvalidRequest,
                    format!(
                        "Ada {} pengukuran pertama dan {} pengukuran kedua; jumlahnya harus sama.",
                        first.len(),
                        second.len()
                    ),
                    format!(
                        "There are {} first and {} second measurements; the numbers must be equal.",
                        first.len(),
                        second.len()
                    ),
                )
                .with_slot(SECOND),
            );
        }
        for (_, second) in pairs(request).filter(|(first, second)| first == second) {
            report.push(
                Issue::error(
                    ErrorCode::InvalidRequest,
                    format!("Variabel \"{second}\" dipasangkan dengan dirinya sendiri."),
                    format!("Variable \"{second}\" is paired with itself."),
                )
                .with_slot(SECOND)
                .with_column(second),
            );
        }
        report
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let alpha = alpha(level(request));
        let alternative = parse_alternative(request);
        let test_value = request.option_f64("test_value").unwrap_or(0.0);
        let paired = !request.role(SECOND).is_empty();
        let mut result = result_of(self.descriptor());
        let split_groups = groups(cx, &mut result);
        let every = [request.role(FIRST), request.role(SECOND)].concat();
        let mut rows: Vec<SignRow> = Vec::new();
        for group in &split_groups {
            if paired {
                for (first, second) in pairs(request) {
                    cx.check_cancelled()?;
                    let complete = if listwise(request) {
                        group.complete(&every)?
                    } else {
                        group.complete(&[first.clone(), second.clone()])?
                    };
                    let pair = Pair::new(cx, group, (first, second), &complete)?;
                    let weighted_reason = if weighted(&pair.first) || weighted(&pair.second) {
                        Some(reason_weighted())
                    } else {
                        None
                    };
                    let decimals = [
                        scale_decimals(std::slice::from_ref(&pair.first)),
                        scale_decimals(std::slice::from_ref(&pair.second)),
                    ]
                    .into_iter()
                    .max()
                    .unwrap_or(2);
                    rows.push(SignRow {
                        lead: pair.lead.clone(),
                        diffs: pair.differences(),
                        decimals,
                        n: pair.first.values.values.len() as f64,
                        missing: pair.first.values.missing,
                        weighted_reason,
                    });
                }
            } else {
                for name in request.role(FIRST) {
                    cx.check_cancelled()?;
                    let complete = group.complete(&[name.clone()])?;
                    let label = variable(&cx.data, name);
                    let values = group.values(name, |_| true, |row| complete[row])?;
                    let n = values.values.len() as f64;
                    let missing = values.missing;
                    let weighted_reason = values
                        .weights
                        .as_ref()
                        .is_some_and(|weights| weights.iter().any(|&weight| weight != 1.0))
                        .then(|| reason_weighted());
                    let unit = Unit::new(vec![label.clone().into()], label.clone(), values);
                    let decimals = scale_decimals(std::slice::from_ref(&unit));
                    let mut lead = split_cells(&group.split);
                    lead.push(label.into());
                    rows.push(SignRow {
                        lead,
                        diffs: unit
                            .values
                            .values
                            .iter()
                            .map(|&x| x - test_value)
                            .collect(),
                        decimals,
                        n,
                        missing,
                        weighted_reason,
                    });
                }
            }
        }

        let decimals = rows.iter().map(|row| row.decimals).max().unwrap_or(2);
        let mut lead = split_columns(&cx.data);
        lead.push(Column::text("comparison", w("Perbandingan", "Comparison")));
        let mut cases = table("cases", w("Kasus", "Cases"), &lead)
            .column(Column::int("n", w("N", "N")))
            .column(Column::int("missing", w("Hilang", "Missing")));
        let mut tests = table(
            "tests",
            w("Uji sign", "Sign test"),
            &lead,
        )
        .column(Column::int("positive", w("Positif", "Positive")))
        .column(Column::int("negative", w("Negatif", "Negative")))
        .column(Column::int("zero", w("Nol", "Zero")))
        .column(Column::num("median", w("Median", "Median"), decimals))
        .column(Column::num("ci_lower", w("IK bawah", "CI lower"), decimals))
        .column(Column::num("ci_upper", w("IK atas", "CI upper"), decimals))
        .column(Column::p("p", w("p", "p")));
        tests.note(w(
            "Selisih nol dihitung tetapi tidak masuk ke binomial; mediannya adalah median \
             semua selisih dan selangnya dari urutan statistik tanda.",
            "Zero differences are counted but excluded from the binomial; the median is the \
             median of all differences and its interval comes from the sign order statistics.",
        ));

        for row in &rows {
            cx.check_cancelled()?;
            let with = |cells: &[Cell]| [row.lead.as_slice(), cells].concat();
            cases.row(with(&[
                Cell::Number(row.n),
                Cell::Number(row.missing),
            ]));
            if let Some(reason) = &row.weighted_reason {
                tests.row(with(&vec![Cell::Undefined(reason.clone()); 7]));
                continue;
            }
            if row.diffs.is_empty() {
                let reason = reason_no_differences();
                tests.row(with(&vec![Cell::Undefined(reason); 7]));
                continue;
            }
            let core = sign_test(&row.diffs, alternative);
            let mut sorted = row.diffs.clone();
            sorted.sort_unstable_by(|a, b| a.total_cmp(b));
            let median = median_sorted(&sorted);
            let (lower, upper) = sign_interval(&row.diffs, alpha);
            let p_cell = if core.p.is_nan() {
                Cell::Undefined(reason_zero_variance())
            } else {
                Cell::Number(core.p)
            };
            tests.row(with(&[
                Cell::Number(core.positive as f64),
                Cell::Number(core.negative as f64),
                Cell::Number(core.zero as f64),
                Cell::Number(median),
                Cell::Number(lower),
                Cell::Number(upper),
                p_cell,
            ]));
        }
        result.push(cases.build());
        result.push(tests.build());
        Ok(result)
    }
}
