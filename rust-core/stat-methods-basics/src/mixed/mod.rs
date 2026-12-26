//! `general.mixed.lmm`: linear mixed model with a random intercept and an
//! optional random slope per group. Specification:
//! `docs/literature/mixed.md`.

mod coefficients;

pub use coefficients::{Lmm, lmm};

use stat_contract::{
    EngineError, ErrorCode, Issue, MethodDescriptor, MethodRequest, MethodResult, Profile,
    Reference, Slot, ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_linalg::Matrix;
use stat_report::{Cell, Column, Words};

use crate::crosstabs::{Categories, check_categories};
use crate::descriptives::table;
use crate::frame::{check_numeric, groups, numeric_slot, result_of, split_cells, variable, w};
use crate::reg::{
    INTERCEPT, PREDICTORS, RESPONSE, intercept_option_spec, opt_cell, reason_no_cases,
    reason_singular, reason_weighted, reference, response_slot, scale_lead,
};

const GROUPING: &str = "grouping";
const RANDOM_SLOPE: &str = "random_slope";
const METHOD: &str = "method";

const PROFILES: [Profile; 3] = [Profile::Neutral, Profile::Spss, Profile::Stata];

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(LmmMethod);
}

fn laird_ware_1982() -> Reference {
    reference(
        "laird_ware_1982",
        "Laird, N. M., & Ware, J. H. (1982). Random-effects models for longitudinal \
         data. Biometrics, 38, 963-974.",
        "10.2307/2529876",
        "Model pengaruh acak untuk data longitudinal; likelihood profil.",
        "Random-effects models for longitudinal data; profile likelihood.",
    )
}

fn bates_2015() -> Reference {
    reference(
        "bates_2015",
        "Bates, D., Mächler, M., Bolker, B., & Walker, S. (2015). Fitting linear \
         mixed-effects models using lme4. Journal of Statistical Software, 67(1).",
        "10.18637/jss.v067.i01",
        "Parameterisasi lme4 dan nilai tercetak pada sleepstudy.",
        "The lme4 parameterisation and printed values on sleepstudy.",
    )
}

/// The undefined reason for a correlation at a boundary fit.
fn reason_corr_boundary() -> Words {
    w(
        "korelasi tidak terdefinisi pada fit batas",
        "the correlation is undefined at a boundary fit",
    )
}

/// The requested data of one split group, ready for fitting.
struct LmmData {
    lead: Vec<Cell>,
    term_labels: Vec<Words>,
    x: Matrix,
    y: Vec<f64>,
    /// Local group index of each complete case.
    codes: Vec<usize>,
    /// Global category codes present among the complete cases, ascending.
    present: Vec<usize>,
    /// Names of every category of the grouping variable in the whole dataset.
    group_labels: Vec<Words>,
    n_total: usize,
    weighted: bool,
    slope_col: Option<usize>,
    slope_label: Option<Words>,
}

impl LmmData {
    fn used(&self) -> usize {
        self.y.len()
    }

    /// Why no fit exists before estimation: weighted cases or no cases.
    fn pre_reason(&self) -> Option<Words> {
        if self.weighted {
            Some(reason_weighted())
        } else if self.used() == 0 {
            Some(reason_no_cases())
        } else {
            None
        }
    }
}

