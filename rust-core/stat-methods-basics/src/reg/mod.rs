//! `general.reg`: ordinary least squares, logistic regressions, and
//! regression diagnostics. Specification: `docs/literature/reg.md`.

pub(crate) mod coefficients;

pub use coefficients::{
    Collinearity, Condition, Influence, Logit, Multinomial, Ols, Ordinal, collinearity, condition,
    influence, logit_binary, logit_multinomial, ols, ordinal_logit,
};

use stat_contract::{
    EngineError, ErrorCode, Issue, MethodDescriptor, MethodRequest, MethodResult, Profile,
    Reference, Slot, Table, ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_linalg::Matrix;
use stat_math::distribution::{Continuous, FisherF, Normal, StudentT};
use stat_math::summation::sum;
use stat_report::{Cell, Column, Words};

use crate::crosstabs::{Categories, check_categories};
use crate::descriptives::table;
use crate::frame::{
    alpha, check_numeric, groups, level, level_option, numeric_slot, result_of, split_cells,
    split_columns, variable, w,
};

pub(crate) const RESPONSE: &str = "response";
pub(crate) const PREDICTORS: &str = "predictors";
pub(crate) const INTERCEPT: &str = "intercept";

const PROFILES: [Profile; 3] = [Profile::Neutral, Profile::Spss, Profile::Stata];

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(OlsMethod);
    registry.register(LogitBinaryMethod);
    registry.register(LogitMultinomialMethod);
    registry.register(OrdinalMethod);
    registry.register(InfluenceMethod);
    registry.register(MulticollinearityMethod);
}

