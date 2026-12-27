//! Vector autoregression, lag-order selection and the structural
//! AB-model. Specification: `docs/literature/econ-ts.md`.

use std::collections::BTreeMap;

use stat_contract::{
    EngineError, ErrorCode, Issue, MethodDescriptor, MethodRequest, MethodResult, OptionSpec,
    Profile, ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_linalg::{Cholesky, Matrix};
use stat_optim::{Control, nelder_mead};
use stat_report::{Cell, Column};

use crate::descriptives::table;
use crate::frame::{check_numeric, groups, split_cells, split_columns, w};
use crate::reg::reference;

use super::{
    VARIABLES, auto_max_lag, design, err_short, ols, opt_usize, series, validate_unweighted,
};

const PROFILES: [Profile; 3] = [Profile::Neutral, Profile::Spss, Profile::Stata];

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(LagSelectionMethod);
    registry.register(VarMethod);
    registry.register(SvarMethod);
}

fn sims_1980() -> stat_contract::Reference {
    reference(
        "sims_1980",
        "Sims, C. A. (1980). Macroeconomics and reality. Econometrica, 48, 1-48.",
        "10.2307/1912017",
        "Sistem autoregresi dan kriteria orde lagnya.",
        "The autoregression system and its lag-order criteria.",
    )
}

/// Deterministic terms of a VAR.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum VarTrend {
    C,
    Ct,
    T,
    Ctt,
    N,
}

impl VarTrend {
    fn from_key(key: &str) -> Self {
        match key {
            "ct" => VarTrend::Ct,
            "t" => VarTrend::T,
            "ctt" => VarTrend::Ctt,
            "n" => VarTrend::N,
            _ => VarTrend::C,
        }
    }

    fn count(self) -> usize {
        match self {
            VarTrend::C => 1,
            VarTrend::Ct => 2,
            VarTrend::T => 1,
            VarTrend::Ctt => 3,
            VarTrend::N => 0,
        }
    }

    fn columns(self, times: &[f64]) -> (Vec<&'static str>, Vec<Vec<f64>>) {
        let mut names = Vec::new();
        let mut columns = Vec::new();
        if matches!(self, VarTrend::C | VarTrend::Ct | VarTrend::Ctt) {
            names.push("const");
            columns.push(vec![1.0; times.len()]);
        }
        if matches!(self, VarTrend::Ct | VarTrend::T | VarTrend::Ctt) {
            names.push("trend");
            columns.push(times.to_vec());
        }
        if self == VarTrend::Ctt {
            names.push("trend2");
            columns.push(times.iter().map(|t| t * t).collect());
        }
        (names, columns)
    }
}

/// One estimated VAR.
pub(crate) struct VarFit {
    pub lags: usize,
    pub nobs: usize,
    pub terms: Vec<String>,
    pub beta: Vec<Vec<f64>>,
    pub xtx_inv: Matrix,
    pub dropped: Vec<usize>,
    pub sigma_mle: Matrix,
    pub sigma_u: Matrix,
    pub loglik: f64,
    pub aic: f64,
    pub bic: f64,
    pub hqic: f64,
    pub fpe: f64,
}

fn logdet_spd(m: &Matrix) -> Option<f64> {
    let chol = Cholesky::new(m).ok()?;
    let l = chol.l();
    let mut value = 0.0;
    for i in 0..m.rows() {
        value += libm::log(l[(i, i)]);
    }
    Some(2.0 * value)
}

