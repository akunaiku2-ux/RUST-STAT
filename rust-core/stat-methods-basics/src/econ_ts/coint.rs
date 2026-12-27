//! Cointegration methods: Engle-Granger, Johansen and the ARDL bounds
//! test. Specification: `docs/literature/econ-ts.md`.

use stat_contract::{
    EngineError, ErrorCode, MethodDescriptor, MethodRequest, MethodResult, OptionSpec, Profile,
    ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_linalg::{Cholesky, Matrix, SymmetricEigen, eigenvalues};
use stat_report::{Cell, Column, Words};

use crate::descriptives::table;
use crate::frame::{check_numeric, groups, split_cells, split_columns, w};
use crate::reg::reference;

use super::tables::Det;
use super::unitroot::{Autolag, adf_fit};
use super::{
    RESPONSE, VARIABLES, design, det_columns, err_short, ols, opt_usize, reason_aliased,
    reason_crit_undefined, reason_p_outside_table, series, validate_unweighted,
};

const PROFILES: [Profile; 3] = [Profile::Neutral, Profile::Spss, Profile::Stata];

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(EgMethod);
    registry.register(JohansenMethod);
    registry.register(VecmMethod);
    registry.register(ArdlMethod);
}

fn engle_granger_1987() -> stat_contract::Reference {
    reference(
        "engle_granger_1987",
        "Engle, R. F., & Granger, C. W. J. (1987). Co-integration and error \
         correction: representation, estimation, and testing. Econometrica, 55, \
         251-276.",
        "10.2307/1913236",
        "Uji kointegrasi dua langkah engle-granger.",
        "The Engle-Granger two-step cointegration test.",
    )
}

fn mackinnon_1996() -> stat_contract::Reference {
    stat_contract::Reference::new(
        "mackinnon_1996",
        "MacKinnon, J. G. (1996). Numerical distribution functions for unit root and \
         cointegration tests. Journal of Applied Econometrics, 11, 601-618.",
        "Nilai kritis residual-based cointegration test.",
        "Critical values for residual-based cointegration tests.",
    )
    .verified()
}

fn johansen_1988() -> stat_contract::Reference {
    reference(
        "johansen_1988",
        "Johansen, S. (1988). Statistical analysis of cointegration vectors. \
         Journal of Economic Dynamics and Control, 12, 231-254.",
        "10.1016/0165-1889(88)90041-3",
        "Statistik likelihood-ratio trace dan eigenvalue maksimum.",
        "The trace and maximum-eigenvalue likelihood-ratio statistics.",
    )
}

fn johansen_1991() -> stat_contract::Reference {
    reference(
        "johansen_1991",
        "Johansen, S. (1991). Estimation and hypothesis testing of cointegration \
         vectors in Gaussian vector autoregressive models. Econometrica, 59, \
         1551-1580.",
        "10.2307/2938278",
        "Estimasi hubungan kointegrasi dalam model VAR Gaussian.",
        "Cointegration-vector estimation in Gaussian VAR models.",
    )
}

fn mhm_1999() -> stat_contract::Reference {
    stat_contract::Reference::new(
        "mhm_1999",
        "MacKinnon, J. G., Haug, A. A., & Michelis, L. (1999). Numerical \
         distribution functions of likelihood ratio tests for cointegration. \
         Journal of Applied Econometrics, 14, 563-577.",
        "Tabel nilai kritis Johansen.",
        "The Johansen critical-value tables.",
    )
    .verified()
}

fn pesaran_2001() -> stat_contract::Reference {
    reference(
        "pesaran_2001",
        "Pesaran, M. H., Shin, Y., & Smith, R. J. (2001). Bounds testing \
         approaches to the analysis of level relationships. Journal of Applied \
         Econometrics, 16, 289-326.",
        "10.1002/jae.616",
        "Uji bounds kointegrasi ARDL dan lima kasus deterministiknya.",
        "The ARDL bounds test for cointegration and its five cases.",
    )
}

fn kripfganz_schneider_2020() -> stat_contract::Reference {
    reference(
        "kripfganz_schneider_2020",
        "Kripfganz, S., & Schneider, D. C. (2020). Response surface regressions \
         for critical value bounds and approximate p-values in equilibrium \
         correction models. Oxford Bulletin of Economics and Statistics, 82, \
         1456-1481.",
        "10.1111/obes.12377",
        "Permukaan nilai-p aproksimasi untuk uji bounds.",
        "Approximate p-value response surfaces for the bounds test.",
    )
}

fn coef_table(id: &str, lead: &[Column]) -> stat_report::TableBuilder {
    table(id, w("Koefisien regresi", "Regression coefficients"), lead)
        .column(Column::text("term", w("Istilah", "Term")))
        .column(Column::num("estimate", w("Perkiraan", "Estimate"), 6))
        .column(Column::num("std_error", w("Galat baku", "Std. error"), 6))
}

fn push_coef_row(
    builder: &mut stat_report::TableBuilder,
    lead_cells: &[Cell],
    term: &str,
    estimate: f64,
    se: f64,
) {
    let mut row = lead_cells.to_vec();
    row.push(Cell::name(term));
    row.push(Cell::Number(estimate));
    row.push(Cell::or(se, &reason_aliased()));
    builder.row(row);
}

// ---------------------------------------------------------------- Engle-Granger

struct EgOutcome {
    stat: Option<f64>,
    p_value: Option<f64>,
    lags: Option<usize>,
    nobs: Option<usize>,
    critical: Option<[f64; 3]>,
    terms: Vec<String>,
    fit: super::Fit,
    perfect: bool,
}

fn eg_fit(
    y: &[f64],
    xs: &[Vec<f64>],
    x_names: &[String],
    det: Det,
    autolag: Autolag,
    max_lag: usize,
) -> Result<EgOutcome, EngineError> {
    let n = y.len();
    let times: Vec<f64> = (1..=n).map(|t| t as f64).collect();
    let (det_names, det_cols) = det_columns(det, &times);
    let mut columns: Vec<Vec<f64>> = xs.to_vec();
    columns.extend(det_cols);
    let mut terms: Vec<String> = x_names.to_vec();
    terms.extend(det_names.iter().map(|s| s.to_string()));
    let fit = ols(&design(&columns, n), y)?;
    let tss = if det.count() >= 1 {
        let mean = y.iter().sum::<f64>() / n as f64;
        y.iter().map(|v| (v - mean) * (v - mean)).sum::<f64>()
    } else {
        y.iter().map(|v| v * v).sum::<f64>()
    };
    let r2 = if tss > 0.0 { 1.0 - fit.rss / tss } else { 1.0 };
    let n_vars = 1 + xs.len();
    let critical = if det == Det::N {
        None
    } else {
        super::tables::mackinnon_critical(det, n_vars, n - 1)
    };
    if r2 >= 1.0 - 100.0 * f64::EPSILON.sqrt() {
        return Ok(EgOutcome {
            stat: None,
            p_value: None,
            lags: None,
            nobs: None,
            critical,
            terms,
            fit,
            perfect: true,
        });
    }
    let adf = adf_fit(&fit.resid, Det::N, autolag, max_lag)?;
    let p_value = super::tables::mackinnon_pvalue(det, n_vars, adf.stat);
    Ok(EgOutcome {
        stat: Some(adf.stat),
        p_value,
        lags: Some(adf.lags),
        nobs: Some(adf.nobs),
        critical,
        terms,
        fit,
        perfect: false,
    })
}

