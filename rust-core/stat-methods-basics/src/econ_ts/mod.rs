//! `econ.ts`: unit-root tests, filters and decompositions, autoregressions
//! and cointegration tests. Specification: `docs/literature/econ-ts.md`.

mod acf_pacf;
mod arima;
mod coint;
mod filters;
mod forecast_eval;
mod garch;
mod granger;
mod tables;
mod unitroot;
mod var;

use stat_contract::{EngineError, ErrorCode, Issue, MethodRequest, ValidationReport};
use stat_data::method::ValidateCx;
use stat_linalg::{Matrix, least_squares};
use stat_report::Words;

use crate::frame::{Group, unknown, w};

use tables::Det;

/// The single response series of the univariate methods.
pub(crate) const RESPONSE: &str = "response";
/// The series of a system (cointegration, VAR) or the regressors (ARDL).
pub(crate) const VARIABLES: &str = "variables";
/// Exogenous regressors of `sarimax`.
pub(crate) const EXOG: &str = "exog";

/// Registers the methods of C-119 part 1 and C-120 part 2.
pub(crate) fn register(registry: &mut stat_data::method::MethodRegistry) {
    unitroot::register(registry);
    filters::register(registry);
    var::register(registry);
    arima::register(registry);
    coint::register(registry);
    garch::register(registry);
    granger::register(registry);
    forecast_eval::register(registry);
    acf_pacf::register(registry);
}

/// Why a p-value is undefined: outside the tabulated surfaces.
pub(crate) fn reason_p_outside_table() -> Words {
    w(
        "nilai-p di luar tabel permukaan",
        "p-value outside the response-surface table",
    )
}

/// Why critical values are undefined.
pub(crate) fn reason_crit_undefined() -> Words {
    w(
        "nilai kritis di luar tabel",
        "critical values outside the table",
    )
}

/// Why a coefficient is undefined: its column was aliased.
pub(crate) fn reason_aliased() -> Words {
    w("kolom teralias", "aliased column")
}

/// The error for a series too short for the requested computation.
pub(crate) fn err_short(id: &str, en: &str) -> EngineError {
    EngineError::new(ErrorCode::NotEnoughObs, id.to_string(), en.to_string())
}

/// The error for a constant series in a unit-root test.
pub(crate) fn err_constant() -> EngineError {
    EngineError::new(
        ErrorCode::InvalidRequest,
        "Deretnya konstan; ujinya tidak terdefinisi.",
        "The series is constant; the test is undefined.",
    )
}

/// Whether every value of the series is the same.
pub(crate) fn is_constant(y: &[f64]) -> bool {
    y.iter().all(|&v| v == y[0])
}

/// The complete-case columns of `names` in one group, in request order.
/// Case weights are an error: the time-series methods do not support them.
pub(crate) fn series(group: &Group<'_>, names: &[String]) -> Result<Vec<Vec<f64>>, EngineError> {
    if group.weighted() {
        return Err(EngineError::new(
            ErrorCode::InvalidRequest,
            "Bobot kasus tidak didukung oleh metode deret waktu ini.",
            "Case weights are not supported by this time-series method.",
        ));
    }
    let complete = group.complete(names)?;
    let mut columns: Vec<Vec<f64>> = vec![Vec::new(); names.len()];
    for (index, name) in names.iter().enumerate() {
        let column = group.data.column(name).ok_or_else(|| unknown(name))?;
        let numbers = column.numeric().ok_or_else(|| {
            EngineError::new(
                ErrorCode::TypeMismatch,
                format!("Variabel \"{name}\" tidak berisi angka."),
                format!("Variable \"{name}\" does not contain numbers."),
            )
        })?;
        for (row, keep) in complete.iter().enumerate() {
            if *keep {
                columns[index].push(numbers[row]);
            }
        }
    }
    Ok(columns)
}

/// A validated, unweighted dataset is required by every method here.
pub(crate) fn validate_unweighted(cx: &ValidateCx<'_>) -> ValidationReport {
    let mut report = ValidationReport::new();
    if cx.data.weights().is_some() {
        report.push(Issue::error(
            ErrorCode::InvalidRequest,
            "Bobot kasus tidak didukung oleh metode deret waktu ini.",
            "Case weights are not supported by this time-series method.",
        ));
    }
    report
}

