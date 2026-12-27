//! ARIMA and SARIMAX estimation by exact maximum likelihood.
//! Specification: `docs/literature/econ-ts.md`.

use stat_contract::{
    EngineError, ErrorCode, MethodDescriptor, MethodRequest, MethodResult, OptionSpec, Profile,
    ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_linalg::{Matrix, least_squares};
use stat_optim::{Control, bfgs, derivative, nelder_mead};
use stat_report::{Cell, Column};
use stat_ts::{Initial, LagPolynomial, StateSpace, Varying};

use crate::descriptives::table;
use crate::frame::{check_numeric, groups, split_cells, split_columns, w};
use crate::reg::reference;

use super::{
    EXOG, RESPONSE, design, err_short, normal_pvalue, ols, opt_usize, series, validate_unweighted,
};

const PROFILES: [Profile; 3] = [Profile::Neutral, Profile::Spss, Profile::Stata];

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(ArimaMethod);
    registry.register(SarimaxMethod);
}

fn box_jenkins_reinsel_2008() -> stat_contract::Reference {
    stat_contract::Reference::new(
        "box_jenkins_reinsel_2008",
        "Box, G. E. P., Jenkins, G. M., & Reinsel, G. C. (2008). Time series \
         analysis: forecasting and control (4th ed.). Wiley.",
        "Model ARIMA dan bentuk multiplikatif musiman.",
        "The ARIMA model and the multiplicative seasonal form.",
    )
    .verified()
}

fn durbin_koopman_2012() -> stat_contract::Reference {
    reference(
        "durbin_koopman_2012",
        "Durbin, J., & Koopman, S. J. (2012). Time series analysis by state space \
         methods (2nd ed.). Oxford University Press.",
        "10.1093/acprof:oso/9780199641178.001.0001",
        "Bentuk ruang-keadaan dan likelihood difus eksak.",
        "The state-space form and the exact diffuse likelihood.",
    )
}

/// Deterministic terms of the (differenced) ARIMA equation.
#[derive(Debug, Clone, Copy, PartialEq)]
enum TrendKind {
    N,
    C,
    Ct,
    T,
    Ctt,
}

impl TrendKind {
    fn names(self) -> Vec<&'static str> {
        match self {
            TrendKind::N => vec![],
            TrendKind::C => vec!["const"],
            TrendKind::Ct => vec!["const", "trend"],
            TrendKind::T => vec!["trend"],
            TrendKind::Ctt => vec!["const", "trend", "trend2"],
        }
    }

    fn value(self, time_1based: usize) -> Vec<f64> {
        let t = time_1based as f64;
        match self {
            TrendKind::N => vec![],
            TrendKind::C => vec![1.0],
            TrendKind::Ct => vec![1.0, t],
            TrendKind::T => vec![t],
            TrendKind::Ctt => vec![1.0, t, t * t],
        }
    }
}

/// The model orders.
#[derive(Clone, Copy)]
struct Orders {
    p: usize,
    d: usize,
    q: usize,
    sp: usize,
    sd: usize,
    sq: usize,
    s: usize,
}

impl Orders {
    fn has_seasonal(self) -> bool {
        self.sp > 0 || self.sd > 0 || self.sq > 0
    }
}

/// Unpacked parameters.
struct Params {
    phi: Vec<f64>,
    theta: Vec<f64>,
    big_phi: Vec<f64>,
    big_theta: Vec<f64>,
    beta_trend: Vec<f64>,
    beta_exog: Vec<f64>,
    sigma2: f64,
}

fn convolve(a: &[f64], b: &[f64]) -> Vec<f64> {
    let mut out = vec![0.0; a.len() + b.len() - 1];
    for (i, &x) in a.iter().enumerate() {
        for (j, &y) in b.iter().enumerate() {
            out[i + j] += x * y;
        }
    }
    out
}