struct EgMethod;

impl Method for EgMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "econ.ts.coint_engle_granger",
            "Uji kointegrasi Engle-Granger",
            "Engle-Granger cointegration test",
        )
        .with_description(
            "Uji kointegrasi dua langkah Engle-Granger: OLS variabel \
             variabel terikat pada regresornya, lalu uji ADF tanpa deterministik \
             pada residunya dengan nilai kritis MacKinnon.",
            "The Engle-Granger two-step cointegration test: OLS of the \
             response on its regressors, then an ADF test without \
             deterministics on the residuals with MacKinnon critical \
             values.",
        )
        .with_profiles(&PROFILES)
        .with_slot(
            crate::frame::numeric_slot(RESPONSE, "Variabel terikat", "Response")
                .with_count(1, Some(1)),
        )
        .with_slot(crate::frame::numeric_slot(
            VARIABLES,
            "Regresor",
            "Regressors",
        ))
        .with_option(OptionSpec::choice(
            "trend",
            "Deterministik",
            "Deterministics",
            &["c", "ct", "ctt", "n"],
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
            &["Stata egranger critical values via the statsmodels BSD \
                 test suite (T=200): trend ct, one regressor \
                 -4.406102369132/-3.82866685109/-3.532082997903; trend c, \
                 one regressor \
                 -3.952321293401682/-3.367006313729/-3.065831247948; on \
                 macrodata realcons on realgdp (trend c, AIC): statistic \
                 -1.830171, p-value 0.614955; see docs/literature/econ-ts.md"],
        )
        .with_reference(engle_granger_1987())
        .with_reference(mackinnon_1996())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        let mut report = validate_unweighted(cx);
        report.merge(check_numeric(cx, request.role(RESPONSE), RESPONSE));
        report.merge(check_numeric(cx, request.role(VARIABLES), VARIABLES));
        report
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let descriptor = self.descriptor();
        let mut result = crate::frame::result_of(descriptor);
        let det = match request.option_str("trend") {
            Some("ct") => Det::Ct,
            Some("ctt") => Det::Ctt,
            Some("n") => Det::N,
            _ => Det::C,
        };
        let autolag = match request.option_str("autolag") {
            Some("bic") => Autolag::Bic,
            Some("t-stat") => Autolag::TStat,
            Some("none") => Autolag::None,
            _ => Autolag::Aic,
        };
        let max_lag = opt_usize(request, "max_lag", 0);
        let lead = split_columns(&cx.data);
        let mut test = table("test", w("Uji Engle-Granger", "Engle-Granger test"), &lead)
            .column(Column::num("statistic", w("Statistik", "Statistic"), 6))
            .column(Column::num("p_value", w("Nilai-p", "p-value"), 6))
            .column(Column::int("used_lags", w("Lag terpakai", "Used lags")))
            .column(Column::int("nobs", w("Pengamatan", "Observations")))
            .column(Column::num("critical_1", w("Kritis 1%", "1% critical"), 6))
            .column(Column::num("critical_5", w("Kritis 5%", "5% critical"), 6))
            .column(Column::num(
                "critical_10",
                w("Kritis 10%", "10% critical"),
                6,
            ));
        let mut coefs = coef_table("coefficients", &lead);
        let y_names = request.role(RESPONSE).to_vec();
        let x_names = request.role(VARIABLES).to_vec();
        let mut all = y_names.clone();
        all.extend_from_slice(&x_names);
        let mut warned_p = false;
        let mut warned_crit = false;
        let client_groups = groups(cx, &mut result);
        for (index, group) in client_groups.iter().enumerate() {
            cx.progress((50 * index / client_groups.len().max(1)) as u8, "groups");
            cx.check_cancelled()?;
            let columns = series(group, &all)?;
            let y = &columns[0];
            let xs: Vec<Vec<f64>> = columns[1..].to_vec();
            let outcome = eg_fit(y, &xs, &x_names, det, autolag, max_lag)?;
            if outcome.perfect {
                result.warn(
                    "W_PERFECT_FIT",
                    "Regresi tahap pertama hampir sempurna; statistik uji tidak terdefinisi.",
                    "The first-stage regression fits almost perfectly; the test statistic is undefined.",
                );
            }
            if outcome.p_value.is_none() && !outcome.perfect && !warned_p {
                warned_p = true;
                result.warn(
                    "W_P_UNDEFINED",
                    "Nilai-p di luar tabel permukaan untuk jumlah variabel ini.",
                    "The p-value lies outside the response-surface table for this many variables.",
                );
            }
            if outcome.critical.is_none() && !warned_crit {
                warned_crit = true;
                result.warn(
                    "W_CRIT_UNDEFINED",
                    "Nilai kritis tidak tersedia untuk kasus ini.",
                    "Critical values are not available for this case.",
                );
            }
            let lead_cells = split_cells(&group.split);
            let reason_perfect = w("residu tahap pertama nol", "first-stage residuals are zero");
            let num_or = |value: Option<f64>, reason: &Words| -> Cell {
                match value {
                    Some(v) => Cell::Number(v),
                    None => Cell::Undefined(reason.clone()),
                }
            };
            let num_int = |value: Option<usize>, reason: &Words| -> Cell {
                match value {
                    Some(v) => Cell::Number(v as f64),
                    None => Cell::Undefined(reason.clone()),
                }
            };
            let mut row = lead_cells.clone();
            row.push(num_or(outcome.stat, &reason_perfect));
            row.push(num_or(outcome.p_value, &reason_p_outside_table()));
            row.push(num_int(outcome.lags, &reason_perfect));
            row.push(num_int(outcome.nobs, &reason_perfect));
            match outcome.critical {
                Some(crit) => {
                    row.push(Cell::Number(crit[0]));
                    row.push(Cell::Number(crit[1]));
                    row.push(Cell::Number(crit[2]));
                }
                None => {
                    for _ in 0..3 {
                        row.push(Cell::Undefined(reason_crit_undefined()));
                    }
                }
            }
            test.row(row);
            let se = outcome.fit.se();
            for (j, term) in outcome.terms.iter().enumerate() {
                push_coef_row(&mut coefs, &lead_cells, term, outcome.fit.beta[j], se[j]);
            }
        }
        result.push(test.build());
        result.push(coefs.build());
        Ok(result)
    }
}

// ---------------------------------------------------------------- Johansen

struct JohRow {
    rank: usize,
    eigenvalue: f64,
    trace: f64,
    max_eig: f64,
}

