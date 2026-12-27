//! Granger causality tests. Specification: `docs/literature/econ-ts.md`.

use stat_contract::{
    EngineError, ErrorCode, MethodDescriptor, MethodRequest, MethodResult, OptionSpec, Profile,
    ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_math::distribution::{ChiSquared, Continuous, FisherF};
use stat_report::{Cell, Column};

use crate::descriptives::table;
use crate::frame::{check_numeric, groups, split_cells, split_columns, w};
use crate::reg::reference;

use super::tables::Det;
use super::{
    RESPONSE, VARIABLES, design, det_columns, err_short, ols, opt_usize, series,
    validate_unweighted,
};

const PROFILES: [Profile; 3] = [Profile::Neutral, Profile::Spss, Profile::Stata];

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(GrangerMethod);
}

fn granger_1969() -> stat_contract::Reference {
    reference(
        "granger_1969",
        "Granger, C. W. J. (1969). Investigating causal relations by \
         econometric models and cross-spectral methods. \
         Econometrica, 37, 424-438.",
        "10.2307/1912791",
        "Uji kausalitas Granger antar deret.",
        "The Granger causality test between series.",
    )
}

fn det_from(request: &MethodRequest) -> Det {
    match request.option_str("trend") {
        Some("n") => Det::N,
        Some("ct") => Det::Ct,
        Some("ctt") => Det::Ctt,
        _ => Det::C,
    }
}

/// Rows of one lag order of the Granger tables.
struct GrangerRow {
    f: f64,
    p_f: f64,
    chi2: f64,
    p_chi2: f64,
    lr: f64,
    p_lr: f64,
    df_resid: f64,
    nobs: usize,
}

fn lag_block(
    y: &[f64],
    causes: &[Vec<f64>],
    det: Det,
    m: usize,
) -> Result<GrangerRow, EngineError> {
    let n = y.len();
    let k = causes.len();
    let na = n - m;
    let times: Vec<f64> = (m + 1..=n).map(|t| t as f64).collect();
    let (_, det_cols) = det_columns(det, &times);
    let npar_u = det_cols.len() + m * (1 + k);
    let df_resid = na.saturating_sub(npar_u);
    if df_resid == 0 {
        return Err(err_short(
            "Deretnya terlalu pendek untuk jeda itu.",
            "The series are too short for that lag.",
        ));
    }
    let mut restricted: Vec<Vec<f64>> = det_cols.clone();
    for i in 0..m {
        restricted.push((0..na).map(|t| y[m - 1 - i + t]).collect());
    }
    let mut unrestricted = restricted.clone();
    for cause in causes {
        for i in 0..m {
            unrestricted.push((0..na).map(|t| cause[m - 1 - i + t]).collect());
        }
    }
    let target: Vec<f64> = (m..n).map(|t| y[t]).collect();
    let fit_r = ols(&design(&restricted, na), &target)?;
    let fit_u = ols(&design(&unrestricted, na), &target)?;
    if fit_u.rss <= 0.0 {
        return Err(EngineError::new(
            ErrorCode::InvalidRequest,
            "Model tanpa batas cocok sempurna; uji Granger tidak terdefinisi.",
            "The unrestricted model fits perfectly; the Granger test is undefined.",
        ));
    }
    let df_num = (m * k) as f64;
    let df_resid_f = df_resid as f64;
    let f_stat = ((fit_r.rss - fit_u.rss) / fit_u.rss / df_num) * df_resid_f;
    let chi2 = na as f64 * (fit_r.rss - fit_u.rss) / fit_u.rss;
    let llf_r = -0.5 * na as f64 * libm::log((2.0 * std::f64::consts::PI * fit_r.rss) / na as f64);
    let llf_u = -0.5 * na as f64 * libm::log((2.0 * std::f64::consts::PI * fit_u.rss) / na as f64);
    let lr = -2.0 * (llf_r - llf_u);
    Ok(GrangerRow {
        f: f_stat,
        p_f: FisherF::new(df_num, df_resid_f).map_or(f64::NAN, |law| law.sf(f_stat)),
        chi2,
        p_chi2: ChiSquared::new(df_num).map_or(f64::NAN, |law| law.sf(chi2)),
        lr,
        p_lr: ChiSquared::new(df_num).map_or(f64::NAN, |law| law.sf(lr)),
        df_resid: df_resid_f,
        nobs: na,
    })
}

struct GrangerMethod;