/// Expanded AR polynomial `A(L) = phi(L) Phi(L^s)`, coefficients of
/// L^0, L^1, ... (a_0 = 1, a_i <= 0 parts).
fn expand_ar(phi: &[f64], big_phi: &[f64], s: usize) -> Vec<f64> {
    let mut a = vec![1.0];
    for (i, &c) in phi.iter().enumerate() {
        let mut factor = vec![0.0; i + 2];
        factor[0] = 1.0;
        factor[i + 1] = -c;
        a = convolve(&a, &factor);
    }
    for (j, &c) in big_phi.iter().enumerate() {
        let lag = (j + 1) * s;
        let mut factor = vec![0.0; lag + 1];
        factor[0] = 1.0;
        factor[lag] = -c;
        a = convolve(&a, &factor);
    }
    a
}

/// Expanded MA polynomial `B(L) = theta(L) Theta(L^s)`.
fn expand_ma(theta: &[f64], big_theta: &[f64], s: usize) -> Vec<f64> {
    let mut b = vec![1.0];
    for (i, &c) in theta.iter().enumerate() {
        let mut factor = vec![0.0; i + 2];
        factor[0] = 1.0;
        factor[i + 1] = c;
        b = convolve(&b, &factor);
    }
    for (j, &c) in big_theta.iter().enumerate() {
        let lag = (j + 1) * s;
        let mut factor = vec![0.0; lag + 1];
        factor[0] = 1.0;
        factor[lag] = c;
        b = convolve(&b, &factor);
    }
    b
}

