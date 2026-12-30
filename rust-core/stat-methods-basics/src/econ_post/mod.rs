//! `econ.post`: postestimation — Wald tests of coefficient
//! restrictions, linear and nonlinear combinations of coefficients,
//! likelihood-ratio tests, and information criteria. Each method
//! refits the underlying model internally.
//! Specification: `docs/literature/econ-post.md`.

use std::collections::HashMap;

use stat_contract::{
    EngineError, ErrorCode, MethodDescriptor, MethodRequest, MethodResult, OptionSpec, Profile,
    ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_linalg::Matrix;
use stat_math::distribution::{ChiSquared, Continuous, FisherF};
use stat_report::{Cell, Column, TableBuilder, Words};

use crate::descriptives::table;
use crate::econ_micro::probit_fit;
use crate::frame::{check_numeric, numeric_slot, result_of, w};
use crate::glm::poisson;
use crate::reg::coefficients::{cross_weighted, logit_binary, ols};
use crate::reg::{
    RegData, build_numeric, intercept_option_spec, opt_cell, p_z, reason_df, reason_singular,
    row_of, scale_lead, validate_regression,
};

const PROFILES: [Profile; 3] = [Profile::Neutral, Profile::Spss, Profile::Stata];
const TERMS: &str = "terms";
const PREDICTORS: &str = "predictors";

/// Error for an invalid option value or inconsistent specification.
fn err_invalid(id: &str, en: &str) -> EngineError {
    EngineError::new(ErrorCode::InvalidRequest, id.to_string(), en.to_string())
}

#[derive(Clone, Copy, PartialEq)]
enum ModelKind {
    Ols,
    Logit,
    Probit,
    Poisson,
}

fn parse_kind(s: &str) -> Option<ModelKind> {
    match s {
        "ols" => Some(ModelKind::Ols),
        "logit" => Some(ModelKind::Logit),
        "probit" => Some(ModelKind::Probit),
        "poisson" => Some(ModelKind::Poisson),
        _ => None,
    }
}

/// A fitted model: parameters, full covariance, log-likelihood, and
/// (OLS only) the residual sum of squares.
struct PostFit {
    beta: Vec<f64>,
    cov: Matrix,
    loglik: f64,
    rss: Option<f64>,
}

fn fit_post(x: &Matrix, y: &[f64], kind: ModelKind) -> Option<PostFit> {
    let k = x.columns();
    match kind {
        ModelKind::Ols => {
            let fit = ols(x, y)?;
            if fit.beta.iter().any(|b| b.is_none()) {
                return None;
            }
            let beta: Vec<f64> = fit.beta.iter().map(|b| b.unwrap_or(0.0)).collect();
            let sigma2 = fit.sigma2?;
            let mut cov = Matrix::zeros(k, k);
            for i in 0..k {
                for j in 0..k {
                    cov[(i, j)] = sigma2 * fit.inverse[(i, j)];
                }
            }
            let n = y.len() as f64;
            if !matches!(
                fit.rss.partial_cmp(&0.0),
                Some(core::cmp::Ordering::Greater)
            ) {
                return None;
            }
            let loglik = -0.5
                * n
                * (libm::log(2.0 * core::f64::consts::PI) + libm::log(fit.rss / n) + 1.0);
            Some(PostFit {
                beta,
                cov,
                loglik,
                rss: Some(fit.rss),
            })
        }
        ModelKind::Logit => {
            let fit = logit_binary(x, y)?;
            let weights: Vec<f64> = fit.fitted.iter().map(|&p| p * (1.0 - p)).collect();
            let cov = crate::econ_micro::invert_spd(&cross_weighted(x, &weights))?;
            Some(PostFit {
                beta: fit.beta,
                cov,
                loglik: fit.loglik,
                rss: None,
            })
        }
        ModelKind::Probit => {
            let fit = probit_fit(x, y)?;
            let cov = crate::econ_micro::invert_spd(&fit.info)?;
            Some(PostFit {
                beta: fit.beta,
                cov,
                loglik: fit.loglik,
                rss: None,
            })
        }
        ModelKind::Poisson => {
            let fit = poisson(x, y)?;
            let cov = crate::econ_micro::invert_spd(&cross_weighted(x, &fit.fitted))?;
            Some(PostFit {
                beta: fit.beta,
                cov,
                loglik: fit.loglik,
                rss: None,
            })
        }
    }
}

/// Standard error from a covariance diagonal entry.
fn se_of(cov: &Matrix, j: usize) -> Option<f64> {
    let v = cov[(j, j)];
    if v > 0.0 && v.is_finite() {
        Some(v.sqrt())
    } else {
        None
    }
}

/// `(statistic, p)` from an estimate/SE pair.
fn z_p(estimate: Option<f64>, se: Option<f64>) -> (Option<f64>, Option<f64>) {
    match (estimate, se) {
        (Some(b), Some(s)) if s > 0.0 => {
            let z = b / s;
            (Some(z), Some(p_z(z)))
        }
        _ => (None, None),
    }
}

fn coefficients_table(cx: &RunCx<'_>) -> TableBuilder {
    table("coefficients", w("Koefisien", "Coefficients"), &scale_lead(cx))
        .column(Column::text("term", w("Istilah", "Term")))
        .column(Column::num("estimate", w("Taksiran", "Estimate"), 10))
        .column(Column::num("se", w("Galat baku", "Std. error"), 10))
        .column(Column::num("z", w("z", "z"), 10))
        .column(Column::p("p", w("nilai-p", "p-value")))
}

fn push_coefficients(
    builder: &mut TableBuilder,
    data: &RegData,
    fit: &Option<PostFit>,
    reason: &Words,
) {
    for j in 0..data.term_labels.len() {
        let (beta, se) = match fit {
            Some(f) => (Some(f.beta[j]), se_of(&f.cov, j)),
            None => (None, None),
        };
        let (z, p) = z_p(beta, se);
        builder.row(row_of(
            data,
            vec![
                Cell::Words(data.term_labels[j].clone()),
                opt_cell(beta, reason),
                opt_cell(se, &reason_singular()),
                opt_cell(z, &reason_singular()),
                opt_cell(p, &reason_singular()),
            ],
        ));
    }
}

fn summary_table(cx: &RunCx<'_>) -> TableBuilder {
    table("summary", w("Ringkasan", "Summary"), &scale_lead(cx))
        .column(Column::text("statistic", w("Statistik", "Statistic")))
        .column(Column::num("value", w("Nilai", "Value"), 10))
}

fn push_summary(builder: &mut TableBuilder, data: &RegData, stats: &[(&str, Option<f64>)]) {
    for &(key, val) in stats {
        builder.row(row_of(
            data,
            vec![
                Cell::Words(Words::same(key)),
                opt_cell(val, &reason_df()),
            ],
        ));
    }
}

fn combination_table(cx: &RunCx<'_>) -> TableBuilder {
    table("combination", w("Kombinasi", "Combination"), &scale_lead(cx))
        .column(Column::text("statistic", w("Statistik", "Statistic")))
        .column(Column::num("estimate", w("Taksiran", "Estimate"), 10))
        .column(Column::num("se", w("Galat baku", "Std. error"), 10))
        .column(Column::num("z", w("z", "z"), 10))
        .column(Column::p("p", w("nilai-p", "p-value")))
}

fn push_combination(
    builder: &mut TableBuilder,
    data: &RegData,
    estimate: Option<f64>,
    se: Option<f64>,
    reason: &Words,
) {
    let (z, p) = z_p(estimate, se);
    builder.row(row_of(
        data,
        vec![
            Cell::Words(Words::same("combination")),
            opt_cell(estimate, reason),
            opt_cell(se, &reason_singular()),
            opt_cell(z, &reason_singular()),
            opt_cell(p, &reason_singular()),
        ],
    ));
}

/// Descriptor helper shared by the postestimation methods.
fn base_descriptor(mid: &str, id_title: &str, en_title: &str) -> MethodDescriptor {
    MethodDescriptor::new(mid, id_title, en_title).with_profiles(&PROFILES)
}

fn model_option() -> OptionSpec {
    OptionSpec::choice(
        "model",
        "Model",
        "Model",
        &["ols", "logit", "probit", "poisson"],
        "ols",
    )
}

fn common_slots() -> Vec<stat_contract::Slot> {
    vec![
        crate::reg::response_slot(),
        numeric_slot(PREDICTORS, "Prediktor", "Predictors"),
    ]
}

fn terms_slot() -> stat_contract::Slot {
    numeric_slot(TERMS, "Istilah uji", "Test terms")
}

fn parse_model(request: &MethodRequest) -> ModelKind {
    parse_kind(request.option_str("model").unwrap_or("ols")).unwrap_or(ModelKind::Ols)
}

fn validate_post(
    cx: &ValidateCx<'_>,
    request: &MethodRequest,
    with_terms: bool,
) -> ValidationReport {
    let mut report = validate_regression(cx, request, true, usize::MAX);
    if with_terms {
        report.merge(check_numeric(cx, request.role(TERMS), TERMS));
    }
    report
}

/// Design-column indices of the `terms` names; `None` when a term is
/// not among the predictors.
fn term_columns(data: &RegData, terms: &[String]) -> Option<Vec<usize>> {
    let offset = usize::from(data.has_intercept);
    let mut cols = Vec::with_capacity(terms.len());
    for term in terms {
        let pos = data.predictor_names.iter().position(|name| name == term)?;
        cols.push(pos + offset);
    }
    Some(cols)
}

/// Guard for binary-response models, mirroring `econ.micro.margins`.
fn check_binary(data: &RegData, kind: ModelKind) -> Result<(), EngineError> {
    if matches!(kind, ModelKind::Logit | ModelKind::Probit)
        && !data.y.iter().all(|&v| v == 0.0 || v == 1.0)
    {
        return Err(err_invalid(
            "Respons biner diperlukan untuk model logit/probit.",
            "A binary response is required for the logit/probit model.",
        ));
    }
    Ok(())
}

fn wald_1943() -> stat_contract::Reference {
    crate::reg::reference(
        "wald_1943",
        "Wald, A. (1943). Tests of statistical hypotheses concerning several parameters when the number of observations is large. Transactions of the American Mathematical Society, 54, 426.",
        "10.1090/S0002-9947-1943-0012401-3",
        "Uji Wald atas restriksi koefisien.",
        "The Wald test of coefficient restrictions.",
    )
}

fn wilks_1938() -> stat_contract::Reference {
    crate::reg::reference(
        "wilks_1938",
        "Wilks, S. S. (1938). The large-sample distribution of the likelihood ratio for testing composite hypotheses. The Annals of Mathematical Statistics, 9, 60.",
        "10.1214/aoms/1177732360",
        "Uji rasio likelihood terhadap model terbatas.",
        "The likelihood-ratio test against the restricted model.",
    )
}

fn oehlert_1992() -> stat_contract::Reference {
    crate::reg::reference(
        "oehlert_1992",
        "Oehlert, G. W. (1992). A note on the delta method. The American Statistician, 46, 27.",
        "10.1080/00031305.1992.10475842",
        "Metode delta untuk kombinasi taklinear koefisien.",
        "The delta method for nonlinear coefficient combinations.",
    )
}

fn akaike_1974() -> stat_contract::Reference {
    crate::reg::reference(
        "akaike_1974",
        "Akaike, H. (1974). A new look at the statistical model identification. IEEE Transactions on Automatic Control, 19, 716.",
        "10.1109/TAC.1974.1100705",
        "Kriteria informasi Akaike.",
        "The Akaike information criterion.",
    )
}

fn schwarz_1978() -> stat_contract::Reference {
    crate::reg::reference(
        "schwarz_1978",
        "Schwarz, G. (1978). Estimating the dimension of a model. The Annals of Statistics, 6, 461.",
        "10.1214/aos/1176344136",
        "Kriteria Bayesian Schwarz.",
        "The Schwarz Bayesian criterion.",
    )
}

// ---------------------------------------------------------------------
// Wald test
// ---------------------------------------------------------------------

struct WaldMethod;

impl Method for WaldMethod {
    fn descriptor(&self) -> MethodDescriptor {
        let mut d = base_descriptor("econ.post.wald_test", "Uji Wald", "Wald test")
            .with_description(
                "Uji Wald bahwa koefisien kolom istilah semuanya nol: F untuk OLS, kai-kuadrat untuk model likelihood.",
                "Wald test that the coefficients of the terms columns are all zero: F for OLS, chi-squared for likelihood models.",
            )
            .with_verification(
                VerificationLevel::Published,
                &["statsmodels wald_test on anchor (n=400): OLS F(2,396)=37.27400804 for a=b=0, logit chi2(2)=45.61668919; see docs/literature/econ-post.md"],
            )
            .with_reference(wald_1943());
        for slot in common_slots() {
            d = d.with_slot(slot);
        }
        d = d.with_slot(terms_slot())
            .with_option(intercept_option_spec())
            .with_option(model_option());
        d
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_post(cx, request, true)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let kind = parse_model(request);
        let terms = request.role(TERMS).to_vec();
        let mut result = result_of(self.descriptor());
        let groups_data = build_numeric(cx, &mut result, request)?;
        let mut coefficients = coefficients_table(cx);
        let mut wald_tbl = table("wald_test", w("Uji Wald", "Wald test"), &scale_lead(cx))
            .column(Column::num("statistic", w("Statistik", "Statistic"), 10))
            .column(Column::int("df_num", w("db pembilang", "Numerator df")))
            .column(Column::int("df_den", w("db penyebut", "Denominator df")))
            .column(Column::p("p", w("nilai-p", "p-value")));
        for data in &groups_data {
            cx.check_cancelled()?;
            let blocked = data.pre_reason();
            if blocked.is_none() {
            check_binary(data, kind)?;
            }
            let fit = match &blocked {
                Some(_) => None,
                None => fit_post(&data.x, &data.y, kind),
            };
            let reason = blocked.clone().unwrap_or_else(reason_singular);
            push_coefficients(&mut coefficients, data, &fit, &reason);
            let cols = term_columns(data, &terms);
            let (stat, dfn, dfd, pv) = match (&fit, &cols) {
                (Some(f), Some(cols)) if !cols.is_empty() => {
                    wald_statistic(f, cols, kind, data.used())
                }
                _ => (None, None, None, None),
            };
            wald_tbl.row(row_of(
                data,
                vec![
                    opt_cell(stat, &reason),
                    opt_cell(dfn, &reason),
                    opt_cell(dfd, &reason),
                    opt_cell(pv, &reason),
                ],
            ));
        }
        result.push(coefficients.build());
        result.push(wald_tbl.build());
        Ok(result)
    }
}

fn wald_statistic(
    fit: &PostFit,
    cols: &[usize],
    kind: ModelKind,
    n: usize,
) -> (Option<f64>, Option<f64>, Option<f64>, Option<f64>) {
    let q = cols.len();
    let k = fit.beta.len();
    let mut sub = Matrix::zeros(q, q);
    for (a, &ca) in cols.iter().enumerate() {
        for (b, &cb) in cols.iter().enumerate() {
            sub[(a, b)] = fit.cov[(ca, cb)];
        }
    }
    let inv = match crate::econ_micro::invert_spd(&sub) {
        Some(m) => m,
        None => return (None, None, None, None),
    };
    let mut w = 0.0;
    for (a, &ca) in cols.iter().enumerate() {
        for (b, &cb) in cols.iter().enumerate() {
            w += fit.beta[ca] * inv[(a, b)] * fit.beta[cb];
        }
    }
    if !matches!(
        w.partial_cmp(&0.0),
        Some(core::cmp::Ordering::Greater | core::cmp::Ordering::Equal)
    ) || !w.is_finite()
    {
        return (None, None, None, None);
    }
    if kind == ModelKind::Ols {
        let df_den = n.saturating_sub(k);
        if df_den == 0 {
            return (None, None, None, None);
        }
        let f = w / q as f64;
        let p = FisherF::new(q as f64, df_den as f64).map_or(f64::NAN, |law| law.sf(f));
        (Some(f), Some(q as f64), Some(df_den as f64), Some(p))
    } else {
        let p = ChiSquared::new(q as f64).map_or(f64::NAN, |law| law.sf(w));
        (Some(w), Some(q as f64), Some(q as f64), Some(p))
    }
}

// ---------------------------------------------------------------------
// lincom
// ---------------------------------------------------------------------

fn parse_weights(
    request: &MethodRequest,
    terms: &[String],
) -> Result<(f64, Vec<f64>), EngineError> {
    let intercept_weight = request.option_f64("intercept_weight").unwrap_or(0.0);
    let raw = request.option_str("weights").unwrap_or("").trim();
    if raw.is_empty() {
        return Ok((intercept_weight, vec![1.0; terms.len()]));
    }
    let mut weights = Vec::with_capacity(terms.len());
    for part in raw.split(',') {
        let part = part.trim();
        match part.parse::<f64>() {
            Ok(v) if v.is_finite() => weights.push(v),
            _ => {
                return Err(err_invalid(
                    "Bobot harus berupa daftar angka yang dipisahkan koma.",
                    "Weights must be a comma-separated list of numbers.",
                ));
            }
        }
    }
    if weights.len() != terms.len() {
        return Err(err_invalid(
            "Jumlah bobot harus sama dengan jumlah istilah.",
            "The number of weights must equal the number of terms.",
        ));
    }
    Ok((intercept_weight, weights))
}

struct LincomMethod;

impl Method for LincomMethod {
    fn descriptor(&self) -> MethodDescriptor {
        let mut d = base_descriptor(
            "econ.post.lincom",
            "Kombinasi linear koefisien",
            "Linear combination of coefficients",
        )
        .with_description(
            "Kombinasi linear taksiran koefisien dengan bobot pilihan dan galat baku metode delta.",
            "A weighted linear combination of coefficient estimates with delta-method standard error.",
        )
        .with_verification(
            VerificationLevel::Published,
            &["Manual w'b on statsmodels OLS/logit anchors (n=400): OLS 0.5*const+2a-b = 0.70210972 (SE 0.10696562); logit a-d = 0.07136587 (SE 0.24088325); see docs/literature/econ-post.md"],
        )
        .with_reference(wald_1943());
        for slot in common_slots() {
            d = d.with_slot(slot);
        }
        d = d.with_slot(terms_slot())
            .with_option(intercept_option_spec())
            .with_option(model_option())
            .with_option(OptionSpec::text(
                "weights",
                "Bobot",
                "Weights",
                "",
            ))
            .with_option(OptionSpec::float(
                "intercept_weight",
                "Bobot intersep",
                "Intercept weight",
                0.0,
            ));
        d
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_post(cx, request, true)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let kind = parse_model(request);
        let terms = request.role(TERMS).to_vec();
        let (intercept_weight, weights) = parse_weights(request, &terms)?;
        let mut result = result_of(self.descriptor());
        let groups_data = build_numeric(cx, &mut result, request)?;
        let mut coefficients = coefficients_table(cx);
        let mut combination = combination_table(cx);
        let mut summary = summary_table(cx);
        for data in &groups_data {
            cx.check_cancelled()?;
            let blocked = data.pre_reason();
            if blocked.is_none() {
            check_binary(data, kind)?;
            }
            let fit = match &blocked {
                Some(_) => None,
                None => fit_post(&data.x, &data.y, kind),
            };
            let reason = blocked.clone().unwrap_or_else(reason_singular);
            push_coefficients(&mut coefficients, data, &fit, &reason);
            let cols = term_columns(data, &terms);
            let (est, se) = match (&fit, &cols) {
                (Some(f), Some(cols)) => {
                    lincom_value(f, cols, &weights, intercept_weight, data.has_intercept)
                }
                _ => (None, None),
            };
            push_combination(&mut combination, data, est, se, &reason);
            push_summary(
                &mut summary,
                data,
                &[
                    ("n", Some(data.used() as f64)),
                    ("parameters", Some(data.term_labels.len() as f64)),
                ],
            );
        }
        result.push(coefficients.build());
        result.push(combination.build());
        result.push(summary.build());
        Ok(result)
    }
}

fn lincom_value(
    fit: &PostFit,
    cols: &[usize],
    weights: &[f64],
    intercept_weight: f64,
    has_intercept: bool,
) -> (Option<f64>, Option<f64>) {
    let k = fit.beta.len();
    let mut w = vec![0.0; k];
    if intercept_weight != 0.0 {
        if !has_intercept {
            return (None, None);
        }
        w[0] = intercept_weight;
    }
    for (pos, &col) in cols.iter().enumerate() {
        w[col] = weights[pos];
    }
    let est: f64 = w.iter().zip(&fit.beta).map(|(&a, &b)| a * b).sum();
    let mut var = 0.0;
    for i in 0..k {
        for j in 0..k {
            var += w[i] * fit.cov[(i, j)] * w[j];
        }
    }
    if var > 0.0 && var.is_finite() && est.is_finite() {
        (Some(est), Some(var.sqrt()))
    } else {
        (None, None)
    }
}

// ---------------------------------------------------------------------
// nlcom (expression parser + delta method)
// ---------------------------------------------------------------------

#[derive(Clone, Debug)]
enum Tok {
    Num(f64),
    Ident(String),
    Sym(char),
}

fn lex(expr: &str) -> Result<Vec<Tok>, EngineError> {
    let chars: Vec<char> = expr.chars().collect();
    let mut toks = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
        } else if c.is_ascii_digit() || c == '.' {
            let start = i;
            let mut seen_dot = false;
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                if chars[i] == '.' {
                    if seen_dot {
                        break;
                    }
                    seen_dot = true;
                }
                i += 1;
            }
            // exponent
            if i < chars.len() && (chars[i] == 'e' || chars[i] == 'E') {
                let mut j = i + 1;
                if j < chars.len() && (chars[j] == '+' || chars[j] == '-') {
                    j += 1;
                }
                if j < chars.len() && chars[j].is_ascii_digit() {
                    i = j;
                    while i < chars.len() && chars[i].is_ascii_digit() {
                        i += 1;
                    }
                }
            }
            let text: String = chars[start..i].iter().collect();
            match text.parse::<f64>() {
                Ok(v) => toks.push(Tok::Num(v)),
                Err(_) => {
                    return Err(err_invalid(
                        "Angka tidak valid dalam ekspresi.",
                        "Invalid number in the expression.",
                    ));
                }
            }
        } else if c.is_ascii_alphabetic() || c == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            toks.push(Tok::Ident(chars[start..i].iter().collect()));
        } else if "+-*/^()".contains(c) {
            toks.push(Tok::Sym(c));
            i += 1;
        } else {
            return Err(err_invalid(
                "Karakter tidak valid dalam ekspresi.",
                "Invalid character in the expression.",
            ));
        }
    }
    Ok(toks)
}