/// VAR(`lags`) by equation-wise OLS on the maximal sample.
pub(crate) fn var_fit(
    data: &[Vec<f64>],
    var_names: &[String],
    lags: usize,
    trend: VarTrend,
) -> Result<VarFit, EngineError> {
    let k = data.len();
    let n = data[0].len();
    let t = n.saturating_sub(lags);
    let m = trend.count() + lags * k;
    if t <= m || t == 0 {
        return Err(err_short(
            "Deretnya terlalu pendek untuk orde VAR yang diminta.",
            "The series are too short for the requested VAR order.",
        ));
    }
    let times: Vec<f64> = (1..=t).map(|v| v as f64).collect();
    let (det_names, mut columns) = trend.columns(&times);
    let mut terms: Vec<String> = det_names.iter().map(|s| s.to_string()).collect();
    for lag in 1..=lags {
        for (v, name) in var_names.iter().enumerate() {
            columns.push((0..t).map(|i| data[v][lags + i - lag]).collect());
            terms.push(format!("lag{lag}_{name}"));
        }
    }
    let x = design(&columns, t);
    let mut beta = Vec::with_capacity(k);
    let mut resid = Matrix::zeros(t, k);
    let (mut dropped_rank, mut dropped, mut xtx_inv) =
        (0, Vec::new(), Matrix::zeros(m, m));
    for v in 0..k {
        let response: Vec<f64> = (lags..n).map(|i| data[v][i]).collect();
        let fit = ols(&x, &response)?;
        if v == 0 {
            dropped_rank = fit.rank;
            dropped = fit.dropped.clone();
            xtx_inv = fit.inverse_cross_product().clone();
        }
        for (i, value) in fit.resid.iter().enumerate() {
            resid[(i, v)] = *value;
        }
        beta.push(fit.beta);
    }
    let mut rss = Matrix::zeros(k, k);
    for i in 0..k {
        for j in 0..=i {
            let value: f64 = (0..t).map(|r| resid[(r, i)] * resid[(r, j)]).sum();
            rss[(i, j)] = value;
            rss[(j, i)] = value;
        }
    }
    let sigma_mle = Matrix::from_fn(k, k, |i, j| rss[(i, j)] / t as f64);
    let df = (t - dropped_rank) as f64;
    let sigma_u = Matrix::from_fn(k, k, |i, j| rss[(i, j)] / df);
    let Some(logdet) = logdet_spd(&sigma_mle) else {
        return Err(EngineError::new(
            ErrorCode::InvalidRequest,
            "Matriks kovarians sisa VAR tidak dapat diuraikan Cholesky; sistemnya singular.",
            "The VAR residual covariance matrix has no Cholesky factorisation; the system is singular.",
        ));
    };
    let free = (k * m) as f64;
    let loglik =
        -0.5 * t as f64 * (k as f64 * libm::log(2.0 * std::f64::consts::PI) + logdet + k as f64);
    let aic = logdet + 2.0 * free / t as f64;
    let bic = logdet + libm::log(t as f64) * free / t as f64;
    let hqic = logdet + 2.0 * libm::log(libm::log(t as f64)) * free / t as f64;
    let fpe = if t > m {
        let ratio = (t + m) as f64 / (t - m) as f64;
        libm::exp(k as f64 * libm::log(ratio) + logdet)
    } else {
        f64::INFINITY
    };
    Ok(VarFit {
        lags,
        nobs: t,
        terms,
        beta,
        xtx_inv,
        dropped,
        sigma_mle,
        sigma_u,
        loglik,
        aic,
        bic,
        hqic,
        fpe,
    })
}

/// Largest estimable VAR order for `n` observations, `k` variables and
/// `det_count` deterministic columns.
fn var_max_lag(n: usize, k: usize, det_count: usize) -> usize {
    n.saturating_sub(det_count + 1) / (k + 1)
}

/// Fits orders 0..=pmax (auto when `max_req` is 0).
fn var_criteria(
    data: &[Vec<f64>],
    var_names: &[String],
    trend: VarTrend,
    max_req: usize,
) -> Result<Vec<VarFit>, EngineError> {
    let n = data[0].len();
    let estimable = var_max_lag(n, data.len(), trend.count());
    let pmax = if max_req == 0 {
        auto_max_lag(n).min(estimable)
    } else if max_req > estimable {
        return Err(EngineError::new(
            ErrorCode::InvalidRequest,
            format!(
                "Lag maksimum {max_req} melebihi orde terbesar yang dapat diestimasi ({estimable})."
            ),
            format!("The maximum lag {max_req} exceeds the largest estimable order ({estimable})."),
        ));
    } else {
        max_req
    };
    // Every order is fitted on the common sample implied by pmax, as in
    // the reference implementation's order selection, so that the
    // criteria are comparable across orders.
    (0..=pmax)
        .map(|lags| {
            let offset = pmax - lags;
            let sliced: Vec<Vec<f64>> = data.iter().map(|v| v[offset..].to_vec()).collect();
            var_fit(&sliced, var_names, lags, trend)
        })
        .collect()
}

fn argmin(fits: &[VarFit], pick: impl Fn(&VarFit) -> f64) -> usize {
    let mut best = 0;
    for (i, fit) in fits.iter().enumerate() {
        if pick(fit) < pick(&fits[best]) {
            best = i;
        }
    }
    best
}

fn validate_variables(cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
    let mut report = validate_unweighted(cx);
    report.merge(check_numeric(cx, request.role(VARIABLES), VARIABLES));
    report
}

struct LagSelectionMethod;

