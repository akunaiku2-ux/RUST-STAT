//! Borusyak–Jaravel–Spiess imputation estimator and the
//! Dube et al. local-projection DiD.

use std::collections::BTreeMap;

use stat_contract::{
    EngineError, MethodDescriptor, MethodRequest, MethodResult, OptionSpec, ValidationReport,
    VerificationLevel,
};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_linalg::Matrix;
use stat_report::{Cell, Column, Words};

use super::{
    DidFrame, base_descriptor, did_frame, err_invalid, err_no_cells, push_summary_row,
    summary_table, t_p, validate_did, z_p,
};
use crate::descriptives::table;
use crate::econ_panel::reason_absorbed;
use crate::frame::{groups, result_of, split_cells, split_columns, w};
use crate::reg::coefficients::ols;

fn aggregation_option() -> OptionSpec {
    OptionSpec::choice(
        "aggregation",
        "Agregasi",
        "Aggregation",
        &["dynamic", "simple", "group", "calendar"],
        "dynamic",
    )
}

fn num_cell(v: Option<f64>, reason: &Words) -> Cell {
    match v {
        Some(x) if x.is_finite() => Cell::Number(x),
        _ => Cell::Undefined(reason.clone()),
    }
}

// ---------------------------------------------------------------------
// Borusyak-Jaravel-Spiess imputation
// ---------------------------------------------------------------------

/// Alternating-projection fit of unit and time effects on the
/// untreated observations; returns imputed effects `tau` for the
/// treated rows that have both effects estimated.
fn bjs_tau(frame: &DidFrame) -> Vec<(usize, f64)> {
    let n_units = frame.n_units();
    let n_times = frame.n_times();
    let untreated: Vec<usize> = (0..frame.n).filter(|&r| !frame.treated[r]).collect();
    if untreated.is_empty() {
        return Vec::new();
    }
    // Rows per time / per unit among the untreated.
    let mut by_time: Vec<Vec<usize>> = vec![Vec::new(); n_times];
    let mut by_unit: Vec<Vec<usize>> = vec![Vec::new(); n_units];
    for &r in &untreated {
        by_time[frame.time_idx[r]].push(r);
        by_unit[frame.unit_idx[r]].push(r);
    }
    // Start at zero where an effect is identified, so the first
    // sweep already measures its change (mirrors the anchor code).
    let mut alpha: Vec<Option<f64>> = by_unit
        .iter()
        .map(|rows| if rows.is_empty() { None } else { Some(0.0) })
        .collect();
    let mut beta: Vec<Option<f64>> = by_time
        .iter()
        .map(|rows| if rows.is_empty() { None } else { Some(0.0) })
        .collect();
    for _ in 0..500 {
        let mut max_change = 0.0f64;
        for t in 0..n_times {
            if by_time[t].is_empty() {
                continue;
            }
            let mut sum = 0.0;
            let mut cnt = 0.0;
            for &r in &by_time[t] {
                let a = alpha[frame.unit_idx[r]].unwrap_or(0.0);
                sum += frame.y[r] - a;
                cnt += 1.0;
            }
            let v = sum / cnt;
            if let Some(old) = beta[t] {
                max_change = max_change.max((v - old).abs());
            }
            beta[t] = Some(v);
        }
        for u in 0..n_units {
            if by_unit[u].is_empty() {
                continue;
            }
            let mut sum = 0.0;
            let mut cnt = 0.0;
            for &r in &by_unit[u] {
                let b = beta[frame.time_idx[r]].unwrap_or(0.0);
                sum += frame.y[r] - b;
                cnt += 1.0;
            }
            let v = sum / cnt;
            if let Some(old) = alpha[u] {
                max_change = max_change.max((v - old).abs());
            }
            alpha[u] = Some(v);
        }
        if max_change < 1e-12 {
            break;
        }
    }
    let mut out = Vec::new();
    for r in 0..frame.n {
        if frame.treated[r]
            && let (Some(a), Some(b)) = (alpha[frame.unit_idx[r]], beta[frame.time_idx[r]])
        {
            out.push((r, frame.y[r] - a - b));
        }
    }
    out
}