#[derive(Clone, Copy, Debug)]
enum Func {
    Exp,
    Log,
    Sqrt,
    Abs,
}

#[derive(Clone, Debug)]
enum Expr {
    Num(f64),
    Var(usize),
    Neg(Box<Expr>),
    Bin(char, Box<Expr>, Box<Expr>),
    Func(Func, Box<Expr>),
}

struct ExprParser<'a> {
    toks: &'a [Tok],
    pos: usize,
    vars: &'a HashMap<String, usize>,
}

impl ExprParser<'_> {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos)
    }

    fn err(&self) -> EngineError {
        err_invalid(
            "Ekspresi tidak valid.",
            "The expression is invalid.",
        )
    }

    fn parse_expr(&mut self) -> Result<Expr, EngineError> {
        let mut lhs = self.parse_term()?;
        loop {
            match self.peek() {
                Some(Tok::Sym('+')) => {
                    self.pos += 1;
                    let rhs = self.parse_term()?;
                    lhs = Expr::Bin('+', Box::new(lhs), Box::new(rhs));
                }
                Some(Tok::Sym('-')) => {
                    self.pos += 1;
                    let rhs = self.parse_term()?;
                    lhs = Expr::Bin('-', Box::new(lhs), Box::new(rhs));
                }
                _ => return Ok(lhs),
            }
        }
    }

    fn parse_term(&mut self) -> Result<Expr, EngineError> {
        let mut lhs = self.parse_factor()?;
        loop {
            match self.peek() {
                Some(Tok::Sym('*')) => {
                    self.pos += 1;
                    let rhs = self.parse_factor()?;
                    lhs = Expr::Bin('*', Box::new(lhs), Box::new(rhs));
                }
                Some(Tok::Sym('/')) => {
                    self.pos += 1;
                    let rhs = self.parse_factor()?;
                    lhs = Expr::Bin('/', Box::new(lhs), Box::new(rhs));
                }
                _ => return Ok(lhs),
            }
        }
    }

    fn parse_factor(&mut self) -> Result<Expr, EngineError> {
        let base = self.parse_unary()?;
        if matches!(self.peek(), Some(Tok::Sym('^'))) {
            self.pos += 1;
            let exp = self.parse_factor()?;
            return Ok(Expr::Bin('^', Box::new(base), Box::new(exp)));
        }
        Ok(base)
    }

    fn parse_unary(&mut self) -> Result<Expr, EngineError> {
        match self.peek() {
            Some(Tok::Sym('-')) => {
                self.pos += 1;
                Ok(Expr::Neg(Box::new(self.parse_unary()?)))
            }
            Some(Tok::Sym('+')) => {
                self.pos += 1;
                self.parse_unary()
            }
            _ => self.parse_atom(),
        }
    }

    fn parse_atom(&mut self) -> Result<Expr, EngineError> {
        match self.peek().cloned() {
            Some(Tok::Num(v)) => {
                self.pos += 1;
                Ok(Expr::Num(v))
            }
            Some(Tok::Sym('(')) => {
                self.pos += 1;
                let inner = self.parse_expr()?;
                if matches!(self.peek(), Some(Tok::Sym(')'))) {
                    self.pos += 1;
                    Ok(inner)
                } else {
                    Err(self.err())
                }
            }
            Some(Tok::Ident(name)) => {
                self.pos += 1;
                if matches!(self.peek(), Some(Tok::Sym('('))) {
                    let func = match name.as_str() {
                        "exp" => Func::Exp,
                        "log" => Func::Log,
                        "sqrt" => Func::Sqrt,
                        "abs" => Func::Abs,
                        _ => return Err(self.err()),
                    };
                    self.pos += 1;
                    let arg = self.parse_expr()?;
                    if matches!(self.peek(), Some(Tok::Sym(')'))) {
                        self.pos += 1;
                    } else {
                        return Err(self.err());
                    }
                    Ok(Expr::Func(func, Box::new(arg)))
                } else {
                    match self.vars.get(&name) {
                        Some(&idx) => Ok(Expr::Var(idx)),
                        None => Err(self.err()),
                    }
                }
            }
            _ => Err(self.err()),
        }
    }
}

