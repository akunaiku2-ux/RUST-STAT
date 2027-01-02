//! `general.nonpar.ks_one_sample` and `general.nonpar.ks_two_sample`:
//! specification in `docs/literature/nonpar.md` (P2 section).

use stat_contract::{
    EngineError, MethodDescriptor, MethodRequest, MethodResult, OptionSpec, ValidationReport,
    VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_math::distribution::{Continuous, Normal};
use stat_report::{Cell, Column, Words};

use crate::comparison::{Comparison, charts_option, slots, validate};
use crate::descriptives::table;
use crate::frame::{
    check_numeric, groups, missing_option, numeric_slot, result_of, split_cells, split_columns,
    variable, w,
};

use super::{LEVELS, PROFILES, reason_weighted, reference, weighted};

const VARIABLE: &str = "variables";

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(KsOneSample);
    registry.register(KsTwoSample);
}

/// The Kolmogorov survival function `Q(lambda) = P(sup |B| > lambda)` by its
/// two classical series.
pub fn kolmogorov_sf(lambda: f64) -> f64 {
    if lambda.is_nan() {
        return f64::NAN;
    }
    if lambda <= 0.0 {
        return 1.0;
    }
    if lambda >= 1.0 {
        let mut sum = 0.0;
        let mut k = 1.0f64;
        loop {
            let term = libm::exp(-2.0 * k * k * lambda * lambda);
            sum += if (k as i64) % 2 == 1 { term } else { -term };
            if term < 1e-17 {
                break;
            }
            k += 1.0;
            if k > 100_000.0 {
                break;
            }
        }
        (2.0 * sum).clamp(0.0, 1.0)
    } else {
        let pi_sq = std::f64::consts::PI * std::f64::consts::PI;
        let mut sum = 0.0;
        let mut k = 0.0f64;
        loop {
            let odd = 2.0 * k + 1.0;
            let term = libm::exp(-odd * odd * pi_sq / (8.0 * lambda * lambda));
            sum += term;
            if term < 1e-17 {
                break;
            }
            k += 1.0;
            if k > 100_000.0 {
                break;
            }
        }
        let cdf = (2.0 * std::f64::consts::PI).sqrt() / lambda * sum;
        (1.0 - cdf).clamp(0.0, 1.0)
    }
}

/// One-sample Kolmogorov-Smirnov statistics against a hypothesised CDF.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KsOne {
    /// `D+ = max_i ((i+1)/n - F(x_(i)))`.
    pub d_plus: f64,
    /// `D- = max_i (F(x_(i)) - i/n)`.
    pub d_minus: f64,
    /// `D = max(D+, D-)`.
    pub d: f64,
    /// The asymptotic p-value `Q(sqrt(n) D)`.
    pub p: f64,
}

/// The one-sample statistics of `values` against the CDF `cdf`.
pub fn ks_one_sample(values: &[f64], cdf: &dyn Fn(f64) -> f64) -> KsOne {
    let mut sorted: Vec<f64> = values.to_vec();
    sorted.sort_unstable_by(|a, b| a.total_cmp(b));
    let n = sorted.len() as f64;
    let (mut d_plus, mut d_minus) = (0.0f64, 0.0f64);
    for (index, &x) in sorted.iter().enumerate() {
        let f = cdf(x);
        let upper = (index as f64 + 1.0) / n - f;
        let lower = f - index as f64 / n;
        if upper > d_plus {
            d_plus = upper;
        }
        if lower > d_minus {
            d_minus = lower;
        }
    }
    let d = d_plus.max(d_minus);
    KsOne {
        d_plus,
        d_minus,
        d,
        p: kolmogorov_sf(n.sqrt() * d),
    }
}

/// Two-sample Kolmogorov-Smirnov result.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KsTwo {
    /// The statistic D.
    pub d: f64,
    /// The asymptotic p-value `Q(sqrt(ne) D)`.
    pub p_asymptotic: f64,
    /// The exact conditional p-value, when computed within the work budget.
    pub p_exact: Option<f64>,
}

/// The integer numerator of D over the common denominator `n1 * n2`.
fn d_numerator(first: &[f64], second: &[f64]) -> i64 {
    let n1 = first.len() as i64;
    let n2 = second.len() as i64;
    let mut i = 0_i64;
    let mut j = 0_i64;
    let mut best = 0_i64;
    let mut a = 0_usize;
    let mut b = 0_usize;
    let mut s1: Vec<f64> = first.to_vec();
    let mut s2: Vec<f64> = second.to_vec();
    s1.sort_unstable_by(|x, y| x.total_cmp(y));
    s2.sort_unstable_by(|x, y| x.total_cmp(y));
    while a < s1.len() || b < s2.len() {
        let next = match (s1.get(a), s2.get(b)) {
            (Some(x), Some(y)) => (*x).min(*y),
            (Some(x), None) => *x,
            (None, Some(y)) => *y,
            (None, None) => break,
        };
        while a < s1.len() && s1[a] <= next {
            a += 1;
            i += 1;
        }
        while b < s2.len() && s2[b] <= next {
            b += 1;
            j += 1;
        }
        let diff = (i * n2 - j * n1).abs();
        if diff > best {
            best = diff;
        }
    }
    best
}