struct BjsRow {
    label: String,
    est: f64,
    se: f64,
}

fn bjs_aggregate(frame: &DidFrame, tau: &[(usize, f64)], kind: &str) -> Vec<BjsRow> {
    let est_se = |sel: &[&(usize, f64)]| -> (f64, f64) {
        let cnt = sel.len() as f64;
        let est: f64 = sel.iter().map(|pair| pair.1).sum::<f64>() / cnt;
        let mut scores: BTreeMap<usize, f64> = BTreeMap::new();
        for pair in sel {
            *scores.entry(frame.unit_idx[pair.0]).or_insert(0.0) += pair.1 - est;
        }
        let var: f64 = scores.values().map(|s| s * s).sum::<f64>() / (cnt * cnt);
        (est, var.sqrt())
    };
    let mut groups: Vec<(String, Vec<&(usize, f64)>)> = Vec::new();
    match kind {
        "simple" => {
            groups.push(("overall".to_string(), tau.iter().collect()));
        }
        "group" => {
            for &g in &frame.cohorts() {
                let sel: Vec<&(usize, f64)> = tau
                    .iter()
                    .filter(|pair| frame.cohort_of_unit[frame.unit_idx[pair.0]] == g)
                    .collect();
                if !sel.is_empty() {
                    groups.push((format!("g={}", g as i64), sel));
                }
            }
        }
        "calendar" => {
            for &t in &frame.times {
                let sel: Vec<&(usize, f64)> = tau
                    .iter()
                    .filter(|pair| frame.times[frame.time_idx[pair.0]] == t)
                    .collect();
                if !sel.is_empty() {
                    groups.push((format!("t={}", t as i64), sel));
                }
            }
        }
        _ => {
            let mut events: Vec<i64> = tau
                .iter()
                .map(|&(r, _)| {
                    frame.times[frame.time_idx[r]] as i64
                        - frame.cohort_of_unit[frame.unit_idx[r]] as i64
                })
                .collect();
            events.sort_unstable();
            events.dedup();
            for e in events {
                let sel: Vec<&(usize, f64)> = tau
                    .iter()
                    .filter(|pair| {
                        frame.times[frame.time_idx[pair.0]] as i64
                            - frame.cohort_of_unit[frame.unit_idx[pair.0]] as i64
                            == e
                    })
                    .collect();
                if !sel.is_empty() {
                    groups.push((format!("e={e}"), sel));
                }
            }
        }
    }
    groups
        .into_iter()
        .map(|(label, sel)| {
            let (est, se) = est_se(&sel);
            BjsRow { label, est, se }
        })
        .collect()
}

struct BjsMethod;

