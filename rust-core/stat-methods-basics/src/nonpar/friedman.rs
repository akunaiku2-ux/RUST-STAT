//! `general.nonpar.friedman`: specification in `docs/literature/nonpar.md`.

use std::collections::{BTreeMap, HashMap};

use stat_contract::{
    Chart, EngineError, ErrorCode, Issue, MethodDescriptor, MethodRequest, MethodResult,
    ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_math::distribution::{ChiSquared, Continuous, FisherF};
use stat_math::summation::sum;
use stat_report::{Cell, Column, Words};

use crate::comparison::charts_option;
use crate::crosstabs::{check_categories, check_different, slot};
use crate::descriptives::{Unit, chart, table};
use crate::frame::{
    Group, Values, check_numeric, groups, level_name, missing_option, numeric_slot, result_of,
    split_cells, split_columns, split_name, w,
};

use super::{WORK, average_ranks, doubled, reference, tie_cubic};

const RESPONSE: &str = "variables";
const TREATMENT: &str = "group";
const BLOCK: &str = "block";

/// The most treatments.
const MAX_TREATMENTS: usize = 100;

/// The most treatments for which the exact permutation count is attempted.
const MAX_EXACT: usize = 8;

/// The most treatments with box plots.
const CHARTS: usize = 12;

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(Friedman);
}

struct Friedman;

#[derive(Debug, Clone, PartialEq)]
pub struct FriedmanFound {
    /// The rank sum of each treatment.
    pub rank_sums: Vec<f64>,
    /// The tie-corrected Friedman statistic Q.
    pub q: f64,
    /// Degrees of freedom of the chi-square reference.
    pub df: f64,
    /// The chi-square p-value.
    pub p: f64,
    /// The Iman-Davenport F statistic; `NaN` at perfect agreement.
    pub f: f64,
    pub f_df1: f64,
    pub f_df2: f64,
    /// The F p-value; `NaN` when F does not exist.
    pub p_f: f64,
    /// Kendall's W.
    pub w: f64,
    /// The exact permutation p-value, when computed.
    pub p_exact: Option<f64>,
}

/// The Friedman test of complete blocks (`blocks[i][j]` is treatment `j` in block `i`).
pub fn friedman(blocks: &[Vec<f64>]) -> FriedmanFound {
    let n = blocks.len() as f64;
    let k = blocks.first().map_or(0, Vec::len);
    let mut rank_sums = vec![0.0; k];
    let mut tie = 0.0;
    let mut doubled_blocks: Vec<Vec<i64>> = Vec::with_capacity(blocks.len());
    for block in blocks {
        let ranks = average_ranks(block);
        for (total, rank) in rank_sums.iter_mut().zip(&ranks) {
            *total += *rank;
        }
        tie += tie_cubic(block);
        doubled_blocks.push(doubled(&ranks));
    }
    let squares: Vec<f64> = rank_sums.iter().map(|r| r * r).collect();
    let uncorrected =
        12.0 / (n * k as f64 * (k as f64 + 1.0)) * sum(&squares) - 3.0 * n * (k as f64 + 1.0);
    let kf = k as f64;
    let correction = 1.0 - tie / (n * (kf * kf * kf - kf));
    let q = if correction > 0.0 {
        (uncorrected / correction).max(0.0)
    } else {
        f64::NAN
    };
    let df = kf - 1.0;
    let p = if q.is_nan() {
        f64::NAN
    } else {
        ChiSquared::new(df).map(|law| law.sf(q)).unwrap_or(f64::NAN)
    };
    let f_df2 = df * (n - 1.0);
    let f = if q.is_finite() && n * df - q > 0.0 {
        (n - 1.0) * q / (n * df - q)
    } else {
        f64::NAN
    };
    let p_f = if f.is_nan() {
        f64::NAN
    } else {
        FisherF::new(df, f_df2)
            .map(|law| law.sf(f))
            .unwrap_or(f64::NAN)
    };
    let w = q / (n * df);
    let observed: Vec<i64> = rank_sums.iter().map(|r| (2.0 * r).round() as i64).collect();
    let p_exact = if (2..=MAX_EXACT).contains(&k) && n >= 1.0 {
        exact_p(&doubled_blocks, &observed)
    } else {
        None
    };
    FriedmanFound {
        rank_sums,
        q,
        df,
        p,
        f,
        f_df1: df,
        f_df2,
        p_f,
        w,
        p_exact,
    }
}

