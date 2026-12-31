//! Unit-root tests: Augmented Dickey-Fuller, Phillips-Perron, KPSS and
//! Zivot-Andrews. Specification: `docs/literature/econ-ts.md`.

use stat_contract::{
    EngineError, ErrorCode, MethodDescriptor, MethodRequest, MethodResult, OptionSpec, Profile,
    ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_linalg::Matrix;
use stat_math::summation::dot;
use stat_report::{Cell, Column, TableBuilder, Words};

use crate::descriptives::table;
use crate::frame::{check_numeric, groups, split_cells, split_columns, w};
use crate::reg::reference;

use super::tables::{Det, ZaModel};
use super::{
    Fit, RESPONSE, ceil_max_lag, design, det_columns, err_constant, err_short, is_constant, ols,
    opt_usize, reason_aliased, series, validate_unweighted,
};

const PROFILES: [Profile; 3] = [Profile::Neutral, Profile::Spss, Profile::Stata];

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(AdfMethod);
    registry.register(PpMethod);
    registry.register(KpssMethod);
    registry.register(ZaMethod);
}

fn dickey_fuller_1979() -> stat_contract::Reference {
    reference(
        "dickey_fuller_1979",
        "Dickey, D. A., & Fuller, W. A. (1979). Distribution of the estimators for \
         autoregressive time series with a unit root. Journal of the American \
         Statistical Association, 74, 427-431.",
        "10.1080/01621459.1979.10482531",
        "Regresi uji akar satuan dan distribusi statistiknya.",
        "The unit-root test regression and the statistic's distribution.",
    )
}

fn said_dickey_1984() -> stat_contract::Reference {
    reference(
        "said_dickey_1984",
        "Said, S. E., & Dickey, D. A. (1984). Testing for unit roots in \
         autoregressive-moving average models of unknown order. Biometrika, 71, 599-607.",
        "10.1093/biomet/71.3.599",
        "Regresi ADF dengan lag-lag beda untuk galat ARMA.",
        "The ADF regression with differenced lags for ARMA errors.",
    )
}

fn mackinnon_1996() -> stat_contract::Reference {
    stat_contract::Reference::new(
        "mackinnon_1996",
        "MacKinnon, J. G. (1996). Numerical distribution functions for unit root and \
         cointegration tests. Journal of Applied Econometrics, 11, 601-618.",
        "Fungsi distribusi numerik dan permukaan nilai-p untuk uji akar satuan.",
        "Numerical distribution functions and p-value response surfaces.",
    )
    .verified()
}

fn phillips_perron_1988() -> stat_contract::Reference {
    reference(
        "phillips_perron_1988",
        "Phillips, P. C. B., & Perron, P. (1988). Testing for a unit root in time \
         series regression. Biometrika, 75, 335-346.",
        "10.1093/biomet/75.2.335",
        "Koreksi nonparametrik Z(t) dan Z(alpha) untuk autokorelasi galat.",
        "The nonparametric Z(t) and Z(alpha) corrections for autocorrelated errors.",
    )
}

fn kpss_1992() -> stat_contract::Reference {
    reference(
        "kpss_1992",
        "Kwiatkowski, D., Phillips, P. C. B., Schmidt, P., & Shin, Y. (1992). \
         Testing the null hypothesis of stationarity against the alternative of a \
         unit root. Journal of Econometrics, 54, 159-178.",
        "10.1016/0304-4076(92)90104-Y",
        "Statistik LM stasioneritas dan nilai kritisnya.",
        "The stationarity LM statistic and its critical values.",
    )
}

fn zivot_andrews_1992() -> stat_contract::Reference {
    reference(
        "zivot_andrews_1992",
        "Zivot, E., & Andrews, D. W. K. (1992). Further evidence on the great crash, \
         the oil-price shock, and the unit-root hypothesis. Journal of Business & \
         Economic Statistics, 10, 251-270.",
        "10.1080/07350015.1992.10509904",
        "Uji akar satuan dengan satu patahan struktural endogen.",
        "The unit-root test with one endogenous structural break.",
    )
}

/// Why the information criterion was not computed.
fn reason_no_ic() -> Words {
    w(
        "kriteria informasi tidak dipakai",
        "no information criterion was used",
    )
}

/// One row of a coefficients table (lead cells already included).
fn coef_row(lead: &[Cell], term: &str, estimate: f64, se: f64) -> Vec<Cell> {
    let mut row = lead.to_vec();
    let t = if se == 0.0 || se.is_nan() {
        f64::NAN
    } else {
        estimate / se
    };
    row.push(Cell::name(term));
    row.push(Cell::Number(estimate));
    row.push(Cell::or(se, &reason_aliased()));
    row.push(Cell::or(t, &reason_aliased()));
    row
}

fn coef_table(id: &str, lead: &[Column]) -> TableBuilder {
    let mut builder = table(id, w("Koefisien regresi", "Regression coefficients"), lead);
    builder = builder
        .column(Column::text("term", w("Istilah", "Term")))
        .column(Column::num("estimate", w("Perkiraan", "Estimate"), 6))
        .column(Column::num("std_error", w("Galat baku", "Std. error"), 6))
        .column(Column::num(
            "t_statistic",
            w("Statistik t", "t statistic"),
            6,
        ));
    builder
}

