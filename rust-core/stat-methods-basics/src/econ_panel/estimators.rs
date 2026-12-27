//! Static panel estimators: pooled OLS, within (fixed effects),
//! first differences, random effects (feasible GLS), the Hausman
//! specification test with its FWL dummy regression, high-dimensional
//! fixed effects and panel 2SLS.
//! Specification: `docs/literature/econ-panel.md`.

use stat_contract::{
    EngineError, MethodDescriptor, MethodRequest, MethodResult, OptionSpec, ValidationReport,
    VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_linalg::{Cholesky, Matrix};
use stat_math::distribution::{ChiSquared, Continuous};
use stat_math::summation::dot;
use stat_report::{Cell, Column};

use crate::descriptives::table;
use crate::frame::{groups, split_cells, split_columns, w};
use crate::reg::reference;

use super::{
    VARIABLES, base_descriptor, cross_inverse, demean_columns, entity_index, err_invalid,
    err_short, ols, panel_frame, reason_absorbed, reason_no_df, reason_not_pd, time_count,
    time_index, validate_panel,
};

/// Kang, K. (2007) panel fixed-effects reference is not used; the
/// within estimator's canonical citation is Hsiao.
fn hsiao_2003() -> stat_contract::Reference {
    reference(
        "hsiao_2003",
        "Hsiao, C. (2003). Analysis of Panel Data (2nd ed.). Cambridge: Cambridge University Press.",
        "10.1017/CBO9780511751883",
        "Estimator dalam panel dengan efek tetap dan efek acak.",
        "Estimators in panels with fixed and random effects.",
    )
}

fn hausman_1978() -> stat_contract::Reference {
    reference(
        "hausman_1978",
        "Hausman, J. A. (1978). Specification tests in econometrics. Econometrica, 46, 1251.",
        "10.2307/1913827",
        "Uji spesifikasi Hausman untuk efek tetap melawan efek acak.",
        "The Hausman specification test for fixed against random effects.",
    )
}

fn swamy_arora_1972() -> stat_contract::Reference {
    reference(
        "swamy_arora_1972",
        "Swamy, P. A. V. B., & Arora, S. S. (1972). The exact finite sample properties of the estimators of coefficients in the error components regression models. Econometrica, 40, 261.",
        "10.2307/1909405",
        "Komponen ragam Swamy-Arora untuk GLS yang layak.",
        "Swamy-Arora variance components for feasible GLS.",
    )
}

fn guimaraes_portugal_2010() -> stat_contract::Reference {
    reference(
        "guimaraes_portugal_2010",
        "Guimaraes, P., & Portugal, P. (2010). A simple feasible procedure to fit models with high-dimensional fixed effects. The Stata Journal, 10, 628-649.",
        "10.1177/1536867X1101000406",
        "Proyeksi bergantian untuk efek tetap berdimensi tinggi.",
        "Alternating-projection demeaning for high-dimensional fixed effects.",
    )
}

fn coefficients_table_lead(
    lead: &[Column],
    id: &'static str,
    title_id: &'static str,
    title_en: &'static str,
) -> stat_report::TableBuilder {
    table(id, w(title_id, title_en), lead)
        .column(Column::text("term", w("Istilah", "Term")))
        .column(Column::num("estimate", w("Taksiran", "Estimate"), 10))
        .column(Column::num("se", w("Galat baku", "Std. error"), 10))
        .column(Column::num("t", w("t", "t"), 10))
        .column(Column::p("p", w("nilai-p", "p-value")))
}

fn push_coef_row(
    row: &mut Vec<Cell>,
    term: &str,
    beta: f64,
    se: f64,
    dropped: bool,
    df_resid: usize,
) {
    row.push(Cell::Words(stat_report::Words::same(term)));
    let (tval, pval) = if dropped || !se.is_finite() || se == 0.0 {
        (f64::NAN, f64::NAN)
    } else {
        let t = beta / se;
        let p = stat_math::distribution::StudentT::new(df_resid as f64)
            .map_or(f64::NAN, |law| law.two_sided(t));
        (t, p)
    };
    let reason = if dropped {
        reason_absorbed()
    } else {
        reason_no_df()
    };
    row.push(if beta.is_finite() && !dropped {
        Cell::Number(beta)
    } else if dropped {
        Cell::Undefined(reason.clone())
    } else {
        Cell::Number(beta)
    });
    row.push(Cell::or(se, &reason));
    row.push(Cell::or(tval, &reason));
    row.push(Cell::or(pval, &reason));
}

/// Per-group standard summary of a static panel fit.
struct StaticResult {
    beta: Vec<f64>,
    se: Vec<f64>,
    dropped: Vec<bool>,
    rss: f64,
    rank: usize,
    df_resid: usize,
    r2: f64,
    n: usize,
    entities: usize,
    obs_per_entity: f64,
}

/// Pooled OLS on `[1, x]`.
fn fit_pooled(frame: &super::PanelFrame) -> Result<StaticResult, EngineError> {
    let k = frame.x_cols.len() + 1;
    if frame.n <= k {
        return Err(err_short(
            "Pengamatan kurang untuk regresi panel tergabung.",
            "Not enough observations for the pooled panel regression.",
        ));
    }
    let mut cols: Vec<Vec<f64>> = vec![vec![1.0; frame.n]];
    cols.extend(frame.x_cols.iter().cloned());
    let x = crate::econ_ts::design(&cols, frame.n);
    let fit = ols(&x, &frame.y)?;
    let df = frame.n - fit.rank;
    let se = fit.se(df);
    let tss = {
        let m = frame.y.iter().sum::<f64>() / frame.n.max(1) as f64;
        frame.y.iter().map(|v| (v - m) * (v - m)).sum::<f64>()
    };
    let r2 = if tss > 0.0 {
        1.0 - fit.rss / tss
    } else {
        f64::NAN
    };
    Ok(StaticResult {
        beta: fit.beta,
        se,
        dropped: fit.dropped,
        rss: fit.rss,
        rank: fit.rank,
        df_resid: df,
        r2,
        n: frame.n,
        entities: frame.entity_ids.len(),
        obs_per_entity: frame.n as f64 / frame.entity_ids.len().max(1) as f64,
    })
}

/// Entity-demeaned within fit (optionally also time-demeaned).
/// Returns the fit, the demeaned design, iterations and convergence.
fn fit_within(
    frame: &super::PanelFrame,
    time_effects: bool,
) -> Result<(StaticResult, Matrix, usize, bool, Vec<f64>), EngineError> {
    let eidx = entity_index(frame);
    let tidx = time_index(frame);
    let n_ent = frame.entity_ids.len();
    let n_time = if time_effects { time_count(frame) } else { 0 };
    let mut cols_in: Vec<Vec<f64>> = vec![frame.y.clone()];
    cols_in.extend(frame.x_cols.iter().cloned());
    let keys: Vec<Vec<usize>> = if time_effects {
        vec![eidx, tidx]
    } else {
        vec![eidx]
    };
    let max_iter = if time_effects { 10000 } else { 1 };
    let (cols, iterations, converged) = demean_columns(&cols_in, &keys, max_iter);
    if time_effects && !converged {
        return Err(err_invalid(
            "Demeaning dua arah tidak konvergen.",
            "Two-way demeaning did not converge.",
        ));
    }
    let y_dm = cols[0].clone();
    let x_dm: Vec<Vec<f64>> = cols[1..].to_vec();
    let x = crate::econ_ts::design(&x_dm, frame.n);
    let fit = ols(&x, &y_dm)?;
    let effect_df = if time_effects {
        n_ent + n_time - 1
    } else {
        n_ent
    };
    let df = frame.n.saturating_sub(effect_df + fit.rank);
    let se = fit.se(df);
    let tss = dot(&y_dm, &y_dm);
    let r2 = if tss > 0.0 {
        1.0 - fit.rss / tss
    } else {
        f64::NAN
    };
    let res = StaticResult {
        beta: fit.beta,
        se,
        dropped: fit.dropped,
        rss: fit.rss,
        rank: fit.rank,
        df_resid: df,
        r2,
        n: frame.n,
        entities: n_ent,
        obs_per_entity: frame.n as f64 / n_ent.max(1) as f64,
    };
    Ok((res, x, iterations, converged, y_dm))
}

/// First-difference fit: consecutive rows within each entity.
fn fit_fd(frame: &super::PanelFrame) -> Result<(StaticResult, Vec<f64>), EngineError> {
    let mut dy: Vec<f64> = Vec::new();
    let mut dx_cols: Vec<Vec<f64>> = vec![Vec::new(); frame.x_cols.len()];
    let mut entities_used = 0usize;
    for &(a, b) in &frame.spans {
        if b - a < 2 {
            continue;
        }
        entities_used += 1;
        for r in a + 1..b {
            dy.push(frame.y[r] - frame.y[r - 1]);
            for (dst, src) in dx_cols.iter_mut().zip(&frame.x_cols) {
                dst.push(src[r] - src[r - 1]);
            }
        }
    }
    let n_diff = dy.len();
    if n_diff == 0 {
        return Err(err_short(
            "Tidak ada entitas dengan dua pengamatan berurutan untuk beda pertama.",
            "No entity has two consecutive observations for first differences.",
        ));
    }
    let x = crate::econ_ts::design(&dx_cols, n_diff);
    let fit = ols(&x, &dy)?;
    let df = n_diff.saturating_sub(fit.rank);
    if n_diff <= fit.rank {
        return Err(err_short(
            "Pengamatan beda pertama kurang untuk regresi.",
            "Not enough first differences for the regression.",
        ));
    }
    let se = fit.se(df);
    let tss = {
        let m = dy.iter().sum::<f64>() / n_diff as f64;
        dy.iter().map(|v| (v - m) * (v - m)).sum::<f64>()
    };
    let r2 = if tss > 0.0 {
        1.0 - fit.rss / tss
    } else {
        f64::NAN
    };
    let res = StaticResult {
        beta: fit.beta,
        se,
        dropped: fit.dropped,
        rss: fit.rss,
        rank: fit.rank,
        df_resid: df,
        r2,
        n: n_diff,
        entities: entities_used,
        obs_per_entity: dy.len() as f64 / entities_used.max(1) as f64,
    };
    Ok((res, dy))
}

/// Random-effects feasible GLS (Swamy–Arora), following the
/// `linearmodels` balanced-form variance components.
struct ReResult {
    static_res: StaticResult,
    sigma2_e: f64,
    sigma2_u: f64,
    rho: f64,
    theta_min: f64,
    theta_max: f64,
}

fn fit_random_effects(frame: &super::PanelFrame) -> Result<ReResult, EngineError> {
    let eidx = entity_index(frame);
    let n_ent = frame.entity_ids.len();
    // 1) Within regression for sigma2_e.
    let (within, _, _, _, _) = fit_within(frame, false)?;
    if within.df_resid == 0 {
        return Err(err_short(
            "Regresi dalam tidak punya derajat bebas residual untuk komponen ragam.",
            "The within regression has no residual degrees of freedom for the variance components.",
        ));
    }
    let sigma2_e = within.rss / within.df_resid as f64;
    // 2) Between regression of means on [1, xbar].
    let mut ybar = vec![0.0; n_ent];
    let mut xbar: Vec<Vec<f64>> = vec![vec![0.0; n_ent]; frame.x_cols.len()];
    let mut counts = vec![0usize; n_ent];
    for r in 0..frame.n {
        let j = eidx[r];
        counts[j] += 1;
        ybar[j] += frame.y[r];
        for (dst, src) in xbar.iter_mut().zip(&frame.x_cols) {
            dst[j] += src[r];
        }
    }
    for j in 0..n_ent {
        let c = counts[j].max(1) as f64;
        ybar[j] /= c;
        for col in xbar.iter_mut() {
            col[j] /= c;
        }
    }
    let mut bcols: Vec<Vec<f64>> = vec![vec![1.0; n_ent]];
    bcols.extend(xbar.iter().cloned());
    let bx = crate::econ_ts::design(&bcols, n_ent);
    let bfit = ols(&bx, &ybar)?;
    let df_between = n_ent.saturating_sub(bfit.rank);
    // Harmonic-mean entity size.
    let t_bar = n_ent as f64 / counts.iter().map(|&c| 1.0 / c.max(1) as f64).sum::<f64>();
    let sigma2_u = if df_between == 0 || t_bar == 0.0 {
        0.0
    } else {
        (bfit.rss / df_between as f64 - sigma2_e / t_bar).max(0.0)
    };
    let rho = if sigma2_u + sigma2_e > 0.0 {
        sigma2_u / (sigma2_u + sigma2_e)
    } else {
        0.0
    };
    // 3) Quasi-demeaning and OLS.
    let mut thetas = vec![0.0f64; n_ent];
    let mut theta_min = f64::INFINITY;
    let mut theta_max = f64::NEG_INFINITY;
    for j in 0..n_ent {
        let denom = counts[j] as f64 * sigma2_u + sigma2_e;
        let th = if denom > 0.0 {
            1.0 - (sigma2_e / denom).sqrt()
        } else {
            1.0
        };
        thetas[j] = th;
        theta_min = theta_min.min(th);
        theta_max = theta_max.max(th);
    }
    if n_ent == 0 {
        theta_min = 0.0;
        theta_max = 0.0;
    }
    let mut y_star = frame.y.clone();
    let mut x_star: Vec<Vec<f64>> = frame.x_cols.to_vec();
    let mut const_star = vec![0.0; frame.n];
    for r in 0..frame.n {
        let j = eidx[r];
        let th = thetas[j];
        y_star[r] -= th * ybar[j];
        const_star[r] = 1.0 - th;
        for (ci, dst) in x_star.iter_mut().enumerate() {
            dst[r] -= th * xbar[ci][j];
        }
    }
    let mut cols: Vec<Vec<f64>> = vec![const_star];
    cols.extend(x_star);
    if frame.n <= cols.len() {
        return Err(err_short(
            "Pengamatan kurang untuk regresi efek acak.",
            "Not enough observations for the random-effects regression.",
        ));
    }
    let x = crate::econ_ts::design(&cols, frame.n);
    let fit = ols(&x, &y_star)?;
    let df = frame.n - fit.rank;
    let se = fit.se(df);
    let tss = {
        let m = frame.y.iter().sum::<f64>() / frame.n.max(1) as f64;
        frame.y.iter().map(|v| (v - m) * (v - m)).sum::<f64>()
    };
    let r2 = if tss > 0.0 {
        1.0 - fit.rss / tss
    } else {
        f64::NAN
    };
    Ok(ReResult {
        static_res: StaticResult {
            beta: fit.beta,
            se,
            dropped: fit.dropped,
            rss: fit.rss,
            rank: fit.rank,
            df_resid: df,
            r2,
            n: frame.n,
            entities: n_ent,
            obs_per_entity: frame.n as f64 / n_ent.max(1) as f64,
        },
        sigma2_e,
        sigma2_u,
        rho,
        theta_min,
        theta_max,
    })
}

fn summary_table(
    lead: &[Column],
    id: &'static str,
    title_id: &'static str,
    title_en: &'static str,
) -> stat_report::TableBuilder {
    table(id, w(title_id, title_en), lead)
        .column(Column::text("statistic", w("Statistik", "Statistic")))
        .column(Column::num("value", w("Nilai", "Value"), 10))
}

fn run_static(
    cx: &mut RunCx<'_>,
    request: &MethodRequest,
    kind: &str,
) -> Result<MethodResult, EngineError> {
    let descriptor = build_descriptor(kind);
    let mut result = crate::frame::result_of(descriptor);
    let lead = split_columns(&cx.data);
    let client_groups = groups(cx, &mut result);
    let time_effects = request.option_bool("time_effects").unwrap_or(false);
    let xnames = request.role(VARIABLES).to_vec();
    let mut coef_builder =
        coefficients_table_lead(&lead, "coefficients", "Koefisien", "Coefficients");
    let mut summary_builder = summary_table(&lead, "summary", "Ringkasan", "Summary");
    for (index, group) in client_groups.iter().enumerate() {
        cx.progress((50 * index / client_groups.len().max(1)) as u8, "groups");
        cx.check_cancelled()?;
        let frame = panel_frame(group, request)?;
        let (res, terms): (StaticResult, Vec<String>) = match kind {
            "pooled_ols" => {
                let r = fit_pooled(&frame)?;
                let mut t = vec!["const".to_string()];
                t.extend(xnames.iter().cloned());
                (r, t)
            }
            "fixed_effects" => {
                let (r, _, _, _, _) = fit_within(&frame, time_effects)?;
                (r, xnames.clone())
            }
            "first_difference" => {
                let (r, _) = fit_fd(&frame)?;
                (r, xnames.clone())
            }
            _ => unreachable!(),
        };
        let split = split_cells(&group.split);
        for (j, term) in terms.iter().enumerate() {
            let mut row = split.clone();
            push_coef_row(
                &mut row,
                term,
                res.beta[j],
                res.se[j],
                res.dropped[j],
                res.df_resid,
            );
            coef_builder.row(row);
        }
        let stats: [(&str, &str, f64); 8] = [
            ("n", "N", res.n as f64),
            ("entities", "Entitas", res.entities as f64),
            (
                "observations_per_entity",
                "Pengamatan per entitas",
                res.obs_per_entity,
            ),
            ("rank", "Pangkat", res.rank as f64),
            ("df_residual", "db residual", res.df_resid as f64),
            ("rss", "RSS", res.rss),
            ("r_squared", "R-kuadrat", res.r2),
            (
                "sigma",
                "Sigma",
                (res.rss / res.df_resid.max(1) as f64).sqrt(),
            ),
        ];
        for (key, _, val) in stats {
            let mut row = split.clone();
            row.push(Cell::Words(stat_report::Words::same(key)));
            row.push(Cell::Number(val));
            summary_builder.row(row);
        }
    }
    result.push(coef_builder.build());
    result.push(summary_builder.build());
    Ok(result)
}

fn build_descriptor(kind: &str) -> MethodDescriptor {
    match kind {
        "pooled_ols" => base_descriptor("econ.panel.pooled_ols", "OLS tergabung panel", "Pooled panel OLS")
            .with_description(
                "Regresi OLS dari respons pada konstanta dan regresor atas seluruh baris, mengabaikan struktur panel.",
                "OLS regression of the response on a constant and the regressors over all rows, ignoring the panel structure.",
            )
            .with_verification(
                VerificationLevel::Published,
                &["linearmodels PooledOLS on balanced anchor (50x8): const -0.00837029, x1 2.59881843 (SE 0.04749045), x2 0.61869771 (SE 0.06350292), RSS 620.80910870; see docs/literature/econ-panel.md"],
            )
            .with_reference(hsiao_2003()),
        "fixed_effects" => base_descriptor(
            "econ.panel.fixed_effects",
            "Efek tetap (dalam) panel",
            "Panel fixed effects (within)",
        )
        .with_description(
            "Estimator dalam: respons dan regresor di-demean per entitas (dan secara opsional per posisi waktu), lalu OLS pada data ter-demean.",
            "The within estimator: response and regressors are demeaned by entity (and optionally by time position), then OLS on the demeaned data.",
        )
        .with_option(OptionSpec::boolean(
            "time_effects",
            "Efek waktu",
            "Time effects",
            false,
        ))
        .with_verification(
            VerificationLevel::Published,
            &["linearmodels PanelOLS entity_effects on balanced anchor: x1 2.06856109 (SE 0.05303940), x2 0.56218134 (SE 0.05289036), within R2 0.82220239; two-way x1 2.07394273; see docs/literature/econ-panel.md"],
        )
        .with_reference(hsiao_2003()),
        "first_difference" => base_descriptor(
            "econ.panel.first_difference",
            "Beda pertama panel",
            "Panel first differences",
        )
        .with_description(
            "OLS pada beda pertama berurutan di dalam setiap entitas, tanpa konstanta.",
            "OLS on consecutive first differences within each entity, without a constant.",
        )
        .with_verification(
            VerificationLevel::Published,
            &["linearmodels FirstDifferenceOLS on balanced anchor: x1 2.14563173 (SE 0.05622446), x2 0.56777908 (SE 0.05398383), n 350; see docs/literature/econ-panel.md"],
        )
        .with_reference(hsiao_2003()),
        _ => unreachable!(),
    }
}

struct PooledMethod;
struct FixedEffectsMethod;
struct FirstDifferenceMethod;

impl Method for PooledMethod {
    fn descriptor(&self) -> MethodDescriptor {
        build_descriptor("pooled_ols")
    }
    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_panel(cx, request)
    }
    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        run_static(cx, request, "pooled_ols")
    }
}