/// Builds the state-space model and its initialisation at `params`.
/// Returns Err(()) when the parameters are unusable (unstable,
/// singular initialisation, non-finite).
fn build_model(
    orders: &Orders,
    params: &Params,
    n: usize,
    exog: Option<&[Vec<f64>]>,
    trend: TrendKind,
) -> Result<(StateSpace, Initial), ()> {
    let a_poly = expand_ar(&params.phi, &params.big_phi, orders.s.max(1));
    let b_poly = expand_ma(&params.theta, &params.big_theta, orders.s.max(1));
    let stable = |poly: &[f64]| -> bool {
        LagPolynomial::new(poly.to_vec())
            .map(|p| p.is_stable().unwrap_or(false))
            .unwrap_or(false)
    };
    if !stable(&a_poly) || !stable(&b_poly) {
        return Err(());
    }
    let p_star = a_poly.len() - 1;
    let q_star = b_poly.len() - 1;
    let r = p_star.max(1);
    let m_ar = r + q_star;
    let d = orders.d;
    let big_d = orders.sd;
    let s = orders.s;
    let reg_start = m_ar + d;
    let m = reg_start + big_d * s;
    let mut t = Matrix::zeros(m, m);
    // First ARMA row: u_{t+1} = sum_i (-a_i) u_{t+1-i} + sum_j b_j eps_{t+1-j}.
    let mut row1 = vec![0.0; m];
    for i in 0..p_star.min(r) {
        row1[i] = -a_poly[i + 1];
    }
    for j in 0..q_star {
        row1[r + j] = b_poly[j + 1];
    }
    for j in 0..m {
        t[(0, j)] = row1[j];
    }
    for i in 1..r {
        t[(i, i - 1)] = 1.0;
    }
    for jj in 1..q_star {
        t[(r + jj, r + jj - 1)] = 1.0;
    }
    // Accumulator states.
    for ii in 0..d {
        for j in 0..m {
            t[(m_ar + ii, j)] = row1[j];
        }
        for jj in ii..d {
            t[(m_ar + ii, m_ar + jj)] += 1.0;
        }
    }
    let lev0 = if d > 0 { m_ar } else { 0 };
    fn lev_row(level: usize, lev0: usize, reg_start: usize, s: usize, m: usize) -> Vec<f64> {
        let mut row = vec![0.0; m];
        if level == 0 {
            row[lev0] = 1.0;
            return row;
        }
        let prev = lev_row(level - 1, lev0, reg_start, s, m);
        row.copy_from_slice(&prev);
        row[reg_start + (level - 1) * s + (s - 1)] += 1.0;
        row
    }
    for jj in 0..big_d {
        let base = reg_start + jj * s;
        let head = lev_row(jj + 1, lev0, reg_start, s, m);
        for j in 0..m {
            t[(base, j)] = head[j];
        }
        for i in 1..s {
            t[(base + i, base + i - 1)] = 1.0;
        }
    }
    let z_row = lev_row(big_d, lev0, reg_start, s, m);
    let design_z = Matrix::from_fn(1, m, |_, j| z_row[j]);
    // Innovation direction.
    let mut rr = vec![0.0; m];
    rr[0] = 1.0;
    if q_star > 0 {
        rr[r] = 1.0;
    }
    for ii in 0..d {
        rr[m_ar + ii] = 1.0;
    }
    let q_mat = Matrix::from_fn(m, m, |i, j| params.sigma2 * rr[i] * rr[j]);
    // Intercepts: entry t (0-based) advances time t to t+1 and carries
    // the trend value at 1-based time t+2.
    let g = |time_1based: usize| -> f64 {
        trend
            .value(time_1based)
            .iter()
            .zip(&params.beta_trend)
            .map(|(x, b)| x * b)
            .sum()
    };
    let intercepts: Vec<Vec<f64>> = (0..n)
        .map(|time| {
            let gv = g(time + 2);
            let mut c = vec![0.0; m];
            c[0] = gv;
            for ii in 0..d {
                c[m_ar + ii] = gv;
            }
            c
        })
        .collect();
    let obs_intercept: Varying<Vec<f64>> = match exog {
        Some(x) => Varying::ByTime(
            (0..n)
                .map(|time| {
                    vec![
                        x.iter()
                            .enumerate()
                            .map(|(v, col)| col[time] * params.beta_exog[v])
                            .sum(),
                    ]
                })
                .collect(),
        ),
        None => Varying::Constant(vec![0.0]),
    };
    let model = StateSpace {
        design: Varying::Constant(design_z),
        observation_covariance: Varying::Constant(Matrix::zeros(1, 1)),
        observation_intercept: obs_intercept,
        transition: Varying::Constant(t.clone()),
        state_covariance: Varying::Constant(q_mat.clone()),
        state_intercept: Varying::ByTime(intercepts.clone()),
    };
    // Initialisation: ARMA block stationary (mean from the first
    // advance intercept, covariance from the Lyapunov iteration),
    // accumulators and registers diffuse.
    let mut mean = vec![0.0; m];
    let mut covariance = Matrix::zeros(m, m);
    if m_ar > 0 {
        let c0 = &intercepts[0];
        let block = Matrix::from_fn(m_ar, m_ar, |i, j| f64::from(u8::from(i == j)) - t[(i, j)]);
        let rhs: Vec<f64> = (0..m_ar).map(|i| c0[i]).collect();
        if rhs.iter().any(|v| *v != 0.0) {
            if let Ok(solved) = least_squares(&block, &rhs) {
                for i in 0..m_ar {
                    mean[i] = solved.coefficients[i];
                }
            }
        }
        let ta = Matrix::from_fn(m_ar, m_ar, |i, j| t[(i, j)]);
        let qa = Matrix::from_fn(m_ar, m_ar, |i, j| q_mat[(i, j)]);
        let mut p = qa.clone();
        for _ in 0..5_000 {
            let next = ta
                .multiply(&p)
                .and_then(|x| x.multiply(&ta.transpose()))
                .ok()
                .map(|x| Matrix::from_fn(m_ar, m_ar, |i, j| x[(i, j)] + qa[(i, j)]));
            let Some(next) = next else { break };
            let change = (0..m_ar)
                .map(|i| {
                    (0..m_ar)
                        .map(|j| (next[(i, j)] - p[(i, j)]).abs())
                        .fold(0.0, f64::max)
                })
                .fold(0.0, f64::max);
            p = next;
            let scale = (0..m_ar)
                .map(|i| {
                    (0..m_ar)
                        .map(|j| p[(i, j)])
                        .fold(0.0f64, |a, b| a.max(b.abs()))
                })
                .fold(0.0f64, f64::max);
            if change <= 1e-12 * (1.0 + scale) {
                break;
            }
        }
        for i in 0..m_ar {
            for j in 0..m_ar {
                covariance[(i, j)] = p[(i, j)];
            }
        }
    }
    let diffuse_cols = m - m_ar;
    let diffuse = Matrix::from_fn(m, diffuse_cols, |i, j| f64::from(u8::from(i == m_ar + j)));
    let initial = Initial {
        mean,
        covariance,
        diffuse,
    };
    Ok((model, initial))
}