/// Residuals of each column of `data` (rows x cols) on the deterministic
/// terms of order `f` (-1: identity, 0: demean, 1: constant + trend).
fn detrend_columns(data: &[Vec<f64>], f: i32) -> Vec<Vec<f64>> {
    if f < 0 || data.is_empty() {
        return data.to_vec();
    }
    let rows = data[0].len();
    let times: Vec<f64> = (1..=rows).map(|t| t as f64).collect();
    let (_, det_cols) = det_columns(if f == 0 { Det::C } else { Det::Ct }, &times);
    let x = design(&det_cols, rows);
    data.iter()
        .map(|col| {
            ols(&x, col)
                .map(|fit| fit.resid)
                .unwrap_or_else(|_| col.clone())
        })
        .collect()
}

/// Residuals of each column of `data` on the columns of `z` (empty z:
/// identity).
fn residualise(data: &[Vec<f64>], z: &[Vec<f64>]) -> Vec<Vec<f64>> {
    if z.is_empty() {
        return data.to_vec();
    }
    let rows = data[0].len();
    let x = design(z, rows);
    data.iter()
        .map(|col| {
            ols(&x, col)
                .map(|fit| fit.resid)
                .unwrap_or_else(|_| col.clone())
        })
        .collect()
}

/// Cross-products `A'B / T` of row-aligned column sets.
fn cross(a: &[Vec<f64>], b: &[Vec<f64>], t: usize) -> Matrix {
    let k = a.len();
    Matrix::from_fn(k, k, |i, j| {
        a[i].iter().zip(&b[j]).map(|(x, y)| x * y).sum::<f64>() / t as f64
    })
}

fn solve_spd(m: &Matrix, rhs: &Matrix) -> Option<Matrix> {
    let chol = Cholesky::new(m).ok()?;
    let cols = rhs.columns();
    let mut out = Matrix::zeros(m.rows(), cols);
    for j in 0..cols {
        let column: Vec<f64> = rhs.column(j).to_vec();
        let solved = chol.solve(&column).ok()?;
        for i in 0..m.rows() {
            out[(i, j)] = solved[i];
        }
    }
    Some(out)
}

fn johansen_compute(
    data: &[Vec<f64>],
    det_order: i32,
    k_ar_diff: usize,
) -> Result<Vec<JohRow>, EngineError> {
    let k = data.len();
    let n = data[0].len();
    let f = if det_order < 0 { -1 } else { 0 };
    let levels = detrend_columns(data, det_order);
    // dx[i] = levels[i+1] - levels[i], i = 0..n-2.
    let dx: Vec<Vec<f64>> = levels
        .iter()
        .map(|col| col.windows(2).map(|w| w[1] - w[0]).collect())
        .collect();
    if n < k_ar_diff + 3 {
        return Err(err_short(
            "Deretnya terlalu pendek untuk uji Johansen yang diminta.",
            "The series are too short for the requested Johansen test.",
        ));
    }
    let t = n - 1 - k_ar_diff;
    let slice = |cols: &[Vec<f64>], from: usize| -> Vec<Vec<f64>> {
        cols.iter().map(|c| c[from..from + t].to_vec()).collect()
    };
    let dx_s = detrend_columns(&slice(&dx, k_ar_diff), f);
    let dx_ref = &dx;
    let z: Vec<Vec<f64>> = (1..=k_ar_diff)
        .flat_map(|lag| {
            (0..k).map(move |v| dx_ref[v][k_ar_diff - lag..k_ar_diff - lag + t].to_vec())
        })
        .collect();
    let z = detrend_columns(&z, f);
    let lx = detrend_columns(&slice(&levels, k_ar_diff), f);
    let r0 = residualise(&dx_s, &z);
    let r1 = residualise(&lx, &z);
    let s00 = cross(&r0, &r0, t);
    let s01 = cross(&r0, &r1, t);
    let s10 = cross(&r1, &r0, t);
    let s11 = cross(&r1, &r1, t);
    let singular = || {
        EngineError::new(
            ErrorCode::InvalidRequest,
            "Matriks momen Johansen singular; sistemnya tidak dapat diestimasi.",
            "The Johansen moment matrices are singular; the system cannot be estimated.",
        )
    };
    let x1 = solve_spd(&s11, &s10).ok_or_else(singular)?;
    let x2 = solve_spd(&s00, &s01).ok_or_else(singular)?;
    let m = x1.multiply(&x2).map_err(|_| singular())?;
    let values = eigenvalues(&m).map_err(|_| singular())?;
    let mut lambdas: Vec<f64> = values
        .iter()
        .map(|c| c.re.clamp(0.0, 1.0 - f64::EPSILON))
        .collect();
    lambdas.sort_by(|a, b| b.partial_cmp(a).unwrap_or(std::cmp::Ordering::Equal));
    lambdas.resize(k, 0.0);
    let mut rows = Vec::with_capacity(k);
    for rank in 0..k {
        let tail: f64 = lambdas[rank..]
            .iter()
            .map(|lambda| libm::log(1.0 - lambda))
            .sum();
        rows.push(JohRow {
            rank,
            eigenvalue: lambdas[rank],
            trace: -(t as f64) * tail,
            max_eig: -(t as f64) * libm::log(1.0 - lambdas[rank]),
        });
    }
    Ok(rows)
}

struct JohansenMethod;