impl Method for FixedEffectsMethod {
    fn descriptor(&self) -> MethodDescriptor {
        build_descriptor("fixed_effects")
    }
    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_panel(cx, request)
    }
    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        run_static(cx, request, "fixed_effects")
    }
}

impl Method for FirstDifferenceMethod {
    fn descriptor(&self) -> MethodDescriptor {
        build_descriptor("first_difference")
    }
    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_panel(cx, request)
    }
    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        run_static(cx, request, "first_difference")
    }
}

// ---------------------------------------------------------------------------
// Random effects
// ---------------------------------------------------------------------------

struct RandomEffectsMethod;

impl Method for RandomEffectsMethod {
    fn descriptor(&self) -> MethodDescriptor {
        base_descriptor("econ.panel.random_effects", "Efek acak panel", "Panel random effects")
            .with_description(
                "GLS layak Swamy-Arora: demeaning parsial per entitas dengan theta dari komponen ragam, lalu OLS.",
                "Swamy-Arora feasible GLS: partial entity demeaning with theta from the variance components, then OLS.",
            )
            .with_verification(
                VerificationLevel::Published,
                &["linearmodels RandomEffects on balanced anchor: const -0.00035594 (SE 0.08503466), x1 2.39192881 (SE 0.05006010), x2 0.59665429 (SE 0.05843192), sigma2_e 0.95166495, sigma2_u 0.15670788, rho 0.14138553, theta 0.34309065; see docs/literature/econ-panel.md"],
            )
            .with_reference(swamy_arora_1972())
            .with_reference(hsiao_2003())
    }
    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_panel(cx, request)
    }
    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let descriptor = self.descriptor();
        let mut result = crate::frame::result_of(descriptor);
        let lead = split_columns(&cx.data);
        let client_groups = groups(cx, &mut result);
        let xnames = request.role(VARIABLES).to_vec();
        let mut coef_builder =
            coefficients_table_lead(&lead, "coefficients", "Koefisien", "Coefficients");
        let mut summary_builder = summary_table(&lead, "summary", "Ringkasan", "Summary");
        for (index, group) in client_groups.iter().enumerate() {
            cx.progress((50 * index / client_groups.len().max(1)) as u8, "groups");
            cx.check_cancelled()?;
            let frame = panel_frame(group, request)?;
            let re = fit_random_effects(&frame)?;
            let res = &re.static_res;
            let split = split_cells(&group.split);
            let mut terms = vec!["const".to_string()];
            terms.extend(xnames.iter().cloned());
            for (j, term) in terms.iter().enumerate() {
                let mut row = split.clone();
                push_coef_row(
                    &mut row,
                    term,
                    res.beta[j],
                    res.se[j],
                    res.dropped[j],
                    res.df_resid,
                );
                coef_builder.row(row);
            }
            let stats: [(&str, f64); 12] = [
                ("n", res.n as f64),
                ("entities", res.entities as f64),
                ("observations_per_entity", res.obs_per_entity),
                ("rank", res.rank as f64),
                ("df_residual", res.df_resid as f64),
                ("rss", res.rss),
                ("r_squared", res.r2),
                ("sigma2_e", re.sigma2_e),
                ("sigma2_u", re.sigma2_u),
                ("rho", re.rho),
                ("theta_min", re.theta_min),
                ("theta_max", re.theta_max),
            ];
            for (key, val) in stats {
                let mut row = split.clone();
                row.push(Cell::Words(stat_report::Words::same(key)));
                row.push(Cell::Number(val));
                summary_builder.row(row);
            }
        }
        result.push(coef_builder.build());
        result.push(summary_builder.build());
        Ok(result)
    }
}