/// Builds the groups for the linear mixed model.
fn build_mixed(
    cx: &RunCx<'_>,
    result: &mut MethodResult,
    request: &MethodRequest,
) -> Result<Vec<LmmData>, EngineError> {
    let client_groups = groups(cx, result);
    let predictor_names = request.role(PREDICTORS).to_vec();
    let response_name = request.role(RESPONSE).first().cloned().unwrap_or_default();
    let grouping_name = request.role(GROUPING).first().cloned().ok_or_else(|| {
        EngineError::new(
            ErrorCode::InvalidRequest,
            "diperlukan variabel pengelompokan",
            "a grouping variable is needed",
        )
    })?;
    let slope_name = request.role(RANDOM_SLOPE).first().cloned();
    let intercept = request.option_bool(INTERCEPT).unwrap_or(true);
    let categories = Categories::new(&cx.data, &grouping_name)?;
    let mut all_names: Vec<String> = Vec::new();
    all_names.push(response_name.clone());
    all_names.extend(predictor_names.iter().cloned());
    all_names.push(grouping_name.clone());
    if let Some(slope) = &slope_name
        && !all_names.contains(slope)
    {
        all_names.push(slope.clone());
    }
    let slope_col = slope_name.as_ref().and_then(|slope| {
        predictor_names
            .iter()
            .position(|name| name == slope)
            .map(|position| position + usize::from(intercept))
    });
    let slope_label = slope_name.as_ref().map(|name| variable(&cx.data, name));
    let mut found = Vec::new();
    for (index, group) in client_groups.iter().enumerate() {
        cx.progress((50 * index / client_groups.len()) as u8, "groups");
        cx.check_cancelled()?;
        let group_codes = categories.codes(group, &grouping_name)?;
        let complete = group.complete(&all_names)?;
        let kept: Vec<usize> = (0..complete.len())
            .filter(|&row| complete[row] && group_codes[row].is_some() && group.weight(row) != 0.0)
            .collect();
        let mask: Vec<bool> = {
            let mut mask = vec![false; complete.len()];
            for &row in &kept {
                mask[row] = true;
            }
            mask
        };
        let mut weighted = false;
        let mut columns: Vec<Vec<f64>> = Vec::new();
        for name in &predictor_names {
            let values = group.values(name, |_| true, |row| mask[row])?;
            if values
                .weights
                .as_ref()
                .is_some_and(|weights| weights.iter().any(|&weight| weight != 1.0))
            {
                weighted = true;
            }
            columns.push(values.values);
        }
        let y_values = group.values(&response_name, |_| true, |row| mask[row])?;
        if y_values
            .weights
            .as_ref()
            .is_some_and(|weights| weights.iter().any(|&weight| weight != 1.0))
        {
            weighted = true;
        }
        let mut term_labels: Vec<Words> = Vec::new();
        if intercept {
            term_labels.push(Words::same("(Intercept)"));
        }
        term_labels.extend(predictor_names.iter().map(|name| variable(&cx.data, name)));
        let total_cases = kept.len();
        let mut data: Vec<f64> =
            Vec::with_capacity(total_cases * (columns.len() + usize::from(intercept)));
        if intercept {
            data.extend((0..total_cases).map(|_| 1.0));
        }
        for column in &columns {
            data.extend(column.iter().copied());
        }
        let width = columns.len() + usize::from(intercept);
        let x = Matrix::from_columns(total_cases, width, data)
            .unwrap_or_else(|_| Matrix::zeros(total_cases, width));
        let global: Vec<usize> = kept.iter().map(|&row| group_codes[row].unwrap()).collect();
        let mut present: Vec<usize> = Vec::new();
        for &code in &global {
            if !present.contains(&code) {
                present.push(code);
            }
        }
        present.sort_unstable();
        let codes: Vec<usize> = global
            .iter()
            .map(|&code| present.iter().position(|&p| p == code).unwrap())
            .collect();
        found.push(LmmData {
            lead: split_cells(&group.split),
            term_labels,
            x,
            y: y_values.values,
            codes,
            present,
            group_labels: categories.names.clone(),
            n_total: complete.len(),
            weighted,
            slope_col,
            slope_label: slope_label.clone(),
        });
    }
    Ok(found)
}

fn lead_row(data: &LmmData, cells: Vec<Cell>) -> Vec<Cell> {
    let mut row = data.lead.clone();
    row.extend(cells);
    row
}

fn cases_table(cx: &RunCx<'_>, groups_data: &[LmmData]) -> stat_contract::Table {
    let mut cases = table("cases", w("Kasus", "Cases"), &scale_lead(cx))
        .column(Column::int("n", w("N", "N")))
        .column(Column::int("missing", w("Hilang", "Missing")));
    for data in groups_data {
        cases.row(lead_row(
            data,
            vec![
                Cell::Number(data.used() as f64),
                Cell::Number((data.n_total - data.used()) as f64),
            ],
        ));
    }
    cases.build()
}

