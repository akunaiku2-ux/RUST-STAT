//! `general.discriminant`: linear discriminant analysis. Specification:
//! `docs/literature/discriminant.md`.

mod coefficients;

pub use coefficients::{Lda, Priors, Qda, lda, qda};

use stat_contract::{
    EngineError, ErrorCode, Issue, MethodDescriptor, MethodRequest, MethodResult, Profile,
    Reference, Slot, Table, ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_report::{Cell, Column, Words};

use crate::crosstabs::{Categories, check_categories};
use crate::descriptives::table;
use crate::frame::{
    check_numeric, groups, numeric_slot, result_of, split_cells, split_columns, variable, w,
};

const VARIABLES: &str = "variables";
const GROUPING: &str = "grouping";
const PRIORS: &str = "priors";

const PROFILES: [Profile; 3] = [Profile::Neutral, Profile::Spss, Profile::Stata];

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(LdaMethod);
    registry.register(QdaMethod);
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

fn fisher_1936() -> Reference {
    reference(
        "fisher_1936",
        "Fisher, R. A. (1936). The use of multiple measurements in taxonomic problems. \
         Annals of Eugenics, 7, 179-188.",
        "10.1111/j.1469-1809.1936.tb02137.x",
        "Dasar diskriminan linear dengan variansi dalam-kelompok yang sama.",
        "The linear discriminant with equal within-group covariance.",
    )
}

fn friedman_1989() -> Reference {
    reference(
        "friedman_1989",
        "Friedman, J. H. (1989). Regularized discriminant analysis. Journal of the \
         American Statistical Association, 84, 165-175.",
        "10.1080/01621459.1989.10478752",
        "Batas kuadratik dari kovariansi khusus kelompok dan penyusutannya.",
        "Quadratic boundaries from group-specific covariances and their shrinkage.",
    )
}

fn reason_weighted() -> Words {
    w(
        "kasus berbobot tidak didukung oleh metode ini",
        "weighted cases are not supported by this method",
    )
}

fn reason_no_cases() -> Words {
    w("tidak ada kasus lengkap", "there are no complete cases")
}

fn reason_df() -> Words {
    w(
        "derajat bebas dalam-kelompok tidak tersedia",
        "no within-group degrees of freedom are available",
    )
}

fn reason_singular() -> Words {
    w(
        "matriks kovariansi dalam-kelompok gabungan merupakan matriks singular",
        "the pooled within-group covariance matrix is singular",
    )
}

fn reason_groups() -> Words {
    w(
        "diperlukan sedikitnya dua kelompok dengan kasus",
        "at least two groups with cases are needed",
    )
}

/// The requested variables grouped by the grouping variable, on complete
/// cases, for one split group.
struct CaseGroup {
    lead: Vec<Cell>,
    labels: Vec<Words>,
    names: Vec<String>,
    group_labels: Vec<Words>,
    /// Global category codes present among the complete cases, ascending.
    present: Vec<usize>,
    /// Local group index (into `present`) of each complete case.
    codes: Vec<usize>,
    rows: Vec<Vec<f64>>,
    case_numbers: Vec<usize>,
    n_total: usize,
    reason: Option<Words>,
    fit: Option<Lda>,
}

impl CaseGroup {
    /// How many discriminants the tables carry when no fit is available.
    fn discriminant_count(&self) -> usize {
        if self.present.len() < 2 {
            0
        } else {
            (self.present.len() - 1).min(self.names.len())
        }
    }

    fn count(&self) -> usize {
        self.rows.len()
    }

    /// The undefined reason carried by a blocked cell.
    fn blocked_reason(&self) -> Words {
        self.reason.clone().unwrap_or_else(reason_singular)
    }
}

fn priors_option(request: &MethodRequest) -> Priors {
    match request.option_str(PRIORS) {
        Some("equal") => Priors::Equal,
        _ => Priors::Proportional,
    }
}

/// Global category codes that occur in `codes`, ascending.
fn present_codes(codes: &[usize], n_groups: usize) -> Vec<usize> {
    let mut seen = vec![false; n_groups];
    for &code in codes {
        if code < n_groups {
            seen[code] = true;
        }
    }
    seen.iter()
        .enumerate()
        .filter(|pair| *pair.1)
        .map(|pair| pair.0)
        .collect()
}

fn build_groups(
    cx: &RunCx<'_>,
    result: &mut MethodResult,
    request: &MethodRequest,
) -> Result<Vec<CaseGroup>, EngineError> {
    let client_groups = groups(cx, result);
    let names = request.role(VARIABLES).to_vec();
    let grouping_name = request.role(GROUPING).first().cloned().ok_or_else(|| {
        EngineError::new(
            ErrorCode::InvalidRequest,
            "diperlukan variabel pengelompokan",
            "a grouping variable is needed",
        )
    })?;
    let categories = Categories::new(&cx.data, &grouping_name)?;
    let prior_setting = priors_option(request);
    let mut found = Vec::new();
    for (index, group) in client_groups.iter().enumerate() {
        cx.progress((70 * index / client_groups.len()) as u8, "groups");
        cx.check_cancelled()?;
        let group_codes = categories.codes(group, &grouping_name)?;
        let complete = group.complete(&names)?;
        let kept: Vec<usize> = (0..complete.len())
            .filter(|&row| complete[row] && group_codes[row].is_some() && group.weight(row) != 0.0)
            .collect();
        let kept_mask: Vec<bool> = {
            let mut mask = vec![false; complete.len()];
            for &row in &kept {
                mask[row] = true;
            }
            mask
        };
        let labels: Vec<Words> = names.iter().map(|name| variable(&cx.data, name)).collect();
        let mut columns: Vec<Vec<f64>> = Vec::new();
        let mut case_numbers = Vec::new();
        let mut weighted = false;
        for (position, name) in names.iter().enumerate() {
            let values = group.values(name, |_| true, |row| kept_mask[row])?;
            if position == 0 {
                case_numbers = values.cases;
            }
            if let Some(weights) = &values.weights
                && weights.iter().any(|&weight| weight != 1.0)
            {
                weighted = true;
            }
            columns.push(values.values);
        }
        let rows: Vec<Vec<f64>> = (0..kept.len())
            .map(|i| columns.iter().map(|column| column[i]).collect())
            .collect();
        let global: Vec<usize> = kept.iter().map(|&row| group_codes[row].unwrap()).collect();
        let present = present_codes(&global, categories.names.len());
        let codes: Vec<usize> = global
            .iter()
            .map(|&code| present.iter().position(|&p| p == code).unwrap())
            .collect();
        let mut reason = if weighted {
            Some(reason_weighted())
        } else if rows.is_empty() {
            Some(reason_no_cases())
        } else if present.len() < 2 {
            Some(reason_groups())
        } else if rows.len() <= present.len() {
            Some(reason_df())
        } else {
            None
        };
        let fit = if reason.is_none() {
            match lda(&rows, &codes, prior_setting) {
                Some(fit) => Some(fit),
                None => {
                    reason = Some(reason_singular());
                    None
                }
            }
        } else {
            None
        };
        found.push(CaseGroup {
            lead: split_cells(&group.split),
            labels,
            names: names.clone(),
            group_labels: categories.names.clone(),
            present,
            codes,
            rows,
            case_numbers,
            n_total: complete.len(),
            reason,
            fit,
        });
    }
    Ok(found)
}

fn scale_lead(cx: &RunCx<'_>) -> Vec<Column> {
    split_columns(&cx.data)
}

fn row_of(data: &CaseGroup, cells: Vec<Cell>) -> Vec<Cell> {
    let mut row = data.lead.clone();
    row.extend(cells);
    row
}

/// A cell holding the number unless the analysis is blocked.
fn cell(value: f64, blocked: &Option<Words>) -> Cell {
    match blocked {
        Some(reason) => Cell::Undefined(reason.clone()),
        None => Cell::Number(value),
    }
}

fn cases_table(cx: &RunCx<'_>, groups_data: &[CaseGroup]) -> Table {
    let mut cases = table("cases", w("Kasus", "Cases"), &scale_lead(cx))
        .column(Column::int("n", w("N", "N")))
        .column(Column::int("missing", w("Hilang", "Missing")));
    for data in groups_data {
        cases.row(row_of(
            data,
            vec![
                Cell::Number(data.count() as f64),
                Cell::Number((data.n_total - data.count()) as f64),
            ],
        ));
    }
    cases.build()
}

fn means_table(cx: &RunCx<'_>, groups_data: &[CaseGroup]) -> Table {
    let mut means = table(
        "means",
        w("Rata-rata kelompok", "Group means"),
        &scale_lead(cx),
    )
    .column(Column::text("group", w("Kelompok", "Group")))
    .column(Column::int("n", w("N", "N")))
    .column(Column::num("prior", w("Prior", "Prior"), 4));
    if let Some(first) = groups_data.first() {
        for (name, label) in first.names.iter().zip(&first.labels) {
            means = means.column(Column::num(name, label.clone(), 4));
        }
    }
    for data in groups_data {
        for (local, &global) in data.present.iter().enumerate() {
            let blocked = &data.reason;
            let mut cells = vec![
                Cell::Words(data.group_labels[global].clone()),
                Cell::Number(data.codes.iter().filter(|&&code| code == local).count() as f64),
                cell(
                    data.fit.as_ref().map_or(0.0, |fit| fit.priors[local]),
                    blocked,
                ),
            ];
            if let Some(fit) = &data.fit {
                for &value in &fit.means[local] {
                    cells.push(Cell::Number(value));
                }
            } else {
                let reason = data.blocked_reason();
                for _ in &data.names {
                    cells.push(Cell::Undefined(reason.clone()));
                }
            }
            means.row(row_of(data, cells));
        }
    }
    means.build()
}

fn root_row(data: &CaseGroup, j: usize, cells: Vec<Cell>) -> Vec<Cell> {
    let mut row = data.lead.clone();
    row.push(Cell::Words(Words::same(&format!("LD{}", j + 1))));
    row.extend(cells);
    row
}

fn roots_table(cx: &RunCx<'_>, groups_data: &[CaseGroup]) -> Table {
    let mut roots = table(
        "roots",
        w("Akar kanonis", "Canonical roots"),
        &scale_lead(cx),
    )
    .column(Column::text(
        "discriminant",
        w("Diskriminan", "Discriminant"),
    ))
    .column(Column::num("eigenvalue", w("Nilai eigen", "Eigenvalue"), 4))
    .column(Column::num("proportion", w("Proporsi", "Proportion"), 4))
    .column(Column::num("cumulative", w("Kumulatif", "Cumulative"), 4));
    for data in groups_data {
        let total: f64 = data
            .fit
            .as_ref()
            .map_or(0.0, |fit| fit.eigenvalues.iter().map(|&v| v.max(0.0)).sum());
        let mut cumulative = 0.0;
        if let Some(fit) = &data.fit {
            for (j, &eigenvalue) in fit.eigenvalues.iter().enumerate() {
                let value = eigenvalue.max(0.0);
                let proportion = if total > 0.0 { value / total } else { 0.0 };
                cumulative += proportion;
                roots.row(root_row(
                    data,
                    j,
                    vec![
                        Cell::Number(value),
                        Cell::Number(proportion),
                        Cell::Number(cumulative),
                    ],
                ));
            }
        } else {
            let reason = data.blocked_reason();
            for j in 0..data.discriminant_count() {
                roots.row(root_row(
                    data,
                    j,
                    vec![
                        Cell::Undefined(reason.clone()),
                        Cell::Undefined(reason.clone()),
                        Cell::Undefined(reason.clone()),
                    ],
                ));
            }
        }
    }
    roots.build()
}

fn coefficients_table(cx: &RunCx<'_>, groups_data: &[CaseGroup]) -> Table {
    let mut coefs = table(
        "coefficients",
        w("Koefisien diskriminan", "Discriminant coefficients"),
        &scale_lead(cx),
    )
    .column(Column::text("variable", w("Variabel", "Variable")));
    let count = groups_data
        .iter()
        .map(|data| {
            data.fit
                .as_ref()
                .map_or_else(|| data.discriminant_count(), |fit| fit.axes.len())
        })
        .max()
        .unwrap_or(0);
    for j in 0..count {
        coefs = coefs.column(Column::num(
            &format!("discriminant_{}", j + 1),
            Words::same(&format!("LD{}", j + 1)),
            4,
        ));
    }
    for data in groups_data {
        for (k, label) in data.labels.iter().enumerate() {
            let mut cells = vec![Cell::Words(label.clone())];
            if let Some(fit) = &data.fit {
                for axis in &fit.axes {
                    cells.push(cell(axis[k], &data.reason));
                }
            }
            while cells.len() < count + 1 {
                cells.push(Cell::Undefined(data.blocked_reason()));
            }
            coefs.row(row_of(data, cells));
        }
    }
    coefs.build()
}

fn confusion_table(cx: &RunCx<'_>, groups_data: &[CaseGroup]) -> Table {
    let mut confusion = table(
        "confusion",
        w("Matriks klasifikasi", "Classification matrix"),
        &scale_lead(cx),
    )
    .column(Column::text("group", w("Kelompok", "Group")));
    let width = groups_data
        .iter()
        .map(|data| data.present.len())
        .max()
        .unwrap_or(0);
    for j in 0..width {
        confusion = confusion.column(Column::int(
            &format!("group_{}", j + 1),
            Words::same(&format!("G{}", j + 1)),
        ));
    }
    for data in groups_data {
        for (local, &global) in data.present.iter().enumerate() {
            let mut cells = vec![Cell::Words(data.group_labels[global].clone())];
            for predicted in 0..data.present.len() {
                let count = data.fit.as_ref().map_or(0.0, |fit| {
                    fit.predicted
                        .iter()
                        .zip(&data.codes)
                        .filter(|pair| *pair.0 == predicted && *pair.1 == local)
                        .count() as f64
                });
                cells.push(cell(count, &data.reason));
            }
            while cells.len() < width + 1 {
                cells.push(Cell::Blank);
            }
            confusion.row(row_of(data, cells));
        }
    }
    confusion.build()
}

fn summary_table(cx: &RunCx<'_>, groups_data: &[CaseGroup]) -> Table {
    let mut summary = table("summary", w("Ringkasan", "Summary"), &scale_lead(cx))
        .column(Column::int("correct", w("Benar", "Correct")))
        .column(Column::int("n", w("N", "N")))
        .column(Column::num("accuracy", w("Akurasi", "Accuracy"), 4));
    for data in groups_data {
        let correct = data.fit.as_ref().map_or(0.0, |fit| {
            fit.predicted
                .iter()
                .zip(&data.codes)
                .filter(|pair| *pair.0 == *pair.1)
                .count() as f64
        });
        let n = data.count() as f64;
        let accuracy = if n > 0.0 { correct / n } else { 0.0 };
        summary.row(row_of(
            data,
            vec![
                cell(correct, &data.reason),
                Cell::Number(n),
                cell(accuracy, &data.reason),
            ],
        ));
    }
    summary.build()
}

fn assignments_table(cx: &RunCx<'_>, groups_data: &[CaseGroup]) -> Table {
    let mut assignments = table(
        "assignments",
        w("Penugasan kasus", "Case assignments"),
        &scale_lead(cx),
    )
    .column(Column::int("case", w("Kasus", "Case")))
    .column(Column::text("actual", w("Aktual", "Actual")))
    .column(Column::text("predicted", w("Prediksi", "Predicted")));
    for data in groups_data {
        for (i, &code) in data.codes.iter().enumerate() {
            let actual = data.group_labels[data.present[code]].clone();
            let predicted = match &data.fit {
                Some(fit) => Cell::Words(data.group_labels[data.present[fit.predicted[i]]].clone()),
                None => Cell::Undefined(data.blocked_reason()),
            };
            assignments.row(row_of(
                data,
                vec![
                    Cell::Number(data.case_numbers[i] as f64),
                    Cell::Words(actual),
                    predicted,
                ],
            ));
        }
    }
    assignments.build()
}

fn validate_variables(cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
    let mut report = check_numeric(cx, request.role(VARIABLES), VARIABLES);
    let names = request.role(VARIABLES);
    if names.is_empty() {
        report.push(
            Issue::error(
                ErrorCode::InvalidRequest,
                "diperlukan sedikitnya satu variabel prediktor",
                "at least one predictor variable is needed",
            )
            .with_slot(VARIABLES),
        );
    }
    for (position, name) in names.iter().enumerate() {
        if names[..position].contains(name) {
            report.push(
                Issue::error(
                    ErrorCode::InvalidRequest,
                    format!("Variabel \"{name}\" muncul lebih dari satu kali."),
                    format!("Variable \"{name}\" appears more than once."),
                )
                .with_slot(VARIABLES)
                .with_column(name),
            );
        }
    }
    let grouping = request.role(GROUPING);
    match grouping.len() {
        0 => {
            report.push(
                Issue::error(
                    ErrorCode::InvalidRequest,
                    "diperlukan satu variabel pengelompokan",
                    "one grouping variable is needed",
                )
                .with_slot(GROUPING),
            );
        }
        1 => {
            check_categories(&cx.data, GROUPING, &grouping[0], usize::MAX, &mut report);
            if names.contains(&grouping[0]) {
                report.push(
                    Issue::error(
                        ErrorCode::InvalidRequest,
                        format!(
                            "Variabel \"{}\" adalah variabel pengelompokan sekaligus prediktor.",
                            grouping[0]
                        ),
                        format!(
                            "Variable \"{}\" is both the grouping variable and a predictor.",
                            grouping[0]
                        ),
                    )
                    .with_slot(GROUPING)
                    .with_column(&grouping[0]),
                );
            }
        }
        _ => {
            report.push(
                Issue::error(
                    ErrorCode::InvalidRequest,
                    "diperlukan satu variabel pengelompokan",
                    "only one grouping variable is allowed",
                )
                .with_slot(GROUPING),
            );
        }
    }
    if let Some(value) = request.option_str(PRIORS)
        && value != "proportional"
        && value != "equal"
    {
        report.push(
            Issue::error(
                ErrorCode::InvalidRequest,
                format!("Pilihan prior \"{value}\" tidak dikenal."),
                format!("Unknown prior option \"{value}\"."),
            )
            .with_slot(PRIORS),
        );
    }
    report
}

struct LdaMethod;

impl Method for LdaMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.discriminant.lda",
            "Diskriminan linear",
            "Linear discriminant analysis",
        )
        .with_description(
            "Diskriminan linear Fisher pada kasus lengkap: rata-rata kelompok, \
             akar kanonis, koefisien diskriminan, dan klasifikasi ulang kasus \
             pelatihan berdasarkan jarak Mahalanobis dengan prior kelompok.",
            "Fisher's linear discriminant on complete cases: group means, canonical \
             roots, discriminant coefficients, and resubstitution classification by \
             Mahalanobis distance with group priors.",
        )
        .with_profiles(&PROFILES)
        .with_slot(numeric_slot(VARIABLES, "Variabel", "Variables"))
        .with_slot(Slot::new(GROUPING, "Pengelompokan", "Grouping").with_count(1, Some(1)))
        .with_option(stat_contract::OptionSpec::choice(
            PRIORS,
            "Prior kelompok",
            "Group priors",
            &["proportional", "equal"],
            "proportional",
        ))
        .with_verification(
            VerificationLevel::Published,
            &[
                "MASS lda(Species ~ ., iris) as printed: group means, scaling \
                 coefficients, and proportions of trace 0.9912 and 0.0088; group means recomputed with numpy 2.4.6 (P-102); see \
                 docs/literature/discriminant.md",
            ],
        )
        .with_reference(fisher_1936())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_variables(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let mut result = result_of(self.descriptor());
        let groups_data = build_groups(cx, &mut result, request)?;
        result.push(cases_table(cx, &groups_data));
        result.push(means_table(cx, &groups_data));
        result.push(roots_table(cx, &groups_data));
        result.push(coefficients_table(cx, &groups_data));
        result.push(confusion_table(cx, &groups_data));
        result.push(summary_table(cx, &groups_data));
        result.push(assignments_table(cx, &groups_data));
        Ok(result)
    }
}