impl Method for LagSelectionMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "econ.ts.lag_selection",
            "Pemilihan orde lag VAR",
            "VAR lag-order selection",
        )
        .with_description(
            "Menghitung AIC, BIC, HQIC dan FPE untuk setiap orde VAR dari 0 \
             sampai maksimum dan melaporkan orde terbaik per kriteria.",
            "Computes AIC, BIC, HQIC and FPE for every VAR order from 0 to \
             the maximum and reports the best order per criterion.",
        )
        .with_profiles(&PROFILES)
        .with_slot(crate::frame::numeric_slot(
            VARIABLES,
            "Variabel",
            "Variables",
        ))
        .with_option(OptionSpec::choice(
            "trend",
            "Deterministik",
            "Deterministics",
            &["c", "ct", "t", "ctt", "n"],
            "c",
        ))
        .with_option(
            OptionSpec::integer("max_lag", "Lag maksimum", "Maximum lag", 0)
                .with_range(Some(0.0), None),
        )
        .with_verification(
            VerificationLevel::Published,
            &["statsmodels VAR.select_order on diff-log macrodata \
                 (realgdp, realcons, realinv; 202 observations), max_lag 12: \
                 AIC selects 3, BIC selects 1, HQIC selects 1, FPE selects \
                 3; observation counts by order 202, 201, 200, 199; see \
                 docs/literature/econ-ts.md"],
        )
        .with_reference(sims_1980())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_variables(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let descriptor = self.descriptor();
        let mut result = crate::frame::result_of(descriptor);
        let trend = VarTrend::from_key(request.option_str("trend").unwrap_or("c"));
        let max_lag = opt_usize(request, "max_lag", 0);
        let lead = split_columns(&cx.data);
        let mut criteria = table("criteria", w("Kriteria", "Criteria"), &lead)
            .column(Column::int("lags", w("Lag", "Lags")))
            .column(Column::int("nobs", w("Pengamatan", "Observations")))
            .column(Column::num("aic", w("AIC", "AIC"), 6))
            .column(Column::num("bic", w("BIC", "BIC"), 6))
            .column(Column::num("hqic", w("HQIC", "HQIC"), 6))
            .column(Column::num("fpe", w("FPE", "FPE"), 16));
        let mut selected = table("selected", w("Orde terpilih", "Selected order"), &lead)
            .column(Column::text("criterion", w("Kriteria", "Criterion")))
            .column(Column::int("lags", w("Lag", "Lags")));
        let names = request.role(VARIABLES).to_vec();
        let client_groups = groups(cx, &mut result);
        for (index, group) in client_groups.iter().enumerate() {
            cx.progress((50 * index / client_groups.len().max(1)) as u8, "groups");
            cx.check_cancelled()?;
            let data = series(group, &names)?;
            if data[0].len() < 3 {
                return Err(err_short(
                    "Deretnya terlalu pendek untuk seleksi orde VAR.",
                    "The series are too short for VAR order selection.",
                ));
            }
            let fits = var_criteria(&data, &names, trend, max_lag)?;
            let lead_cells = split_cells(&group.split);
            for fit in &fits {
                let mut row = lead_cells.clone();
                row.push(Cell::Number(fit.lags as f64));
                row.push(Cell::Number(fit.nobs as f64));
                row.push(Cell::Number(fit.aic));
                row.push(Cell::Number(fit.bic));
                row.push(Cell::Number(fit.hqic));
                row.push(Cell::Number(fit.fpe));
                criteria.row(row);
            }
            type Pick = fn(&VarFit) -> f64;
            let picks: [(&str, Pick); 4] = [
                ("aic", |f| f.aic),
                ("bic", |f| f.bic),
                ("hqic", |f| f.hqic),
                ("fpe", |f| f.fpe),
            ];
            for (label, pick) in picks {
                let chosen = argmin(&fits, pick);
                let mut row = lead_cells.clone();
                row.push(Cell::name(label));
                row.push(Cell::Number(fits[chosen].lags as f64));
                selected.row(row);
            }
        }
        result.push(criteria.build());
        result.push(selected.build());
        Ok(result)
    }
}

struct VarMethod;

