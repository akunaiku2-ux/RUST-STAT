//! The Hodrick-Prescott filter and the STL seasonal-trend decomposition.
//! Specification: `docs/literature/econ-ts.md`.

use stat_contract::{
    EngineError, ErrorCode, MethodDescriptor, MethodRequest, MethodResult, OptionSpec, Profile,
    ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_linalg::{Cholesky, Matrix};
use stat_report::{Cell, Column};
use stat_math::summation::sum;

use crate::descriptives::table;
use crate::frame::{check_numeric, groups, split_cells, split_columns, w};
use crate::reg::reference;

use super::{
    err_short, opt_usize, series, validate_unweighted, RESPONSE,
};

const PROFILES: [Profile; 3] = [Profile::Neutral, Profile::Spss, Profile::Stata];

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(HpMethod);
    registry.register(StlMethod);
}

fn hodrick_prescott_1997() -> stat_contract::Reference {
    reference(
        "hodrick_prescott_1997",
        "Hodrick, R. J., & Prescott, E. C. (1997). Postwar U.S. business cycles: an \
         empirical investigation. Journal of Money, Credit and Banking, 29, 1-24.",
        "10.2307/2953682",
        "Filter tren-kitaran dengan penalti pada beda kedua tren.",
        "The trend-cycle filter penalising second differences of the trend.",
    )
}

fn cleveland_1990() -> stat_contract::Reference {
    stat_contract::Reference::new(
        "cleveland_1990",
        "Cleveland, R. B., Cleveland, W. S., McRae, J. E., & Terpenning, I. (1990). \
         STL: a seasonal-trend decomposition procedure based on loess. Journal of \
         Business & Economic Statistics, 8, 235-282.",
        "Dekomposisi musiman-tren STL dengan penghalus loess berulang.",
        "The STL seasonal-trend decomposition with iterated loess smoothing.",
    )
    .verified()
}

fn validate_response(cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
    let mut report = validate_unweighted(cx);
    report.merge(check_numeric(cx, &request.role(RESPONSE).to_vec(), RESPONSE));
    report
}

// ---------------------------------------------------------------- HP

/// The HP trend solving `(I + lambda K'K) tau = y` by Cholesky.
fn hp_trend(y: &[f64], lambda: f64) -> Result<Vec<f64>, EngineError> {
    let n = y.len();
    if n > 4096 {
        return Err(EngineError::new(
            ErrorCode::InvalidRequest,
            format!(
                "Deret dengan {n} pengamatan melebihi batas 4096 untuk filter HP padat."
            ),
            format!(
                "A series with {n} observations exceeds the 4096 limit for the dense HP filter."
            ),
        ));
    }
    let mut a = Matrix::identity(n);
    if lambda > 0.0 {
        // K'K for the second-difference matrix K: banded, bandwidth 2.
        for i in 0..n {
            for j in i..(i + 3).min(n) {
                let mut value = 0.0;
                for r in 0..n.saturating_sub(2) {
                    let k = |t: usize| -> f64 {
                        // Row r of K has entries (1, -2, 1) at (r, r+1, r+2).
                        match t {
                            _ if t == r => 1.0,
                            _ if t == r + 1 => -2.0,
                            _ if t == r + 2 => 1.0,
                            _ => 0.0,
                        }
                    };
                    value += k(i) * k(j);
                }
                a[(i, j)] = a[(i, j)] + lambda * value;
                if j != i {
                    a[(j, i)] = a[(i, j)];
                }
            }
        }
    }
    let cholesky = Cholesky::new(&a).map_err(|e| {
        EngineError::new(
            ErrorCode::InvalidRequest,
            format!("Sistem filter HP tidak dapat diuraikan: {e}"),
            format!("The HP filter system cannot be factored: {e}"),
        )
    })?;
    cholesky.solve(y).map_err(|e| {
        EngineError::new(
            ErrorCode::InvalidRequest,
            format!("Sistem filter HP tidak dapat diselesaikan: {e}"),
            format!("The HP filter system cannot be solved: {e}"),
        )
    })
}

struct HpMethod;