fn reason_group_size() -> Words {
    w(
        "setiap kelompok memerlukan sedikitnya dua kasus",
        "each group needs at least two cases",
    )
}

fn reason_singular_group() -> Words {
    w(
        "matriks kovariansi sebuah kelompok merupakan matriks singular",
        "a group's covariance matrix is singular",
    )
}

/// The requested variables grouped by the grouping variable, on complete
/// cases, for one split group, with a quadratic discriminant fit.
struct QdaCaseGroup {
    lead: Vec<Cell>,
    labels: Vec<Words>,
    names: Vec<String>,
    group_labels: Vec<Words>,
    present: Vec<usize>,
    codes: Vec<usize>,
    case_numbers: Vec<usize>,
    n_total: usize,
    reason: Option<Words>,
    fit: Option<Qda>,
}

impl QdaCaseGroup {
    fn count(&self) -> usize {
        self.codes.len()
    }

    fn blocked_reason(&self) -> Words {
        self.reason.clone().unwrap_or_else(reason_singular_group)
    }
}

fn build_qda_groups(
    cx: &RunCx<'_>,
    result: &mut MethodResult,
    request: &MethodRequest,
) -> Result<Vec<QdaCaseGroup>, EngineError> {
    let client_groups = groups(cx, result);
    let names = request.role(VARIABLES).to_vec();
    let grouping_name = request.role(GROUPING).first().cloned().ok_or_else(|| {
        EngineError::new(
            ErrorCode::InvalidRequest,
            "diperlukan variabel pengelompokan",
            "a grouping variable is needed",
        )
    })?;
    let categories = Categories::new(&cx.data, &grouping_name)?;
    let prior_setting = priors_option(request);
    let mut found = Vec::new();
    for (index, group) in client_groups.iter().enumerate() {
        cx.progress((70 * index / client_groups.len()) as u8, "groups");
        cx.check_cancelled()?;
        let group_codes = categories.codes(group, &grouping_name)?;
        let complete = group.complete(&names)?;
        let kept: Vec<usize> = (0..complete.len())
            .filter(|&row| complete[row] && group_codes[row].is_some() && group.weight(row) != 0.0)
            .collect();
        let kept_mask: Vec<bool> = {
            let mut mask = vec![false; complete.len()];
            for &row in &kept {
                mask[row] = true;
            }
            mask
        };
        let labels: Vec<Words> = names.iter().map(|name| variable(&cx.data, name)).collect();
        let mut columns: Vec<Vec<f64>> = Vec::new();
        let mut case_numbers = Vec::new();
        let mut weighted = false;
        for (position, name) in names.iter().enumerate() {
            let values = group.values(name, |_| true, |row| kept_mask[row])?;
            if position == 0 {
                case_numbers = values.cases;
            }
            if let Some(weights) = &values.weights
                && weights.iter().any(|&weight| weight != 1.0)
            {
                weighted = true;
            }
            columns.push(values.values);
        }
        let rows: Vec<Vec<f64>> = (0..kept.len())
            .map(|i| columns.iter().map(|column| column[i]).collect())
            .collect();
        let global: Vec<usize> = kept.iter().map(|&row| group_codes[row].unwrap()).collect();
        let present = present_codes(&global, categories.names.len());
        let codes: Vec<usize> = global
            .iter()
            .map(|&code| present.iter().position(|&p| p == code).unwrap())
            .collect();
        let thin_group = (0..present.len())
            .any(|g| codes.iter().filter(|&&code| code == g).count() < 2);
        let mut reason = if weighted {
            Some(reason_weighted())
        } else if rows.is_empty() {
            Some(reason_no_cases())
        } else if present.len() < 2 {
            Some(reason_groups())
        } else if thin_group {
            Some(reason_group_size())
        } else {
            None
        };
        let fit = if reason.is_none() {
            match qda(&rows, &codes, prior_setting) {
                Some(fit) => Some(fit),
                None => {
                    reason = Some(reason_singular_group());
                    None
                }
            }
        } else {
            None
        };
        found.push(QdaCaseGroup {
            lead: split_cells(&group.split),
            labels,
            names: names.clone(),
            group_labels: categories.names.clone(),
            present,
            codes,
            case_numbers,
            n_total: complete.len(),
            reason,
            fit,
        });
    }
    Ok(found)
}

