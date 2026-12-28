//! Marginal effects after a fitted OLS/logit/probit/Poisson model.
//! Specification: `docs/literature/econ-micro.md`.

use stat_contract::{
    EngineError, MethodDescriptor, MethodRequest, MethodResult, OptionSpec, ValidationReport,
    VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_linalg::Matrix;
use stat_math::special::{normal_cdf, normal_pdf};
use stat_report::{Cell, Column, Words};

use crate::descriptives::table;
use crate::frame::{result_of, w};
use crate::glm::poisson;
use crate::reg::coefficients::{cross_weighted, logit_binary, ols};
use crate::reg::{
    RegData, build_numeric, intercept_option_spec, opt_cell, p_z, reason_df,
    reason_singular, row_of, scale_lead,
};

use super::{err_invalid, invert_spd, probit_fit, validate_micro};

fn bartus_2005() -> stat_contract::Reference {
    crate::reg::reference(
        "bartus_2005",
        "Bartus, T. (2005). Estimation of marginal effects using margeff. The Stata Journal, 5, 309.",
        "10.1177/1536867X0500500303",
        "Efek marginal rata-rata dan metode delta untuk model respons biner.",
        "Average marginal effects and the delta method for binary-response models.",
    )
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

/// A fitted model: parameters, full covariance, fitted means, kind.
struct FittedModel {
    beta: Vec<f64>,
    cov: Matrix,
    mu: Vec<f64>,
    kind: ModelKind,
}

fn fit_model(data: &RegData, kind: ModelKind) -> Option<FittedModel> {
    let x = &data.x;
    let y = &data.y;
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
            Some(FittedModel {
                beta,
                cov,
                mu: fit.fitted.clone(),
                kind,
            })
        }
        ModelKind::Logit => {
            let fit = logit_binary(x, y)?;
            let weights: Vec<f64> = fit
                .fitted
                .iter()
                .map(|&p| p * (1.0 - p))
                .collect();
            let info = cross_weighted(x, &weights);
            let cov = invert_spd(&info)?;
            Some(FittedModel {
                beta: fit.beta,
                cov,
                mu: fit.fitted.clone(),
                kind,
            })
        }
        ModelKind::Probit => {
            let fit = probit_fit(x, y)?;
            let cov = invert_spd(&fit.info)?;
            let mu = mean_at(ModelKind::Probit, x, &fit.beta);
            Some(FittedModel {
                beta: fit.beta,
                cov,
                mu,
                kind,
            })
        }
        ModelKind::Poisson => {
            let fit = poisson(x, y)?;
            let info = cross_weighted(x, &fit.fitted);
            let cov = invert_spd(&info)?;
            Some(FittedModel {
                beta: fit.beta,
                cov,
                mu: fit.fitted.clone(),
                kind,
            })
        }
    }
}

/// Mean response `mu` at design rows `x` under `beta` for the model kind.
fn mean_at(kind: ModelKind, x: &Matrix, beta: &[f64]) -> Vec<f64> {
    let (n, k) = (x.rows(), x.columns());
    (0..n)
        .map(|i| {
            let eta: f64 = (0..k).map(|j| x[(i, j)] * beta[j]).sum();
            match kind {
                ModelKind::Ols => eta,
                ModelKind::Logit => {
                    if eta >= 0.0 {
                        1.0 / (1.0 + libm::exp(-eta))
                    } else {
                        let e = libm::exp(eta);
                        e / (1.0 + e)
                    }
                }
                ModelKind::Probit => normal_cdf(eta),
                ModelKind::Poisson => libm::exp(eta),
            }
        })
        .collect()
}

