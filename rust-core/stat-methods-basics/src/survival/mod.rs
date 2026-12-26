//! `general.survival.kaplan_meier` and `general.survival.cox`: survival
//! curves and the Cox proportional hazards model on complete cases.
//! Specification: `docs/literature/survival.md`.

mod coefficients;

pub use coefficients::{CoxFail, CoxFit, KmCurve, KmStep, cox, kaplan_meier};

use stat_contract::{
    EngineError, ErrorCode, Issue, MethodDescriptor, MethodRequest, MethodResult, Profile,
    Reference, Slot, Table, ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_linalg::Matrix;
use stat_report::{Cell, Column, Words};

use crate::crosstabs::{Categories, check_categories};
use crate::descriptives::table;
use crate::frame::{
    check_numeric, groups, level_option, numeric_slot, result_of, split_cells, variable, w,
};
use crate::reg::{
    PREDICTORS, normal_crit, opt_cell, p_z, reason_no_cases, reason_singular, reason_weighted,
    reference, scale_lead,
};



const TIME: &str = "time";
const STATUS: &str = "status";
const GROUPING: &str = "grouping";

const PROFILES: [Profile; 3] = [Profile::Neutral, Profile::Spss, Profile::Stata];

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(KaplanMeierMethod);
    registry.register(CoxMethod);
}

fn kaplan_meier_1958() -> Reference {
    reference(
        "kaplan_meier_1958",
        "Kaplan, E. L., & Meier, P. (1958). Nonparametric estimation from \
         incomplete observations. Journal of the American Statistical \
         Association, 53, 457-481.",
        "10.1080/01621459.1958.10501452",
        "Estimator produk-batas Kaplan-Meier dan nilai tercetak pada data ovarian.",
        "The Kaplan-Meier product-limit estimator and printed values on the ovarian data.",
    )
}

fn cox_1972() -> Reference {
    reference(
        "cox_1972",
        "Cox, D. R. (1972). Regression models and life-tables. Journal of \
         the Royal Statistical Society: Series B, 34, 187-202.",
        "10.1111/j.2517-6161.1972.tb00899.x",
        "Model hazard proporsional Cox dan likelihood parsialnya.",
        "The Cox proportional hazards model and its partial likelihood.",
    )
}

fn efron_1977() -> Reference {
    reference(
        "efron_1977",
        "Efron, B. (1977). The efficiency of Cox's likelihood function for \
         censored data. Journal of the American Statistical Association, \
         72, 557-565.",
        "10.1080/01621459.1977.10480613",
        "Aproksimasi Efron untuk waktu kejadian yang terikat.",
        "The Efron approximation for tied event times.",
    )
}

/// The undefined reason when a Cox iteration does not converge.
fn reason_no_convergence() -> Words {
    w(
        "model tidak mencapai konvergensi dalam batas iterasi",
        "the model did not converge within the iteration limit",
    )
}

/// The undefined reason when a curve never reaches a survival of 0.5.
fn reason_median_not_reached() -> Words {
    w(
        "median tidak tercapai pada kurva ini",
        "the median is not reached in this curve",
    )
}

/// The undefined reason for standard errors at zero survival.
fn reason_se_zero() -> Words {
    w(
        "galat baku tidak terdefinisi pada kelangsungan hidup nol",
        "the standard error is undefined at zero survival",
    )
}

/// The undefined reason when no pair is comparable for the concordance.
fn reason_no_pairs() -> Words {
    w(
        "tidak ada pasangan yang dapat dibandingkan",
        "no comparable pairs",
    )
}

/// The requested data of one split group, ready for fitting.
struct SurvData {
    lead: Vec<Cell>,
    times: Vec<f64>,
    events: Vec<bool>,
    /// Kaplan-Meier grouping: local code of each complete case.
    codes: Vec<usize>,
    /// Kaplan-Meier grouping: global category codes present, ascending.
    present: Vec<usize>,
    /// Kaplan-Meier grouping: names of every category of the grouping
    /// variable in the whole dataset.
    group_labels: Vec<Words>,
    /// Whether a grouping variable splits the curve.
    grouped: bool,
    /// Cox design matrix; `None` for Kaplan-Meier.
    x: Option<Matrix>,
    term_labels: Vec<Words>,
    n_total: usize,
    weighted: bool,
}

