//! `causal.did`: difference-in-differences with staggered
//! adoption — classic TWFE, event study, parallel-trends pre-test,
//! Callaway–Sant'Anna group-time effects, Sun–Abraham interaction
//! weighting, Borusyak–Jaravel–Spiess imputation, local-projection
//! DiD, and HonestDiD sensitivity.
//! Specification: `docs/literature/causal-did.md`.

pub(crate) mod group_time;
pub(crate) mod imputation_lp;

use std::collections::HashMap;

use stat_contract::{
    EngineError, ErrorCode, Issue, MethodDescriptor, MethodRequest, MethodResult, OptionSpec,
    Profile, ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_linalg::Matrix;
use stat_math::distribution::{Continuous, FisherF, StudentT};
use stat_report::{Cell, Column, TableBuilder, Words};

use crate::descriptives::table;
use crate::econ_micro::invert_spd;
use crate::econ_panel::{demean_columns, reason_absorbed, reason_no_df};
use crate::frame::{check_numeric, groups, numeric_slot, result_of, split_cells, split_columns, w};
use crate::reg::coefficients::{cross_weighted, ols};

pub(crate) const RESPONSE: &str = "response";
pub(crate) const UNIT: &str = "unit";
pub(crate) const TIME: &str = "time";
pub(crate) const FIRST_TREAT: &str = "first_treat";
pub(crate) const COVARIATES: &str = "covariates";

const PROFILES: [Profile; 3] = [Profile::Neutral, Profile::Spss, Profile::Stata];

pub(crate) fn err_invalid(id: &str, en: &str) -> EngineError {
    EngineError::new(ErrorCode::InvalidRequest, id.to_string(), en.to_string())
}

pub(crate) fn err_no_cells(id: &str, en: &str) -> EngineError {
    EngineError::new(
        ErrorCode::InvalidRequest,
        id.to_string(),
        en.to_string(),
    )
}

/// The complete-case DiD panel with dense unit/time indices.
pub(crate) struct DidFrame {
    pub y: Vec<f64>,
    pub cov_cols: Vec<Vec<f64>>,
    pub n: usize,
    pub units: Vec<f64>,
    pub times: Vec<f64>,
    pub unit_idx: Vec<usize>,
    pub time_idx: Vec<usize>,
    pub cohort_of_unit: Vec<f64>,
    pub treated: Vec<bool>,
    row_of: HashMap<(usize, usize), usize>,
}

impl DidFrame {
    pub fn n_units(&self) -> usize {
        self.units.len()
    }

    pub fn n_times(&self) -> usize {
        self.times.len()
    }

    /// Outcome of a unit at a time value, when observed.
    pub fn y_at(&self, unit_pos: usize, time_value: f64) -> Option<f64> {
        let time_pos = self.times.iter().position(|&t| t == time_value)?;
        self.row_of
            .get(&(unit_pos, time_pos))
            .map(|&r| self.y[r])
    }

    /// Sorted positive cohorts present among the units.
    pub fn cohorts(&self) -> Vec<f64> {
        let mut cohorts: Vec<f64> = self
            .cohort_of_unit
            .iter()
            .copied()
            .filter(|&g| g > 0.0)
            .collect();
        cohorts.sort_by(|a, b| a.partial_cmp(b).unwrap_or(core::cmp::Ordering::Equal));
        cohorts.dedup();
        cohorts
    }

    /// Unit positions of a cohort (0.0 = never treated).
    pub fn units_of(&self, cohort: f64) -> Vec<usize> {
        self.cohort_of_unit
            .iter()
            .enumerate()
            .filter(|&(_, g)| *g == cohort)
            .map(|(i, _)| i)
            .collect()
    }

    pub fn has_never(&self) -> bool {
        self.cohort_of_unit.iter().any(|&g| g == 0.0)
    }
}

fn sorted_unique(values: &[f64]) -> Vec<f64> {
    let mut unique = values.to_vec();
    unique.sort_by(|a, b| a.partial_cmp(b).unwrap_or(core::cmp::Ordering::Equal));
    unique.dedup();
    unique
}

fn check_whole(values: &[f64], id: &str, en: &str) -> Result<(), EngineError> {
    if values.iter().any(|v| v.fract() != 0.0) {
        return Err(err_invalid(id, en));
    }
    Ok(())
}

/// Reads the DiD frame from a split group; complete cases over all
/// role columns jointly. Whole-number unit/time/cohort required.
pub(crate) fn did_frame(
    group: &crate::frame::Group<'_>,
    request: &MethodRequest,
    with_covariates: bool,
) -> Result<DidFrame, EngineError> {
    let response = request
        .role(RESPONSE)
        .first()
        .ok_or_else(|| err_invalid("Slot response kosong.", "The response slot is empty."))?;
    let mut names = vec![
        response.clone(),
        request.role(UNIT).first().cloned().unwrap_or_default(),
        request.role(TIME).first().cloned().unwrap_or_default(),
        request
            .role(FIRST_TREAT)
            .first()
            .cloned()
            .unwrap_or_default(),
    ];
    if with_covariates {
        names.extend(request.role(COVARIATES).iter().cloned());
    }
    let raw = crate::econ_ts::series(group, &names)?;
    let (y, unit_vals, time_vals, first_vals) = (&raw[0], &raw[1], &raw[2], &raw[3]);
    check_whole(
        unit_vals,
        "Variabel unit harus bilangan bulat.",
        "The unit variable must contain whole numbers.",
    )?;
    check_whole(
        time_vals,
        "Variabel waktu harus bilangan bulat.",
        "The time variable must contain whole numbers.",
    )?;
    check_whole(
        first_vals,
        "Variabel first_treat harus bilangan bulat.",
        "The first_treat variable must contain whole numbers.",
    )?;
    if first_vals.iter().any(|&v| v < 0.0) {
        return Err(err_invalid(
            "first_treat tidak boleh negatif.",
            "first_treat must not be negative.",
        ));
    }
    let units = sorted_unique(unit_vals);
    let times = sorted_unique(time_vals);
    let n = y.len();
    let unit_idx: Vec<usize> = unit_vals
        .iter()
        .map(|v| units.iter().position(|&u| u == *v).unwrap_or(0))
        .collect();
    let time_idx: Vec<usize> = time_vals
        .iter()
        .map(|v| times.iter().position(|&t| t == *v).unwrap_or(0))
        .collect();
    let mut cohort_of_unit = vec![0.0; units.len()];
    let mut seen = vec![false; units.len()];
    for r in 0..n {
        let u = unit_idx[r];
        if !seen[u] {
            seen[u] = true;
            cohort_of_unit[u] = first_vals[r];
        }
    }
    let treated: Vec<bool> = (0..n)
        .map(|r| first_vals[r] > 0.0 && time_vals[r] >= first_vals[r])
        .collect();
    let mut row_of: HashMap<(usize, usize), usize> = HashMap::new();
    for r in 0..n {
        row_of.entry((unit_idx[r], time_idx[r])).or_insert(r);
    }
    let cov_cols: Vec<Vec<f64>> = if with_covariates {
        raw[4..].to_vec()
    } else {
        Vec::new()
    };
    Ok(DidFrame {
        y: y.clone(),
        cov_cols,
        n,
        units,
        times,
        unit_idx,
        time_idx,
        cohort_of_unit,
        treated,
        row_of,
    })
}

/// Validation shared by the DiD methods.
pub(crate) fn validate_did(
    cx: &ValidateCx<'_>,
    request: &MethodRequest,
    with_covariates: bool,
) -> ValidationReport {
    let mut report = crate::econ_ts::validate_unweighted(cx);
    for key in [RESPONSE, UNIT, TIME, FIRST_TREAT] {
        report.merge(check_numeric(cx, request.role(key), key));
    }
    if with_covariates {
        report.merge(check_numeric(cx, request.role(COVARIATES), COVARIATES));
    }
    for (key, code, id_msg, en_msg) in [
        (
            UNIT,
            "unit_not_integer",
            "Variabel unit harus bilangan bulat yang menamai unit panel.",
            "The unit variable must contain whole numbers naming the panel units.",
        ),
        (
            TIME,
            "time_not_integer",
            "Variabel waktu harus bilangan bulat yang menamai periode.",
            "The time variable must contain whole numbers naming the periods.",
        ),
        (
            FIRST_TREAT,
            "first_treat_not_integer",
            "Variabel first_treat harus bilangan bulat (0 = tak pernah dirawat).",
            "The first_treat variable must contain whole numbers (0 = never treated).",
        ),
    ] {
        if let Some(name) = request.role(key).first()
            && let Some(col) = cx.data.column(name)
            && let Some(vals) = col.numeric()
            && vals.iter().any(|v| v.is_finite() && v.fract() != 0.0)
        {
            report.push(
                Issue::warning(code, id_msg, en_msg).with_slot(key),
            );
        }
    }
    report
}

/// Descriptor helper: response/unit/time/first_treat slots, plus
/// covariates when `with_covariates`.
pub(crate) fn base_descriptor(mid: &str, title_id: &str, title_en: &str, with_covariates: bool) -> MethodDescriptor {
    let mut d = MethodDescriptor::new(mid, title_id, title_en)
        .with_profiles(&PROFILES)
        .with_slot(numeric_slot(RESPONSE, "Respons", "Response").with_count(1, Some(1)))
        .with_slot(numeric_slot(UNIT, "Unit", "Unit").with_count(1, Some(1)))
        .with_slot(numeric_slot(TIME, "Waktu", "Time").with_count(1, Some(1)))
        .with_slot(
            numeric_slot(FIRST_TREAT, "Pertama dirawat", "First treated").with_count(1, Some(1)),
        );
    if with_covariates {
        d = d.with_slot(
            numeric_slot(COVARIATES, "Kovariat", "Covariates").with_count(0, Some(16)),
        );
    }
    d
}

/// A two-way-FE (within) regression result on residualized columns.
pub(crate) struct FeFit {
    pub beta: Vec<Option<f64>>,
    /// Covariance over the input columns; NaN entries where a column
    /// was dropped or no residual df remain.
    pub cov: Matrix,
    pub df_resid: usize,
    pub rss: f64,
}

impl FeFit {
    pub fn se_of(&self, j: usize) -> Option<f64> {
        let v = self.cov[(j, j)];
        if v > 0.0 && v.is_finite() {
            Some(v.sqrt())
        } else {
            None
        }
    }
}

/// OLS of `y` on `x_cols` after demeaning every column by unit and
/// time effects (Frisch–Waugh–Lovell). Returns `None` when no
/// column is estimable.
pub(crate) fn fe_ols(frame: &DidFrame, x_cols: &[Vec<f64>]) -> Option<FeFit> {
    let k = x_cols.len();
    if k == 0 || frame.n == 0 {
        return None;
    }
    let mut cols: Vec<Vec<f64>> = Vec::with_capacity(k + 1);
    cols.push(frame.y.clone());
    cols.extend(x_cols.iter().cloned());
    let keys = vec![frame.unit_idx.clone(), frame.time_idx.clone()];
    let (dem, _, _) = demean_columns(&cols, &keys, 1000);
    let n = frame.n;
    let x = Matrix::from_fn(n, k, |i, j| dem[1 + j][i]);
    let fit = ols(&x, &dem[0])?;
    let rss: f64 = fit.residuals.iter().map(|r| r * r).sum();
    let kept: Vec<usize> = (0..k).filter(|&j| fit.beta[j].is_some()).collect();
    if kept.is_empty() {
        return None;
    }
    let df_signed = n as i64 - frame.n_units() as i64 - frame.n_times() as i64 + 1
        - kept.len() as i64;
    let df_resid = usize::try_from(df_signed.max(0)).unwrap_or(0);
    let mut cov = Matrix::from_fn(k, k, |_, _| f64::NAN);
    if df_resid > 0 {
        let ones = vec![1.0; n];
        let x_sub = Matrix::from_fn(n, kept.len(), |i, j| x[(i, kept[j])]);
        let xtx = cross_weighted(&x_sub, &ones);
        if let Some(inv) = invert_spd(&xtx) {
            let s2 = rss / df_resid as f64;
            for (a, &ca) in kept.iter().enumerate() {
                for (b, &cb) in kept.iter().enumerate() {
                    cov[(ca, cb)] = s2 * inv[(a, b)];
                }
            }
        }
    }
    Some(FeFit {
        beta: fit.beta,
        cov,
        df_resid,
        rss,
    })
}

pub(crate) fn t_p(
    estimate: Option<f64>,
    se: Option<f64>,
    df: usize,
) -> (Option<f64>, Option<f64>) {
    match (estimate, se) {
        (Some(b), Some(s)) if s > 0.0 && df > 0 => {
            let t = b / s;
            let p = StudentT::new(df as f64).map_or(f64::NAN, |law| law.two_sided(t));
            (Some(t), Some(p))
        }
        (Some(b), Some(s)) if s > 0.0 => (Some(b / s), None),
        _ => (None, None),
    }
}

pub(crate) fn z_p(estimate: Option<f64>, se: Option<f64>) -> (Option<f64>, Option<f64>) {
    match (estimate, se) {
        (Some(b), Some(s)) if s > 0.0 => {
            let z = b / s;
            let p = 2.0 * stat_math::special::normal_sf(z.abs());
            (Some(z), Some(p))
        }
        _ => (None, None),
    }
}

fn coef_table(lead: &[Column]) -> TableBuilder {
    table("coefficients", w("Koefisien", "Coefficients"), lead)
        .column(Column::text("term", w("Istilah", "Term")))
        .column(Column::num("estimate", w("Taksiran", "Estimate"), 10))
        .column(Column::num("se", w("Galat baku", "Std. error"), 10))
        .column(Column::num("t", w("t", "t"), 10))
        .column(Column::p("p", w("nilai-p", "p-value")))
}

pub(crate) fn push_coef_row(
    builder: &mut TableBuilder,
    split: &[Words],
    term: &str,
    estimate: Option<f64>,
    se: Option<f64>,
    df_resid: usize,
) {
    let (t, p) = t_p(estimate, se, df_resid);
    let reason = if estimate.is_none() {
        reason_absorbed()
    } else {
        reason_no_df()
    };
    let mut row = split_cells(split);
    row.push(Cell::Words(Words::same(term)));
    row.push(match estimate {
        Some(v) => Cell::Number(v),
        None => Cell::Undefined(reason_absorbed()),
    });
    row.push(match se {
        Some(v) => Cell::Number(v),
        None => Cell::Undefined(reason.clone()),
    });
    row.push(match t {
        Some(v) => Cell::Number(v),
        None => Cell::Undefined(reason.clone()),
    });
    row.push(match p {
        Some(v) => Cell::Number(v),
        None => Cell::Undefined(reason),
    });
    builder.row(row);
}

pub(crate) fn summary_table(lead: &[Column]) -> TableBuilder {
    table("summary", w("Ringkasan", "Summary"), lead)
        .column(Column::text("statistic", w("Statistik", "Statistic")))
        .column(Column::num("value", w("Nilai", "Value"), 10))
}

pub(crate) fn push_summary_row(
    builder: &mut TableBuilder,
    split: &[Words],
    key: &str,
    value: Option<f64>,
    reason: &Words,
) {
    let mut row = split_cells(split);
    row.push(Cell::Words(Words::same(key)));
    row.push(match value {
        Some(v) => Cell::Number(v),
        None => Cell::Undefined(reason.clone()),
    });
    builder.row(row);
}

fn ref_classic() -> stat_contract::Reference {
    crate::reg::reference(
        "goodman_bacon_2021",
        "Goodman-Bacon, A. (2021). Difference-in-differences with variation in treatment timing. Journal of Econometrics, 225, 254.",
        "10.1016/j.jeconom.2021.03.014",
        "Kritik efek tertimbang negatif regresi TWFE klasik.",
        "The negative-weighting critique of the classic TWFE regression.",
    )
}

fn ref_synthesis() -> stat_contract::Reference {
    crate::reg::reference(
        "roth_et_al_2023",
        "Roth, J., Sant'Anna, P. H. C., Bilinski, A., & Poe, J. (2023). What's trending in difference-in-differences? A synthesis of the recent econometrics literature. Journal of Econometrics, 235, 2218.",
        "10.1016/j.jeconom.2023.03.008",
        "Sintesis asumsi dan praktik DiD bertahap.",
        "A synthesis of staggered DiD assumptions and practice.",
    )
}

fn ref_sun_abraham() -> stat_contract::Reference {
    crate::reg::reference(
        "sun_abraham_2021",
        "Sun, L., & Abraham, S. (2021). Estimating dynamic treatment effects in event studies with heterogeneous treatment effects. Journal of Econometrics, 225, 175.",
        "10.1016/j.jeconom.2020.09.006",
        "Kontaminasi koefisien lead-lag TWFE dan penaksir tertimbang interaksi.",
        "TWFE lead-lag contamination and the interaction-weighted estimator.",
    )
}

/// Relative-period dummy columns (all `e` present except -1),
/// ascending, followed by the frame covariates.
fn event_columns(frame: &DidFrame) -> (Vec<i64>, Vec<Vec<f64>>) {
    let mut periods: Vec<i64> = Vec::new();
    for r in 0..frame.n {
        // cohort needs the row's first_treat: recover via unit cohort
        let g = frame.cohort_of_unit[frame.unit_idx[r]];
        if g > 0.0 {
            let e = frame.times[frame.time_idx[r]] as i64 - g as i64;
            if e != -1 && !periods.contains(&e) {
                periods.push(e);
            }
        }
    }
    periods.sort_unstable();
    let mut cols: Vec<Vec<f64>> = periods
        .iter()
        .map(|&e| {
            (0..frame.n)
                .map(|r| {
                    let g = frame.cohort_of_unit[frame.unit_idx[r]];
                    if g > 0.0 && frame.times[frame.time_idx[r]] as i64 - g as i64 == e {
                        1.0
                    } else {
                        0.0
                    }
                })
                .collect()
        })
        .collect();
    cols.extend(frame.cov_cols.iter().cloned());
    (periods, cols)
}

struct EventFit {
    periods: Vec<i64>,
    fit: FeFit,
}

fn event_fit(frame: &DidFrame) -> Option<EventFit> {
    let (periods, cols) = event_columns(frame);
    if periods.is_empty() {
        return None;
    }
    let fit = fe_ols(frame, &cols)?;
    Some(EventFit { periods, fit })
}

// ---------------------------------------------------------------------
// twfe_classic
// ---------------------------------------------------------------------

struct TwfeMethod;

impl Method for TwfeMethod {
    fn descriptor(&self) -> MethodDescriptor {
        base_descriptor(
            "causal.did.twfe_classic",
            "DiD efek tetap dua arah klasik",
            "Classic two-way fixed-effects DiD",
            true,
        )
        .with_description(
            "Regresi TWFE klasik koefisien indikator perlakuan dengan efek unit dan waktu.",
            "The classic TWFE regression coefficient on the treatment indicator with unit and time effects.",
        )
        .with_verification(
            VerificationLevel::Published,
            &["Direct dummy-OLS/numpy on synthetic staggered panel (48x6): ATT 1.45433198 (SE 0.14844395) with covariate; see docs/literature/causal-did.md"],
        )
        .with_reference(ref_classic())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_did(cx, request, true)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let mut result = result_of(self.descriptor());
        let lead = split_columns(&cx.data);
        let client_groups = groups(cx, &mut result);
        let mut effect_tbl =
            table("effect", w("Efek", "Effect"), &lead)
                .column(Column::text("term", w("Istilah", "Term")))
                .column(Column::num("estimate", w("Taksiran", "Estimate"), 10))
                .column(Column::num("se", w("Galat baku", "Std. error"), 10))
                .column(Column::num("t", w("t", "t"), 10))
                .column(Column::p("p", w("nilai-p", "p-value")));
        let mut summary = summary_table(&lead);
        for group in &client_groups {
            cx.check_cancelled()?;
            let frame = did_frame(group, request, true)?;
            let d_col: Vec<f64> = frame.treated.iter().map(|&b| f64::from(b)).collect();
            let mut cols = vec![d_col];
            cols.extend(frame.cov_cols.iter().cloned());
            let fit = fe_ols(&frame, &cols);
            let (est, se, df) = match &fit {
                Some(f) => (f.beta.first().copied().flatten(), f.se_of(0), f.df_resid),
                None => (None, None, 0),
            };
            push_coef_row(&mut effect_tbl, &group.split, "ATT", est, se, df);
            let treated_units = frame.cohort_of_unit.iter().filter(|&&g| g > 0.0).count();
            for (key, val) in [
                ("n", frame.n as f64),
                ("units", frame.n_units() as f64),
                ("periods", frame.n_times() as f64),
                ("treated_units", treated_units as f64),
            ] {
                push_summary_row(&mut summary, &group.split, key, Some(val), &reason_no_df());
            }
        }
        result.push(effect_tbl.build());
        result.push(summary.build());
        Ok(result)
    }
}

// ---------------------------------------------------------------------
// event_study
// ---------------------------------------------------------------------

struct EventStudyMethod;

impl Method for EventStudyMethod {
    fn descriptor(&self) -> MethodDescriptor {
        base_descriptor(
            "causal.did.event_study",
            "Studi peristiwa TWFE",
            "TWFE event study",
            true,
        )
        .with_description(
            "Koefisien lead-lag TWFE per periode relatif terhadap adopsi (periode -1 dihilangkan).",
            "TWFE lead-lag coefficients by relative period to adoption (period -1 omitted).",
        )
        .with_verification(
            VerificationLevel::Published,
            &["Direct dummy-OLS/numpy on synthetic staggered panel (48x6): e=0 1.32267425 (SE 0.16723074), e=2 2.04448305 with covariate; see docs/literature/causal-did.md"],
        )
        .with_reference(ref_sun_abraham())
        .with_reference(ref_synthesis())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_did(cx, request, true)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let mut result = result_of(self.descriptor());
        let lead = split_columns(&cx.data);
        let client_groups = groups(cx, &mut result);
        let mut coef_tbl = coef_table(&lead);
        let mut summary = summary_table(&lead);
        for group in &client_groups {
            cx.check_cancelled()?;
            let frame = did_frame(group, request, true)?;
            let ev = event_fit(&frame);
            let periods: Vec<i64> = match &ev {
                Some(e) => e.periods.clone(),
                None => event_columns(&frame).0,
            };
            for (j, &e) in periods.iter().enumerate() {
                let term = format!("e={e}");
                match &ev {
                    Some(ev) => push_coef_row(
                        &mut coef_tbl,
                        &group.split,
                        &term,
                        ev.fit.beta[j],
                        ev.fit.se_of(j),
                        ev.fit.df_resid,
                    ),
                    None => push_coef_row(&mut coef_tbl, &group.split, &term, None, None, 0),
                }
            }
            for (key, val) in [
                ("n", frame.n as f64),
                ("units", frame.n_units() as f64),
                ("periods", frame.n_times() as f64),
            ] {
                push_summary_row(&mut summary, &group.split, key, Some(val), &reason_no_df());
            }
        }
        result.push(coef_tbl.build());
        result.push(summary.build());
        Ok(result)
    }
}

// ---------------------------------------------------------------------
// parallel_trends_pretest
// ---------------------------------------------------------------------

struct PretestMethod;

impl Method for PretestMethod {
    fn descriptor(&self) -> MethodDescriptor {
        base_descriptor(
            "causal.did.parallel_trends_pretest",
            "Uji awal tren paralel",
            "Parallel-trends pre-test",
            true,
        )
        .with_description(
            "Uji Wald gabungan bahwa semua koefisien pra-perlakuan studi peristiwa adalah nol.",
            "Joint Wald test that all pre-treatment event-study coefficients are zero.",
        )
        .with_verification(
            VerificationLevel::Published,
            &["Direct dummy-OLS/numpy on synthetic staggered panel (48x6): F 0.69756556 on (4,227), p 0.59435029; see docs/literature/causal-did.md"],
        )
        .with_reference(ref_synthesis())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_did(cx, request, true)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let mut result = result_of(self.descriptor());
        let lead = split_columns(&cx.data);
        let client_groups = groups(cx, &mut result);
        let mut pre_tbl =
            table("pretest", w("Uji awal", "Pre-test"), &lead)
                .column(Column::num("statistic", w("Statistik F", "F statistic"), 10))
                .column(Column::int("df_num", w("db pembilang", "Numerator df")))
                .column(Column::int("df_den", w("db penyebut", "Denominator df")))
                .column(Column::p("p", w("nilai-p", "p-value")));
        let mut summary = summary_table(&lead);
        for group in &client_groups {
            cx.check_cancelled()?;
            let frame = did_frame(group, request, true)?;
            let ev = event_fit(&frame);
            let (stat, dfn, dfd, pv) = match &ev {
                Some(ev) => pretest_stats(ev),
                None => (None, None, None, None),
            };
            let reason = reason_absorbed();
            let mut row = split_cells(&group.split);
            let push = |row: &mut Vec<Cell>, v: Option<f64>| {
                row.push(match v {
                    Some(x) => Cell::Number(x),
                    None => Cell::Undefined(reason.clone()),
                });
            };
            push(&mut row, stat);
            push(&mut row, dfn);
            push(&mut row, dfd);
            push(&mut row, pv);
            pre_tbl.row(row);
            for (key, val) in [
                ("n", frame.n as f64),
                ("units", frame.n_units() as f64),
                ("periods", frame.n_times() as f64),
            ] {
                push_summary_row(&mut summary, &group.split, key, Some(val), &reason_no_df());
            }
        }
        result.push(pre_tbl.build());
        result.push(summary.build());
        Ok(result)
    }
}

fn pretest_stats(ev: &EventFit) -> (Option<f64>, Option<f64>, Option<f64>, Option<f64>) {
    let idx: Vec<usize> = ev
        .periods
        .iter()
        .enumerate()
        .filter(|&(_, e)| *e <= -2)
        .map(|(j, _)| j)
        .collect();
    if idx.is_empty() || ev.fit.beta.iter().any(|b| b.is_none()) {
        return (None, None, None, None);
    }
    let q = idx.len();
    let dfd = ev.fit.df_resid;
    if dfd == 0 {
        return (None, None, None, None);
    }
    let sub = Matrix::from_fn(q, q, |a, b| ev.fit.cov[(idx[a], idx[b])]);
    let inv = match invert_spd(&sub) {
        Some(m) => m,
        None => return (None, None, None, None),
    };
    let mut w = 0.0;
    for (a, &ia) in idx.iter().enumerate() {
        for (b, &ib) in idx.iter().enumerate() {
            w += ev.fit.beta[ia].unwrap_or(0.0) * inv[(a, b)] * ev.fit.beta[ib].unwrap_or(0.0);
        }
    }
    if !w.is_finite() || w < 0.0 {
        return (None, None, None, None);
    }
    let f = w / q as f64;
    let p = FisherF::new(q as f64, dfd as f64).map_or(f64::NAN, |law| law.sf(f));
    (Some(f), Some(q as f64), Some(dfd as f64), Some(p))
}

// ---------------------------------------------------------------------
// honest_did
// ---------------------------------------------------------------------

struct HonestMethod;

impl Method for HonestMethod {
    fn descriptor(&self) -> MethodDescriptor {
        base_descriptor(
            "causal.did.honest_did",
            "Analisis sensitivitas HonestDiD",
            "HonestDiD parallel-trends sensitivity",
            true,
        )
        .with_description(
            "Interval sensitivitas plug-in magnitudo-relatif Rambachan-Roth untuk koefisien pasca studi peristiwa.",
            "Plug-in relative-magnitude Rambachan-Roth sensitivity intervals for the event-study post coefficients.",
        )
        .with_verification(
            VerificationLevel::Published,
            &["Direct computation from event-study anchors (48x6): max pre 0.28827567; e=0 interval at Mbar=1 (0.70663235, 1.93871615); breakdown 3.45123821; see docs/literature/causal-did.md"],
        )
        .with_reference(crate::reg::reference(
            "rambachan_roth_2023",
            "Rambachan, A., & Roth, J. (2023). A more credible approach to parallel trends. The Review of Economic Studies, 90, 2555.",
            "10.1093/restud/rdad018",
            "Restriksi magnitudo-relatif atas pelanggaran tren paralel.",
            "Relative-magnitude restrictions on parallel-trends violations.",
        ))
        .with_option(OptionSpec::float("mbar", "Batas mbar", "Mbar bound", 1.0))
        .with_option(OptionSpec::integer("horizon", "Horizon", "Horizon", 0))
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_did(cx, request, true)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let mbar = request.option_f64("mbar").unwrap_or(1.0);
        if !mbar.is_finite() || mbar < 0.0 {
            return Err(err_invalid(
                "mbar harus taknegatif.",
                "mbar must be nonnegative.",
            ));
        }
        let horizon = request.option_i64("horizon").unwrap_or(0);
        let zcrit = stat_math::special::normal_quantile(0.975);
        let mut result = result_of(self.descriptor());
        let lead = split_columns(&cx.data);
        let client_groups = groups(cx, &mut result);
        let mut sens_tbl =
            table("sensitivity", w("Sensitivitas", "Sensitivity"), &lead)
                .column(Column::int("horizon", w("Horizon", "Horizon")))
                .column(Column::num("estimate", w("Taksiran", "Estimate"), 10))
                .column(Column::num("se", w("Galat baku", "Std. error"), 10))
                .column(Column::num("lower", w("Bawah", "Lower"), 10))
                .column(Column::num("upper", w("Atas", "Upper"), 10));
        let mut summary = summary_table(&lead);
        for group in &client_groups {
            cx.check_cancelled()?;
            let frame = did_frame(group, request, true)?;
            let ev = event_fit(&frame);
            let max_pre: Option<f64> = ev.as_ref().and_then(|ev| {
                ev.periods
                    .iter()
                    .enumerate()
                    .filter(|&(_, e)| *e <= -2)
                    .filter_map(|(j, _)| ev.fit.beta[j].map(f64::abs))
                    .reduce(f64::max)
            });
            if let Some(ev) = &ev {
                for (j, &e) in ev.periods.iter().enumerate() {
                    if e < 0 {
                        continue;
                    }
                    let est = ev.fit.beta[j];
                    let se = ev.fit.se_of(j);
                    let (lower, upper) = match (est, se, max_pre) {
                        (Some(b), Some(s), Some(mp)) => {
                            let half = mbar * mp + zcrit * s;
                            (Some(b - half), Some(b + half))
                        }
                        _ => (None, None),
                    };
                    let reason = reason_absorbed();
                    let mut row = split_cells(&group.split);
                    row.push(Cell::Number(e as f64));
                    for v in [est, se, lower, upper] {
                        row.push(match v {
                            Some(x) => Cell::Number(x),
                            None => Cell::Undefined(reason.clone()),
                        });
                    }
                    sens_tbl.row(row);
                }
            }
            let breakdown = match (&ev, max_pre) {
                (Some(ev), Some(mp)) if mp > 0.0 => {
                    let pos = ev.periods.iter().position(|&e| e == horizon);
                    match pos {
                        Some(j) => match (ev.fit.beta[j], ev.fit.se_of(j)) {
                            (Some(b), Some(s)) => {
                                Some(((b.abs() - zcrit * s) / mp).max(0.0))
                            }
                            _ => None,
                        },
                        None => None,
                    }
                }
                _ => None,
            };
            let reason = reason_absorbed();
            for (key, val) in [
                ("max_pre", max_pre),
                ("mbar", Some(mbar)),
                ("breakdown_mbar", breakdown),
            ] {
                push_summary_row(&mut summary, &group.split, key, val, &reason);
            }
        }
        result.push(sens_tbl.build());
        result.push(summary.build());
        Ok(result)
    }
}

/// Registers the methods of C-125.
pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(TwfeMethod);
    registry.register(EventStudyMethod);
    registry.register(PretestMethod);
    registry.register(HonestMethod);
    group_time::register(registry);
    imputation_lp::register(registry);
}