impl Method for HpMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "econ.ts.filter_hp",
            "Filter Hodrick-Prescott",
            "Hodrick-Prescott filter",
        )
        .with_description(
            "Memisahkan deret menjadi tren halus dan komponen kitaran dengan \
             penalti Hodrick-Prescott pada beda kedua tren.",
            "Splits a series into a smooth trend and a cyclical component with \
             the Hodrick-Prescott penalty on second differences of the trend.",
        )
        .with_profiles(&PROFILES)
        .with_slot(
            crate::frame::numeric_slot(RESPONSE, "Respons", "Response")
                .with_count(1, Some(1)),
        )
        .with_option(
            OptionSpec::float("lambda", "Lambda", "Lambda", 1600.0).with_range(Some(0.0), None),
        )
        .with_verification(
            VerificationLevel::Published,
            &[
                "Stata hpfilter expected array for macrodata realgdp (203 \
                 observations, lambda 1600) as embedded in the statsmodels BSD \
                 test suite: first cycle/trend rows (39.5119148, 2670.837085), \
                 (80.0885325, 2698.712468), (48.8754551, 2726.612545); last \
                 rows (-349.0478058, 13274.45771), (-397.5570729, \
                 13299.06107), (-333.1152428, 13323.45428); see \
                 docs/literature/econ-ts.md",
            ],
        )
        .with_reference(hodrick_prescott_1997())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_response(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let descriptor = self.descriptor();
        let mut result = crate::frame::result_of(descriptor);
        let lambda = request.option_f64("lambda").unwrap_or(1600.0);
        let lead = split_columns(&cx.data);
        let mut components =
            table("components", w("Komponen", "Components"), &lead)
                .column(Column::int("index", w("Indeks", "Index")))
                .column(Column::num("observed", w("Teramati", "Observed"), 6))
                .column(Column::num("trend", w("Tren", "Trend"), 6))
                .column(Column::num("cycle", w("Kitaran", "Cycle"), 6));
        let names = request.role(RESPONSE).to_vec();
        let client_groups = groups(cx, &mut result);
        for (index, group) in client_groups.iter().enumerate() {
            cx.progress((50 * index / client_groups.len().max(1)) as u8, "groups");
            cx.check_cancelled()?;
            let columns = series(group, &names)?;
            let y = &columns[0];
            if y.len() < 3 {
                return Err(err_short(
                    "Deretnya terlalu pendek untuk filter Hodrick-Prescott.",
                    "The series is too short for the Hodrick-Prescott filter.",
                ));
            }
            let trend = hp_trend(y, lambda)?;
            let lead_cells = split_cells(&group.split);
            for (t, &value) in y.iter().enumerate() {
                let mut row = lead_cells.clone();
                row.push(Cell::Number((t + 1) as f64));
                row.push(Cell::Number(value));
                row.push(Cell::Number(trend[t]));
                row.push(Cell::Number(value - trend[t]));
                components.row(row);
            }
        }
        result.push(components.build());
        Ok(result)
    }
}

// ---------------------------------------------------------------- STL

/// One equivalent-kernel loess evaluation at 1-based position `xs`
/// (0 and n+1 allowed for the end extrapolations), window
/// `[nleft, nright]` (1-based, inclusive) of the series `y`.
#[allow(clippy::too_many_arguments)]
fn stl_est(
    y: &[f64],
    window: usize,
    full_len: usize,
    degree: usize,
    xs: i64,
    nleft: usize,
    nright: usize,
    userw: bool,
    rw: &[f64],
) -> f64 {
    let rng = (window as f64 - 1.0).max(0.0);
    let mut h = ((xs - nleft as i64).abs()).max((nright as i64 - xs).abs()) as f64;
    if full_len > window {
        h += ((full_len - window) / 2) as f64;
    }
    let h9 = 0.999 * h;
    let h1 = 0.001 * h;
    let mut weights = vec![0.0; y.len()];
    let mut total = 0.0;
    for j in (nleft - 1)..nright {
        let r = ((j + 1) as i64 - xs).abs() as f64;
        if r <= h9 {
            let mut w = if r <= h1 {
                1.0
            } else {
                let u = r / h;
                (1.0 - u * u * u).powi(3)
            };
            if userw {
                w *= rw[j];
            }
            weights[j] = w;
            total += w;
        }
    }
    if total <= 0.0 {
        return f64::NAN;
    }
    for w in weights.iter_mut() {
        *w /= total;
    }
    if h > 0.0 && degree > 0 {
        let a: f64 = ((nleft - 1)..nright)
            .map(|j| weights[j] * (j + 1) as f64)
            .sum();
        let b = xs as f64 - a;
        let c: f64 = ((nleft - 1)..nright)
            .map(|j| weights[j] * ((j + 1) as f64 - a).powi(2))
            .sum();
        if c.sqrt() > 0.001 * rng {
            let b = b / c;
            for j in (nleft - 1)..nright {
                weights[j] *= b * ((j + 1) as f64 - a) + 1.0;
            }
        }
    }
    ((nleft - 1)..nright).map(|j| weights[j] * y[j]).sum()
}

