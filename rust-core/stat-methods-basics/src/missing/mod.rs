//! `general.missing.pattern_analysis`: missing-value patterns on all
//! cases. Specification: `docs/literature/missing.md`.

mod coefficients;

pub use coefficients::{PatternRow, PatternSummary, pattern_summary};

use std::collections::BTreeSet;

use stat_contract::{
    EngineError, ErrorCode, Issue, MethodDescriptor, MethodRequest, MethodResult, Profile,
    Reference, Slot, ValidationReport, VerificationLevel,
};
use stat_data::ColumnView;
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_report::{Cell, Column, Words};

use crate::descriptives::table;
use crate::frame::{groups, result_of, split_cells, unknown, variable, w};
use crate::reg::{reason_weighted, reference, scale_lead};

const VARIABLES: &str = "variables";

const PROFILES: [Profile; 3] = [Profile::Neutral, Profile::Spss, Profile::Stata];

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(PatternMethod);
}

fn rubin_1976() -> Reference {
    reference(
        "rubin_1976",
        "Rubin, D. B. (1976). Inference and missing data. Biometrika, 63, \\\n         581-592.",
        "10.1093/biomet/63.3.581",
        "Mekanisme dan pola data hilang yang diringkaskan tabel pola.",
        "Missing-data patterns and mechanisms summarised by the pattern table.",
    )
}

fn little_1988() -> Reference {
    reference(
        "little_1988",
        "Little, R. J. A. (1988). A test of missing completely at random for \\\n         multivariate data with missing values. Journal of the American \\\n         Statistical Association, 83, 1198-1202.",
        "10.1080/01621459.1988.10478722",
        "Kerangka pola multivariat yang dilaporkan tabel ini.",
        "The multivariate pattern framework the table reports.",
    )
}

/// The undefined reason when a group holds no counted case.
fn reason_no_cases() -> Words {
    w(
        "tidak ada kasus dalam kelompok ini",
        "there are no cases in this group",
    )
}

/// The requested data of one split group, ready for tabulation.
struct MissingData {
    lead: Vec<Cell>,
    /// Display name of each requested variable.
    name_words: Vec<Words>,
    /// Missing flags and counts of the group.
    summary: PatternSummary,
    weighted: bool,
}

impl MissingData {
    /// Why the percentages are undefined, when they are.
    fn percent_blocked(&self) -> Option<Words> {
        self.weighted.then(reason_weighted)
    }
}

/// Builds the groups for the pattern analysis: the missing flags of
/// every case with a positive weight.
fn build_missing(
    cx: &RunCx<'_>,
    result: &mut MethodResult,
    request: &MethodRequest,
) -> Result<Vec<MissingData>, EngineError> {
    let client_groups = groups(cx, result);
    let names = request.role(VARIABLES);
    let mut found = Vec::new();
    for (index, group) in client_groups.iter().enumerate() {
        cx.progress((50 * index / client_groups.len()) as u8, "groups");
        cx.check_cancelled()?;
        let columns: Vec<ColumnView<'_>> = names
            .iter()
            .map(|name| group.data.column(name).ok_or_else(|| unknown(name)))
            .collect::<Result<_, _>>()?;
        let mut flags = Vec::new();
        let mut weighted = false;
        for row in 0..group.data.n_rows() {
            if group.weight(row) == 0.0 {
                continue;
            }
            weighted |= group.weight(row) != 1.0;
            flags.push(
                columns
                    .iter()
                    .map(|column| column.is_missing(row))
                    .collect(),
            );
        }
        let name_words = names
            .iter()
            .map(|name| variable(&group.data, name))
            .collect();
        found.push(MissingData {
            lead: split_cells(&group.split),
            name_words,
            summary: pattern_summary(&flags),
            weighted,
        });
    }
    Ok(found)
}

fn lead_row(data: &MissingData, cells: Vec<Cell>) -> Vec<Cell> {
    let mut row = data.lead.clone();
    row.extend(cells);
    row
}

/// A percentage cell: undefined when the group is weighted or empty.
fn percent_cell(part: usize, whole: usize, blocked: Option<&Words>) -> Cell {
    if let Some(reason) = blocked {
        Cell::Undefined(reason.clone())
    } else if whole == 0 {
        Cell::Undefined(reason_no_cases())
    } else {
        Cell::Number(100.0 * part as f64 / whole as f64)
    }
}