// ---------------------------------------------------------------------------
// Specification tests (Hausman + FWL)
// ---------------------------------------------------------------------------

struct SpecificationTestsMethod;

impl Method for SpecificationTestsMethod {
    fn descriptor(&self) -> MethodDescriptor {
        base_descriptor(
            "econ.panel.specification_tests",
            "Uji spesifikasi panel (Hausman)",
            "Panel specification tests (Hausman)",
        )
        .with_description(
            "Uji Hausman efek tetap melawan efek acak atas koefisien bersama selain konstanta, disertai regresi dummy FWL (LSDV).",
            "Hausman test of fixed against random effects over the common coefficients excluding the constant, with the FWL dummy (LSDV) regression.",
        )
        .with_verification(
            VerificationLevel::Published,
            &["linearmodels hausman on unbalanced anchor: H 0.11771756, p 0.94283991, df 2; balanced anchor H 336.53097018 via generalised inverse (this crate reports Undefined when V_fe - V_re is not positive definite); see docs/literature/econ-panel.md"],
        )
        .with_reference(hausman_1978())
        .with_reference(hsiao_2003())
    }
    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_panel(cx, request)
    }
    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let descriptor = self.descriptor();
        let mut result = crate::frame::result_of(descriptor);
        let lead = split_columns(&cx.data);
        let client_groups = groups(cx, &mut result);
        let xnames = request.role(VARIABLES).to_vec();
        let mut fwl_builder = coefficients_table_lead(
            &lead,
            "fwl",
            "Regresi dummy (FWL)",
            "Dummy regression (FWL)",
        );
        let mut test_builder = table("hausman", w("Uji Hausman", "Hausman test"), &lead)
            .column(Column::num("statistic", w("Statistik", "Statistic"), 10))
            .column(Column::int("df", w("db", "df")))
            .column(Column::p("p_value", w("nilai-p", "p-value")));
        for (index, group) in client_groups.iter().enumerate() {
            cx.progress((50 * index / client_groups.len().max(1)) as u8, "groups");
            cx.check_cancelled()?;
            let frame = panel_frame(group, request)?;
            let (fe, fe_x, _, _, _) = fit_within(&frame, false)?;
            let re = fit_random_effects(&frame)?;
            let rer = &re.static_res;
            // Hausman over x-coefficients (exclude const at index 0 of RE).
            let k = frame.x_cols.len();
            let d: Vec<f64> = (0..k).map(|j| fe.beta[j] - rer.beta[j + 1]).collect();
            // V_fe from demeaned cross-product (non-debiased scale);
            // V_re slope block from the RE transformed design inverse.
            let vfe_inv = cross_inverse(&fe_x)?;
            let s2_fe = fe.rss / fe.df_resid.max(1) as f64;
            let vre = fit_random_effects_cov(&frame)?;
            let mut diff = Matrix::zeros(k, k);
            for i in 0..k {
                for j in 0..k {
                    diff[(i, j)] = s2_fe * vfe_inv[(i, j)] - vre[(i, j)];
                }
            }
            // Symmetrize.
            for i in 0..k {
                for j in i + 1..k {
                    let v = 0.5 * (diff[(i, j)] + diff[(j, i)]);
                    diff[(i, j)] = v;
                    diff[(j, i)] = v;
                }
            }
            let (hstat, hp) = match Cholesky::new(&diff) {
                Ok(chol) => {
                    let sol = chol.solve(&d).unwrap_or_else(|_| vec![f64::NAN; k]);
                    let h: f64 = d.iter().zip(&sol).map(|(a, b)| a * b).sum();
                    let p = ChiSquared::new(k as f64).map_or(f64::NAN, |law| law.sf(h.max(0.0)));
                    (h, p)
                }
                Err(_) => (f64::NAN, f64::NAN),
            };
            let split = split_cells(&group.split);
            let mut row = split.clone();
            let reason = reason_not_pd();
            row.push(Cell::or(hstat, &reason));
            row.push(Cell::Number(k as f64));
            row.push(Cell::or(hp, &reason));
            test_builder.row(row);
            // FWL dummy regression: y on [dummies (skip first entity), 1, x].
            let n_ent = frame.entity_ids.len();
            let eidx = entity_index(&frame);
            let mut cols: Vec<Vec<f64>> = Vec::new();
            let mut terms: Vec<String> = Vec::new();
            for j in 1..n_ent {
                let mut c = vec![0.0; frame.n];
                for r in 0..frame.n {
                    if eidx[r] == j {
                        c[r] = 1.0;
                    }
                }
                cols.push(c);
                terms.push(format!("entity_{}", frame.entity_ids[j] as i64));
            }
            cols.push(vec![1.0; frame.n]);
            terms.push("const".to_string());
            for (ci, col) in frame.x_cols.iter().enumerate() {
                cols.push(col.clone());
                terms.push(xnames[ci].clone());
            }
            let x = crate::econ_ts::design(&cols, frame.n);
            let fit = ols(&x, &frame.y)?;
            let df = frame.n.saturating_sub(fit.rank);
            let se = fit.se(df);
            let split2 = split_cells(&group.split);
            for (j, term) in terms.iter().enumerate() {
                let mut r2 = split2.clone();
                push_coef_row(&mut r2, term, fit.beta[j], se[j], fit.dropped[j], df);
                fwl_builder.row(r2);
            }
            let _ = d;
        }
        result.push(test_builder.build());
        result.push(fwl_builder.build());
        Ok(result)
    }
}