/// All permutations of `0..k`.
fn permutations(k: usize) -> Vec<Vec<usize>> {
    fn extend(prefix: &mut Vec<usize>, rest: &mut Vec<usize>, out: &mut Vec<Vec<usize>>) {
        if rest.is_empty() {
            out.push(prefix.clone());
            return;
        }
        for i in 0..rest.len() {
            let item = rest.remove(i);
            prefix.push(item);
            extend(prefix, rest, out);
            prefix.pop();
            rest.insert(i, item);
        }
    }
    let mut out = Vec::new();
    extend(&mut Vec::new(), &mut (0..k).collect(), &mut out);
    out
}

/// The fraction of within-block permutations whose doubled rank-sum squares reach the observed
/// value, counted by dynamic programming over the rank-sum vector (the last treatment follows
/// from the block total). `None` over the work budget.
fn exact_p(blocks: &[Vec<i64>], observed: &[i64]) -> Option<f64> {
    let k = observed.len();
    if k < 2 {
        return None;
    }
    let perms = permutations(k);
    let mut dp: HashMap<Vec<i64>, f64> = HashMap::new();
    dp.insert(vec![0; k - 1], 1.0);
    let mut work: u64 = 0;
    for block in blocks {
        work += (dp.len() as u64).checked_mul(perms.len() as u64)?;
        if work > WORK {
            return None;
        }
        let assigns: Vec<Vec<i64>> = perms
            .iter()
            .map(|perm| perm[..k - 1].iter().map(|&i| block[i]).collect())
            .collect();
        let mut next: HashMap<Vec<i64>, f64> = HashMap::with_capacity(dp.len() * 2);
        for (state, &count) in &dp {
            for assign in &assigns {
                let key: Vec<i64> = state.iter().zip(assign).map(|(s, x)| s + x).collect();
                *next.entry(key).or_insert(0.0) += count;
            }
        }
        dp = next;
        if dp.is_empty() {
            return None;
        }
    }
    let block_total: i64 = blocks.first()?.iter().sum();
    let grand_total = block_total * blocks.len() as i64;
    let observed_ss: i64 = observed.iter().map(|r| r * r).sum();
    let mut extreme = 0.0;
    let mut total = 0.0;
    for (state, &count) in &dp {
        if !count.is_finite() {
            return None;
        }
        total += count;
        let last = grand_total - state.iter().sum::<i64>();
        let ss: i64 = state.iter().map(|r| r * r).sum::<i64>() + last * last;
        if ss >= observed_ss {
            extreme += count;
        }
    }
    if total <= 0.0 || !total.is_finite() {
        return None;
    }
    Some(extreme / total)
}

fn reason_two_treatments() -> Words {
    w(
        "diperlukan sedikitnya dua perlakuan yang berisi kasus",
        "at least two treatments with cases are needed",
    )
}

fn reason_two_blocks() -> Words {
    w(
        "diperlukan sedikitnya dua kelompok lengkap",
        "at least two complete blocks are needed",
    )
}

fn reason_tied() -> Words {
    w(
        "setiap kelompok sepenuhnya terikat; faktor koreksinya nol",
        "every block is fully tied; the correction factor is zero",
    )
}

fn reason_perfect() -> Words {
    w(
        "kesesuaian sempurna; statistik F tidak hingga",
        "perfect agreement; the F statistic is infinite",
    )
}

fn reason_no_exact() -> Words {
    w(
        "terlalu banyak permutasi; nilai-p eksak tidak dihitung",
        "too many permutations; the exact p-value is not computed",
    )
}

/// The complete blocks of one split group, and how many candidate blocks were dropped.
struct Assembled {
    blocks: Vec<Vec<f64>>,
    dropped: usize,
    treatments: Vec<Words>,
    weighted: bool,
}

