//! `general.anova.repeated_measures` and `general.anova.mixed_design`: univariate
//! repeated-measures tables in long format, complete and balanced.

use stat_contract::{
    EngineError, MethodDescriptor, MethodRequest, MethodResult, Reference, ValidationReport,
    VerificationLevel,
};
use stat_data::method::{Method, RunCx, ValidateCx};
use stat_report::{Cell, Column, Words, decimals_for};

use super::variation::Test;
use super::{PROFILES, no_error, variance_cells, variance_columns};
use crate::crosstabs::{check_categories, check_different, slot};
use crate::descriptives::table;
use crate::frame::{
    Group, check_numeric, groups, result_of, split_cells, split_columns, variable, w,
};

const VARIABLES: &str = "variables";
const WITHIN: &str = "within";
const SUBJECT: &str = "subject";
const BETWEEN: &str = "between";

pub(crate) struct RepeatedMeasures;
pub(crate) struct MixedDesign;

fn gg_reference() -> Reference {
    Reference::new(
        "greenhouse_geisser_1959",
        "Greenhouse, S. W., & Geisser, S. (1959). On methods in the analysis of profile data. Psychometrika, 24(2), 95-112.",
        "Koreksi derajat bebas untuk pelanggaran sferisitas.",
        "Correction of the degrees of freedom for violated sphericity.",
    )
    .with_doi("10.1007/BF02289823")
    .verified()
}

fn hf_reference() -> Reference {
    Reference::new(
        "huynh_feldt_1970",
        "Huynh, H., & Feldt, L. S. (1970). Conditions under which mean square ratios in repeated measurements designs have an exact F-distribution. Journal of the American Statistical Association, 65(332), 1582-1589.",
        "Koreksi derajat bebas Huynh-Feldt.",
        "The Huynh-Feldt correction of the degrees of freedom.",
    )
    .with_doi("10.3102/10769986001001069")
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
        "setiap subjek harus memiliki nilai pada setiap waktu",
        "every subject must have a value at every time",
    )
}

/// One table part: sum of squares, degrees of freedom, and its test when it has one.
type Part = (f64, f64, Option<Test>);

/// Sums of squares of one complete subjects-by-times matrix.
fn rm_parts(y: &[Vec<f64>]) -> (f64, f64, f64) {
    let n = y.len() as f64;
    let t = y[0].len() as f64;
    let grand = y.iter().flatten().sum::<f64>() / (n * t);
    let ss_subject = t * y
        .iter()
        .map(|row| (row.iter().sum::<f64>() / t - grand).powi(2))
        .sum::<f64>();
    let ss_time = n
        * (0..y[0].len())
            .map(|j| (y.iter().map(|row| row[j]).sum::<f64>() / n - grand).powi(2))
            .sum::<f64>();
    let ss_total = y
        .iter()
        .flatten()
        .map(|value| (value - grand).powi(2))
        .sum::<f64>();
    (ss_subject, ss_time, ss_total - ss_subject - ss_time)
}