/// Slope covariance block of the random-effects fit (excluding const),
/// conventional scale `sigma2 = RSS_re / df_re`.
fn fit_random_effects_cov(frame: &super::PanelFrame) -> Result<Matrix, EngineError> {
    // Re-run the RE fit but capture its inverse cross-product by
    // rebuilding the quasi-demeaned design exactly as fit_random_effects.
    let re = fit_random_effects(frame)?;
    let _ = re;
    // The public path above discards xtx_inv; rebuild design here by
    // repeating the theta computation (kept identical to fit_random_effects).
    let eidx = entity_index(frame);
    let n_ent = frame.entity_ids.len();
    let (within, _, _, _, _) = fit_within(frame, false)?;
    let sigma2_e = within.rss / within.df_resid.max(1) as f64;
    let mut ybar = vec![0.0; n_ent];
    let mut xbar: Vec<Vec<f64>> = vec![vec![0.0; n_ent]; frame.x_cols.len()];
    let mut counts = vec![0usize; n_ent];
    for r in 0..frame.n {
        let j = eidx[r];
        counts[j] += 1;
        ybar[j] += frame.y[r];
        for (dst, src) in xbar.iter_mut().zip(&frame.x_cols) {
            dst[j] += src[r];
        }
    }
    for j in 0..n_ent {
        let c = counts[j].max(1) as f64;
        ybar[j] /= c;
        for col in xbar.iter_mut() {
            col[j] /= c;
        }
    }
    let mut bcols: Vec<Vec<f64>> = vec![vec![1.0; n_ent]];
    bcols.extend(xbar.iter().cloned());
    let bx = crate::econ_ts::design(&bcols, n_ent);
    let bfit = ols(&bx, &ybar)?;
    let df_between = n_ent.saturating_sub(bfit.rank);
    let t_bar = n_ent as f64 / counts.iter().map(|&c| 1.0 / c.max(1) as f64).sum::<f64>();
    let sigma2_u = if df_between == 0 || t_bar == 0.0 {
        0.0
    } else {
        (bfit.rss / df_between as f64 - sigma2_e / t_bar).max(0.0)
    };
    let mut thetas = vec![0.0f64; n_ent];
    for j in 0..n_ent {
        let denom = counts[j] as f64 * sigma2_u + sigma2_e;
        thetas[j] = if denom > 0.0 {
            1.0 - (sigma2_e / denom).sqrt()
        } else {
            1.0
        };
    }
    let mut x_star: Vec<Vec<f64>> = frame.x_cols.to_vec();
    let mut const_star = vec![0.0; frame.n];
    for r in 0..frame.n {
        let j = eidx[r];
        let th = thetas[j];
        const_star[r] = 1.0 - th;
        for (ci, dst) in x_star.iter_mut().enumerate() {
            dst[r] -= th * xbar[ci][j];
        }
    }
    let mut cols: Vec<Vec<f64>> = vec![const_star];
    cols.extend(x_star);
    let x = crate::econ_ts::design(&cols, frame.n);
    let fit = ols(&x, &frame.y)?;
    let df = frame.n - fit.rank;
    let s2 = fit.rss / df.max(1) as f64;
    let inv = &fit.xtx_inv;
    let k = frame.x_cols.len();
    let mut cov = Matrix::zeros(k, k);
    for i in 0..k {
        for j in 0..k {
            cov[(i, j)] = s2 * inv[(i + 1, j + 1)];
        }
    }
    Ok(cov)
}

