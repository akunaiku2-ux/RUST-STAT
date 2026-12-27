//! `econ.diag`: regression diagnostics and stability tests. Every method
//! fits OLS of the response on a constant and the variables (complete
//! cases) and tests the residuals or the parameter constancy.
//! Specification: `docs/literature/econ-diag.md`.

mod residual;
mod stability;
mod tables;

use stat_contract::{EngineError, ErrorCode, MethodRequest};
use stat_linalg::{Cholesky, Matrix};

use crate::econ_ts::{Fit, design, ols, series};
use crate::frame::Group;

pub(crate) const RESPONSE: &str = "response";
pub(crate) const VARIABLES: &str = "variables";

pub(crate) fn register(registry: &mut stat_data::method::MethodRegistry) {
    residual::register(registry);
    stability::register(registry);
}

/// Error for a sample too short for the requested computation.
pub(crate) fn err_short(id: &str, en: &str) -> EngineError {
    EngineError::new(ErrorCode::NotEnoughObs, id.to_string(), en.to_string())
}

/// Error for an invalid option value or a degenerate design.
pub(crate) fn err_invalid(id: &str, en: &str) -> EngineError {
    EngineError::new(ErrorCode::InvalidRequest, id.to_string(), en.to_string())
}

/// The complete-case regression frame: response and design `[1, variables...]`.
pub(crate) struct RegFrame {
    pub y: Vec<f64>,
    pub x_cols: Vec<Vec<f64>>,
    pub n: usize,
    pub k: usize,
}

pub(crate) fn reg_frame(
    group: &Group<'_>,
    request: &MethodRequest,
) -> Result<RegFrame, EngineError> {
    let mut names = request.role(RESPONSE).to_vec();
    names.extend(request.role(VARIABLES).iter().cloned());
    let cols = series(group, &names)?;
    let y = cols[0].clone();
    let n = y.len();
    let mut x_cols = vec![vec![1.0; n]];
    for col in &cols[1..] {
        x_cols.push(col.clone());
    }
    Ok(RegFrame {
        k: x_cols.len(),
        n,
        y,
        x_cols,
    })
}

/// Design matrix of rows `a..b` of the frame columns.
pub(crate) fn frame_design(frame: &RegFrame, a: usize, b: usize) -> Matrix {
    let cols: Vec<Vec<f64>> = frame.x_cols.iter().map(|c| c[a..b].to_vec()).collect();
    design(&cols, b - a)
}

/// The full-sample regression behind every diagnostic.
pub(crate) fn full_fit(frame: &RegFrame) -> Result<Fit, EngineError> {
    if frame.n <= frame.k {
        return Err(err_short(
            "Pengamatan kurang untuk regresi diagnostik.",
            "Not enough observations for the diagnostic regression.",
        ));
    }
    ols(&design(&frame.x_cols, frame.n), &frame.y)
}

/// R^2 of an OLS regression of `y` on the given columns.
pub(crate) fn r_squared(y: &[f64], columns: &[Vec<f64>]) -> Result<f64, EngineError> {
    let fit = ols(&design(columns, y.len()), y)?;
    let mean = y.iter().sum::<f64>() / y.len() as f64;
    let tss: f64 = y.iter().map(|v| (v - mean) * (v - mean)).sum();
    if tss <= 0.0 {
        return Err(err_invalid(
            "Deret konstan untuk regresi pembantu.",
            "The series is constant for the auxiliary regression.",
        ));
    }
    Ok(1.0 - fit.rss / tss)
}

/// The lag count option: 0 (or absent) uses the reference default
/// min(10, n div 5); values at least n are an error.
pub(crate) fn lag_count(request: &MethodRequest, n: usize) -> Result<usize, EngineError> {
    let default = (n / 5).min(10);
    match request.option_i64("nlags") {
        Some(0) | None => {
            if default == 0 {
                Err(err_short(
                    "Pengamatan kurang untuk uji lag.",
                    "Not enough observations for the lag test.",
                ))
            } else {
                Ok(default)
            }
        }
        Some(value) if value >= 1 && (value as usize) < n => Ok(value as usize),
        _ => Err(err_invalid(
            "Jumlah lag di luar rentang yang valid.",
            "The lag count is out of range.",
        )),
    }
}

pub(crate) fn f_sf(stat: f64, df1: f64, df2: f64) -> f64 {
    use stat_math::distribution::{Continuous, FisherF};
    FisherF::new(df1, df2).map_or(f64::NAN, |law| law.sf(stat))
}

pub(crate) fn chi2_sf(stat: f64, df: f64) -> f64 {
    use stat_math::distribution::{ChiSquared, Continuous};
    ChiSquared::new(df).map_or(f64::NAN, |law| law.sf(stat))
}

/// Result of an auxiliary-regression LM/F test.
pub(crate) struct AuxTest {
    pub lm: f64,
    pub lm_p: f64,
    pub f_stat: f64,
    pub f_p: f64,
    pub nobs: usize,
}

/// Auxiliary regression of `series` on `extra` (or a constant) and the
/// first `nlags` lags of `series`. With `pad_zero` the sample is all n
/// rows and the first `nlags` rows carry zero-padded lags (the
/// Breusch-Godfrey reference convention); otherwise it is the last
/// n - nlags rows (the ARCH convention). LM uses the factor
/// `nobs - ddof`; the F statistic is the plain overall test of the lag
/// block, as in the reference implementation.
pub(crate) fn aux_lm_test(
    series: &[f64],
    extra: Option<&[Vec<f64>]>,
    nlags: usize,
    ddof: usize,
    pad_zero: bool,
) -> Result<AuxTest, EngineError> {
    let n = series.len();
    if n <= nlags {
        return Err(err_short(
            "Pengamatan kurang untuk uji lag.",
            "Not enough observations for the lag test.",
        ));
    }
    let start = if pad_zero { 0 } else { nlags };
    let nobs = n - start;
    let y: Vec<f64> = series[start..].to_vec();
    let mut columns: Vec<Vec<f64>> = Vec::new();
    match extra {
        Some(extra) => {
            for col in extra {
                columns.push(col[start..].to_vec());
            }
        }
        None => columns.push(vec![1.0; nobs]),
    }
    for j in 1..=nlags {
        if pad_zero {
            let mut col = vec![0.0; j];
            col.extend_from_slice(&series[..n - j]);
            columns.push(col);
        } else {
            columns.push(series[nlags - j..n - j].to_vec());
        }
    }
    let ncols = columns.len();
    let df_resid = nobs as isize - ncols as isize;
    if df_resid < 1 {
        return Err(err_short(
            "Pengamatan kurang untuk regresi pembantu.",
            "Not enough observations for the auxiliary regression.",
        ));
    }
    let r2 = r_squared(&y, &columns)?;
    let lm = (nobs as f64 - ddof as f64) * r2;
    let f_stat = (r2 / nlags as f64) / ((1.0 - r2) / df_resid as f64);
    Ok(AuxTest {
        lm,
        lm_p: chi2_sf(lm, nlags as f64),
        f_stat,
        f_p: f_sf(f_stat, nlags as f64, df_resid as f64),
        nobs,
    })
}

/// Solves a positive-definite system; `None` when singular.
pub(crate) fn solve_spd(gram: &Matrix, rhs: &[f64]) -> Option<Vec<f64>> {
    let chol = Cholesky::new(gram).ok()?;
    chol.solve(rhs).ok()
}