fn eval_expr(expr: &Expr, beta: &[f64]) -> f64 {
    match expr {
        Expr::Num(v) => *v,
        Expr::Var(idx) => beta.get(*idx).copied().unwrap_or(f64::NAN),
        Expr::Neg(inner) => -eval_expr(inner, beta),
        Expr::Bin(op, lhs, rhs) => {
            let (a, b) = (eval_expr(lhs, beta), eval_expr(rhs, beta));
            match op {
                '+' => a + b,
                '-' => a - b,
                '*' => a * b,
                '/' => a / b,
                '^' => libm::pow(a, b),
                _ => f64::NAN,
            }
        }
        Expr::Func(func, arg) => {
            let v = eval_expr(arg, beta);
            match func {
                Func::Exp => libm::exp(v),
                Func::Log => libm::log(v),
                Func::Sqrt => libm::sqrt(v),
                Func::Abs => v.abs(),
            }
        }
    }
}

fn parse_expression(
    expr_text: &str,
    vars: &HashMap<String, usize>,
) -> Result<Expr, EngineError> {
    if expr_text.trim().is_empty() {
        return Err(err_invalid(
            "Ekspresi kosong.",
            "The expression is empty.",
        ));
    }
    let toks = lex(expr_text)?;
    let mut parser = ExprParser {
        toks: &toks,
        pos: 0,
        vars,
    };
    let expr = parser.parse_expr()?;
    if parser.pos != toks.len() {
        return Err(parser.err());
    }
    Ok(expr)
}