/// Differencing operator `Delta^d Delta_s^sd` applied to a series
/// (the operators commute; the start index is `d + s*sd`).
fn differenced(y: &[f64], d: usize, sd: usize, s: usize) -> Vec<f64> {
    let mut v = y.to_vec();
    for _ in 0..d {
        v = v.windows(2).map(|w| w[1] - w[0]).collect();
    }
    if sd > 0 && s >= 2 {
        for _ in 0..sd {
            v = (s..v.len()).map(|i| v[i] - v[i - s]).collect();
        }
    }
    v
}

/// One fitted ARIMA/SARIMAX run.
struct ArimaFit {
    params: Params,
    loglik: f64,
    used_for_start: usize,
    n_params: usize,
    terms: Vec<String>,
    packed: Vec<f64>,
    hessian_inv_diag: Vec<f64>,
}

fn pack(orders: &Orders, trend: TrendKind, n_exog: usize, params: &Params) -> Vec<f64> {
    let mut x = Vec::new();
    x.extend(&params.phi);
    x.extend(&params.theta);
    x.extend(&params.big_phi);
    x.extend(&params.big_theta);
    x.extend(&params.beta_trend);
    x.extend(&params.beta_exog);
    x.push(libm::log(params.sigma2));
    let _ = (orders, trend, n_exog);
    x
}

fn unpack(orders: &Orders, trend: TrendKind, n_exog: usize, x: &[f64]) -> Params {
    let mut i = 0;
    let take = |i: &mut usize, count: usize| -> Vec<f64> {
        let v = x[*i..*i + count].to_vec();
        *i += count;
        v
    };
    let phi = take(&mut i, orders.p);
    let theta = take(&mut i, orders.q);
    let big_phi = take(&mut i, orders.sp);
    let big_theta = take(&mut i, orders.sq);
    let beta_trend = take(&mut i, trend.names().len());
    let beta_exog = take(&mut i, n_exog);
    let sigma2 = libm::exp(x[i]);
    Params {
        phi,
        theta,
        big_phi,
        big_theta,
        beta_trend,
        beta_exog,
        sigma2,
    }
}

fn evaluate(
    orders: &Orders,
    trend: TrendKind,
    exog: Option<&[Vec<f64>]>,
    y: &[f64],
    x: &[f64],
) -> Result<(f64, usize), ()> {
    let n_exog = exog.map_or(0, <[Vec<f64>]>::len);
    let params = unpack(orders, trend, n_exog, x);
    if !params
        .phi
        .iter()
        .chain(&params.theta)
        .chain(&params.big_phi)
        .chain(&params.big_theta)
        .chain(&params.beta_trend)
        .chain(&params.beta_exog)
        .all(|v| v.is_finite())
        || !params.sigma2.is_finite()
        || params.sigma2 <= 0.0
    {
        return Err(());
    }
    let (model, initial) = build_model(orders, &params, y.len(), exog, trend)?;
    let observations = Matrix::from_columns(y.len(), 1, y.to_vec()).map_err(|_| ())?;
    let filtered = model.filter(&observations, &initial).map_err(|_| ())?;
    if !filtered.log_likelihood.is_finite() {
        return Err(());
    }
    Ok((filtered.log_likelihood, filtered.used_for_start))
}