pub(crate) fn reference(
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

pub(crate) fn nelder_wedderburn_1972() -> Reference {
    reference(
        "nelder_wedderburn_1972",
        "Nelder, J. A., & Wedderburn, R. W. M. (1972). Generalized linear models. \
         Journal of the Royal Statistical Society A, 135, 370-384.",
        "10.2307/2344614",
        "Regresi linear dan logit sebagai model linear umum.",
        "Linear and logit regression in the generalized linear model frame.",
    )
}

fn albert_anderson_1984() -> Reference {
    reference(
        "albert_anderson_1984",
        "Albert, A., & Anderson, J. A. (1984). On the existence of maximum likelihood \
         estimates in logistic regression models. Biometrika, 71, 1-10.",
        "10.1093/biomet/71.1.1",
        "Separasi dan ketiadaan taksiran likelihood maksimum yang berhingga.",
        "Separation and the non-existence of finite maximum likelihood estimates.",
    )
}

fn mccullagh_1980() -> Reference {
    reference(
        "mccullagh_1980",
        "McCullagh, P. (1980). Regression models for ordinal data. Journal of the \
         Royal Statistical Society B, 42, 109-127.",
        "10.1111/j.2517-6161.1980.tb01109.x",
        "Model odds-proporsional untuk data ordinal.",
        "The proportional-odds model for ordinal responses.",
    )
}

fn cook_1977() -> Reference {
    reference(
        "cook_1977",
        "Cook, R. D. (1977). Detection of influential observation in linear regression. \
         Technometrics, 19, 15-18.",
        "10.1080/00401706.1977.10489493",
        "Jarak Cook dan ukuran pengaruh kasus.",
        "Cook's distance and case influence measures.",
    )
}

fn belsley_kuh_welsch_1980() -> Reference {
    reference(
        "belsley_kuh_welsch_1980",
        "Belsley, D. A., Kuh, E., & Welsch, R. E. (1980). Regression Diagnostics: \
         Identifying Influential Data and Sources of Collinearity. Wiley.",
        "10.1002/0471725153",
        "Indeks kondisi dan proporsi dekomposisi variansi untuk kolinearitas.",
        "Condition indices and variance decomposition proportions for collinearity.",
    )
}

pub(crate) fn reason_weighted() -> Words {
    w(
        "kasus berbobot tidak didukung oleh metode ini",
        "weighted cases are not supported by this method",
    )
}

pub(crate) fn reason_no_cases() -> Words {
    w("tidak ada kasus lengkap", "there are no complete cases")
}

pub(crate) fn reason_singular() -> Words {
    w(
        "matriks informasi merupakan matriks singular",
        "the information matrix is singular",
    )
}

fn reason_no_fit() -> Words {
    w(
        "model tidak dapat diestimasi (informasi singular atau tidak konvergen)",
        "the model cannot be estimated (singular information or no convergence)",
    )
}

pub(crate) fn reason_df() -> Words {
    w(
        "derajat bebas residual tidak tersedia",
        "no residual degrees of freedom are available",
    )
}

fn reason_aliased() -> Words {
    w(
        "kolom teraliase dengan kolom lain",
        "the column is aliased with another column",
    )
}

fn reason_categories() -> Words {
    w(
        "kategori dari kasus lengkap tidak cukup",
        "not enough response categories among the complete cases",
    )
}

fn reason_not_present() -> Words {
    w(
        "kategori ini tidak teramati pada kelompok ini",
        "this category is not observed in this group",
    )
}

fn reason_leverage() -> Words {
    w(
        "leverage kasus sama dengan satu",
        "the case leverage is one",
    )
}

fn reason_constant() -> Words {
    w("sebuah prediktor konstan", "a predictor is constant")
}

fn reason_collinear() -> Words {
    w(
        "prediktor berkolinear sempurna dengan prediktor lain",
        "the predictor is perfectly collinear with the others",
    )
}

/// Whether the intercept option holds.
fn intercept_option(request: &MethodRequest) -> bool {
    request.option_bool(INTERCEPT).unwrap_or(true)
}

/// The two-sided normal critical value at the requested confidence level.
pub(crate) fn normal_crit(request: &MethodRequest) -> f64 {
    Normal::standard().upper_quantile(alpha(level(request)) / 2.0)
}

/// The two-sided t critical value at the requested confidence level.
fn t_crit(request: &MethodRequest, df: usize) -> f64 {
    if df == 0 {
        return f64::NAN;
    }
    StudentT::new(df as f64).map_or(f64::NAN, |law| {
        law.upper_quantile(alpha(level(request)) / 2.0)
    })
}

/// Two-sided t p-value.
fn p_t(t: f64, df: usize) -> f64 {
    if df == 0 {
        f64::NAN
    } else {
        StudentT::new(df as f64).map_or(f64::NAN, |law| law.two_sided(t))
    }
}

/// Two-sided normal p-value for a z statistic.
pub(crate) fn p_z(z: f64) -> f64 {
    2.0 * Normal::standard().sf(z.abs())
}

/// Upper-tail F p-value.
fn p_f(f: f64, df1: usize, df2: usize) -> f64 {
    if df1 == 0 || df2 == 0 {
        f64::NAN
    } else {
        FisherF::new(df1 as f64, df2 as f64).map_or(f64::NAN, |law| law.sf(f))
    }
}

/// A finite number cell, or an undefined cell with the reason.
pub(crate) fn opt_cell(value: Option<f64>, reason: &Words) -> Cell {
    match value {
        Some(v) if v.is_finite() => Cell::Number(v),
        _ => Cell::Undefined(reason.clone()),
    }
}

/// The requested data of one split group, ready for fitting.
pub(crate) struct RegData {
    pub(crate) lead: Vec<Cell>,
    pub(crate) term_labels: Vec<Words>,
    pub(crate) predictor_names: Vec<String>,
    pub(crate) predictor_labels: Vec<Words>,
    pub(crate) x: Matrix,
    /// Numeric response (OLS) or 0/1 codes of the last present category (binary logit).
    pub(crate) y: Vec<f64>,
    /// Local category codes of the complete cases (categorical responses).
    pub(crate) codes: Vec<usize>,
    /// Global category codes present among the complete cases, ascending.
    pub(crate) present: Vec<usize>,
    /// Names of every category of the response variable in the whole dataset.
    pub(crate) group_labels: Vec<Words>,
    pub(crate) case_numbers: Vec<usize>,
    pub(crate) n_total: usize,
    pub(crate) weighted: bool,
    pub(crate) has_intercept: bool,
}

impl RegData {
    pub(crate) fn used(&self) -> usize {
        self.case_numbers.len()
    }

    /// Why no fit exists before estimation: weighted cases or no cases.
    pub(crate) fn pre_reason(&self) -> Option<Words> {
        if self.weighted {
            Some(reason_weighted())
        } else if self.used() == 0 {
            Some(reason_no_cases())
        } else {
            None
        }
    }

    /// The label of a present category by its local index.
    fn present_label(&self, local: usize) -> Words {
        self.group_labels[self.present[local]].clone()
    }
}

/// The kept rows of one group: complete predictors (and response), positive weight.
fn kept_rows(
    group: &crate::frame::Group<'_>,
    predictor_names: &[String],
    response_ok: &[bool],
) -> Result<Vec<usize>, EngineError> {
    let complete = group.complete(predictor_names)?;
    Ok((0..complete.len())
        .filter(|&row| complete[row] && response_ok[row] && group.weight(row) != 0.0)
        .collect())
}

/// The predictor columns and labels of the kept rows of one group.
struct PredictorColumns {
    values: Vec<Vec<f64>>,
    labels: Vec<Words>,
    weighted: bool,
}

fn predictor_columns(
    group: &crate::frame::Group<'_>,
    cx: &RunCx<'_>,
    names: &[String],
    kept: &[usize],
) -> Result<PredictorColumns, EngineError> {
    let mask: Vec<bool> = {
        let mut mask = vec![false; group.data.n_rows()];
        for &row in kept {
            mask[row] = true;
        }
        mask
    };
    let mut columns = Vec::new();
    let mut weighted = false;
    for name in names {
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
    let labels = names.iter().map(|name| variable(&cx.data, name)).collect();
    Ok(PredictorColumns {
        values: columns,
        labels,
        weighted,
    })
}

/// Case numbers (dataset rows, from 1) of the kept rows.
fn case_numbers(group: &crate::frame::Group<'_>, kept: &[usize]) -> Vec<usize> {
    kept.iter()
        .map(|&row| group.data.row_index(row) + 1)
        .collect()
}

/// The design matrix from an optional intercept column and predictor columns.
fn design(columns: &[Vec<f64>], intercept: bool) -> Matrix {
    let n = columns.first().map_or(0, Vec::len);
    let mut data: Vec<f64> = Vec::with_capacity(n * (columns.len() + usize::from(intercept)));
    if intercept {
        data.extend((0..n).map(|_| 1.0));
    }
    for column in columns {
        data.extend(column.iter().copied());
    }
    Matrix::from_columns(n, columns.len() + usize::from(intercept), data)
        .unwrap_or_else(|_| Matrix::zeros(n, columns.len() + usize::from(intercept)))
}

/// The predictor matrix with a leading intercept column of ones.
fn with_intercept(x: &Matrix) -> Matrix {
    let (n, p) = (x.rows(), x.columns());
    let mut data: Vec<f64> = Vec::with_capacity(n * (p + 1));
    data.extend((0..n).map(|_| 1.0));
    for j in 0..p {
        data.extend((0..n).map(|i| x[(i, j)]));
    }
    Matrix::from_columns(n, p + 1, data).unwrap_or_else(|_| Matrix::zeros(n, p + 1))
}

/// Builds the groups for a numeric response (OLS and influence diagnostics).
pub(crate) fn build_numeric(
    cx: &RunCx<'_>,
    result: &mut MethodResult,
    request: &MethodRequest,
) -> Result<Vec<RegData>, EngineError> {
    let client_groups = groups(cx, result);
    let predictor_names = request.role(PREDICTORS).to_vec();
    let response_name = request.role(RESPONSE).first().cloned().unwrap_or_default();
    let intercept = intercept_option(request);
    let mut found = Vec::new();
    for (index, group) in client_groups.iter().enumerate() {
        cx.progress((50 * index / client_groups.len()) as u8, "groups");
        cx.check_cancelled()?;
        let response_ok = group.complete(std::slice::from_ref(&response_name))?;
        let kept = kept_rows(group, &predictor_names, &response_ok)?;
        let PredictorColumns {
            values: columns,
            labels: predictor_labels,
            mut weighted,
        } = predictor_columns(group, cx, &predictor_names, &kept)?;
        let mask: Vec<bool> = {
            let mut mask = vec![false; group.data.n_rows()];
            for &row in &kept {
                mask[row] = true;
            }
            mask
        };
        let y_values = group.values(&response_name, |_| true, |row| mask[row])?;
        if y_values
            .weights
            .as_ref()
            .is_some_and(|weights| weights.iter().any(|&weight| weight != 1.0))
        {
            weighted = true;
        }
        let numbers = case_numbers(group, &kept);
        let mut term_labels: Vec<Words> = Vec::new();
        if intercept {
            term_labels.push(Words::same("(Intercept)"));
        }
        term_labels.extend(predictor_labels.iter().cloned());
        found.push(RegData {
            lead: split_cells(&group.split),
            term_labels,
            predictor_labels,
            predictor_names: predictor_names.clone(),
            x: design(&columns, intercept),
            y: y_values.values,
            codes: Vec::new(),
            present: Vec::new(),
            group_labels: Vec::new(),
            case_numbers: numbers,
            n_total: group.data.n_rows(),
            weighted,
            has_intercept: intercept,
        });
    }
    Ok(found)
}

/// Builds the groups for a categorical response (the logit methods).
fn build_categorical(
    cx: &RunCx<'_>,
    result: &mut MethodResult,
    request: &MethodRequest,
) -> Result<Vec<RegData>, EngineError> {
    let client_groups = groups(cx, result);
    let predictor_names = request.role(PREDICTORS).to_vec();
    let response_name = request.role(RESPONSE).first().cloned().unwrap_or_default();
    let categories = Categories::new(&cx.data, &response_name)?;
    let mut found = Vec::new();
    for (index, group) in client_groups.iter().enumerate() {
        cx.progress((50 * index / client_groups.len()) as u8, "groups");
        cx.check_cancelled()?;
        let group_codes = categories.codes(group, &response_name)?;
        let response_ok: Vec<bool> = group_codes.iter().map(|code| code.is_some()).collect();
        let kept = kept_rows(group, &predictor_names, &response_ok)?;
        let PredictorColumns {
            values: columns,
            labels: predictor_labels,
            weighted,
        } = predictor_columns(group, cx, &predictor_names, &kept)?;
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
        let y: Vec<f64> = codes.iter().map(|&c| c as f64).collect();
        found.push(RegData {
            lead: split_cells(&group.split),
            term_labels: predictor_labels.clone(),
            predictor_labels,
            predictor_names: predictor_names.clone(),
            x: design(&columns, false),
            y,
            codes,
            present,
            group_labels: categories.names.clone(),
            case_numbers: case_numbers(group, &kept),
            n_total: group.data.n_rows(),
            weighted,
            has_intercept: false,
        });
    }
    Ok(found)
}

/// Builds the groups for the collinearity diagnostics (predictors only).
fn build_predictors(
    cx: &RunCx<'_>,
    result: &mut MethodResult,
    request: &MethodRequest,
) -> Result<Vec<RegData>, EngineError> {
    let client_groups = groups(cx, result);
    let predictor_names = request.role(PREDICTORS).to_vec();
    let mut found = Vec::new();
    for (index, group) in client_groups.iter().enumerate() {
        cx.progress((50 * index / client_groups.len()) as u8, "groups");
        cx.check_cancelled()?;
        let complete = group.complete(&predictor_names)?;
        let kept: Vec<usize> = (0..complete.len())
            .filter(|&row| complete[row] && group.weight(row) != 0.0)
            .collect();
        let PredictorColumns {
            values: columns,
            labels: predictor_labels,
            weighted,
        } = predictor_columns(group, cx, &predictor_names, &kept)?;
        found.push(RegData {
            lead: split_cells(&group.split),
            term_labels: predictor_labels.clone(),
            predictor_labels,
            predictor_names: predictor_names.clone(),
            x: design(&columns, false),
            y: Vec::new(),
            codes: Vec::new(),
            present: Vec::new(),
            group_labels: Vec::new(),
            case_numbers: case_numbers(group, &kept),
            n_total: group.data.n_rows(),
            weighted,
            has_intercept: false,
        });
    }
    Ok(found)
}

pub(crate) fn scale_lead(cx: &RunCx<'_>) -> Vec<Column> {
    split_columns(&cx.data)
}

pub(crate) fn row_of(data: &RegData, cells: Vec<Cell>) -> Vec<Cell> {
    let mut row = data.lead.clone();
    row.extend(cells);
    row
}

pub(crate) fn cases_table(cx: &RunCx<'_>, groups_data: &[RegData]) -> Table {
    let mut cases = table("cases", w("Kasus", "Cases"), &scale_lead(cx))
        .column(Column::int("n", w("N", "N")))
        .column(Column::int("missing", w("Hilang", "Missing")));
    for data in groups_data {
        cases.row(row_of(
            data,
            vec![
                Cell::Number(data.used() as f64),
                Cell::Number((data.n_total - data.used()) as f64),
            ],
        ));
    }
    cases.build()
}

/// McFadden's pseudo R-squared from the two log-likelihoods.
fn mcfadden(loglik: f64, null_loglik: f64) -> Option<f64> {
    if null_loglik < 0.0 && loglik.is_finite() {
        Some(1.0 - loglik / null_loglik)
    } else {
        None
    }
}

/// The AIC of a fitted model.
pub(crate) fn aic(loglik: f64, parameters: usize) -> f64 {
    -2.0 * loglik + 2.0 * parameters as f64
}

fn validate_predictors(
    cx: &ValidateCx<'_>,
    request: &MethodRequest,
    report: &mut ValidationReport,
) {
    report
        .issues
        .extend(check_numeric(cx, request.role(PREDICTORS), PREDICTORS).issues);
    let names = request.role(PREDICTORS);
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
}

/// Validates the response role; `most` limits its categories for categorical responses.
fn validate_response(
    cx: &ValidateCx<'_>,
    request: &MethodRequest,
    report: &mut ValidationReport,
    numeric: bool,
    most: usize,
) {
    let response = request.role(RESPONSE);
    match response.len() {
        0 => {
            report.push(
                Issue::error(
                    ErrorCode::InvalidRequest,
                    "diperlukan satu variabel terikat",
                    "one response variable is needed",
                )
                .with_slot(RESPONSE),
            );
        }
        1 => {
            if numeric {
                report
                    .issues
                    .extend(check_numeric(cx, response, RESPONSE).issues);
            } else {
                check_categories(&cx.data, RESPONSE, &response[0], most, report);
            }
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
                    "only one response variable is allowed",
                )
                .with_slot(RESPONSE),
            );
        }
    }
}