/// Hypergeometric split weights: `a` of a tie group of size `t` falls into the
/// first sample, with `rem1` and `rem2` places left. Returns `(values, sum)`
/// with weights normalised by their sum's reciprocal already applied by callers.
fn split_weights(rem1: usize, rem2: usize, t: usize) -> Vec<f64> {
    let lo = t.saturating_sub(rem2);
    let hi = t.min(rem1);
    let mut weights = vec![0.0f64; t + 1];
    if lo > hi {
        return weights;
    }
    let mut current = 1.0f64;
    weights[lo] = current;
    for (offset, slot) in weights.iter_mut().skip(lo + 1).take(hi - lo).enumerate() {
        let a = lo + offset;
        current *=
            (rem1 - a) as f64 / (a + 1) as f64 * (t - a) as f64 / (rem2 - (t - a) + 1) as f64;
        *slot = current;
    }
    weights
}

/// Exact conditional two-sample KS p-value by the band dynamic program over
/// distinct pooled values. `None` when the transition count exceeds `WORK`
/// or a sample is empty.
fn ks_two_exact(first: &[f64], second: &[f64], d_num: i64) -> Option<f64> {
    let n1 = first.len();
    let n2 = second.len();
    if n1 == 0 || n2 == 0 {
        return None;
    }
    // Distinct pooled values with their multiplicities.
    let mut pooled: Vec<f64> = first.iter().chain(second.iter()).copied().collect();
    pooled.sort_unstable_by(|x, y| x.total_cmp(y));
    let mut groups: Vec<usize> = Vec::new();
    let mut at = 0_usize;
    while at < pooled.len() {
        let mut end = at + 1;
        while end < pooled.len() && pooled[end] == pooled[at] {
            end += 1;
        }
        groups.push(end - at);
        at = end;
    }
    // Work estimate: states times tie-group width per distinct value.
    let states = (n1 + 1) as u64 * (n2 + 1) as u64;
    let estimate: u64 = groups
        .iter()
        .map(|&t| states.saturating_mul((t + 1) as u64))
        .sum();
    if estimate > super::WORK {
        return None;
    }
    let width = n2 + 1;
    let mut dp = vec![0.0f64; (n1 + 1) * (n2 + 1)];
    dp[0] = 1.0;
    for &t in &groups {
        let mut next = vec![0.0f64; (n1 + 1) * (n2 + 1)];
        for i in 0..=n1 {
            for j in 0..=n2 {
                let p = dp[i * width + j];
                if p == 0.0 {
                    continue;
                }
                let rem1 = n1 - i;
                let rem2 = n2 - j;
                let weights = split_weights(rem1, rem2, t);
                let total: f64 = weights.iter().sum();
                if total <= 0.0 || !total.is_finite() {
                    continue;
                }
                let lo = t.saturating_sub(rem2);
                let hi = t.min(rem1);
                for (a, &weight) in weights.iter().enumerate().skip(lo).take(hi - lo + 1) {
                    let ni = i + a;
                    let nj = j + (t - a);
                    let diff = (ni as i64 * n2 as i64 - nj as i64 * n1 as i64).abs();
                    if diff < d_num {
                        next[ni * width + nj] += p * weight / total;
                    }
                }
            }
        }
        dp = next;
    }
    let survival: f64 = dp.iter().sum();
    Some((1.0 - survival).clamp(0.0, 1.0))
}

/// The two-sample Kolmogorov-Smirnov test of `first` against `second`.
pub fn ks_two_sample(first: &[f64], second: &[f64]) -> KsTwo {
    let n1 = first.len() as f64;
    let n2 = second.len() as f64;
    let d_num = d_numerator(first, second);
    let d = d_num as f64 / (n1 * n2);
    let ne = n1 * n2 / (n1 + n2);
    KsTwo {
        d,
        p_asymptotic: kolmogorov_sf(ne.sqrt() * d),
        p_exact: ks_two_exact(first, second, d_num),
    }
}

fn reason_no_cases() -> Words {
    w(
        "tidak ada nilai yang dapat dihitung",
        "there are no values to use",
    )
}

fn reason_bad_params() -> Words {
    w(
        "parameter distribusi hipotesis harus positif",
        "the hypothesised distribution parameters must be positive",
    )
}

struct KsOneSample;