fn validate_response(cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
    let mut report = validate_unweighted(cx);
    report.merge(check_numeric(cx, request.role(RESPONSE), RESPONSE));
    report
}

// ---------------------------------------------------------------- ADF

/// How the augmenting lag count is chosen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Autolag {
    Aic,
    Bic,
    TStat,
    None,
}

impl Autolag {
    fn from_key(key: &str) -> Self {
        match key {
            "bic" => Autolag::Bic,
            "t-stat" => Autolag::TStat,
            "none" => Autolag::None,
            _ => Autolag::Aic,
        }
    }
}

/// The fitted ADF regression and its test quantities.
pub(crate) struct AdfFit {
    pub stat: f64,
    pub p_value: f64,
    pub critical: [f64; 3],
    pub lags: usize,
    pub nobs: usize,
    pub ic: Option<f64>,
    pub terms: Vec<String>,
    pub fit: Fit,
}

/// The ADF design at lag `p` on the common sample (rows determined by
/// `pmax`), returning (terms, design, response, level column index).
fn adf_design(
    y: &[f64],
    det: Det,
    p: usize,
    pmax: usize,
) -> (Vec<String>, Matrix, Vec<f64>, usize) {
    let n = y.len();
    let start = pmax + 1;
    let rows = n - start;
    let (det_names, det_cols) =
        det_columns(det, &(start..n).map(|t| (t + 1) as f64).collect::<Vec<_>>());
    let mut columns = det_cols;
    let mut terms: Vec<String> = det_names.iter().map(|s| s.to_string()).collect();
    columns.push((0..rows).map(|i| y[start + i - 1]).collect());
    terms.push("level".to_string());
    let level_index = columns.len() - 1;
    for lag in 1..=p {
        columns.push(
            (0..rows)
                .map(|i| {
                    let t = start + i;
                    y[t - lag] - y[t - lag - 1]
                })
                .collect(),
        );
        terms.push(format!("lag{lag}_diff"));
    }
    let response: Vec<f64> = (0..rows).map(|i| y[start + i] - y[start + i - 1]).collect();
    (terms, design(&columns, rows), response, level_index)
}

/// The t-stat threshold of the `t-stat` lag rule: Phi^-1(0.95).
const TSTAT_LIMIT: f64 = 1.6448536269514722;

/// Augmented Dickey-Fuller on one series.
pub(crate) fn adf_fit(
    y: &[f64],
    det: Det,
    autolag: Autolag,
    max_lag_req: usize,
) -> Result<AdfFit, EngineError> {
    let n = y.len();
    if n < 3 {
        return Err(err_short(
            "Deretnya terlalu pendek untuk uji ADF.",
            "The series is too short for the ADF test.",
        ));
    }
    if is_constant(y) {
        return Err(err_constant());
    }
    let bound = (n / 2) as i64 - det.count() as i64 - 1;
    if bound < 0 {
        return Err(err_short(
            "Deretnya terlalu pendek untuk uji ADF yang diminta.",
            "The series is too short for the requested ADF test.",
        ));
    }
    let pmax = if max_lag_req == 0 {
        ceil_max_lag(n).min(bound as usize)
    } else if max_lag_req > bound as usize {
        return Err(EngineError::new(
            ErrorCode::InvalidRequest,
            format!(
                "Lag maksimum {max_lag_req} melebihi batas yang dapat diestimasi untuk deret ini."
            ),
            format!(
                "The maximum lag {max_lag_req} exceeds the largest estimable order for this series."
            ),
        ));
    } else {
        max_lag_req
    };

    let evaluate = |p: usize, design_pmax: usize| -> (Vec<String>, Fit, usize) {
        let (terms, x, response, level_index) = adf_design(y, det, p, design_pmax);
        let fit = ols(&x, &response).unwrap_or_else(|_| Fit {
            beta: vec![f64::NAN; terms.len()],
            resid: vec![f64::NAN; response.len()],
            rss: f64::NAN,
            rank: 0,
            dropped: Vec::new(),
            xtx_inv: Matrix::zeros(terms.len(), terms.len()),
        });
        (terms, fit, level_index)
    };

    let nobs_common = n - pmax - 1;
    let ic_of = |fit: &Fit, p: usize| -> f64 {
        let k = (det.count() + 1 + p) as f64;
        let base = nobs_common as f64 * libm::log(fit.rss / nobs_common as f64);
        match autolag {
            Autolag::Aic => base + 2.0 * k,
            Autolag::Bic => base + libm::log(nobs_common as f64) * k,
            _ => f64::NAN,
        }
    };

    let (lags, ic) = match autolag {
        Autolag::None => (pmax, None),
        Autolag::TStat => {
            let mut p = pmax;
            loop {
                if p == 0 {
                    break;
                }
                let (_, fit, _) = evaluate(p, pmax);
                let se = fit.se();
                let last = se.len() - 1;
                let t = if se[last].is_nan() || se[last] == 0.0 {
                    0.0
                } else {
                    (fit.beta[last] / se[last]).abs()
                };
                if t >= TSTAT_LIMIT {
                    break;
                }
                p -= 1;
            }
            (p, None)
        }
        Autolag::Aic | Autolag::Bic => {
            let mut best = (0usize, f64::INFINITY);
            for p in 0..=pmax {
                let (_, fit, _) = evaluate(p, pmax);
                let value = ic_of(&fit, p);
                if value < best.1 {
                    best = (p, value);
                }
            }
            (best.0, Some(best.1))
        }
    };

    // The reported regression is refit on its own maximal sample, as in
    // the reference implementation: selection used the common sample.
    let (terms, fit, level_index) = evaluate(lags, lags);
    let nobs = n - lags - 1;
    let se = fit.se();
    let stat = if se[level_index] == 0.0 || se[level_index].is_nan() {
        f64::NAN
    } else {
        fit.beta[level_index] / se[level_index]
    };
    let p_value = super::tables::mackinnon_pvalue(det, 1, stat).unwrap_or(f64::NAN);
    let critical = super::tables::mackinnon_critical(det, 1, nobs).unwrap_or([f64::NAN; 3]);
    Ok(AdfFit {
        stat,
        p_value,
        critical,
        lags,
        nobs,
        ic,
        terms,
        fit,
    })
}