/// Loess-smooths the whole series `y` (fitted length = `y.len()`) with
/// the given window, degree and optional robust weights.
fn stl_ess(
    y: &[f64],
    window: usize,
    degree: usize,
    userw: bool,
    rw: &[f64],
) -> Vec<f64> {
    let n = y.len();
    if n < 2 {
        return y.to_vec();
    }
    let mut out = vec![0.0; n];
    if window >= n {
        for i in 0..n {
            let v = stl_est(y, n, window, degree, (i + 1) as i64, 1, n, userw, rw);
            out[i] = if v.is_nan() { y[i] } else { v };
        }
    } else {
        let nsh = (window + 2) / 2;
        let mut nleft = 1usize;
        let mut nright = window;
        for i in 0..n {
            if i + 1 > nsh && nright != n {
                nleft += 1;
                nright += 1;
            }
            let v = stl_est(y, n, window, degree, (i + 1) as i64, nleft, nright, userw, rw);
            out[i] = if v.is_nan() { y[i] } else { v };
        }
    }
    out
}

/// Plain moving average of width `width` (valid convolution).
fn stl_ma(x: &[f64], width: usize) -> Vec<f64> {
    if width == 1 {
        return x.to_vec();
    }
    (0..=x.len() - width)
        .map(|i| sum(&x[i..i + width]) / width as f64)
        .collect()
}

/// Least odd integer greater than `x`.
fn next_odd_above(x: f64) -> usize {
    let mut v = libm::floor(x) as usize + 1;
    if v % 2 == 0 {
        v += 1;
    }
    v
}

/// Least odd integer at least `x`.
fn next_odd_at_least(x: f64) -> usize {
    let mut v = libm::ceil(x) as usize;
    if v % 2 == 0 {
        v += 1;
    }
    v
}

/// STL configuration after defaults.
struct StlConfig {
    period: usize,
    seasonal: usize,
    trend: usize,
    low_pass: usize,
    seasonal_deg: usize,
    trend_deg: usize,
    low_pass_deg: usize,
    robust: bool,
    inner_iter: usize,
    outer_iter: usize,
}

/// The seasonal smoother of one inner iteration: subseries loess with
/// one extrapolated point at each end, scattered into the padded array.
fn stl_seasonal_smooth(
    detrended: &[f64],
    period: usize,
    cfg: &StlConfig,
    userw: bool,
    rw: &[f64],
) -> Vec<f64> {
    let n = detrended.len();
    let mut padded = vec![0.0; n + 2 * period];
    for j in 0..period {
        let sub: Vec<f64> = (j..n).step_by(period).map(|i| detrended[i]).collect();
        let sub_rw: Vec<f64> = (j..n).step_by(period).map(|i| rw[i]).collect();
        let k = sub.len();
        let sm = stl_ess(&sub, cfg.seasonal, cfg.seasonal_deg, userw, &sub_rw);
        let mut work = vec![0.0; k + 2];
        work[1..k + 1].copy_from_slice(&sm);
        let v0 = stl_est(
            &sub,
            k,
            cfg.seasonal,
            cfg.seasonal_deg,
            0,
            1,
            cfg.seasonal.min(k),
            userw,
            &sub_rw,
        );
        work[0] = if v0.is_nan() { work[1] } else { v0 };
        let vlast = stl_est(
            &sub,
            k,
            cfg.seasonal,
            cfg.seasonal_deg,
            (k + 1) as i64,
            (k + 1).saturating_sub(cfg.seasonal).max(1),
            k,
            userw,
            &sub_rw,
        );
        work[k + 1] = if vlast.is_nan() { work[k] } else { vlast };
        for (m, value) in work.iter().enumerate() {
            padded[m * period + j] = *value;
        }
    }
    padded
}

/// Robustness weights for residuals (bisquare; all ones when the
/// median absolute residual scale is zero).
fn stl_rwts(resid_abs: &[f64]) -> Vec<f64> {
    let n = resid_abs.len();
    let mut sorted = resid_abs.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let cmad = 3.0 * (sorted[n / 2] + sorted[n - n / 2 - 1]);
    if cmad == 0.0 {
        return vec![1.0; n];
    }
    resid_abs
        .iter()
        .map(|&u| {
            if u <= 0.001 * cmad {
                1.0
            } else if u <= 0.999 * cmad {
                let q = u / cmad;
                (1.0 - q * q).powi(2)
            } else {
                0.0
            }
        })
        .collect()
}