impl Method for JohansenMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "econ.ts.coint_johansen",
            "Uji kointegrasi Johansen",
            "Johansen cointegration test",
        )
        .with_description(
            "Uji peringkat kointegrasi Johansen: statistik trace dan \
             eigenvalue maksimum dari sistem VAR dalam bentuk koreksi \
             kesalahan, dengan nilai kritis MacKinnon-Haug-Michelis.",
            "The Johansen cointegration-rank test: trace and maximum-\
             eigenvalue statistics from the error-correction form of \
             the VAR, with MacKinnon-Haug-Michelis critical values.",
        )
        .with_profiles(&PROFILES)
        .with_slot(crate::frame::numeric_slot(
            VARIABLES,
            "Variabel",
            "Variables",
        ))
        .with_option(
            OptionSpec::integer("det_order", "Orde deterministik", "Deterministic order", 0)
                .with_range(Some(-1.0), Some(1.0)),
        )
        .with_option(
            OptionSpec::integer("k_ar_diff", "Lag AR beda", "AR difference lags", 1)
                .with_range(Some(0.0), None),
        )
        .with_verification(
            VerificationLevel::Published,
            &["statsmodels coint_johansen on log macrodata levels \
                 (realgdp, realcons, realinv), k_ar_diff 1: det_order -1 \
                 trace 110.033/12.304/0.055, max-eig 97.728/12.250/0.055; \
                 det_order 0 trace 28.868/11.444/2.591; det_order 1 trace \
                 26.991/9.229/2.557; see docs/literature/econ-ts.md"],
        )
        .with_reference(johansen_1988())
        .with_reference(johansen_1991())
        .with_reference(mhm_1999())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        let mut report = validate_unweighted(cx);
        report.merge(check_numeric(cx, request.role(VARIABLES), VARIABLES));
        report
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let descriptor = self.descriptor();
        let mut result = crate::frame::result_of(descriptor);
        let det_order = request.option_i64("det_order").unwrap_or(0) as i32;
        let k_ar_diff = opt_usize(request, "k_ar_diff", 1);
        let lead = split_columns(&cx.data);
        let mut test = table("test", w("Uji Johansen", "Johansen test"), &lead)
            .column(Column::int("rank", w("Peringkat", "Rank")))
            .column(Column::num(
                "eigenvalue",
                w("Nilai eigen", "Eigenvalue"),
                10,
            ))
            .column(Column::num("trace", w("Trace", "Trace"), 6))
            .column(Column::num(
                "trace_crit_90",
                w("Trace kritis 90%", "90% trace critical"),
                6,
            ))
            .column(Column::num(
                "trace_crit_95",
                w("Trace kritis 95%", "95% trace critical"),
                6,
            ))
            .column(Column::num(
                "trace_crit_99",
                w("Trace kritis 99%", "99% trace critical"),
                6,
            ))
            .column(Column::num(
                "max_eig",
                w("Eigen terbesar", "Largest eig."),
                6,
            ))
            .column(Column::num(
                "max_eig_crit_90",
                w("Eigen terbesar kritis 90%", "90% max-eig critical"),
                6,
            ))
            .column(Column::num(
                "max_eig_crit_95",
                w("Eigen terbesar kritis 95%", "95% max-eig critical"),
                6,
            ))
            .column(Column::num(
                "max_eig_crit_99",
                w("Eigen terbesar kritis 99%", "99% max-eig critical"),
                6,
            ));
        let names = request.role(VARIABLES).to_vec();
        let mut warned = false;
        let client_groups = groups(cx, &mut result);
        for (index, group) in client_groups.iter().enumerate() {
            cx.progress((50 * index / client_groups.len().max(1)) as u8, "groups");
            cx.check_cancelled()?;
            let data = series(group, &names)?;
            if data[0].len() < 3 {
                return Err(err_short(
                    "Deretnya terlalu pendek untuk uji Johansen.",
                    "The series are too short for the Johansen test.",
                ));
            }
            let rows = johansen_compute(&data, det_order, k_ar_diff)?;
            let k = names.len();
            let lead_cells = split_cells(&group.split);
            for row_data in &rows {
                let n_remain = k - row_data.rank;
                let trace_crit = super::tables::johansen_critical(false, det_order, n_remain);
                let max_crit = super::tables::johansen_critical(true, det_order, n_remain);
                if trace_crit.is_none() && !warned {
                    warned = true;
                    result.warn(
                        "W_CRIT_UNDEFINED",
                        "Nilai kritis Johansen tidak tersedia untuk dimensi sistem ini.",
                        "Johansen critical values are not available for this system dimension.",
                    );
                }
                let mut row = lead_cells.clone();
                row.push(Cell::Number(row_data.rank as f64));
                row.push(Cell::Number(row_data.eigenvalue));
                row.push(Cell::Number(row_data.trace));
                match trace_crit {
                    Some(c) => {
                        row.push(Cell::Number(c[0]));
                        row.push(Cell::Number(c[1]));
                        row.push(Cell::Number(c[2]));
                    }
                    None => {
                        for _ in 0..3 {
                            row.push(Cell::Undefined(reason_crit_undefined()));
                        }
                    }
                }
                row.push(Cell::Number(row_data.max_eig));
                match max_crit {
                    Some(c) => {
                        row.push(Cell::Number(c[0]));
                        row.push(Cell::Number(c[1]));
                        row.push(Cell::Number(c[2]));
                    }
                    None => {
                        for _ in 0..3 {
                            row.push(Cell::Undefined(reason_crit_undefined()));
                        }
                    }
                }
                test.row(row);
            }
        }
        result.push(test.build());
        Ok(result)
    }
}

// ---------------------------------------------------------------- VECM

/// Gaussian elimination with partial pivoting (small dense systems).
fn solve_dense(a: &Matrix, b: &Matrix) -> Option<Matrix> {
    let n = a.rows();
    let cols = b.columns();
    let mut aug: Vec<Vec<f64>> = (0..n)
        .map(|i| {
            let mut row: Vec<f64> = (0..n).map(|j| a[(i, j)]).collect();
            row.extend((0..cols).map(|j| b[(i, j)]));
            row
        })
        .collect();
    for col in 0..n {
        let mut pivot = col;
        for r in col..n {
            if aug[r][col].abs() > aug[pivot][col].abs() {
                pivot = r;
            }
        }
        if aug[pivot][col].abs() == 0.0 {
            return None;
        }
        aug.swap(col, pivot);
        let d = aug[col][col];
        for r in 0..n {
            if r != col {
                let factor = aug[r][col] / d;
                if factor != 0.0 {
                    for c in col..(n + cols) {
                        aug[r][c] -= factor * aug[col][c];
                    }
                }
            }
        }
    }
    Some(Matrix::from_fn(n, cols, |i, j| aug[i][n + j] / aug[i][i]))
}

/// Forward substitution `L X = B` for a lower-triangular `L`.
fn solve_lower(l: &Matrix, b: &Matrix) -> Option<Matrix> {
    let n = l.rows();
    let cols = b.columns();
    let mut out = Matrix::zeros(n, cols);
    for i in 0..n {
        if l[(i, i)] == 0.0 {
            return None;
        }
        for j in 0..cols {
            let mut acc = b[(i, j)];
            for m in 0..i {
                acc -= l[(i, m)] * out[(m, j)];
            }
            out[(i, j)] = acc / l[(i, i)];
        }
    }
    Some(out)
}

/// Backward substitution `U X = B` for an upper-triangular `U`.
fn solve_upper(u: &Matrix, b: &Matrix) -> Option<Matrix> {
    let n = u.rows();
    let cols = b.columns();
    let mut out = Matrix::zeros(n, cols);
    for i in (0..n).rev() {
        if u[(i, i)] == 0.0 {
            return None;
        }
        for j in 0..cols {
            let mut acc = b[(i, j)];
            for m in (i + 1)..n {
                acc -= u[(i, m)] * out[(m, j)];
            }
            out[(i, j)] = acc / u[(i, i)];
        }
    }
    Some(out)
}

fn logdet_spd_c(m: &Matrix) -> Option<f64> {
    let chol = Cholesky::new(m).ok()?;
    let l = chol.l();
    let mut value = 0.0;
    for i in 0..m.rows() {
        value += libm::log(l[(i, i)]);
    }
    Some(2.0 * value)
}

/// One estimated VECM.
struct VecmFit {
    alpha: Vec<Vec<f64>>,
    beta: Vec<Vec<f64>>,
    beta_rows: Vec<String>,
    gamma: Vec<Vec<f64>>,
    gamma_terms: Vec<String>,
    loglik: f64,
    nobs: usize,
}

