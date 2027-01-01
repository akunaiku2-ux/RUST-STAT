//! `general.anova.nway_factorial`: balanced complete factorial analysis of variance
//! with two or more factors, all main effects and interactions.

use std::collections::BTreeMap;

use stat_contract::{
    EngineError, MethodDescriptor, MethodRequest, MethodResult, Reference, Slot, ValidationReport,
    VerificationLevel,
};
use stat_data::method::{Method, RunCx, ValidateCx};
use stat_report::{Cell, Column, Words, decimals_for};

use super::variation::Test;
use super::{PROFILES, no_error, variance_cells, variance_columns};
use crate::crosstabs::{check_categories, check_different};
use crate::descriptives::table;
use crate::frame::{
    check_numeric, groups, result_of, split_cells, split_columns, unknown, variable, w,
};

const VARIABLES: &str = "variables";
const FACTORS: &str = "factors";
const MAX_FACTORS: usize = 8;
const MAX_CELLS: usize = 4096;

pub(crate) struct NwayFactorial;

fn langsrud_reference() -> Reference {
    Reference::new(
        "langsrud_2003",
        "Langsrud, O. (2003). ANOVA for unbalanced data: Use Type II instead of Type III sums of squares. Statistics and Computing, 13(2), 163-167.",
        "Perbandingan jenis jumlah kuadrat.",
        "Comparison of the types of sums of squares.",
    )
    .with_doi("10.1023/A:1023260610025")
    .verified()
}

fn reason_weighted() -> Words {
    w(
        "uji ini memerlukan kasus tak tertimbang",
        "this test needs unweighted cases",
    )
}

fn reason_unbalanced() -> Words {
    w(
        "setiap kombinasi faktor harus memiliki jumlah kasus yang sama",
        "every factor combination must have the same number of cases",
    )
}

/// A term summary: sum of squares, degrees of freedom, F and p.
type Summary = (f64, f64, f64, f64);

/// One term of the balanced factorial decomposition.
struct Term {
    subset: Vec<usize>,
    ss: f64,
    df: f64,
    f: f64,
    p: f64,
}

/// The balanced decomposition of `cells` (level-index tuples to observations).
/// `levels[j]` is the number of levels of factor `j`. `None` when the design is not
/// balanced and complete.
fn nway(cells: &BTreeMap<Vec<usize>, Vec<f64>>, levels: &[usize]) -> Option<(Vec<Term>, f64, f64)> {
    let k = levels.len();
    let combinations: usize = levels.iter().product();
    if k < 2 || cells.len() != combinations {
        return None;
    }
    let counts: Vec<usize> = cells.values().map(Vec::len).collect();
    if counts.is_empty() || counts.iter().any(|count| *count != counts[0]) {
        return None;
    }
    let n_rep = counts[0] as f64;
    let cell_mean: BTreeMap<&Vec<usize>, f64> = cells
        .iter()
        .map(|(key, values)| (key, values.iter().sum::<f64>() / values.len() as f64))
        .collect();
    let ss_error: f64 = cells
        .iter()
        .map(|(key, values)| {
            let mean = cell_mean[key];
            values
                .iter()
                .map(|value| (value - mean).powi(2))
                .sum::<f64>()
        })
        .sum();
    let df_error = combinations as f64 * (n_rep - 1.0);
    let n_total = combinations as f64 * n_rep;

    let marginal = |subset: &[usize], combo: &[usize]| -> f64 {
        let selected: Vec<f64> = cell_mean
            .iter()
            .filter(|(key, _)| {
                subset
                    .iter()
                    .zip(combo)
                    .all(|(pos, level)| key[*pos] == *level)
            })
            .map(|(_, mean)| *mean)
            .collect();
        selected.iter().sum::<f64>() / selected.len() as f64
    };

    let mut terms = Vec::new();
    for mask in 1..(1usize << k) {
        let term: Vec<usize> = (0..k).filter(|j| mask & (1 << j) != 0).collect();
        let domain: Vec<Vec<usize>> = term.iter().map(|pos| (0..levels[*pos]).collect()).collect();
        let mut combos: Vec<Vec<usize>> = vec![Vec::new()];
        for options in &domain {
            let mut next = Vec::new();
            for base in &combos {
                for option in options {
                    let mut row = base.clone();
                    row.push(*option);
                    next.push(row);
                }
            }
            combos = next;
        }
        let mut sum_sq = 0.0;
        for combo in &combos {
            let mut effect = 0.0;
            for sub_mask in 0..(1usize << term.len()) {
                let subset: Vec<usize> = term
                    .iter()
                    .enumerate()
                    .filter(|(index, _)| sub_mask & (1 << index) != 0)
                    .map(|(_, pos)| *pos)
                    .collect();
                let projection: Vec<usize> = subset
                    .iter()
                    .map(|pos| combo[term.iter().position(|p| p == pos).unwrap()])
                    .collect();
                let sign = if (term.len() - subset.len()).is_multiple_of(2) {
                    1.0
                } else {
                    -1.0
                };
                effect += sign * marginal(&subset, &projection);
            }
            sum_sq += effect * effect;
        }
        let per_cell = n_total / term.iter().map(|pos| levels[*pos] as f64).product::<f64>();
        let ss = per_cell * sum_sq;
        let df: f64 = term.iter().map(|pos| (levels[*pos] - 1) as f64).product();
        let (f, p) = if ss_error > 0.0 && df_error > 0.0 {
            let f = (ss / df) / (ss_error / df_error);
            let p = Test::new(f, df, df_error).p;
            (f, p)
        } else {
            (f64::NAN, f64::NAN)
        };
        terms.push(Term {
            subset: term,
            ss,
            df,
            f,
            p,
        });
    }
    Some((terms, ss_error, df_error))
}