fn fit_arima(
    y: &[f64],
    orders: &Orders,
    trend: TrendKind,
    exog: Option<&[Vec<f64>]>,
    exog_names: &[String],
) -> Result<ArimaFit, EngineError> {
    let n = y.len();
    let n_exog = exog.map_or(0, <[Vec<f64>]>::len);
    // Start values from OLS on the differenced sample.
    let start0 = orders.d + orders.s * orders.sd;
    let w = differenced(y, orders.d, orders.sd, orders.s);
    let (mut beta_trend0, mut beta_exog0, sigma2_0) = if w.len() >= 2 {
        let mut cols: Vec<Vec<f64>> = Vec::new();
        for c in 0..trend.names().len() {
            cols.push(
                (0..w.len())
                    .map(|i| trend.value(start0 + i + 1)[c])
                    .collect(),
            );
        }
        if let Some(x) = exog {
            for col in x {
                let dx = differenced(col, orders.d, orders.sd, orders.s);
                cols.push(dx);
            }
        }
        if cols.is_empty() {
            (Vec::new(), Vec::new(), variance(&w))
        } else {
            match ols(&design(&cols, w.len()), &w) {
                Ok(fit) => {
                    let n_trend = trend.names().len();
                    let beta_trend = fit.beta[..n_trend].to_vec();
                    let beta_exog = fit.beta[n_trend..].to_vec();
                    let df = (w.len() - fit.rank).max(1) as f64;
                    (beta_trend, beta_exog, (fit.rss / df).max(1e-12))
                }
                Err(_) => (Vec::new(), Vec::new(), variance(&w)),
            }
        }
    } else {
        (Vec::new(), Vec::new(), variance(y))
    };
    while beta_trend0.len() < trend.names().len() {
        beta_trend0.push(0.0);
    }
    while beta_exog0.len() < n_exog {
        beta_exog0.push(0.0);
    }
    let start_params = Params {
        phi: vec![0.0; orders.p],
        theta: vec![0.0; orders.q],
        big_phi: vec![0.0; orders.sp],
        big_theta: vec![0.0; orders.sq],
        beta_trend: beta_trend0,
        beta_exog: beta_exog0,
        sigma2: sigma2_0.max(1e-12),
    };
    let x0 = pack(orders, trend, n_exog, &start_params);
    let objective = |x: &[f64]| -> f64 {
        match evaluate(orders, trend, exog, y, x) {
            Ok((llf, _)) => -llf,
            Err(()) => 1e10,
        }
    };
    let n_par = x0.len();
    let make_steps = |base: &Vec<f64>, scale: f64| -> Vec<f64> {
        base.iter()
            .enumerate()
            .map(|(i, v)| {
                if i + 1 == base.len() {
                    0.5 * scale
                } else {
                    (0.2 * v.abs() + 0.1) * scale
                }
            })
            .collect()
    };
    let control = |iterations: usize| Control {
        max_iterations: iterations,
        observer: None,
    };
    let mut best_x = x0.clone();
    let mut best_value = objective(&x0);
    if let Ok(minimum) = nelder_mead(objective, &x0, &make_steps(&x0, 1.0), control(2500)) {
        if minimum.value < best_value {
            best_value = minimum.value;
            best_x = minimum.x.clone();
        }
        let gradient_fn = |x: &[f64], grad: &mut [f64]| -> f64 {
            let g = derivative::gradient(objective, x);
            grad.copy_from_slice(&g);
            objective(x)
        };
        if let Ok(polished) = bfgs(gradient_fn, &minimum.x, control(500)) {
            if polished.value < best_value {
                best_value = polished.value;
                best_x = polished.x.clone();
            }
        }
        if let Ok(restarted) = nelder_mead(
            objective,
            &best_x.clone(),
            &make_steps(&best_x, 0.25),
            control(1500),
        ) {
            if restarted.value < best_value {
                best_value = restarted.value;
                best_x = restarted.x;
            }
        }
    }
    let (loglik, used_for_start) =
        evaluate(orders, trend, exog, y, &best_x).unwrap_or((f64::NAN, 0));
    let params = unpack(orders, trend, n_exog, &best_x);
    // Standard errors from the numerical Hessian of -loglik.
    let hessian_inv_diag = {
        let h = derivative::hessian(objective, &best_x);
        let mut diag = vec![f64::NAN; n_par];
        for j in 0..n_par {
            let mut e = vec![0.0; n_par];
            e[j] = 1.0;
            if let Ok(solved) = least_squares(&h, &e) {
                diag[j] = solved.coefficients[j];
            }
        }
        diag
    };
    let mut terms: Vec<String> = Vec::new();
    for i in 0..orders.p {
        terms.push(format!("ar{}", i + 1));
    }
    for i in 0..orders.q {
        terms.push(format!("ma{}", i + 1));
    }
    for i in 0..orders.sp {
        terms.push(format!("sar{}", i + 1));
    }
    for i in 0..orders.sq {
        terms.push(format!("sma{}", i + 1));
    }
    for name in trend.names() {
        terms.push(name.to_string());
    }
    for name in exog_names {
        terms.push(name.clone());
    }
    terms.push("sigma2".to_string());
    Ok(ArimaFit {
        params,
        loglik,
        used_for_start,
        n_params: n_par,
        terms,
        packed: best_x,
        hessian_inv_diag,
    })
}