fn qda_row_of(data: &QdaCaseGroup, cells: Vec<Cell>) -> Vec<Cell> {
    let mut row = data.lead.clone();
    row.extend(cells);
    row
}

fn qda_cases_table(cx: &RunCx<'_>, groups_data: &[QdaCaseGroup]) -> Table {
    let mut cases = table("cases", w("Kasus", "Cases"), &scale_lead(cx))
        .column(Column::int("n", w("N", "N")))
        .column(Column::int("missing", w("Hilang", "Missing")));
    for data in groups_data {
        cases.row(qda_row_of(
            data,
            vec![
                Cell::Number(data.count() as f64),
                Cell::Number((data.n_total - data.count()) as f64),
            ],
        ));
    }
    cases.build()
}

fn qda_means_table(cx: &RunCx<'_>, groups_data: &[QdaCaseGroup]) -> Table {
    let mut means = table(
        "means",
        w("Rata-rata kelompok", "Group means"),
        &scale_lead(cx),
    )
    .column(Column::text("group", w("Kelompok", "Group")))
    .column(Column::int("n", w("N", "N")))
    .column(Column::num("prior", w("Prior", "Prior"), 4));
    if let Some(first) = groups_data.first() {
        for (name, label) in first.names.iter().zip(&first.labels) {
            means = means.column(Column::num(name, label.clone(), 4));
        }
    }
    for data in groups_data {
        for (local, &global) in data.present.iter().enumerate() {
            let blocked = &data.reason;
            let mut cells = vec![
                Cell::Words(data.group_labels[global].clone()),
                Cell::Number(data.codes.iter().filter(|&&code| code == local).count() as f64),
                cell(
                    data.fit.as_ref().map_or(0.0, |fit| fit.priors[local]),
                    blocked,
                ),
            ];
            if let Some(fit) = &data.fit {
                for &value in &fit.means[local] {
                    cells.push(Cell::Number(value));
                }
            } else {
                let reason = data.blocked_reason();
                for _ in &data.names {
                    cells.push(Cell::Undefined(reason.clone()));
                }
            }
            means.row(qda_row_of(data, cells));
        }
    }
    means.build()
}