fn det_from_option(request: &MethodRequest, key: &str, default: Det) -> Det {
    match request.option_str(key) {
        Some("n") => Det::N,
        Some("ct") => Det::Ct,
        Some("ctt") => Det::Ctt,
        Some("c") => Det::C,
        _ => default,
    }
}

struct AdfMethod;

impl AdfMethod {
    fn run_adf(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let descriptor = self.descriptor();
        let mut result = crate::frame::result_of(descriptor);
        let det = det_from_option(request, "regression", Det::C);
        let autolag = Autolag::from_key(request.option_str("autolag").unwrap_or("aic"));
        let max_lag = opt_usize(request, "max_lag", 0);
        let lead = split_columns(&cx.data);
        let mut test = table("test", w("Uji ADF", "ADF test"), &lead)
            .column(Column::num("statistic", w("Statistik", "Statistic"), 6))
            .column(Column::num("p_value", w("Nilai-p", "p-value"), 6))
            .column(Column::int("used_lags", w("Lag terpakai", "Used lags")))
            .column(Column::int("nobs", w("Pengamatan", "Observations")))
            .column(Column::num("ic_best", w("IC terbaik", "Best IC"), 6))
            .column(Column::num("critical_1", w("Kritis 1%", "1% critical"), 6))
            .column(Column::num("critical_5", w("Kritis 5%", "5% critical"), 6))
            .column(Column::num(
                "critical_10",
                w("Kritis 10%", "10% critical"),
                6,
            ));
        let mut coefs = coef_table("coefficients", &lead);
        let names = request.role(RESPONSE).to_vec();
        let client_groups = groups(cx, &mut result);
        for (index, group) in client_groups.iter().enumerate() {
            cx.progress((50 * index / client_groups.len().max(1)) as u8, "groups");
            cx.check_cancelled()?;
            let columns = series(group, &names)?;
            let y = &columns[0];
            let fitted = adf_fit(y, det, autolag, max_lag)?;
            let lead_cells = split_cells(&group.split);
            let mut row = lead_cells.clone();
            row.push(Cell::Number(fitted.stat));
            row.push(Cell::Number(fitted.p_value));
            row.push(Cell::Number(fitted.lags as f64));
            row.push(Cell::Number(fitted.nobs as f64));
            row.push(match fitted.ic {
                Some(value) => Cell::Number(value),
                None => Cell::Undefined(reason_no_ic()),
            });
            row.push(Cell::Number(fitted.critical[0]));
            row.push(Cell::Number(fitted.critical[1]));
            row.push(Cell::Number(fitted.critical[2]));
            test.row(row);
            let se = fitted.fit.se();
            for (j, term) in fitted.terms.iter().enumerate() {
                coefs.row(coef_row(&lead_cells, term, fitted.fit.beta[j], se[j]));
            }
        }
        result.push(test.build());
        result.push(coefs.build());
        Ok(result)
    }
}

impl Method for AdfMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "econ.ts.unitroot_adf",
            "Uji unit-root Augmented Dickey-Fuller",
            "Augmented Dickey-Fuller unit-root test",
        )
        .with_description(
            "Uji hipotesis akar satuan pada regresi Augmented Dickey-Fuller dengan \
             deterministik tetap atau tren, lag-lag beda, dan pilihan jumlah lag \
             otomatis.",
            "Tests the unit-root hypothesis in the Augmented Dickey-Fuller \
             regression with deterministic terms, differenced lags, and automatic \
             lag-count selection.",
        )
        .with_profiles(&PROFILES)
        .with_slot(
            crate::frame::numeric_slot(RESPONSE, "Variabel terikat", "Response")
                .with_count(1, Some(1)),
        )
        .with_option(OptionSpec::choice(
            "regression",
            "Deterministik",
            "Deterministics",
            &["n", "c", "ct", "ctt"],
            "c",
        ))
        .with_option(OptionSpec::choice(
            "autolag",
            "Pemilihan lag",
            "Lag selection",
            &["aic", "bic", "t-stat", "none"],
            "aic",
        ))
        .with_option(
            OptionSpec::integer("max_lag", "Lag maksimum", "Maximum lag", 0)
                .with_range(Some(0.0), None),
        )
        .with_verification(
            VerificationLevel::Published,
            &[
                "statsmodels adfuller on the sunspots series as printed in the \
                 stationarity notebook: statistic -2.837781, p-value 0.053076, \
                 8 lags, 300 observations, critical values \
                 -3.452337/-2.871223/-2.571929; on macrodata unemp: -2.53646, \
                 p-value 0.10685, 9 lags, 193 observations; recomputed with statsmodels 0.15.0 (P-104); see \
                 docs/literature/econ-ts.md",
            ],
        )
        .with_reference(dickey_fuller_1979())
        .with_reference(said_dickey_1984())
        .with_reference(mackinnon_1996())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_response(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        self.run_adf(cx, request)
    }
}