fn variance(v: &[f64]) -> f64 {
    if v.len() < 2 {
        return 1.0;
    }
    let mean = v.iter().sum::<f64>() / v.len() as f64;
    let value: f64 = v.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / (v.len() - 1) as f64;
    if value > 0.0 { value } else { 1.0 }
}

fn orders_from(request: &MethodRequest) -> Orders {
    let period = opt_usize(request, "seasonal_period", 0);
    Orders {
        p: opt_usize(request, "p", 0),
        d: opt_usize(request, "d", 0),
        q: opt_usize(request, "q", 0),
        sp: opt_usize(request, "seasonal_p", 0),
        sd: opt_usize(request, "seasonal_d", 0),
        sq: opt_usize(request, "seasonal_q", 0),
        s: period,
    }
}

fn trend_from(request: &MethodRequest, orders: &Orders, auto: bool) -> TrendKind {
    match request.option_str("trend") {
        Some("ct") => TrendKind::Ct,
        Some("t") => TrendKind::T,
        Some("ctt") => TrendKind::Ctt,
        Some("n") => TrendKind::N,
        Some("c") => TrendKind::C,
        _ => {
            if auto && (orders.d > 0 || orders.sd > 0) {
                TrendKind::N
            } else {
                TrendKind::C
            }
        }
    }
}

fn validate_arima(
    cx: &ValidateCx<'_>,
    request: &MethodRequest,
    with_exog: bool,
) -> ValidationReport {
    let mut report = validate_unweighted(cx);
    report.merge(check_numeric(
        cx,
        &request.role(RESPONSE).to_vec(),
        RESPONSE,
    ));
    if with_exog && !request.role(EXOG).is_empty() {
        report.merge(check_numeric(cx, &request.role(EXOG).to_vec(), EXOG));
    }
    report
}

