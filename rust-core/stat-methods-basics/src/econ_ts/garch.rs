//! GARCH, EGARCH and GJR-GARCH estimation by Gaussian maximum likelihood.
//! Specification: `docs/literature/econ-ts.md`.

use stat_contract::{
    EngineError, ErrorCode, MethodDescriptor, MethodRequest, MethodResult, OptionSpec, Profile,
    ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_linalg::least_squares;
use stat_optim::{Control, OptimError, bfgs, derivative, nelder_mead};
use stat_report::{Cell, Column};

use crate::descriptives::table;
use crate::frame::{check_numeric, groups, split_cells, split_columns, w};
use crate::reg::reference;

use super::{RESPONSE, normal_pvalue, opt_usize, series, validate_unweighted};

const PROFILES: [Profile; 3] = [Profile::Neutral, Profile::Spss, Profile::Stata];

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(GarchMethod);
    registry.register(EgarchMethod);
    registry.register(GjrMethod);
}

fn engle_1982() -> stat_contract::Reference {
    reference(
        "engle_1982",
        "Engle, R. F. (1982). Autoregressive conditional heteroscedasticity \
         with estimates of the variance of United Kingdom inflation. \
         Econometrica, 50, 987-1007.",
        "10.2307/1912773",
        "Dasar heteroskedastisitas kondisional.",
        "The conditional-heteroskedasticity foundation.",
    )
}

fn bollerslev_1986() -> stat_contract::Reference {
    reference(
        "bollerslev_1986",
        "Bollerslev, T. (1986). Generalized autoregressive conditional \
         heteroskedasticity. Journal of Econometrics, 31, 307-327.",
        "10.1016/0304-4076(86)90063-1",
        "Model GARCH bersama istilah varians tertunda.",
        "The GARCH model with lagged conditional variances.",
    )
}

fn nelson_1991() -> stat_contract::Reference {
    reference(
        "nelson_1991",
        "Nelson, D. B. (1991). Conditional heteroskedasticity in asset \
         returns: A new approach. Econometrica, 59, 347-370.",
        "10.2307/2938260",
        "Model EGARCH log-varians.",
        "The EGARCH log-variance model.",
    )
}

fn glosten_jagannathan_runkle_1993() -> stat_contract::Reference {
    reference(
        "glosten_jagannathan_runkle_1993",
        "Glosten, L. R., Jagannathan, R., & Runkle, D. E. (1993). On the \
         relation between the expected value and the volatility of the \
         nominal excess return on stocks. Journal of Finance, 48, 1801-1843.",
        "10.1111/j.1540-6261.1993.tb05128.x",
        "Istilah asimetri GJR untuk guncangan negatif.",
        "The GJR asymmetry term for negative shocks.",
    )
}

/// Which conditional-variance recursion to estimate.
#[derive(Clone, Copy, PartialEq)]
enum VolKind {
    Garch,
    Egarch,
    Gjr,
}

/// Orders of one volatility model.
#[derive(Clone, Copy)]
struct VolSpec {
    kind: VolKind,
    p: usize,
    o: usize,
    q: usize,
    mean_const: bool,
}

impl VolSpec {
    /// Number of leading parameters before omega (the mean).
    fn mu_len(self) -> usize {
        usize::from(self.mean_const)
    }

    /// Slices of the packed vector [mu?] omega alpha gamma beta.
    fn parts(self, x: &[f64]) -> (f64, f64, &[f64], &[f64], &[f64]) {
        let m = self.mu_len();
        let mu = if self.mean_const { x[0] } else { 0.0 };
        let omega = x[m];
        let a = &x[m + 1..m + 1 + self.p];
        let g = &x[m + 1 + self.p..m + 1 + self.p + self.o];
        let b = &x[m + 1 + self.p + self.o..];
        (mu, omega, a, g, b)
    }

    fn terms(self) -> Vec<String> {
        let mut terms = Vec::new();
        if self.mean_const {
            terms.push("const".to_string());
        }
        terms.push("omega".to_string());
        for i in 0..self.p {
            terms.push(format!("alpha{}", i + 1));
        }
        for j in 0..self.o {
            terms.push(format!("gamma{}", j + 1));
        }
        for j in 0..self.q {
            terms.push(format!("beta{}", j + 1));
        }
        terms
    }
}

