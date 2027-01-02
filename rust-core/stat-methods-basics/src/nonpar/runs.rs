//! `general.nonpar.runs_test`: specification in `docs/literature/nonpar.md` (P2 section).

use stat_contract::{
    EngineError, ErrorCode, Issue, MethodDescriptor, MethodRequest, MethodResult, OptionSpec,
    ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_math::distribution::{Continuous, Normal};
use stat_report::{Cell, Column, Words};

use crate::descriptives::table;
use crate::frame::{
    check_numeric, groups, missing_option, numeric_slot, result_of, split_cells, split_columns,
    variable, w,
};

use super::{WORK, median_sorted, reason_weighted, reference};

const VARIABLE: &str = "variables";

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(RunsTest);
}

/// One runs-test comparison.
#[derive(Debug, Clone, PartialEq)]
pub struct Runs {
    /// The number of runs in the dichotomised sequence.
    pub runs: usize,
    /// Values above the cut.
    pub above: usize,
    /// Values below the cut.
    pub below: usize,
    /// Values equal to the cut (dropped from the sequence).
    pub equal: usize,
    /// Expected number of runs under randomness.
    pub expected: f64,
    /// Variance of the number of runs.
    pub variance: f64,
    /// The continuity-corrected standardised statistic; `NaN` when undefined.
    pub z: f64,
    /// The asymptotic two-sided p-value; `NaN` when undefined.
    pub p_asymptotic: f64,
    /// The exact two-sided p-value (doubled smaller tail), when computed.
    pub p_exact: Option<f64>,
}

/// The exact distribution of the run count for `n1` symbols of one kind and
/// `n2` of the other, by forward probability recursion over
/// `(a, b, last, runs)`. `None` when the state count exceeds the work budget.
fn runs_distribution(n1: usize, n2: usize) -> Option<Vec<f64>> {
    if n1 == 0 || n2 == 0 {
        return None;
    }
    let max_runs = 2 * n1.min(n2) + 1;
    let width_r = max_runs + 1;
    let width_b = n2 + 1;
    let states = (n1 + 1) as u64 * (n2 + 1) as u64 * 2 * width_r as u64;
    if states > WORK {
        return None;
    }
    let index = |a: usize, b: usize, last: usize, r: usize, width_r: usize, width_b: usize| {
        (((a * width_b) + b) * 2 + last) * width_r + r
    };
    let total_symbols = n1 + n2;
    let mut dp = vec![0.0f64; (n1 + 1) * (n2 + 1) * 2 * width_r];
    let first_a = index(1, 0, 0, 1, width_r, width_b);
    dp[first_a] = n1 as f64 / total_symbols as f64;
    let first_b = index(0, 1, 1, 1, width_r, width_b);
    dp[first_b] = n2 as f64 / total_symbols as f64;
    for a in 0..=n1 {
        for b in 0..=n2 {
            for last in 0..2_usize {
                for r in 0..width_r {
                    let p = dp[index(a, b, last, r, width_r, width_b)];
                    if p == 0.0 {
                        continue;
                    }
                    let rem_a = n1 - a;
                    let rem_b = n2 - b;
                    let rem = rem_a + rem_b;
                    if rem == 0 {
                        continue;
                    }
                    if rem_a > 0 {
                        let r2 = r + usize::from(last == 1);
                        dp[index(a + 1, b, 0, r2, width_r, width_b)] +=
                            p * rem_a as f64 / rem as f64;
                    }
                    if rem_b > 0 {
                        let r2 = r + usize::from(last == 0);
                        dp[index(a, b + 1, 1, r2, width_r, width_b)] +=
                            p * rem_b as f64 / rem as f64;
                    }
                }
            }
        }
    }
    let mut dist = vec![0.0f64; width_r];
    for last in 0..2_usize {
        for r in 0..width_r {
            dist[r] += dp[index(n1, n2, last, r, width_r, width_b)];
        }
    }
    Some(dist)
}