pub(crate) fn validate_regression(
    cx: &ValidateCx<'_>,
    request: &MethodRequest,
    numeric_response: bool,
    most_categories: usize,
) -> ValidationReport {
    let mut report = ValidationReport::new();
    validate_predictors(cx, request, &mut report);
    validate_response(cx, request, &mut report, numeric_response, most_categories);
    report
}

pub(crate) fn response_slot() -> Slot {
    Slot::new(RESPONSE, "Variabel terikat", "Response").with_count(1, Some(1))
}

pub(crate) fn intercept_option_spec() -> stat_contract::OptionSpec {
    stat_contract::OptionSpec::boolean(INTERCEPT, "Intersep", "Intercept", true)
}

/// Least squares fit quantities shared by OLS and influence tables.
struct OlsRun {
    fit: Option<Ols>,
    /// Reason when there is no fit.
    reason: Words,
    r_squared: Option<f64>,
    adjusted: Option<f64>,
    f_stat: Option<f64>,
    f_p: Option<f64>,
}

/// Fits OLS on one group and derives the summary quantities.
fn fit_ols(data: &RegData) -> OlsRun {
    let blocked = data.pre_reason();
    let fit = match &blocked {
        Some(_) => None,
        None => ols(&data.x, &data.y),
    };
    let reason = blocked.unwrap_or_else(reason_singular);
    let (r_squared, adjusted, f_stat, f_p) = match &fit {
        None => (None, None, None, None),
        Some(f) => ols_summary(data, f),
    };
    OlsRun {
        fit,
        reason,
        r_squared,
        adjusted,
        f_stat,
        f_p,
    }
}

/// Centred (with intercept) or uncentred (without) R-squared, its adjustment,
/// and the overall F test.
fn ols_summary(data: &RegData, fit: &Ols) -> (Option<f64>, Option<f64>, Option<f64>, Option<f64>) {
    let n = data.used() as f64;
    let centred = data.has_intercept && fit.beta.first().is_some_and(|b| b.is_some());
    let (tss, df1) = if centred {
        let mean = sum(&data.y) / n;
        (
            sum(&data
                .y
                .iter()
                .map(|v| (v - mean) * (v - mean))
                .collect::<Vec<_>>()),
            fit.rank.saturating_sub(1),
        )
    } else {
        (
            sum(&data.y.iter().map(|v| v * v).collect::<Vec<_>>()),
            fit.rank,
        )
    };
    let r_squared = (tss > 0.0).then_some(1.0 - fit.rss / tss);
    let adjusted = match (r_squared, fit.df) {
        (Some(_), df) if df > 0 => {
            let denom = if centred { n - 1.0 } else { n };
            if denom > 0.0 {
                Some(1.0 - (fit.rss / df as f64) / (tss / denom))
            } else {
                None
            }
        }
        _ => None,
    };
    let f_stat = match (df1, fit.df, r_squared) {
        (d1, d2, Some(_)) if d1 > 0 && d2 > 0 && fit.rss > 0.0 && tss > fit.rss => {
            Some(((tss - fit.rss) / d1 as f64) / (fit.rss / d2 as f64))
        }
        _ => None,
    };
    let f_p = f_stat.map(|f| p_f(f, df1, fit.df));
    (r_squared, adjusted, f_stat, f_p)
}