struct NlcomMethod;

impl Method for NlcomMethod {
    fn descriptor(&self) -> MethodDescriptor {
        let mut d = base_descriptor(
            "econ.post.nlcom",
            "Kombinasi taklinear koefisien",
            "Nonlinear combination of coefficients",
        )
        .with_description(
            "Kombinasi taklinear taksiran koefisien dari ekspresi pilihan dengan galat baku metode delta.",
            "A nonlinear combination of coefficient estimates from a chosen expression with delta-method standard error.",
        )
        .with_verification(
            VerificationLevel::Published,
            &["Manual delta method on statsmodels anchors (n=400): OLS a^2+b = 0.33132636 (SE 0.05134095); logit exp(a) = 2.21309986 (SE 0.28648566); see docs/literature/econ-post.md"],
        )
        .with_reference(oehlert_1992());
        for slot in common_slots() {
            d = d.with_slot(slot);
        }
        d = d.with_slot(terms_slot())
            .with_option(intercept_option_spec())
            .with_option(model_option())
            .with_option(OptionSpec::text(
                "expression",
                "Ekspresi",
                "Expression",
                "",
            ));
        d
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_post(cx, request, true)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let kind = parse_model(request);
        let terms = request.role(TERMS).to_vec();
        let predictors = request.role(PREDICTORS).to_vec();
        let has_intercept = request.option_bool("intercept").unwrap_or(true);
        let offset = usize::from(has_intercept);
        let mut vars: HashMap<String, usize> = HashMap::new();
        if has_intercept {
            vars.insert("const".to_string(), 0);
            vars.insert("_cons".to_string(), 0);
        }
        for term in &terms {
            match predictors.iter().position(|name| name == term) {
                Some(pos) => {
                    vars.insert(term.clone(), pos + offset);
                }
                None => {
                    return Err(err_invalid(
                        "Istilah uji harus termasuk prediktor.",
                        "Test terms must be among the predictors.",
                    ));
                }
            }
        }
        let expr = parse_expression(request.option_str("expression").unwrap_or(""), &vars)?;
        let mut result = result_of(self.descriptor());
        let groups_data = build_numeric(cx, &mut result, request)?;
        let mut coefficients = coefficients_table(cx);
        let mut combination = combination_table(cx);
        let mut summary = summary_table(cx);
        for data in &groups_data {
            cx.check_cancelled()?;
            let blocked = data.pre_reason();
            if blocked.is_none() {
            check_binary(data, kind)?;
            }
            let fit = match &blocked {
                Some(_) => None,
                None => fit_post(&data.x, &data.y, kind),
            };
            let reason = blocked.clone().unwrap_or_else(reason_singular);
            push_coefficients(&mut coefficients, data, &fit, &reason);
            let (est, se) = match &fit {
                Some(f) => nlcom_value(&expr, f),
                None => (None, None),
            };
            push_combination(&mut combination, data, est, se, &reason);
            push_summary(
                &mut summary,
                data,
                &[
                    ("n", Some(data.used() as f64)),
                    ("parameters", Some(data.term_labels.len() as f64)),
                ],
            );
        }
        result.push(coefficients.build());
        result.push(combination.build());
        result.push(summary.build());
        Ok(result)
    }
}