impl Method for KsOneSample {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.nonpar.ks_one_sample",
            "Uji Kolmogorov-Smirnov satu sampel",
            "One-sample Kolmogorov-Smirnov test",
        )
        .with_description(
            "Membandingkan distribusi empiris satu variabel dengan distribusi hipotesis \
             (normal, seragam, atau eksponensial) lewat statistik D Kolmogorov-Smirnov.",
            "Compares the empirical distribution of one variable with a hypothesised \
             distribution (normal, uniform, or exponential) through the \
             Kolmogorov-Smirnov D statistic.",
        )
        .with_profiles(&PROFILES)
        .with_slot(numeric_slot(VARIABLE, "Variabel", "Variable"))
        .with_option(OptionSpec::choice(
            "distribution",
            "Distribusi hipotesis",
            "Hypothesised distribution",
            &["normal", "uniform", "exponential"],
            "normal",
        ))
        .with_option(OptionSpec::float("mean", "Rerata", "Mean", 0.0))
        .with_option(
            OptionSpec::float("sd", "Simpangan baku", "Std. deviation", 1.0)
                .with_range(Some(0.0001), Some(1.0e12)),
        )
        .with_option(OptionSpec::float("location", "Lokasi", "Location", 0.0))
        .with_option(
            OptionSpec::float("scale", "Skala", "Scale", 1.0)
                .with_range(Some(0.0001), Some(1.0e12)),
        )
        .with_option(missing_option("pairwise"))
        .with_verification(
            VerificationLevel::ReferenceImpl,
            &[
                "Independent recomputation with SciPy 1.17 kstest (asymptotic) and \
              special.kolmogorov: standard-normal anchor D- 0.204260, p 0.892322",
            ],
        )
        .with_reference(reference(
            "massey_1951",
            "Massey, F. J. (1951). The Kolmogorov-Smirnov test for goodness of fit. \
             Journal of the American Statistical Association, 46(253), 68-82.",
            "10.1080/01621459.1951.10500769",
            "Definisi uji Kolmogorov-Smirnov untuk kesesuaian distribusi.",
            "The definition of the Kolmogorov-Smirnov goodness-of-fit test.",
        ))
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        check_numeric(cx, request.role(VARIABLE), VARIABLE)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let distribution = request.option_str("distribution").unwrap_or("normal");
        let mean = request.option_f64("mean").unwrap_or(0.0);
        let sd = request.option_f64("sd").unwrap_or(1.0);
        let location = request.option_f64("location").unwrap_or(0.0);
        let scale = request.option_f64("scale").unwrap_or(1.0);
        let bad_params = reason_bad_params();
        let normal = Normal::new(mean, sd).ok();
        let params_ok = match distribution {
            "uniform" | "exponential" => scale > 0.0 && scale.is_finite(),
            _ => normal.is_some(),
        };
        let cdf: Box<dyn Fn(f64) -> f64> = match distribution {
            "uniform" => Box::new(move |x| ((x - location) / scale).clamp(0.0, 1.0)),
            "exponential" => Box::new(move |x| {
                if x <= location {
                    0.0
                } else {
                    1.0 - libm::exp(-(x - location) / scale)
                }
            }),
            _ => match normal {
                Some(law) => Box::new(move |x| law.cdf(x)),
                None => Box::new(|_| f64::NAN),
            },
        };

        let mut result = result_of(self.descriptor());
        let split_groups = groups(cx, &mut result);
        let mut lead = split_columns(&cx.data);
        lead.push(Column::text("variable", w("Variabel", "Variable")));
        let mut tests = table(
            "tests",
            w("Uji Kolmogorov-Smirnov", "Kolmogorov-Smirnov test"),
            &lead,
        )
        .column(Column::num("d_plus", w("D+", "D+"), 4).bounded())
        .column(Column::num("d_minus", w("D-", "D-"), 4).bounded())
        .column(Column::num("d", w("D", "D"), 4).bounded())
        .column(Column::p("p", w("p", "p")));
        tests.note(w(
            "Nilai-p asimtotik memakai fungsi survival Kolmogorov pada akar(N) kali D, \
             dengan parameter hipotesis yang diketahui.",
            "The asymptotic p-value uses the Kolmogorov survival function at sqrt(N) \
             times D, with the hypothesised parameters known.",
        ));

        for group in &split_groups {
            for name in request.role(VARIABLE) {
                cx.check_cancelled()?;
                let label = variable(&cx.data, name);
                let usable = |row: usize| group.weight(row) > 0.0;
                let values = group.values(name, |_| true, usable)?;
                let mut row_lead = split_cells(&group.split);
                row_lead.push(label.into());
                let weighted_reason = values
                    .weights
                    .as_ref()
                    .is_some_and(|weights| weights.iter().any(|&weight| weight != 1.0))
                    .then(reason_weighted);
                if let Some(reason) = &weighted_reason {
                    tests.row(
                        [
                            row_lead.as_slice(),
                            &vec![Cell::Undefined(reason.clone()); 4],
                        ]
                        .concat(),
                    );
                    continue;
                }
                if values.values.is_empty() {
                    let reason = reason_no_cases();
                    tests.row([row_lead.as_slice(), &vec![Cell::Undefined(reason); 4]].concat());
                    continue;
                }
                if !params_ok {
                    tests.row(
                        [
                            row_lead.as_slice(),
                            &vec![Cell::Undefined(bad_params.clone()); 4],
                        ]
                        .concat(),
                    );
                    continue;
                }
                let found = ks_one_sample(&values.values, &*cdf);
                tests.row(
                    [
                        row_lead.as_slice(),
                        &[
                            Cell::Number(found.d_plus),
                            Cell::Number(found.d_minus),
                            Cell::Number(found.d),
                            Cell::Number(found.p),
                        ],
                    ]
                    .concat(),
                );
            }
        }
        result.push(tests.build());
        Ok(result)
    }
}