fn assemble(group: &Group<'_>, response: &str, treatment: &str, block: &str) -> Option<Assembled> {
    let y_values = group.data.column(response)?.numeric()?.into_owned();
    let treat = group.data.column(treatment)?.categorical();
    let block_cat = group.data.column(block)?.categorical();
    let k = treat.levels.len();
    let mut cells: BTreeMap<usize, Vec<Option<f64>>> = BTreeMap::new();
    let mut duplicated: BTreeMap<usize, bool> = BTreeMap::new();
    let mut weighted = false;
    if group.weighted() {
        weighted = (0..group.data.n_rows()).any(|row| group.weight(row) != 1.0);
    }
    for row in 0..group.data.n_rows() {
        if group.weight(row) == 0.0 {
            continue;
        }
        let (Some(t), Some(b)) = (treat.codes[row], block_cat.codes[row]) else {
            continue;
        };
        let y = y_values[row];
        if y.is_nan() {
            continue;
        }
        let entry = cells.entry(b).or_insert_with(|| vec![None; k]);
        if entry[t].is_some() {
            duplicated.insert(b, true);
        } else {
            entry[t] = Some(y);
        }
    }
    let mut blocks = Vec::new();
    let mut dropped = 0;
    for (code, entry) in cells {
        let mut values = Vec::with_capacity(k);
        let mut complete = !duplicated.get(&code).copied().unwrap_or(false);
        for cell in entry {
            match cell {
                Some(value) => values.push(value),
                None => complete = false,
            }
        }
        if complete {
            blocks.push(values);
        } else {
            dropped += 1;
        }
    }
    Some(Assembled {
        blocks,
        dropped,
        treatments: treat.levels.iter().map(level_name).collect(),
        weighted,
    })
}

enum Outcome {
    Ready(FriedmanFound),
    Reason(Words),
}