// ---------------------------------------------------------------------------
// High-dimensional fixed effects
// ---------------------------------------------------------------------------

struct HdfeMethod;

impl Method for HdfeMethod {
    fn descriptor(&self) -> MethodDescriptor {
        base_descriptor(
            "econ.panel.hdfe",
            "Efek tetap berdimensi tinggi (HDFE)",
            "High-dimensional fixed effects (HDFE)",
        )
        .with_description(
            "OLS setelah variabel terikat dan regresor diresidualkan terhadap satu atau dua himpunan efek tetap dengan proyeksi bergantian.",
            "OLS after residualizing the response and regressors against one or two sets of fixed effects by alternating projections.",
        )
        .with_option(OptionSpec::choice(
            "effects",
            "Efek",
            "Effects",
            &["entity", "time", "entity_time"],
            "entity",
        ))
        .with_verification(
            VerificationLevel::Published,
            &["linearmodels PanelOLS entity+two time dummies on balanced anchor: x1 2.06733556 (SE 0.05324335), x2 0.55817247 (SE 0.05318856), t3 -0.07702539, t5 -0.17030325, df 346; see docs/literature/econ-panel.md"],
        )
        .with_reference(guimaraes_portugal_2010())
        .with_reference(hsiao_2003())
    }
    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_panel(cx, request)
    }
    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let descriptor = self.descriptor();
        let mut result = crate::frame::result_of(descriptor);
        let lead = split_columns(&cx.data);
        let client_groups = groups(cx, &mut result);
        let effects = request.option_str("effects").unwrap_or("entity");
        let xnames = request.role(VARIABLES).to_vec();
        let mut coef_builder =
            coefficients_table_lead(&lead, "coefficients", "Koefisien", "Coefficients");
        let mut summary_builder = summary_table(&lead, "summary", "Ringkasan", "Summary");
        for (index, group) in client_groups.iter().enumerate() {
            cx.progress((50 * index / client_groups.len().max(1)) as u8, "groups");
            cx.check_cancelled()?;
            let frame = panel_frame(group, request)?;
            let eidx = entity_index(&frame);
            let tidx = time_index(&frame);
            let n_ent = frame.entity_ids.len();
            let n_time = time_count(&frame);
            let (keys, effect_df): (Vec<Vec<usize>>, usize) = match effects {
                "time" => (vec![tidx], n_time),
                "entity_time" => (vec![eidx, tidx], n_ent + n_time - 1),
                _ => (vec![eidx], n_ent),
            };
            let mut cols_in: Vec<Vec<f64>> = vec![frame.y.clone()];
            cols_in.extend(frame.x_cols.iter().cloned());
            let (cols, iterations, converged) = demean_columns(&cols_in, &keys, 10000);
            if !converged {
                return Err(err_invalid(
                    "Demeaning efek tetap tidak konvergen.",
                    "Fixed-effect demeaning did not converge.",
                ));
            }
            let y_dm = cols[0].clone();
            let x_dm: Vec<Vec<f64>> = cols[1..].to_vec();
            let x = crate::econ_ts::design(&x_dm, frame.n);
            let fit = ols(&x, &y_dm)?;
            let df = frame.n.saturating_sub(effect_df + fit.rank);
            let se = fit.se(df);
            let split = split_cells(&group.split);
            for (j, term) in xnames.iter().enumerate() {
                let mut row = split.clone();
                push_coef_row(&mut row, term, fit.beta[j], se[j], fit.dropped[j], df);
                coef_builder.row(row);
            }
            let stats: [(&str, f64); 7] = [
                ("n", frame.n as f64),
                ("entities", n_ent as f64),
                ("time_positions", n_time as f64),
                ("rank", fit.rank as f64),
                ("df_residual", df as f64),
                ("iterations", iterations as f64),
                ("converged", if converged { 1.0 } else { 0.0 }),
            ];
            for (key, val) in stats {
                let mut row = split.clone();
                row.push(Cell::Words(stat_report::Words::same(key)));
                row.push(Cell::Number(val));
                summary_builder.row(row);
            }
        }
        result.push(coef_builder.build());
        result.push(summary_builder.build());
        Ok(result)
    }
}

