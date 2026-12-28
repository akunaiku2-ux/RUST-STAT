//! `econ.micro`: Tobit and Heckman selection estimators, quantile
//! regression, and marginal effects after a fitted model.
//! Specification: `docs/literature/econ-micro.md`.

pub(crate) mod censored;
pub(crate) mod margins;
pub(crate) mod quantile;

use stat_contract::{
    EngineError, ErrorCode, MethodDescriptor, MethodRequest, ValidationReport,
};
use stat_data::method::ValidateCx;
use stat_linalg::{Cholesky, Matrix};
use stat_math::special::{ln_normal_sf, normal_pdf};

use crate::frame::{check_numeric, w};
use crate::reg::coefficients::{
    cross_vector, cross_weighted, maximise, row_of, standard_errors, total,
};
use crate::reg::{PREDICTORS, RESPONSE, validate_regression};

pub(crate) const SELECTION: &str = "selection";

/// Error for an invalid option value or a degenerate design.
pub(crate) fn err_invalid(id: &str, en: &str) -> EngineError {
    EngineError::new(ErrorCode::InvalidRequest, id.to_string(), en.to_string())
}

/// Inverse of a symmetric positive-definite matrix by Cholesky;
/// `None` when the factorisation fails.
pub(crate) fn invert_spd(matrix: &Matrix) -> Option<Matrix> {
    Cholesky::new(matrix).ok()?.inverse().ok()
}

/// `X'X` of a design matrix.
pub(crate) fn cross_product(x: &Matrix) -> Matrix {
    let weights = vec![1.0; x.rows()];
    cross_weighted(x, &weights)
}

/// A probit fit by Newton maximisation on the observed information.
pub(crate) struct ProbitFit {
    pub(crate) beta: Vec<f64>,
    pub(crate) se: Vec<Option<f64>>,
    pub(crate) info: Matrix,
    pub(crate) loglik: f64,
    pub(crate) iterations: usize,
}

/// Fits probit `P(y = 1) = Phi(x'b)`; `y` entries must be 0 or 1.
pub(crate) fn probit_fit(x: &Matrix, y: &[f64]) -> Option<ProbitFit> {
    let eval = |beta: &[f64]| -> Option<(f64, Vec<f64>, Matrix)> {
        let eta: Vec<f64> = (0..x.rows())
            .map(|i| total(row_of(x, i).iter().zip(beta).map(|(&xij, &b)| xij * b)))
            .collect();
        let mut loglik = 0.0;
        let mut scores = vec![0.0; x.rows()];
        let mut weights = vec![0.0; x.rows()];
        for (i, &e) in eta.iter().enumerate() {
            let log_cdf = ln_normal_sf(-e);
            let log_sf = ln_normal_sf(e);
            loglik += if y[i] == 1.0 { log_cdf } else { log_sf };
            let log_pdf = -0.9189385332046727 - 0.5 * e * e;
            // score weight in eta: phi * (y - Phi) / (Phi (1 - Phi)), stably
            let (score, phi) = if y[i] == 1.0 {
                (libm::exp(log_pdf - log_cdf), normal_pdf(e))
            } else {
                (-libm::exp(log_pdf - log_sf), normal_pdf(e))
            };
            // denominator Phi(1-Phi) = P * (1 - P); use exp(log_cdf)*sf.
            let p = libm::exp(log_cdf);
            let q1 = libm::exp(log_sf);
            let den = (p * q1).max(1e-300);
            scores[i] = score;
            weights[i] = phi * phi / den;
        }
        if !loglik.is_finite() || scores.iter().any(|v| !v.is_finite()) {
            return None;
        }
        let grad = cross_vector(x, &scores);
        let info = cross_weighted(x, &weights);
        (loglik.is_finite() && grad.iter().all(|g| g.is_finite())).then_some((loglik, grad, info))
    };
    let out = maximise(&vec![0.0; x.columns()], &eval)?;
    Some(ProbitFit {
        se: standard_errors(&out.info)?,
        beta: out.params,
        info: out.info,
        loglik: out.loglik,
        iterations: out.iterations,
    })
}

/// Validation for the `reg`-based methods (tobit, quantile, margins).
pub(crate) fn validate_micro(
    cx: &ValidateCx<'_>,
    request: &MethodRequest,
) -> ValidationReport {
    validate_regression(cx, request, true, usize::MAX)
}

/// Validation for Heckman: unweighted, all three slots numeric.
pub(crate) fn validate_heckman(
    cx: &ValidateCx<'_>,
    request: &MethodRequest,
) -> ValidationReport {
    let mut report = crate::econ_ts::validate_unweighted(cx);
    report.merge(check_numeric(cx, request.role(RESPONSE), RESPONSE));
    report.merge(check_numeric(cx, request.role(PREDICTORS), PREDICTORS));
    report.merge(check_numeric(cx, request.role(SELECTION), SELECTION));
    report
}

/// Registers the methods of C-123.
pub(crate) fn register(registry: &mut stat_data::method::MethodRegistry) {
    quantile::register(registry);
    censored::register(registry);
    margins::register(registry);
}

/// Descriptor helper shared by the micro methods.
pub(crate) fn base_descriptor(mid: &str, id_title: &str, en_title: &str) -> MethodDescriptor {
    MethodDescriptor::new(mid, id_title, en_title).with_profiles(&[
        stat_contract::Profile::Neutral,
        stat_contract::Profile::Spss,
        stat_contract::Profile::Stata,
    ])
}

/// Why a second stage cannot be estimated: one selection class absent.
pub(crate) fn reason_selection() -> stat_report::Words {
    w(
        "salah satu kelas seleksi (terpilih atau tidak) tidak ada",
        "one of the selection classes (selected or not) is absent",
    )
}