/// The Wald-Wolfowitz runs test of `values` dichotomised at `cut`.
pub fn runs_test(values: &[f64], cut: f64) -> Runs {
    let above = values.iter().filter(|&&x| x > cut).count();
    let below = values.iter().filter(|&&x| x < cut).count();
    let equal = values.len() - above - below;
    let mut runs = 0_usize;
    let mut previous: Option<bool> = None;
    for &x in values {
        let side = if x > cut {
            Some(true)
        } else if x < cut {
            Some(false)
        } else {
            None
        };
        if let Some(side) = side
            && previous != Some(side)
        {
            runs += 1;
            previous = Some(side);
        }
    }
    let n1 = above as f64;
    let n2 = below as f64;
    let total = n1 + n2;
    let (expected, variance) = if total > 1.0 && n1 > 0.0 && n2 > 0.0 {
        let expected = 2.0 * n1 * n2 / total + 1.0;
        let variance = 2.0 * n1 * n2 * (2.0 * n1 * n2 - total) / (total * total * (total - 1.0));
        (expected, variance)
    } else {
        (f64::NAN, f64::NAN)
    };
    let z = if variance > 0.0 && variance.is_finite() {
        let diff = runs as f64 - expected;
        let corrected = diff - 0.5 * diff.signum();
        corrected / variance.sqrt()
    } else {
        f64::NAN
    };
    let p_asymptotic = if z.is_finite() {
        2.0 * Normal::standard().sf(z.abs())
    } else {
        f64::NAN
    };
    let p_exact = runs_distribution(above, below).map(|dist| {
        let observed = runs;
        let lower: f64 = dist.iter().take(observed + 1).sum();
        let upper: f64 = dist.iter().skip(observed).sum();
        (2.0 * lower.min(upper)).min(1.0)
    });
    Runs {
        runs,
        above,
        below,
        equal,
        expected,
        variance,
        z,
        p_asymptotic,
        p_exact,
    }
}

struct RunsTest;

fn reason_one_side() -> Words {
    w(
        "semua nilai berada pada satu sisi potongan atau sama dengannya",
        "all values lie on one side of the cut or on it",
    )
}

impl Method for RunsTest {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new("general.nonpar.runs_test", "Uji runs", "Runs test")
            .with_description(
                "Menguji keteracakan urutan satu variabel lewat jumlah run setelah \
             dikotomi pada median, rerata, atau nilai yang ditentukan.",
                "Tests the randomness of the order of one variable through the number of runs \
             after dichotomisation at the median, the mean, or a chosen value.",
            )
            .with_profiles(&super::PROFILES)
            .with_slot(numeric_slot(VARIABLE, "Variabel", "Variable").with_count(1, Some(1)))
            .with_option(OptionSpec::choice(
                "split",
                "Pemotongan",
                "Dichotomisation",
                &["median", "mean", "value"],
                "median",
            ))
            .with_option(OptionSpec::float(
                "test_value",
                "Nilai potong",
                "Cut value",
                0.0,
            ))
            .with_option(missing_option("pairwise"))
            .with_verification(
                VerificationLevel::ReferenceImpl,
                &[
                    "Independent recomputation by integer enumeration of the arrangement counts \
              (math.comb): sequence 1,1,0,1,0,0,1,1,1,0 has R = 6 and exact p = 1; alternating \
              twelve has R = 12 and exact p = 4/924 = 0.004329",
                ],
            )
            .with_reference(reference(
                "wald_wolfowitz_1940",
                "Wald, A., & Wolfowitz, J. (1940). On a test whether two samples are from the \
             same population. Annals of Mathematical Statistics, 11(2), 147-162.",
                "10.1214/aoms/1177731909",
                "Definisi uji runs.",
                "The definition of the runs test.",
            ))
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        let mut report = check_numeric(cx, request.role(VARIABLE), VARIABLE);
        if request.role(VARIABLE).len() != 1 {
            report.push(
                Issue::error(
                    ErrorCode::InvalidRequest,
                    "Pilih tepat satu variabel.",
                    "Choose exactly one variable.",
                )
                .with_slot(VARIABLE),
            );
        }
        report
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let name = &request.role(VARIABLE)[0];
        let split = request.option_str("split").unwrap_or("median");
        let test_value = request.option_f64("test_value").unwrap_or(0.0);
        let mut result = result_of(self.descriptor());
        let split_groups = groups(cx, &mut result);