impl Method for VarMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "econ.ts.var",
            "Autoregresi VAR",
            "Vector autoregression (VAR)",
        )
        .with_description(
            "Mengestimasi VAR(p) persamaan demi persamaan dengan OLS: \
             koefisien beserta galat baku, matriks kovarians sisa, dan \
             kriteria informasi.",
            "Estimates VAR(p) equation by equation by OLS: coefficients \
             with standard errors, the residual covariance matrix, and \
             information criteria.",
        )
        .with_profiles(&PROFILES)
        .with_slot(crate::frame::numeric_slot(
            VARIABLES,
            "Variabel",
            "Variables",
        ))
        .with_option(OptionSpec::choice(
            "trend",
            "Deterministik",
            "Deterministics",
            &["c", "ct", "t", "ctt", "n"],
            "c",
        ))
        .with_option(OptionSpec::integer("lags", "Lag", "Lags", 0).with_range(Some(0.0), None))
        .with_option(
            OptionSpec::integer("max_lag", "Lag maksimum", "Maximum lag", 0)
                .with_range(Some(0.0), None),
        )
        .with_verification(
            VerificationLevel::Published,
            &[
                "Stata VAR saved results via the statsmodels BSD test suite \
                 on diff-log macrodata (realgdp, realcons, realinv), order \
                 2, constant: log-likelihood 1962.572126661708 (recomputed \
                 1962.5708240443246), AIC -27.92943967967127, BIC \
                 -27.58301611618373, HQIC -27.78918768832157, FPE \
                 7.421287668357018e-13, det sigma 6.01498432283e-13, 200 \
                 observations; see docs/literature/econ-ts.md",
            ],
        )
        .with_reference(sims_1980())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_variables(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let descriptor = self.descriptor();
        let mut result = crate::frame::result_of(descriptor);
        let trend = VarTrend::from_key(request.option_str("trend").unwrap_or("c"));
        let lags_req = opt_usize(request, "lags", 0);
        let max_lag = opt_usize(request, "max_lag", 0);
        let lead = split_columns(&cx.data);
        let mut coefs = table("coefficients", w("Koefisien", "Coefficients"), &lead)
            .column(Column::text("equation", w("Persamaan", "Equation")))
            .column(Column::text("term", w("Istilah", "Term")))
            .column(Column::num("estimate", w("Perkiraan", "Estimate"), 6))
            .column(Column::num("std_error", w("Galat baku", "Std. error"), 6));
        let mut sigma = table("sigma", w("Kovarians sisa", "Residual covariance"), &lead)
            .column(Column::text("row", w("Baris", "Row")))
            .column(Column::text("column", w("Kolom", "Column")))
            .column(Column::num("value", w("Nilai", "Value"), 10));
        let mut fit_table = table("fit", w("Kesesuaian", "Fit"), &lead)
            .column(Column::int("lags", w("Lag", "Lags")))
            .column(Column::int("nobs", w("Pengamatan", "Observations")))
            .column(Column::num(
                "log_likelihood",
                w("Log-likelihood", "Log-likelihood"),
                6,
            ))
            .column(Column::num("aic", w("AIC", "AIC"), 6))
            .column(Column::num("bic", w("BIC", "BIC"), 6))
            .column(Column::num("hqic", w("HQIC", "HQIC"), 6))
            .column(Column::num("fpe", w("FPE", "FPE"), 16));
        let names = request.role(VARIABLES).to_vec();
        let client_groups = groups(cx, &mut result);
        for (index, group) in client_groups.iter().enumerate() {
            cx.progress((50 * index / client_groups.len().max(1)) as u8, "groups");
            cx.check_cancelled()?;
            let data = series(group, &names)?;
            if data[0].len() < 3 {
                return Err(err_short(
                    "Deretnya terlalu pendek untuk VAR.",
                    "The series are too short for a VAR.",
                ));
            }
            let fit = if lags_req == 0 {
                // Select on the common sample, then refit the chosen
                // order on its own maximal sample for reporting.
                let fits = var_criteria(&data, &names, trend, max_lag)?;
                let chosen = argmin(&fits, |f| f.bic);
                var_fit(&data, &names, fits[chosen].lags, trend)?
            } else {
                var_fit(&data, &names, lags_req, trend)?
            };
            let lead_cells = split_cells(&group.split);
            let k = names.len();
            for v in 0..k {
                for (j, term) in fit.terms.iter().enumerate() {
                    let se = if fit.dropped.contains(&j)
                        || fit.sigma_u[(v, v)] < 0.0
                        || fit.xtx_inv[(j, j)] < 0.0
                    {
                        f64::NAN
                    } else {
                        (fit.sigma_u[(v, v)] * fit.xtx_inv[(j, j)]).sqrt()
                    };
                    let mut row = lead_cells.clone();
                    row.push(Cell::name(&names[v]));
                    row.push(Cell::name(term));
                    row.push(Cell::Number(fit.beta[v][j]));
                    row.push(Cell::Number(se));
                    coefs.row(row);
                }
            }
            for i in 0..k {
                for j in 0..k {
                    let mut row = lead_cells.clone();
                    row.push(Cell::name(&names[i]));
                    row.push(Cell::name(&names[j]));
                    row.push(Cell::Number(fit.sigma_u[(i, j)]));
                    sigma.row(row);
                }
            }
            let mut row = lead_cells.clone();
            row.push(Cell::Number(fit.lags as f64));
            row.push(Cell::Number(fit.nobs as f64));
            row.push(Cell::Number(fit.loglik));
            row.push(Cell::Number(fit.aic));
            row.push(Cell::Number(fit.bic));
            row.push(Cell::Number(fit.hqic));
            row.push(Cell::Number(fit.fpe));
            fit_table.row(row);
        }
        result.push(coefs.build());
        result.push(sigma.build());
        result.push(fit_table.build());
        Ok(result)
    }
}