impl SurvData {
    fn used(&self) -> usize {
        self.times.len()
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

/// Builds the groups for the survival methods. `grouping_name` is the
/// Kaplan-Meier grouping variable, if the request names one.
fn build_survival(
    cx: &RunCx<'_>,
    result: &mut MethodResult,
    request: &MethodRequest,
    grouping_name: Option<String>,
) -> Result<Vec<SurvData>, EngineError> {
    let client_groups = groups(cx, result);
    let time_name = request.role(TIME).first().cloned().unwrap_or_default();
    let status_name = request.role(STATUS).first().cloned().unwrap_or_default();
    let predictor_names = request.role(PREDICTORS).to_vec();
    let categories = grouping_name
        .as_ref()
        .map(|name| Categories::new(&cx.data, name))
        .transpose()?;
    let mut numeric_names: Vec<String> = vec![time_name.clone(), status_name.clone()];
    numeric_names.extend(predictor_names.iter().cloned());
    let term_labels: Vec<Words> = predictor_names
        .iter()
        .map(|name| variable(&cx.data, name))
        .collect();
    let mut found = Vec::new();
    for (index, group) in client_groups.iter().enumerate() {
        cx.progress((50 * index / client_groups.len()) as u8, "groups");
        cx.check_cancelled()?;
        let group_codes: Option<Vec<Option<usize>>> = match (&categories, &grouping_name) {
            (Some(categories), Some(name)) => Some(categories.codes(group, name)?),
            _ => None,
        };
        let complete = group.complete(&numeric_names)?;
        let kept: Vec<usize> = (0..complete.len())
            .filter(|&row| {
                complete[row]
                    && group.weight(row) != 0.0
                    && group_codes.as_ref().map_or(true, |codes| codes[row].is_some())
            })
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
        for name in &numeric_names {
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
        let times = columns.first().cloned().unwrap_or_default();
        let events: Vec<bool> = columns
            .get(1)
            .map(|status| status.iter().map(|&value| value == 1.0).collect())
            .unwrap_or_default();
        let x = if predictor_names.is_empty() {
            None
        } else {
            let used = kept.len();
            let mut data: Vec<f64> = Vec::with_capacity(used * predictor_names.len());
            for column in columns.iter().skip(2) {
                data.extend(column.iter().copied());
            }
            Some(
                Matrix::from_columns(used, predictor_names.len(), data)
                    .unwrap_or_else(|_| Matrix::zeros(used, predictor_names.len())),
            )
        };
        let (codes, present, group_labels) = match (&categories, &group_codes) {
            (Some(categories), Some(group_codes)) => {
                let global: Vec<usize> =
                    kept.iter().map(|&row| group_codes[row].unwrap()).collect();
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
                (codes, present, categories.names.clone())
            }
            _ if predictor_names.is_empty() => (
                vec![0; kept.len()],
                if kept.is_empty() { Vec::new() } else { vec![0] },
                vec![w("(semua)", "(all)")],
            ),
            _ => (Vec::new(), Vec::new(), Vec::new()),
        };
        found.push(SurvData {
            lead: split_cells(&group.split),
            times,
            events,
            codes,
            present,
            group_labels,
            grouped: grouping_name.is_some(),
            x,
            term_labels: term_labels.clone(),
            n_total: complete.len(),
            weighted,
        });
    }
    Ok(found)
}

fn lead_row(data: &SurvData, cells: Vec<Cell>) -> Vec<Cell> {
    let mut row = data.lead.clone();
    row.extend(cells);
    row
}

fn cases_table(cx: &RunCx<'_>, groups_data: &[SurvData]) -> Table {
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

/// The numeric values of a variable in the whole dataset, when numeric.
fn numeric_values(cx: &ValidateCx<'_>, name: &str) -> Option<Vec<f64>> {
    cx.data
        .column(name)
        .and_then(|column| column.numeric())
        .map(|values| values.into_owned())
}

fn validate_survival(
    cx: &ValidateCx<'_>,
    request: &MethodRequest,
    grouping: bool,
    predictors: bool,
) -> ValidationReport {
    let mut report = ValidationReport::new();
    // Time: exactly one numeric variable without negative values.
    let time = request.role(TIME);
    match time.len() {
        1 => {
            report.issues.extend(check_numeric(cx, time, TIME).issues);
            if numeric_values(cx, &time[0]).is_some_and(|values| {
                values.iter().any(|&value| value < 0.0)
            }) {
                report.push(
                    Issue::error(
                        ErrorCode::InvalidRequest,
                        format!(
                            "Variabel \"{}\" tidak boleh memuat waktu negatif.",
                            time[0]
                        ),
                        format!(
                            "Variable \"{}\" must not contain negative times.",
                            time[0]
                        ),
                    )
                    .with_slot(TIME)
                    .with_column(&time[0]),
                );
            }
        }
        _ => {
            report.push(
                Issue::error(
                    ErrorCode::InvalidRequest,
                    "diperlukan satu variabel waktu",
                    "one time variable is needed",
                )
                .with_slot(TIME),
            );
        }
    }
    // Status: exactly one numeric variable coded 0/1.
    let status = request.role(STATUS);
    match status.len() {
        1 => {
            report
                .issues
                .extend(check_numeric(cx, status, STATUS).issues);
            if numeric_values(cx, &status[0]).is_some_and(|values| {
                values
                    .iter()
                    .any(|&value| !value.is_nan() && value != 0.0 && value != 1.0)
            }) {
                report.push(
                    Issue::error(
                        ErrorCode::InvalidRequest,
                        format!(
                            "Variabel \"{}\" harus hanya berisi 0 dan 1.",
                            status[0]
                        ),
                        format!(
                            "Variable \"{}\" must contain only 0 and 1.",
                            status[0]
                        ),
                    )
                    .with_slot(STATUS)
                    .with_column(&status[0]),
                );
            }
        }
        _ => {
            report.push(
                Issue::error(
                    ErrorCode::InvalidRequest,
                    "diperlukan satu variabel status",
                    "one status variable is needed",
                )
                .with_slot(STATUS),
            );
        }
    }
    if time.len() == 1 && status.len() == 1 && time[0] == status[0] {
        report.push(
            Issue::error(
                ErrorCode::InvalidRequest,
                "Waktu dan status harus variabel yang berbeda.",
                "Time and status must be different variables.",
            )
            .with_slot(STATUS)
            .with_column(&status[0]),
        );
    }
    // Predictors (Cox): at least one numeric variable, no duplicates.
    if predictors {
        let names = request.role(PREDICTORS);
        report
            .issues
            .extend(check_numeric(cx, names, PREDICTORS).issues);
        if names.is_empty() {
            report.push(
                Issue::error(
                    ErrorCode::InvalidRequest,
                    "diperlukan sedikitnya satu prediktor",
                    "at least one predictor is needed",
                )
                .with_slot(PREDICTORS),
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
                    .with_slot(PREDICTORS)
                    .with_column(name),
                );
            }
        }
        for name in names
            .iter()
            .filter(|name| time.contains(*name) || status.contains(*name))
        {
            report.push(
                Issue::error(
                    ErrorCode::InvalidRequest,
                    format!(
                        "Variabel \"{name}\" tidak boleh sekaligus menjadi prediktor dan waktu atau status."
                    ),
                    format!(
                        "Variable \"{name}\" cannot be both a predictor and the time or status variable."
                    ),
                )
                .with_slot(PREDICTORS)
                .with_column(name),
            );
        }
    }
    // Grouping (Kaplan-Meier): at most one categorical variable.
    if grouping {
        let names = request.role(GROUPING);
        if names.len() > 1 {
            report.push(
                Issue::error(
                    ErrorCode::InvalidRequest,
                    "paling banyak satu variabel pengelompokan",
                    "at most one grouping variable is allowed",
                )
                .with_slot(GROUPING),
            );
        } else if names.len() == 1 {
            check_categories(&cx.data, GROUPING, &names[0], usize::MAX, &mut report);
            if time.contains(&names[0]) || status.contains(&names[0]) {
                report.push(
                    Issue::error(
                        ErrorCode::InvalidRequest,
                        format!(
                            "Variabel \"{}\" tidak boleh menjadi pengelompokan sekaligus waktu atau status.",
                            names[0]
                        ),
                        format!(
                            "Variable \"{}\" cannot be both the grouping and the time or status variable.",
                            names[0]
                        ),
                    )
                    .with_slot(GROUPING)
                    .with_column(&names[0]),
                );
            }
        }
    }
    report
}

fn run_kaplan_meier(
    cx: &mut RunCx<'_>,
    request: &MethodRequest,
    descriptor: MethodDescriptor,
) -> Result<MethodResult, EngineError> {
    let mut result = result_of(descriptor);
    let grouping_name = request.role(GROUPING).first().cloned();
    let groups_data = build_survival(cx, &mut result, request, grouping_name)?;
    result.push(cases_table(cx, &groups_data));
    let zcrit = normal_crit(request);
    let grouped = groups_data.first().is_some_and(|data| data.grouped);

    let mut steps = table("steps", w("Langkah", "Steps"), &scale_lead(cx));
    if grouped {
        steps = steps.column(Column::text("group", w("Kelompok", "Group")));
    }
    steps = steps
        .column(Column::num("time", w("Waktu", "Time"), 4))
        .column(Column::int("n_risk", w("Berisiko", "At risk")))
        .column(Column::int("n_event", w("Kejadian", "Events")))
        .column(Column::num("survival", w("Kelangsungan hidup", "Survival"), 4))
        .column(Column::num("se", w("Galat baku", "Std. error"), 4))
        .column(Column::num("lower", w("Batas bawah", "Lower bound"), 4))
        .column(Column::num("upper", w("Batas atas", "Upper bound"), 4));
    let mut summary = table("summary", w("Ringkasan", "Summary"), &scale_lead(cx));
    if grouped {
        summary = summary.column(Column::text("group", w("Kelompok", "Group")));
    }
    summary = summary
        .column(Column::int("n", w("N", "N")))
        .column(Column::int("events", w("Kejadian", "Events")))
        .column(Column::num("median", w("Median", "Median"), 4));

    for data in &groups_data {
        cx.check_cancelled()?;
        let blocked = data.pre_reason();
        for (local, &present_code) in data.present.iter().enumerate() {
            let (times, events): (Vec<f64>, Vec<bool>) = if data.grouped {
                let picked: Vec<usize> = (0..data.used())
                    .filter(|&row| data.codes[row] == local)
                    .collect();
                (
                    picked.iter().map(|&row| data.times[row]).collect(),
                    picked.iter().map(|&row| data.events[row]).collect(),
                )
            } else {
                (data.times.clone(), data.events.clone())
            };
            let curve = kaplan_meier(&times, &events, zcrit);
            let group_cell = || {
                grouped.then(|| Cell::Words(data.group_labels[present_code].clone()))
            };
            for step in &curve.steps {
                let mut cells: Vec<Cell> = group_cell().into_iter().collect();
                cells.push(Cell::Number(step.time));
                cells.push(Cell::Number(step.n_risk as f64));
                cells.push(Cell::Number(step.n_event as f64));
                match &blocked {
                    Some(reason) => {
                        cells.push(Cell::Undefined(reason.clone()));
                        cells.push(Cell::Undefined(reason.clone()));
                        cells.push(Cell::Undefined(reason.clone()));
                        cells.push(Cell::Undefined(reason.clone()));
                    }
                    None => {
                        let reason = reason_se_zero();
                        cells.push(Cell::Number(step.survival));
                        cells.push(opt_cell(step.se, &reason));
                        cells.push(opt_cell(step.lower, &reason));
                        cells.push(opt_cell(step.upper, &reason));
                    }
                }
                steps.row(lead_row(data, cells));
            }
            let mut cells: Vec<Cell> = group_cell().into_iter().collect();
            cells.push(Cell::Number(curve.n as f64));
            cells.push(Cell::Number(curve.events as f64));
            cells.push(match (&blocked, curve.median) {
                (Some(reason), _) => Cell::Undefined(reason.clone()),
                (None, Some(median)) => Cell::Number(median),
                (None, None) => Cell::Undefined(reason_median_not_reached()),
            });
            summary.row(lead_row(data, cells));
        }
    }
    result.push(steps.build());
    result.push(summary.build());
    Ok(result)
}

fn run_cox(
    cx: &mut RunCx<'_>,
    request: &MethodRequest,
    descriptor: MethodDescriptor,
) -> Result<MethodResult, EngineError> {
    let mut result = result_of(descriptor);
    let groups_data = build_survival(cx, &mut result, request, None)?;
    result.push(cases_table(cx, &groups_data));
    let zcrit = normal_crit(request);

    let mut coefficients = table(
        "coefficients",
        w("Koefisien", "Coefficients"),
        &scale_lead(cx),
    )
    .column(Column::text("term", w("Istilah", "Term")))
    .column(Column::num("estimate", w("Taksiran", "Estimate"), 4))
    .column(Column::num("se", w("Galat baku", "Std. error"), 4))
    .column(Column::num("z", w("z", "z"), 4))
    .column(Column::num("p", w("p", "p"), 4))
    .column(Column::num(
        "hazard_ratio",
        w("Rasio hazard", "Hazard ratio"),
        4,
    ))
    .column(Column::num(
        "hr_lower",
        w("Batas bawah RH", "HR lower bound"),
        4,
    ))
    .column(Column::num(
        "hr_upper",
        w("Batas atas RH", "HR upper bound"),
        4,
    ));
    let mut summary = table("summary", w("Ringkasan", "Summary"), &scale_lead(cx))
        .column(Column::int("n", w("N", "N")))
        .column(Column::int("events", w("Kejadian", "Events")))
        .column(Column::num(
            "loglik",
            w("Log-likelihood", "Log-likelihood"),
            4,
        ))
        .column(Column::num(
            "concordance",
            w("Konkordansi", "Concordance"),
            4,
        ))
        .column(Column::int("iterations", w("Iterasi", "Iterations")));

    for data in &groups_data {
        cx.check_cancelled()?;
        let (fit, reason): (Option<CoxFit>, Words) = match (data.pre_reason(), &data.x) {
            (Some(reason), _) => (None, reason),
            (None, Some(x)) => match cox(x, &data.times, &data.events) {
                Ok(fit) => (Some(fit), reason_singular()),
                Err(CoxFail::Singular) => (None, reason_singular()),
                Err(CoxFail::NoConvergence) => (None, reason_no_convergence()),
            },
            (None, None) => (None, reason_singular()),
        };
        for (j, label) in data.term_labels.iter().enumerate() {
            let estimate = fit.as_ref().map(|fitted| fitted.beta[j]);
            let se = fit.as_ref().map(|fitted| fitted.se[j]);
            let z = match (estimate, se) {
                (Some(beta), Some(error)) if error > 0.0 => Some(beta / error),
                _ => None,
            };
            let p = z.map(p_z);
            let hazard_ratio = estimate.map(libm::exp);
            let hr_lower = match (estimate, se) {
                (Some(beta), Some(error)) => Some(libm::exp(beta - zcrit * error)),
                _ => None,
            };
            let hr_upper = match (estimate, se) {
                (Some(beta), Some(error)) => Some(libm::exp(beta + zcrit * error)),
                _ => None,
            };
            coefficients.row(lead_row(
                data,
                vec![
                    Cell::Words(label.clone()),
                    opt_cell(estimate, &reason),
                    opt_cell(se, &reason),
                    opt_cell(z, &reason),
                    opt_cell(p, &reason),
                    opt_cell(hazard_ratio, &reason),
                    opt_cell(hr_lower, &reason),
                    opt_cell(hr_upper, &reason),
                ],
            ));
        }
        let concordance_cell = match &fit {
            Some(fitted) => match fitted.concordance {
                Some(value) => Cell::Number(value),
                None => Cell::Undefined(reason_no_pairs()),
            },
            None => Cell::Undefined(reason.clone()),
        };
        summary.row(lead_row(
            data,
            vec![
                Cell::Number(data.used() as f64),
                Cell::Number(data.events.iter().filter(|&&event| event).count() as f64),
                opt_cell(fit.as_ref().map(|fitted| fitted.loglik), &reason),
                concordance_cell,
                opt_cell(
                    fit.as_ref().map(|fitted| fitted.iterations as f64),
                    &reason,
                ),
            ],
        ));
    }
    result.push(coefficients.build());
    result.push(summary.build());
    Ok(result)
}

struct KaplanMeierMethod;

impl Method for KaplanMeierMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.survival.kaplan_meier",
            "Kurva kelangsungan hidup Kaplan-Meier",
            "Kaplan-Meier survival curve",
        )
        .with_description(
            "Kurva kelangsungan hidup Kaplan-Meier pada kasus lengkap: \
             langkah kelangsungan hidup dengan galat baku Greenwood dan \
             interval kepercayaan, serta median setiap kurva.",
            "Kaplan-Meier survival curves on complete cases: survival steps \
             with Greenwood standard errors and confidence intervals, and \
             the median of each curve.",
        )
        .with_profiles(&PROFILES)
        .with_slot(numeric_slot(TIME, "Waktu", "Time").with_count(1, Some(1)))
        .with_slot(numeric_slot(STATUS, "Status kejadian", "Event status").with_count(1, Some(1)))
        .with_slot(
            Slot::new(GROUPING, "Pengelompokan", "Grouping")
                .with_count(0, Some(1))
                .optional(),
        )
        .with_option(level_option())
        .with_verification(
            VerificationLevel::Published,
            &[
                "Therneau survival vignette survfit(Surv(futime, fustat) ~ resid.ds, \
                 ovarian) as printed: group 1 (n=11, 3 events) survival 0.909 with \
                 SE 0.0867 at 1 year and 0.682 (SE 0.1536) at 2 years, median not \
                 reached; group 2 (n=15, 9 events) survival 0.800, 0.600 and 0.375 \
                 with SE 0.103, 0.126 and 0.130 at 0.5, 1 and 1.5 years, median 464 \
                 days; see docs/literature/survival.md",
            ],
        )
        .with_reference(kaplan_meier_1958())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_survival(cx, request, true, false)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        run_kaplan_meier(cx, request, self.descriptor())
    }
}