/// Derivative factor `dmu_i/deta_i` at design rows under `beta`.
fn deriv_at(kind: ModelKind, x: &Matrix, beta: &[f64], mu: &[f64]) -> Vec<f64> {
    let (n, k) = (x.rows(), x.columns());
    (0..n)
        .map(|i| match kind {
            ModelKind::Ols => 1.0,
            ModelKind::Logit => mu[i] * (1.0 - mu[i]),
            ModelKind::Probit => {
                let eta: f64 = (0..k).map(|j| x[(i, j)] * beta[j]).sum();
                normal_pdf(eta)
            }
            ModelKind::Poisson => mu[i],
        })
        .collect()
}

/// Effect of design column `col` (a slope index, intercept excluded)
/// for every observation, given fitted means/derivatives and rows `x`.
fn obs_effects(
    kind: ModelKind,
    x: &Matrix,
    beta: &[f64],
    col: usize,
    binary: bool,
    eyex: bool,
) -> Vec<f64> {
    let n = x.rows();
    let mu = mean_at(kind, x, beta);
    if binary {
        let (mut x1, mut x0) = (x.clone(), x.clone());
        for i in 0..n {
            x1[(i, col)] = 1.0;
            x0[(i, col)] = 0.0;
        }
        let m1 = mean_at(kind, &x1, beta);
        let m0 = mean_at(kind, &x0, beta);
        let diff: Vec<f64> = (0..n).map(|i| m1[i] - m0[i]).collect();
        if eyex {
            let mx: f64 = (0..n).map(|i| x[(i, col)]).sum::<f64>() / n as f64;
            let mmu: f64 = mu.iter().sum::<f64>() / n as f64;
            let scale = if mmu != 0.0 { mx / mmu } else { f64::NAN };
            diff.iter().map(|&d| d * scale).collect()
        } else {
            diff
        }
    } else {
        let deriv = deriv_at(kind, x, beta, &mu);
        let bj = beta[col];
        if eyex {
            (0..n)
                .map(|i| {
                    if mu[i] != 0.0 {
                        bj * deriv[i] * x[(i, col)] / mu[i]
                    } else {
                        f64::NAN
                    }
                })
                .collect()
        } else {
            (0..n).map(|i| bj * deriv[i]).collect()
        }
    }
}

/// The scalar effect for one slope column under the requested
/// `at`/`method`; `at_mean` evaluates at the column means (binary
/// columns still contrast 1 against 0).
fn effect_scalar(
    kind: ModelKind,
    x: &Matrix,
    beta: &[f64],
    col: usize,
    binary: bool,
    at_mean: bool,
    eyex: bool,
) -> f64 {
    if at_mean {
        let (n, k) = (x.rows(), x.columns());
        let means: Vec<f64> = (0..k)
            .map(|j| (0..n).map(|i| x[(i, j)]).sum::<f64>() / n as f64)
            .collect();
        let point = || -> Matrix {
            Matrix::from_fn(1, k, |_, j| means[j])
        };
        if binary {
            let mut x1r = point();
            let mut x0r = point();
            x1r[(0, col)] = 1.0;
            x0r[(0, col)] = 0.0;
            let m1 = mean_at(kind, &x1r, beta)[0];
            let m0 = mean_at(kind, &x0r, beta)[0];
            let diff = m1 - m0;
            if eyex {
                let mmu = mean_at(kind, &point(), beta)[0];
                if mmu != 0.0 {
                    diff * means[col] / mmu
                } else {
                    f64::NAN
                }
            } else {
                diff
            }
        } else {
            let m = mean_at(kind, &point(), beta);
            let d = deriv_at(kind, &point(), beta, &m);
            let bj = beta[col];
            if eyex {
                if m[0] != 0.0 {
                    bj * d[0] * means[col] / m[0]
                } else {
                    f64::NAN
                }
            } else {
                bj * d[0]
            }
        }
    } else {
        let effs = obs_effects(kind, x, beta, col, binary, eyex);
        effs.iter().sum::<f64>() / effs.len() as f64
    }
}

struct MarginsMethod;

