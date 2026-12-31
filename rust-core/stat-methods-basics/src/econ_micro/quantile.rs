//! Quantile regression by the statsmodels IRLS algorithm with the
//! Greene robust sandwich covariance.
//! Specification: `docs/literature/econ-micro.md`.

use stat_contract::{
    EngineError, MethodDescriptor, MethodRequest, MethodResult, OptionSpec, Profile,
    ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_linalg::Matrix;
use stat_math::special::{normal_pdf, normal_quantile};
use stat_report::{Cell, Column, Words};

use crate::descriptives::table;
use crate::frame::{result_of, w};
use crate::reg::{
    build_numeric, intercept_option_spec, opt_cell, p_z, reason_df, reason_singular, row_of,
    scale_lead,
};

use super::{err_invalid, invert_spd, validate_micro};

const PROFILES: [Profile; 3] = [Profile::Neutral, Profile::Spss, Profile::Stata];

fn koenker_bassett_1978() -> stat_contract::Reference {
    crate::reg::reference(
        "koenker_bassett_1978",
        "Koenker, R., & Bassett, G. (1978). Regression quantiles. Econometrica, 46, 33.",
        "10.2307/1913643",
        "Penaksir kuantil regresi dari minimisasi loss asimetris.",
        "The regression-quantile estimator from asymmetric-loss minimisation.",
    )
}

/// Linear-interpolation percentile (the `scoreatpercentile` default).
fn percentile(sorted: &[f64], pct: f64) -> f64 {
    let n = sorted.len();
    if n == 0 {
        return f64::NAN;
    }
    if n == 1 {
        return sorted[0];
    }
    let rank = (pct / 100.0) * (n - 1) as f64;
    let lo = rank.floor() as usize;
    let hi = (lo + 1).min(n - 1);
    let frac = rank - lo as f64;
    sorted[lo] * (1.0 - frac) + sorted[hi] * frac
}

/// Check loss `rho_q(u) = u (q - 1[u<0])` summed over residuals.
fn check_loss(resid: &[f64], q: f64) -> f64 {
    resid
        .iter()
        .map(|&u| u * (q - if u < 0.0 { 1.0 } else { 0.0 }))
        .sum()
}

struct QuantFit {
    beta: Vec<f64>,
    se: Vec<Option<f64>>,
    iterations: usize,
    objective: f64,
    pseudo_r2: f64,
    bandwidth: f64,
    sparsity: f64,
}

/// The statsmodels QuantReg IRLS loop (p_tol 1e-6, at most 1000 sweeps).
fn fit_quantile(x: &Matrix, y: &[f64], q: f64) -> Option<QuantFit> {
    let (n, k) = (x.rows(), x.columns());
    if n == 0 || k == 0 {
        return None;
    }
    let mut beta_prev = vec![1.0; k];
    let mut weights: Vec<f64> = vec![1.0; n];
    let mut difference = 10.0f64;
    let mut beta: Vec<f64> = Vec::new();
    let mut iterations = 0usize;
    while iterations < 1000 && difference > 1e-6 {
        iterations += 1;
        // statsmodels solves pinv(X*'X) X*'y on the row-scaled design;
        // with weights w_i = 1/a_i that is the normal equation below.
        let xtwx = crate::reg::coefficients::cross_weighted(x, &weights);
        let weighted_y: Vec<f64> = y.iter().zip(&weights).map(|(&yi, &wi)| wi * yi).collect();
        let xtwy = crate::reg::coefficients::cross_vector(x, &weighted_y);
        let inv = invert_spd(&xtwx)?;
        let solved: Vec<f64> = (0..k)
            .map(|j| (0..k).map(|l| inv[(j, l)] * xtwy[l]).sum())
            .collect();
        if solved.iter().any(|v| !v.is_finite()) {
            return None;
        }
        beta.clone_from(&solved);
        let resid = residuals(x, y, &beta);
        difference = beta
            .iter()
            .zip(&beta_prev)
            .map(|(a, b)| (a - b).abs())
            .fold(0.0f64, f64::max);
        beta_prev.clone_from(&beta);
        for (i, &r) in resid.iter().enumerate() {
            let snapped = if r.abs() < 1e-6 {
                if r >= 0.0 { 1e-6 } else { -1e-6 }
            } else {
                r
            };
            let a = snapped.abs() * if snapped < 0.0 { q } else { 1.0 - q };
            weights[i] = 1.0 / a;
        }
    }
    if beta.len() != k {
        return None;
    }
    let resid = residuals(x, y, &beta);
    let objective = check_loss(&resid, q);
    // Hall-Sheather bandwidth (probability scale), then residual scale.
    let zq = normal_quantile(q);
    let pdf_z = normal_pdf(zq);
    let num = 1.5 * pdf_z * pdf_z;
    let den = 2.0 * zq * zq + 1.0;
    let h_prob = libm::pow(n as f64, -1.0 / 3.0)
        * libm::pow(normal_quantile(0.975), 2.0 / 3.0)
        * libm::pow(num / den, 1.0 / 3.0);
    let mut sorted_e = resid.clone();
    sorted_e.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let iqr_e = percentile(&sorted_e, 75.0) - percentile(&sorted_e, 25.0);
    let mean_y: f64 = y.iter().sum::<f64>() / n as f64;
    let sd_y = (y.iter().map(|&v| (v - mean_y) * (v - mean_y)).sum::<f64>() / n as f64).sqrt();
    let bandwidth =
        sd_y.min(iqr_e / 1.34) * (normal_quantile(q + h_prob) - normal_quantile(q - h_prob));
    let (se, sparsity) = quantile_se(x, &resid, q, bandwidth);
    // Pseudo R^2 against the intercept-only empirical quantile.
    let mut sorted_y = y.to_vec();
    sorted_y.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let yq = percentile(&sorted_y, 100.0 * q);
    let ered: Vec<f64> = y.iter().map(|&v| v - yq).collect();
    let v0 = check_loss(&ered, q);
    let pseudo_r2 = if v0 > 0.0 {
        1.0 - objective / v0
    } else {
        f64::NAN
    };
    Some(QuantFit {
        beta,
        se,
        iterations,
        objective,
        pseudo_r2,
        bandwidth,
        sparsity,
    })
}

fn residuals(x: &Matrix, y: &[f64], beta: &[f64]) -> Vec<f64> {
    (0..x.rows())
        .map(|i| {
            let fitted: f64 = (0..x.columns()).map(|j| x[(i, j)] * beta[j]).sum();
            y[i] - fitted
        })
        .collect()
}

/// Greene robust sandwich standard errors and sparsity `1/f0`.
fn quantile_se(x: &Matrix, resid: &[f64], q: f64, bandwidth: f64) -> (Vec<Option<f64>>, f64) {
    let (n, k) = (x.rows(), x.columns());
    let none_se = vec![None; k];
    if !matches!(
        bandwidth.partial_cmp(&0.0),
        Some(std::cmp::Ordering::Greater)
    ) || !bandwidth.is_finite()
    {
        return (none_se, f64::NAN);
    }
    let mut f_sum = 0.0;
    for &e in resid {
        let u = e / bandwidth;
        if u.abs() <= 1.0 {
            f_sum += 0.75 * (1.0 - u * u);
        }
    }
    let f0 = f_sum / (n as f64 * bandwidth);
    if !matches!(f0.partial_cmp(&0.0), Some(std::cmp::Ordering::Greater)) || !f0.is_finite() {
        return (none_se, f64::NAN);
    }
    let d: Vec<f64> = resid
        .iter()
        .map(|&e| {
            if e > 0.0 {
                (q / f0) * (q / f0)
            } else {
                ((1.0 - q) / f0) * ((1.0 - q) / f0)
            }
        })
        .collect();
    let xtx_inv = match invert_spd(&super::cross_product(x)) {
        Some(m) => m,
        None => return (none_se, 1.0 / f0),
    };
    let mut meat = Matrix::zeros(k, k);
    for i in 0..k {
        for j in i..k {
            let mut s = 0.0;
            for r in 0..n {
                s += d[r] * x[(r, i)] * x[(r, j)];
            }
            meat[(i, j)] = s;
            meat[(j, i)] = s;
        }
    }
    let mut se = vec![None; k];
    for i in 0..k {
        let mut v = 0.0;
        for a in 0..k {
            let mut t = 0.0;
            for b in 0..k {
                t += meat[(a, b)] * xtx_inv[(b, i)];
            }
            v += xtx_inv[(i, a)] * t;
        }
        se[i] = if v > 0.0 && v.is_finite() {
            Some(v.sqrt())
        } else {
            None
        };
    }
    (se, 1.0 / f0)
}

struct QuantileMethod;

impl Method for QuantileMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "econ.micro.quantile_regression",
            "Regresi kuantil",
            "Quantile regression",
        )
        .with_description(
            "Regresi kuantil dari minimisasi loss cek pada kuantil pilihan dengan IRLS dan galat baku sandwich robust.",
            "Quantile regression by check-loss minimisation at a chosen quantile with IRLS and robust sandwich standard errors.",
        )
        .with_profiles(&PROFILES)
        .with_slot(crate::reg::response_slot())
        .with_slot(crate::frame::numeric_slot(
            crate::reg::PREDICTORS,
            "Prediktor",
            "Predictors",
        ))
        .with_option(intercept_option_spec())
        .with_option(
            OptionSpec::float("quantile", "Kuantil", "Quantile", 0.5)
                .with_range(Some(0.0), Some(1.0)),
        )
        .with_verification(
            VerificationLevel::Published,
            &["statsmodels QuantReg on heteroskedastic anchor (n=300): q 0.5 beta 0.96232783, 1.93416914, 0.63285795 with SE 0.05614463, 0.05478750, 0.06037805, pseudo R2 0.6512601142; q 0.25 beta 0.42028627, 1.95388559, 0.53253842; q 0.75 beta 1.40747985, 1.91574713, 0.62828513; recomputed with statsmodels 0.15.0 (P-104); see docs/literature/econ-micro.md"],
        )
        .with_reference(koenker_bassett_1978())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_micro(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let q = request.option_f64("quantile").unwrap_or(0.5);
        if !(q > 0.0 && q < 1.0) {
            return Err(err_invalid(
                "Kuantil harus di antara 0 dan 1 (eksklusif).",
                "The quantile must lie strictly between 0 and 1.",
            ));
        }
        let mut result = result_of(self.descriptor());
        let groups_data = build_numeric(cx, &mut result, request)?;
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
            let fit = match &blocked {
                Some(_) => None,
                None => fit_quantile(&data.x, &data.y, q),
            };
            let reason = blocked.clone().unwrap_or_else(reason_singular);
            let terms = data.term_labels.len();
            for j in 0..terms {
                let (beta, se) = match &fit {
                    Some(f) => (Some(f.beta[j]), f.se[j]),
                    None => (None, None),
                };
                let (z, p) = match (beta, se) {
                    (Some(b), Some(s)) if s > 0.0 => {
                        let z = b / s;
                        (Some(z), Some(p_z(z)))
                    }
                    _ => (None, None),
                };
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
            let stats: [(&str, Option<f64>); 8] = [
                ("n", Some(data.used() as f64)),
                ("rank", fit.as_ref().map(|_| data.x.columns() as f64)),
                ("iterations", fit.as_ref().map(|f| f.iterations as f64)),
                ("objective", fit.as_ref().map(|f| f.objective)),
                ("pseudo_r2", fit.as_ref().map(|f| f.pseudo_r2)),
                ("bandwidth", fit.as_ref().map(|f| f.bandwidth)),
                ("sparsity", fit.as_ref().map(|f| f.sparsity)),
                ("quantile", Some(q)),
            ];
            for (key, val) in stats {
                summary.row(row_of(
                    data,
                    vec![Cell::Words(Words::same(key)), opt_cell(val, &reason_df())],
                ));
            }
        }
        result.push(coefficients.build());
        result.push(summary.build());
        Ok(result)
    }
}

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(QuantileMethod);
}