impl Method for Friedman {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.nonpar.friedman",
            "Uji Friedman",
            "Friedman test",
        )
        .with_description(
            "Membandingkan beberapa perlakuan dalam kelompok-kelompok lengkap lewat peringkat di dalam \
             kelompok; statistik Q dibandingkan dengan distribusi chi-kuadrat, dengan bentuk F \\
             Iman-Davenport, W Kendall, dan nilai-p eksak lewat permutasi dalam kelompok.",
            "Compares several treatments in complete blocks through the within-block ranks; the \
             Q statistic is judged against the chi-square distribution, with the \
             Iman-Davenport F form, Kendall's W, and an exact within-block permutation p-value.",
        )
        .with_profiles(&super::PROFILES)
        .with_slot(numeric_slot(RESPONSE, "Variabel", "Variable"))
        .with_slot(slot(TREATMENT, "Perlakuan", "Treatment"))
        .with_slot(slot(BLOCK, "Kelompok", "Block"))
        .with_option(missing_option("pairwise"))
        .with_option(charts_option())
        .with_verification(
            VerificationLevel::Published,
            &[
                "Hollander & Wolfe (1973) rounding times as printed in the R friedman.test \
                 manual: rank sums, Q, F, W and exact p-value computed from the printed data; Q recomputed with SciPy 1.17.1 (P-101) from the printed data",
            ],
        )
        .with_reference(reference(
            "friedman_1937",
            "Friedman, M. (1937). The use of ranks to avoid the assumption of normality implicit \
             in the analysis of variance. Journal of the American Statistical Association, \
             32(200), 675-701.",
            "10.1080/01621459.1937.10503522",
            "Definisi uji dua arah menurut peringkat.",
            "The two-way analysis of variance by ranks.",
        ))
        .with_reference(reference(
            "iman_davenport_1980",
            "Iman, R. L., & Davenport, J. M. (1980). Approximations of the critical region of the \
             F-statistic in two-way analysis of variance by ranks. Communications in \
             Statistics - Theory and Methods, 9(6), 571-595.",
            "10.1080/03610928008827904",
            "Bentuk F yang lebih terkalibrasi untuk sampel kecil.",
            "The better-calibrated F form for small samples.",
        ))
        .with_reference(reference(
            "kendall_babington_smith_1939",
            "Kendall, M. G., & Babington Smith, B. (1939). The problem of m rankings. Annals of \
             Mathematical Statistics, 10(3), 275-287.",
            "10.1214/aoms/1177732186",
            "Koefisien keselarasan W.",
            "The coefficient of concordance W.",
        ))
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        let mut report = check_numeric(cx, request.role(RESPONSE), RESPONSE);
        let (response, treatment, block) = (
            request.role(RESPONSE),
            request.role(TREATMENT),
            request.role(BLOCK),
        );
        if response.len() != 1 {
            report.push(
                Issue::error(
                    ErrorCode::InvalidRequest,
                    "Pilih tepat satu variabel tanggapan.",
                    "Choose exactly one response variable.",
                )
                .with_slot(RESPONSE),
            );
        }
        if treatment.len() != 1 {
            report.push(
                Issue::error(
                    ErrorCode::InvalidRequest,
                    "Pilih tepat satu variabel perlakuan.",
                    "Choose exactly one treatment variable.",
                )
                .with_slot(TREATMENT),
            );
        }
        if block.len() != 1 {
            report.push(
                Issue::error(
                    ErrorCode::InvalidRequest,
                    "Pilih tepat satu variabel kelompok.",
                    "Choose exactly one block variable.",
                )
                .with_slot(BLOCK),
            );
        }
        for name in treatment {
            check_categories(&cx.data, TREATMENT, name, MAX_TREATMENTS, &mut report);
        }
        for name in block {
            check_categories(&cx.data, BLOCK, name, usize::MAX, &mut report);
        }
        check_different(TREATMENT, response, treatment, &mut report);
        check_different(BLOCK, response, block, &mut report);
        check_different(BLOCK, treatment, block, &mut report);
        report
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let response = request.role(RESPONSE);
        let treatment = request.role(TREATMENT);
        let block = request.role(BLOCK);
        let mut result = result_of(self.descriptor());
        let split_groups = groups(cx, &mut result);
        let lead = split_columns(&cx.data);
        let mut cases = table("cases", w("Kasus", "Cases"), &lead)
            .column(Column::int(
                "blocks",
                w("Kelompok lengkap", "Complete blocks"),
            ))
            .column(Column::int("dropped", w("Dibuang", "Dropped")));
        let mut ranks_table = table("ranks", w("Peringkat", "Ranks"), &lead)
            .column(Column::text("treatment", w("Perlakuan", "Treatment")))
            .column(Column::int("n", w("N", "N")))
            .column(Column::num(
                "rank_sum",
                w("Jumlah peringkat", "Rank sum"),
                1,
            ))
            .column(Column::num(
                "mean_rank",
                w("Peringkat rata-rata", "Mean rank"),
                2,
            ));
        let mut tests = table("tests", w("Uji Friedman", "Friedman test"), &lead)
            .column(Column::num("q", w("Q", "Q"), 3))
            .column(Column::int("df", w("db", "df")))
            .column(Column::p("p", w("p", "p")))
            .column(Column::num("f", w("F", "F"), 3))
            .column(Column::int("f_df1", w("db1", "df1")))
            .column(Column::int("f_df2", w("db2", "df2")))
            .column(Column::p("p_f", w("p(F)", "p(F)")))
            .column(Column::num("w", w("W", "W"), 3))
            .column(Column::p("p_exact", w("p eksak", "Exact p")));
        tests.note(w(
            "Kelompok yang tidak lengkap dibuang. Bentuk F adalah aproksimasi Iman-Davenport.",
            "Incomplete blocks are dropped. The F form is the Iman-Davenport approximation.",
        ));

        let mut charts_out: Vec<Chart> = Vec::new();
        let drawn = request.option_bool("charts") != Some(false);
        for (index, group) in split_groups.iter().enumerate() {
            cx.check_cancelled()?;
            let assembled = assemble(group, &response[0], &treatment[0], &block[0]);
            let Some(assembled) = assembled else {
                continue;
            };
            let lead_cells = split_cells(&group.split);
            let with = |cells: &[Cell]| [lead_cells.as_slice(), cells].concat();
            cases.row(with(&[
                Cell::Number(assembled.blocks.len() as f64),
                Cell::Number(assembled.dropped as f64),
            ]));
            let outcome = if assembled.weighted {
                Outcome::Reason(super::reason_weighted())
            } else if assembled.treatments.len() < 2 {
                Outcome::Reason(reason_two_treatments())
            } else if assembled.blocks.len() < 2 {
                Outcome::Reason(reason_two_blocks())
            } else {
                Outcome::Ready(friedman(&assembled.blocks))
            };
            let n = assembled.blocks.len() as f64;
            for (t, name) in assembled.treatments.iter().enumerate() {
                let (sum_cell, mean_cell) = match &outcome {
                    Outcome::Ready(found) => {
                        let rank_sum = found.rank_sums[t];
                        (
                            Cell::Number(rank_sum),
                            if n > 0.0 {
                                Cell::Number(rank_sum / n)
                            } else {
                                Cell::Undefined(reason_two_blocks())
                            },
                        )
                    }
                    Outcome::Reason(reason) => (
                        Cell::Undefined(reason.clone()),
                        Cell::Undefined(reason.clone()),
                    ),
                };
                ranks_table.row(with(&[
                    name.clone().into(),
                    Cell::Number(n),
                    sum_cell,
                    mean_cell,
                ]));
            }
            match &outcome {
                Outcome::Reason(reason) => {
                    tests.row(with(&vec![Cell::Undefined(reason.clone()); 9]));
                }
                Outcome::Ready(found) => {
                    let tied = reason_tied();
                    let cell = |value: f64, reason: &Words| -> Cell {
                        if value.is_nan() {
                            Cell::Undefined(reason.clone())
                        } else {
                            Cell::Number(value)
                        }
                    };
                    let f_cell = if found.f.is_nan() && !found.q.is_nan() {
                        Cell::Undefined(reason_perfect())
                    } else {
                        cell(found.f, &tied)
                    };
                    let pf_cell = if found.p_f.is_nan() && !found.q.is_nan() {
                        Cell::Undefined(reason_perfect())
                    } else {
                        cell(found.p_f, &tied)
                    };
                    tests.row(with(&[
                        cell(found.q, &tied),
                        Cell::Number(found.df),
                        cell(found.p, &tied),
                        f_cell,
                        Cell::Number(found.f_df1),
                        Cell::Number(found.f_df2),
                        pf_cell,
                        cell(found.w, &tied),
                        match found.p_exact {
                            Some(p) => Cell::Number(p),
                            None => Cell::Undefined(reason_no_exact()),
                        },
                    ]));
                }
            }
            if drawn && assembled.treatments.len() <= CHARTS && !assembled.blocks.is_empty() {
                let base = w("Nilai menurut perlakuan", "Values by treatment");
                let title = match split_name(&group.split) {
                    Some(split) => Words::new(
                        format!("{}, {}", base.id, split.id),
                        format!("{}, {}", base.en, split.en),
                    ),
                    None => base,
                };
                let units: Vec<Unit> = assembled
                    .treatments
                    .iter()
                    .enumerate()
                    .map(|(t, name)| {
                        let values: Vec<f64> = assembled.blocks.iter().map(|b| b[t]).collect();
                        let count = values.len();
                        Unit::new(
                            vec![name.clone().into()],
                            name.clone(),
                            Values {
                                values,
                                weights: None,
                                cases: (1..=count).collect(),
                                missing: 0.0,
                            },
                        )
                    })
                    .collect();
                if let Some(boxes) = chart::boxes(
                    &format!("box_{}", index + 1),
                    &title,
                    &units.iter().collect::<Vec<_>>(),
                ) {
                    charts_out.push(boxes);
                }
            }
        }
        result.push(cases.build());
        result.push(ranks_table.build());
        result.push(tests.build());
        for chart in charts_out {
            result.push(chart);
        }
        Ok(result)
    }
}