impl Method for MarginsMethod {
    fn descriptor(&self) -> MethodDescriptor {
        super::base_descriptor("econ.micro.margins", "Efek marginal", "Marginal effects")
            .with_description(
                "Efek marginal rata-rata atau pada rerata setelah model OLS, logit, probit, atau Poisson: dydx atau eyex dengan galat baku metode delta.",
                "Average or at-the-mean marginal effects after an OLS, logit, probit, or Poisson model: dydx or eyex with delta-method standard errors.",
            )
            .with_slot(crate::reg::response_slot())
            .with_slot(crate::frame::numeric_slot(
                crate::reg::PREDICTORS,
                "Prediktor",
                "Predictors",
            ))
            .with_option(intercept_option_spec())
            .with_option(
                OptionSpec::choice(
                    "model",
                    "Model",
                    "Model",
                    &["logit", "probit", "poisson", "ols"],
                    "logit",
                ),
            )
            .with_option(
                OptionSpec::choice(
                    "at",
                    "Pada",
                    "At",
                    &["average", "mean"],
                    "average",
                ),
            )
            .with_option(
                OptionSpec::choice(
                    "method",
                    "Metode",
                    "Method",
                    &["dydx", "eyex"],
                    "dydx",
                ),
            )
            .with_verification(
                VerificationLevel::Published,
                &["statsmodels get_margeff on anchor (n=400): logit beta -0.22228477, 0.79439418, -0.42437746, 0.72302831, overall dydx 0.16818736, -0.08984825, 0.15307794 (SE 0.02233870, 0.02198012, 0.04456239); Poisson overall dydx 0.29962253, 0.24262587, 0.16944234; see docs/literature/econ-micro.md"],
            )
            .with_reference(bartus_2005())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_micro(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let kind = parse_kind(
            request
                .option_str("model")
                .unwrap_or("logit"),
        )
        .unwrap_or(ModelKind::Logit);
        let at_mean = request.option_str("at").unwrap_or("average") == "mean";
        let eyex = request.option_str("method").unwrap_or("dydx") == "eyex";
        let mut result = result_of(self.descriptor());
        let groups_data = build_numeric(cx, &mut result, request)?;

        let mut margins = table("margins", w("Efek marginal", "Marginal effects"), &scale_lead(cx))
            .column(Column::text("term", w("Istilah", "Term")))
            .column(Column::num("effect", w("Efek", "Effect"), 10))
            .column(Column::num("se", w("Galat baku", "Std. error"), 10))
            .column(Column::num("z", w("z", "z"), 10))
            .column(Column::p("p", w("nilai-p", "p-value")));
        let mut coefficients = table(
            "coefficients",
            w("Koefisien", "Coefficients"),
            &scale_lead(cx),
        )
        .column(Column::text("term", w("Istilah", "Term")))
        .column(Column::num("estimate", w("Taksiran", "Estimate"), 10))
        .column(Column::num("se", w("Galat baku", "Std. error"), 10))
        .column(Column::num("z", w("z", "z"), 10))
        .column(Column::p("p", w("nilai-p", "p-value")));
        let mut summary = table("summary", w("Ringkasan", "Summary"), &scale_lead(cx))
            .column(Column::text("statistic", w("Statistik", "Statistic")))
            .column(Column::num("value", w("Nilai", "Value"), 10));

        for data in &groups_data {
            cx.check_cancelled()?;
            let blocked = data.pre_reason();
            let binary_response_ok = !matches!(kind, ModelKind::Logit | ModelKind::Probit)
                || data.y.iter().all(|&v| v == 0.0 || v == 1.0);
            if blocked.is_none() && !binary_response_ok {
                return Err(err_invalid(
                    "Respons biner diperlukan untuk model logit/probit.",
                    "A binary response is required for the logit/probit model.",
                ));
            }
            let fit = match &blocked {
                Some(_) => None,
                None => fit_model(data, kind),
            };
            let reason = blocked.clone().unwrap_or_else(reason_singular);
            let terms = data.term_labels.len();
            let offset = usize::from(data.has_intercept);
            let n = data.used();

            // Underlying coefficients.
            for j in 0..terms {
                let (beta, se) = match &fit {
                    Some(f) => {
                        let v = f.cov[(j, j)];
                        (
                            Some(f.beta[j]),
                            if v > 0.0 && v.is_finite() {
                                Some(v.sqrt())
                            } else {
                                None
                            },
                        )
                    }
                    None => (None, None),
                };
                let (z, p) = z_p(beta, se);
                coefficients.row(row_of(
                    data,
                    vec![
                        Cell::Words(data.term_labels[j].clone()),
                        opt_cell(beta, &reason),
                        opt_cell(se, &reason_singular()),
                        opt_cell(z, &reason_singular()),
                        opt_cell(p, &reason_singular()),
                    ],
                ));
            }

            // Marginal effects per slope.
            for s in 0..data.predictor_names.len() {
                let col = s + offset;
                let binary = data
                    .x
                    .column(col)
                    .iter()
                    .all(|&v| v == 0.0 || v == 1.0);
                let (effect, se) = match &fit {
                    Some(f) => {
                        let eff = effect_scalar(kind, &data.x, &f.beta, col, binary, at_mean, eyex);
                        let se = delta_se(kind, &data.x, &f.cov, &f.beta, col, binary, at_mean, eyex);
                        (Some(eff), se)
                    }
                    None => (None, None),
                };
                let (z, p) = z_p(effect, se);
                margins.row(row_of(
                    data,
                    vec![
                        Cell::Words(data.predictor_labels[s].clone()),
                        opt_cell(effect, &reason),
                        opt_cell(se, &reason_singular()),
                        opt_cell(z, &reason_singular()),
                        opt_cell(p, &reason_singular()),
                    ],
                ));
            }

            let mean_fitted = fit
                .as_ref()
                .map(|f| f.mu.iter().sum::<f64>() / n.max(1) as f64);
            let stats: [(&str, Option<f64>); 5] = [
                ("n", Some(n as f64)),
                ("parameters", Some(terms as f64)),
                ("mean_fitted", mean_fitted),
                ("at_mean", Some(if at_mean { 1.0 } else { 0.0 })),
                ("eyex", Some(if eyex { 1.0 } else { 0.0 })),
            ];
            for (key, val) in stats {
                summary.row(row_of(
                    data,
                    vec![
                        Cell::Words(Words::same(key)),
                        opt_cell(val, &reason_df()),
                    ],
                ));
            }
        }
        result.push(margins.build());
        result.push(coefficients.build());
        result.push(summary.build());
        Ok(result)
    }
}

/// Delta-method SE: central finite-difference gradient of the scalar
/// effect in all parameters, combined with the full covariance.
fn delta_se(
    kind: ModelKind,
    x: &Matrix,
    cov: &Matrix,
    beta: &[f64],
    col: usize,
    binary: bool,
    at_mean: bool,
    eyex: bool,
) -> Option<f64> {
    let k = beta.len();
    let mut grad = vec![0.0; k];
    let mut ok = true;
    for j in 0..k {
        let h = 1e-6 * (1.0 + beta[j].abs());
        let mut bp = beta.to_vec();
        let mut bm = beta.to_vec();
        bp[j] += h;
        bm[j] -= h;
        let fp = effect_scalar(kind, x, &bp, col, binary, at_mean, eyex);
        let fm = effect_scalar(kind, x, &bm, col, binary, at_mean, eyex);
        if !(fp.is_finite() && fm.is_finite()) {
            ok = false;
            break;
        }
        grad[j] = (fp - fm) / (2.0 * h);
    }
    if !ok {
        return None;
    }
    let mut var = 0.0;
    for i in 0..k {
        for j in 0..k {
            var += grad[i] * cov[(i, j)] * grad[j];
        }
    }
    if var > 0.0 && var.is_finite() {
        Some(var.sqrt())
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

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(MarginsMethod);
}