/// Sums of squares of balanced between-group blocks: between, subjects within groups,
/// within, interaction, residual.
fn mixed_parts(blocks: &[Vec<Vec<f64>>]) -> (f64, f64, f64, f64, f64) {
    let g = blocks.len();
    let n = blocks[0].len();
    let t = blocks[0][0].len();
    let (gf, nf, tf) = (g as f64, n as f64, t as f64);
    let all: Vec<f64> = blocks.iter().flatten().flatten().copied().collect();
    let grand = all.iter().sum::<f64>() / all.len() as f64;
    let ss_total: f64 = all.iter().map(|value| (value - grand).powi(2)).sum();
    let group_mean: Vec<f64> = blocks
        .iter()
        .map(|block| block.iter().flatten().sum::<f64>() / (nf * tf))
        .collect();
    let ss_between = nf
        * tf
        * group_mean
            .iter()
            .map(|mean| (mean - grand).powi(2))
            .sum::<f64>();
    let ss_subjects: f64 = blocks
        .iter()
        .zip(&group_mean)
        .map(|(block, gmean)| {
            tf * block
                .iter()
                .map(|row| (row.iter().sum::<f64>() / tf - gmean).powi(2))
                .sum::<f64>()
        })
        .sum();
    let time_mean: Vec<f64> = (0..t)
        .map(|j| {
            blocks
                .iter()
                .map(|block| block.iter().map(|row| row[j]).sum::<f64>())
                .sum::<f64>()
                / (gf * nf)
        })
        .collect();
    let ss_within = gf
        * nf
        * time_mean
            .iter()
            .map(|mean| (mean - grand).powi(2))
            .sum::<f64>();
    let mut ss_interaction = 0.0;
    for (gi, block) in blocks.iter().enumerate() {
        for j in 0..t {
            let gt = block.iter().map(|row| row[j]).sum::<f64>() / nf;
            ss_interaction += nf * (gt - group_mean[gi] - time_mean[j] + grand).powi(2);
        }
    }
    let ss_resid = ss_total - ss_between - ss_subjects - ss_within - ss_interaction;
    (ss_between, ss_subjects, ss_within, ss_interaction, ss_resid)
}

fn f_test(ss: f64, df: f64, error_ss: f64, error_df: f64) -> Test {
    let f = if error_ss > 0.0 && error_df > 0.0 && df > 0.0 {
        (ss / df) / (error_ss / error_df)
    } else {
        f64::NAN
    };
    Test::new(f, df, error_df)
}

/// The rows of the subjects-by-times matrix of one outcome in one section: subjects in
/// order of appearance, times likewise. `Err` carries the reason as words when the
/// layout is not complete and balanced.
fn matrix(
    group: &Group<'_>,
    outcome: &str,
    within: &str,
    subject: &str,
    between: Option<&str>,
) -> Result<Vec<(Option<usize>, Vec<Vec<f64>>)>, Words> {
    let outcome_column = group.data.column(outcome).ok_or_else(reason_unbalanced)?;
    let values = outcome_column.numeric().ok_or_else(reason_unbalanced)?;
    let within_codes = group
        .data
        .column(within)
        .ok_or_else(reason_unbalanced)?
        .categorical()
        .codes;
    let subject_codes = group
        .data
        .column(subject)
        .ok_or_else(reason_unbalanced)?
        .categorical()
        .codes;
    let between_codes = match between {
        Some(name) => Some(
            group
                .data
                .column(name)
                .ok_or_else(reason_unbalanced)?
                .categorical()
                .codes,
        ),
        None => None,
    };
    let mut subjects: Vec<usize> = Vec::new();
    let mut times: Vec<usize> = Vec::new();
    let mut between_of: Vec<Option<usize>> = Vec::new();
    let mut cells: Vec<Vec<Option<f64>>> = Vec::new();
    for row in 0..values.len() {
        let weight = group.weight(row);
        if weight == 0.0 {
            continue;
        }
        let (Some(wcode), Some(scode)) = (within_codes[row], subject_codes[row]) else {
            continue;
        };
        let value = values[row];
        if !value.is_finite() {
            continue;
        }
        let bcode = between_codes.as_ref().and_then(|codes| codes[row]);
        if between.is_some() && bcode.is_none() {
            continue;
        }
        let spos = match subjects.iter().position(|s| *s == scode) {
            Some(pos) => pos,
            None => {
                subjects.push(scode);
                cells.push(Vec::new());
                between_of.push(bcode);
                subjects.len() - 1
            }
        };
        if between_of[spos].is_none() {
            between_of[spos] = bcode;
        } else if between_of[spos] != bcode {
            return Err(reason_unbalanced());
        }
        let tpos = match times.iter().position(|t| *t == wcode) {
            Some(pos) => pos,
            None => {
                times.push(wcode);
                for cell in &mut cells {
                    cell.push(None);
                }
                times.len() - 1
            }
        };
        if cells[spos].len() <= tpos {
            cells[spos].resize(tpos + 1, None);
        }
        if cells[spos][tpos].is_some() {
            return Err(reason_unbalanced());
        }
        cells[spos][tpos] = Some(value);
    }
    if subjects.len() < 2 || times.len() < 2 {
        return Err(reason_unbalanced());
    }
    let mut blocks: Vec<(Option<usize>, Vec<Vec<f64>>)> = Vec::new();
    for (row, cell) in cells.into_iter().enumerate() {
        if cell.len() != times.len() || cell.iter().any(Option::is_none) {
            return Err(reason_unbalanced());
        }
        let matrix_row: Vec<f64> = cell.into_iter().map(Option::unwrap).collect();
        let bcode = between_of[row];
        match blocks.iter_mut().find(|(b, _)| *b == bcode) {
            Some((_, block)) => block.push(matrix_row),
            None => blocks.push((bcode, vec![matrix_row])),
        }
    }
    if between.is_some() {
        let sizes: Vec<usize> = blocks.iter().map(|(_, block)| block.len()).collect();
        if blocks.len() < 2 || sizes.iter().any(|size| *size != sizes[0]) || sizes[0] < 2 {
            return Err(reason_unbalanced());
        }
    }
    Ok(blocks)
}