/// STL decomposition: returns (seasonal, trend, resid).
fn stl_fit(y: &[f64], cfg: &StlConfig) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    let n = y.len();
    let mut seasonal = vec![0.0; n];
    let mut trend = vec![0.0; n];
    let mut rw = vec![1.0; n];
    let mut use_rw = false;
    let mut pass = 0usize;
    loop {
        for _ in 0..cfg.inner_iter {
            let detrended: Vec<f64> =
                y.iter().zip(&trend).map(|(a, b)| a - b).collect();
            let padded = stl_seasonal_smooth(&detrended, cfg.period, cfg, use_rw, &rw);
            let f = stl_ma(&stl_ma(&stl_ma(&padded, cfg.period), cfg.period), 3);
            let low = stl_ess(&f, cfg.low_pass, cfg.low_pass_deg, false, &rw);
            seasonal = padded[cfg.period..cfg.period + n]
                .iter()
                .zip(&low)
                .map(|(c, l)| c - l)
                .collect();
            let deseas: Vec<f64> =
                y.iter().zip(&seasonal).map(|(a, b)| a - b).collect();
            trend = stl_ess(&deseas, cfg.trend, cfg.trend_deg, use_rw, &rw);
        }
        pass += 1;
        if pass > cfg.outer_iter {
            break;
        }
        let resid_abs: Vec<f64> = y
            .iter()
            .zip(&seasonal)
            .zip(&trend)
            .map(|((a, s), t)| (a - s - t).abs())
            .collect();
        rw = stl_rwts(&resid_abs);
        use_rw = true;
    }
    let resid: Vec<f64> = y
        .iter()
        .zip(&seasonal)
        .zip(&trend)
        .map(|((a, s), t)| a - s - t)
        .collect();
    (seasonal, trend, resid)
}

struct StlMethod;