impl Method for GrangerMethod {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "econ.ts.granger",
            "Uji kausalitas Granger",
            "Granger causality test",
        )
        .with_description(
            "Menguji untuk tiap jeda 1..max_lag apakah lag variabel \
             penyebab membantu memprediksi variabel terikat melampaui \
             lagnya sendiri; statistik F, chi-kuadrat dan LR.",
            "Tests for each lag 1..max_lag whether the lags of the \
             cause variables help predict the response beyond its own \
             lags; F, chi-squared and LR statistics.",
        )
        .with_profiles(&PROFILES)
        .with_slot(
            crate::frame::numeric_slot(RESPONSE, "Variabel terikat", "Response")
                .with_count(1, Some(1)),
        )
        .with_slot(crate::frame::numeric_slot(VARIABLES, "Penyebab", "Causes"))
        .with_option(
            OptionSpec::integer("max_lag", "Jeda maksimum", "Maximum lag", 4)
                .with_range(Some(1.0), Some(20.0)),
        )
        .with_option(OptionSpec::choice(
            "trend",
            "Deterministik",
            "Deterministics",
            &["n", "c", "ct", "ctt"],
            "c",
        ))
        .with_verification(
            VerificationLevel::Published,
            &["statsmodels grangercausalitytests on diff-log realgdp \
               <- diff-log realcons (n=202): lag 1 F 28.9969709 p 2e-7, \
               chi2 29.4363189, LR 27.4705981, df_resid 198; lag 2 F \
               19.0353176; lag 3 F 13.5290023; lag 4 F 11.0070212; \
               see docs/literature/econ-ts.md"],
        )
        .with_reference(granger_1969())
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
        let max_lag = opt_usize(request, "max_lag", 4);
        let det = det_from(request);
        let lead = split_columns(&cx.data);
        let mut tests = table("test", w("Uji Granger", "Granger tests"), &lead)
            .column(Column::int("lags", w("Jeda", "Lag")))
            .column(Column::num("f_statistic", w("F", "F"), 6))
            .column(Column::num("f_p_value", w("p (F)", "p (F)"), 6))
            .column(Column::num("chi2_statistic", w("Chi2", "Chi2"), 6))
            .column(Column::num("chi2_p_value", w("p (Chi2)", "p (Chi2)"), 6))
            .column(Column::num("lr_statistic", w("LR", "LR"), 6))
            .column(Column::num("lr_p_value", w("p (LR)", "p (LR)"), 6))
            .column(Column::int("nobs", w("Pengamatan", "Observations")))
            .column(Column::num("df_resid", w("df residu", "df resid"), 2));
        let response_names = request.role(RESPONSE).to_vec();
        let cause_names = request.role(VARIABLES).to_vec();
        if response_names.is_empty() || cause_names.is_empty() {
            return Err(EngineError::new(
                ErrorCode::InvalidRequest,
                "Uji Granger membutuhkan satu variabel terikat dan setidaknya satu penyebab.",
                "The Granger test needs one response variable and at least one cause variable.",
            ));
        }
        let mut all_names = response_names.clone();
        all_names.extend(cause_names.iter().cloned());
        let client_groups = groups(cx, &mut result);
        for (index, group) in client_groups.iter().enumerate() {
            cx.progress((50 * index / client_groups.len().max(1)) as u8, "groups");
            cx.check_cancelled()?;
            let data = series(group, &all_names)?;
            let y = data[0].clone();
            let causes: Vec<Vec<f64>> = data[1..].to_vec();
            if y.len() < 3 {
                return Err(err_short(
                    "Deretnya terlalu pendek untuk uji Granger.",
                    "The series are too short for the Granger test.",
                ));
            }
            let lead_cells = split_cells(&group.split);
            for m in 1..=max_lag {
                let row = lag_block(&y, &causes, det, m)?;
                let mut cells = lead_cells.clone();
                cells.push(Cell::Number(m as f64));
                cells.push(Cell::Number(row.f));
                cells.push(Cell::Number(row.p_f));
                cells.push(Cell::Number(row.chi2));
                cells.push(Cell::Number(row.p_chi2));
                cells.push(Cell::Number(row.lr));
                cells.push(Cell::Number(row.p_lr));
                cells.push(Cell::Number(row.nobs as f64));
                cells.push(Cell::Number(row.df_resid));
                tests.row(cells);
            }
        }
        result.push(tests.build());
        Ok(result)
    }
}