fn qda_covariances_table(cx: &RunCx<'_>, groups_data: &[QdaCaseGroup]) -> Table {
    let mut covariances = table(
        "covariances",
        w("Kovariansi kelompok", "Group covariances"),
        &scale_lead(cx),
    )
    .column(Column::text("group", w("Kelompok", "Group")))
    .column(Column::text("row", w("Baris", "Row")))
    .column(Column::text("column", w("Kolom", "Column")))
    .column(Column::num("covariance", w("Kovariansi", "Covariance"), 4));
    for data in groups_data {
        for (local, &global) in data.present.iter().enumerate() {
            for (i, row_label) in data.labels.iter().enumerate() {
                for (j, column_label) in data.labels.iter().enumerate() {
                    let value = data
                        .fit
                        .as_ref()
                        .map_or(f64::NAN, |fit| fit.covariances[local][i][j]);
                    covariances.row(qda_row_of(
                        data,
                        vec![
                            Cell::Words(data.group_labels[global].clone()),
                            Cell::Words(row_label.clone()),
                            Cell::Words(column_label.clone()),
                            cell(value, &data.reason),
                        ],
                    ));
                }
            }
        }
    }
    covariances.build()
}

fn qda_confusion_table(cx: &RunCx<'_>, groups_data: &[QdaCaseGroup]) -> Table {
    let mut confusion = table(
        "confusion",
        w("Matriks klasifikasi", "Classification matrix"),
        &scale_lead(cx),
    )
    .column(Column::text("group", w("Kelompok", "Group")));
    let width = groups_data
        .iter()
        .map(|data| data.present.len())
        .max()
        .unwrap_or(0);
    for j in 0..width {
        confusion = confusion.column(Column::int(
            &format!("group_{}", j + 1),
            Words::same(&format!("G{}", j + 1)),
        ));
    }
    for data in groups_data {
        for (local, &global) in data.present.iter().enumerate() {
            let mut cells = vec![Cell::Words(data.group_labels[global].clone())];
            for predicted in 0..data.present.len() {
                let count = data.fit.as_ref().map_or(0.0, |fit| {
                    fit.predicted
                        .iter()
                        .zip(&data.codes)
                        .filter(|pair| *pair.0 == predicted && *pair.1 == local)
                        .count() as f64
                });
                cells.push(cell(count, &data.reason));
            }
            while cells.len() < width + 1 {
                cells.push(Cell::Blank);
            }
            confusion.row(qda_row_of(data, cells));
        }
    }
    confusion.build()
}