impl Method for BjsMethod {
    fn descriptor(&self) -> MethodDescriptor {
        base_descriptor(
            "causal.did.imputation_borusyak",
            "Penaksir imputasi Borusyak–Jaravel–Spiess",
            "Borusyak–Jaravel–Spiess imputation estimator",
            false,
        )
        .with_description(
            "Imputasi efek unit dan waktu dari observasi tak terawat lalu rata-rata residu terawat.",
            "Imputation of unit and time effects from untreated observations, averaging treated residuals.",
        )
        .with_verification(
            VerificationLevel::Published,
            &["Direct alternating-projections/numpy on synthetic staggered panel (48x6): dynamic e=0 1.30227905 (SE 0.12317815); simple 1.46270342; see docs/literature/causal-did.md"],
        )
        .with_reference(crate::reg::reference(
            "borusyak_et_al_2024",
            "Borusyak, K., Jaravel, X., & Spiess, J. (2024). Revisiting event-study designs: robust and efficient estimation. The Review of Economic Studies, 91, 3253.",
            "10.1093/restud/rdae007",
            "Penaksir imputasi studi peristiwa yang efisien.",
            "The efficient imputation estimator for event studies.",
        ))
        .with_option(aggregation_option())
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_did(cx, request, false)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let agg_kind = request.option_str("aggregation").unwrap_or("dynamic");
        let mut result = result_of(self.descriptor());
        let lead = split_columns(&cx.data);
        let client_groups = groups(cx, &mut result);
        let mut agg_tbl = table("aggregate", w("Agregat", "Aggregate"), &lead)
            .column(Column::text("term", w("Istilah", "Term")))
            .column(Column::num("estimate", w("Taksiran", "Estimate"), 10))
            .column(Column::num("se", w("Galat baku", "Std. error"), 10))
            .column(Column::num("z", w("z", "z"), 10))
            .column(Column::p("p", w("nilai-p", "p-value")));
        let mut summary = summary_table(&lead);
        for group in &client_groups {
            cx.check_cancelled()?;
            let frame = did_frame(group, request, false)?;
            let tau = bjs_tau(&frame);
            if tau.is_empty() {
                return Err(err_no_cells(
                    "Tidak ada observasi terawat dengan efek unit dan waktu teridentifikasi.",
                    "No treated observations have both unit and time effects identified.",
                ));
            }
            let reason = reason_absorbed();
            for agg in bjs_aggregate(&frame, &tau, agg_kind) {
                let (z, p) = z_p(Some(agg.est), Some(agg.se));
                let mut row = split_cells(&group.split);
                row.push(Cell::Words(Words::same(&agg.label)));
                row.push(num_cell(Some(agg.est), &reason));
                row.push(num_cell(Some(agg.se), &reason));
                row.push(num_cell(z, &reason));
                row.push(num_cell(p, &reason));
                agg_tbl.row(row);
            }
            let treated_units: std::collections::HashSet<usize> =
                tau.iter().map(|&(r, _)| frame.unit_idx[r]).collect();
            for (key, val) in [
                ("n", frame.n as f64),
                ("treated_obs", tau.len() as f64),
                ("treated_units", treated_units.len() as f64),
            ] {
                push_summary_row(&mut summary, &group.split, key, Some(val), &reason);
            }
        }
        result.push(agg_tbl.build());
        result.push(summary.build());
        Ok(result)
    }
}

// ---------------------------------------------------------------------
// LP-DiD
// ---------------------------------------------------------------------

struct LpMethod;