/// The 0.94-weighted mean of the first squared initial residuals,
/// held fixed during estimation (the reference convention).
fn backcast(e0: &[f64]) -> f64 {
    let tau = e0.len().min(75);
    let mut total = 0.0;
    let mut wsum = 0.0;
    for (i, e) in e0[..tau].iter().enumerate() {
        let weight = libm::pow(0.94, i as f64);
        total += weight * e * e;
        wsum += weight;
    }
    total / wsum
}

/// Conditional variances of the GARCH/GJR recursion; `None` outside
/// the admissible region.
fn garch_variances(
    _spec: VolSpec,
    e: &[f64],
    alphas: &[f64],
    gammas: &[f64],
    betas: &[f64],
    omega: f64,
    b: f64,
) -> Option<Vec<f64>> {
    let n = e.len();
    let mut s2 = vec![0.0; n];
    for t in 0..n {
        let mut value = omega;
        for (i, a) in alphas.iter().enumerate() {
            value += a * if t > i {
                e[t - 1 - i] * e[t - 1 - i]
            } else {
                b
            };
        }
        for (j, g) in gammas.iter().enumerate() {
            value += g * if t > j {
                let lag = e[t - 1 - j];
                if lag < 0.0 { lag * lag } else { 0.0 }
            } else {
                0.5 * b
            };
        }
        for (j, beta) in betas.iter().enumerate() {
            value += beta * if t > j { s2[t - 1 - j] } else { b };
        }
        if value <= 0.0 || !value.is_finite() {
            return None;
        }
        s2[t] = value;
    }
    Some(s2)
}

/// Conditional variances of the EGARCH recursion; `None` outside
/// the admissible region.
fn egarch_variances(
    _spec: VolSpec,
    e: &[f64],
    alphas: &[f64],
    gammas: &[f64],
    betas: &[f64],
    omega: f64,
    log_b: f64,
) -> Option<Vec<f64>> {
    let n = e.len();
    let c = (2.0 / std::f64::consts::PI).sqrt();
    let ln_max = libm::log(f64::MAX) - 0.1;
    let mut ls: Vec<f64> = vec![0.0; n];
    let mut z: Vec<f64> = vec![0.0; n];
    let mut s2: Vec<f64> = vec![0.0; n];
    for t in 0..n {
        let mut value = omega;
        for (i, a) in alphas.iter().enumerate() {
            if t > i {
                value += a * (z[t - 1 - i].abs() - c);
            }
        }
        for (j, g) in gammas.iter().enumerate() {
            if t > j {
                value += g * z[t - 1 - j];
            }
        }
        for (j, beta) in betas.iter().enumerate() {
            value += beta * if t > j { ls[t - 1 - j] } else { log_b };
        }
        if value > ln_max {
            value = ln_max;
        }
        let variance = libm::exp(value);
        if variance <= 0.0 || !variance.is_finite() {
            return None;
        }
        ls[t] = value;
        s2[t] = variance;
        z[t] = e[t] / variance.sqrt();
        if !z[t].is_finite() {
            return None;
        }
    }
    Some(s2)
}

/// Residuals and conditional variances at `x`; `None` when invalid.
fn model_at(spec: VolSpec, y: &[f64], x: &[f64], b: f64) -> Option<(Vec<f64>, Vec<f64>)> {
    let (mu, omega, alphas, gammas, betas) = spec.parts(x);
    let e: Vec<f64> = y.iter().map(|v| v - mu).collect();
    let s2 = if spec.kind == VolKind::Egarch {
        if b <= 0.0 || b.is_nan() {
            return None;
        }
        egarch_variances(spec, &e, alphas, gammas, betas, omega, libm::log(b))?
    } else {
        garch_variances(spec, &e, alphas, gammas, betas, omega, b)?
    };
    Some((e, s2))
}

