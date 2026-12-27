//! `econ.panel`: pooled, within, random-effects, first-difference,
//! specification-test, high-dimensional fixed-effect, IV and GMM panel
//! estimators. Specification: `docs/literature/econ-panel.md`.

pub(crate) mod estimators;
pub(crate) mod gmm;

use stat_contract::{
    EngineError, ErrorCode, Issue, MethodDescriptor, MethodRequest, ValidationReport,
};
use stat_data::method::ValidateCx;
use stat_linalg::{Cholesky, Matrix, least_squares};
use stat_math::summation::dot;
use stat_report::Words;

use crate::frame::{Group, w};

pub(crate) const RESPONSE: &str = "response";
pub(crate) const VARIABLES: &str = "variables";
pub(crate) const ENTITY: &str = "entity";

/// Error for a sample too short for the requested estimator.
pub(crate) fn err_short(id: &str, en: &str) -> EngineError {
    EngineError::new(ErrorCode::NotEnoughObs, id.to_string(), en.to_string())
}

/// Error for an invalid option value or a degenerate design.
pub(crate) fn err_invalid(id: &str, en: &str) -> EngineError {
    EngineError::new(ErrorCode::InvalidRequest, id.to_string(), en.to_string())
}

/// Why a quantity is undefined: a regressor fully absorbed by the effects.
pub(crate) fn reason_absorbed() -> Words {
    w(
        "variabel terserap penuh oleh efek",
        "variable fully absorbed by the effects",
    )
}

/// Why a statistic is undefined: covariance difference not positive definite.
pub(crate) fn reason_not_pd() -> Words {
    w(
        "selisih taksiran kovarians bukan definit positif",
        "covariance difference is not positive definite",
    )
}

/// Why a standard error is undefined: not enough residual degrees of freedom.
pub(crate) fn reason_no_df() -> Words {
    w(
        "derajat bebas residual tidak cukup",
        "not enough residual degrees of freedom",
    )
}

/// The complete-case panel in row order: response, regressors and the
/// entity labels (whole numbers, as `f64`), plus per-entity row spans
/// `(start, end)` in first-appearance order.
pub(crate) struct PanelFrame {
    pub y: Vec<f64>,
    pub x_cols: Vec<Vec<f64>>,
    pub entity: Vec<f64>,
    pub n: usize,
    pub spans: Vec<(usize, usize)>,
    pub entity_ids: Vec<f64>,
}

/// Reads the panel frame from a split group. Rows with any missing role
/// value are dropped before grouping. Entity values keep their original
/// numeric labels (whole numbers enforced at validation).
pub(crate) fn panel_frame(
    group: &Group<'_>,
    request: &MethodRequest,
) -> Result<PanelFrame, EngineError> {
    let y_names = request.role(RESPONSE);
    let x_names = request.role(VARIABLES);
    let e_names = request.role(ENTITY);
    let y_col = y_names.first().ok_or_else(|| {
        err_invalid("Slot response kosong.", "The response slot is empty.")
    })?;
    let e_col = e_names
        .first()
        .ok_or_else(|| err_invalid("Slot entitas kosong.", "The entity slot is empty."))?;
    // Complete cases over all role columns jointly (a row missing any
    // role drops out of every column together).
    let mut all_names: Vec<String> = Vec::with_capacity(1 + x_names.len() + 1);
    all_names.push(y_col.clone());
    all_names.extend(x_names.iter().cloned());
    all_names.push(e_col.clone());
    let raw = crate::econ_ts::series(group, &all_names)?;
    let y = raw[0].clone();
    let x_cols: Vec<Vec<f64>> = raw[1..1 + x_names.len()].to_vec();
    let entity = raw[1 + x_names.len()].clone();
    let n = y.len();
    // Spans in first-appearance order of each distinct entity label.
    let mut spans: Vec<(usize, usize)> = Vec::new();
    let mut entity_ids: Vec<f64> = Vec::new();
    for (r, &ev) in entity.iter().enumerate() {
        match entity_ids.iter().position(|&v| v == ev) {
            Some(j) => {
                spans[j].1 = r + 1;
            }
            None => {
                entity_ids.push(ev);
                spans.push((r, r + 1));
            }
        }
    }
    Ok(PanelFrame {
        y,
        x_cols,
        entity,
        n,
        spans,
        entity_ids,
    })
}