fn validate_common(cx: &ValidateCx<'_>, request: &MethodRequest, mixed: bool) -> ValidationReport {
    let mut report = check_numeric(cx, request.role(VARIABLES), VARIABLES);
    for (name, most) in request.role(WITHIN).iter().map(|n| (n, 10_000)) {
        check_categories(&cx.data, WITHIN, name, most, &mut report);
    }
    for name in request.role(SUBJECT) {
        check_categories(&cx.data, SUBJECT, name, 1_000_000, &mut report);
    }
    if mixed {
        for name in request.role(BETWEEN) {
            check_categories(&cx.data, BETWEEN, name, 10_000, &mut report);
        }
    }
    for name in request.role(VARIABLES) {
        check_different(
            WITHIN,
            std::slice::from_ref(name),
            request.role(WITHIN),
            &mut report,
        );
        check_different(
            SUBJECT,
            std::slice::from_ref(name),
            request.role(SUBJECT),
            &mut report,
        );
    }
    report
}

#[allow(clippy::too_many_arguments)]
fn descriptor_common(
    id: &str,
    title_id: &str,
    title_en: &str,
    description_id: &str,
    description_en: &str,
    mixed: bool,
    verification: VerificationLevel,
    sources: &[&str],
) -> MethodDescriptor {
    let descriptor = MethodDescriptor::new(id, title_id, title_en)
        .with_description(description_id, description_en)
        .with_profiles(&PROFILES)
        .with_slot(crate::frame::numeric_slot(
            VARIABLES,
            "Variabel hasil",
            "Outcome",
        ))
        .with_slot(slot(WITHIN, "Faktor dalam subjek", "Within-subject factor"))
        .with_slot(slot(SUBJECT, "Subjek", "Subject"));
    let descriptor = if mixed {
        descriptor.with_slot(slot(
            BETWEEN,
            "Faktor antar subjek",
            "Between-subject factor",
        ))
    } else {
        descriptor
    };
    descriptor
        .with_reference(gg_reference())
        .with_reference(hf_reference())
        .with_verification(verification, sources)
}

impl Method for RepeatedMeasures {
    fn descriptor(&self) -> MethodDescriptor {
        descriptor_common(
            "general.anova.repeated_measures",
            "ANOVA pengukuran berulang",
            "Repeated-measures analysis of variance",
            "Menguji apakah rata-rata suatu variabel sama pada beberapa waktu dari subjek yang sama, dengan tabel jumlah kuadrat dalam subjek.",
            "Tests whether the mean of a variable is the same at several times for the same subjects, with the within-subject sums of squares table.",
            false,
            VerificationLevel::Published,
            &[
                "statsmodels AnovaRM, Python twin in stats/ of this repository: 8 subjects by 3 times, F 14.007853, df (2, 14), p 0.000456 (P-101)",
            ],
        )
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_common(cx, request, false)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        run_rm(cx, request, false)
    }
}