// ---------------------------------------------------------------- PP

/// The fitted Phillips-Perron regression and both statistics.
pub(crate) struct PpFit {
    pub tau_stat: f64,
    pub rho_stat: f64,
    pub lags: usize,
    pub nobs: usize,
    pub terms: Vec<String>,
    pub fit: Fit,
}

/// Bartlett-kernel Newey-West long-run variance of `u` with divisor n.
fn newey_west(u: &[f64], lags: usize) -> f64 {
    let n = u.len() as f64;
    let mut value = dot(u, u);
    for lag in 1..=lags.min(u.len() - 1) {
        let weight = 1.0 - lag as f64 / (lags + 1) as f64;
        let cov: f64 = (lag..u.len()).map(|t| u[t] * u[t - lag]).sum();
        value += 2.0 * weight * cov;
    }
    value / n
}

/// Phillips-Perron on one series (`det` may not be `Ctt`).
pub(crate) fn pp_fit(y: &[f64], det: Det, lags_req: usize) -> Result<PpFit, EngineError> {
    let n = y.len();
    if n < 3 {
        return Err(err_short(
            "Deretnya terlalu pendek untuk uji Phillips-Perron.",
            "The series is too short for the Phillips-Perron test.",
        ));
    }
    if is_constant(y) {
        return Err(err_constant());
    }
    let rows = n - 1;
    if det.count() + 2 > rows {
        return Err(err_short(
            "Deretnya terlalu pendek untuk regresi Phillips-Perron yang diminta.",
            "The series is too short for the requested Phillips-Perron regression.",
        ));
    }
    let lags = if lags_req == 0 {
        ceil_max_lag(n).min(rows - 1)
    } else if lags_req >= rows {
        return Err(EngineError::new(
            ErrorCode::InvalidRequest,
            format!("Jumlah lag {lags_req} melebihi panjang deret."),
            format!("The lag count {lags_req} exceeds the length of the series."),
        ));
    } else {
        lags_req
    };
    // With deterministic terms the centred series is used on both sides.
    let centred: Vec<f64> = if det == Det::N {
        y.to_vec()
    } else {
        let mean = dot(&vec![1.0; n], y) / n as f64;
        y.iter().map(|v| v - mean).collect()
    };
    let times: Vec<f64> = (1..=rows).map(|t| t as f64).collect();
    let (det_names, det_cols) = det_columns(det, &times);
    let mut columns = det_cols;
    let mut terms: Vec<String> = det_names.iter().map(|s| s.to_string()).collect();
    columns.push(centred[..rows].to_vec());
    terms.push("level".to_string());
    let level_index = columns.len() - 1;
    let response: Vec<f64> = centred[1..].to_vec();
    let fit = ols(&design(&columns, rows), &response)?;
    let se = fit.se();
    let rho = fit.beta[level_index];
    let sigma = se[level_index];
    let s2 = fit.sigma2();
    let gamma0 = fit.rss / rows as f64;
    let lam2 = newey_west(&fit.resid, lags);
    let (tau_stat, rho_stat) = if lam2 > 0.0 && s2 > 0.0 && sigma.is_finite() && sigma > 0.0 {
        let t_rho = (rho - 1.0) / sigma;
        let tau = (gamma0 / lam2).sqrt() * t_rho
            - 0.5 * ((lam2 - gamma0) / lam2.sqrt()) * (rows as f64 * sigma / s2.sqrt());
        let rho_stat = rows as f64 * (rho - 1.0)
            - 0.5 * (rows as f64 * rows as f64 * sigma * sigma / s2) * (lam2 - gamma0);
        (tau, rho_stat)
    } else {
        (f64::NAN, f64::NAN)
    };
    Ok(PpFit {
        tau_stat,
        rho_stat,
        lags,
        nobs: rows,
        terms,
        fit,
    })
}

struct PpMethod;