        let mut lead_columns = split_columns(&cx.data);
        lead_columns.push(Column::text("variable", w("Variabel", "Variable")));
        let mut tests = table("tests", w("Uji runs", "Runs test"), &lead_columns)
            .column(Column::int("runs", w("Run", "Runs")))
            .column(Column::int("above", w("Di atas potongan", "Above cut")))
            .column(Column::int("below", w("Di bawah potongan", "Below cut")))
            .column(Column::int(
                "equal",
                w("Sama dengan potongan", "Equal to cut"),
            ))
            .column(Column::num(
                "expected",
                w("Run harapan", "Expected runs"),
                2,
            ))
            .column(Column::num("z", w("z", "z"), 3))
            .column(Column::p("p", w("p", "p")))
            .column(Column::text("basis", w("Dasar p", "p basis")));
        tests.note(w(
            "Nilai yang sama dengan potongan dibuang dari urutan; p eksak adalah dua kali \
             ekor terkecil distribusi run eksak bila terhitung, selain itu p asimtotik \
             dengan koreksi kontinuitas.",
            "Values equal to the cut are dropped from the sequence; the exact p is twice \
             the smaller tail of the exact runs distribution when computed, otherwise the \
             asymptotic p with continuity correction.",
        ));

        for group in &split_groups {
            cx.check_cancelled()?;
            let label = variable(&cx.data, name);
            let usable = |row: usize| group.weight(row) > 0.0;
            let values = group.values(name, |_| true, usable)?;
            let mut lead = split_cells(&group.split);
            lead.push(label.into());
            let weighted_reason = values
                .weights
                .as_ref()
                .is_some_and(|weights| weights.iter().any(|&weight| weight != 1.0))
                .then(reason_weighted);
            if let Some(reason) = &weighted_reason {
                tests.row([lead.as_slice(), &vec![Cell::Undefined(reason.clone()); 8]].concat());
                continue;
            }
            let cut = match split {
                "mean" => {
                    let n = values.values.len() as f64;
                    if n > 0.0 {
                        values.values.iter().sum::<f64>() / n
                    } else {
                        f64::NAN
                    }
                }
                "value" => test_value,
                _ => {
                    let mut sorted = values.values.clone();
                    sorted.sort_unstable_by(|a, b| a.total_cmp(b));
                    if sorted.is_empty() {
                        f64::NAN
                    } else {
                        median_sorted(&sorted)
                    }
                }
            };
            let found = if cut.is_finite() {
                runs_test(&values.values, cut)
            } else {
                Runs {
                    runs: 0,
                    above: 0,
                    below: 0,
                    equal: values.values.len(),
                    expected: f64::NAN,
                    variance: f64::NAN,
                    z: f64::NAN,
                    p_asymptotic: f64::NAN,
                    p_exact: None,
                }
            };
            let one_side = reason_one_side();
            let cell = |value: f64| {
                if value.is_nan() {
                    Cell::Undefined(one_side.clone())
                } else {
                    Cell::Number(value)
                }
            };
            let (p_cell, basis) = match found.p_exact {
                Some(p) => (Cell::Number(p), w("Eksak", "Exact")),
                None => (cell(found.p_asymptotic), w("Asimtotik", "Asymptotic")),
            };
            let basis_cell: Cell = if found.p_exact.is_none() && found.p_asymptotic.is_nan() {
                Cell::Undefined(one_side.clone())
            } else {
                basis.into()
            };
            tests.row(
                [
                    lead.as_slice(),
                    &[
                        Cell::Number(found.runs as f64),
                        Cell::Number(found.above as f64),
                        Cell::Number(found.below as f64),
                        Cell::Number(found.equal as f64),
                        cell(found.expected),
                        cell(found.z),
                        p_cell,
                        basis_cell,
                    ],
                ]
                .concat(),
            );
        }
        result.push(tests.build());
        Ok(result)
    }
}