/// The reason for an undefined OLS coefficient cell of term `j`.
fn ols_term_reason(run: &OlsRun, j: usize) -> Words {
    match &run.fit {
        None => run.reason.clone(),
        Some(fit) => {
            if fit.beta[j].is_none() {
                reason_aliased()
            } else if fit.df == 0 {
                reason_df()
            } else {
                reason_singular()
            }
        }
    }
}

struct OlsMethod;

impl Method for OlsMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.reg.ols",
            "Regresi kuadrat terkecil biasa",
            "Ordinary least squares regression",
        )
        .with_description(
            "Regresi linear kuadrat terkecil biasa pada kasus lengkap: koefisien \
             dengan galat baku, statistik t, nilai p, interval kepercayaan, \
             R-kuadrat, dan residual.",
            "Ordinary least squares linear regression on complete cases: coefficients \
             with standard errors, t statistics, p-values, confidence intervals, \
             R-squared, and residuals.",
        )
        .with_profiles(&PROFILES)
        .with_slot(response_slot())
        .with_slot(numeric_slot(PREDICTORS, "Prediktor", "Predictors"))
        .with_option(intercept_option_spec())
        .with_option(level_option())
        .with_verification(
            VerificationLevel::Published,
            &[
                "R lm(mpg ~ wt + hp, mtcars) as printed: coefficients 37.22727012, \
                 -3.87783074, -0.03177295 with standard errors 1.59878754, \
                 0.63273349, 0.00902971; recomputed with statsmodels 0.15.0 (P-102); see docs/literature/reg.md",
            ],
        )
        .with_reference(nelder_wedderburn_1972())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_regression(cx, request, true, usize::MAX)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let mut result = result_of(self.descriptor());
        let groups_data = build_numeric(cx, &mut result, request)?;
        result.push(cases_table(cx, &groups_data));

        let mut coefficients = table(
            "coefficients",
            w("Koefisien", "Coefficients"),
            &scale_lead(cx),
        )
        .column(Column::text("term", w("Istilah", "Term")))
        .column(Column::num("estimate", w("Taksiran", "Estimate"), 4))
        .column(Column::num("se", w("Galat baku", "Std. error"), 4))
        .column(Column::num("t", w("t", "t"), 4))
        .column(Column::p("p", w("p", "p")))
        .column(Column::num("lower", w("Batas bawah", "Lower bound"), 4))
        .column(Column::num("upper", w("Batas atas", "Upper bound"), 4));
        let mut summary = table("summary", w("Ringkasan", "Summary"), &scale_lead(cx))
            .column(Column::int("n", w("N", "N")))
            .column(Column::int("rank", w("Pangkat", "Rank")))
            .column(Column::int("df_residual", w("db residual", "Residual df")))
            .column(Column::num("rss", w("RSS", "RSS"), 4))
            .column(Column::num("sigma", w("Sigma", "Sigma"), 4))
            .column(Column::num("r_squared", w("R-kuadrat", "R-squared"), 4))
            .column(Column::num(
                "adjusted_r_squared",
                w("R-kuadrat terkoreksi", "Adjusted R-squared"),
                4,
            ))
            .column(Column::num(
                "f_statistic",
                w("Statistik F", "F statistic"),
                4,
            ))
            .column(Column::p("f_p_value", w("p F", "F p-value")));
        let mut residuals = table("residuals", w("Residual", "Residuals"), &scale_lead(cx))
            .column(Column::int("case", w("Kasus", "Case")))
            .column(Column::num("fitted", w("Nilai taksiran", "Fitted"), 4))
            .column(Column::num("residual", w("Residual", "Residual"), 4));

        for data in &groups_data {
            cx.check_cancelled()?;
            let run = fit_ols(data);
            let crit = t_crit(request, run.fit.as_ref().map_or(0, |f| f.df));
            for (j, label) in data.term_labels.iter().enumerate() {
                let reason = ols_term_reason(&run, j);
                let estimate = run.fit.as_ref().and_then(|f| f.beta[j]);
                let se = run.fit.as_ref().and_then(|f| f.se(j));
                let t_value = match (estimate, se) {
                    (Some(b), Some(s)) if s > 0.0 => Some(b / s),
                    _ => None,
                };
                let p_value = match (t_value, &run.fit) {
                    (Some(t), Some(f)) => Some(p_t(t, f.df)),
                    _ => None,
                };
                let lower = match (estimate, se) {
                    (Some(b), Some(s)) => Some(b - crit * s),
                    _ => None,
                };
                let upper = match (estimate, se) {
                    (Some(b), Some(s)) => Some(b + crit * s),
                    _ => None,
                };
                coefficients.row(row_of(
                    data,
                    vec![
                        Cell::Words(label.clone()),
                        opt_cell(estimate, &reason),
                        opt_cell(se, &reason),
                        opt_cell(t_value, &reason),
                        opt_cell(p_value, &reason),
                        opt_cell(lower, &reason),
                        opt_cell(upper, &reason),
                    ],
                ));
            }
            let blocked = &run.reason;
            let (n_cell, rank_cell, df_cell, rss_cell, sigma_cell) = match &run.fit {
                Some(f) => (
                    Cell::Number(data.used() as f64),
                    Cell::Number(f.rank as f64),
                    Cell::Number(f.df as f64),
                    Cell::Number(f.rss),
                    opt_cell(f.sigma2.map(f64::sqrt), &reason_df()),
                ),
                None => (
                    Cell::Number(data.used() as f64),
                    Cell::Undefined(blocked.clone()),
                    Cell::Undefined(blocked.clone()),
                    Cell::Undefined(blocked.clone()),
                    Cell::Undefined(blocked.clone()),
                ),
            };
            summary.row(row_of(
                data,
                vec![
                    n_cell,
                    rank_cell,
                    df_cell,
                    rss_cell,
                    sigma_cell,
                    opt_cell(run.r_squared, blocked),
                    opt_cell(run.adjusted, blocked),
                    opt_cell(run.f_stat, blocked),
                    opt_cell(run.f_p, blocked),
                ],
            ));
            for i in 0..data.used() {
                let (fitted_cell, residual_cell) = match &run.fit {
                    Some(f) => (Cell::Number(f.fitted[i]), Cell::Number(f.residuals[i])),
                    None => (
                        Cell::Undefined(blocked.clone()),
                        Cell::Undefined(blocked.clone()),
                    ),
                };
                residuals.row(row_of(
                    data,
                    vec![
                        Cell::Number(data.case_numbers[i] as f64),
                        fitted_cell,
                        residual_cell,
                    ],
                ));
            }
        }
        result.push(coefficients.build());
        result.push(summary.build());
        result.push(residuals.build());
        Ok(result)
    }
}

struct InfluenceMethod;