impl Method for MixedDesign {
    fn descriptor(&self) -> MethodDescriptor {
        descriptor_common(
            "general.anova.mixed_design",
            "ANOVA campuran (faktor antar dan dalam subjek)",
            "Mixed analysis of variance (between- and within-subject factors)",
            "Menguji satu faktor antar subjek dan satu faktor dalam subjek beserta interaksinya, dengan galat yang terpisah untuk efek antar dan dalam subjek.",
            "Tests one between-subject factor and one within-subject factor with their interaction, with separate errors for the between and within effects.",
            true,
            VerificationLevel::ReferenceImpl,
            &[
                "Independent NumPy recomputation of the split-plot decomposition, Python twin in stats/ of this repository: 2 groups by 6 subjects by 3 times, sums of squares partition the total; calibration 300 replicates at level 0.05 (P-101). statsmodels AnovaRM does not support between-subject effects.",
            ],
        )
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_common(cx, request, true)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        run_rm(cx, request, true)
    }
}

fn run_rm(
    cx: &mut RunCx<'_>,
    request: &MethodRequest,
    mixed: bool,
) -> Result<MethodResult, EngineError> {
    let descriptor = if mixed {
        MixedDesign.descriptor()
    } else {
        RepeatedMeasures.descriptor()
    };
    let mut result = result_of(descriptor);
    let client_groups = groups(cx, &mut result);
    let within_name = request.role(WITHIN).first().cloned();
    let subject_name = request.role(SUBJECT).first().cloned();
    let between_name = if mixed {
        request.role(BETWEEN).first().cloned()
    } else {
        None
    };
    struct Row {
        lead: Vec<Cell>,
        decimals: f64,
        cells: Vec<(Words, Option<Part>)>,
        reason: Words,
    }
    let mut rows: Vec<Row> = Vec::new();
    for (index, group) in client_groups.iter().enumerate() {
        cx.progress((90 * index / client_groups.len().max(1)) as u8, "groups");
        cx.check_cancelled()?;
        for outcome in request.role(VARIABLES) {
            let mut lead = split_cells(&group.split);
            lead.push(Cell::from(variable(&cx.data, outcome)));
            let source_subject = w("Subjek", "Subjects");
            let source_within = w("Waktu", "Time");
            let source_resid = w("Residu", "Residual");
            let (cells, reason): (Vec<(Words, Option<Part>)>, Words) =
                if group.weighted() {
                    (vec![], reason_weighted())
                } else if let (Some(within), Some(subject)) = (&within_name, &subject_name) {
                    match matrix(group, outcome, within, subject, between_name.as_deref()) {
                        Ok(blocks) => {
                            if mixed {
                                let mats: Vec<Vec<Vec<f64>>> =
                                    blocks.into_iter().map(|(_, b)| b).collect();
                                let (ss_b, ss_sb, ss_a, ss_ab, ss_resid) = mixed_parts(&mats);
                                let g = mats.len() as f64;
                                let n = mats[0].len() as f64;
                                let t = mats[0][0].len() as f64;
                                let between_label = between_name
                                    .as_deref()
                                    .map(|name| variable(&cx.data, name))
                                    .unwrap_or_else(|| w("Kelompok", "Group"));
                                let cells = vec![
                                    (
                                        between_label,
                                        Some((
                                            ss_b,
                                            g - 1.0,
                                            Some(f_test(ss_b, g - 1.0, ss_sb, g * (n - 1.0))),
                                        )),
                                    ),
                                    (
                                        w("Subjek dalam kelompok", "Subjects within groups"),
                                        Some((ss_sb, g * (n - 1.0), None)),
                                    ),
                                    (
                                        source_within.clone(),
                                        Some((
                                            ss_a,
                                            t - 1.0,
                                            Some(f_test(
                                                ss_a,
                                                t - 1.0,
                                                ss_resid,
                                                g * (n - 1.0) * (t - 1.0),
                                            )),
                                        )),
                                    ),
                                    (
                                        w("Waktu × Kelompok", "Time × Group"),
                                        Some((
                                            ss_ab,
                                            (g - 1.0) * (t - 1.0),
                                            Some(f_test(
                                                ss_ab,
                                                (g - 1.0) * (t - 1.0),
                                                ss_resid,
                                                g * (n - 1.0) * (t - 1.0),
                                            )),
                                        )),
                                    ),
                                    (
                                        source_resid.clone(),
                                        Some((ss_resid, g * (n - 1.0) * (t - 1.0), None)),
                                    ),
                                ];
                                (cells, no_error())
                            } else {
                                let y = &blocks[0].1;
                                let (ss_subject, ss_time, ss_resid) = rm_parts(y);
                                let n = y.len() as f64;
                                let t = y[0].len() as f64;
                                let cells = vec![
                                    (source_subject.clone(), Some((ss_subject, n - 1.0, None))),
                                    (
                                        source_within.clone(),
                                        Some((
                                            ss_time,
                                            t - 1.0,
                                            Some(f_test(
                                                ss_time,
                                                t - 1.0,
                                                ss_resid,
                                                (n - 1.0) * (t - 1.0),
                                            )),
                                        )),
                                    ),
                                    (
                                        source_resid.clone(),
                                        Some((ss_resid, (n - 1.0) * (t - 1.0), None)),
                                    ),
                                ];
                                (cells, no_error())
                            }
                        }
                        Err(reason) => (vec![], reason),
                    }
                } else {
                    (vec![], reason_unbalanced())
                };
            let decimals = cells
                .iter()
                .map(|(_, part)| part.map_or(0.0, |(ss, _, _)| ss))
                .fold(0.0_f64, f64::max);
            rows.push(Row {
                lead,
                decimals,
                cells,
                reason,
            });
        }
    }
    let decimals = decimals_for(rows.iter().map(|row| row.decimals)).max(2);
    let mut lead_columns = split_columns(&cx.data);
    lead_columns.push(Column::text("variable", w("Variabel", "Variable")));
    let mut tests = table("anova", w("Tabel ANOVA", "ANOVA table"), &lead_columns)
        .column(Column::text("source", w("Sumber", "Source")));
    tests = variance_columns(tests, decimals);
    tests.note(w(
        "Hanya subjek lengkap pada semua waktu yang dipakai; tabel ini tidak mengoreksi pelanggaran sferisitas.",
        "Only subjects complete at every time are used; this table does not correct for violated sphericity.",
    ));
    for row in rows {
        if row.cells.is_empty() {
            let sources: &[Words] = if mixed {
                &[
                    w("Kelompok", "Group"),
                    w("Subjek dalam kelompok", "Subjects within groups"),
                    w("Waktu", "Time"),
                    w("Waktu × Kelompok", "Time × Group"),
                    w("Residu", "Residual"),
                ]
            } else {
                &[
                    w("Subjek", "Subjects"),
                    w("Waktu", "Time"),
                    w("Residu", "Residual"),
                ]
            };
            for source in sources {
                let mut line = row.lead.clone();
                line.push(Cell::from(source.clone()));
                let why = row.reason.clone();
                line.extend(vec![Cell::Undefined(why); 5]);
                tests.row(line);
            }
            continue;
        }
        for (source, part) in row.cells {
            let mut line = row.lead.clone();
            line.push(Cell::from(source));
            match part {
                Some((ss, df, test)) => {
                    let test_ref = test.as_ref().map(|t| (t, &row.reason));
                    line.extend(variance_cells(ss, df, test_ref));
                }
                None => line.extend(vec![Cell::Undefined(row.reason.clone()); 5]),
            }
            tests.row(line);
        }
    }
    result.push(tests.build());
    Ok(result)
}