fn run_arima_method(
    cx: &mut RunCx<'_>,
    request: &MethodRequest,
    descriptor: MethodDescriptor,
    with_exog: bool,
) -> Result<MethodResult, EngineError> {
    let mut result = crate::frame::result_of(descriptor);
    let orders = orders_from(request);
    if orders.has_seasonal() && orders.s < 2 {
        return Err(EngineError::new(
            ErrorCode::InvalidRequest,
            "Untuk komponen musiman, panjang musim sedikitnya 2 harus diberikan.",
            "For seasonal terms a seasonal period of at least 2 must be given.",
        ));
    }
    let trend = trend_from(request, &orders, !with_exog);
    let lead = split_columns(&cx.data);
    let mut coefs = table("coefficients", w("Koefisien", "Coefficients"), &lead)
        .column(Column::text("term", w("Istilah", "Term")))
        .column(Column::num("estimate", w("Perkiraan", "Estimate"), 6))
        .column(Column::num("std_error", w("Galat baku", "Std. error"), 6))
        .column(Column::num("z", w("z", "z"), 6))
        .column(Column::num("p_value", w("Nilai-p", "p-value"), 6));
    let mut fit_table = table("fit", w("Kesesuaian", "Fit"), &lead)
        .column(Column::num(
            "log_likelihood",
            w("Log-likelihood", "Log-likelihood"),
            6,
        ))
        .column(Column::num("aic", w("AIC", "AIC"), 6))
        .column(Column::num("bic", w("BIC", "BIC"), 6))
        .column(Column::num("hqic", w("HQIC", "HQIC"), 6))
        .column(Column::num("sigma2", w("Sigma2", "Sigma2"), 10))
        .column(Column::int("nobs", w("Pengamatan", "Observations")))
        .column(Column::int("n_params", w("Parameter", "Parameters")));
    let names = request.role(RESPONSE).to_vec();
    let exog_names = if with_exog {
        request.role(EXOG).to_vec()
    } else {
        Vec::new()
    };
    let mut all_names = names.clone();
    all_names.extend(&exog_names);
    let client_groups = groups(cx, &mut result);
    for (index, group) in client_groups.iter().enumerate() {
        cx.progress((50 * index / client_groups.len().max(1)) as u8, "groups");
        cx.check_cancelled()?;
        let columns = series(group, &all_names)?;
        let y = &columns[0];
        let exog_cols: Vec<Vec<f64>> = if with_exog && !exog_names.is_empty() {
            columns[1..].to_vec()
        } else {
            Vec::new()
        };
        let exog_ref = if exog_cols.is_empty() {
            None
        } else {
            Some(exog_cols.as_slice())
        };
        if y.len() <= orders.d + orders.s * orders.sd + 1 {
            return Err(err_short(
                "Deretnya terlalu pendek untuk model yang diminta.",
                "The series is too short for the requested model.",
            ));
        }
        let fitted = fit_arima(y, &orders, trend, exog_ref, &exog_names)?;
        let lead_cells = split_cells(&group.split);
        let display: Vec<f64> = {
            let mut v = fitted.packed.clone();
            let last = v.len() - 1;
            v[last] = fitted.params.sigma2;
            v
        };
        for (j, term) in fitted.terms.iter().enumerate() {
            let se = if j + 1 == fitted.terms.len() {
                // sigma2: delta rule from log sigma2.
                let d = fitted.hessian_inv_diag[j];
                if d < 0.0 || d.is_nan() {
                    f64::NAN
                } else {
                    fitted.params.sigma2 * d.sqrt()
                }
            } else {
                let d = fitted.hessian_inv_diag[j];
                if d < 0.0 || d.is_nan() {
                    f64::NAN
                } else {
                    d.sqrt()
                }
            };
            let z = if se == 0.0 || se.is_nan() {
                f64::NAN
            } else {
                display[j] / se
            };
            let mut row = lead_cells.clone();
            row.push(Cell::name(term));
            row.push(Cell::Number(display[j]));
            row.push(Cell::Number(se));
            row.push(Cell::Number(z));
            row.push(Cell::Number(normal_pvalue(z)));
            coefs.row(row);
        }
        let k = fitted.n_params as f64;
        let n_eff = (y.len() - fitted.used_for_start).max(1) as f64;
        let aic = -2.0 * fitted.loglik + 2.0 * k;
        let bic = -2.0 * fitted.loglik + libm::log(n_eff) * k;
        let hqic = -2.0 * fitted.loglik + 2.0 * libm::log(libm::log(n_eff)) * k;
        let mut row = lead_cells.clone();
        row.push(Cell::Number(fitted.loglik));
        row.push(Cell::Number(aic));
        row.push(Cell::Number(bic));
        row.push(Cell::Number(hqic));
        row.push(Cell::Number(fitted.params.sigma2));
        row.push(Cell::Number(y.len() as f64));
        row.push(Cell::Number(fitted.n_params as f64));
        fit_table.row(row);
    }
    result.push(coefs.build());
    result.push(fit_table.build());
    Ok(result)
}

fn order_options(with_auto: bool) -> Vec<OptionSpec> {
    let trend_spec = if with_auto {
        OptionSpec::choice(
            "trend",
            "Deterministik",
            "Deterministics",
            &["auto", "c", "ct", "t", "ctt", "n"],
            "auto",
        )
    } else {
        OptionSpec::choice(
            "trend",
            "Deterministik",
            "Deterministics",
            &["c", "ct", "t", "ctt", "n"],
            "c",
        )
    };
    vec![
        OptionSpec::integer("p", "p", "p", 0).with_range(Some(0.0), None),
        OptionSpec::integer("d", "d", "d", 0).with_range(Some(0.0), None),
        OptionSpec::integer("q", "q", "q", 0).with_range(Some(0.0), None),
        OptionSpec::integer("seasonal_p", "P musiman", "Seasonal P", 0).with_range(Some(0.0), None),
        OptionSpec::integer("seasonal_d", "D musiman", "Seasonal D", 0).with_range(Some(0.0), None),
        OptionSpec::integer("seasonal_q", "Q musiman", "Seasonal Q", 0).with_range(Some(0.0), None),
        OptionSpec::integer("seasonal_period", "Panjang musim", "Seasonal period", 0)
            .with_range(Some(0.0), None),
        trend_spec,
    ]
}