fn qda_summary_table(cx: &RunCx<'_>, groups_data: &[QdaCaseGroup]) -> Table {
    let mut summary = table("summary", w("Ringkasan", "Summary"), &scale_lead(cx))
        .column(Column::int("correct", w("Benar", "Correct")))
        .column(Column::int("n", w("N", "N")))
        .column(Column::num("accuracy", w("Akurasi", "Accuracy"), 4));
    for data in groups_data {
        let correct = data.fit.as_ref().map_or(0.0, |fit| {
            fit.predicted
                .iter()
                .zip(&data.codes)
                .filter(|pair| *pair.0 == *pair.1)
                .count() as f64
        });
        let n = data.count() as f64;
        let accuracy = if n > 0.0 { correct / n } else { 0.0 };
        summary.row(qda_row_of(
            data,
            vec![
                cell(correct, &data.reason),
                Cell::Number(n),
                cell(accuracy, &data.reason),
            ],
        ));
    }
    summary.build()
}

fn qda_assignments_table(cx: &RunCx<'_>, groups_data: &[QdaCaseGroup]) -> Table {
    let mut assignments = table(
        "assignments",
        w("Penugasan kasus", "Case assignments"),
        &scale_lead(cx),
    )
    .column(Column::int("case", w("Kasus", "Case")))
    .column(Column::text("actual", w("Aktual", "Actual")))
    .column(Column::text("predicted", w("Prediksi", "Predicted")));
    for data in groups_data {
        for (i, &code) in data.codes.iter().enumerate() {
            let actual = data.group_labels[data.present[code]].clone();
            let predicted = match &data.fit {
                Some(fit) => Cell::Words(data.group_labels[data.present[fit.predicted[i]]].clone()),
                None => Cell::Undefined(data.blocked_reason()),
            };
            assignments.row(qda_row_of(
                data,
                vec![
                    Cell::Number(data.case_numbers[i] as f64),
                    Cell::Words(actual),
                    predicted,
                ],
            ));
        }
    }
    assignments.build()
}