impl Method for StlMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "econ.ts.stl",
            "Dekomposisi musiman-tren dengan LOESS (STL)",
            "Seasonal-trend decomposition by LOESS (STL)",
        )
        .with_description(
            "Memisahkan deret berkala menjadi komponen musiman, tren dan \
             sisa dengan penghalusan loess berulang (Cleveland et al.), \
             robust terhadap outlier bila diminta.",
            "Splits a periodic series into seasonal, trend and remainder \
             components with iterated loess smoothing (Cleveland et al.), \
             robust to outliers on request.",
        )
        .with_profiles(&PROFILES)
        .with_slot(
            crate::frame::numeric_slot(RESPONSE, "Respons", "Response")
                .with_count(1, Some(1)),
        )
        .with_option(
            OptionSpec::integer("period", "Periode", "Period", 0).with_range(Some(0.0), None),
        )
        .with_option(
            OptionSpec::integer("seasonal", "Jendela musiman", "Seasonal window", 7)
                .with_range(Some(0.0), None),
        )
        .with_option(
            OptionSpec::integer("trend", "Jendela tren", "Trend window", 0)
                .with_range(Some(0.0), None),
        )
        .with_option(
            OptionSpec::integer("low_pass", "Jendela lolos-rendah", "Low-pass window", 0)
                .with_range(Some(0.0), None),
        )
        .with_option(
            OptionSpec::integer("seasonal_deg", "Derajat musiman", "Seasonal degree", 1)
                .with_range(Some(0.0), Some(1.0)),
        )
        .with_option(
            OptionSpec::integer("trend_deg", "Derajat tren", "Trend degree", 1)
                .with_range(Some(0.0), Some(1.0)),
        )
        .with_option(
            OptionSpec::integer(
                "low_pass_deg",
                "Derajat lolos-rendah",
                "Low-pass degree",
                1,
            )
            .with_range(Some(0.0), Some(1.0)),
        )
        .with_option(OptionSpec::boolean("robust", "Robust", "Robust", false))
        .with_option(
            OptionSpec::integer("inner_iter", "Iterasi dalam", "Inner iterations", 0)
                .with_range(Some(0.0), None)
                .advanced(),
        )
        .with_option(
            OptionSpec::integer("outer_iter", "Iterasi luar", "Outer iterations", 0)
                .with_range(Some(0.0), None)
                .advanced(),
        )
        .with_verification(
            VerificationLevel::Published,
            &[
                "statsmodels STL (BSD) on the fixture series \
                 y_t = 10 + 0.3t + 5 sin(2 pi t/12) + eps_t, eps from \
                 RandomState(42), period 12, defaults: resid first values \
                 -0.164147, 0.056077, 0.120829, 0.119899; robust resid \
                 -0.012105, 0.011215, 0.016395, 0.019587; see \
                 docs/literature/econ-ts.md",
            ],
        )
        .with_reference(cleveland_1990())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        let mut report = validate_response(cx, request);
        let period = opt_usize(request, "period", 0);
        if period < 2 {
            report.push(stat_contract::Issue::error(
                ErrorCode::InvalidRequest,
                "Periode musiman sedikitnya 2 harus diberikan.",
                "A seasonal period of at least 2 must be given.",
            ));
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
        let period = opt_usize(request, "period", 0);
        let seasonal = opt_usize(request, "seasonal", 7);
        let trend_req = opt_usize(request, "trend", 0);
        let low_pass_req = opt_usize(request, "low_pass", 0);
        let robust = request.option_bool("robust").unwrap_or(false);
        let cfg = StlConfig {
            period,
            seasonal,
            trend: if trend_req == 0 {
                next_odd_at_least(1.5 * period as f64 / (1.0 - 1.5 / seasonal as f64))
            } else {
                trend_req
            },
            low_pass: if low_pass_req == 0 {
                next_odd_above(period as f64)
            } else {
                low_pass_req
            },
            seasonal_deg: opt_usize(request, "seasonal_deg", 1).min(1),
            trend_deg: opt_usize(request, "trend_deg", 1).min(1),
            low_pass_deg: opt_usize(request, "low_pass_deg", 1).min(1),
            robust,
            inner_iter: {
                let v = opt_usize(request, "inner_iter", 0);
                if v == 0 {
                    if robust { 2 } else { 5 }
                } else {
                    v
                }
            },
            outer_iter: {
                let v = opt_usize(request, "outer_iter", 0);
                if v == 0 {
                    if robust { 15 } else { 0 }
                } else {
                    v
                }
            },
        };
        let odd_at_least_3 = |v: usize| v >= 3 && v % 2 == 1;
        if period >= 2
            && (!odd_at_least_3(cfg.seasonal)
                || !odd_at_least_3(cfg.trend)
                || cfg.trend <= period
                || !odd_at_least_3(cfg.low_pass)
                || cfg.low_pass <= period)
        {
            return Err(EngineError::new(
                ErrorCode::InvalidRequest,
                "Jendela musiman, tren, dan lolos-rendah harus ganjil dan sedikitnya 3; tren dan lolos-rendah harus melebihi periode.",
                "The seasonal, trend and low-pass windows must be odd and at least 3; trend and low-pass must exceed the period.",
            ));
        }
        if period < 2 {
            return Err(EngineError::new(
                ErrorCode::InvalidRequest,
                "Periode musiman sedikitnya 2 harus diberikan.",
                "A seasonal period of at least 2 must be given.",
            ));
        }
        let lead = split_columns(&cx.data);
        let mut components =
            table("components", w("Komponen", "Components"), &lead)
                .column(Column::int("index", w("Indeks", "Index")))
                .column(Column::num("observed", w("Teramati", "Observed"), 6))
                .column(Column::num("seasonal", w("Musiman", "Seasonal"), 6))
                .column(Column::num("trend", w("Tren", "Trend"), 6))
                .column(Column::num("resid", w("Sisa", "Residual"), 6));
        let names = request.role(RESPONSE).to_vec();
        let client_groups = groups(cx, &mut result);
        for (index, group) in client_groups.iter().enumerate() {
            cx.progress((50 * index / client_groups.len().max(1)) as u8, "groups");
            cx.check_cancelled()?;
            let columns = series(group, &names)?;
            let y = &columns[0];
            if y.len() <= period {
                return Err(err_short(
                    "Deretnya tidak lebih panjang daripada periodenya; STL tidak dapat dihitung.",
                    "The series is not longer than its period; STL cannot be computed.",
                ));
            }
            let (seasonal_v, trend_v, resid_v) = stl_fit(y, &cfg);
            let lead_cells = split_cells(&group.split);
            for t in 0..y.len() {
                let mut row = lead_cells.clone();
                row.push(Cell::Number((t + 1) as f64));
                row.push(Cell::Number(y[t]));
                row.push(Cell::Number(seasonal_v[t]));
                row.push(Cell::Number(trend_v[t]));
                row.push(Cell::Number(resid_v[t]));
                components.row(row);
            }
        }
        result.push(components.build());
        Ok(result)
    }
}