/// Design matrix of the given columns over rows `a..b`.
pub(crate) fn design_rows(columns: &[Vec<f64>], a: usize, b: usize) -> Matrix {
    let cols: Vec<Vec<f64>> = columns.iter().map(|c| c[a..b].to_vec()).collect();
    crate::econ_ts::design(&cols, b - a)
}

/// A solved OLS fit on a design matrix.
pub(crate) struct Fit {
    pub beta: Vec<f64>,
    pub resid: Vec<f64>,
    pub rss: f64,
    pub rank: usize,
    pub dropped: Vec<bool>,
    pub xtx_inv: Matrix,
}

impl Fit {
    pub fn sigma2(&self, df_resid: usize) -> f64 {
        let df = df_resid as f64;
        if df <= 0.0 {
            f64::NAN
        } else {
            dot(&self.resid, &self.resid) / df
        }
    }

    /// Conventional standard errors with the given residual degrees of
    /// freedom for the variance scale (`sigma2 = RSS / df_resid`).
    pub fn se(&self, df_resid: usize) -> Vec<f64> {
        let s2 = self.sigma2(df_resid);
        (0..self.beta.len())
            .map(|j| {
                if self.dropped[j] || !s2.is_finite() {
                    f64::NAN
                } else {
                    (s2 * self.xtx_inv[(j, j)]).sqrt()
                }
            })
            .collect()
    }
}

/// OLS through the QR engine solver.
pub(crate) fn ols(x: &Matrix, y: &[f64]) -> Result<Fit, EngineError> {
    let solved = least_squares(x, y).map_err(|e| {
        EngineError::new(
            ErrorCode::InvalidRequest,
            format!("Regresi tidak dapat dihitung: {e}"),
            format!("The regression cannot be computed: {e}"),
        )
    })?;
    let rss = dot(&solved.residuals, &solved.residuals);
    let k = solved.coefficients.len();
    let mut dropped = vec![false; k];
    for &j in &solved.dropped {
        if j < k {
            dropped[j] = true;
        }
    }
    Ok(Fit {
        beta: solved.coefficients,
        resid: solved.residuals,
        rss,
        rank: solved.rank,
        dropped,
        xtx_inv: solved.inverse_cross_product,
    })
}

/// `(X'X)^-1` of a design by normal equations with Cholesky (used for
/// already-deflated designs where the engine inverse is wanted on the
/// demeaned column set, e.g. within / HD FE cross-products).
pub(crate) fn cross_inverse(x: &Matrix) -> Result<Matrix, EngineError> {
    let (rows, k) = (x.rows(), x.columns());
    let mut g = Matrix::zeros(k, k);
    for i in 0..k {
        for j in i..k {
            let mut s = 0.0;
            for r in 0..rows {
                s += x[(r, i)] * x[(r, j)];
            }
            g[(i, j)] = s;
            g[(j, i)] = s;
        }
    }
    let chol = Cholesky::new(&g).map_err(|_| {
        err_invalid(
            "Matriks hasil kali silang singular.",
            "The cross-product matrix is singular.",
        )
    })?;
    let mut inv = Matrix::zeros(k, k);
    for j in 0..k {
        let mut e = vec![0.0; k];
        e[j] = 1.0;
        let col = chol.solve(&e).map_err(|_| {
            err_invalid(
                "Matriks hasil kali silang singular.",
                "The cross-product matrix is singular.",
            )
        })?;
        for i in 0..k {
            inv[(i, j)] = col[i];
        }
    }
    Ok(inv)
}