struct QdaMethod;

impl Method for QdaMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.discriminant.qda",
            "Diskriminan kuadratik",
            "Quadratic discriminant analysis",
        )
        .with_description(
            "Diskriminan kuadratik pada kasus lengkap: rata-rata kelompok, \
             kovariansi khusus kelompok, dan klasifikasi ulang kasus \
             pelatihan berdasarkan skor Gaussian dengan prior kelompok.",
            "Quadratic discriminant analysis on complete cases: group means, \
             group-specific covariances, and resubstitution classification by \
             Gaussian scores with group priors.",
        )
        .with_profiles(&PROFILES)
        .with_slot(numeric_slot(VARIABLES, "Variabel", "Variables"))
        .with_slot(Slot::new(GROUPING, "Pengelompokan", "Grouping").with_count(1, Some(1)))
        .with_option(stat_contract::OptionSpec::choice(
            PRIORS,
            "Prior kelompok",
            "Group priors",
            &["proportional", "equal"],
            "proportional",
        ))
        .with_verification(
            VerificationLevel::Published,
            &[
                "Resubstitution on iris: 147 of 150 correct with confusion \
                 [[50,0,0],[0,48,2],[0,1,49]], matching scikit-learn \
                 QuadraticDiscriminantAnalysis on the same data; group means \
                 as printed for lda in docs/literature/discriminant.md",
            ],
        )
        .with_reference(fisher_1936())
        .with_reference(friedman_1989())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_variables(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let mut result = result_of(self.descriptor());
        let groups_data = build_qda_groups(cx, &mut result, request)?;
        result.push(qda_cases_table(cx, &groups_data));
        result.push(qda_means_table(cx, &groups_data));
        result.push(qda_covariances_table(cx, &groups_data));
        result.push(qda_confusion_table(cx, &groups_data));
        result.push(qda_summary_table(cx, &groups_data));
        result.push(qda_assignments_table(cx, &groups_data));
        Ok(result)
    }
}