/// The result of an ordinary least-squares fit, with aliased columns
/// dropped (their coefficients are zero and their standard errors
/// undefined).
pub(crate) struct Fit {
    pub beta: Vec<f64>,
    pub resid: Vec<f64>,
    pub rss: f64,
    pub rank: usize,
    pub dropped: Vec<usize>,
    pub(crate) xtx_inv: Matrix,
}

impl Fit {
    /// Residual variance; `NaN` without residual degrees of freedom.
    pub fn sigma2(&self) -> f64 {
        let df = self.resid.len().saturating_sub(self.rank);
        if df == 0 {
            f64::NAN
        } else {
            self.rss / df as f64
        }
    }

    /// Standard errors of the coefficients; `NaN` for dropped columns.
    pub fn se(&self) -> Vec<f64> {
        let sigma2 = self.sigma2();
        let dropped = |j: usize| self.dropped.contains(&j);
        (0..self.beta.len())
            .map(|j| {
                if dropped(j) {
                    f64::NAN
                } else {
                    (sigma2 * self.xtx_inv[(j, j)]).sqrt()
                }
            })
            .collect()
    }

    /// `(X'X)^-1` of the kept columns (zeros on dropped indices).
    pub fn inverse_cross_product(&self) -> &Matrix {
        &self.xtx_inv
    }
}

/// Ordinary least squares through the QR-based engine solver.
pub(crate) fn ols(x: &Matrix, y: &[f64]) -> Result<Fit, EngineError> {
    let solved = least_squares(x, y).map_err(|e| {
        EngineError::new(
            ErrorCode::InvalidRequest,
            format!("Regresi tidak dapat dihitung: {e}"),
            format!("The regression cannot be computed: {e}"),
        )
    })?;
    let rss = stat_math::summation::dot(&solved.residuals, &solved.residuals);
    Ok(Fit {
        beta: solved.coefficients,
        resid: solved.residuals,
        rss,
        rank: solved.rank,
        dropped: solved.dropped,
        xtx_inv: solved.inverse_cross_product,
    })
}

/// Deterministic columns for `det` at the given 1-based times, with
/// their term names (`const`, `trend`, `trend2`).
pub(crate) fn det_columns(det: Det, times: &[f64]) -> (Vec<&'static str>, Vec<Vec<f64>>) {
    let mut names = Vec::new();
    let mut columns = Vec::new();
    if det.count() >= 1 {
        names.push("const");
        columns.push(vec![1.0; times.len()]);
    }
    if det.count() >= 2 {
        names.push("trend");
        columns.push(times.to_vec());
    }
    if det.count() >= 3 {
        names.push("trend2");
        columns.push(times.iter().map(|t| t * t).collect());
    }
    (names, columns)
}

/// Builds a design matrix from columns (each of length `rows`).
pub(crate) fn design(columns: &[Vec<f64>], rows: usize) -> Matrix {
    Matrix::from_fn(rows, columns.len(), |i, j| columns[j][i])
}

/// `round(12 * (n/100)^(1/4))`, the library rule for a maximum lag.
pub(crate) fn auto_max_lag(n: usize) -> usize {
    let value = 12.0 * libm::pow(n as f64 / 100.0, 0.25);
    libm::round(value) as usize
}

/// `ceil(12 * (n/100)^(1/4))`.
pub(crate) fn ceil_max_lag(n: usize) -> usize {
    let value = 12.0 * libm::pow(n as f64 / 100.0, 0.25);
    libm::ceil(value) as usize
}

/// The two-sided normal p-value of a z-ratio.
pub(crate) fn normal_pvalue(z: f64) -> f64 {
    use stat_math::distribution::{Continuous, Normal};
    2.0 * Normal::standard().sf(z.abs())
}

/// Reads an integer option with a fallback.
pub(crate) fn opt_usize(request: &MethodRequest, key: &str, default: usize) -> usize {
    request
        .option_i64(key)
        .map_or(default, |v| v.max(0) as usize)
}