impl Method for InfluenceMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.reg.influence_diagnostics",
            "Diagnostik pengaruh regresi",
            "Regression influence diagnostics",
        )
        .with_description(
            "Diagnostik penghapusan satu kasus dari regresi kuadrat terkecil: \
             leverage, residual terstudentisasi eksternal, dan jarak Cook per kasus.",
            "Leave-one-out deletion diagnostics of a least-squares regression: \
             leverage, externally Studentized residuals, and Cook's distance \
             per case.",
        )
        .with_profiles(&PROFILES)
        .with_slot(response_slot())
        .with_slot(numeric_slot(PREDICTORS, "Prediktor", "Predictors"))
        .with_option(intercept_option_spec())
        .with_verification(
            VerificationLevel::ReferenceImpl,
            &[
                "statsmodels OLSInfluence on the mtcars fit mpg ~ wt + hp compared \
                 case by case; see docs/literature/reg.md",
            ],
        )
        .with_reference(cook_1977())
        .with_reference(belsley_kuh_welsch_1980())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_regression(cx, request, true, usize::MAX)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let mut result = result_of(self.descriptor());
        let groups_data = build_numeric(cx, &mut result, request)?;
        result.push(cases_table(cx, &groups_data));

        let mut summary = table("summary", w("Ringkasan", "Summary"), &scale_lead(cx))
            .column(Column::int("n", w("N", "N")))
            .column(Column::int("rank", w("Pangkat", "Rank")))
            .column(Column::int("df_residual", w("db residual", "Residual df")))
            .column(Column::num("sigma", w("Sigma", "Sigma"), 4));
        let mut diagnostics = table(
            "diagnostics",
            w("Diagnostik kasus", "Case diagnostics"),
            &scale_lead(cx),
        )
        .column(Column::int("case", w("Kasus", "Case")))
        .column(Column::num("fitted", w("Nilai taksiran", "Fitted"), 4))
        .column(Column::num("residual", w("Residual", "Residual"), 4))
        .column(Column::num("leverage", w("Leverage", "Leverage"), 4))
        .column(Column::num(
            "studentized",
            w("Residual terstudentisasi", "Studentized residual"),
            4,
        ))
        .column(Column::num(
            "cooks_distance",
            w("Jarak Cook", "Cook's distance"),
            4,
        ));

        for data in &groups_data {
            cx.check_cancelled()?;
            let run = fit_ols(data);
            let blocked = &run.reason;
            let (n_cell, rank_cell, df_cell, sigma_cell) = match &run.fit {
                Some(f) => (
                    Cell::Number(data.used() as f64),
                    Cell::Number(f.rank as f64),
                    Cell::Number(f.df as f64),
                    opt_cell(f.sigma2.map(f64::sqrt), &reason_df()),
                ),
                None => (
                    Cell::Number(data.used() as f64),
                    Cell::Undefined(blocked.clone()),
                    Cell::Undefined(blocked.clone()),
                    Cell::Undefined(blocked.clone()),
                ),
            };
            summary.row(row_of(data, vec![n_cell, rank_cell, df_cell, sigma_cell]));
            let points = match &run.fit {
                Some(f) => influence(&data.x, f),
                None => Vec::new(),
            };
            for i in 0..data.used() {
                let df_reason = |point: &Influence| -> Words {
                    match &run.fit {
                        Some(f) if f.df == 0 => reason_df(),
                        Some(_) if point.leverage >= 1.0 - 1e-12 => reason_leverage(),
                        _ => reason_df(),
                    }
                };
                let (fitted_cell, residual_cell, leverage_cell, studentized_cell, cooks_cell) =
                    match (&run.fit, points.get(i)) {
                        (Some(f), Some(point)) => {
                            let reason = df_reason(point);
                            (
                                Cell::Number(f.fitted[i]),
                                Cell::Number(f.residuals[i]),
                                opt_cell(Some(point.leverage), blocked),
                                opt_cell(point.studentized, &reason),
                                opt_cell(point.cooks, &reason),
                            )
                        }
                        _ => (
                            Cell::Undefined(blocked.clone()),
                            Cell::Undefined(blocked.clone()),
                            Cell::Undefined(blocked.clone()),
                            Cell::Undefined(blocked.clone()),
                            Cell::Undefined(blocked.clone()),
                        ),
                    };
                diagnostics.row(row_of(
                    data,
                    vec![
                        Cell::Number(data.case_numbers[i] as f64),
                        fitted_cell,
                        residual_cell,
                        leverage_cell,
                        studentized_cell,
                        cooks_cell,
                    ],
                ));
            }
        }
        result.push(summary.build());
        result.push(diagnostics.build());
        Ok(result)
    }
}

struct MulticollinearityMethod;

impl Method for MulticollinearityMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.reg.multicollinearity_diagnostics",
            "Diagnostik kolinearitas",
            "Collinearity diagnostics",
        )
        .with_description(
            "Faktor inflasi variansi per prediktor dari regresi bantu, toleransi, \
             indeks kondisi, dan proporsi dekomposisi variansi dari matriks \
             hasil kali silang prediktor terpusat.",
            "Variance inflation factors per predictor from auxiliary regressions, \
             tolerances, condition indices, and variance decomposition proportions \
             of the centred predictor cross-product matrix.",
        )
        .with_profiles(&PROFILES)
        .with_slot(numeric_slot(PREDICTORS, "Prediktor", "Predictors"))
        .with_verification(
            VerificationLevel::ReferenceImpl,
            &[
                "Auxiliary regressions and the Belsley scaled cross-product \
                 eigenanalysis recomputed independently on mtcars predictors wt, \
                 hp, disp; see docs/literature/reg.md",
            ],
        )
        .with_reference(belsley_kuh_welsch_1980())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        let mut report = ValidationReport::new();
        validate_predictors(cx, request, &mut report);
        report
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let mut result = result_of(self.descriptor());
        let groups_data = build_predictors(cx, &mut result, request)?;
        result.push(cases_table(cx, &groups_data));

        let mut vif_table = table("vif", w("VIF", "VIF"), &scale_lead(cx))
            .column(Column::text("variable", w("Variabel", "Variable")))
            .column(Column::num("vif", w("VIF", "VIF"), 4))
            .column(Column::num("tolerance", w("Toleransi", "Tolerance"), 4))
            .column(Column::num(
                "r_squared",
                w("R-kuadrat bantu", "Auxiliary R-squared"),
                4,
            ));
        let mut condition_table = table("condition", w("Kondisi", "Condition"), &scale_lead(cx))
            .column(Column::int("component", w("Komponen", "Component")))
            .column(Column::num("eigenvalue", w("Nilai eigen", "Eigenvalue"), 4))
            .column(Column::num(
                "condition_index",
                w("Indeks kondisi", "Condition index"),
                4,
            ));
        if let Some(first) = groups_data.first() {
            for (name, label) in first.predictor_names.iter().zip(&first.predictor_labels) {
                condition_table = condition_table.column(Column::num(name, label.clone(), 4));
            }
        }

        for data in &groups_data {
            cx.check_cancelled()?;
            let blocked = data.pre_reason();
            let factors = match &blocked {
                Some(_) => Vec::new(),
                None => collinearity(&data.x),
            };
            for (j, label) in data.predictor_labels.iter().enumerate() {
                let (vif_cell, tolerance_cell, r2_cell) = match (&blocked, factors.get(j)) {
                    (Some(reason), _) => (
                        Cell::Undefined(reason.clone()),
                        Cell::Undefined(reason.clone()),
                        Cell::Undefined(reason.clone()),
                    ),
                    (None, Some(factor)) => {
                        let reason = if factor.r_squared.is_nan() {
                            reason_constant()
                        } else {
                            reason_collinear()
                        };
                        (
                            opt_cell(factor.vif, &reason),
                            opt_cell(Some(factor.tolerance), &reason),
                            opt_cell(Some(factor.r_squared), &reason),
                        )
                    }
                    (None, None) => (
                        Cell::Undefined(reason_singular()),
                        Cell::Undefined(reason_singular()),
                        Cell::Undefined(reason_singular()),
                    ),
                };
                vif_table.row(row_of(
                    data,
                    vec![
                        Cell::Words(label.clone()),
                        vif_cell,
                        tolerance_cell,
                        r2_cell,
                    ],
                ));
            }
            let diagnostics = match &blocked {
                Some(_) => None,
                None => condition(&data.x),
            };
            let components = data.predictor_names.len();
            for c in 0..components {
                let mut cells = vec![Cell::Number((c + 1) as f64)];
                match (&blocked, &diagnostics) {
                    (Some(reason), _) => {
                        cells.push(Cell::Undefined(reason.clone()));
                        cells.push(Cell::Undefined(reason.clone()));
                        for _ in 0..components {
                            cells.push(Cell::Undefined(reason.clone()));
                        }
                    }
                    (None, Some(diagnostics)) => {
                        cells.push(opt_cell(
                            Some(diagnostics.eigenvalues[c]),
                            &reason_singular(),
                        ));
                        cells.push(opt_cell(Some(diagnostics.indices[c]), &reason_collinear()));
                        for &proportion in &diagnostics.proportions[c] {
                            cells.push(opt_cell(Some(proportion), &reason_collinear()));
                        }
                    }
                    (None, None) => {
                        let reason = reason_constant();
                        cells.push(Cell::Undefined(reason.clone()));
                        cells.push(Cell::Undefined(reason.clone()));
                        for _ in 0..components {
                            cells.push(Cell::Undefined(reason.clone()));
                        }
                    }
                }
                condition_table.row(row_of(data, cells));
            }
        }
        result.push(vif_table.build());
        result.push(condition_table.build());
        Ok(result)
    }
}