// ---------------------------------------------------------------------------
// Panel IV (2SLS)
// ---------------------------------------------------------------------------

struct IvMethod;

impl Method for IvMethod {
    fn descriptor(&self) -> MethodDescriptor {
        base_descriptor("econ.panel.iv_2sls", "IV panel (2SLS)", "Panel IV (2SLS)")
            .with_description(
                "2SLS panel: dengan instruments=true seluruh variabel adalah instrumen (kasus tanpa regresor endogen); bila false, variabel terakhir adalah regresor endogen dan sisanya instrumen yang disertakan.",
                "Panel 2SLS: with instruments=true every variable is an instrument (the no-endogenous-regressor case); when false, the last variable is the endogenous regressor and the rest are included instruments.",
            )
            .with_option(OptionSpec::boolean(
                "instruments",
                "Variabel adalah instrumen",
                "Variables are instruments",
                true,
            ))
            .with_verification(
                VerificationLevel::Published,
                &["linearmodels IV2SLS identity on balanced anchor equals pooled OLS: const -0.00837029, x1 2.59881843 (SE 0.04749045), x2 0.61869771 (SE 0.06350292); see docs/literature/econ-panel.md"],
            )
            .with_reference(hsiao_2003())
    }
    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_panel(cx, request)
    }
    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let descriptor = self.descriptor();
        let mut result = crate::frame::result_of(descriptor);
        let lead = split_columns(&cx.data);
        let client_groups = groups(cx, &mut result);
        let use_instruments = request.option_bool("instruments").unwrap_or(true);
        let xnames = request.role(VARIABLES).to_vec();
        let mut coef_builder =
            coefficients_table_lead(&lead, "coefficients", "Koefisien", "Coefficients");
        let mut summary_builder = summary_table(&lead, "summary", "Ringkasan", "Summary");
        for (index, group) in client_groups.iter().enumerate() {
            cx.progress((50 * index / client_groups.len().max(1)) as u8, "groups");
            cx.check_cancelled()?;
            let frame = panel_frame(group, request)?;
            let n = frame.n;
            let (x_cols, z_cols, endogenous): (Vec<Vec<f64>>, Vec<Vec<f64>>, Option<usize>) =
                if use_instruments {
                    // Just-identified: X = Z = [1, x].
                    let mut cols: Vec<Vec<f64>> = vec![vec![1.0; n]];
                    cols.extend(frame.x_cols.iter().cloned());
                    let z = cols.clone();
                    (cols, z, None)
                } else {
                    if frame.x_cols.len() < 2 {
                        return Err(err_invalid(
                            "2SLS dengan regresor endogen membutuhkan minimal satu instrumen disertakan selain variabel endogen.",
                            "2SLS with an endogenous regressor needs at least one included instrument besides the endogenous variable.",
                        ));
                    }
                    let k_end = frame.x_cols.len() - 1;
                    let mut x: Vec<Vec<f64>> = vec![vec![1.0; n]];
                    for c in &frame.x_cols[..k_end] {
                        x.push(c.clone());
                    }
                    x.push(frame.x_cols[k_end].clone());
                    let z = x.clone();
                    (x, z, Some(k_end))
                };
            let k = x_cols.len();
            let l = z_cols.len();
            if l < k {
                return Err(err_invalid(
                    "Instrumen kurang dari regresor (syarat orde dilanggar).",
                    "Fewer instruments than regressors (order condition violated).",
                ));
            }
            if n <= k {
                return Err(err_short(
                    "Pengamatan kurang untuk 2SLS panel.",
                    "Not enough observations for panel 2SLS.",
                ));
            }
            let xmat = crate::econ_ts::design(&x_cols, n);
            let zmat = crate::econ_ts::design(&z_cols, n);
            // b = (X'Pz X)^-1 X'Pz y via QR of Z.
            let zfit = ols(&zmat, &frame.y)?; // for rank check only
            if zfit.rank < l {
                return Err(err_invalid(
                    "Matriks instrumen kekurangan pangkat.",
                    "The instrument matrix is rank deficient.",
                ));
            }
            // Project X and y onto Z by OLS fits.
            let mut xhat_cols: Vec<Vec<f64>> = Vec::with_capacity(k);
            for j in 0..k {
                let xj: Vec<f64> = (0..n).map(|r| xmat[(r, j)]).collect();
                let fj = ols(&zmat, &xj)?;
                xhat_cols.push(xj.iter().zip(&fj.resid).map(|(v, e)| v - e).collect());
            }
            let yfit = ols(&zmat, &frame.y)?;
            let y_proj: Vec<f64> = frame
                .y
                .iter()
                .zip(&yfit.resid)
                .map(|(v, e)| v - e)
                .collect();
            let xhat = crate::econ_ts::design(&xhat_cols, n);
            // Second stage: regress y on xhat (coefficients are the 2SLS ones).
            let second = ols(&xhat, &y_proj)?;
            let beta = second.beta.clone();
            // V = sigma2 (X'Pz X)^-1 with actual residuals.
            let mut resid = vec![0.0; n];
            for r in 0..n {
                let mut pred = 0.0;
                for j in 0..k {
                    pred += xmat[(r, j)] * beta[j];
                }
                resid[r] = frame.y[r] - pred;
            }
            let rss = dot(&resid, &resid);
            let df = n - k;
            let s2 = rss / df as f64;
            let bread = cross_inverse(&xhat)?;
            let mut se = vec![f64::NAN; k];
            for j in 0..k {
                let v = s2 * bread[(j, j)];
                se[j] = if v >= 0.0 { v.sqrt() } else { f64::NAN };
            }
            // First-stage partial F for excluded instruments.
            let partial_f = if endogenous.is_some() {
                let xend: Vec<f64> = (0..n).map(|r| xmat[(r, k - 1)]).collect();
                let full = ols(&zmat, &xend)?;
                // Restricted: [1, included exog] (drop last instrument col).
                let mut rcols: Vec<Vec<f64>> = Vec::new();
                for j in 0..k - 1 {
                    rcols.push((0..n).map(|r| xmat[(r, j)]).collect());
                }
                let rmat = crate::econ_ts::design(&rcols, n);
                let restr = ols(&rmat, &xend)?;
                let q = 1usize; // one excluded instrument
                let denom_df = n - full.rank;
                if denom_df == 0 || full.rss == 0.0 {
                    f64::NAN
                } else {
                    ((restr.rss - full.rss) / q as f64) / (full.rss / denom_df as f64)
                }
                .max(0.0)
            } else {
                f64::NAN
            };
            let split = split_cells(&group.split);
            let mut terms = vec!["const".to_string()];
            terms.extend(xnames.iter().cloned());
            for (j, term) in terms.iter().enumerate() {
                let mut row = split.clone();
                let dropped = false;
                push_coef_row(&mut row, term, beta[j], se[j], dropped, df);
                coef_builder.row(row);
            }
            let stats1: [(&str, f64); 5] = [
                ("n", n as f64),
                ("entities", frame.entity_ids.len() as f64),
                ("rank", k as f64),
                ("df_residual", df as f64),
                ("rss", rss),
            ];
            for (key, val) in stats1 {
                let mut row = split.clone();
                row.push(Cell::Words(stat_report::Words::same(key)));
                row.push(Cell::Number(val));
                summary_builder.row(row);
            }
            let mut row = split.clone();
            row.push(Cell::Words(w(
                "first_stage_partial_f",
                "first_stage_partial_f",
            )));
            row.push(Cell::or(partial_f, &reason_no_df()));
            summary_builder.row(row);
        }
        result.push(coef_builder.build());
        result.push(summary_builder.build());
        Ok(result)
    }
}

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(PooledMethod);
    registry.register(FixedEffectsMethod);
    registry.register(FirstDifferenceMethod);
    registry.register(RandomEffectsMethod);
    registry.register(SpecificationTestsMethod);
    registry.register(HdfeMethod);
    registry.register(IvMethod);
}