struct ArimaMethod;

impl Method for ArimaMethod {
    fn descriptor(&self) -> MethodDescriptor {
        let mut descriptor = MethodDescriptor::new(
            "econ.ts.arima",
            "Model ARIMA dengan likelihood maksimum eksak",
            "ARIMA model by exact maximum likelihood",
        )
        .with_description(
            "Mengestimasi model ARIMA musiman dengan likelihood Gaussian \
             eksak dari filter Kalman difus eksak, termasuk galat baku \
             dari Hessian numerik.",
            "Estimates a seasonal ARIMA model with the exact Gaussian \
             likelihood from the exact diffuse Kalman filter, including \
             standard errors from the numerical Hessian.",
        )
        .with_profiles(&PROFILES)
        .with_slot(
            crate::frame::numeric_slot(RESPONSE, "Variabel terikat", "Response")
                .with_count(1, Some(1)),
        );
        for option in order_options(true) {
            descriptor = descriptor.with_option(option);
        }
        descriptor
            .with_verification(
                VerificationLevel::Published,
                &["statsmodels SARIMAX (BSD) on the WPI series (124 \
                     observations), ARIMA(1,1,1) with constant: intercept \
                     0.094303, ar1 0.874227, ma1 -0.412045, sigma2 0.525684, \
                     log-likelihood -135.351314, AIC 278.702628, BIC \
                     289.951365; on the airline series, \
                     ARIMA(0,1,1)(0,1,1)[12]: ma1 -0.308677, sma1 \
                     -0.107449, sigma2 135.42, log-likelihood -507.501484; \
                     see docs/literature/econ-ts.md"],
            )
            .with_reference(box_jenkins_reinsel_2008())
            .with_reference(durbin_koopman_2012())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_arima(cx, request, false)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        run_arima_method(cx, request, self.descriptor(), false)
    }
}

struct SarimaxMethod;

impl Method for SarimaxMethod {
    fn descriptor(&self) -> MethodDescriptor {
        let mut descriptor = MethodDescriptor::new(
            "econ.ts.sarimax",
            "Model SARIMAX dengan likelihood maksimum eksak",
            "SARIMAX model by exact maximum likelihood",
        )
        .with_description(
            "Mengestimasi model ARIMA musiman dengan regresor eksogen \
             (tingkat) melalui likelihood Gaussian eksak dari filter \
             Kalman difus eksak.",
            "Estimates a seasonal ARIMA model with exogenous (level) \
             regressors through the exact Gaussian likelihood of the \
             exact diffuse Kalman filter.",
        )
        .with_profiles(&PROFILES)
        .with_slot(
            crate::frame::numeric_slot(RESPONSE, "Variabel terikat", "Response")
                .with_count(1, Some(1)),
        )
        .with_slot(crate::frame::numeric_slot(EXOG, "Eksogen", "Exogenous").optional());
        for option in order_options(false) {
            descriptor = descriptor.with_option(option);
        }
        descriptor
            .with_verification(
                VerificationLevel::Published,
                &["statsmodels SARIMAX (BSD) exact-ML printed values: \
                     airline ARIMA(0,1,1)(0,1,1)[12] ma1 -0.308677, sma1 \
                     -0.107449, sigma2 135.42, log-likelihood -507.501484; \
                     WPI ARIMA(1,1,1) as in econ.ts.arima; see \
                     docs/literature/econ-ts.md"],
            )
            .with_reference(box_jenkins_reinsel_2008())
            .with_reference(durbin_koopman_2012())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_arima(cx, request, true)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        run_arima_method(cx, request, self.descriptor(), true)
    }
}