struct KsTwoSample;

fn reason_groups() -> Words {
    w(
        "uji ini memerlukan tepat dua kelompok yang berisi kasus",
        "this test needs exactly two groups with cases",
    )
}

fn reason_no_exact() -> Words {
    w(
        "terlalu banyak keadaan untuk nilai-p eksak; hanya asimtotik",
        "too many states for the exact p-value; asymptotic only",
    )
}

impl Method for KsTwoSample {
    fn descriptor(&self) -> MethodDescriptor {
        slots(
            MethodDescriptor::new(
                "general.nonpar.ks_two_sample",
                "Uji Kolmogorov-Smirnov dua sampel",
                "Two-sample Kolmogorov-Smirnov test",
            )
            .with_description(
                "Membandingkan dua distribusi bebas lewat selisih terbesar fungsi \
                 distribusi empirisnya, dengan nilai-p eksak kondisional dan asimtotik.",
                "Compares two independent distributions through the largest difference \
                 of their empirical distribution functions, with exact conditional and \
                 asymptotic p-values.",
            )
            .with_profiles(&PROFILES),
        )
        .with_option(missing_option("pairwise"))
        .with_option(charts_option())
        .with_verification(
            VerificationLevel::ReferenceImpl,
            &[
                "Independent recomputation with SciPy 1.17 ks_2samp (exact, untied case: \
              p 0.433566) and brute-force enumeration of all assignments (tied case: \
              86/126 = 0.682540)",
            ],
        )
        .with_reference(reference(
            "massey_1951",
            "Massey, F. J. (1951). The Kolmogorov-Smirnov test for goodness of fit. \
             Journal of the American Statistical Association, 46(253), 68-82.",
            "10.1080/01621459.1951.10500769",
            "Definisi uji Kolmogorov-Smirnov dua sampel.",
            "The definition of the two-sample Kolmogorov-Smirnov test.",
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
        let mut tests = comparison
            .table(
                cx,
                "tests",
                w("Uji Kolmogorov-Smirnov", "Kolmogorov-Smirnov test"),
            )
            .column(Column::num("d", w("D", "D"), 4).bounded())
            .column(Column::p("p", w("p asimtotik", "Asymptotic p")))
            .column(Column::p("p_exact", w("p eksak", "Exact p")));
        tests.note(w(
            "Nilai-p eksak adalah peluang permutasi kondisional pada nilai gabungan \
             teramati (ikatan ikut diperhitungkan).",
            "The exact p-value is the permutation probability conditional on the observed \
             pooled values (ties included).",
        ));
        let groups_reason = reason_groups();
        let exact_reason = reason_no_exact();
        for set in &comparison.sets {
            cx.check_cancelled()?;
            let mut line = set.lead.clone();
            if set.units.len() != 2 {
                line.extend(vec![Cell::Undefined(groups_reason.clone()); 3]);
                tests.row(line);
                continue;
            }
            if set.units.iter().any(weighted) {
                let reason = reason_weighted();
                line.extend(vec![Cell::Undefined(reason); 3]);
                tests.row(line);
                continue;
            }
            let first = set.units[0].values.values.as_slice();
            let second = set.units[1].values.values.as_slice();
            if first.is_empty() || second.is_empty() {
                let reason = reason_no_cases();
                line.extend(vec![Cell::Undefined(reason); 3]);
                tests.row(line);
                continue;
            }
            let found = ks_two_sample(first, second);
            let exact_cell = match found.p_exact {
                Some(p) => Cell::Number(p),
                None => Cell::Undefined(exact_reason.clone()),
            };
            line.extend([
                Cell::Number(found.d),
                Cell::Number(found.p_asymptotic),
                exact_cell,
            ]);
            tests.row(line);
        }
        comparison.tables.push(tests.build());
        Ok(comparison.finish())
    }
}