/// Residualizes every column by subtracting group means for the given
/// categorical keys per row (alternating projections across `keys`
/// when several are given). Returns the swept columns, the number of
/// sweeps used and whether the largest remaining group-mean deviation
/// fell below `1e-10`. `max_iter = 0` performs a single sweep.
pub(crate) fn demean_columns(
    columns: &[Vec<f64>],
    keys: &[Vec<usize>],
    max_iter: usize,
) -> (Vec<Vec<f64>>, usize, bool) {
    let n = columns.first().map_or(0, Vec::len);
    let mut out: Vec<Vec<f64>> = columns.to_vec();
    if n == 0 || keys.is_empty() {
        return (out, 0, true);
    }
    let mut label_counts: Vec<Vec<usize>> = Vec::new();
    let mut label_index: Vec<Vec<usize>> = Vec::new();
    for key in keys {
        let mut labels: Vec<usize> = Vec::new();
        let mut idx = vec![0usize; n];
        for (r, &v) in key.iter().enumerate() {
            match labels.iter().position(|&x| x == v) {
                Some(j) => idx[r] = j,
                None => {
                    idx[r] = labels.len();
                    labels.push(v);
                }
            }
        }
        let mut counts = vec![0usize; labels.len()];
        for &j in &idx {
            counts[j] += 1;
        }
        label_counts.push(counts);
        label_index.push(idx);
    }
    let limit = max_iter.max(1);
    let mut iterations = 0usize;
    let mut converged = false;
    for _ in 0..limit {
        iterations += 1;
        let mut max_change = 0.0f64;
        for (ki, idx) in label_index.iter().enumerate() {
            let counts = &label_counts[ki];
            for col in out.iter_mut() {
                let mut sums = vec![0.0; counts.len()];
                for (r, &j) in idx.iter().enumerate() {
                    sums[j] += col[r];
                }
                let means: Vec<f64> = sums
                    .iter()
                    .zip(counts)
                    .map(|(s, &c)| if c > 0 { s / c as f64 } else { 0.0 })
                    .collect();
                for (r, &j) in idx.iter().enumerate() {
                    let m = means[j];
                    if m.abs() > max_change {
                        max_change = m.abs();
                    }
                    col[r] -= m;
                }
            }
        }
        if max_change < 1e-10 {
            converged = true;
            break;
        }
    }
    (out, iterations, converged)
}

/// Entity label of each row as a dense index (first-appearance order).
pub(crate) fn entity_index(frame: &PanelFrame) -> Vec<usize> {
    frame
        .entity
        .iter()
        .map(|v| frame.entity_ids.iter().position(|&u| u == *v).unwrap_or(0))
        .collect()
}

/// Time-position label of each row within its entity span (0-based).
pub(crate) fn time_index(frame: &PanelFrame) -> Vec<usize> {
    let mut out = vec![0usize; frame.n];
    for &(a, b) in &frame.spans {
        for (j, r) in (a..b).enumerate() {
            out[r] = j;
        }
    }
    out
}

/// Max time position (count of distinct positions) across entities.
pub(crate) fn time_count(frame: &PanelFrame) -> usize {
    frame.spans.iter().map(|&(a, b)| b - a).max().unwrap_or(0)
}

/// Validation shared by every panel method: unweighted data, response
/// and variables numeric, entity slot exactly one whole-number column.
pub(crate) fn validate_panel(cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
    let mut report = crate::econ_ts::validate_unweighted(cx);
    report.merge(crate::frame::check_numeric(cx, request.role(RESPONSE), RESPONSE));
    report.merge(crate::frame::check_numeric(cx, request.role(VARIABLES), VARIABLES));
    let ent_names = request.role(ENTITY);
    if let Some(name) = ent_names.first() {
        report.merge(crate::frame::check_numeric(cx, ent_names, ENTITY));
        if let Some(col) = cx.data.column(name) {
            if let Some(vals) = col.numeric() {
                let bad = vals.iter().any(|v| v.is_finite() && v.fract() != 0.0);
                if bad {
                    report.push(
                        Issue::error(
                            ErrorCode::InvalidRequest,
                            "Variabel entitas harus bilangan bulat yang menamai unit panel.",
                            "The entity variable must contain whole numbers naming the panel units.",
                        )
                        .with_slot(ENTITY),
                    );
                }
            }
        }
    }
    report
}

/// Registers the methods of C-122.
pub(crate) fn register(registry: &mut stat_data::method::MethodRegistry) {
    estimators::register(registry);
    gmm::register(registry);
}

/// Descriptor helper shared by the panel methods.
pub(crate) fn base_descriptor(mid: &str, id_title: &str, en_title: &str) -> MethodDescriptor {
    MethodDescriptor::new(mid, id_title, en_title)
        .with_profiles(&[
            stat_contract::Profile::Neutral,
            stat_contract::Profile::Spss,
            stat_contract::Profile::Stata,
        ])
        .with_slot(
            crate::frame::numeric_slot(RESPONSE, "Variabel terikat", "Response")
                .with_count(1, Some(1)),
        )
        .with_slot(
            crate::frame::numeric_slot(VARIABLES, "Variabel bebas", "Regressors")
                .with_count(1, Some(32)),
        )
        .with_slot(
            crate::frame::numeric_slot(ENTITY, "Entitas", "Entity").with_count(1, Some(1)),
        )
}