fn run_patterns(
    cx: &mut RunCx<'_>,
    request: &MethodRequest,
    descriptor: MethodDescriptor,
) -> Result<MethodResult, EngineError> {
    let mut result = result_of(descriptor);
    let groups_data = build_missing(cx, &mut result, request)?;
    let mut summary = table("summary", w("Ringkasan", "Summary"), &scale_lead(cx))
        .column(Column::int("n", w("N", "N")))
        .column(Column::int("n_complete", w("Lengkap", "Complete")))
        .column(Column::int("n_incomplete", w("Tidak lengkap", "Incomplete")))
        .column(Column::num(
            "percent_incomplete",
            w("Persen tidak lengkap", "Percent incomplete"),
            4,
        ));
    let mut variables = table("variables", w("Variabel", "Variables"), &scale_lead(cx))
        .column(Column::text("variable", w("Variabel", "Variable")))
        .column(Column::int("n_missing", w("Hilang", "Missing")))
        .column(Column::num(
            "percent_missing",
            w("Persen hilang", "Percent missing"),
            4,
        ));
    let mut patterns = table("patterns", w("Pola", "Patterns"), &scale_lead(cx))
        .column(Column::text("pattern", w("Pola", "Pattern")))
        .column(Column::int("n_missing", w("Hilang", "Missing")))
        .column(Column::int("frequency", w("Frekuensi", "Frequency")))
        .column(Column::num("percent", w("Persen", "Percent"), 4))
        .column(Column::num(
            "cumulative_percent",
            w("Persen kumulatif", "Cumulative percent"),
            4,
        ));
    for data in &groups_data {
        cx.check_cancelled()?;
        let blocked = data.percent_blocked();
        let counts = &data.summary;
        let n_incomplete = counts.n - counts.n_complete;
        summary.row(lead_row(
            data,
            vec![
                Cell::Number(counts.n as f64),
                Cell::Number(counts.n_complete as f64),
                Cell::Number(n_incomplete as f64),
                percent_cell(n_incomplete, counts.n, blocked.as_ref()),
            ],
        ));
        for (words, &n_missing) in data.name_words.iter().zip(&counts.variables_missing) {
            variables.row(lead_row(
                data,
                vec![
                    Cell::from(words.clone()),
                    Cell::Number(n_missing as f64),
                    percent_cell(n_missing, counts.n, blocked.as_ref()),
                ],
            ));
        }
        let mut cumulative = 0usize;
        for pattern in &counts.patterns {
            cumulative += pattern.frequency;
            patterns.row(lead_row(
                data,
                vec![
                    Cell::from(Words::same(&pattern.pattern)),
                    Cell::Number(pattern.n_missing as f64),
                    Cell::Number(pattern.frequency as f64),
                    percent_cell(pattern.frequency, counts.n, blocked.as_ref()),
                    percent_cell(cumulative, counts.n, blocked.as_ref()),
                ],
            ));
        }
    }
    result.push(summary.build());
    result.push(variables.build());
    result.push(patterns.build());
    Ok(result)
}

fn validate_patterns(cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
    let mut report = ValidationReport::new();
    let names = request.role(VARIABLES);
    if names.len() < 2 {
        report.push(
            Issue::error(
                ErrorCode::InvalidRequest,
                "diperlukan sedikitnya dua variabel",
                "at least two variables are needed",
            )
            .with_slot(VARIABLES),
        );
    }
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    for name in names {
        if !seen.insert(name.as_str()) {
            report.push(
                Issue::error(
                    ErrorCode::InvalidRequest,
                    format!("Variabel \"{name}\" tercantum lebih dari sekali."),
                    format!("Variable \"{name}\" is listed more than once."),
                )
                .with_slot(VARIABLES)
                .with_column(name),
            );
            continue;
        }
        if let Some(column) = cx.data.column(name) {
            if column.n_missing() == column.len() {
                report.push(
                    Issue::warning(
                        "W_NO_VALUES",
                        format!("Variabel \"{name}\" tidak memiliki nilai."),
                        format!("Variable \"{name}\" has no values."),
                    )
                    .with_slot(VARIABLES)
                    .with_column(name),
                );
            }
        }
    }
    report
}

struct PatternMethod;

impl Method for PatternMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.missing.pattern_analysis",
            "Analisis pola nilai hilang",
            "Missing-value pattern analysis",
        )
        .with_description(
            "Hitungan nilai hilang per variabel dan pola nilai hilang \\\n             yang berbeda antarvariabel pada semua kasus: kasus lengkap, \\\n             hitungan dan persen hilang per variabel, serta frekuensi \\\n             pola dengan persen dan persen kumulatifnya.",
            "Counts of missing values per variable and of the distinct \\\n             missing-value patterns across the variables, on all cases: \\\n             complete cases, missing counts and percentages per variable, \\\n             and the pattern frequencies with their percentages and cumulative \\\n             percentages.",
        )
        .with_profiles(&PROFILES)
        .with_slot(Slot::new(VARIABLES, "Variabel", "Variables").with_count(2, None))
        .with_verification(
            VerificationLevel::Published,
            &[
                "R naniar miss_var_summary on the R airquality data (153 \\\n                 cases) as printed: Ozone 37 missing (24.2%), Solar.R 7 \\\n                 (4.58%), the other variables none; Ozone and Solar.R \\\n                 missing together in 2 cases and 44 missing cells in all; \\\n                 see docs/literature/missing.md",
            ],
        )
        .with_reference(rubin_1976())
        .with_reference(little_1988())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_patterns(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        run_patterns(cx, request, self.descriptor())
    }
}