/// Cells of one logit coefficient row (estimate, SE, z, p, CI, odds ratio).
fn logit_cells(
    data: &RegData,
    label: &Words,
    estimate: Option<f64>,
    se: Option<f64>,
    crit: f64,
    reason: &Words,
) -> Vec<Cell> {
    let z_value = match (estimate, se) {
        (Some(b), Some(s)) if s > 0.0 => Some(b / s),
        _ => None,
    };
    let p_value = z_value.map(p_z);
    let lower = match (estimate, se) {
        (Some(b), Some(s)) => Some(b - crit * s),
        _ => None,
    };
    let upper = match (estimate, se) {
        (Some(b), Some(s)) => Some(b + crit * s),
        _ => None,
    };
    let odds = estimate.filter(|b| b.is_finite()).map(libm::exp);
    row_of(
        data,
        vec![
            Cell::Words(label.clone()),
            opt_cell(estimate, reason),
            opt_cell(se, reason),
            opt_cell(z_value, reason),
            opt_cell(p_value, reason),
            opt_cell(lower, reason),
            opt_cell(upper, reason),
            opt_cell(odds, reason),
        ],
    )
}

/// Fills the summary cells of one logit group from its likelihoods.
fn logit_summary_cells(
    data: &RegData,
    loglik: Option<f64>,
    null_loglik: f64,
    parameters: usize,
    reason: &Words,
) -> Vec<Cell> {
    let aic_cell = loglik.map(|ll| aic(ll, parameters));
    let likelihood_ratio = loglik.map(|ll| 2.0 * (ll - null_loglik));
    vec![
        Cell::Number(data.used() as f64),
        Cell::Number(data.present.len() as f64),
        opt_cell(loglik, reason),
        opt_cell(Some(null_loglik), reason),
        opt_cell(aic_cell, reason),
        opt_cell(loglik.and_then(|ll| mcfadden(ll, null_loglik)), reason),
        opt_cell(likelihood_ratio, reason),
    ]
}

/// The sorted union of the present categories over all split groups.
fn category_union(groups_data: &[RegData]) -> Vec<usize> {
    let mut union: Vec<usize> = Vec::new();
    for data in groups_data {
        for &code in &data.present {
            if !union.contains(&code) {
                union.push(code);
            }
        }
    }
    union.sort_unstable();
    union
}

/// Appends the probability columns of the union categories to a builder.
fn probability_columns(
    mut probabilities: stat_report::TableBuilder,
    groups_data: &[RegData],
    union: &[usize],
) -> stat_report::TableBuilder {
    if let Some(first) = groups_data.first() {
        for (k, &global) in union.iter().enumerate() {
            let label = first.group_labels[global].clone();
            probabilities = probabilities.column(Column::num(&format!("p_{k}"), label, 4));
        }
    }
    probabilities
}

struct LogitBinaryMethod;

impl Method for LogitBinaryMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.reg.logit_binary",
            "Regresi logistik biner",
            "Binary logistic regression",
        )
        .with_description(
            "Regresi logistik biner untuk kategori terakhir variabel terikat \
             terhadap prediktor numerik tanpa intersep pada sisi prediktor: \
             koefisien dengan galat baku, statistik z, interval kepercayaan, \
             dan odds ratio.",
            "Binary logistic regression of the last response category on numeric \
             predictors with no predictor-side intercept: coefficients with \
             standard errors, z statistics, confidence intervals, and odds ratios.",
        )
        .with_profiles(&PROFILES)
        .with_slot(response_slot())
        .with_slot(numeric_slot(PREDICTORS, "Prediktor", "Predictors"))
        .with_option(level_option())
        .with_verification(
            VerificationLevel::Published,
            &[
                "R glm(am ~ disp + hp, mtcars, family = binomial) as printed: \
                 coefficients 1.40342, -0.09518, 0.12170 with standard errors \
                 1.36757, 0.04800, 0.06777; recomputed with statsmodels 0.15.0 (P-102); see docs/literature/reg.md",
            ],
        )
        .with_reference(nelder_wedderburn_1972())
        .with_reference(albert_anderson_1984())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_regression(cx, request, false, 2)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let mut result = result_of(self.descriptor());
        let groups_data = build_categorical(cx, &mut result, request)?;
        result.push(cases_table(cx, &groups_data));
        let crit = normal_crit(request);

        let mut coefficients = table(
            "coefficients",
            w("Koefisien", "Coefficients"),
            &scale_lead(cx),
        )
        .column(Column::text(
            "event",
            w("Kejadian yang dimodelkan", "Modelled event"),
        ))
        .column(Column::text("term", w("Istilah", "Term")))
        .column(Column::num("estimate", w("Taksiran", "Estimate"), 4))
        .column(Column::num("se", w("Galat baku", "Std. error"), 4))
        .column(Column::num("z", w("z", "z"), 4))
        .column(Column::p("p", w("p", "p")))
        .column(Column::num("lower", w("Batas bawah", "Lower bound"), 4))
        .column(Column::num("upper", w("Batas atas", "Upper bound"), 4))
        .column(Column::num("odds", w("Odds ratio", "Odds ratio"), 4));
        let mut summary = table("summary", w("Ringkasan", "Summary"), &scale_lead(cx))
            .column(Column::int("n", w("N", "N")))
            .column(Column::int("categories", w("Kategori", "Categories")))
            .column(Column::num(
                "loglik",
                w("Log-likelihood", "Log-likelihood"),
                4,
            ))
            .column(Column::num(
                "null_loglik",
                w("Loglik nol", "Null log-likelihood"),
                4,
            ))
            .column(Column::num("aic", w("AIC", "AIC"), 4))
            .column(Column::num("mcfadden", w("McFadden", "McFadden"), 4))
            .column(Column::num(
                "likelihood_ratio",
                w("Rasio likelihood", "Likelihood ratio"),
                4,
            ));
        let mut cases = table("cases_rows", w("Kasus", "Cases"), &scale_lead(cx))
            .column(Column::int("case", w("Kasus", "Case")))
            .column(Column::text("observed", w("Teramati", "Observed")))
            .column(Column::num(
                "fitted",
                w("Peluang taksiran", "Fitted probability"),
                4,
            ));

        for data in &groups_data {
            cx.check_cancelled()?;
            let blocked = data
                .pre_reason()
                .or_else(|| (data.present.len() != 2).then(reason_categories));
            let fit = match &blocked {
                Some(_) => None,
                None => {
                    let ones: Vec<f64> = data
                        .y
                        .iter()
                        .map(|&code| if code == 1.0 { 1.0 } else { 0.0 })
                        .collect();
                    logit_binary(&with_intercept(&data.x), &ones)
                }
            };
            let reason = blocked.clone().unwrap_or_else(reason_no_fit);
            let event_label = if data.present.len() >= 2 {
                data.present_label(1)
            } else {
                Words::same("")
            };
            let mut labels: Vec<Words> = vec![Words::same("(Intercept)")];
            labels.extend(data.predictor_labels.iter().cloned());
            for (j, label) in labels.iter().enumerate() {
                let (estimate, se) = match &fit {
                    Some(f) => (Some(f.beta[j]), f.se[j]),
                    None => (None, None),
                };
                let mut row = logit_cells(data, label, estimate, se, crit, &reason);
                row.insert(data.lead.len(), Cell::Words(event_label.clone()));
                coefficients.row(row);
            }
            let (loglik, null_loglik) = match (&fit, &blocked) {
                (Some(f), _) => (Some(f.loglik), f.null_loglik),
                (None, _) => (None, null_loglik_of(&data.codes, 2)),
            };
            let parameters = labels.len();
            summary.row(row_of(
                data,
                logit_summary_cells(data, loglik, null_loglik, parameters, &reason),
            ));
            for i in 0..data.used() {
                let observed = data.present_label(data.codes[i]);
                let fitted_cell = match &fit {
                    Some(f) => opt_cell(Some(f.fitted[i]), &reason),
                    None => Cell::Undefined(reason.clone()),
                };
                cases.row(row_of(
                    data,
                    vec![
                        Cell::Number(data.case_numbers[i] as f64),
                        Cell::Words(observed),
                        fitted_cell,
                    ],
                ));
            }
        }
        result.push(coefficients.build());
        result.push(summary.build());
        result.push(cases.build());
        Ok(result)
    }
}