// ---------------------------------------------------------------- SVAR

/// One entry of an A/B pattern.
#[derive(Clone, Copy)]
enum Entry {
    Fixed(f64),
    Free(usize),
}

fn parse_spec(spec: &str, k: usize, slot: &str) -> Result<(Vec<Vec<Entry>>, usize), EngineError> {
    let tokens: Vec<&str> = spec.split(',').map(str::trim).collect();
    if tokens.len() != k * k || tokens.iter().any(|t| t.is_empty()) {
        return Err(EngineError::new(
            ErrorCode::InvalidRequest,
            format!(
                "Spesifikasi {slot} membutuhkan tepat {} entri yang dipisahkan koma.",
                k * k
            ),
            format!(
                "The {slot} specification needs exactly {} comma-separated entries.",
                k * k
            ),
        ));
    }
    let mut ids: BTreeMap<String, usize> = BTreeMap::new();
    let mut fresh = 0usize;
    let mut entries = Vec::with_capacity(k);
    for row in tokens.chunks(k) {
        let mut line = Vec::with_capacity(k);
        for token in row {
            if let Some(rest) = token.strip_prefix('E') {
                let key = if rest.is_empty() {
                    fresh += 1;
                    format!("#{fresh}")
                } else {
                    token.to_string()
                };
                let next = ids.len();
                let id = *ids.entry(key).or_insert(next);
                line.push(Entry::Free(id));
            } else {
                match token.parse::<f64>() {
                    Ok(value) if value.is_finite() => line.push(Entry::Fixed(value)),
                    _ => {
                        return Err(EngineError::new(
                            ErrorCode::InvalidRequest,
                            format!("Entri \"{token}\" pada spesifikasi {slot} tidak dikenal."),
                            format!(
                                "The entry \"{token}\" in the {slot} specification is not recognised."
                            ),
                        ));
                    }
                }
            }
        }
        entries.push(line);
    }
    let free = ids.len();
    Ok((entries, free))
}

/// Counts tokens and distinct free parameters of a pattern (for
/// validation before the data length is known).
fn spec_counts(spec: &str) -> (usize, usize) {
    let tokens: Vec<&str> = spec.split(',').map(str::trim).collect();
    let mut ids: BTreeMap<String, usize> = BTreeMap::new();
    let mut fresh = 0usize;
    for token in &tokens {
        if let Some(rest) = token.strip_prefix('E') {
            let key = if rest.is_empty() {
                fresh += 1;
                format!("#{fresh}")
            } else {
                token.to_string()
            };
            let next = ids.len();
            ids.entry(key).or_insert(next);
        }
    }
    (tokens.len(), ids.len())
}

fn entries_matrix(entries: &[Vec<Entry>], theta: &[f64]) -> Matrix {
    let k = entries.len();
    Matrix::from_fn(k, k, |i, j| match entries[i][j] {
        Entry::Fixed(v) => v,
        Entry::Free(id) => theta[id],
    })
}

/// Gaussian elimination with partial pivoting; solves `a x = b`.
fn solve_linear(a: &Matrix, b: &[f64]) -> Option<Vec<f64>> {
    let n = a.rows();
    let mut aug: Vec<Vec<f64>> = (0..n)
        .map(|i| {
            let mut row: Vec<f64> = (0..n).map(|j| a[(i, j)]).collect();
            row.push(b[i]);
            row
        })
        .collect();
    for col in 0..n {
        let mut pivot = col;
        for r in col..n {
            if aug[r][col].abs() > aug[pivot][col].abs() {
                pivot = r;
            }
        }
        if aug[pivot][col].abs() == 0.0 {
            return None;
        }
        aug.swap(col, pivot);
        let d = aug[col][col];
        for r in 0..n {
            if r != col {
                let factor = aug[r][col] / d;
                if factor != 0.0 {
                    for c in col..=n {
                        aug[r][c] -= factor * aug[col][c];
                    }
                }
            }
        }
    }
    Some((0..n).map(|i| aug[i][n] / aug[i][i]).collect())
}