impl PpMethod {
    fn run_pp(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let descriptor = self.descriptor();
        let mut result = crate::frame::result_of(descriptor);
        let det = det_from_option(request, "trend", Det::Ct);
        let use_rho = request.option_str("test_type") == Some("rho");
        let lags_req = opt_usize(request, "lags", 0);
        let lead = split_columns(&cx.data);
        let mut test = table(
            "test",
            w("Uji Phillips-Perron", "Phillips-Perron test"),
            &lead,
        )
        .column(Column::num("statistic", w("Statistik", "Statistic"), 6))
        .column(Column::num("p_value", w("Nilai-p", "p-value"), 6))
        .column(Column::num("statistic_tau", w("Z(t)", "Z(t)"), 6))
        .column(Column::num("statistic_rho", w("Z(alpha)", "Z(alpha)"), 6))
        .column(Column::int("lags", w("Lag", "Lags")))
        .column(Column::int("nobs", w("Pengamatan", "Observations")))
        .column(Column::num("critical_1", w("Kritis 1%", "1% critical"), 6))
        .column(Column::num("critical_5", w("Kritis 5%", "5% critical"), 6))
        .column(Column::num(
            "critical_10",
            w("Kritis 10%", "10% critical"),
            6,
        ));
        let mut coefs = coef_table("coefficients", &lead);
        let names = request.role(RESPONSE).to_vec();
        let client_groups = groups(cx, &mut result);
        for (index, group) in client_groups.iter().enumerate() {
            cx.progress((50 * index / client_groups.len().max(1)) as u8, "groups");
            cx.check_cancelled()?;
            let columns = series(group, &names)?;
            let y = &columns[0];
            let fitted = pp_fit(y, det, lags_req)?;
            let (stat, p_value, critical) = if use_rho {
                (
                    fitted.rho_stat,
                    super::tables::pp_z_pvalue(det, fitted.rho_stat),
                    super::tables::pp_z_critical(det, fitted.nobs),
                )
            } else {
                (
                    fitted.tau_stat,
                    super::tables::pp_t_pvalue(det, fitted.tau_stat),
                    super::tables::pp_t_critical(det, fitted.nobs),
                )
            };
            let lead_cells = split_cells(&group.split);
            let mut row = lead_cells.clone();
            row.push(Cell::Number(stat));
            row.push(Cell::Number(p_value));
            row.push(Cell::Number(fitted.tau_stat));
            row.push(Cell::Number(fitted.rho_stat));
            row.push(Cell::Number(fitted.lags as f64));
            row.push(Cell::Number(fitted.nobs as f64));
            row.push(Cell::Number(critical[0]));
            row.push(Cell::Number(critical[1]));
            row.push(Cell::Number(critical[2]));
            test.row(row);
            let se = fitted.fit.se();
            for (j, term) in fitted.terms.iter().enumerate() {
                coefs.row(coef_row(&lead_cells, term, fitted.fit.beta[j], se[j]));
            }
        }
        result.push(test.build());
        result.push(coefs.build());
        Ok(result)
    }
}

impl Method for PpMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "econ.ts.unitroot_pp",
            "Uji unit-root Phillips-Perron",
            "Phillips-Perron unit-root test",
        )
        .with_description(
            "Uji hipotesis akar satuan dengan koreksi nonparametrik \
             Phillips-Perron untuk autokorelasi dan heteroskedastisitas \
             galat: statistik Z(t) dan Z(alpha) dari regresi level.",
            "Tests the unit-root hypothesis with the Phillips-Perron \
             nonparametric correction for autocorrelated errors: the Z(t) \
             and Z(alpha) statistics from the levels regression.",
        )
        .with_profiles(&PROFILES)
        .with_slot(
            crate::frame::numeric_slot(RESPONSE, "Variabel terikat", "Response")
                .with_count(1, Some(1)),
        )
        .with_option(OptionSpec::choice(
            "trend",
            "Deterministik",
            "Deterministics",
            &["n", "c", "ct"],
            "ct",
        ))
        .with_option(OptionSpec::choice(
            "test_type",
            "Statistik utama",
            "Primary statistic",
            &["tau", "rho"],
            "tau",
        ))
        .with_option(OptionSpec::integer("lags", "Lag", "Lags", 0).with_range(Some(0.0), None))
        .with_verification(
            VerificationLevel::Published,
            &[
                "arch PhillipsPerron printed fixture on diff-log macrodata cpi \
                 (202 observations), trend c and 12 lags: Z(t) -7.8076799, \
                 Z(alpha) -108.1560572; automatic lags (15): Z(t) -8.13557848; \
                 trend ct automatic: Z(t) -8.20215821, Z(alpha) \
                 -120.32706602; see docs/literature/econ-ts.md",
            ],
        )
        .with_reference(phillips_perron_1988())
        .with_reference(mackinnon_1996())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_response(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        self.run_pp(cx, request)
    }
}

// ---------------------------------------------------------------- KPSS

/// The fitted KPSS statistic and its interpolated p-value.
pub(crate) struct KpssFit {
    pub stat: f64,
    pub p_value: f64,
    pub lags: usize,
    pub nobs: usize,
    pub boundary: bool,
}

/// KPSS critical points (statistic, p-value) per regression.
fn kpss_points(det: Det) -> [(f64, f64); 4] {
    match det {
        Det::Ct => [(0.119, 0.10), (0.146, 0.05), (0.176, 0.025), (0.216, 0.01)],
        _ => [(0.347, 0.10), (0.463, 0.05), (0.574, 0.025), (0.739, 0.01)],
    }
}

/// The Bartlett long-run variance of residuals `e` at `lags` lags.
fn bartlett_variance(e: &[f64], lags: usize) -> f64 {
    let n = e.len() as f64;
    let mut value = dot(e, e);
    for lag in 1..=lags.min(e.len() - 1) {
        let weight = 1.0 - lag as f64 / (lags + 1) as f64;
        let cov: f64 = (lag..e.len()).map(|t| e[t] * e[t - lag]).sum();
        value += 2.0 * weight * cov;
    }
    value / n
}