/// The null log-likelihood of local `codes` with `classes` categories.
fn null_loglik_of(codes: &[usize], classes: usize) -> f64 {
    let counts: Vec<usize> = (0..classes)
        .map(|k| codes.iter().filter(|&&c| c == k).count())
        .collect();
    let n = codes.len() as f64;
    sum(&counts
        .iter()
        .map(|&count| {
            if count == 0 {
                0.0
            } else {
                count as f64 * libm::log(count as f64 / n)
            }
        })
        .collect::<Vec<_>>())
}

struct LogitMultinomialMethod;

impl Method for LogitMultinomialMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.reg.logit_multinomial",
            "Regresi logistik multinomial",
            "Multinomial logistic regression",
        )
        .with_description(
            "Regresi logistik multinomial dengan kategori pertama yang teramati \
             sebagai referensi: satu himpunan koefisien per kategori lainnya \
             beserta peluang taksiran setiap kasus.",
            "Multinomial logistic regression with the first observed category as \
             reference: one coefficient set per remaining category, with the \
             fitted probability of every case.",
        )
        .with_profiles(&PROFILES)
        .with_slot(response_slot())
        .with_slot(numeric_slot(PREDICTORS, "Prediktor", "Predictors"))
        .with_option(level_option())
        .with_verification(
            VerificationLevel::ReferenceImpl,
            &[
                "statsmodels MNLogit on a recorded three-class fixture compared \
                 coefficient by coefficient; see docs/literature/reg.md",
            ],
        )
        .with_reference(nelder_wedderburn_1972())
        .with_reference(albert_anderson_1984())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_regression(cx, request, false, usize::MAX)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let mut result = result_of(self.descriptor());
        let groups_data = build_categorical(cx, &mut result, request)?;
        result.push(cases_table(cx, &groups_data));
        let crit = normal_crit(request);

        let mut coefficients = table(
            "coefficients",
            w("Koefisien", "Coefficients"),
            &scale_lead(cx),
        )
        .column(Column::text("category", w("Kategori", "Category")))
        .column(Column::text("term", w("Istilah", "Term")))
        .column(Column::num("estimate", w("Taksiran", "Estimate"), 4))
        .column(Column::num("se", w("Galat baku", "Std. error"), 4))
        .column(Column::num("z", w("z", "z"), 4))
        .column(Column::p("p", w("p", "p")))
        .column(Column::num("lower", w("Batas bawah", "Lower bound"), 4))
        .column(Column::num("upper", w("Batas atas", "Upper bound"), 4))
        .column(Column::num("odds", w("Odds ratio", "Odds ratio"), 4));
        let mut summary = table("summary", w("Ringkasan", "Summary"), &scale_lead(cx))
            .column(Column::int("n", w("N", "N")))
            .column(Column::int("categories", w("Kategori", "Categories")))
            .column(Column::num(
                "loglik",
                w("Log-likelihood", "Log-likelihood"),
                4,
            ))
            .column(Column::num(
                "null_loglik",
                w("Loglik nol", "Null log-likelihood"),
                4,
            ))
            .column(Column::num("aic", w("AIC", "AIC"), 4))
            .column(Column::num("mcfadden", w("McFadden", "McFadden"), 4))
            .column(Column::num(
                "likelihood_ratio",
                w("Rasio likelihood", "Likelihood ratio"),
                4,
            ));
        let mut probabilities = table(
            "probabilities",
            w("Peluang taksiran", "Fitted probabilities"),
            &scale_lead(cx),
        )
        .column(Column::int("case", w("Kasus", "Case")))
        .column(Column::text("observed", w("Teramati", "Observed")));
        let union = category_union(&groups_data);
        probabilities = probability_columns(probabilities, &groups_data, &union);

        for data in &groups_data {
            cx.check_cancelled()?;
            let blocked = data
                .pre_reason()
                .or_else(|| (data.present.len() < 3).then(reason_categories));
            let fit = match &blocked {
                Some(_) => None,
                None => {
                    logit_multinomial(&with_intercept(&data.x), &data.codes, data.present.len())
                }
            };
            let reason = blocked.clone().unwrap_or_else(reason_no_fit);
            let mut labels: Vec<Words> = vec![Words::same("(Intercept)")];
            labels.extend(data.predictor_labels.iter().cloned());
            let terms = labels.len();
            for class in 1..data.present.len() {
                let category_label = data.present_label(class);
                for (j, label) in labels.iter().enumerate() {
                    let (estimate, se) = match &fit {
                        Some(f) => (Some(f.beta[class - 1][j]), f.se[class - 1][j]),
                        None => (None, None),
                    };
                    let mut row = logit_cells(data, label, estimate, se, crit, &reason);
                    row.insert(data.lead.len(), Cell::Words(category_label.clone()));
                    coefficients.row(row);
                }
            }
            let (loglik, null_loglik) = match &fit {
                Some(f) => (Some(f.loglik), f.null_loglik),
                None => (None, null_loglik_of(&data.codes, data.present.len())),
            };
            let parameters = terms * data.present.len().saturating_sub(1);
            summary.row(row_of(
                data,
                logit_summary_cells(data, loglik, null_loglik, parameters, &reason),
            ));
            for i in 0..data.used() {
                let observed = data.present_label(data.codes[i]);
                let mut cells = vec![
                    Cell::Number(data.case_numbers[i] as f64),
                    Cell::Words(observed),
                ];
                for &global in &union {
                    let cell = match data.present.iter().position(|&g| g == global) {
                        Some(local) => match &fit {
                            Some(f) => opt_cell(Some(f.probs[i][local]), &reason),
                            None => Cell::Undefined(reason.clone()),
                        },
                        None => Cell::Undefined(reason_not_present()),
                    };
                    cells.push(cell);
                }
                probabilities.row(row_of(data, cells));
            }
        }
        result.push(coefficients.build());
        result.push(summary.build());
        result.push(probabilities.build());
        Ok(result)
    }
}