fn nlcom_value(expr: &Expr, fit: &PostFit) -> (Option<f64>, Option<f64>) {
    let est = eval_expr(expr, &fit.beta);
    if !est.is_finite() {
        return (None, None);
    }
    let k = fit.beta.len();
    let mut grad = vec![0.0; k];
    for j in 0..k {
        let h = 1e-6 * (1.0 + fit.beta[j].abs());
        let mut bp = fit.beta.clone();
        let mut bm = fit.beta.clone();
        bp[j] += h;
        bm[j] -= h;
        let (fp, fm) = (eval_expr(expr, &bp), eval_expr(expr, &bm));
        if !(fp.is_finite() && fm.is_finite()) {
            return (None, None);
        }
        grad[j] = (fp - fm) / (2.0 * h);
    }
    let mut var = 0.0;
    for i in 0..k {
        for j in 0..k {
            var += grad[i] * fit.cov[(i, j)] * grad[j];
        }
    }
    if var > 0.0 && var.is_finite() {
        (Some(est), Some(var.sqrt()))
    } else {
        (Some(est), None)
    }
}

// ---------------------------------------------------------------------
// Likelihood-ratio test
// ---------------------------------------------------------------------

struct LrMethod;

impl Method for LrMethod {
    fn descriptor(&self) -> MethodDescriptor {
        let mut d = base_descriptor(
            "econ.post.likelihood_ratio_test",
            "Uji rasio likelihood",
            "Likelihood-ratio test",
        )
        .with_description(
            "Uji rasio likelihood melawan model terbatas yang membuang kolom istilah, kai-kuadrat pada derajat bebas pembatasan.",
            "Likelihood-ratio test against the restricted model dropping the terms columns, chi-squared on the restriction degrees of freedom.",
        )
        .with_verification(
            VerificationLevel::Published,
            &["Manual 2(llf-llr) / n log(RSS) on anchors (n=400): OLS drop b 28.88636538 (1 df), logit drop b,d 24.80711420 (2 df), Poisson drop a 42.97174443 (1 df); see docs/literature/econ-post.md"],
        )
        .with_reference(wilks_1938());
        for slot in common_slots() {
            d = d.with_slot(slot);
        }
        d = d.with_slot(terms_slot())
            .with_option(intercept_option_spec())
            .with_option(model_option());
        d
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_post(cx, request, true)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let kind = parse_model(request);
        let terms = request.role(TERMS).to_vec();
        let mut result = result_of(self.descriptor());
        let groups_data = build_numeric(cx, &mut result, request)?;
        let mut lr_tbl = table(
            "lr_test",
            w("Uji rasio likelihood", "Likelihood-ratio test"),
            &scale_lead(cx),
        )
        .column(Column::num("statistic", w("Statistik", "Statistic"), 10))
        .column(Column::int("df", w("db", "df")))
        .column(Column::p("p", w("nilai-p", "p-value")));
        let mut summary = summary_table(cx);
        for data in &groups_data {
            cx.check_cancelled()?;
            let blocked = data.pre_reason();
            if blocked.is_none() {
            check_binary(data, kind)?;
            }
            let fit = match &blocked {
                Some(_) => None,
                None => fit_post(&data.x, &data.y, kind),
            };
            let reason = blocked.clone().unwrap_or_else(reason_singular);
            let cols = term_columns(data, &terms);
            let (stat, dfree, pv, ll_restricted) = match (&fit, &cols) {
                (Some(f), Some(cols)) if !cols.is_empty() => {
                    lr_statistic(data, f, cols, kind)
                }
                _ => (None, None, None, None),
            };
            lr_tbl.row(row_of(
                data,
                vec![
                    opt_cell(stat, &reason),
                    opt_cell(dfree, &reason),
                    opt_cell(pv, &reason),
                ],
            ));
            push_summary(
                &mut summary,
                data,
                &[
                    ("n", Some(data.used() as f64)),
                    ("loglik_full", fit.as_ref().map(|f| f.loglik)),
                    ("loglik_restricted", ll_restricted),
                    ("df", dfree),
                ],
            );
        }
        result.push(lr_tbl.build());
        result.push(summary.build());
        Ok(result)
    }
}