#[allow(clippy::too_many_arguments)]
fn vecm_fit(
    data: &[Vec<f64>],
    names: &[String],
    rank: usize,
    k_ar_diff: usize,
    deterministic: &str,
) -> Result<VecmFit, EngineError> {
    let k = data.len();
    let n = data[0].len();
    let p = k_ar_diff + 1;
    let singular = || {
        EngineError::new(
            ErrorCode::InvalidRequest,
            "Matriks momen VECM singular; sistemnya tidak dapat diestimasi.",
            "The VECM moment matrices are singular; the system cannot be estimated.",
        )
    };
    if n < p + 2 {
        return Err(err_short(
            "Deretnya terlalu pendek untuk VECM yang diminta.",
            "The series are too short for the requested VECM.",
        ));
    }
    let t = n - p;
    let has_const_out = deterministic == "co" || deterministic == "colo";
    let has_const_in = deterministic == "ci" || deterministic == "cili";
    let has_trend_out = deterministic == "lo" || deterministic == "colo";
    let has_trend_in = deterministic == "li" || deterministic == "cili";

    // Estimation-sample differences and lagged levels (augmented by
    // the inside-deterministic terms).
    let dy: Vec<Vec<f64>> = data
        .iter()
        .map(|col| (0..t).map(|j| col[p + j] - col[p + j - 1]).collect())
        .collect();
    let mut z1: Vec<Vec<f64>> = data
        .iter()
        .map(|col| (0..t).map(|j| col[p + j - 1]).collect())
        .collect();
    let mut beta_rows: Vec<String> = names.to_vec();
    if has_const_in {
        z1.push(vec![1.0; t]);
        beta_rows.push("const".to_string());
    }
    if has_trend_in {
        z1.push((0..t).map(|j| (j + p) as f64).collect());
        beta_rows.push("trend".to_string());
    }

    // Short-run regressors: lagged differences, then outside terms.
    let mut delta_x: Vec<Vec<f64>> = Vec::new();
    let mut gamma_terms: Vec<String> = Vec::new();
    for lag in 1..=k_ar_diff {
        for (v, col) in data.iter().enumerate() {
            delta_x.push(
                (0..t)
                    .map(|j| col[p + j - lag] - col[p + j - lag - 1])
                    .collect(),
            );
            gamma_terms.push(format!("lag{lag}_{}", names[v]));
        }
    }
    if has_const_out {
        delta_x.push(vec![1.0; t]);
        gamma_terms.push("const".to_string());
    }
    if has_trend_out {
        delta_x.push((0..t).map(|j| (j + p + 1) as f64).collect());
        gamma_terms.push("trend".to_string());
    }
    if t <= delta_x.len() + z1.len() {
        return Err(err_short(
            "Deretnya terlalu pendek untuk VECM yang diminta.",
            "The series are too short for the requested VECM.",
        ));
    }

    let r0 = residualise(&dy, &delta_x);
    let r1 = residualise(&z1, &delta_x);
    let s00 = cross(&r0, &r0, t);
    let s01 = cross(&r0, &r1, t);
    let s10 = cross(&r1, &r0, t);
    let s11 = cross(&r1, &r1, t);
    let ka = z1.len();

    let (alpha, beta) = if rank == 0 {
        (Vec::new(), Vec::new())
    } else {
        let chol11 = Cholesky::new(&s11).map_err(|_| singular())?;
        let l11 = chol11.l().clone();
        let x2 = solve_spd(&s00, &s01).ok_or_else(singular)?;
        let mid = s10.multiply(&x2).map_err(|_| singular())?;
        let y = solve_lower(&l11, &mid).ok_or_else(singular)?;
        // M = L^{-1} S10 S00^{-1} S01 L'^{-1} = (L^{-1} Y')'.
        let yt = y.transpose();
        let mt = solve_lower(&l11, &yt).ok_or_else(singular)?;
        let m = mt.transpose();
        let eigen = SymmetricEigen::new(&m).map_err(|_| singular())?;
        // Beta columns for the rank largest eigenvalues (values ascend).
        let mut beta_cols = Matrix::zeros(ka, rank);
        let lt = l11.transpose();
        for c in 0..rank {
            let src = ka - rank + c;
            let u: Vec<f64> = (0..ka).map(|i| eigen.vectors[(i, src)]).collect();
            let u_mat = Matrix::from_fn(ka, 1, |i, _| u[i]);
            let solved = solve_upper(&lt, &u_mat).ok_or_else(singular)?;
            for i in 0..ka {
                beta_cols[(i, c)] = solved[(i, 0)];
            }
        }
        // Normalise: the top rank-by-rank block becomes the identity.
        let top = Matrix::from_fn(rank, rank, |i, j| beta_cols[(i, j)]);
        let ident = Matrix::from_fn(rank, rank, |i, j| f64::from(u8::from(i == j)));
        let top_inv = solve_dense(&top, &ident).ok_or_else(singular)?;
        let beta_tilde = beta_cols.multiply(&top_inv).map_err(|_| singular())?;
        // Alpha = S01 beta (beta' S11 beta)^{-1}; with A = beta' S11 beta
        // symmetric, alpha' = A^{-1} beta' S10, solved column by column.
        let bt = beta_tilde.transpose();
        let inner = bt
            .multiply(&s11)
            .and_then(|m| m.multiply(&beta_tilde))
            .map_err(|_| singular())?;
        let chol_inner = Cholesky::new(&inner).map_err(|_| singular())?;
        let bts10 = bt.multiply(&s10).map_err(|_| singular())?;
        let mut alpha = vec![vec![0.0; rank]; k];
        for j in 0..k {
            let rhs: Vec<f64> = (0..rank).map(|c| bts10[(c, j)]).collect();
            let solved = chol_inner.solve(&rhs).map_err(|_| singular())?;
            for c in 0..rank {
                alpha[j][c] = solved[c];
            }
        }
        let beta: Vec<Vec<f64>> = (0..ka)
            .map(|i| (0..rank).map(|j| beta_tilde[(i, j)]).collect())
            .collect();
        (alpha, beta)
    };

    // Long-run component alpha beta' z1 (zero when rank is 0).
    let long_run: Vec<Vec<f64>> = if rank == 0 {
        vec![vec![0.0; t]; k]
    } else {
        let pi = Matrix::from_fn(k, ka, |i, j| {
            (0..rank).map(|c| alpha[i][c] * beta[j][c]).sum::<f64>()
        });
        let z1_mat = Matrix::from_fn(ka, t, |i, j| z1[i][j]);
        let prod = pi.multiply(&z1_mat).map_err(|_| singular())?;
        (0..k)
            .map(|i| (0..t).map(|j| prod[(i, j)]).collect())
            .collect()
    };
    let adjusted: Vec<Vec<f64>> = dy
        .iter()
        .zip(&long_run)
        .map(|(d, l)| d.iter().zip(l).map(|(a, b)| a - b).collect())
        .collect();
    let x = design(&delta_x, t);
    let mut gamma: Vec<Vec<f64>> = Vec::with_capacity(k);
    let mut resid_rows: Vec<Vec<f64>> = Vec::with_capacity(k);
    for eq in adjusted.iter() {
        let fit = ols(&x, eq)?;
        gamma.push(fit.beta);
        resid_rows.push(fit.resid);
    }
    let sigma_u = cross(&resid_rows, &resid_rows, t);
    let logdet = logdet_spd_c(&sigma_u).ok_or_else(singular)?;
    let loglik =
        -0.5 * t as f64 * (k as f64 * libm::log(2.0 * std::f64::consts::PI) + logdet + k as f64);
    Ok(VecmFit {
        alpha,
        beta,
        beta_rows,
        gamma,
        gamma_terms,
        loglik,
        nobs: t,
    })
}