impl Method for LpMethod {
    fn descriptor(&self) -> MethodDescriptor {
        base_descriptor(
            "causal.did.lp_did",
            "DiD proyeksi lokal (Dube dkk.)",
            "Local-projection DiD (Dube et al.)",
            false,
        )
        .with_description(
            "Regresi proyeksi lokal perubahan hasil pada perubahan status perlakuan per horizon.",
            "Local-projection regressions of outcome changes on treatment-status changes by horizon.",
        )
        .with_verification(
            VerificationLevel::Published,
            &["Direct dummy-OLS/numpy on synthetic staggered panel (48x6): h=0 1.15607269 (SE 0.18875980), h=1 1.36673284; see docs/literature/causal-did.md"],
        )
        .with_reference(crate::reg::reference(
            "dube_et_al_2025",
            "Dube, A., Girardi, D., Jorda, O., & Taylor, A. M. (2025). A local projections approach to difference-in-differences. Journal of Applied Econometrics, 40, 741.",
            "10.1002/jae.70000",
            "Penaksir LP-DiD dengan kontrol bersih.",
            "The LP-DiD estimator with clean controls.",
        ))
        .with_option(OptionSpec::integer("max_horizon", "Horizon maksimum", "Maximum horizon", 2))
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        validate_did(cx, request, false)
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let max_horizon = request.option_i64("max_horizon").unwrap_or(2);
        if max_horizon < 0 {
            return Err(err_invalid(
                "max_horizon tidak boleh negatif.",
                "max_horizon must not be negative.",
            ));
        }
        let mut result = result_of(self.descriptor());
        let lead = split_columns(&cx.data);
        let client_groups = groups(cx, &mut result);
        let mut hor_tbl = table("horizons", w("Horizon", "Horizons"), &lead)
            .column(Column::int("horizon", w("Horizon", "Horizon")))
            .column(Column::num("estimate", w("Taksiran", "Estimate"), 10))
            .column(Column::num("se", w("Galat baku", "Std. error"), 10))
            .column(Column::num("t", w("t", "t"), 10))
            .column(Column::p("p", w("nilai-p", "p-value")))
            .column(Column::int("n", w("n", "n")));
        let mut summary = summary_table(&lead);
        for group in &client_groups {
            cx.check_cancelled()?;
            let frame = did_frame(group, request, false)?;
            let reason = reason_absorbed();
            for h in 0..=max_horizon {
                // Pairs (s, s+h+1).
                let mut dys: Vec<f64> = Vec::new();
                let mut dds: Vec<f64> = Vec::new();
                let mut bases: Vec<f64> = Vec::new();
                for u in 0..frame.n_units() {
                    let g = frame.cohort_of_unit[u];
                    for &s in &frame.times {
                        let end = s + (h as f64) + 1.0;
                        let (Some(y0), Some(y1)) = (frame.y_at(u, s), frame.y_at(u, end)) else {
                            continue;
                        };
                        dys.push(y1 - y0);
                        let d1 = if g > 0.0 && end >= g { 1.0 } else { 0.0 };
                        let d0 = if g > 0.0 && s >= g { 1.0 } else { 0.0 };
                        dds.push(d1 - d0);
                        bases.push(s);
                    }
                }
                let n_h = dys.len();
                if n_h == 0 {
                    continue;
                }
                let mut base_vals: Vec<f64> = bases.clone();
                base_vals.sort_by(|a, b| a.partial_cmp(b).unwrap_or(core::cmp::Ordering::Equal));
                base_vals.dedup();
                let cols = base_vals.len() + 1; // intercept + (B-1) dummies + dd
                let x = Matrix::from_fn(n_h, cols, |i, j| {
                    if j == 0 {
                        1.0
                    } else if j < cols - 1 {
                        if bases[i] == base_vals[j] { 1.0 } else { 0.0 }
                    } else {
                        dds[i]
                    }
                });
                let last = cols - 1;
                let (est, se, dfree) = if n_h > cols {
                    match ols(&x, &dys) {
                        Some(fit) => {
                            let est = fit.beta[last];
                            let se = match (fit.beta[last], fit.sigma2) {
                                (Some(_), Some(s2)) => {
                                    let v = s2 * fit.inverse[(last, last)];
                                    if v > 0.0 && v.is_finite() {
                                        Some(v.sqrt())
                                    } else {
                                        None
                                    }
                                }
                                _ => None,
                            };
                            (est, se, n_h - cols)
                        }
                        None => (None, None, 0),
                    }
                } else {
                    (None, None, 0)
                };
                let (t, p) = t_p(est, se, dfree);
                let mut row = split_cells(&group.split);
                row.push(Cell::Number(h as f64));
                row.push(num_cell(est, &reason));
                row.push(num_cell(se, &reason));
                row.push(num_cell(t, &reason));
                row.push(num_cell(p, &reason));
                row.push(Cell::Number(n_h as f64));
                hor_tbl.row(row);
            }
            for (key, val) in [
                ("n", frame.n as f64),
                ("units", frame.n_units() as f64),
                ("periods", frame.n_times() as f64),
            ] {
                push_summary_row(&mut summary, &group.split, key, Some(val), &reason);
            }
        }
        result.push(hor_tbl.build());
        result.push(summary.build());
        Ok(result)
    }
}

/// Registers the imputation and LP methods of C-125.
pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(BjsMethod);
    registry.register(LpMethod);
}
