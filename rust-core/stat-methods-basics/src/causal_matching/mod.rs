//! `causal.matching`: propensity-score matching (ATT), augmented
//! inverse-probability weighting (ATE), and matching balance
//! diagnostics. Specification:
//! `docs/literature/causal-matching.md`.

use stat_contract::{
    EngineError, ErrorCode, MethodDescriptor, MethodRequest, MethodResult, OptionSpec, Profile,
    ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_linalg::Matrix;
use stat_report::{Cell, Column, Words};

use crate::causal_did::{push_summary_row, summary_table, z_p};
use crate::descriptives::table;
use crate::econ_panel::reason_absorbed;
use crate::frame::{check_numeric, groups, numeric_slot, result_of, split_cells, split_columns, w};
use crate::reg::coefficients::{logit_binary, ols};
use crate::reg::intercept_option_spec;

const PROFILES: [Profile; 3] = [Profile::Neutral, Profile::Spss, Profile::Stata];
const RESPONSE: &str = "response";
const TREATMENT: &str = "treatment";
const COVARIATES: &str = "covariates";

fn err_invalid(id: &str, en: &str) -> EngineError {
    EngineError::new(ErrorCode::InvalidRequest, id.to_string(), en.to_string())
}

struct MatchFrame {
    y: Vec<f64>,
    treat: Vec<bool>,
    covs: Vec<Vec<f64>>,
    cov_names: Vec<String>,
    n: usize,
}

fn match_frame(
    group: &crate::frame::Group<'_>,
    request: &MethodRequest,
) -> Result<MatchFrame, EngineError> {
    let cov_names = request.role(COVARIATES).to_vec();
    let mut names = vec![
        request.role(RESPONSE).first().cloned().unwrap_or_default(),
        request.role(TREATMENT).first().cloned().unwrap_or_default(),
    ];
    names.extend(cov_names.iter().cloned());
    let raw = crate::econ_ts::series(group, &names)?;
    let (y, tvals) = (&raw[0], &raw[1]);
    if tvals.iter().any(|&v| v != 0.0 && v != 1.0) {
        return Err(err_invalid(
            "Kolom treatment harus berisi 0 dan 1.",
            "The treatment column must contain only 0 and 1.",
        ));
    }
    let treat: Vec<bool> = tvals.iter().map(|&v| v == 1.0).collect();
    if !treat.iter().any(|&b| b) || treat.iter().all(|&b| b) {
        return Err(err_invalid(
            "Kedua kelompok perlakuan dan kontrol harus ada.",
            "Both treated and control units are required.",
        ));
    }
    Ok(MatchFrame {
        y: y.clone(),
        treat,
        covs: raw[2..].to_vec(),
        cov_names,
        n: y.len(),
    })
}

fn validate_matching(cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
    let mut report = crate::econ_ts::validate_unweighted(cx);
    for key in [RESPONSE, TREATMENT, COVARIATES] {
        report.merge(check_numeric(cx, request.role(key), key));
    }
    report
}

fn base_descriptor(mid: &str, title_id: &str, title_en: &str) -> MethodDescriptor {
    MethodDescriptor::new(mid, title_id, title_en)
        .with_profiles(&PROFILES)
        .with_slot(numeric_slot(RESPONSE, "Respons", "Response").with_count(1, Some(1)))
        .with_slot(numeric_slot(TREATMENT, "Perlakuan", "Treatment").with_count(1, Some(1)))
        .with_slot(numeric_slot(COVARIATES, "Kovariat", "Covariates").with_count(1, Some(16)))
}

fn design(frame: &MatchFrame, intercept: bool) -> Matrix {
    let k = frame.covs.len();
    let cols = k + usize::from(intercept);
    Matrix::from_fn(frame.n, cols, |i, j| {
        if intercept {
            if j == 0 { 1.0 } else { frame.covs[j - 1][i] }
        } else {
            frame.covs[j][i]
        }
    })
}

/// Propensity fit: returns (fitted probabilities, linear predictors).
fn ps_fit(frame: &MatchFrame, intercept: bool) -> Option<(Vec<f64>, Vec<f64>)> {
    let x = design(frame, intercept);
    let y01: Vec<f64> = frame.treat.iter().map(|&b| f64::from(b)).collect();
    let fit = logit_binary(&x, &y01)?;
    let eta: Vec<f64> = (0..frame.n)
        .map(|i| (0..x.columns()).map(|j| x[(i, j)] * fit.beta[j]).sum())
        .collect();
    Some((fit.fitted, eta))
}

/// Nearest-neighbour match (with replacement) of each treated
/// distance to controls; `None` where beyond the caliper.
/// Returns control positions (indices into the control list).
fn nn_match(
    dist_treated: &[f64],
    dist_controls: &[f64],
    caliper: Option<f64>,
) -> Vec<Option<usize>> {
    dist_treated
        .iter()
        .map(|&d| {
            let mut best: Option<(usize, f64)> = None;
            for (j, &c) in dist_controls.iter().enumerate() {
                let dd = (d - c).abs();
                let better = match best {
                    Some((_, bd)) => {
                        matches!(dd.partial_cmp(&bd), Some(core::cmp::Ordering::Less))
                    }
                    None => true,
                };
                if better {
                    best = Some((j, dd));
                }
            }
            match (best, caliper) {
                (Some((_j, dd)), Some(cap)) if dd > cap => None,
                (Some((j, _)), _) => Some(j),
                _ => None,
            }
        })
        .collect()
}

fn treated_control_idx(frame: &MatchFrame) -> (Vec<usize>, Vec<usize>) {
    let mut tr = Vec::new();
    let mut co = Vec::new();
    for (i, &b) in frame.treat.iter().enumerate() {
        if b {
            tr.push(i);
        } else {
            co.push(i);
        }
    }
    (tr, co)
}

fn sample_sd(values: &[f64]) -> Option<f64> {
    if values.len() < 2 {
        return None;
    }
    let mean = values.iter().sum::<f64>() / values.len() as f64;
    let var =
        values.iter().map(|v| (v - mean) * (v - mean)).sum::<f64>() / (values.len() - 1) as f64;
    if var >= 0.0 { Some(var.sqrt()) } else { None }
}

fn effect_table(lead: &[Column]) -> stat_report::TableBuilder {
    table("effect", w("Efek", "Effect"), lead)
        .column(Column::text("term", w("Istilah", "Term")))
        .column(Column::num("estimate", w("Taksiran", "Estimate"), 10))
        .column(Column::num("se", w("Galat baku", "Std. error"), 10))
        .column(Column::num("z", w("z", "z"), 10))
        .column(Column::p("p", w("nilai-p", "p-value")))
}

fn num_cell(v: Option<f64>, reason: &Words) -> Cell {
    match v {
        Some(x) if x.is_finite() => Cell::Number(x),
        _ => Cell::Undefined(reason.clone()),
    }
}

fn push_effect_row(
    builder: &mut stat_report::TableBuilder,
    split: &[Words],
    term: &str,
    estimate: Option<f64>,
    se: Option<f64>,
) {
    let (z, p) = z_p(estimate, se);
    let reason = reason_absorbed();
    let mut row = split_cells(split);
    row.push(Cell::Words(Words::same(term)));
    row.push(num_cell(estimate, &reason));
    row.push(num_cell(se, &reason));
    row.push(num_cell(z, &reason));
    row.push(num_cell(p, &reason));
    builder.row(row);
}

fn ref_rosenbaum_rubin() -> stat_contract::Reference {
    crate::reg::reference(
        "rosenbaum_rubin_1983",
        "Rosenbaum, P. R., & Rubin, D. B. (1983). The central role of the propensity score in observational studies for causal effects. Biometrika, 70, 41.",
        "10.1093/biomet/70.1.41",
        "Skor kecenderungan dan penyesuaiannya.",
        "The propensity score and adjustment for it.",
    )
}

// ---------------------------------------------------------------------
// psm
// ---------------------------------------------------------------------

struct PsmMethod;

impl Method for PsmMethod {
    fn descriptor(&self) -> MethodDescriptor {
        base_descriptor(
            "causal.matching.psm",
            "Matching skor kecenderungan (ATT)",
            "Propensity-score matching (ATT)",
            )
        .with_description(
            "Matching tetangga-terdekat satu-satu pada skor kecenderungan dengan penggantian untuk ATT.",
            "One-to-one nearest-neighbour propensity-score matching with replacement for the ATT.",
        )
        .with_verification(
            VerificationLevel::Published,
            &["statsmodels Logit + direct NN matching on synthetic cross-section (n=300): ATT 2.01532212 (SE 0.17158178), 122 treated matched; see docs/literature/causal-matching.md"],
        )
        .with_reference(ref_rosenbaum_rubin())
        .with_reference(crate::reg::reference(
            "abadie_imbens_2006",
            "Abadie, A., & Imbens, G. W. (2006). Large sample properties of matching estimators for average treatment effects. Econometrica, 74, 235.",
            "10.1111/j.1468-0262.2006.00655.x",
            "Sifat sampel-besar penaksir matching.",
            "Large-sample properties of matching estimators.",
        ))
        .with_option(OptionSpec::choice(
            "distance",
            "Jarak",
            "Distance",
            &["logit", "propensity"],
            "logit",
        ))
        .with_option(OptionSpec::float("caliper", "Kaliper", "Caliper", 0.0))
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_matching(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let by_propensity = request.option_str("distance").unwrap_or("logit") == "propensity";
        let caliper_opt = request.option_f64("caliper").unwrap_or(0.0);
        if caliper_opt < 0.0 || !caliper_opt.is_finite() {
            return Err(err_invalid(
                "caliper harus taknegatif.",
                "caliper must be nonnegative.",
            ));
        }
        let mut result = result_of(self.descriptor());
        let lead = split_columns(&cx.data);
        let client_groups = groups(cx, &mut result);
        let mut effect_tbl = effect_table(&lead);
        let mut summary = summary_table(&lead);
        for group in &client_groups {
            cx.check_cancelled()?;
            let frame = match_frame(group, request)?;
            let (tr, co) = treated_control_idx(&frame);
            let fit = ps_fit(&frame, true);
            let (est, se, n_matched, n_unique) = match &fit {
                Some((p, eta)) => {
                    let dist: Vec<f64> = if by_propensity {
                        p.clone()
                    } else {
                        eta.clone()
                    };
                    let dt: Vec<f64> = tr.iter().map(|&i| dist[i]).collect();
                    let dc: Vec<f64> = co.iter().map(|&i| dist[i]).collect();
                    let cap = if caliper_opt > 0.0 {
                        sample_sd(&dt).map(|sd| caliper_opt * sd)
                    } else {
                        None
                    };
                    let matches = nn_match(&dt, &dc, cap);
                    let diffs: Vec<f64> = tr
                        .iter()
                        .zip(&matches)
                        .filter_map(|(&i, m)| m.map(|j| frame.y[i] - frame.y[co[j]]))
                        .collect();
                    let n_matched = diffs.len();
                    let unique: std::collections::HashSet<usize> =
                        matches.iter().filter_map(|m| *m).collect();
                    let n_unique = unique.len();
                    if n_matched == 0 {
                        (None, None, n_matched, n_unique)
                    } else {
                        let att = diffs.iter().sum::<f64>() / n_matched as f64;
                        let se = if n_matched >= 2 {
                            let var = diffs.iter().map(|d| (d - att) * (d - att)).sum::<f64>()
                                / (n_matched as f64 * (n_matched - 1) as f64);
                            if var >= 0.0 { Some(var.sqrt()) } else { None }
                        } else {
                            None
                        };
                        (Some(att), se, n_matched, n_unique)
                    }
                }
                None => (None, None, 0, 0),
            };
            if n_matched == 0 && fit.is_some() {
                return Err(err_invalid(
                    "Tidak ada unit terawat yang cocok dengan kontrol dalam kaliper.",
                    "No treated units match a control within the caliper.",
                ));
            }
            push_effect_row(&mut effect_tbl, &group.split, "ATT", est, se);
            let reason = reason_absorbed();
            for (key, val) in [
                ("n", frame.n as f64),
                ("treated", tr.len() as f64),
                ("treated_matched", n_matched as f64),
                ("controls", co.len() as f64),
                ("controls_unique", n_unique as f64),
            ] {
                push_summary_row(&mut summary, &group.split, key, Some(val), &reason);
            }
        }
        result.push(effect_tbl.build());
        result.push(summary.build());
        Ok(result)
    }
}

// ---------------------------------------------------------------------
// aipw
// ---------------------------------------------------------------------

struct AipwMethod;

impl Method for AipwMethod {
    fn descriptor(&self) -> MethodDescriptor {
        base_descriptor(
            "causal.matching.aipw",
            "Pembobotan probabilitas terbalik teraugmentasi (ATE)",
            "Augmented inverse-probability weighting (ATE)",
        )
        .with_description(
            "ATE robust-ganda dari skor logit dan regresi hasil linear per lengan.",
            "Doubly robust ATE from logit propensity scores and arm-specific linear outcome regressions.",
        )
        .with_verification(
            VerificationLevel::Published,
            &["statsmodels Logit/OLS pseudo-outcomes on synthetic cross-section (n=300): ATE 1.97062441 (SE 0.12351341); recomputed with statsmodels 0.15.0 (P-105); see docs/literature/causal-matching.md"],
        )
        .with_reference(ref_rosenbaum_rubin())
        .with_reference(crate::reg::reference(
            "bang_robins_2005",
            "Bang, H., & Robins, J. M. (2005). Doubly robust estimation in missing data and causal inference models. Biometrics, 61, 962.",
            "10.1111/j.1541-0420.2005.00377.x",
            "Penaksir robust-ganda augmentasi IPW.",
            "Doubly robust augmented IPW estimation.",
        ))
        .with_option(intercept_option_spec())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_matching(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let intercept = request.option_bool("intercept").unwrap_or(true);
        let mut result = result_of(self.descriptor());
        let lead = split_columns(&cx.data);
        let client_groups = groups(cx, &mut result);
        let mut effect_tbl = effect_table(&lead);
        let mut summary = summary_table(&lead);
        for group in &client_groups {
            cx.check_cancelled()?;
            let frame = match_frame(group, request)?;
            let (tr, co) = treated_control_idx(&frame);
            let x = design(&frame, intercept);
            let estimate = aipw_estimate(&frame, &x, &tr, &co, intercept);
            let (est, se) = estimate;
            push_effect_row(&mut effect_tbl, &group.split, "ATE", est, se);
            let reason = reason_absorbed();
            for (key, val) in [
                ("n", frame.n as f64),
                ("treated", tr.len() as f64),
                ("controls", co.len() as f64),
            ] {
                push_summary_row(&mut summary, &group.split, key, Some(val), &reason);
            }
        }
        result.push(effect_tbl.build());
        result.push(summary.build());
        Ok(result)
    }
}

fn aipw_estimate(
    frame: &MatchFrame,
    x: &Matrix,
    tr: &[usize],
    co: &[usize],
    intercept: bool,
) -> (Option<f64>, Option<f64>) {
    let ps = match ps_fit(frame, intercept) {
        Some((p, _)) => p,
        None => return (None, None),
    };
    let arm_fit = |idx: &[usize]| -> Option<Vec<f64>> {
        let xa = Matrix::from_fn(idx.len(), x.columns(), |i, j| x[(idx[i], j)]);
        let ya: Vec<f64> = idx.iter().map(|&i| frame.y[i]).collect();
        let fit = ols(&xa, &ya)?;
        if fit.beta.iter().any(|b| b.is_none()) {
            return None;
        }
        Some(fit.beta.iter().map(|b| b.unwrap_or(0.0)).collect())
    };
    let (Some(b1), Some(b0)) = (arm_fit(tr), arm_fit(co)) else {
        return (None, None);
    };
    let mut phi = Vec::with_capacity(frame.n);
    for i in 0..frame.n {
        let mu1: f64 = (0..x.columns()).map(|j| x[(i, j)] * b1[j]).sum();
        let mu0: f64 = (0..x.columns()).map(|j| x[(i, j)] * b0[j]).sum();
        let e = ps[i].clamp(1e-10, 1.0 - 1e-10);
        let v = if frame.treat[i] {
            mu1 - mu0 + (frame.y[i] - mu1) / e
        } else {
            mu1 - mu0 - (frame.y[i] - mu0) / (1.0 - e)
        };
        phi.push(v);
    }
    if phi.iter().any(|v| !v.is_finite()) {
        return (None, None);
    }
    let n = phi.len() as f64;
    let ate = phi.iter().sum::<f64>() / n;
    let se = if phi.len() >= 2 {
        let var = phi.iter().map(|v| (v - ate) * (v - ate)).sum::<f64>() / (n * (n - 1.0));
        if var >= 0.0 { Some(var.sqrt()) } else { None }
    } else {
        None
    };
    (Some(ate), se)
}

// ---------------------------------------------------------------------
// balance_diagnostics
// ---------------------------------------------------------------------

fn wmean_var(values: &[f64], weights: &[f64]) -> Option<(f64, f64)> {
    let wsum: f64 = weights.iter().sum();
    if !matches!(wsum.partial_cmp(&0.0), Some(core::cmp::Ordering::Greater)) {
        return None;
    }
    let mean: f64 = values.iter().zip(weights).map(|(v, w)| v * w).sum::<f64>() / wsum;
    let var: f64 = values
        .iter()
        .zip(weights)
        .map(|(v, w)| w * (v - mean) * (v - mean))
        .sum::<f64>()
        / wsum;
    Some((mean, var))
}

fn smd_and_vr(xt: &[f64], wt: &[f64], xc: &[f64], wc: &[f64]) -> (Option<f64>, Option<f64>) {
    let (Some((mt, vt)), Some((mc, vc))) = (wmean_var(xt, wt), wmean_var(xc, wc)) else {
        return (None, None);
    };
    let pooled = ((vt + vc) / 2.0).sqrt();
    let smd = if pooled > 0.0 && pooled.is_finite() {
        Some((mt - mc) / pooled)
    } else {
        None
    };
    let vr = if vc > 0.0 && vc.is_finite() && vt.is_finite() {
        Some(vt / vc)
    } else {
        None
    };
    (smd, vr)
}

struct BalanceMethod;

impl Method for BalanceMethod {
    fn descriptor(&self) -> MethodDescriptor {
        base_descriptor(
            "causal.matching.balance_diagnostics",
            "Diagnostik keseimbangan matching",
            "Matching balance diagnostics",
        )
        .with_description(
            "SMD dan rasio varians sebelum dan sesudah matching tetangga-terdekat skor kecenderungan.",
            "Standardised mean differences and variance ratios before and after nearest-neighbour propensity matching.",
        )
        .with_verification(
            VerificationLevel::Published,
            &["Direct numpy implementation on synthetic cross-section (n=300): x1 SMD 0.65852966 before, -0.06582475 after; see docs/literature/causal-matching.md"],
        )
        .with_reference(ref_rosenbaum_rubin())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_matching(cx, request)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let mut result = result_of(self.descriptor());
        let lead = split_columns(&cx.data);
        let client_groups = groups(cx, &mut result);
        let mut bal_tbl = table("balance", w("Keseimbangan", "Balance"), &lead)
            .column(Column::text("covariate", w("Kovariat", "Covariate")))
            .column(Column::num(
                "smd_before",
                w("SMD sebelum", "SMD before"),
                10,
            ))
            .column(Column::num("smd_after", w("SMD sesudah", "SMD after"), 10))
            .column(Column::num(
                "var_ratio_before",
                w("Rasio varians sebelum", "Variance ratio before"),
                10,
            ))
            .column(Column::num(
                "var_ratio_after",
                w("Rasio varians sesudah", "Variance ratio after"),
                10,
            ));
        let mut summary = summary_table(&lead);
        for group in &client_groups {
            cx.check_cancelled()?;
            let frame = match_frame(group, request)?;
            let (tr, co) = treated_control_idx(&frame);
            let reason = reason_absorbed();
            let matches = match ps_fit(&frame, true) {
                Some((_, eta)) => {
                    let dt: Vec<f64> = tr.iter().map(|&i| eta[i]).collect();
                    let dc: Vec<f64> = co.iter().map(|&i| eta[i]).collect();
                    nn_match(&dt, &dc, None)
                }
                None => vec![None; tr.len()],
            };
            let mut use_counts = vec![0.0; co.len()];
            for j in matches.iter().flatten() {
                use_counts[*j] += 1.0;
            }
            let ones_t = vec![1.0; tr.len()];
            let ones_c = vec![1.0; co.len()];
            let mut max_before: Option<f64> = None;
            let mut max_after: Option<f64> = None;
            for (ci, cov_name) in frame.cov_names.iter().enumerate() {
                let xt: Vec<f64> = tr.iter().map(|&i| frame.covs[ci][i]).collect();
                let xc: Vec<f64> = co.iter().map(|&i| frame.covs[ci][i]).collect();
                let (sb, vb) = smd_and_vr(&xt, &ones_t, &xc, &ones_c);
                let (sa, va) = smd_and_vr(&xt, &ones_t, &xc, &use_counts);
                if let Some(v) = sb.map(f64::abs) {
                    max_before = Some(max_before.map_or(v, |m| m.max(v)));
                }
                if let Some(v) = sa.map(f64::abs) {
                    max_after = Some(max_after.map_or(v, |m| m.max(v)));
                }
                let mut row = split_cells(&group.split);
                row.push(Cell::Words(Words::same(cov_name)));
                row.push(num_cell(sb, &reason));
                row.push(num_cell(sa, &reason));
                row.push(num_cell(vb, &reason));
                row.push(num_cell(va, &reason));
                bal_tbl.row(row);
            }
            for (key, val) in [
                ("max_abs_smd_before", max_before),
                ("max_abs_smd_after", max_after),
            ] {
                push_summary_row(&mut summary, &group.split, key, val, &reason);
            }
        }
        result.push(bal_tbl.build());
        result.push(summary.build());
        Ok(result)
    }
}

/// Registers the methods of C-127.
pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(PsmMethod);
    registry.register(AipwMethod);
    registry.register(BalanceMethod);
}