struct VecmMethod;

impl Method for VecmMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "econ.ts.vecm",
            "Model koreksi kesalahan vektor",
            "Vector error-correction model",
        )
        .with_description(
            "Mengestimasi VECM dengan likelihood maksimum: Π diuraikan \
             menjadi αβ' dari regresi peringkat tereduksi Johansen, \
             bersama matriks Γ jangka pendek dan deterministik.",
            "Estimates a VECM by maximum likelihood: Π is decomposed \
             into αβ' from the Johansen reduced-rank regression, \
             together with the short-run Γ matrices and deterministics.",
        )
        .with_profiles(&PROFILES)
        .with_slot(crate::frame::numeric_slot(
            VARIABLES,
            "Variabel",
            "Variables",
        ))
        .with_option(
            OptionSpec::integer("rank", "Peringkat kointegrasi", "Cointegration rank", 1)
                .with_range(Some(0.0), None),
        )
        .with_option(
            OptionSpec::integer("k_ar_diff", "Lag AR beda", "AR difference lags", 1)
                .with_range(Some(0.0), None),
        )
        .with_option(OptionSpec::choice(
            "deterministic",
            "Deterministik",
            "Deterministics",
            &["n", "co", "ci", "lo", "li", "colo", "cili"],
            "co",
        ))
        .with_verification(
            VerificationLevel::Published,
            &[
                "statsmodels VECM on log macrodata levels (realgdp, realcons, \
               realinv), rank 1, k_ar_diff 1, deterministic co: alpha \
               -0.0005697308/0.0001281545/-0.0071397585, beta \
               1/-20.0969063879/15.6607698598, log-likelihood \
               1972.6571071290368; see docs/literature/econ-ts.md",
            ],
        )
        .with_reference(johansen_1988())
        .with_reference(engle_granger_1987())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        let mut report = validate_unweighted(cx);
        report.merge(check_numeric(cx, request.role(VARIABLES), VARIABLES));
        report
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let descriptor = self.descriptor();
        let mut result = crate::frame::result_of(descriptor);
        let rank = opt_usize(request, "rank", 1);
        let k_ar_diff = opt_usize(request, "k_ar_diff", 1);
        let deterministic = request.option_str("deterministic").unwrap_or("co");
        let lead = split_columns(&cx.data);
        let mut alpha_table = table("alpha", w("Alpha", "Alpha"), &lead)
            .column(Column::text("row", w("Baris", "Row")))
            .column(Column::int("column", w("Kolom", "Column")))
            .column(Column::num("value", w("Nilai", "Value"), 10));
        let mut beta_table = table("beta", w("Beta", "Beta"), &lead)
            .column(Column::text("row", w("Baris", "Row")))
            .column(Column::int("column", w("Kolom", "Column")))
            .column(Column::num("value", w("Nilai", "Value"), 10));
        let mut gamma_table = table("gamma", w("Gamma", "Gamma"), &lead)
            .column(Column::text("equation", w("Persamaan", "Equation")))
            .column(Column::text("term", w("Suku", "Term")))
            .column(Column::num("estimate", w("Taksiran", "Estimate"), 10));
        let mut fit_table = table("fit", w("Kesesuaian", "Fit"), &lead)
            .column(Column::int("rank", w("Peringkat", "Rank")))
            .column(Column::int(
                "k_ar_diff",
                w("Lag AR beda", "AR difference lags"),
            ))
            .column(Column::int("nobs", w("Pengamatan", "Observations")))
            .column(Column::num(
                "log_likelihood",
                w("Log-likelihood", "Log-likelihood"),
                6,
            ));
        let names = request.role(VARIABLES).to_vec();
        let client_groups = groups(cx, &mut result);
        for (index, group) in client_groups.iter().enumerate() {
            cx.progress((50 * index / client_groups.len().max(1)) as u8, "groups");
            cx.check_cancelled()?;
            let data = series(group, &names)?;
            if data[0].len() < 3 {
                return Err(err_short(
                    "Deretnya terlalu pendek untuk VECM.",
                    "The series are too short for a VECM.",
                ));
            }
            if rank > names.len() {
                return Err(EngineError::new(
                    ErrorCode::InvalidRequest,
                    format!(
                        "Peringkat kointegrasi {rank} melebihi jumlah variabel {}.",
                        names.len()
                    ),
                    format!(
                        "The cointegration rank {rank} exceeds the number of variables {}.",
                        names.len()
                    ),
                ));
            }
            let fitted = vecm_fit(&data, &names, rank, k_ar_diff, deterministic)?;
            let lead_cells = split_cells(&group.split);
            for (i, row) in fitted.alpha.iter().enumerate() {
                for (j, v) in row.iter().enumerate() {
                    let mut cells = lead_cells.clone();
                    cells.push(Cell::name(&names[i]));
                    cells.push(Cell::Number((j + 1) as f64));
                    cells.push(Cell::Number(*v));
                    alpha_table.row(cells);
                }
            }
            for (i, row) in fitted.beta.iter().enumerate() {
                for (j, v) in row.iter().enumerate() {
                    let mut cells = lead_cells.clone();
                    cells.push(Cell::name(&fitted.beta_rows[i]));
                    cells.push(Cell::Number((j + 1) as f64));
                    cells.push(Cell::Number(*v));
                    beta_table.row(cells);
                }
            }
            for (i, eq) in fitted.gamma.iter().enumerate() {
                for (j, v) in eq.iter().enumerate() {
                    let mut cells = lead_cells.clone();
                    cells.push(Cell::name(&names[i]));
                    cells.push(Cell::name(&fitted.gamma_terms[j]));
                    cells.push(Cell::Number(*v));
                    gamma_table.row(cells);
                }
            }
            let mut cells = lead_cells;
            cells.push(Cell::Number(rank as f64));
            cells.push(Cell::Number(k_ar_diff as f64));
            cells.push(Cell::Number(fitted.nobs as f64));
            cells.push(Cell::Number(fitted.loglik));
            fit_table.row(cells);
        }
        result.push(alpha_table.build());
        result.push(beta_table.build());
        result.push(gamma_table.build());
        result.push(fit_table.build());
        Ok(result)
    }
}

// ---------------------------------------------------------------- ARDL

struct UecmFit {
    terms: Vec<String>,
    fit: super::Fit,
    f_stat: f64,
    nobs: usize,
    df_resid: usize,
    n_tested: usize,
}

/// Deterministic columns of the UECM per case; returns
/// (names, collector, index of tested deterministic columns).
fn uecm_case_det(
    case: usize,
    rows: usize,
    start: usize,
) -> (Vec<&'static str>, Vec<Vec<f64>>, Vec<usize>) {
    match case {
        1 => (vec![], vec![], vec![]),
        2 | 3 => {
            let tested = if case == 2 { vec![0] } else { vec![] };
            (vec!["const"], vec![vec![1.0; rows]], tested)
        }
        _ => {
            let tested = if case == 4 { vec![1] } else { vec![] };
            (
                vec!["const", "trend"],
                vec![
                    vec![1.0; rows],
                    (0..rows).map(|i| (start + i + 1) as f64).collect(),
                ],
                tested,
            )
        }
    }
}