struct OrdinalMethod;

impl Method for OrdinalMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.reg.ordinal",
            "Regresi ordinal",
            "Ordinal regression",
        )
        .with_description(
            "Regresi logistik ordinal dengan odds proporsional: logit P(Y <= j) \
             = theta_j - x'b dengan ambang berurutan, satu himpunan koefisien \
             prediktor, dan peluang taksiran setiap kasus.",
            "Proportional-odds ordinal logistic regression: logit P(Y <= j) = \
             theta_j - x'b with increasing thresholds, one predictor coefficient \
             set, and the fitted probability of every case.",
        )
        .with_profiles(&PROFILES)
        .with_slot(response_slot())
        .with_slot(numeric_slot(PREDICTORS, "Prediktor", "Predictors"))
        .with_option(level_option())
        .with_verification(
            VerificationLevel::ReferenceImpl,
            &["Independent Newton fit on a recorded three-class fixture \
                 cross-checked against statsmodels OrderedModel (identical \
                 log-likelihood); see docs/literature/reg.md"],
        )
        .with_reference(mccullagh_1980())
        .with_reference(albert_anderson_1984())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_regression(cx, request, false, usize::MAX)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let mut result = result_of(self.descriptor());
        let groups_data = build_categorical(cx, &mut result, request)?;
        result.push(cases_table(cx, &groups_data));
        let crit = normal_crit(request);

        let mut coefficients = table(
            "coefficients",
            w("Koefisien", "Coefficients"),
            &scale_lead(cx),
        )
        .column(Column::text("term", w("Istilah", "Term")))
        .column(Column::num("estimate", w("Taksiran", "Estimate"), 4))
        .column(Column::num("se", w("Galat baku", "Std. error"), 4))
        .column(Column::num("z", w("z", "z"), 4))
        .column(Column::p("p", w("p", "p")))
        .column(Column::num("lower", w("Batas bawah", "Lower bound"), 4))
        .column(Column::num("upper", w("Batas atas", "Upper bound"), 4))
        .column(Column::num("odds", w("Odds ratio", "Odds ratio"), 4));
        let mut thresholds = table("thresholds", w("Ambang", "Thresholds"), &scale_lead(cx))
            .column(Column::text("boundary", w("Batas", "Boundary")))
            .column(Column::num("estimate", w("Taksiran", "Estimate"), 4))
            .column(Column::num("se", w("Galat baku", "Std. error"), 4));
        let mut summary = table("summary", w("Ringkasan", "Summary"), &scale_lead(cx))
            .column(Column::int("n", w("N", "N")))
            .column(Column::int("categories", w("Kategori", "Categories")))
            .column(Column::num(
                "loglik",
                w("Log-likelihood", "Log-likelihood"),
                4,
            ))
            .column(Column::num(
                "null_loglik",
                w("Loglik nol", "Null log-likelihood"),
                4,
            ))
            .column(Column::num("aic", w("AIC", "AIC"), 4))
            .column(Column::num("mcfadden", w("McFadden", "McFadden"), 4))
            .column(Column::num(
                "likelihood_ratio",
                w("Rasio likelihood", "Likelihood ratio"),
                4,
            ));
        let mut probabilities = table(
            "probabilities",
            w("Peluang taksiran", "Fitted probabilities"),
            &scale_lead(cx),
        )
        .column(Column::int("case", w("Kasus", "Case")))
        .column(Column::text("observed", w("Teramati", "Observed")));
        let union = category_union(&groups_data);
        probabilities = probability_columns(probabilities, &groups_data, &union);

        for data in &groups_data {
            cx.check_cancelled()?;
            let blocked = data
                .pre_reason()
                .or_else(|| (data.present.len() < 3).then(reason_categories));
            let fit = match &blocked {
                Some(_) => None,
                None => ordinal_logit(&data.x, &data.codes, data.present.len()),
            };
            let reason = blocked.clone().unwrap_or_else(reason_no_fit);
            for (j, label) in data.predictor_labels.iter().enumerate() {
                let (estimate, se) = match &fit {
                    Some(f) => (Some(f.beta[j]), f.se_beta[j]),
                    None => (None, None),
                };
                coefficients.row(logit_cells(data, label, estimate, se, crit, &reason));
            }
            for j in 0..data.present.len().saturating_sub(1) {
                let lower_label = data.present_label(j);
                let upper_label = data.present_label(j + 1);
                let boundary = Words::new(
                    format!("{} / {}", lower_label.id, upper_label.id),
                    format!("{} / {}", lower_label.en, upper_label.en),
                );
                let (estimate, se) = match &fit {
                    Some(f) => (Some(f.thresholds[j]), f.se_thresholds[j]),
                    None => (None, None),
                };
                thresholds.row(row_of(
                    data,
                    vec![
                        Cell::Words(boundary),
                        opt_cell(estimate, &reason),
                        opt_cell(se, &reason),
                    ],
                ));
            }
            let (loglik, null_loglik) = match &fit {
                Some(f) => (Some(f.loglik), f.null_loglik),
                None => (None, null_loglik_of(&data.codes, data.present.len())),
            };
            let parameters = data.predictor_labels.len() + data.present.len().saturating_sub(1);
            summary.row(row_of(
                data,
                logit_summary_cells(data, loglik, null_loglik, parameters, &reason),
            ));
            for i in 0..data.used() {
                let observed = data.present_label(data.codes[i]);
                let mut cells = vec![
                    Cell::Number(data.case_numbers[i] as f64),
                    Cell::Words(observed),
                ];
                for &global in &union {
                    let cell = match data.present.iter().position(|&g| g == global) {
                        Some(local) => match &fit {
                            Some(f) => opt_cell(Some(f.probs[i][local]), &reason),
                            None => Cell::Undefined(reason.clone()),
                        },
                        None => Cell::Undefined(reason_not_present()),
                    };
                    cells.push(cell);
                }
                probabilities.row(row_of(data, cells));
            }
        }
        result.push(coefficients.build());
        result.push(thresholds.build());
        result.push(summary.build());
        result.push(probabilities.build());
        Ok(result)
    }
}