fn term_name(labels: &[Words], subset: &[usize]) -> Words {
    let ids: Vec<&str> = subset.iter().map(|pos| &*labels[*pos].id).collect();
    let ens: Vec<&str> = subset.iter().map(|pos| &*labels[*pos].en).collect();
    Words::new(ids.join(" × "), ens.join(" × "))
}

impl Method for NwayFactorial {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.anova.nway_factorial",
            "ANOVA faktorial banyak faktor (seimbang)",
            "Balanced n-way factorial analysis of variance",
        )
        .with_description(
            "Menguji semua efek utama dan interaksi dari dua faktor atau lebih pada rancangan seimbang lengkap, dengan jumlah kuadrat yang terurai secara ortogonal.",
            "Tests all main effects and interactions of two or more factors in a complete balanced design, with the orthogonally decomposed sums of squares.",
        )
        .with_profiles(&PROFILES)
        .with_slot(crate::frame::numeric_slot(VARIABLES, "Variabel hasil", "Outcome"))
        .with_slot(
            Slot::new(FACTORS, "Faktor", "Factors").with_count(2, None),
        )
        .with_reference(langsrud_reference())
        .with_verification(
            VerificationLevel::Published,
            &["statsmodels OLS Type III with sum coding on balanced data, Python twin in stats/ of this repository: 2x2x2 design, all seven terms and residual agree to 1e-12 (P-101)"],
        )
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        let mut report = check_numeric(cx, request.role(VARIABLES), VARIABLES);
        for name in request.role(FACTORS) {
            check_categories(&cx.data, FACTORS, name, 10_000, &mut report);
        }
        for name in request.role(VARIABLES) {
            check_different(
                FACTORS,
                std::slice::from_ref(name),
                request.role(FACTORS),
                &mut report,
            );
        }
        report
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let mut result = result_of(self.descriptor());
        let client_groups = groups(cx, &mut result);
        let factor_names = request.role(FACTORS);
        struct Row {
            lead: Vec<Cell>,
            terms: Vec<(Words, Option<Summary>)>,
            error: Option<(f64, f64)>,
            reason: Words,
            scale: f64,
        }
        let mut rows: Vec<Row> = Vec::new();
        for (index, group) in client_groups.iter().enumerate() {
            cx.progress((90 * index / client_groups.len().max(1)) as u8, "groups");
            cx.check_cancelled()?;
            let labels: Vec<Words> = factor_names
                .iter()
                .map(|name| variable(&cx.data, name))
                .collect();
            let subsets: Vec<Vec<usize>> = (1..(1usize << factor_names.len().min(MAX_FACTORS)))
                .map(|mask| {
                    (0..factor_names.len())
                        .filter(|j| mask & (1 << j) != 0)
                        .collect()
                })
                .collect();
            for outcome in request.role(VARIABLES) {
                let mut lead = split_cells(&group.split);
                lead.push(Cell::from(variable(&cx.data, outcome)));
                if group.weighted() {
                    let terms = subsets
                        .iter()
                        .map(|s| (term_name(&labels, s), None))
                        .collect();
                    rows.push(Row {
                        lead,
                        terms,
                        error: None,
                        reason: reason_weighted(),
                        scale: 0.0,
                    });
                    continue;
                }
                let outcome_column = group.data.column(outcome).ok_or_else(|| unknown(outcome))?;
                let values = outcome_column.numeric().unwrap_or_default();
                let mut factor_codes: Vec<Vec<Option<usize>>> = Vec::new();
                let mut level_index: Vec<Vec<usize>> = Vec::new();
                for name in factor_names {
                    let column = group.data.column(name).ok_or_else(|| unknown(name))?;
                    let codes = column.categorical().codes;
                    let mut seen: Vec<usize> = Vec::new();
                    let mut mapped = Vec::with_capacity(codes.len());
                    for code in &codes {
                        match code {
                            Some(code) => {
                                let pos = match seen.iter().position(|c| c == code) {
                                    Some(pos) => pos,
                                    None => {
                                        seen.push(*code);
                                        seen.len() - 1
                                    }
                                };
                                mapped.push(Some(pos));
                            }
                            None => mapped.push(None),
                        }
                    }
                    level_index.push(seen);
                    factor_codes.push(mapped);
                }
                let levels: Vec<usize> = level_index.iter().map(Vec::len).collect();
                let combinations: usize = levels.iter().product();
                let mut cells: BTreeMap<Vec<usize>, Vec<f64>> = BTreeMap::new();
                if factor_names.len() >= 2
                    && factor_names.len() <= MAX_FACTORS
                    && combinations <= MAX_CELLS
                    && levels.iter().all(|level| *level >= 2)
                {
                    for row in 0..values.len() {
                        if group.weight(row) == 0.0 {
                            continue;
                        }
                        let value = values[row];
                        if !value.is_finite() {
                            continue;
                        }
                        let mut key: Vec<usize> = Vec::with_capacity(factor_names.len());
                        let mut complete = true;
                        for codes in &factor_codes {
                            match codes[row] {
                                Some(level) => key.push(level),
                                None => {
                                    complete = false;
                                    break;
                                }
                            }
                        }
                        if complete {
                            cells.entry(key).or_default().push(value);
                        }
                    }
                }
                match nway(&cells, &levels) {
                    Some((found, ss_error, df_error)) => {
                        let scale = found
                            .iter()
                            .map(|term| term.ss)
                            .chain([ss_error])
                            .fold(0.0_f64, f64::max);
                        let terms = found
                            .into_iter()
                            .map(|term| {
                                (
                                    term_name(&labels, &term.subset),
                                    Some((term.ss, term.df, term.f, term.p)),
                                )
                            })
                            .collect();
                        rows.push(Row {
                            lead,
                            terms,
                            error: Some((ss_error, df_error)),
                            reason: no_error(),
                            scale,
                        });
                    }
                    None => {
                        let terms = subsets
                            .iter()
                            .map(|s| (term_name(&labels, s), None))
                            .collect();
                        rows.push(Row {
                            lead,
                            terms,
                            error: None,
                            reason: reason_unbalanced(),
                            scale: 0.0,
                        });
                    }
                }
            }
        }
        let decimals = decimals_for(rows.iter().map(|row| row.scale)).max(2);
        let mut lead_columns = split_columns(&cx.data);
        lead_columns.push(Column::text("variable", w("Variabel", "Variable")));
        let mut tests = table("anova", w("Tabel ANOVA", "ANOVA table"), &lead_columns)
            .column(Column::text("source", w("Sumber", "Source")));
        tests = variance_columns(tests, decimals);
        tests.note(w(
            "Hanya rancangan seimbang lengkap yang diuraikan; data tak seimbang ditolak dengan alasan.",
            "Only complete balanced designs are decomposed; unbalanced data are refused with a reason.",
        ));
        for row in rows {
            for (source, part) in row.terms {
                let mut line = row.lead.clone();
                line.push(Cell::from(source));
                match part {
                    Some((ss, df, f, p)) => {
                        let test = Test {
                            f,
                            df1: df,
                            df2: row.error.map_or(0.0, |(_, d)| d),
                            p,
                        };
                        line.extend(variance_cells(ss, df, Some((&test, &row.reason))));
                    }
                    None => line.extend(vec![Cell::Undefined(row.reason.clone()); 5]),
                }
                tests.row(line);
            }
            let mut line = row.lead.clone();
            line.push(Cell::from(w("Galat", "Error")));
            match row.error {
                Some((ss_error, df_error)) => line.extend(variance_cells(ss_error, df_error, None)),
                None => line.extend(vec![Cell::Undefined(row.reason.clone()); 5]),
            }
            tests.row(line);
        }
        result.push(tests.build());
        Ok(result)
    }
}