fn uecm_design(
    y: &[f64],
    xs: &[Vec<f64>],
    x_names: &[String],
    p: usize,
    qs: &[usize],
    case: usize,
    start: usize,
) -> (Vec<String>, Matrix, Vec<f64>, Vec<usize>) {
    let rows = y.len() - start;
    let (det_names, det_cols, mut tested) = uecm_case_det(case, rows, start);
    let mut columns = det_cols;
    let mut terms: Vec<String> = det_names.iter().map(|s| s.to_string()).collect();
    columns.push((0..rows).map(|i| y[start + i - 1]).collect());
    terms.push("level_response".to_string());
    tested.push(det_names.len());
    for (v, name) in x_names.iter().enumerate() {
        columns.push((0..rows).map(|i| xs[v][start + i - 1]).collect());
        terms.push(format!("level_{name}"));
        tested.push(columns.len() - 1);
    }
    for lag in 1..p {
        columns.push(
            (0..rows)
                .map(|i| {
                    let t = start + i;
                    y[t - lag] - y[t - lag - 1]
                })
                .collect(),
        );
        terms.push(format!("diff_response_lag{lag}"));
    }
    for (v, name) in x_names.iter().enumerate() {
        // qs[v] is the highest differenced lag: terms lag 0..=qs[v].
        for lag in 0..=qs[v] {
            columns.push(
                (0..rows)
                    .map(|i| {
                        let t = start + i;
                        xs[v][t - lag] - xs[v][t - lag - 1]
                    })
                    .collect(),
            );
            terms.push(format!("diff_{name}_lag{lag}"));
        }
    }
    let response: Vec<f64> = (0..rows).map(|i| y[start + i] - y[start + i - 1]).collect();
    (terms, design(&columns, rows), response, tested)
}

fn uecm_fit(
    y: &[f64],
    xs: &[Vec<f64>],
    x_names: &[String],
    p: usize,
    qs: &[usize],
    case: usize,
    start: usize,
) -> Result<UecmFit, EngineError> {
    let rows = y.len() - start;
    let (terms, x, response, tested) = uecm_design(y, xs, x_names, p, qs, case, start);
    if rows <= x.columns() {
        return Err(err_short(
            "Deretnya terlalu pendek untuk UECM yang diminta.",
            "The series are too short for the requested UECM.",
        ));
    }
    let fit = ols(&x, &response)?;
    let n_tested = tested.len();
    let f_stat = if tested.iter().any(|j| fit.dropped.contains(j)) {
        f64::NAN
    } else {
        let keep: Vec<usize> = (0..x.columns()).filter(|j| !tested.contains(j)).collect();
        let restricted_columns: Vec<Vec<f64>> = keep
            .iter()
            .map(|&j| (0..rows).map(|i| x[(i, j)]).collect())
            .collect();
        let xr = design(&restricted_columns, rows);
        match ols(&xr, &response) {
            Ok(restricted) => {
                let df_resid = rows - fit.rank;
                if df_resid == 0 || fit.rss <= 0.0 {
                    f64::NAN
                } else {
                    let num = (restricted.rss - fit.rss).max(0.0) / n_tested as f64;
                    num / (fit.rss / df_resid as f64)
                }
            }
            Err(_) => f64::NAN,
        }
    };
    let rank = fit.rank;
    Ok(UecmFit {
        terms,
        fit,
        f_stat,
        nobs: rows,
        df_resid: rows.saturating_sub(rank),
        n_tested,
    })
}

fn uecm_aic(fit: &UecmFit) -> f64 {
    let t = fit.nobs as f64;
    t * libm::log(fit.fit.rss / t) + 2.0 * fit.fit.rank as f64
}

struct ArdlMethod;