fn validate_mixed(cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
    let mut report = ValidationReport::new();
    // Response: exactly one numeric variable.
    let response = request.role(RESPONSE);
    match response.len() {
        1 => {
            report
                .issues
                .extend(check_numeric(cx, response, RESPONSE).issues);
            if request.role(PREDICTORS).contains(&response[0]) {
                report.push(
                    Issue::error(
                        ErrorCode::InvalidRequest,
                        format!(
                            "Variabel \"{}\" adalah variabel terikat sekaligus prediktor.",
                            response[0]
                        ),
                        format!(
                            "Variable \"{}\" is both the response and a predictor.",
                            response[0]
                        ),
                    )
                    .with_slot(RESPONSE)
                    .with_column(&response[0]),
                );
            }
        }
        _ => {
            report.push(
                Issue::error(
                    ErrorCode::InvalidRequest,
                    "diperlukan satu variabel terikat",
                    "one response variable is needed",
                )
                .with_slot(RESPONSE),
            );
        }
    }
    // Predictors: at least one numeric variable, no duplicates.
    let predictors = request.role(PREDICTORS);
    report
        .issues
        .extend(check_numeric(cx, predictors, PREDICTORS).issues);
    if predictors.is_empty() {
        report.push(
            Issue::error(
                ErrorCode::InvalidRequest,
                "diperlukan sedikitnya satu prediktor",
                "at least one predictor is needed",
            )
            .with_slot(PREDICTORS),
        );
    }
    for (position, name) in predictors.iter().enumerate() {
        if predictors[..position].contains(name) {
            report.push(
                Issue::error(
                    ErrorCode::InvalidRequest,
                    format!("Variabel \"{name}\" muncul lebih dari satu kali."),
                    format!("Variable \"{name}\" appears more than once."),
                )
                .with_slot(PREDICTORS)
                .with_column(name),
            );
        }
    }
    // Grouping: exactly one categorical variable.
    let grouping = request.role(GROUPING);
    match grouping.len() {
        1 => {
            check_categories(&cx.data, GROUPING, &grouping[0], usize::MAX, &mut report);
            if predictors.contains(&grouping[0])
                || response.len() == 1 && response[0] == grouping[0]
            {
                report.push(
                    Issue::error(
                        ErrorCode::InvalidRequest,
                        format!(
                            "Variabel \"{}\" tidak boleh menjadi pengelompokan sekaligus prediktor atau terikat.",
                            grouping[0]
                        ),
                        format!(
                            "Variable \"{}\" cannot be both the grouping and a predictor or response.",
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
                    "one grouping variable is needed",
                )
                .with_slot(GROUPING),
            );
        }
    }
    // Random slope: at most one numeric predictor.
    let slope = request.role(RANDOM_SLOPE);
    if slope.len() > 1 {
        report.push(
            Issue::error(
                ErrorCode::InvalidRequest,
                "paling banyak satu kemiringan acak",
                "at most one random slope is allowed",
            )
            .with_slot(RANDOM_SLOPE),
        );
    } else if slope.len() == 1 {
        report
            .issues
            .extend(check_numeric(cx, slope, RANDOM_SLOPE).issues);
        if !predictors.contains(&slope[0]) {
            report.push(
                Issue::error(
                    ErrorCode::InvalidRequest,
                    format!(
                        "Kemiringan acak \"{}\" harus juga menjadi prediktor tetap.",
                        slope[0]
                    ),
                    format!(
                        "Random slope \"{}\" must also be a fixed predictor.",
                        slope[0]
                    ),
                )
                .with_slot(RANDOM_SLOPE)
                .with_column(&slope[0]),
            );
        }
    }
    report
}

struct LmmMethod;

impl Method for LmmMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.mixed.lmm",
            "Model campuran linear",
            "Linear mixed model",
        )
        .with_description(
            "Model campuran linear dengan intersep acak (dan kemiringan acak \
             opsional) per kelompok pada kasus lengkap: pengaruh tetap dengan \
             galat baku dan rasio t, komponen variansi, dan modus bersyarat \
             dari pengaruh acak.",
            "Linear mixed model with a random intercept (and optional random \
             slope) per group on complete cases: fixed effects with standard \
             errors and t ratios, variance components, and conditional modes \
             of the random effects.",
        )
        .with_profiles(&PROFILES)
        .with_slot(response_slot())
        .with_slot(numeric_slot(PREDICTORS, "Prediktor", "Predictors"))
        .with_slot(Slot::new(GROUPING, "Pengelompokan", "Grouping").with_count(1, Some(1)))
        .with_slot(
            numeric_slot(RANDOM_SLOPE, "Kemiringan acak", "Random slope")
                .with_count(0, Some(1))
                .optional(),
        )
        .with_option(intercept_option_spec())
        .with_option(stat_contract::OptionSpec::choice(
            METHOD,
            "Metode estimasi",
            "Estimation method",
            &["reml", "ml"],
            "reml",
        ))
        .with_verification(
            VerificationLevel::Published,
            &[
                "lme4 lmer(Reaction ~ Days + (1 + Days | Subject), sleepstudy) as \
                 printed: REML criterion 1743.628, random-effect variances 612.09 \
                 and 35.07 with correlation 0.066, residual variance 654.94, fixed \
                 effects 251.405 and 10.467 with standard errors 6.825 and 1.546; \
                 intercept-only fit REML criterion 1786.465 with variances 1378.2 \
                 and 960.5; see docs/literature/mixed.md",
            ],
        )
        .with_reference(laird_ware_1982())
        .with_reference(bates_2015())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_mixed(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let mut result = result_of(self.descriptor());
        let groups_data = build_mixed(cx, &mut result, request)?;
        result.push(cases_table(cx, &groups_data));
        let reml = request.option_str(METHOD) != Some("ml");
        let slope_requested = groups_data
            .first()
            .is_some_and(|data| data.slope_col.is_some());

        let mut coefficients = table(
            "coefficients",
            w("Koefisien", "Coefficients"),
            &scale_lead(cx),
        )
        .column(Column::text("term", w("Istilah", "Term")))
        .column(Column::num("estimate", w("Taksiran", "Estimate"), 4))
        .column(Column::num("se", w("Galat baku", "Std. error"), 4))
        .column(Column::num("t", w("t", "t"), 4));
        let mut variance_components = table(
            "variance_components",
            w("Komponen variansi", "Variance components"),
            &scale_lead(cx),
        )
        .column(Column::text("component", w("Komponen", "Component")))
        .column(Column::num("variance", w("Variansi", "Variance"), 4))
        .column(Column::num(
            "std_deviation",
            w("Simpangan baku", "Std. deviation"),
            4,
        ))
        .column(Column::num("correlation", w("Korelasi", "Correlation"), 4));
        let mut random_effects = table(
            "random_effects",
            w("Pengaruh acak", "Random effects"),
            &scale_lead(cx),
        )
        .column(Column::text("group", w("Kelompok", "Group")))
        .column(Column::num("intercept", w("Intersep", "Intercept"), 4));
        if slope_requested {
            random_effects =
                random_effects.column(Column::num("slope", w("Kemiringan", "Slope"), 4));
        }
        let mut summary = table("summary", w("Ringkasan", "Summary"), &scale_lead(cx))
            .column(Column::int("n", w("N", "N")))
            .column(Column::int("n_groups", w("Jumlah kelompok", "Groups")))
            .column(Column::num("sigma", w("Sigma", "Sigma"), 4))
            .column(Column::num("criterion", w("Kriteria", "Criterion"), 4))
            .column(Column::num(
                "loglik",
                w("Log-likelihood", "Log-likelihood"),
                4,
            ))
            .column(Column::int("iterations", w("Iterasi", "Iterations")));

        for data in &groups_data {
            cx.check_cancelled()?;
            let blocked = data.pre_reason();
            let fit: Option<Lmm> = match &blocked {
                Some(_) => None,
                None => lmm(
                    &data.x,
                    &data.y,
                    &data.codes,
                    data.present.len(),
                    data.slope_col,
                    reml,
                ),
            };
            let reason = blocked.unwrap_or_else(reason_singular);
            for (j, label) in data.term_labels.iter().enumerate() {
                let estimate = fit.as_ref().map(|f| f.beta[j]);
                let se = fit.as_ref().and_then(|f| f.se[j]);
                let t_value = match (estimate, se) {
                    (Some(b), Some(s)) if s > 0.0 => Some(b / s),
                    _ => None,
                };
                coefficients.row(lead_row(
                    data,
                    vec![
                        Cell::Words(label.clone()),
                        opt_cell(estimate, &reason),
                        opt_cell(se, &reason),
                        opt_cell(t_value, &reason),
                    ],
                ));
            }
            struct VarRow {
                label: Words,
                variance: Option<f64>,
                sd: Option<f64>,
                corr: Option<f64>,
            }
            let var_rows: Vec<VarRow> = {
                let mut rows: Vec<VarRow> = Vec::new();
                let (vi, vs, corr, resid) = match &fit {
                    Some(f) => (
                        Some(f.var_intercept),
                        f.var_slope,
                        f.corr,
                        Some(f.sigma * f.sigma),
                    ),
                    None => (None, None, None, None),
                };
                rows.push(VarRow {
                    label: Words::same("(Intercept)"),
                    variance: vi,
                    sd: vi.map(f64::sqrt),
                    corr: None,
                });
                if slope_requested {
                    rows.push(VarRow {
                        label: data
                            .slope_label
                            .clone()
                            .unwrap_or_else(|| Words::same("slope")),
                        variance: vs,
                        sd: vs.map(f64::sqrt),
                        corr,
                    });
                }
                rows.push(VarRow {
                    label: w("Residual", "Residual"),
                    variance: resid,
                    sd: fit.as_ref().map(|f| f.sigma),
                    corr: None,
                });
                rows
            };
            for row in var_rows {
                let VarRow {
                    label,
                    variance,
                    sd,
                    corr,
                } = row;
                let corr_cell = match (corr, &fit) {
                    (Some(c), _) => Cell::Number(c),
                    (None, Some(_)) => Cell::Undefined(reason_corr_boundary()),
                    (None, None) => Cell::Undefined(reason.clone()),
                };
                variance_components.row(lead_row(
                    data,
                    vec![
                        Cell::Words(label),
                        opt_cell(variance, &reason),
                        opt_cell(sd, &reason),
                        corr_cell,
                    ],
                ));
            }
            for (gi, &present_code) in data.present.iter().enumerate() {
                let mut cells = vec![Cell::Words(data.group_labels[present_code].clone())];
                match &fit {
                    Some(f) => {
                        cells.push(Cell::Number(f.blups[gi][0]));
                        if slope_requested {
                            cells.push(Cell::Number(f.blups[gi][1]));
                        }
                    }
                    None => {
                        cells.push(Cell::Undefined(reason.clone()));
                        if slope_requested {
                            cells.push(Cell::Undefined(reason.clone()));
                        }
                    }
                }
                random_effects.row(lead_row(data, cells));
            }
            let (sigma, criterion, loglik, iterations) = match &fit {
                Some(f) => (
                    Some(f.sigma),
                    Some(f.criterion),
                    Some(f.loglik),
                    Some(f.iterations as f64),
                ),
                None => (None, None, None, None),
            };
            summary.row(lead_row(
                data,
                vec![
                    Cell::Number(data.used() as f64),
                    Cell::Number(data.present.len() as f64),
                    opt_cell(sigma, &reason),
                    opt_cell(criterion, &reason),
                    opt_cell(loglik, &reason),
                    opt_cell(iterations, &reason),
                ],
            ));
        }
        result.push(coefficients.build());
        result.push(variance_components.build());
        result.push(random_effects.build());
        result.push(summary.build());
        Ok(result)
    }
}