fn inverse(a: &Matrix) -> Option<Matrix> {
    let n = a.rows();
    let mut columns = Vec::with_capacity(n);
    for j in 0..n {
        let mut e = vec![0.0; n];
        e[j] = 1.0;
        columns.push(solve_linear(a, &e)?);
    }
    Some(Matrix::from_fn(n, n, |i, j| columns[j][i]))
}

fn logdet_abs(a: &Matrix) -> Option<f64> {
    let n = a.rows();
    let mut m: Vec<Vec<f64>> = (0..n)
        .map(|i| (0..n).map(|j| a[(i, j)]).collect())
        .collect();
    let mut logdet = 0.0;
    for col in 0..n {
        let mut pivot = col;
        for r in col..n {
            if m[r][col].abs() > m[pivot][col].abs() {
                pivot = r;
            }
        }
        if m[pivot][col] == 0.0 {
            return None;
        }
        if pivot != col {
            m.swap(col, pivot);
        }
        let d = m[col][col];
        logdet += libm::log(d.abs());
        for r in (col + 1)..n {
            let factor = m[r][col] / d;
            for c in col..n {
                m[r][c] -= factor * m[col][c];
            }
        }
    }
    Some(logdet)
}

/// The Cholesky identification: A unit lower-triangular, B diagonal.
fn cholesky_ab(sigma_u: &Matrix) -> Option<(Matrix, Matrix)> {
    let k = sigma_u.rows();
    let chol = Cholesky::new(sigma_u).ok()?;
    let l = chol.l().clone();
    let diag: Vec<f64> = (0..k).map(|i| l[(i, i)]).collect();
    let l_inv = inverse(&l)?;
    let a = Matrix::from_fn(k, k, |i, j| diag[i] * l_inv[(i, j)]);
    let b = Matrix::from_fn(k, k, |i, j| if i == j { diag[i] } else { 0.0 });
    Some((a, b))
}

/// Concentrated Gaussian objective (to minimise): the log-determinant
/// of the implied covariance A^-1 B B' A^-T plus its trace term against
/// the reduced-form residual covariance.
fn ab_objective(
    theta: &[f64],
    a_entries: &[Vec<Entry>],
    b_entries: &[Vec<Entry>],
    sigma_u: &Matrix,
) -> f64 {
    let a = entries_matrix(a_entries, theta);
    let b = entries_matrix(b_entries, theta);
    let (Some(logdet_a), Some(logdet_b)) = (logdet_abs(&a), logdet_abs(&b)) else {
        return 1e12;
    };
    let Some(b_inv) = inverse(&b) else {
        return 1e12;
    };
    let Ok(ba) = b_inv.multiply(&a) else {
        return 1e12;
    };
    let Ok(mid) = ba
        .multiply(sigma_u)
        .and_then(|m| m.multiply(&ba.transpose()))
    else {
        return 1e12;
    };
    let mut trace = 0.0;
    for i in 0..mid.rows() {
        trace += mid[(i, i)];
    }
    let value = 2.0 * logdet_b - 2.0 * logdet_a + trace;
    if value.is_finite() { value } else { 1e12 }
}

struct SvarMethod;