/// Gaussian log-likelihood; `None` outside the admissible region.
fn loglik(spec: VolSpec, y: &[f64], x: &[f64], b: f64) -> Option<f64> {
    let (e, s2) = model_at(spec, y, x, b)?;
    let mut total = 0.0;
    for t in 0..e.len() {
        total -= libm::log(2.0 * std::f64::consts::PI * s2[t]) + e[t] * e[t] / s2[t];
    }
    let value = 0.5 * total;
    if value.is_finite() { Some(value) } else { None }
}

/// Squared hinge violations of the parameter constraints, scaled.
fn penalty(spec: VolSpec, x: &[f64], scale: f64) -> f64 {
    let (_, omega, alphas, gammas, betas) = spec.parts(x);
    let mut pen = 0.0;
    let hinge = |v: f64, pen: &mut f64| {
        if v > 0.0 {
            *pen += v * v;
        }
    };
    match spec.kind {
        VolKind::Egarch => {
            for beta in betas {
                hinge(-*beta, &mut pen);
            }
            hinge(betas.iter().sum::<f64>() - 0.999, &mut pen);
        }
        _ => {
            hinge(-omega / scale, &mut pen);
            for a in alphas {
                hinge(-*a, &mut pen);
            }
            for (j, g) in gammas.iter().enumerate() {
                let floor = if j < alphas.len() { -alphas[j] } else { 0.0 };
                hinge(floor - *g, &mut pen);
            }
            for beta in betas {
                hinge(-*beta, &mut pen);
            }
            let persistence = alphas.iter().sum::<f64>()
                + 0.5 * gammas.iter().sum::<f64>()
                + betas.iter().sum::<f64>();
            hinge(persistence - 0.999, &mut pen);
        }
    }
    pen
}

/// One fitted volatility model.
struct VolFit {
    x: Vec<f64>,
    llf: f64,
    se_diag: Vec<f64>,
    variances: Vec<f64>,
    npar: usize,
}