/// The Hobijn-Otrok-Pesaran-Shin-Smith plug-in lag count.
fn kpss_auto_lags(e: &[f64]) -> usize {
    let n = e.len();
    let q = libm::pow(n as f64, 2.0 / 9.0) as usize;
    let gamma = |lag: usize| -> f64 { (lag..n).map(|t| e[t] * e[t - lag]).sum::<f64>() / n as f64 };
    let (mut s0, mut s1) = (gamma(0), 0.0);
    for lag in 1..=q.min(n - 1) {
        s0 += 2.0 * gamma(lag);
        s1 += 2.0 * lag as f64 * gamma(lag);
    }
    if s0 <= 0.0 || s1 <= 0.0 {
        return 0;
    }
    let lags = (1.1447 * libm::pow(s1 / s0, 2.0 / 3.0) * libm::pow(n as f64, 1.0 / 3.0)) as usize;
    lags.min(n - 1)
}

/// KPSS on one series (`det` is `C` or `Ct`).
pub(crate) fn kpss_fit(
    y: &[f64],
    det: Det,
    lags_req: usize,
    legacy: bool,
) -> Result<KpssFit, EngineError> {
    let n = y.len();
    if n < 3 {
        return Err(err_short(
            "Deretnya terlalu pendek untuk uji KPSS.",
            "The series is too short for the KPSS test.",
        ));
    }
    if is_constant(y) {
        return Err(err_constant());
    }
    if lags_req > n - 1 {
        return Err(EngineError::new(
            ErrorCode::InvalidRequest,
            format!("Jumlah lag {lags_req} melebihi panjang deret."),
            format!("The lag count {lags_req} exceeds the length of the series."),
        ));
    }
    let times: Vec<f64> = (1..=n).map(|t| t as f64).collect();
    let (_, det_cols) = det_columns(det, &times);
    let fit = ols(&design(&det_cols, n), y)?;
    let e = &fit.resid;
    let lags = if lags_req > 0 {
        lags_req
    } else if legacy {
        ceil_max_lag(n).min(n - 1)
    } else {
        kpss_auto_lags(e)
    };
    let s2 = bartlett_variance(e, lags);
    let mut partial = 0.0;
    let mut eta = 0.0;
    for &value in e {
        partial += value;
        eta += partial * partial;
    }
    eta /= (n as f64) * (n as f64);
    let stat = eta / s2;
    let points = kpss_points(det);
    let boundary = stat < points[0].0 || stat > points[3].0;
    let p_value = if stat <= points[0].0 {
        points[0].1
    } else if stat >= points[3].0 {
        points[3].1
    } else {
        let mut p = points[3].1;
        for window in points.windows(2) {
            if stat >= window[0].0 && stat <= window[1].0 {
                let f = (stat - window[0].0) / (window[1].0 - window[0].0);
                p = window[0].1 + f * (window[1].1 - window[0].1);
                break;
            }
        }
        p
    };
    Ok(KpssFit {
        stat,
        p_value,
        lags,
        nobs: n,
        boundary,
    })
}

struct KpssMethod;

impl KpssMethod {
    fn run_kpss(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let descriptor = self.descriptor();
        let mut result = crate::frame::result_of(descriptor);
        let det = det_from_option(request, "regression", Det::C);
        let lags_req = opt_usize(request, "lags", 0);
        let legacy = request.option_bool("legacy").unwrap_or(false);
        let lead = split_columns(&cx.data);
        let mut test = table("test", w("Uji KPSS", "KPSS test"), &lead)
            .column(Column::num("statistic", w("Statistik", "Statistic"), 6))
            .column(Column::num("p_value", w("Nilai-p", "p-value"), 6))
            .column(Column::int("lags", w("Lag", "Lags")))
            .column(Column::int("nobs", w("Pengamatan", "Observations")))
            .column(Column::num(
                "critical_10",
                w("Kritis 10%", "10% critical"),
                6,
            ))
            .column(Column::num("critical_5", w("Kritis 5%", "5% critical"), 6))
            .column(Column::num(
                "critical_2_5",
                w("Kritis 2,5%", "2.5% critical"),
                6,
            ))
            .column(Column::num("critical_1", w("Kritis 1%", "1% critical"), 6));
        let points = kpss_points(det);
        let names = request.role(RESPONSE).to_vec();
        let warned = std::cell::Cell::new(false);
        let client_groups = groups(cx, &mut result);
        for (index, group) in client_groups.iter().enumerate() {
            cx.progress((50 * index / client_groups.len().max(1)) as u8, "groups");
            cx.check_cancelled()?;
            let columns = series(group, &names)?;
            let y = &columns[0];
            let fitted = kpss_fit(y, det, lags_req, legacy)?;
            if fitted.boundary && !warned.get() {
                warned.set(true);
                result.warn(
                    "W_P_BOUNDARY",
                    "Nilai-p KPSS berada di luar tabel dan dibandingkan dengan batas terdekat.",
                    "The KPSS p-value lies outside the table and is clamped to the nearest bound.",
                );
            }
            let mut row = split_cells(&group.split);
            row.push(Cell::Number(fitted.stat));
            row.push(Cell::Number(fitted.p_value));
            row.push(Cell::Number(fitted.lags as f64));
            row.push(Cell::Number(fitted.nobs as f64));
            for (stat, _) in points {
                row.push(Cell::Number(stat));
            }
            test.row(row);
        }
        result.push(test.build());
        Ok(result)
    }
}