impl Method for ArdlMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "econ.ts.ardl_bounds",
            "Uji bounds ARDL untuk kointegrasi",
            "ARDL bounds test for cointegration",
        )
        .with_description(
            "Uji bounds Pesaran-Shin-Smith pada regresi koreksi kesalahan \
             tanpa restriksi: statistik F atas koefisien level dibandingkan \
             dengan batas bawah I(0) dan batas atas I(1).",
            "The Pesaran-Shin-Smith bounds test on the unrestricted error-\
             correction regression: the F statistic on the level terms \
             against the I(0) lower and I(1) upper bounds.",
        )
        .with_profiles(&PROFILES)
        .with_slot(
            crate::frame::numeric_slot(RESPONSE, "Variabel terikat", "Response")
                .with_count(1, Some(1)),
        )
        .with_slot(crate::frame::numeric_slot(
            VARIABLES,
            "Regresor",
            "Regressors",
        ))
        .with_option(
            OptionSpec::integer("case", "Kasus", "Case", 3).with_range(Some(1.0), Some(5.0)),
        )
        .with_option(
            OptionSpec::integer("y_lags", "Lag y", "y lags", 0).with_range(Some(0.0), None),
        )
        .with_option(OptionSpec::text("x_lags", "Lag x", "x lags", "").advanced())
        .with_verification(
            VerificationLevel::Published,
            &["Stata bounds tests via the statsmodels BSD test suite on \
                 the dane data (UECM y lags 3, x orders 1/3/2 levels-\
                 inclusive): F case 1 = 0.7109023, case 2 = 5.116768, \
                 case 3 = 6.205875, case 4 = 5.430622, case 5 = 6.785325; \
                 case 3 critical values at 90/95/99/99.9%: 2.456553/3.516144, \
                 2.877209/4.010500, 3.779853/5.050468, \
                 4.985268/6.402243; see docs/literature/econ-ts.md"],
        )
        .with_reference(pesaran_2001())
        .with_reference(kripfganz_schneider_2020())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        let mut report = validate_unweighted(cx);
        report.merge(check_numeric(cx, request.role(RESPONSE), RESPONSE));
        report.merge(check_numeric(cx, request.role(VARIABLES), VARIABLES));
        report
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let descriptor = self.descriptor();
        let mut result = crate::frame::result_of(descriptor);
        let case = opt_usize(request, "case", 3).clamp(1, 5);
        let y_lags_req = opt_usize(request, "y_lags", 0);
        let x_lags_text = request
            .option_str("x_lags")
            .unwrap_or("")
            .trim()
            .to_string();
        let lead = split_columns(&cx.data);
        let mut test = table("test", w("Uji bounds", "Bounds test"), &lead)
            .column(Column::num(
                "f_statistic",
                w("Statistik F", "F statistic"),
                6,
            ))
            .column(Column::num(
                "p_lower",
                w("Nilai-p bawah", "Lower p-value"),
                6,
            ))
            .column(Column::num(
                "p_upper",
                w("Nilai-p atas", "Upper p-value"),
                6,
            ))
            .column(Column::int("nobs", w("Pengamatan", "Observations")))
            .column(Column::int("df_model", w("Restriksi", "Restrictions")))
            .column(Column::int("df_resid", w("df sisa", "Residual df")))
            .column(Column::int("y_lags", w("Lag y", "y lags")))
            .column(Column::text("x_lags", w("Lag x", "x lags")))
            .column(Column::text("conclusion", w("Kesimpulan", "Conclusion")));
        let mut bounds = table(
            "bounds",
            w("Nilai kritis bounds", "Bounds critical values"),
            &lead,
        )
        .column(Column::num("level", w("Taraf", "Level"), 1))
        .column(Column::num("lower", w("Batas bawah", "Lower bound"), 6))
        .column(Column::num("upper", w("Batas atas", "Upper bound"), 6));
        let mut coefs = coef_table("coefficients", &lead);
        let y_names = request.role(RESPONSE).to_vec();
        let x_names = request.role(VARIABLES).to_vec();
        let mut all = y_names.clone();
        all.extend_from_slice(&x_names);
        let mut warned = false;
        let client_groups = groups(cx, &mut result);
        for (index, group) in client_groups.iter().enumerate() {
            cx.progress((50 * index / client_groups.len().max(1)) as u8, "groups");
            cx.check_cancelled()?;
            let columns = series(group, &all)?;
            let y = &columns[0];
            let xs: Vec<Vec<f64>> = columns[1..].to_vec();
            let nv = xs.len();
            // Parse/check the x lag orders.
            let fixed_qs: Option<Vec<usize>> = if x_lags_text.is_empty() {
                None
            } else {
                let parsed: Vec<Result<usize, ()>> = x_lags_text
                    .split(',')
                    .map(|tok| tok.trim().parse::<usize>().map_err(|_| ()))
                    .collect();
                if parsed.iter().any(Result::is_err) {
                    return Err(EngineError::new(
                        ErrorCode::InvalidRequest,
                        format!("Lag x \"{x_lags_text}\" tidak dapat dibaca."),
                        format!("The x lags \"{x_lags_text}\" cannot be read."),
                    ));
                }
                let values: Vec<usize> = parsed.into_iter().map(Result::unwrap).collect();
                if values.len() == 1 {
                    Some(vec![values[0]; nv])
                } else if values.len() == nv {
                    Some(values)
                } else {
                    return Err(EngineError::new(
                        ErrorCode::InvalidRequest,
                        format!(
                            "Lag x membutuhkan satu nilai atau {nv} nilai (satu per regresor)."
                        ),
                        format!("The x lags need one value or {nv} values (one per regressor)."),
                    ));
                }
            };
            let p_options: Vec<usize> = if y_lags_req > 0 {
                vec![y_lags_req]
            } else {
                (1..=4).collect()
            };
            let q_options: Vec<Vec<usize>> = match &fixed_qs {
                Some(qs) => vec![qs.clone()],
                None => (0..=4).map(|q| vec![q; nv]).collect(),
            };
            // Common selection hold-back: the smallest start that fits
            // every candidate in the grid (p response lags back, or a
            // differenced regressor lag qs[v] back plus its own base).
            let need_of =
                |p: usize, qs: &[usize]| p.max(qs.iter().copied().max().map_or(0, |m| m + 1));
            let holdback = p_options
                .iter()
                .flat_map(|&p| q_options.iter().map(move |qs| need_of(p, qs)))
                .max()
                .unwrap_or(1);
            let mut best: Option<(usize, Vec<usize>, f64)> = None;
            if y.len() > holdback + 4 {
                for &p in &p_options {
                    for qs in &q_options {
                        if let Ok(candidate) = uecm_fit(y, &xs, &x_names, p, qs, case, holdback) {
                            let value = uecm_aic(&candidate);
                            let better = match &best {
                                Some((_, _, v)) => value < *v,
                                None => true,
                            };
                            if better {
                                best = Some((p, qs.clone(), value));
                            }
                        }
                    }
                }
            }
            let (p, qs) = match &best {
                Some((p, qs, _)) => (*p, qs.clone()),
                None => {
                    if y_lags_req == 0 && fixed_qs.is_none() && y.len() <= holdback + 4 {
                        return Err(err_short(
                            "Deretnya terlalu pendek untuk seleksi ARDL otomatis.",
                            "The series are too short for automatic ARDL selection.",
                        ));
                    }
                    (
                        if y_lags_req > 0 { y_lags_req } else { 1 },
                        fixed_qs.clone().unwrap_or_else(|| vec![0; nv]),
                    )
                }
            };
            let start = need_of(p, &qs);
            let fitted = uecm_fit(y, &xs, &x_names, p, &qs, case, start)?;
            let crit = super::tables::bounds_critical(case, nv);
            if crit.is_none() && !warned {
                warned = true;
                result.warn(
                    "W_CRIT_UNDEFINED",
                    "Nilai kritis bounds tidak tersedia untuk jumlah regresor ini.",
                    "Bounds critical values are not available for this many regressors.",
                );
            }
            let lead_cells = split_cells(&group.split);
            let p_lower = super::tables::bounds_pvalue(case, nv, fitted.f_stat, false);
            let p_upper = super::tables::bounds_pvalue(case, nv, fitted.f_stat, true);
            let conclusion: Cell = match crit {
                Some(c) => {
                    let (lower95, upper95) = c[1];
                    if fitted.f_stat > upper95 {
                        Cell::Words(w("Kointegrasi", "Cointegration"))
                    } else if fitted.f_stat < lower95 {
                        Cell::Words(w("Tidak ada kointegrasi", "No cointegration"))
                    } else {
                        Cell::Words(w("Tidak meyakinkan", "Inconclusive"))
                    }
                }
                None => Cell::Undefined(reason_crit_undefined()),
            };
            let num_or = |value: Option<f64>| -> Cell {
                match value {
                    Some(v) => Cell::Number(v),
                    None => Cell::Undefined(reason_crit_undefined()),
                }
            };
            let mut row = lead_cells.clone();
            row.push(Cell::Number(fitted.f_stat));
            row.push(num_or(p_lower));
            row.push(num_or(p_upper));
            row.push(Cell::Number(fitted.nobs as f64));
            row.push(Cell::Number(fitted.n_tested as f64));
            row.push(Cell::Number(fitted.df_resid as f64));
            row.push(Cell::Number(p as f64));
            row.push(Cell::name(
                &qs.iter()
                    .map(|q| q.to_string())
                    .collect::<Vec<_>>()
                    .join(","),
            ));
            row.push(conclusion);
            test.row(row);
            if let Some(c) = crit {
                for (i, level) in [90.0, 95.0, 99.0, 99.9].iter().enumerate() {
                    let mut brow = lead_cells.clone();
                    brow.push(Cell::Number(*level));
                    brow.push(Cell::Number(c[i].0));
                    brow.push(Cell::Number(c[i].1));
                    bounds.row(brow);
                }
            }
            let se = fitted.fit.se();
            for (j, term) in fitted.terms.iter().enumerate() {
                push_coef_row(&mut coefs, &lead_cells, term, fitted.fit.beta[j], se[j]);
            }
        }
        result.push(test.build());
        result.push(bounds.build());
        result.push(coefs.build());
        Ok(result)
    }
}