fn fit_vol(spec: VolSpec, y: &[f64]) -> Result<VolFit, EngineError> {
    let n = y.len();
    let y_mean = y.iter().sum::<f64>() / n as f64;
    let e0: Vec<f64> = if spec.mean_const {
        y.iter().map(|v| v - y_mean).collect()
    } else {
        y.to_vec()
    };
    let var0 = e0.iter().map(|v| v * v).sum::<f64>() / n as f64;
    if var0 <= 0.0 || !var0.is_finite() {
        return Err(EngineError::new(
            ErrorCode::InvalidRequest,
            "Deretnya konstan; model volatilitasnya tidak terdefinisi.",
            "The series is constant; the volatility model is undefined.",
        ));
    }
    let b = backcast(&e0);
    let sd0 = var0.sqrt();

    // Starting points in the reference spirit (persistence grid).
    let mut starts: Vec<Vec<f64>> = Vec::new();
    let mut push_start = |omega: f64, a_tot: f64, g_tot: f64, b_tot: f64| {
        let mut x = Vec::new();
        if spec.mean_const {
            x.push(y_mean);
        }
        x.push(omega);
        if spec.p > 0 {
            x.extend(std::iter::repeat_n(a_tot / spec.p as f64, spec.p));
        }
        if spec.o > 0 {
            x.extend(std::iter::repeat_n(g_tot / spec.o as f64, spec.o));
        }
        if spec.q > 0 {
            x.extend(std::iter::repeat_n(b_tot / spec.q as f64, spec.q));
        }
        starts.push(x);
    };
    if spec.kind == VolKind::Egarch {
        let log_target = libm::log(var0);
        for beta_tot in [0.7_f64, 0.9, 0.98] {
            let omega = (1.0 - beta_tot) * log_target;
            push_start(omega, 0.2, 0.0, beta_tot);
        }
        push_start((1.0 - 0.85) * log_target, 0.4, -0.1, 0.85);
        push_start((1.0 - 0.95) * log_target, 0.1, 0.0, 0.95);
        push_start((1.0 - 0.75) * log_target, 0.6, -0.2, 0.75);
    } else {
        let grid: [(f64, f64, f64); 5] = [
            (0.05, 0.0, 0.90),
            (0.15, 0.0, 0.85),
            (0.05, 0.10, 0.90),
            (0.25, 0.0, 0.75),
            (0.02, 0.0, 0.97),
        ];
        for (a_tot, gamma_tot, pers) in grid {
            let gamma_part = if spec.kind == VolKind::Gjr {
                gamma_tot
            } else {
                0.0
            };
            let b_tot = (pers - a_tot - 0.5 * gamma_part).max(0.0);
            let omega = (1.0 - pers) * var0;
            push_start(omega.max(1e-12), a_tot, gamma_part, b_tot);
        }
    }

    let objective = |x: &[f64]| -> f64 {
        let pen = penalty(spec, x, var0);
        match loglik(spec, y, x, b) {
            Some(ll) => -ll + 1e7 * pen,
            None => 1e10 + 1e7 * pen,
        }
    };
    let control = |iterations: usize| Control {
        max_iterations: iterations,
        observer: None,
    };
    let steps_of = |x: &[f64]| -> Vec<f64> {
        let m = spec.mu_len();
        (0..x.len())
            .map(|j| {
                let scale = if j < m {
                    sd0
                } else if j == m {
                    var0
                } else {
                    0.2
                };
                0.25 * x[j].abs() + 0.05 * scale
            })
            .collect()
    };

    // Score the starts and optimise the best two.
    starts.sort_by(|a, b2| {
        objective(a)
            .partial_cmp(&objective(b2))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    // A Nelder-Mead run that reaches its iteration limit still
    // returns its best point; accept it as a candidate.
    let run_nm = |start: &[f64], steps: &[f64], iterations: usize| -> Option<(Vec<f64>, f64)> {
        match nelder_mead(objective, start, steps, control(iterations)) {
            Ok(minimum) => Some((minimum.x, minimum.value)),
            Err(OptimError::IterationLimit { x, value }) => Some((x, value)),
            Err(_) => None,
        }
    };
    let mut best_x: Option<Vec<f64>> = None;
    let mut best_value = f64::INFINITY;
    for start in starts.iter() {
        if let Some((x_cand, value)) = run_nm(start, &steps_of(start), 4000)
            && value < best_value
        {
            best_value = value;
            best_x = Some(x_cand);
        }
    }
    let Some(mut best_x) = best_x else {
        return Err(EngineError::new(
            ErrorCode::InvalidRequest,
            "Estimasi model volatilitas gagal.",
            "The volatility model estimation failed.",
        ));
    };
    // BFGS polish, then a Nelder-Mead restart for safety.
    let gradient_fn = |x: &[f64], grad: &mut [f64]| -> f64 {
        let g = derivative::gradient(objective, x);
        grad.copy_from_slice(&g);
        objective(x)
    };
    if let Ok(polished) = bfgs(gradient_fn, &best_x, control(500))
        && polished.value < best_value
    {
        best_value = polished.value;
        best_x = polished.x;
    }
    for scale in [1.0, 0.25, 0.05] {
        let shrunk: Vec<f64> = steps_of(&best_x).iter().map(|step| step * scale).collect();
        if let Some((x_cand, value)) = run_nm(&best_x, &shrunk, 4000)
            && value < best_value
        {
            best_value = value;
            best_x = x_cand;
        }
    }
    // Deterministic coordinate polish: halving steps until no single
    // coordinate move improves the objective. This pins down flat
    // directions (such as the mean of an EGARCH) that the simplex
    // and quasi-Newton stops can leave loose.
    {
        let mut steps: Vec<f64> = steps_of(&best_x).iter().map(|step| step * 0.1).collect();
        for _ in 0..400 {
            let mut improved = false;
            for j in 0..best_x.len() {
                let base = best_x[j];
                for sign in [1.0, -1.0] {
                    let mut cand = best_x.clone();
                    cand[j] = base + sign * steps[j];
                    let value = objective(&cand);
                    if value < best_value {
                        best_value = value;
                        best_x = cand;
                        improved = true;
                        break;
                    }
                }
            }
            if !improved {
                let tiny = steps
                    .iter()
                    .zip(&best_x)
                    .all(|(step, x)| *step <= 1e-11 * (1.0 + x.abs()));
                if tiny {
                    break;
                }
                for step in &mut steps {
                    *step *= 0.5;
                }
            }
        }
    }

    let Some(llf) = loglik(spec, y, &best_x, b) else {
        return Err(EngineError::new(
            ErrorCode::InvalidRequest,
            "Estimasi model volatilitas gagal.",
            "The volatility model estimation failed.",
        ));
    };
    let (_, variances) = model_at(spec, y, &best_x, b).ok_or_else(|| {
        EngineError::new(
            ErrorCode::InvalidRequest,
            "Estimasi model volatilitas gagal.",
            "The volatility model estimation failed.",
        )
    })?;

    // Standard errors from the numerical Hessian of -loglik.
    let npar = best_x.len();
    let negllf = |x: &[f64]| match loglik(spec, y, x, b) {
        Some(v) => -v,
        None => 1e10,
    };
    let se_diag = {
        let h = derivative::hessian(negllf, &best_x);
        let mut diag = vec![f64::NAN; npar];
        for j in 0..npar {
            let mut e = vec![0.0; npar];
            e[j] = 1.0;
            if let Ok(solved) = least_squares(&h, &e) {
                diag[j] = solved.coefficients[j];
            }
        }
        diag
    };

    Ok(VolFit {
        x: best_x,
        llf,
        se_diag,
        variances,
        npar,
    })
}

fn run_vol(
    cx: &mut RunCx<'_>,
    request: &MethodRequest,
    spec_of: impl Fn(&MethodRequest) -> VolSpec,
    id: &str,
) -> Result<MethodResult, EngineError> {
    let descriptor = match id {
        "econ.ts.egarch" => EgarchMethod.descriptor(),
        "econ.ts.gjr_garch" => GjrMethod.descriptor(),
        _ => GarchMethod.descriptor(),
    };
    let mut result = crate::frame::result_of(descriptor);
    let spec = spec_of(request);
    let lead = split_columns(&cx.data);
    let terms = spec.terms();
    let mut coefs = table("coefficients", w("Koefisien", "Coefficients"), &lead)
        .column(Column::text("term", w("Suku", "Term")))
        .column(Column::num("estimate", w("Taksiran", "Estimate"), 10))
        .column(Column::num("std_error", w("Galat baku", "Std. error"), 10))
        .column(Column::num("z_value", w("z", "z"), 6))
        .column(Column::num("p_value", w("Nilai-p", "p-value"), 6));
    let mut fit_table = table("fit", w("Kesesuaian", "Fit"), &lead)
        .column(Column::num(
            "log_likelihood",
            w("Log-likelihood", "Log-likelihood"),
            6,
        ))
        .column(Column::num("aic", w("AIC", "AIC"), 6))
        .column(Column::num("bic", w("BIC", "BIC"), 6))
        .column(Column::int("nobs", w("Pengamatan", "Observations")))
        .column(Column::int("n_params", w("Parameter", "Parameters")));
    let mut var_table = table(
        "variance",
        w("Varians kondisional", "Conditional variance"),
        &lead,
    )
    .column(Column::int("index", w("Indeks", "Index")))
    .column(Column::num(
        "conditional_variance",
        w("Varians", "Variance"),
        10,
    ));
    let names = request.role(RESPONSE).to_vec();
    let client_groups = groups(cx, &mut result);
    for (index, group) in client_groups.iter().enumerate() {
        cx.progress((50 * index / client_groups.len().max(1)) as u8, "groups");
        cx.check_cancelled()?;
        let data = series(group, &names)?;
        let y = &data[0];
        if y.len() < 3 {
            return Err(super::err_short(
                "Deretnya terlalu pendek untuk model volatilitas.",
                "The series is too short for the volatility model.",
            ));
        }
        if spec.p + spec.o + spec.q == 0 {
            return Err(EngineError::new(
                ErrorCode::InvalidRequest,
                "Model volatilitas membutuhkan setidaknya satu suku ARCH, GARCH atau asimetri.",
                "The volatility model needs at least one ARCH, GARCH or asymmetry term.",
            ));
        }
        let fitted = fit_vol(spec, y)?;
        let lead_cells = split_cells(&group.split);
        for (j, term) in terms.iter().enumerate() {
            let est = fitted.x[j];
            let d = fitted.se_diag[j];
            let se = if d < 0.0 || d.is_nan() {
                f64::NAN
            } else {
                d.sqrt()
            };
            let z = if se == 0.0 || se.is_nan() {
                f64::NAN
            } else {
                est / se
            };
            let mut row = lead_cells.clone();
            row.push(Cell::name(term));
            row.push(Cell::Number(est));
            row.push(Cell::Number(se));
            row.push(Cell::Number(z));
            row.push(Cell::Number(normal_pvalue(z)));
            coefs.row(row);
        }
        let n = y.len() as f64;
        let k = fitted.npar as f64;
        let mut row = lead_cells.clone();
        row.push(Cell::Number(fitted.llf));
        row.push(Cell::Number(-2.0 * fitted.llf + 2.0 * k));
        row.push(Cell::Number(-2.0 * fitted.llf + k * libm::log(n)));
        row.push(Cell::Number(y.len() as f64));
        row.push(Cell::Number(fitted.npar as f64));
        fit_table.row(row);
        for (i, v) in fitted.variances.iter().enumerate() {
            let mut row = lead_cells.clone();
            row.push(Cell::Number((i + 1) as f64));
            row.push(Cell::Number(*v));
            var_table.row(row);
        }
    }
    result.push(coefs.build());
    result.push(fit_table.build());
    result.push(var_table.build());
    Ok(result)
}

fn validate_response(cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
    let mut report = validate_unweighted(cx);
    report.merge(check_numeric(cx, request.role(RESPONSE), RESPONSE));
    report
}

fn mean_spec(request: &MethodRequest) -> bool {
    request.option_str("mean").unwrap_or("constant") != "zero"
}

struct GarchMethod;

impl Method for GarchMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new("econ.ts.garch", "Model GARCH", "GARCH model")
            .with_description(
                "Mengestimasi model GARCH(p,q) dengan likelihood Gaussian \
             maksimum: varians kondisional mengikuti \
             ω + Σ αᵢ ε²ᵢ + Σ βⱼ σ²ⱼ atas galat model rerata.",
                "Estimates a GARCH(p,q) model by Gaussian maximum likelihood: \
             the conditional variance follows ω + Σ αᵢ ε²ᵢ + Σ βⱼ σ²ⱼ \
             of the mean-model errors.",
            )
            .with_profiles(&PROFILES)
            .with_slot(
                crate::frame::numeric_slot(RESPONSE, "Variabel terikat", "Response")
                    .with_count(1, Some(1)),
            )
            .with_option(OptionSpec::integer("p", "p", "p", 1).with_range(Some(0.0), None))
            .with_option(OptionSpec::integer("q", "q", "q", 1).with_range(Some(0.0), None))
            .with_option(OptionSpec::choice(
                "mean",
                "Rerata",
                "Mean",
                &["constant", "zero"],
                "constant",
            ))
            .with_verification(
                VerificationLevel::Published,
                &[
                    "arch GARCH(1,1) on 100*diff-log realgdp (n=202): mu 0.85174873, \
               omega 0.03322788, alpha1 0.23643621, beta1 0.74852538, \
               log-likelihood -244.59051100550636; see docs/literature/econ-ts.md",
                ],
            )
            .with_reference(engle_1982())
            .with_reference(bollerslev_1986())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_response(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        if opt_usize(request, "p", 1) + opt_usize(request, "q", 1) == 0 {
            return Err(EngineError::new(
                ErrorCode::InvalidRequest,
                "Model GARCH membutuhkan setidaknya satu suku ARCH atau GARCH.",
                "The GARCH model needs at least one ARCH or GARCH term.",
            ));
        }
        run_vol(
            cx,
            request,
            |r| VolSpec {
                kind: VolKind::Garch,
                p: opt_usize(r, "p", 1),
                o: 0,
                q: opt_usize(r, "q", 1),
                mean_const: mean_spec(r),
            },
            "econ.ts.garch",
        )
    }
}

struct EgarchMethod;

impl Method for EgarchMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new("econ.ts.egarch", "Model EGARCH", "EGARCH model")
            .with_description(
                "Mengestimasi model EGARCH(p,o,q) dengan likelihood Gaussian \
             maksimum: log varians kondisional mengikuti suku |z| dan z \
             tertunda serta log varians tertunda.",
                "Estimates an EGARCH(p,o,q) model by Gaussian maximum \
             likelihood: the log conditional variance follows lagged |z| \
             and z terms and lagged log variances.",
            )
            .with_profiles(&PROFILES)
            .with_slot(
                crate::frame::numeric_slot(RESPONSE, "Variabel terikat", "Response")
                    .with_count(1, Some(1)),
            )
            .with_option(OptionSpec::integer("p", "p", "p", 1).with_range(Some(0.0), None))
            .with_option(OptionSpec::integer("o", "o", "o", 1).with_range(Some(0.0), None))
            .with_option(OptionSpec::integer("q", "q", "q", 1).with_range(Some(0.0), None))
            .with_option(OptionSpec::choice(
                "mean",
                "Rerata",
                "Mean",
                &["constant", "zero"],
                "constant",
            ))
            .with_verification(
                VerificationLevel::Published,
                &[
                    "arch EGARCH(1,1,1) on 100*diff-log realgdp (n=202): mu 0.85478153, \
               omega -0.05251856, alpha1 0.48012854, gamma1 -0.15456501, \
               beta1 0.86292913, log-likelihood -240.64338283817273; \
               see docs/literature/econ-ts.md",
                ],
            )
            .with_reference(nelson_1991())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_response(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        run_vol(
            cx,
            request,
            |r| VolSpec {
                kind: VolKind::Egarch,
                p: opt_usize(r, "p", 1),
                o: opt_usize(r, "o", 1),
                q: opt_usize(r, "q", 1),
                mean_const: mean_spec(r),
            },
            "econ.ts.egarch",
        )
    }
}