struct CoxMethod;

impl Method for CoxMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.survival.cox",
            "Model hazard proporsional Cox",
            "Cox proportional hazards model",
        )
        .with_description(
            "Model hazard proporsional Cox pada kasus lengkap: koefisien \
             dengan galat baku, rasio hazard dan intervalnya, diestimasi \
             dengan likelihood parsial Efron.",
            "Cox proportional hazards model on complete cases: coefficients \
             with standard errors, hazard ratios with intervals, estimated \
             by the Efron partial likelihood.",
        )
        .with_profiles(&PROFILES)
        .with_slot(numeric_slot(TIME, "Waktu", "Time").with_count(1, Some(1)))
        .with_slot(numeric_slot(STATUS, "Status kejadian", "Event status").with_count(1, Some(1)))
        .with_slot(numeric_slot(PREDICTORS, "Prediktor", "Predictors"))
        .with_option(level_option())
        .with_verification(
            VerificationLevel::Published,
            &[
                "R coxph on NCCTG lung (n=228, 165 events) as printed: \
                 Surv(time, status) ~ sex gives coefficient -0.5310 (SE 0.1672, \
                 z -3.176, p 0.00149), hazard ratio 0.5880, likelihood ratio \
                 statistic 10.63 and concordance 0.579; ~ age + sex + ph.ecog \
                 (n=227, 164 events) gives coefficients 0.011067, -0.552612 and \
                 0.463728 with SE 0.009267, 0.167739 and 0.113577 and concordance \
                 0.637; see docs/literature/survival.md",
            ],
        )
        .with_reference(cox_1972())
        .with_reference(efron_1977())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_survival(cx, request, false, true)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        run_cox(cx, request, self.descriptor())
    }
}