impl Method for SvarMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "econ.ts.svar",
            "Autoregresi VAR struktural (SVAR)",
            "Structural vector autoregression (SVAR)",
        )
        .with_description(
            "Mengestimasi VAR lalu mengidentifikasi bentuk struktural \
             A y_t = ... + B eps_t: rekursif (Cholesky) secara tertutup \
             atau pola AB bebas yang diestimasi dengan likelihood \
             terkonsentrasi.",
            "Estimates a VAR and then identifies the structural form \
             A y_t = ... + B eps_t: recursively (Cholesky) in closed \
             form, or a free AB pattern estimated by concentrated \
             likelihood.",
        )
        .with_profiles(&PROFILES)
        .with_slot(crate::frame::numeric_slot(
            VARIABLES,
            "Variabel",
            "Variables",
        ))
        .with_option(OptionSpec::choice(
            "trend",
            "Deterministik",
            "Deterministics",
            &["c", "ct", "t", "ctt", "n"],
            "c",
        ))
        .with_option(OptionSpec::integer("lags", "Lag", "Lags", 0).with_range(Some(0.0), None))
        .with_option(
            OptionSpec::integer("max_lag", "Lag maksimum", "Maximum lag", 0)
                .with_range(Some(0.0), None),
        )
        .with_option(OptionSpec::choice(
            "identification",
            "Identifikasi",
            "Identification",
            &["cholesky", "ab"],
            "cholesky",
        ))
        .with_option(OptionSpec::text("a_spec", "Pola A", "A pattern", "").advanced())
        .with_option(OptionSpec::text("b_spec", "Pola B", "B pattern", "").advanced())
        .with_verification(
            VerificationLevel::Published,
            &["R vars SVAR printed results via the statsmodels BSD test \
                 suite on diff-log macrodata (realgdp, realcons, realinv), \
                 VAR(3), A lower-triangular ones, B diagonal: A21 \
                 -0.506802245, A31 -5.536056520, A32 3.04117686; B \
                 diagonal 0.0075756676, 0.00512051886, 0.020708948; see \
                 docs/literature/econ-ts.md"],
        )
        .with_reference(sims_1980())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        let mut report = validate_variables(cx, request);
        let k = request.role(VARIABLES).len();
        if request.option_str("identification") == Some("ab") {
            let (a_tokens, a_free) = spec_counts(request.option_str("a_spec").unwrap_or(""));
            let (b_tokens, b_free) = spec_counts(request.option_str("b_spec").unwrap_or(""));
            let needed = k * (k + 1) / 2;
            if a_tokens != k * k || b_tokens != k * k || a_free + b_free < needed {
                report.push(Issue::error(
                    ErrorCode::InvalidRequest,
                    format!(
                        "Pola AB membutuhkan tepat {0} entri per matriks dan sedikitnya {needed} parameter bebas.",
                        k * k
                    ),
                    format!(
                        "The AB patterns need exactly {} entries per matrix and at least {needed} free parameters.",
                        k * k
                    ),
                ));
            }
        }
        report
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let descriptor = self.descriptor();
        let mut result = crate::frame::result_of(descriptor);
        let trend = VarTrend::from_key(request.option_str("trend").unwrap_or("c"));
        let lags_req = opt_usize(request, "lags", 0);
        let max_lag = opt_usize(request, "max_lag", 0);
        let identification = request.option_str("identification").unwrap_or("cholesky");
        let lead = split_columns(&cx.data);
        let mut matrices = table("matrices", w("Matriks", "Matrices"), &lead)
            .column(Column::text("matrix", w("Matriks", "Matrix")))
            .column(Column::int("row", w("Baris", "Row")))
            .column(Column::int("column", w("Kolom", "Column")))
            .column(Column::num("value", w("Nilai", "Value"), 10));
        let mut fit_table = table("fit", w("Kesesuaian", "Fit"), &lead)
            .column(Column::int("lags", w("Lag", "Lags")))
            .column(Column::int("nobs", w("Pengamatan", "Observations")))
            .column(Column::num(
                "log_likelihood",
                w("Log-likelihood", "Log-likelihood"),
                6,
            ));
        let names = request.role(VARIABLES).to_vec();
        let client_groups = groups(cx, &mut result);
        for (index, group) in client_groups.iter().enumerate() {
            cx.progress((50 * index / client_groups.len().max(1)) as u8, "groups");
            cx.check_cancelled()?;
            let data = series(group, &names)?;
            if data[0].len() < 3 {
                return Err(err_short(
                    "Deretnya terlalu pendek untuk SVAR.",
                    "The series are too short for a SVAR.",
                ));
            }
            let fit = if lags_req == 0 {
                // Select on the common sample, then refit the chosen
                // order on its own maximal sample for reporting.
                let fits = var_criteria(&data, &names, trend, max_lag)?;
                let chosen = argmin(&fits, |f| f.bic);
                var_fit(&data, &names, fits[chosen].lags, trend)?
            } else {
                var_fit(&data, &names, lags_req, trend)?
            };
            let k = names.len();
            let (a_matrix, b_matrix) = if identification == "ab" {
                let (a_entries, a_free) =
                    parse_spec(request.option_str("a_spec").unwrap_or(""), k, "A")?;
                let (b_entries, b_free) =
                    parse_spec(request.option_str("b_spec").unwrap_or(""), k, "B")?;
                let free_total = a_free + b_free;
                if free_total < k * (k + 1) / 2 {
                    return Err(EngineError::new(
                        ErrorCode::InvalidRequest,
                        "Pola AB kurang teridentifikasi: parameter bebasnya kurang dari k(k+1)/2.",
                        "The AB pattern is under-identified: fewer than k(k+1)/2 free parameters.",
                    ));
                }
                // Free ids of A and B are offset into one theta vector.
                let offset = a_free;
                let b_entries: Vec<Vec<Entry>> = b_entries
                    .iter()
                    .map(|row| {
                        row.iter()
                            .map(|entry| match *entry {
                                Entry::Free(id) => Entry::Free(id + offset),
                                other => other,
                            })
                            .collect()
                    })
                    .collect();
                let (a_chol, b_chol) = cholesky_ab(&fit.sigma_u).ok_or_else(|| {
                    EngineError::new(
                        ErrorCode::InvalidRequest,
                        "Matriks kovarians sisa tidak dapat diuraikan Cholesky.",
                        "The residual covariance matrix has no Cholesky factorisation.",
                    )
                })?;
                // Start each free parameter at its Cholesky value.
                let start_of = |entries: &[Vec<Entry>], mat: &Matrix, theta: &mut [f64]| {
                    for (i, row) in entries.iter().enumerate() {
                        for (j, entry) in row.iter().enumerate() {
                            if let Entry::Free(id) = *entry {
                                theta[id] = mat[(i, j)];
                            }
                        }
                    }
                };
                let mut theta = vec![0.0; free_total];
                start_of(&a_entries, &a_chol, &mut theta);
                start_of(&b_entries, &b_chol, &mut theta);
                let steps: Vec<f64> = theta.iter().map(|v| 0.25 * v.abs() + 0.05).collect();
                let sigma_u = fit.sigma_u.clone();
                let objective = |x: &[f64]| ab_objective(x, &a_entries, &b_entries, &sigma_u);
                let minimum = nelder_mead(
                    objective,
                    &theta,
                    &steps,
                    Control {
                        max_iterations: 4000,
                        observer: None,
                    },
                )
                .map_err(|e| {
                    EngineError::new(
                        ErrorCode::InvalidRequest,
                        format!("Optimasi AB gagal: {e}"),
                        format!("The AB optimisation failed: {e}"),
                    )
                })?;
                (
                    entries_matrix(&a_entries, &minimum.x),
                    entries_matrix(&b_entries, &minimum.x),
                )
            } else {
                cholesky_ab(&fit.sigma_u).ok_or_else(|| {
                    EngineError::new(
                        ErrorCode::InvalidRequest,
                        "Matriks kovarians sisa tidak dapat diuraikan Cholesky.",
                        "The residual covariance matrix has no Cholesky factorisation.",
                    )
                })?
            };
            let lead_cells = split_cells(&group.split);
            for (label, mat) in [("A", &a_matrix), ("B", &b_matrix)] {
                for i in 0..k {
                    for j in 0..k {
                        let mut row = lead_cells.clone();
                        row.push(Cell::name(label));
                        row.push(Cell::Number((i + 1) as f64));
                        row.push(Cell::Number((j + 1) as f64));
                        row.push(Cell::Number(mat[(i, j)]));
                        matrices.row(row);
                    }
                }
            }
            // Structural log-likelihood at the implied covariance.
            let t = fit.nobs as f64;
            let (Some(logdet_a), Some(logdet_b)) = (logdet_abs(&a_matrix), logdet_abs(&b_matrix))
            else {
                return Err(EngineError::new(
                    ErrorCode::InvalidRequest,
                    "Matriks struktural singular; likelihood tidak terdefinisi.",
                    "The structural matrices are singular; the likelihood is undefined.",
                ));
            };
            let logdet_implied = 2.0 * logdet_b - 2.0 * logdet_a;
            let loglik = match inverse(&b_matrix).and_then(|b_inv| {
                let bb_inv = b_inv.multiply(&b_inv.transpose()).ok()?;
                let a_t = a_matrix.transpose();
                let precision = a_t
                    .multiply(&bb_inv)
                    .and_then(|m| m.multiply(&a_matrix))
                    .ok()?;
                let mut trace = 0.0;
                for i in 0..k {
                    for j in 0..k {
                        trace += precision[(i, j)] * fit.sigma_mle[(j, i)];
                    }
                }
                Some(trace)
            }) {
                Some(trace) => {
                    -0.5 * t
                        * (k as f64 * libm::log(2.0 * std::f64::consts::PI)
                            + logdet_implied
                            + trace)
                }
                None => f64::NAN,
            };
            let mut row = lead_cells.clone();
            row.push(Cell::Number(fit.lags as f64));
            row.push(Cell::Number(fit.nobs as f64));
            row.push(Cell::Number(loglik));
            fit_table.row(row);
        }
        result.push(matrices.build());
        result.push(fit_table.build());
        Ok(result)
    }
}