fn lr_statistic(
    data: &RegData,
    full: &PostFit,
    drop_cols: &[usize],
    kind: ModelKind,
) -> (Option<f64>, Option<f64>, Option<f64>, Option<f64>) {
    let x = &data.x;
    let (n, k) = (x.rows(), x.columns());
    let keep: Vec<usize> = (0..k).filter(|c| !drop_cols.contains(c)).collect();
    if keep.is_empty() {
        return (None, None, None, None);
    }
    let xr = Matrix::from_fn(n, keep.len(), |i, j| x[(i, keep[j])]);
    let restricted = match fit_post(&xr, &data.y, kind) {
        Some(r) => r,
        None => return (None, None, None, None),
    };
    let q = drop_cols.len() as f64;
    let (stat, ll_r) = match kind {
        ModelKind::Ols => {
            let (rss_f, rss_r) = (full.rss.unwrap_or(f64::NAN), restricted.rss.unwrap_or(f64::NAN));
            if !matches!(
                rss_f.partial_cmp(&0.0),
                Some(core::cmp::Ordering::Greater)
            ) || !matches!(
                rss_r.partial_cmp(&0.0),
                Some(core::cmp::Ordering::Greater)
            ) {
                return (None, None, None, None);
            }
            (n as f64 * libm::log(rss_r / rss_f), restricted.loglik)
        }
        _ => (2.0 * (full.loglik - restricted.loglik), restricted.loglik),
    };
    if !stat.is_finite() || stat < 0.0 {
        return (None, None, None, Some(ll_r));
    }
    let p = ChiSquared::new(q).map_or(f64::NAN, |law| law.sf(stat));
    (Some(stat), Some(q), Some(p), Some(ll_r))
}