struct GjrMethod;

impl Method for GjrMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new("econ.ts.gjr_garch", "Model GJR-GARCH", "GJR-GARCH model")
            .with_description(
                "Mengestimasi model GJR-GARCH(p,o,q) dengan likelihood \
             Gaussian maksimum: varians kondisional GARCH ditambah \
             suku asimetri untuk galat negatif.",
                "Estimates a GJR-GARCH(p,o,q) model by Gaussian maximum \
             likelihood: the GARCH conditional variance plus an \
             asymmetry term for negative errors.",
            )
            .with_profiles(&PROFILES)
            .with_slot(
                crate::frame::numeric_slot(RESPONSE, "Variabel terikat", "Response")
                    .with_count(1, Some(1)),
            )
            .with_option(OptionSpec::integer("p", "p", "p", 1).with_range(Some(0.0), None))
            .with_option(OptionSpec::integer("o", "o", "o", 1).with_range(Some(0.0), None))
            .with_option(OptionSpec::integer("q", "q", "q", 1).with_range(Some(0.0), None))
            .with_option(OptionSpec::choice(
                "mean",
                "Rerata",
                "Mean",
                &["constant", "zero"],
                "constant",
            ))
            .with_verification(
                VerificationLevel::Published,
                &[
                    "arch GJR-GARCH(1,1,1) on 100*diff-log realgdp (n=202): mu 0.87233896, \
               omega 0.05637906, alpha1 0.1705032, gamma1 0.30347899, \
               beta1 0.64910704, log-likelihood -243.18561828321032; \
               see docs/literature/econ-ts.md",
                ],
            )
            .with_reference(glosten_jagannathan_runkle_1993())
            .with_reference(bollerslev_1986())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_response(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        run_vol(
            cx,
            request,
            |r| VolSpec {
                kind: VolKind::Gjr,
                p: opt_usize(r, "p", 1),
                o: opt_usize(r, "o", 1),
                q: opt_usize(r, "q", 1),
                mean_const: mean_spec(r),
            },
            "econ.ts.gjr_garch",
        )
    }
}