impl Method for KpssMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "econ.ts.unitroot_kpss",
            "Uji stasioneritas KPSS",
            "KPSS stationarity test",
        )
        .with_description(
            "Uji hipotesis nol stasioneritas di sekitar rata-rata atau tren \
             dengan statistik Lagrange-multiplier KPSS dan varians jangka \
             panjang Bartlett.",
            "Tests the null hypothesis of stationarity around a mean or a \
             trend with the KPSS Lagrange-multiplier statistic and a \
             Bartlett long-run variance.",
        )
        .with_profiles(&PROFILES)
        .with_slot(
            crate::frame::numeric_slot(RESPONSE, "Variabel terikat", "Response")
                .with_count(1, Some(1)),
        )
        .with_option(OptionSpec::choice(
            "regression",
            "Deterministik",
            "Deterministics",
            &["c", "ct"],
            "c",
        ))
        .with_option(OptionSpec::integer("lags", "Lag", "Lags", 0).with_range(Some(0.0), None))
        .with_option(OptionSpec::boolean("legacy", "Lag legacy", "Legacy lags", false).advanced())
        .with_verification(
            VerificationLevel::Published,
            &["statsmodels kpss on the sunspots series as printed in the \
                 stationarity notebook: regression c, automatic lags 0.669866 \
                 (p-value 0.016285, 7 lags); legacy lags 0.446646 (p-value \
                 0.057049, 16 lags); on macrodata unemp 0.231990 (p-value 0.10, \
                 9 lags); see docs/literature/econ-ts.md"],
        )
        .with_reference(kpss_1992())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_response(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        self.run_kpss(cx, request)
    }
}

// ---------------------------------------------------------------- ZA

/// The fitted Zivot-Andrews search result.
pub(crate) struct ZaFit {
    pub stat: f64,
    pub p_value: f64,
    pub lags: usize,
    pub nobs: usize,
    pub break_index: usize,
    pub critical: [f64; 3],
}

/// Zivot-Andrews with a fixed lag count; `trim` is the fraction trimmed
/// at each end. The dummy construction follows the arch/urca form
/// verified against the printed fixtures.
pub(crate) fn za_fit(
    y: &[f64],
    model: ZaModel,
    lags: usize,
    trim: f64,
) -> Result<ZaFit, EngineError> {
    let n = y.len();
    if n < 6 {
        return Err(err_short(
            "Deretnya terlalu pendek untuk uji Zivot-Andrews.",
            "The series is too short for the Zivot-Andrews test.",
        ));
    }
    if is_constant(y) {
        return Err(err_constant());
    }
    let dy: Vec<f64> = y.windows(2).map(|w| w[1] - w[0]).collect();
    let trimcnt = (n as f64 * trim) as usize;
    let rows_of = |bp: usize| -> Option<(Matrix, Vec<f64>, usize)> {
        if bp <= lags + 1 {
            return None;
        }
        let start = lags;
        let count = (n - 1) - start;
        let mut columns: Vec<Vec<f64>> = vec![vec![1.0; count]];
        let tau = |r: usize| (r + 1) as f64;
        if model != ZaModel::B {
            columns.push(
                (0..count)
                    .map(|i| f64::from((tau(start + i) as usize) >= bp))
                    .collect(),
            );
        }
        columns.push((0..count).map(|i| tau(start + i)).collect());
        if model != ZaModel::A {
            columns.push(
                (0..count)
                    .map(|i| {
                        let t = tau(start + i);
                        if model == ZaModel::B {
                            (t - bp as f64 + 1.0).max(0.0)
                        } else if tau(start + i) as usize >= bp {
                            t - bp as f64 + 2.0
                        } else {
                            0.0
                        }
                    })
                    .collect(),
            );
        }
        let level_index = columns.len();
        columns.push((0..count).map(|i| y[start + i]).collect());
        for lag in 1..=lags {
            columns.push((0..count).map(|i| dy[start + i - lag]).collect());
        }
        let response: Vec<f64> = (0..count).map(|i| dy[start + i]).collect();
        Some((design(&columns, count), response, level_index))
    };

    let mut best: Option<(f64, usize, usize)> = None;
    for bp in (trimcnt + 1)..=(n - trimcnt) {
        let Some((x, response, level_index)) = rows_of(bp) else {
            continue;
        };
        let Ok(fit) = ols(&x, &response) else {
            continue;
        };
        let se = fit.se();
        if se[level_index].is_nan() || se[level_index] == 0.0 {
            continue;
        }
        let stat = fit.beta[level_index] / se[level_index];
        let nobs = response.len();
        if best.is_none_or(|(value, _, _)| stat < value) {
            best = Some((stat, bp, nobs));
        }
    }
    let Some((stat, bp, nobs)) = best else {
        return Err(err_short(
            "Tidak ada kandidat patahan yang dapat diestimasi untuk deret ini.",
            "No feasible break candidate can be estimated for this series.",
        ));
    };
    Ok(ZaFit {
        stat,
        p_value: super::tables::za_pvalue(model, stat),
        lags,
        nobs,
        break_index: bp,
        critical: [
            super::tables::za_critical(model, 1.0),
            super::tables::za_critical(model, 5.0),
            super::tables::za_critical(model, 10.0),
        ],
    })
}