// ---------------------------------------------------------------------
// Information criteria
// ---------------------------------------------------------------------

struct IcMethod;

impl Method for IcMethod {
    fn descriptor(&self) -> MethodDescriptor {
        let mut d = base_descriptor(
            "econ.post.information_criteria",
            "Kriteria informasi",
            "Information criteria",
        )
        .with_description(
            "Log-likelihood dan kriteria informasi AIC, BIC, dan AICc dari model yang dipasang.",
            "Log-likelihood and the AIC, BIC, and AICc information criteria of the fitted model.",
        )
        .with_verification(
            VerificationLevel::Published,
            &["statsmodels aic/bic on anchors (n=400): OLS ll -521.69939172, AIC 1051.39878345, BIC 1067.36464164; logit AIC 496.61268967; Poisson AIC 885.02606927; see docs/literature/econ-post.md"],
        )
        .with_reference(akaike_1974())
        .with_reference(schwarz_1978());
        for slot in common_slots() {
            d = d.with_slot(slot);
        }
        d = d.with_option(intercept_option_spec())
            .with_option(model_option());
        d
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_post(cx, request, false)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let kind = parse_model(request);
        let mut result = result_of(self.descriptor());
        let groups_data = build_numeric(cx, &mut result, request)?;
        let mut coefficients = coefficients_table(cx);
        let mut summary = summary_table(cx);
        for data in &groups_data {
            cx.check_cancelled()?;
            let blocked = data.pre_reason();
            if blocked.is_none() {
            check_binary(data, kind)?;
            }
            let fit = match &blocked {
                Some(_) => None,
                None => fit_post(&data.x, &data.y, kind),
            };
            let reason = blocked.clone().unwrap_or_else(reason_singular);
            push_coefficients(&mut coefficients, data, &fit, &reason);
            let n = data.used() as f64;
            let k = data.term_labels.len() as f64;
            let (aic, bic, aicc) = match &fit {
                Some(f) => {
                    let aic = -2.0 * f.loglik + 2.0 * k;
                    let bic = -2.0 * f.loglik + k * libm::log(n);
                    let aicc = if n > k + 1.0 {
                        Some(aic + 2.0 * k * (k + 1.0) / (n - k - 1.0))
                    } else {
                        None
                    };
                    (Some(aic), Some(bic), aicc)
                }
                None => (None, None, None),
            };
            push_summary(
                &mut summary,
                data,
                &[
                    ("n", Some(n)),
                    ("parameters", Some(k)),
                    ("loglik", fit.as_ref().map(|f| f.loglik)),
                    ("aic", aic),
                    ("bic", bic),
                    ("aicc", aicc),
                ],
            );
        }
        result.push(coefficients.build());
        result.push(summary.build());
        Ok(result)
    }
}

/// Registers the methods of C-124.
pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(WaldMethod);
    registry.register(LincomMethod);
    registry.register(NlcomMethod);
    registry.register(LrMethod);
    registry.register(IcMethod);
}