struct ZaMethod;

impl ZaMethod {
    fn run_za(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let descriptor = self.descriptor();
        let mut result = crate::frame::result_of(descriptor);
        let model = match request.option_str("model") {
            Some("b") => ZaModel::B,
            Some("c") => ZaModel::C,
            _ => ZaModel::A,
        };
        let method = request.option_str("method").unwrap_or("t-stat");
        let fixed_lags = opt_usize(request, "lags", 1);
        let max_lags = opt_usize(request, "max_lags", 0);
        let trim = request.option_f64("trim").unwrap_or(0.15);
        if !(0.0..0.5).contains(&trim) {
            return Err(EngineError::new(
                ErrorCode::InvalidRequest,
                "Porsi trim harus berada di antara 0 dan 0,5.",
                "The trim proportion must lie between 0 and 0.5.",
            ));
        }
        let lead = split_columns(&cx.data);
        let mut test = table("test", w("Uji Zivot-Andrews", "Zivot-Andrews test"), &lead)
            .column(Column::num("statistic", w("Statistik", "Statistic"), 6))
            .column(Column::num("p_value", w("Nilai-p", "p-value"), 6))
            .column(Column::int("used_lags", w("Lag terpakai", "Used lags")))
            .column(Column::int("nobs", w("Pengamatan", "Observations")))
            .column(Column::int(
                "break_index",
                w("Indeks patahan", "Break index"),
            ))
            .column(Column::num("critical_1", w("Kritis 1%", "1% critical"), 6))
            .column(Column::num("critical_5", w("Kritis 5%", "5% critical"), 6))
            .column(Column::num(
                "critical_10",
                w("Kritis 10%", "10% critical"),
                6,
            ));
        let names = request.role(RESPONSE).to_vec();
        let client_groups = groups(cx, &mut result);
        for (index, group) in client_groups.iter().enumerate() {
            cx.progress((50 * index / client_groups.len().max(1)) as u8, "groups");
            cx.check_cancelled()?;
            let columns = series(group, &names)?;
            let y = &columns[0];
            let lags = if method == "fixed" {
                fixed_lags
            } else {
                let autolag = Autolag::from_key(method);
                adf_fit(y, Det::Ct, autolag, max_lags)?.lags
            };
            let fitted = za_fit(y, model, lags, trim)?;
            let mut row = split_cells(&group.split);
            row.push(Cell::Number(fitted.stat));
            row.push(Cell::Number(fitted.p_value));
            row.push(Cell::Number(fitted.lags as f64));
            row.push(Cell::Number(fitted.nobs as f64));
            row.push(Cell::Number(fitted.break_index as f64));
            row.push(Cell::Number(fitted.critical[0]));
            row.push(Cell::Number(fitted.critical[1]));
            row.push(Cell::Number(fitted.critical[2]));
            test.row(row);
        }
        result.push(test.build());
        Ok(result)
    }
}

impl Method for ZaMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "econ.ts.unitroot_zivot_andrews",
            "Uji unit-root Zivot-Andrews dengan patahan struktural",
            "Zivot-Andrews unit-root test with a structural break",
        )
        .with_description(
            "Uji hipotesis akar satuan melawan alternatif stasioner dengan \
             satu patahan struktural yang lokasinya dicari dari data \
             (model A: patahan level, B: patahan tren, C: keduanya).",
            "Tests the unit-root hypothesis against a stationary alternative \
             with one structural break whose location is searched from the \
             data (model A: level break, B: trend break, C: both).",
        )
        .with_profiles(&PROFILES)
        .with_slot(
            crate::frame::numeric_slot(RESPONSE, "Variabel terikat", "Response")
                .with_count(1, Some(1)),
        )
        .with_option(OptionSpec::choice(
            "model",
            "Model patahan",
            "Break model",
            &["a", "b", "c"],
            "a",
        ))
        .with_option(OptionSpec::choice(
            "method",
            "Pemilihan lag",
            "Lag selection",
            &["fixed", "t-stat", "aic", "bic"],
            "t-stat",
        ))
        .with_option(OptionSpec::integer("lags", "Lag", "Lags", 1).with_range(Some(0.0), None))
        .with_option(
            OptionSpec::integer("max_lags", "Lag maksimum", "Maximum lag", 0)
                .with_range(Some(0.0), None),
        )
        .with_option(
            OptionSpec::float("trim", "Porsi trim", "Trim proportion", 0.15)
                .with_range(Some(0.0), Some(0.5)),
        )
        .with_verification(
            VerificationLevel::Published,
            &["arch ZivotAndrews on the urca fixture series as printed: \
                 REAL_GNP (model a, 8 lags) -5.57615, p-value 0.00312; \
                 GNP_DEFLATOR (model a, t-stat search to 8 lags) -4.12155 at \
                 5 lags, p-value 0.28024; STOCK_PRICES (model c, t-stat \
                 search to 8) -5.60689 at 1 lag, p-value 0.00894; \
                 REAL_GNP_QTR (model b, t-stat search to 12) -3.02761, \
                 p-value 0.63993; see docs/literature/econ-ts.md"],
        )
        .with_reference(zivot_andrews_1992())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_response(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        self.run_za(cx, request)
    }
}
